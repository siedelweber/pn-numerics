// SPDX-License-Identifier: AGPL-3.0-only
//! Final ledger calculation over consumer-selected, complete boundary rows.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/ledger.rs, blob f2dd878b0d98057161908a532e5cfa2117a3d0c0, lines 77–164.
//! (´arg:pnepoch:hard-cuts´) (´verif:pnepoch:ledger´)

use std::collections::{BTreeMap, BTreeSet};

use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

use crate::{
    evidence::{
        legacy_input::{ActId, CellIdentity},
        numerics::{
            NumericContext, NumericError,
            units::{ActionCount, BurnAmount, ChargedPrice, ChargedVintage},
        },
    },
    preparation::ridge::ChargeReplay,
};

use super::{
    inputs::CheckedParameters,
    values::{add, amounts},
};

/// A recognized destruction and address; its original equality key is the map key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Destruction {
    pub(crate) address: String,
    pub(crate) amount: BurnAmount,
}

/// The complete recognized destruction set at a marker, including earlier keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MarkerRow {
    pub(crate) boundary: u64,
    pub(crate) destructions: BTreeMap<String, Destruction>,
}

/// One complete act in its supplied history position.
/// The consumer supplies its ID, cell identity and pairs from that same act; copying them does not attest formation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActRow {
    pub(crate) id: ActId,
    pub(crate) boundary: u64,
    /// Consumer-selected complete cell identity, including incidence and singleton.
    pub(crate) cell: CellIdentity,
    /// Mandatory integer pairs, named from the consumer's own list; a missing, extra or renamed one refuses when cells are compiled.
    pub(crate) coordinates: BTreeMap<String, (i64, i64)>,
}

/// A bound boundary and its original charged price.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BoundaryRow {
    pub(crate) parameters: CheckedParameters,
    pub(crate) price: ChargedPrice,
}

/// Ledger portion of the later preparation carrier, after consumer prefix and formation checks.
/// Ledger and cells walk the same complete acts in supplied order.
/// Stable verifier answers, one key per destruction and every act appearing once are consumer premises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LedgerCauses {
    pub(crate) boundaries: Vec<BoundaryRow>,
    pub(crate) markers: Vec<MarkerRow>,
    pub(crate) acts: Vec<ActRow>,
}

/// One marker's cumulative and first-accepted burn amounts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BurnSnapshot {
    pub(crate) boundary: u64,
    pub(crate) gross: BTreeMap<String, BurnAmount>,
    pub(crate) increment: BTreeMap<String, BurnAmount>,
}

/// Derived balances, counts and original-act debits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompiledLedger {
    pub(crate) snapshots: Vec<BurnSnapshot>,
    pub(crate) balances: BTreeMap<String, BurnAmount>,
    pub(crate) counts: BTreeMap<String, ActionCount>,
    pub(crate) debits: BTreeMap<ActId, ChargedVintage>,
}

/// Formation refusal stays with the consumer before this numerical loop.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum LedgerError {
    #[error("numeric carrier: {0}")]
    Numeric(#[from] NumericError),
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("boundary inputs, price vintages and marker sequence do not cover the same prefix")]
    Boundary,
    #[error("burn units differ")]
    Units,
    #[error("price differs from the boundary's declared numeraire or floor")]
    Price,
    #[error("actor has insufficient own balance at the completed boundary")]
    InsufficientBalance { address: String, boundary: u64 },
    #[error("action count exceeds the carrier")]
    Count,
}

/// Replay the source ledger loop after consumer prefix and formation checks.
/// # Errors
/// Refuses the first inconsistent boundary, unit, price, arithmetic or solvency condition.
// Justified: This private root awaits the preparation call of D4, which lends it the context; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "alg:design:ledger",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "alg:design:ledger",
        source_item = "preparation::epoch::ledger::compile_ledger"
    ),
    ret
)]
pub(crate) fn compile_ledger(
    causes: &LedgerCauses,
    numeric: &mut NumericContext,
    limits: Limits,
) -> Result<CompiledLedger, LedgerError> {
    let last = causes
        .boundaries
        .last()
        .ok_or(LedgerError::Boundary)?
        .parameters
        .input()
        .boundary;
    if u64::try_from(causes.boundaries.len()).ok() != Some(last)
        || causes
            .markers
            .first()
            .is_none_or(|m| m.boundary != 0 || !m.destructions.is_empty())
        || causes.markers.len() <= causes.boundaries.len()
        || causes.acts.iter().any(|a| a.boundary > last)
    {
        return Err(LedgerError::Boundary);
    }
    let mut budget = Budget::new(limits)?;
    let mut gross = BTreeMap::new();
    let mut balances = BTreeMap::new();
    let mut counts = BTreeMap::new();
    let mut debits = BTreeMap::new();
    let mut snapshots = Vec::new();
    let mut seen = BTreeSet::new();
    let unit = causes.boundaries[0].parameters.input().numeraire.amount().unit();
    for (offset, row) in causes.boundaries.iter().enumerate() {
        let boundary = u64::try_from(offset).map_err(|_| LedgerError::Boundary)? + 1;
        let marker = &causes.markers[offset + 1];
        if row.parameters.input().boundary != boundary || marker.boundary != boundary {
            return Err(LedgerError::Boundary);
        }
        if row.parameters.input().numeraire.amount().unit() != unit {
            return Err(LedgerError::Units);
        }
        let expected = numeric.replay_charged_price(
            &row.price,
            &row.parameters.input().numeraire,
            row.parameters.edition().floor,
            &ChargeReplay,
        )?;
        if expected != row.price {
            return Err(LedgerError::Price);
        }
        let mut increment = BTreeMap::new();
        for (identity, record) in &marker.destructions {
            if record.amount.unit() != unit {
                return Err(LedgerError::Units);
            }
            counts.entry(record.address.clone()).or_insert(ActionCount(0));
            if seen.insert(identity.clone()) {
                add(&mut gross, &record.address, record.amount.exact(), &mut budget)?;
                add(&mut increment, &record.address, record.amount.exact(), &mut budget)?;
                add(&mut balances, &record.address, record.amount.exact(), &mut budget)?;
            }
        }
        for act in causes.acts.iter().filter(|act| act.boundary == boundary) {
            let address = act.id.author.clone();
            let count = counts.entry(address.clone()).or_insert(ActionCount(0));
            count.0 = count.0.checked_add(1).ok_or(LedgerError::Count)?;
            let debit = numeric.consummate(&row.price, ActionCount(1), boundary)?;
            let charged = Rational::parse(debit.charged().exact(), &mut budget)?;
            let balance = balances.entry(address).or_insert(Rational::parse("0", &mut budget)?);
            *balance = balance.sub(&charged, &mut budget)?;
            debits.insert(act.id.clone(), debit);
        }
        if let Some((address, _)) = balances.iter().find(|(_, balance)| balance.is_negative()) {
            return Err(LedgerError::InsufficientBalance {
                address: address.clone(),
                boundary,
            });
        }
        snapshots.push(BurnSnapshot {
            boundary,
            gross: amounts(&gross, unit, numeric, &mut budget)?,
            increment: amounts(&increment, unit, numeric, &mut budget)?,
        });
    }
    Ok(CompiledLedger {
        snapshots,
        balances: amounts(&balances, unit, numeric, &mut budget)?,
        counts,
        debits,
    })
}
