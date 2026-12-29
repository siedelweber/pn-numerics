//! The one attempt at positive width, from W and the wall to its pair and verdict (´alg:pnwidth:reserve´).

use std::cmp::Ordering::{Equal, Greater, Less};

use super::super::values::{FaultKind, Pair};
use super::producer::{Number, difference, gain, order, product, quotient, sum};
use super::{Account, Epoch, Fault, Place, Verdict, literal, place, producer};

pub(super) const FENCE: Place = place(Epoch, "Epoch.fence");

/// Each b with the step 2⁻ᵇ of its grid (´tab:pnwidth:settings´).
pub(super) const PRECISIONS: [(u32, &str); 3] = [
    (32, "1/4294967296"),
    (48, "1/281474976710656"),
    (80, "1/1208925819614629174706176"),
];

/// The widest straddle that settles the rung, 2⁻³² at every b (´tab:pnwidth:choose´).
const GOAL: &str = "1/4294967296";

/// W is positive. The join supplies the dates for the completing Range (´alg:pnwidth:choose´).
pub(in crate::epoch) fn fence(a: &mut Account, width: &Number, wall: &Number) -> Result<(Pair, Verdict), Fault> {
    let scale = literal(a, FENCE, "5/2")?; // 2mS with m=5/4 and S=1 (´alg:pninside:fence´).
    let factor = product(FENCE, width, &scale, a)?;
    a.debit(0, 16_777_216, 0)?; // One reservation across all questions (´alg:pnwidth:reserve´).
    for (b, step) in PRECISIONS {
        a.visit()?;
        if let Some(ends) = gain(wall, b + 16, a)? {
            let pair = rounded(a, &factor, &ends, step)?;
            if let Some(verdict) = choose(a, &pair, b)? {
                return Ok((pair, verdict));
            }
        } else if b == 80 {
            return Err(exhausted(a, place(Epoch, "Epoch.expression")));
        }
    }
    Err(exhausted(a, FENCE))
}

/// No finer precision is left. The limit names the last g and not b (´tab:pnwidth:stops´).
fn exhausted(a: &Account, at: Place) -> Fault {
    a.fault(FaultKind::PrecisionExhausted(96), at, "precision")
}

// The factor would enlarge an earlier rounding, so both products come first (´alg:pnwidth:product´).
fn rounded(a: &mut Account, factor: &Number, ends: &Pair, step: &'static str) -> Result<Pair, Fault> {
    let low = product(FENCE, factor, &producer::read(FENCE, &ends.lower, a)?, a)?;
    let high = product(FENCE, factor, &producer::read(FENCE, &ends.upper, a)?, a)?;
    let step = literal(a, FENCE, step)?;
    Ok(Pair {
        lower: outward(a, FENCE, &low, &step, false)?.into_fraction(),
        upper: outward(a, FENCE, &high, &step, true)?.into_fraction(),
    })
}

// The initial gap and every doubled gap are powers of two. Halving therefore reaches the grid exactly.
// Each proposal costs a search operation, and each doubling or halving uses paid exact arithmetic with
// no separate integer shift (´req:pnwidth:cost´), (´alg:pnwidth:adjacent´). A stop stands at the place of the caller,
// here the fence and for a gain comparison the wall (´tab:pnwidth:stops´), (´tab:pnwidth:delivery´).
pub(super) fn outward(a: &mut Account, at: Place, x: &Number, step: &Number, upper: bool) -> Result<Number, Fault> {
    let mut lo = literal(a, at, "0")?;
    match order(at, x, &lo, a)? {
        Less if upper => return Err(a.fault(FaultKind::BackendFailure, at, "identity")),
        Less | Equal => return Ok(lo),
        Greater => {}
    }
    let mut hi = literal(a, at, "1")?;
    let two = literal(a, at, "2")?;
    loop {
        a.visit()?;
        match order(at, x, &hi, a)? {
            Equal => return Ok(hi),
            Less => break,
            Greater => hi = product(at, &hi, &two, a)?,
        }
    }
    loop {
        let gap = difference(at, &hi, &lo, a)?;
        match order(at, &gap, step, a)? {
            Less => return Err(a.fault(FaultKind::BackendFailure, at, "identity")),
            Equal => return Ok(if upper { hi } else { lo }),
            Greater => {}
        }
        a.visit()?;
        let half = quotient(at, &gap, &two, a)?;
        let mid = sum(at, &lo, &half, a)?;
        match order(at, x, &mid, a)? {
            Less => hi = mid,
            Equal => return Ok(mid),
            Greater => lo = mid,
        }
    }
}

