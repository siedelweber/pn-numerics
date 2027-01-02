//! Check one ordered attempt at positive width (´verif:pnwidth:fence´).

use super::super::arithmetic::{
    Permit,
    verifier::{difference, gain, order, product, quotient, read, sum, wide_difference, wide_order, wide_quotient, wide_sum},
};
use super::{
    Account, Attempt, Check, Checked, Comparison, Fault, FaultKind, Fraction, Number, Place, Refusal, Relation, Support, Tested,
    Verdict, at, computed, computed_range, epoch, exact, literal, mistake, prove, record, support_subject,
};
use crate::epoch::reason::Reason;
use std::cmp::Ordering;

fn fence() -> Place {
    epoch("Epoch.fence")
}

/// The fence and the choice of the next wall round with ordinary loans.
pub(super) fn outward(account: &mut Account, place: Place, end: &Number, step: &Number, up: bool) -> Checked<Number> {
    round_end(account, place, end, step, up, None)
}

/// Round an end outward to a multiple of the step 1/2ᵇ, and a negative one to zero (´alg:pnwidth:adjacent´).
/// Both points are multiples of their gap, which starts at a power of two. Strict comparisons keep the end between
/// them, so a gap of one step proves them adjacent.
/// Only the exact calls shift values, so their loans pay for the shifts (´req:pnwidth:cost´).
/// The door brings its permit, and then every loan is a wide one (´alg:pnwidth:door´). Its ends are never negative,
/// because every writer has passed r ≥ w before (´alg:pnwidth:start´).
pub(super) fn round_end(
    account: &mut Account,
    place: Place,
    end: &Number,
    step: &Number,
    up: bool,
    permit: Option<&Permit>,
) -> Checked<Number> {
    let order = |a: &Number, b: &Number, account: &mut Account| match permit {
        Some(paid) => wide_order(place, a, b, paid, account),
        None => order(place, a, b, account),
    };
    let sum = |a: &Number, b: &Number, account: &mut Account| match permit {
        Some(paid) => wide_sum(place, a, b, paid, account),
        None => sum(place, a, b, account),
    };
    let difference = |a: &Number, b: &Number, account: &mut Account| match permit {
        Some(paid) => wide_difference(place, a, b, paid, account),
        None => difference(place, a, b, account),
    };
    let quotient = |a: &Number, b: &Number, account: &mut Account| match permit {
        Some(paid) => wide_quotient(place, a, b, paid, account),
        None => quotient(place, a, b, account),
    };
    let mut low = literal(account, place, "0")?;
    if order(end, &low, account)?.is_le() {
        return Ok(low);
    }
    let mut high = literal(account, place, "1")?;
    // Each upper proposal and each midpoint pays one visit before it is tested (´alg:pnwidth:door-cost´).
    loop {
        account.visit()?;
        match order(end, &high, account)? {
            Ordering::Equal => return Ok(high),
            Ordering::Less => break,
            Ordering::Greater => high = sum(&high, &high, account)?,
        }
    }
    let two = literal(account, place, "2")?;
    loop {
        let gap = difference(&high, &low, account)?;
        match order(&gap, step, account)? {
            Ordering::Equal => return Ok(if up { high } else { low }),
            Ordering::Less => return Err(mistake(account, place)),
            Ordering::Greater => {}
        }
        account.visit()?;
        let half = quotient(&gap, &two, account)?;
        let middle = sum(&low, &half, account)?;
        match order(end, &middle, account)? {
            Ordering::Equal => return Ok(middle),
            Ordering::Less => high = middle,
            Ordering::Greater => low = middle,
        }
    }
}

/// The end after the last precision (´tab:pnwidth:stops´).
pub(super) fn precision(account: &Account, place: Place) -> Refusal {
    account
        .fault(FaultKind::PrecisionExhausted(160), place, Reason::PRECISION)
        .into()
}

/// Whether left ≤ right holds for every two values of the ranges, for none or only for some (´alg:pnwidth:contain´).
/// An exact side gives its number for both ends.
pub(super) fn at_most(
    account: &mut Account,
    place: Place,
    left: (&Number, &Number),
    right: (&Number, &Number),
) -> Result<Verdict, Fault> {
    Ok(if order(place, left.1, right.0, account)?.is_le() {
        Verdict::Pass
    } else if order(place, left.0, right.1, account)?.is_gt() {
        Verdict::Fail
    } else {
        Verdict::Indecisive
    })
}

/// The positive width times 2mS at full strength, with the shape sum S of depth one or four (´alg:pnwidth:four-factor´).
pub(super) fn factor(account: &mut Account, depth: usize, width: &Number, margin: &Fraction) -> Checked<Number> {
    let place = fence();
    let scale = literal(account, place, if depth == 4 { "15/4" } else { "2" })?;
    let m = read(place, margin, account)?;
    let full = product(place, &scale, &m, account)?;
    Ok(product(place, &full, width, account)?)
}

