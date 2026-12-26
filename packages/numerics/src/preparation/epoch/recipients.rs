// SPDX-License-Identifier: AGPL-3.0-only
//! Recipient signs over consumer-selected destinations and anchored identities.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/recipients.rs, blob 23a5f7533c3cebf18e7b71710e6048b971461039, lines 50–103.
//! (´def:pnepoch:preparation-causes´) (´arg:pnepoch:base-cells´)

use super::{
    folding::{CellError, StandingCell, fold_cells},
    ledger::ActRow,
};
use crate::evidence::legacy_input::CellIdentity;
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedCell {
    pub(crate) cell: StandingCell,
    pub(crate) recipient: String,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RecipientError {
    #[error("cell compilation: {0}")]
    Cells(#[from] CellError),
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

/// Read coordinate signs; the consumer has selected destinations without using those signs.
/// A nonpositive coordinate or an unanchored destination keeps the cell with its author, and so does an absent one: most families have none.
/// # Errors
/// Refuses bounded exact arithmetic without returning a partial set of recipients.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::recipients::resolve_recipients"
    ),
    ret
)]
pub(crate) fn resolve_recipients(
    acts: &[ActRow],
    boundary: u64,
    destinations: &BTreeMap<CellIdentity, String>,
    anchors: &BTreeSet<String>,
    limits: Limits,
) -> Result<Vec<ResolvedCell>, RecipientError> {
    let cells = fold_cells(acts, boundary, limits.clone())?;
    let mut budget = Budget::new(limits)?;
    let mut output = Vec::new();
    for cell in cells {
        let mut positive = true;
        for spelling in cell.coordinates.values() {
            let coordinate = Rational::parse(spelling, &mut budget)?;
            positive &= !coordinate.is_negative() && !coordinate.is_zero();
        }
        let recipient = destinations
            .get(&cell.identity)
            .filter(|target| positive && anchors.contains(*target))
            .unwrap_or(&cell.identity.author)
            .clone();
        output.push(ResolvedCell { cell, recipient });
    }
    Ok(output)
}
