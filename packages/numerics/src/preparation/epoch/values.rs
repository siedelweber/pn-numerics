// SPDX-License-Identifier: AGPL-3.0-only
//! Exact value helpers for the private epoch stages.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/admission.rs, blob b86a615172b8b62b0bc58fad52405a6ff375bc16, lines 261–267.
//! (´tab:pnepoch:functions´) (´def:pnepoch:checked-inputs´)

use super::schedules::DeclarationError;
use nrz_cas::{Rational, limits::Budget};

pub(super) fn positive(source: &str, budget: &mut Budget, error: DeclarationError) -> Result<Rational, DeclarationError> {
    let value = Rational::parse(source, budget)?;
    if value.is_zero() || value.is_negative() {
        return Err(error);
    }
    Ok(value)
}