/// What the strengths of one fence share, the wall, the factor at full strength and the unrounded answers by precision
/// (´alg:pnwidth:ladder´). An insufficient answer leaves its slot empty and counts as asked.
pub(super) struct Gains {
    wall: Number,
    full: Number,
    answers: [Option<(Number, Number)>; 3],
    asked: usize,
}

impl Gains {
    /// Form the factor, then pay once for the scratch that all gains use one after the other (´alg:pnwidth:reserve´).
    pub(super) fn new(account: &mut Account, depth: usize, width: &Number, wall: Number, margin: &Fraction) -> Checked<Self> {
        let full = factor(account, depth, width, margin)?;
        account.debit(0, 16_777_216, 0)?;
        Ok(Self {
            wall,
            full,
            answers: [None, None, None],
            asked: 0,
        })
    }
}

impl Check {
    /// Prove the support at one strength and return whether it passes. The caller has established that it is a current
    /// ratio and has read and ordered both ends. Every strength starts at the first precision and rounds its own
    /// products (´alg:pnwidth:ladder´).
    pub(super) fn fence(
        &mut self,
        gains: &mut Gains,
        strength: &Number,
        row: &Attempt,
        ends: (&Number, &Number),
        position: usize,
    ) -> Checked<bool> {
        let place = fence();
        let scale = product(place, &gains.full, strength, &mut self.account)?;
        for (index, (bits, step)) in [
            (48, "1/281474976710656"),
            (80, "1/1208925819614629174706176"),
            (144, "1/22300745198530623141535718272648361505980416"),
        ]
        .into_iter()
        .enumerate()
        {
            let account = &mut self.account;
            account.visit()?;
            if index == gains.asked {
                let answer = match gain(&gains.wall, bits + 16, account)? {
                    Some(pair) => Some((read(place, &pair.lower, account)?, read(place, &pair.upper, account)?)),
                    None => None,
                };
                account.row::<Option<(Number, Number)>>()?;
                gains.answers[index] = answer;
                gains.asked += 1;
            } else {
                account.visit()?;
            }
            let Some((lower, upper)) = &gains.answers[index] else {
                continue;
            };
            let low = product(place, lower, &scale, account)?;
            let high = product(place, upper, &scale, account)?;
            let step = literal(account, place, step)?;
            let a = outward(account, place, &low, &step, false)?;
            let c = outward(account, place, &high, &step, true)?;
            if order(place, &a, &c, account)?.is_gt() {
                return Err(mistake(account, place));
            }
            if let Some(selected) = self.contain((a, c), row, ends, bits, position)? {
                return Ok(selected);
            }
        }
        Err(precision(&self.account, epoch("Epoch.expression")))
    }

    /// Only a still-open comparison below the last precision asks for another pair (´alg:pnwidth:contain´).
    pub(super) fn contain(
        &mut self,
        (a, c): (Number, Number),
        row: &Attempt,
        (low, high): (&Number, &Number),
        bits: u32,
        position: usize,
    ) -> Checked<Option<bool>> {
        let place = at(record("record.attempts.support"), position);
        let account = &mut self.account;
        let left = at_most(account, place, (low, low), (&a, &c))?;
        let right = at_most(account, place, (&a, &c), (high, high))?;
        let excluded = left == Verdict::Fail || right == Verdict::Fail;
        let overlap = !excluded && (left == Verdict::Indecisive || right == Verdict::Indecisive);
        if overlap && bits < 144 {
            return Ok(None);
        }

        let (_, now, _) = support_subject(&row.support);
        let fresh = computed_range(account, now, a, c)?;
        account.text(low.text().len())?;
        let lower = computed(account, now, low.clone())?;
        self.less_equal(lower, fresh, left)?;
        let Some(Comparison::Tested(first)) = self.evidence.last() else {
            return Err(mistake(&self.account, place));
        };
        let copy = self.account.keep(&first.right)?;
        self.account.text(high.text().len())?;
        let upper = computed(&mut self.account, now, high.clone())?;
        self.less_equal(copy, upper, right)?;
        prove(&self.account, !excluded, place, Reason::SUPPORT)?;
        if overlap {
            return Err(precision(&self.account, fence()));
        }

        // The fresh pair proves containment only. The published support decides (´rule:pnwidth:published´).
        let account = &mut self.account;
        let one = literal(account, place, "1")?;
        let verdict = at_most(account, place, (low, high), (&one, &one))?;
        let supplied = match &row.support {
            Support::Exact(value) => exact(account, value)?,
            Support::Range(range) => Support::Range(Box::new(account.copy(range.as_ref())?)),
        };
        let ceiling = computed(account, now, one)?;
        let passes = verdict == Verdict::Pass;
        self.less_equal(supplied, ceiling, verdict)?;
        Ok(Some(passes))
    }

