//! Charged signed interval arithmetic with a declared outward dyadic grid.
//! (´def:pnextract:arithmetic´) (´[PEERNETWORK-rule:design:refinement]´) (´tab:pnextract:source´)
use crate::backend::Error;
use crate::evidence::primitive::Range;
use nrz_cas::{Rational, enclosure::Interval, limits::Budget};

/// Charge signed interval operations to the caller's finite budget and outward grid.
/// (´def:pnextract:arithmetic´)
// Justified: Signed arithmetic is exercised by local controls before its later verification caller exists.
#[allow(dead_code)]
pub(crate) struct Arithmetic {
    pub budget: Budget,
    pub bits: u32,
}
impl Arithmetic {
    /// Parse an exact rational as a singleton interval without a floating conversion.
    /// (´def:pnextract:arithmetic´)
    // Justified: The scalar parser awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn scalar(&mut self, s: &str) -> Result<Interval, Error> {
        Ok(Interval::singleton(&Rational::parse(s, &mut self.budget)?, &mut self.budget)?)
    }
    /// Parse both exact endpoints and refuse a reversed interval.
    /// (´def:pnextract:arithmetic´)
    // Justified: Range parsing awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn range(&mut self, r: &Range) -> Result<Interval, Error> {
        Ok(Interval::new(
            Rational::parse(&r.lower, &mut self.budget)?,
            Rational::parse(&r.upper, &mut self.budget)?,
            &mut self.budget,
        )?)
    }
    /// Return the interval's exact endpoint spellings after charging their creation.
    /// (´def:pnextract:arithmetic´)
    // Justified: Range encoding awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn encode(&mut self, r: &Interval) -> Result<Range, Error> {
        Ok(Range {
            lower: r.lower().exact_string(&mut self.budget)?,
            upper: r.upper().exact_string(&mut self.budget)?,
        })
    }
    /// Apply the declared outward dyadic coarsening to the computed endpoint pair.
    /// (´def:pnextract:arithmetic´)
    fn result(&mut self, lo: Rational, hi: Rational) -> Result<Interval, Error> {
        Ok(Interval::new(lo, hi, &mut self.budget)?.coarsen(self.bits, &mut self.budget)?)
    }
    /// Add the lower endpoints and upper endpoints separately.
    /// (´def:pnextract:arithmetic´)
    // Justified: Endpoint addition awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn add(&mut self, a: &Interval, b: &Interval) -> Result<Interval, Error> {
        let lo = a.lower().add(b.lower(), &mut self.budget)?;
        let hi = a.upper().add(b.upper(), &mut self.budget)?;
        self.result(lo, hi)
    }
    /// Subtract the opposing endpoints to retain a signed inclusion.
    /// (´def:pnextract:arithmetic´)
    // Justified: Endpoint subtraction awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn sub(&mut self, a: &Interval, b: &Interval) -> Result<Interval, Error> {
        let lo = a.lower().sub(b.upper(), &mut self.budget)?;
        let hi = a.upper().sub(b.lower(), &mut self.budget)?;
        self.result(lo, hi)
    }
    /// Compare all four endpoint products before outward coarsening.
    /// (´def:pnextract:arithmetic´)
    // Justified: Endpoint product bounds await the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn mul(&mut self, a: &Interval, b: &Interval) -> Result<Interval, Error> {
        let mut products = Vec::new();
        for x in [a.lower(), a.upper()] {
            for y in [b.lower(), b.upper()] {
                products.push(x.mul(y, &mut self.budget)?);
            }
        }
        let mut lo = products[0].clone();
        let mut hi = lo.clone();
        for value in products {
            if value.compare(&lo, &mut self.budget)?.is_lt() {
                lo = value.clone();
            }
            if value.compare(&hi, &mut self.budget)?.is_gt() {
                hi = value;
            }
        }
        self.result(lo, hi)
    }
    /// Require a strictly positive divisor interval before forming its reciprocal.
    /// (´def:pnextract:arithmetic´)
    // Justified: Positive-denominator division awaits the later verification caller.
    #[allow(dead_code)]
    pub(crate) fn div(&mut self, a: &Interval, b: &Interval) -> Result<Interval, Error> {
        if b.lower().is_negative() || b.lower().is_zero() {
            return Err(Error::Declaration);
        }
        let one = Rational::parse("1", &mut self.budget)?;
        let reciprocal = Interval::new(
            one.div(b.upper(), &mut self.budget)?,
            one.div(b.lower(), &mut self.budget)?,
            &mut self.budget,
        )?;
        self.mul(a, &reciprocal)
    }
}
/// Return the larger absolute endpoint under the caller's budget.
/// (´def:pnextract:arithmetic´)
// Justified: Signed magnitude awaits the later verification caller.
#[allow(dead_code)]
pub(crate) fn magnitude(a: &Interval, b: &mut Budget) -> Result<Rational, Error> {
    let lo = if a.lower().is_negative() {
        a.lower().negated(b)?
    } else {
        a.lower().clone()
    };
    let hi = if a.upper().is_negative() {
        a.upper().negated(b)?
    } else {
        a.upper().clone()
    };
    Ok(if lo.compare(&hi, b)?.is_gt() { lo } else { hi })
}
