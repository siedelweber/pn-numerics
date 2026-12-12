//! Exact clipping projected from the consumer's cell preparation.
//! (´def:pnprep:epoch-helpers´) (´tab:pnprep:epoch-source´)
use super::Error;
use nrz_cas::{Rational, limits::Budget};

/// Clip an already parsed exact coordinate to [-1, 1] under the caller's budget.
/// (´def:pnprep:epoch-helpers´)
/// # Errors
/// Returns the source arithmetic fault on budget or exact-operation refusal.
// Justified: This private numerical entry awaits an admitted procedure caller; remove when that caller reaches this item.
#[allow(dead_code)]
pub(crate) fn clip(value: &Rational, budget: &mut Budget) -> Result<String, Error> {
    let one = Rational::parse("1", budget)?;
    let negative = Rational::parse("-1", budget)?;
    if one.sub(value, budget)?.is_negative() {
        return Ok("1".into());
    }
    if value.sub(&negative, budget)?.is_negative() {
        return Ok("-1".into());
    }
    Ok(value.exact_string(budget)?)
}