/// A pair up to one passes and a pair above one fails, however wide. Only a straddle needs the width test,
/// and at b=80 an open one ends the call (´tab:pnwidth:choose´).
pub(in crate::epoch) fn choose(a: &mut Account, pair: &Pair, b: u32) -> Result<Option<Verdict>, Fault> {
    let low = producer::read(FENCE, &pair.lower, a)?;
    let high = producer::read(FENCE, &pair.upper, a)?;
    if order(FENCE, &low, &high, a)? == Greater {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    }
    let one = literal(a, FENCE, "1")?;
    if order(FENCE, &high, &one, a)? != Greater {
        return Ok(Some(Verdict::Pass));
    }
    if order(FENCE, &low, &one, a)? == Greater {
        return Ok(Some(Verdict::Fail));
    }
    let width = difference(FENCE, &high, &low, a)?;
    let goal = literal(a, FENCE, GOAL)?;
    if order(FENCE, &width, &goal, a)? != Greater {
        return Ok(Some(Verdict::Indecisive));
    }
    if b == 80 {
        return Err(exhausted(a, FENCE));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::{Phase, Usage};
    use crate::epoch::values::{Category, Cause, Exhausted, Fraction, Operation};

    fn open(storage: u64) -> Account {
        let limits = Usage {
            storage,
            work: 1_000_000_000,
            ..Usage::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        a.phase(Phase::Production);
        a
    }

    fn pair(lower: &str, upper: &str) -> Pair {
        Pair {
            lower: Fraction(lower.into()),
            upper: Fraction(upper.into()),
        }
    }

    /// Claim: Scratch follows the factor and precedes even the first gain argument.
    /// Evidence: At W=2/5 the factor is one. The literal 5/2 costs three bytes, reading it three more and the factor
    /// one. One byte too few for the reservation refuses it whole, before any visit. One byte to spare pays for the
    /// literal 1 of the gain after the first visit, and d=2 is refused. A split reservation or an early argument
    /// changes a refusal.
    /// (´alg:pnwidth:reserve´) (´alg:pnwidth:product´) ´claim:pnwidth:producer-scratch´
    /// ´test:unit:fence-scratch-order´
    #[test]
    fn fence_scratch_order() {
        let mut inputs = open(100);
        let width = literal(&mut inputs, FENCE, "2/5").unwrap();
        let wall = literal(&mut inputs, FENCE, "1").unwrap();
        for (limit, spent, requested, visits) in [(16_777_222, 7, 16_777_216, 0), (16_777_224, 16_777_224, 1, 1)] {
            let fault = fence(&mut open(limit), &width, &wall).unwrap_err();
            assert_eq!(
                fault.kind,
                FaultKind::ResourceExhausted(Exhausted {
                    category: Category::Storage,
                    limit,
                    requested,
                })
            );
            assert_eq!(
                (fault.place.field, fault.cause, fault.phase),
                ("account", Cause::Limit, Phase::Production)
            );
            assert_eq!((fault.spent.storage, fault.spent.work - fault.child_work), (spent, visits));
        }
    }

    /// Claim: Both directions keep grid contacts and enclose fractions between them.
    /// Evidence: Five times [1/3,2/3] is [5/3,10/3], and in steps of 2⁻³² both ends leave a remainder on division by
    /// three. Rounding the gain first, or the upper end down or to the nearest step, gives another pair. Two is met
    /// while doubling, 3/4 and 3/2 only while halving. A search that goes on after a contact ends one step beside
    /// it. The last row sets a negative lower end to zero.
    /// (´alg:pnwidth:adjacent´) (´alg:pnwidth:product´) ´claim:pnwidth:producer-grid´
    /// ´test:unit:fence-outward-products´
    #[test]
    fn fence_outward_products() {
        let mut a = open(1 << 20);
        for (scale, left, right, low, high) in [
            ("5", "1/3", "2/3", "3579139413/2147483648", "7158278827/2147483648"),
            ("2", "1", "1", "2", "2"),
            ("3", "1/4", "1/2", "3/4", "3/2"),
            ("1", "-1/4", "0", "0", "0"),
        ] {
            let factor = literal(&mut a, FENCE, scale).unwrap();
            let got = rounded(&mut a, &factor, &pair(left, right), "1/4294967296").unwrap();
            assert_eq!(
                (got.lower.0.as_str(), got.upper.0.as_str()),
                (low, high),
                "{scale} times [{left},{right}]"
            );
        }
    }

    /// Claim: An inverted pair or an upper end below zero is a mistake of this call and never a verdict.
    /// Evidence: Without the comparison of its ends [1,0] would pass, because the upper one is at most one. An upper
    /// end −1/4 set to zero like a lower one would give [0,0] and pass too.
    /// (´alg:pnwidth:adjacent´) (´tab:pnwidth:stops´) ´claim:pnwidth:producer-impossible-pairs´
    /// ´test:unit:evaluate-impossible-pairs´
    #[test]
    fn evaluate_impossible_pairs() {
        let mut a = open(1 << 10);
        let inverted = choose(&mut a, &pair("1", "0"), 32).unwrap_err();
        assert_eq!(inverted, a.fault(FaultKind::BackendFailure, FENCE, "identity"));
        let one = literal(&mut a, FENCE, "1").unwrap();
        let negative = rounded(&mut a, &one, &pair("-1/2", "-1/4"), "1/4294967296").unwrap_err();
        assert_eq!(negative, a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    }
}
