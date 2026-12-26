// SPDX-License-Identifier: AGPL-3.0-only
//! Complete-act cells after the consumer's formation and all-history field checks.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/cells.rs, blob 3101b8dae685f019df619db151fbf640fc1d2118, lines 62–118, 146–149.
//! (´def:pnepoch:preparation-causes´) (´arg:pnepoch:base-cells´)

use std::collections::{BTreeMap, BTreeSet};

use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

use crate::evidence::legacy_input::{ActId, CellIdentity};

use super::{cells::clip, ledger::ActRow, pricing::MANDATORY_COORDINATES};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StandingCell {
    pub(crate) identity: CellIdentity,
    pub(crate) members: BTreeSet<ActId>,
    pub(crate) coordinates: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum CellError {
    #[error("missing or malformed mandatory coordinate")]
    Representation,
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

fn mandatory(family: &str) -> &'static [&'static str] {
    MANDATORY_COORDINATES
        .iter()
        .find(|(name, _)| *name == family)
        .map_or(&[], |(_, names)| *names)
}

fn coordinate(act: &ActRow, name: &str, budget: &mut Budget) -> Result<Rational, CellError> {
    let (numerator, denominator) = *act.coordinates.get(name).ok_or(CellError::Representation)?;
    if denominator <= 0 || numerator.unsigned_abs() > denominator.unsigned_abs() {
        return Err(CellError::Representation);
    }
    Ok(Rational::parse(&format!("{numerator}/{denominator}"), budget)?)
}

/// Fold complete, formation-checked acts in their supplied order, then clip each sum once.
/// The consumer checks positive boundary, field names, units and vintages over all history before this call.
/// # Errors
/// Refuses a missing, extra or renamed coordinate, the first malformed pair or exact arithmetic exhaustion.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::folding::fold_cells"
    ),
    ret
)]
pub(crate) fn fold_cells(acts: &[ActRow], boundary: u64, limits: Limits) -> Result<Vec<StandingCell>, CellError> {
    let mut budget = Budget::new(limits)?;
    let mut cells: BTreeMap<CellIdentity, (BTreeSet<ActId>, BTreeMap<String, Rational>)> = BTreeMap::new();
    for act in acts.iter().filter(|act| act.boundary <= boundary) {
        let names = mandatory(&act.id.family);
        if act.coordinates.len() != names.len() {
            return Err(CellError::Representation);
        }
        let (members, sums) = cells.entry(act.cell.clone()).or_default();
        members.insert(act.id.clone());
        for name in names {
            let value = coordinate(act, name, &mut budget)?;
            let sum = if let Some(old) = sums.get(*name) {
                old.add(&value, &mut budget)?
            } else {
                value
            };
            sums.insert((*name).into(), sum);
        }
    }
    cells
        .into_iter()
        .map(|(identity, (members, sums))| {
            let coordinates = sums
                .into_iter()
                .map(|(name, sum)| {
                    let clipped = clip(&sum, &mut budget).map_err(|error| match error {
                        super::Error::Arithmetic(fault) => CellError::Arithmetic(fault),
                        // clip raises no WallRange.
                        super::Error::WallRange => CellError::Representation,
                    })?;
                    Ok((name, clipped))
                })
                .collect::<Result<_, CellError>>()?;
            Ok(StandingCell {
                identity,
                members,
                coordinates,
            })
        })
        .collect()
}
