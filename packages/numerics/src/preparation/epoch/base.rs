// SPDX-License-Identifier: AGPL-3.0-only
//! Unnormalized allocation on consumer-supplied anchored Actor identities.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/base.rs, blob 5353d9c5fa0053ff5e339d6cc64e602d18c9573e, lines 88–189.
//! (´arg:pnepoch:base-cells´) (´verif:pnepoch:fields´)

use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::collections::{BTreeMap, BTreeSet};

use super::{
    inputs::{CheckedParameters, InputError},
    ledger::ActRow,
    pricing::{CoefficientError, coefficient},
    recipients::{RecipientError, resolve_recipients},
};
use crate::{
    evidence::{
        legacy_input::{BaseScore, CellIdentity, HeldCoefficient},
        preparation_procedure::DeclarationId,
    },
    legacy::bound,
};

/// A compiled entry keeps its contributing cells for the receiving publication comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompiledBaseEntry {
    pub(crate) score: BaseScore,
    pub(crate) cells: BTreeSet<CellIdentity>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompiledBase {
    pub(crate) boundary: u64,
    pub(crate) edition: DeclarationId,
    pub(crate) rows: BTreeMap<String, BTreeMap<String, CompiledBaseEntry>>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum BaseError {
    #[error("recipient derivation: {0}")]
    Recipients(#[from] RecipientError),
    #[error("coefficient: {0}")]
    Coefficient(#[from] CoefficientError),
    #[error("bound parameters: {0}")]
    Input(#[from] InputError),
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("cell source or recipient is outside the anchored Actor index")]
    ActorIndex,
}

fn constant(parameters: &CheckedParameters, name: &str, budget: &mut Budget) -> Result<Rational, InputError> {
    bound::constant(&parameters.edition().constants, name, budget).map_err(|error| match error {
        bound::InputError::Arithmetic(fault) => InputError::Arithmetic(fault),
        bound::InputError::Constant => InputError::Constant,
    })
}

/// Derive base entries from whole cells without a member multiplier or row normalization.
/// # Errors
/// Refuses a missing profile, unclosed Actor index or exact arithmetic exhaustion; an irrational coefficient holds its entry.
// Justified: This private root awaits the preparation call of D4; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "alg:design:base",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "alg:design:base",
        source_item = "preparation::epoch::base::compile_base"
    ),
    ret
)]
pub(crate) fn compile_base(
    parameters: &CheckedParameters,
    acts: &[ActRow],
    destinations: &BTreeMap<CellIdentity, String>,
    anchors: &BTreeSet<String>,
    limits: Limits,
) -> Result<CompiledBase, BaseError> {
    let boundary = parameters.input().boundary;
    let resolved = resolve_recipients(acts, boundary, destinations, anchors, limits.clone())?;
    let mut budget = Budget::new(limits.clone())?;
    let self_base = constant(parameters, &parameters.input().self_base, &mut budget)?.exact_string(&mut budget)?;
    let mut rows: BTreeMap<_, _> = anchors
        .iter()
        .map(|actor| {
            (
                actor.clone(),
                BTreeMap::from([(
                    actor.clone(),
                    CompiledBaseEntry {
                        score: BaseScore::Exact(self_base.clone()),
                        cells: BTreeSet::new(),
                    },
                )]),
            )
        })
        .collect();
    for resolved in resolved {
        let identity = resolved.cell.identity.clone();
        if !anchors.contains(&identity.author) || !anchors.contains(&resolved.recipient) {
            return Err(BaseError::ActorIndex);
        }
        let profile = parameters
            .input()
            .profiles
            .iter()
            .find(|profile| profile.family == identity.family)
            .ok_or(InputError::MissingProfile)?;
        let mut factor = Rational::parse("0", &mut budget)?;
        for (domain, name) in &profile.weights {
            let weight = constant(parameters, name, &mut budget)?;
            if weight.is_zero() {
                continue;
            }
            let domain_name = parameters
                .input()
                .domain_weights
                .get(domain)
                .ok_or(InputError::UnknownDomain)?;
            let domain_weight = constant(parameters, domain_name, &mut budget)?;
            factor = factor.add(&weight.mul(&domain_weight, &mut budget)?, &mut budget)?;
        }
        let row = rows.get_mut(&identity.author).ok_or(BaseError::ActorIndex)?;
        let entry = row.entry(resolved.recipient).or_insert(CompiledBaseEntry {
            score: BaseScore::Exact("0".into()),
            cells: BTreeSet::new(),
        });
        entry.cells.insert(identity.clone());
        if factor.is_zero() {
            continue;
        }
        match coefficient(&resolved.cell, limits.clone()) {
            Ok(value) => {
                let value = Rational::parse(&value, &mut budget)?.mul(&factor, &mut budget)?;
                let exact = match &mut entry.score {
                    BaseScore::Exact(value) | BaseScore::Held { exact_part: value, .. } => value,
                };
                *exact = Rational::parse(exact, &mut budget)?
                    .add(&value, &mut budget)?
                    .exact_string(&mut budget)?;
            }
            Err(CoefficientError::Irrational { radicand }) => {
                let term = HeldCoefficient {
                    cell: identity,
                    radicand,
                    domain_factor: factor.exact_string(&mut budget)?,
                };
                match &mut entry.score {
                    BaseScore::Exact(value) => {
                        entry.score = BaseScore::Held {
                            exact_part: value.clone(),
                            terms: vec![term],
                        }
                    }
                    BaseScore::Held { terms, .. } => terms.push(term),
                }
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(CompiledBase {
        boundary,
        edition: parameters.input().edition.clone(),
        rows,
    })
}
