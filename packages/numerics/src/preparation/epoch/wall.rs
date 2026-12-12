//! Positive lower-wall validation projected from solve binding.
//! (´def:pnprep:epoch-helpers´) (´tab:pnprep:epoch-source´)
use super::Error;
use crate::evidence::primitive::EnclosurePolicy;
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

/// Check the exact lower bound required by a supplied enclosure policy.
/// (´def:pnprep:epoch-helpers´)
/// # Errors
/// Returns `WallRange` for an unsupported reduction or lower wall, and `Arithmetic` for a bounded exact-operation refusal.
// Justified: This private numerical entry awaits an admitted procedure caller; remove when that caller reaches this item.
#[allow(dead_code)]
pub(crate) fn check_wall_range(wall: &str, policy: Option<&EnclosurePolicy>, limits: Limits) -> Result<(), Error> {
    let Some(policy) = policy else { return Ok(()) };
    let k = policy.refinement.reduction_ceiling;
    let scale = 1_u64.checked_shl(k).filter(|v| *v > 2).ok_or(Error::WallRange)?;
    let mut b = Budget::new(limits)?;
    let lower = Rational::parse("1", &mut b)?.div(&Rational::parse(&(scale - 2).to_string(), &mut b)?, &mut b)?;
    if Rational::parse(wall, &mut b)?.compare(&lower, &mut b)?.is_lt() {
        return Err(Error::WallRange);
    }
    Ok(())
}
