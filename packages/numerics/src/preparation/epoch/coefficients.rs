//! Exact integer root projected from coefficient preparation.
//! (´def:pnprep:epoch-helpers´) (´tab:pnprep:epoch-source´)
use super::Error;
use nrz_cas::{Rational, limits::Budget};

// Decimal digit extraction uses only the existing prepaid exact arithmetic.
// At each step root is floor(sqrt(prefix)); the next digit lies in 0..=9.
// No floating-point estimate or new numeric dependency enters this boundary.
/// Return an exact root only for a canonical nonnegative integer square.
/// (´def:pnprep:epoch-helpers´)
/// # Errors
/// Returns the source arithmetic fault on budget or exact-operation refusal.
// Justified: This private numerical entry awaits an admitted procedure caller; remove when that caller reaches this item.
#[allow(dead_code)]
pub(crate) fn integer_root(spelling: &str, budget: &mut Budget) -> Result<Option<Rational>, Error> {
    let padded = if spelling.len() % 2 == 0 {
        spelling.to_owned()
    } else {
        format!("0{spelling}")
    };
    let ten = Rational::parse("10", budget)?;
    let hundred = Rational::parse("100", budget)?;
    let mut prefix = Rational::parse("0", budget)?;
    let mut root = prefix.clone();
    for digits in padded.as_bytes().as_chunks::<2>().0 {
        let pair = u16::from(digits[0] - b'0') * 10 + u16::from(digits[1] - b'0');
        prefix = prefix
            .mul(&hundred, budget)?
            .add(&Rational::parse(&pair.to_string(), budget)?, budget)?;
        let base = root.mul(&ten, budget)?;
        for digit in (0..=9).rev() {
            let candidate = base.add(&Rational::parse(&digit.to_string(), budget)?, budget)?;
            if !candidate.mul(&candidate, budget)?.compare(&prefix, budget)?.is_gt() {
                root = candidate;
                break;
            }
        }
    }
    Ok((root.mul(&root, budget)? == prefix).then_some(root))
}
