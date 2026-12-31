//! The one attempt at positive width, from W and the wall to its pair and verdict (´alg:pnwidth:reserve´).

use std::cmp::Ordering::{self, Equal, Greater, Less};

use super::super::arithmetic::Permit;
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

/// 2mSW with m=5/4. S is 1 at one hop and 1+1/2+1/4+1/8=15/8 at four (´alg:pninside:fence´), (´alg:pnwidth:four-factor´).
pub(in crate::epoch) fn factor(a: &mut Account, depth: usize, width: &Number) -> Result<Number, Fault> {
    let scale = literal(a, FENCE, if depth == 1 { "5/2" } else { "75/16" })?;
    product(FENCE, width, &scale, a)
}

/// W is positive. The join supplies the dates for the completing Range (´alg:pnwidth:choose´).
pub(in crate::epoch) fn fence(a: &mut Account, depth: usize, width: &Number, wall: &Number) -> Result<(Pair, Verdict), Fault> {
    let factor = factor(a, depth, width)?;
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
pub(super) fn exhausted(a: &Account, at: Place) -> Fault {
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

// Under the ordinary limits. A stop stands at the place of the caller, here the fence and for a gain comparison the wall
// (´tab:pnwidth:stops´), (´tab:pnwidth:delivery´).
pub(super) fn outward(a: &mut Account, at: Place, x: &Number, step: &Number, upper: bool) -> Result<Number, Fault> {
    Calls { at, permit: None }.outward(a, x, step, upper)
}

/// The exact calls of one calculation, all at one place. A permit gives every one of them the limits of the door, so
/// what both stamp sums or both searches share cannot mix the two kinds (´alg:pnwidth:door-cost´).
#[derive(Clone, Copy)]
pub(super) struct Calls<'a> {
    pub at: Place,
    pub permit: Option<&'a Permit>,
}

impl Calls<'_> {
    pub(super) fn literal(&self, a: &mut Account, text: &'static str) -> Result<Number, Fault> {
        match self.permit {
            Some(_) => Number::paid(text, a),
            None => literal(a, self.at, text),
        }
    }

    pub(super) fn product(&self, x: &Number, y: &Number, a: &mut Account) -> Result<Number, Fault> {
        match self.permit {
            Some(permit) => producer::wide_product(self.at, x, y, permit, a),
            None => product(self.at, x, y, a),
        }
    }

    fn difference(&self, x: &Number, y: &Number, a: &mut Account) -> Result<Number, Fault> {
        match self.permit {
            Some(permit) => producer::wide_difference(self.at, x, y, permit, a),
            None => difference(self.at, x, y, a),
        }
    }

    fn quotient(&self, x: &Number, y: &Number, a: &mut Account) -> Result<Number, Fault> {
        match self.permit {
            Some(permit) => producer::wide_quotient(self.at, x, y, permit, a),
            None => quotient(self.at, x, y, a),
        }
    }

    pub(super) fn sum(&self, x: &Number, y: &Number, a: &mut Account) -> Result<Number, Fault> {
        match self.permit {
            Some(permit) => producer::wide_sum(self.at, x, y, permit, a),
            None => sum(self.at, x, y, a),
        }
    }

    pub(super) fn order(&self, x: &Number, y: &Number, a: &mut Account) -> Result<Ordering, Fault> {
        match self.permit {
            Some(permit) => producer::wide_order(self.at, x, y, permit, a),
            None => order(self.at, x, y, a),
        }
    }

    // The first gap is a power of two, so halving reaches the grid exactly. Each proposal costs a search operation, and
    // each doubling or halving uses paid exact arithmetic with no separate integer shift (´req:pnwidth:cost´),
    // (´alg:pnwidth:adjacent´). Half a gap is also the next gap, so the difference could go. That would change what the
    // fence spends for the same answer and belongs in a change of its own.
    pub(super) fn outward(&self, a: &mut Account, x: &Number, step: &Number, upper: bool) -> Result<Number, Fault> {
        let mut lo = self.literal(a, "0")?;
        match self.order(x, &lo, a)? {
            Less if upper => return Err(a.fault(FaultKind::BackendFailure, self.at, "identity")),
            Less | Equal => return Ok(lo),
            Greater => {}
        }
        let mut hi = self.literal(a, "1")?;
        let two = self.literal(a, "2")?;
        loop {
            a.visit()?;
            match self.order(x, &hi, a)? {
                Equal => return Ok(hi),
                Less => break,
                Greater => hi = self.product(&hi, &two, a)?,
            }
        }
        loop {
            let gap = self.difference(&hi, &lo, a)?;
            match self.order(&gap, step, a)? {
                Less => return Err(a.fault(FaultKind::BackendFailure, self.at, "identity")),
                Equal => return Ok(if upper { hi } else { lo }),
                Greater => {}
            }
            a.visit()?;
            let half = self.quotient(&gap, &two, a)?;
            let mid = self.sum(&lo, &half, a)?;
            match self.order(x, &mid, a)? {
                Less => hi = mid,
                Equal => return Ok(mid),
                Greater => lo = mid,
            }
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
    use crate::epoch::fixtures::power;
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
    /// Evidence: At W=16/75 the factor is one. The literal 75/16 costs five bytes, reading it five more and the factor
    /// one. One byte too few for the reservation refuses it whole, before any visit. One byte to spare pays for the
    /// literal 1 of the gain after the first visit, and d=2 is refused. A split reservation or an early argument
    /// changes a refusal.
    /// (´alg:pnwidth:reserve´) (´alg:pnwidth:product´) ´claim:pnwidth:producer-scratch´
    /// ´test:unit:fence-scratch-order´
    #[test]
    fn fence_scratch_order() {
        let mut inputs = open(100);
        let width = literal(&mut inputs, FENCE, "16/75").unwrap();
        let wall = literal(&mut inputs, FENCE, "1").unwrap();
        for (limit, spent, requested, visits) in [(16_777_226, 11, 16_777_216, 0), (16_777_228, 16_777_228, 1, 1)] {
            let fault = fence(&mut open(limit), 4, &width, &wall).unwrap_err();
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

    /// Claim: A permit reaches every exact call of the search and the sort, and without one all keep the ordinary limits.
    /// Evidence: 2⁴⁰⁹⁶ is one bit too long for an ordinary component. With 2 beside it the four results differ, so an
    /// exchanged operation shows as well. No small sum could show a call that forgot the permit. Products that are sorted
    /// fit both limits, and the search on 2⁻¹²⁸ outgrows the ordinary ones only for a stamp of about 2³⁹⁶⁸ or more.
    /// (´alg:pnwidth:door-cost´) ´claim:pnwidth:producer-permit-reach´
    /// ´test:unit:permit-reaches-every-call´
    #[test]
    fn permit_reaches_every_call() {
        let mut a = open(1 << 21);
        let paid = producer::reserve_wide(&mut a).unwrap();
        let large = Number::paid(&power(4096), &mut a).unwrap();
        let two = literal(&mut a, FENCE, "2").unwrap();
        let mut ask = |permit| {
            let calls = Calls { at: FENCE, permit };
            let results = [
                calls.product(&large, &two, &mut a),
                calls.quotient(&large, &two, &mut a),
                calls.difference(&large, &two, &mut a),
                calls.sum(&large, &two, &mut a),
            ];
            let texts = results.map(|result| match result {
                Ok(number) => number.text().to_owned(),
                Err(fault) => fault.predicate.to_owned(),
            });
            let order = calls.order(&large, &two, &mut a).map_err(|fault| fault.predicate);
            (texts, order)
        };
        // 2⁴⁰⁹⁶ ends in 6.
        let ending = |digit: u8| format!("{}{digit}", &power(4096)[..1233]);
        let wide = [power(4097), power(4095), ending(4), ending(8)];
        assert_eq!(ask(Some(&paid)), (wide, Ok(Greater)));
        assert_eq!(ask(None), (["size"; 4].map(str::to_owned), Err("size")));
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
