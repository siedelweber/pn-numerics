// SPDX-License-Identifier: AGPL-3.0-only
//! Exact cell coefficients; an irrational result remains an explicit hold.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/coefficients.rs, blob d18b5ef7dc26256de98496c42536393efe8423c4, lines 3–98.
//! (´tab:pnepoch:functions´) (´arg:pnepoch:base-cells´)

use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

use super::{coefficients::integer_root, folding::StandingCell};

/// Mandatory authored coordinates, held to the source's nineteen-family literal list.
pub(crate) const MANDATORY_COORDINATES: [(&str, &[&str]); 19] = [
    ("Registration", &[]),
    ("Publish", &["attachment"]),
    ("Owner", &["attachment"]),
    ("Affinity", &["association", "attraction"]),
    ("Opinion", &["polarity", "reaction"]),
    ("Tag", &["relevance", "confidence"]),
    ("Review", &["enthusiasm", "effort"]),
    ("Reference", &["enthusiasm", "effort"]),
    ("Send", &["importance"]),
    ("Bid", &["generosity", "urgency"]),
    ("Join Request", &["urgency", "formality"]),
    ("Participant", &["interactivity", "responsibility"]),
    ("Invitation", &["urgency", "formality"]),
    ("Accept", &["comfort", "equity"]),
    ("Ratify", &["comfort", "equity"]),
    ("Withdraw", &[]),
    ("Rescind", &[]),
    ("Leave", &[]),
    ("De-invite", &[]),
];

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum CoefficientError {
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("unknown family, wrong mandatory coordinates or out-of-range value")]
    Representation,
    #[error("irrational coefficient needs numeric evidence: square root of {radicand}")]
    Irrational { radicand: String },
}

/// Price mandatory folded magnitudes without approximation.
/// # Errors
/// Refuses malformed cells or arithmetic exhaustion, and holds an irrational product by its radicand.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::pricing::coefficient"
    ),
    ret
)]
pub(crate) fn coefficient(cell: &StandingCell, limits: Limits) -> Result<String, CoefficientError> {
    let names = MANDATORY_COORDINATES
        .iter()
        .find(|(family, _)| *family == cell.identity.family)
        .map(|(_, names)| *names)
        .ok_or(CoefficientError::Representation)?;
    if cell.coordinates.len() != names.len() {
        return Err(CoefficientError::Representation);
    }
    let mut budget = Budget::new(limits)?;
    let one = Rational::parse("1", &mut budget)?;
    let mut product = one.clone();
    for name in names {
        let mut value = Rational::parse(
            cell.coordinates.get(*name).ok_or(CoefficientError::Representation)?,
            &mut budget,
        )?;
        if value.is_negative() {
            value = value.negated(&mut budget)?;
        }
        if value.compare(&one, &mut budget)?.is_gt() {
            return Err(CoefficientError::Representation);
        }
        product = product.mul(&value, &mut budget)?;
    }
    let spelling = product.exact_string(&mut budget)?;
    if names.len() < 2 || product.is_zero() {
        return Ok(spelling);
    }
    let (numerator, denominator) = spelling.split_once('/').unwrap_or((&spelling, "1"));
    let n = integer_root(numerator, &mut budget).map_err(|error| match error {
        super::Error::Arithmetic(fault) => CoefficientError::Arithmetic(fault),
        // integer_root raises no WallRange.
        super::Error::WallRange => CoefficientError::Representation,
    })?;
    let d = integer_root(denominator, &mut budget).map_err(|error| match error {
        super::Error::Arithmetic(fault) => CoefficientError::Arithmetic(fault),
        // integer_root raises no WallRange.
        super::Error::WallRange => CoefficientError::Representation,
    })?;
    match (n, d) {
        (Some(n), Some(d)) => Ok(n.div(&d, &mut budget)?.exact_string(&mut budget)?),
        _ => Err(CoefficientError::Irrational { radicand: spelling }),
    }
}