    pub(super) fn less_equal(&mut self, left: Support, right: Support, verdict: Verdict) -> Checked {
        self.witness(Comparison::Tested(Tested {
            subject: None,
            left,
            relation: Relation::LessEqual,
            right,
            verdict,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Check, Fraction, Gains, Number, Verdict, at_most, epoch, fence, literal, outward};
    use crate::epoch::{
        account::Limits,
        fixtures::{empty_causes, empty_record},
    };

    const AMPLE: Limits = Limits {
        read: u64::MAX,
        storage: u64::MAX,
        work: u64::MAX,
    };

    /// Claim: To pass, every left value must be at most every right value (´alg:pnwidth:contain´).
    /// Evidence: Ordered corresponding ends still allow 2 > 1. Touching at one passes and separation in reverse fails.
    /// ´test:unit:two-ranges´
    #[test]
    fn two_ranges() {
        let mut check = Check::new(AMPLE);
        let account = &mut check.account;
        account.open().unwrap();
        let [zero, one, two, three] = ["0", "1", "2", "3"].map(|text| literal(account, fence(), text).unwrap());
        for (left, right, expected) in [
            ((&zero, &two), (&one, &three), Verdict::Indecisive),
            ((&zero, &one), (&one, &three), Verdict::Pass),
            ((&two, &three), (&zero, &one), Verdict::Fail),
        ] {
            assert_eq!(at_most(account, fence(), left, right).unwrap(), expected);
        }
    }

    /// Claim: An insufficient gain is asked for once, like any other (´alg:pnwidth:ladder´), (´conv:pnwidth:roots´).
    /// Evidence: At the wall 2⁻⁴⁰ no precision suffices (´tab:pnwidth:fence´), so the first strength asks for three gains
    /// and stops. The walk ends there. Here the same answers are lent once more, and the next strength has to reach the
    /// same stop for a product and its visits alone. Keeping only the pairs would repeat all three loans.
    /// ´claim:pnwidth:insufficient-once´
    /// ´test:unit:insufficient-once´
    #[test]
    fn insufficient_once() {
        let record = empty_record(&empty_causes());
        let mut check = Check::new(AMPLE);
        let account = &mut check.account;
        account.open().unwrap();
        let [width, wall, zero, four, full, part] =
            ["1/2", "1/1099511627776", "0", "4", "1", "2/3"].map(|text| literal(account, fence(), text).unwrap());
        let mut gains = Gains::new(account, 1, &width, wall, &Fraction("5/4".into())).ok().unwrap();
        let mut ask = |strength: &Number| {
            let before = check.account.usage().work;
            let answer = check.fence(&mut gains, strength, &record.attempts[0], (&zero, &four), 0);
            let fault = answer.err().unwrap().fault;
            assert_eq!((fault.reason.code(), fault.place), ("precision", epoch("Epoch.expression")));
            check.account.usage().work - before
        };
        let (first, next) = (ask(&full), ask(&part));
        assert!(10 * next < first, "{next} after {first}");
    }

    /// Claim: However often the bracket doubles, rounding ends one step apart or not at all (´alg:pnwidth:adjacent´).
    /// Evidence: At step 1/4, 13/4 is exact and 10/3 lies strictly between 13/4 and 7/2 after two doublings. Stopping a
    /// halving early gives a coarser pair. Zero stays zero in both directions, and a negative end becomes zero. Around
    /// 10/3 the gap falls from 1/2 to 1/4, so a step of 1/3 has to end in a fault and not in a pair.
    /// ´claim:pnwidth:outward-after-doubling´
    /// ´test:unit:outward-after-doubling´
    #[test]
    fn outward_after_doubling() {
        let mut check = Check::new(AMPLE);
        let account = &mut check.account;
        account.open().unwrap();
        let step = literal(account, fence(), "1/4").unwrap();
        for (text, down, up) in [
            ("-1/3", "0", "0"),
            ("0", "0", "0"),
            ("13/4", "13/4", "13/4"),
            ("10/3", "13/4", "7/2"),
        ] {
            let number = literal(account, fence(), text).unwrap();
            for (above, expected) in [(false, down), (true, up)] {
                let Ok(result) = outward(account, fence(), &number, &step, above) else {
                    panic!("rounding stopped for {text}");
                };
                assert_eq!(result.text(), expected, "end {text}, upward {above}");
            }
        }
        let end = literal(account, fence(), "10/3").unwrap();
        let between = literal(account, fence(), "1/3").unwrap();
        let Err(refusal) = outward(account, fence(), &end, &between, false) else {
            panic!("a gap of 1/4 passed for a step of 1/3");
        };
        assert_eq!(refusal.fault.reason.code(), "identity");
    }
}
