//! The next wall after the gates: hold, floor, cap or a proved inverse (´alg:pnwidth:probe´).

use crate::epoch::reason::Reason;
use std::cmp::Ordering;

use super::super::grid::Direction;
use super::super::values::{Choice, FaultKind, GainComparison, Pair};
use super::fence::{PRECISIONS, outward};
use super::producer::{Number, difference, gain, negate, order, product, quotient, read, sum};
use super::{
    Account, Comparison, Epoch, Fault, Fraction, Input, Key, Place, Quantity, RangeSupport, Relation, Value, Verdict, literal,
    place,
};

const WALL: Place = place(Input, "present.wall");

/// One round of one test. For ≤ the upper end proves a pass and the lower one a failure, for ≥ the other way round.
/// Equality passes at the end that proves a pass and shows nothing at the other (´alg:pnwidth:compare´).
/// `None` asks for the next b. At b=80 a missing pair stops and an overlap is the answer (´tab:pnwidth:delivery´).
pub(in crate::epoch) fn compare(
    a: &mut Account,
    pair: Option<&Pair>,
    relation: &Relation,
    target: &Number,
    b: u32,
) -> Result<Option<Verdict>, Fault> {
    let Some(pair) = pair else {
        if b == 80 {
            return Err(a.fault(
                FaultKind::PrecisionExhausted(96),
                place(Epoch, "Epoch.expression"),
                Reason::PRECISION,
            ));
        }
        return Ok(None);
    };
    let low = read(WALL, &pair.lower, a)?;
    let high = read(WALL, &pair.upper, a)?;
    if order(WALL, &low, &high, a)?.is_gt() {
        return Err(a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY));
    }
    // The test fails on the side of T named `beyond`.
    let (for_pass, for_fail, beyond) = match relation {
        Relation::LessEqual => (high, low, Ordering::Greater),
        Relation::GreaterEqual => (low, high, Ordering::Less),
        _ => return Err(a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY)),
    };
    if order(WALL, &for_pass, target, a)? != beyond {
        return Ok(Some(Verdict::Pass));
    }
    if order(WALL, &for_fail, target, a)? == beyond {
        return Ok(Some(Verdict::Fail));
    }
    Ok((b == 80).then_some(Verdict::Indecisive))
}

// Round the gain alone and finish the lower end first (´alg:pnwidth:compare´).
fn rounded(a: &mut Account, ends: &Pair, step: &'static str) -> Result<Pair, Fault> {
    let step = literal(a, WALL, step)?;
    let low = read(WALL, &ends.lower, a)?;
    let lower = outward(a, WALL, &low, &step, false)?.into_fraction();
    let high = read(WALL, &ends.upper, a)?;
    let upper = outward(a, WALL, &high, &step, true)?.into_fraction();
    Ok(Pair { lower, upper })
}

// The caller has paid for this row and then for both numbers, which move in. The row around it belongs to the Barrier of a
// branch or to the split (´conv:pnwidth:cuts´).
fn dated(
    a: &mut Account,
    now: &Key,
    wall: Fraction,
    relation: Relation,
    target: Fraction,
    ends: Pair,
    verdict: Verdict,
) -> Result<Box<GainComparison>, Fault> {
    Ok(Box::new(GainComparison {
        wall: a.value(&Quantity::Ratio, now, now, wall)?,
        left: RangeSupport {
            quantity: Quantity::Ratio,
            boundary: a.keep(now)?,
            vintage: a.keep(now)?,
            lower: ends.lower,
            upper: ends.upper,
        },
        relation,
        right: a.value(&Quantity::Ratio, now, now, target)?,
        verdict,
    }))
}

// Only an overlap needs its dated comparison here (´tab:pnwidth:delivery´). A failure keeps its ends, because Exact shows
// the last one (´alg:pnwidth:show´).
pub(super) fn probe(a: &mut Account, x: &Number, relation: Relation, target: &Number, now: &Key) -> Result<ChoiceProbe, Fault> {
    for (b, step) in PRECISIONS {
        a.visit()?;
        let pair = gain(x, b + 16, a)?.map(|ends| rounded(a, &ends, step)).transpose()?;
        match compare(a, pair.as_ref(), &relation, target, b)? {
            None => {}
            Some(Verdict::Pass) => return Ok(ChoiceProbe::Pass),
            Some(Verdict::Fail) => {
                let ends = pair.ok_or_else(|| a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY))?;
                return Ok(ChoiceProbe::Fail(ends));
            }
            Some(Verdict::Indecisive) => {
                let ends = pair.ok_or_else(|| a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY))?;
                a.row::<GainComparison>()?;
                a.text(x.text().len())?;
                let point = Fraction(x.text().into());
                a.text(target.text().len())?;
                let threshold = Fraction(target.text().into());
                let test = dated(a, now, point, relation, threshold, ends, Verdict::Indecisive)?;
                return Ok(ChoiceProbe::Open(test));
            }
        }
    }
    Err(a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY))
}

pub(super) enum ChoiceProbe {
    Pass,
    Fail(Pair),
    Open(Box<GainComparison>),
}

fn named(a: &mut Account, name: &[u8]) -> Result<Key, Fault> {
    a.text(name.len())?;
    Ok(Key {
        tag: Key::DECLARATION,
        bytes: name.to_vec(),
    })
}

fn chosen(a: &mut Account, name: &[u8], ideal: Fraction) -> Result<Choice, Fault> {
    Ok(Choice::Chosen {
        branch: named(a, name)?,
        ideal,
    })
}

/// The checked scalar declarations in the order of their tests (´tab:pnset:tests´). The band is a share of the old wall.
pub(in crate::epoch) struct Steps {
    pub(super) absolute: Number,
    pub(super) relative: Number,
    pub(super) band: Number,
    pub(super) own: Number,
    pub(super) margin: Number,
}

// D of (´alg:pnwidth:price´), in both directions from the old wall.
pub(super) fn largest_step(a: &mut Account, at: Place, w: &Number, caps: &Steps) -> Result<Number, Fault> {
    let absolute = Number::paid(caps.absolute.text(), a)?;
    let relative = product(at, w, &caps.relative, a)?;
    Ok(if order(at, &absolute, &relative, a)?.is_le() {
        absolute
    } else {
        relative
    })
}

/// Only for W=0, where the target is the floor and so never above the old wall. Both inclusive tests precede any step
/// (´alg:pnwidth:price´).
pub(super) fn choose_at_zero(a: &mut Account, w: &Number, wall: &Value, caps: &Steps) -> Result<Choice, Fault> {
    let floor = literal(a, WALL, "3/37")?;
    let error = difference(WALL, &floor, w, a)?;
    let edge = product(WALL, w, &caps.band, a)?;
    let low = negate(WALL, &edge, a)?;
    let lower = order(WALL, &low, &error, a)?.is_le();
    let upper = order(WALL, &error, &edge, a)?.is_le();
    if lower && upper {
        let ideal = a.keep(&wall.number)?;
        return chosen(a, b"hold", ideal);
    }
    let cap = difference(WALL, w, &largest_step(a, WALL, w, caps)?, a)?;
    if order(WALL, &cap, &floor, a)?.is_le() {
        chosen(a, b"floor", floor.into_fraction())
    } else {
        chosen(a, b"cap", cap.into_fraction())
    }
}

/// The choice under these causes, for the hand calculations (´conv:pnwidth:earlier´). The case says whether strength one has
/// passed, which the walk before decides in a call.
#[cfg(test)]
pub(in crate::epoch) fn choose(
    a: &mut Account,
    width: &Fraction,
    wall: &Value,
    c: &super::Causes,
    passed: bool,
) -> Result<Choice, Fault> {
    let steps = super::request::bounds(a, c)?;
    if width.0 == "0" {
        let w = read(WALL, &wall.number, a)?;
        return choose_at_zero(a, &w, wall, &steps);
    }
    let depth = c.standing_rules.depth.number.0.parse().unwrap();
    decide(
        a,
        depth,
        width,
        wall,
        false,
        if passed { Direction::Down } else { Direction::Up },
        &steps,
    )
}

/// T=1/(2mSW), from the width alone, whatever strength the fence has selected (´alg:pnwidth:four-factor´).
pub(in crate::epoch) fn target(a: &mut Account, depth: usize, margin: &Number, width: &Number) -> Result<Number, Fault> {
    let reciprocal = literal(a, WALL, if depth == 1 { "1/2" } else { "4/15" })?;
    let scale = quotient(WALL, &reciprocal, margin, a)?;
    quotient(WALL, &scale, width, a)
}

/// The fence has settled one side of the band. After a pass only the rows from the lower edge down remain. After a failure a
/// pass at H proves the hold, unless the band is so small that a straddle at the wall leaves L open (´arg:pnwidth:upper´).
/// The last question stands at the cap, or at the floor where the cap reaches it (´tab:pnwidth:probe´). Only Exact needs its
/// failure as evidence (´alg:pnwidth:show´). Grid uses the proved direction and T.
pub(in crate::epoch) fn decide(
    a: &mut Account,
    depth: usize,
    width: &Fraction,
    wall: &Value,
    exact: bool,
    mut direction: Direction,
    caps: &Steps,
) -> Result<Choice, Fault> {
    let width = read(WALL, width, a)?;
    let target = target(a, depth, &caps.margin, &width)?;
    let w = read(WALL, &wall.number, a)?;
    let reach = product(WALL, &w, &caps.band, a)?;
    if matches!(direction, Direction::Up) {
        let edge = sum(WALL, &w, &reach, a)?;
        match probe(a, &edge, Relation::LessEqual, &target, &wall.boundary)? {
            ChoiceProbe::Open(test) => return Ok(Choice::Undecided(Comparison::Gain(test))),
            ChoiceProbe::Pass => {
                // From 2⁻²⁸ on a pass at H settles L too.
                let least = literal(a, WALL, "1/268435456")?;
                if order(WALL, &caps.band, &least, a)?.is_ge() {
                    let ideal = a.keep(&wall.number)?;
                    return chosen(a, b"hold", ideal);
                }
                direction = Direction::Down;
            }
            ChoiceProbe::Fail(_) => {}
        }
    }
    let (reached, floor) = match direction {
        Direction::Up => (Relation::GreaterEqual, None),
        Direction::Down => (Relation::LessEqual, Some(literal(a, WALL, "3/37")?)),
    };
    if let Some(lowest) = &floor {
        let edge = difference(WALL, &w, &reach, a)?;
        // L on the floor or below it holds without a gain (´tab:pnwidth:probe´).
        let test = if order(WALL, &edge, lowest, a)?.is_le() {
            ChoiceProbe::Pass
        } else {
            probe(a, &edge, Relation::GreaterEqual, &target, &wall.boundary)?
        };
        match test {
            ChoiceProbe::Open(test) => return Ok(Choice::Undecided(Comparison::Gain(test))),
            ChoiceProbe::Pass => {
                let ideal = a.keep(&wall.number)?;
                return chosen(a, b"hold", ideal);
            }
            ChoiceProbe::Fail(_) => {}
        }
    }
    let step = largest_step(a, WALL, &w, caps)?;
    let clipped = order(WALL, &step, &reach, a)?.is_le();
    let mut end = match direction {
        Direction::Up => sum(WALL, &w, &step, a)?,
        Direction::Down => difference(WALL, &w, &step, a)?,
    };
    let mut branch: &[u8] = b"cap";
    if !clipped {
        if let Some(floor) = floor
            && order(WALL, &end, &floor, a)?.is_le()
        {
            end = floor;
            branch = b"floor";
        }
        match probe(a, &end, reached.clone(), &target, &wall.boundary)? {
            ChoiceProbe::Open(test) => return Ok(Choice::Undecided(Comparison::Gain(test))),
            ChoiceProbe::Fail(ends) if exact => {
                a.row::<GainComparison>()?;
                let (end, target) = (end.into_fraction(), target.into_fraction());
                let test = dated(a, &wall.boundary, end, reached, target, ends, Verdict::Fail)?;
                return Ok(Choice::Undecided(Comparison::Gain(test)));
            }
            ChoiceProbe::Fail(_) => {
                return Ok(Choice::Inverse {
                    branch: named(a, b"inverse")?,
                    direction,
                    target: target.into_fraction(),
                });
            }
            ChoiceProbe::Pass => {}
        }
    }
    chosen(a, branch, end.into_fraction())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::{Limits, Phase};
    use crate::epoch::values::Operation;

    fn open() -> Account {
        let limits = Limits {
            storage: 1 << 20,
            work: 1_000_000_000,
            ..Limits::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        a.phase(Phase::Production);
        a
    }

    fn pair(low: &str, high: &str) -> Pair {
        Pair {
            lower: Fraction(low.into()),
            upper: Fraction(high.into()),
        }
    }

    /// Claim: Only gain goes to the grid, with zero retained and each exact point fixed.
    /// Evidence: At spacing 1/4, 7/5 lies between 5/4 and 3/2. Nearest rounding loses the low end,
    /// and adding a step unconditionally moves the exact high end. These supplied ends test no gain law.
    /// (´alg:pnwidth:compare´) (´alg:pninside:precision´) ´claim:pnwidth:producer-gain-grid´
    /// ´test:unit:price-gain-grid´
    #[test]
    fn price_gain_grid() {
        for (ends, expected) in [
            (pair("-1/8", "1/8"), pair("0", "1/4")),
            (pair("7/5", "3/2"), pair("5/4", "3/2")),
            (pair("1/2", "5/8"), pair("1/2", "3/4")),
        ] {
            assert_eq!(rounded(&mut open(), &ends, "1/4").unwrap(), expected);
        }
    }

    /// Claim: A gain that cannot be right stops at the wall, neither as a verdict nor at the fence.
    /// Evidence: Without the comparison of its ends [2,0] would pass both tests at one. The rounding shared with the
    /// fence refuses an upper end below zero and would name `Epoch.fence` if it kept a place of its own. Real gains
    /// are ordered and positive, so only supplied ends show either.
    /// (´alg:pnwidth:adjacent´) (´tab:pnwidth:delivery´) ´claim:pnwidth:producer-impossible-gain´
    /// ´test:unit:price-impossible-gain´
    #[test]
    fn price_impossible_gain() {
        let mut a = open();
        let target = literal(&mut a, WALL, "1").unwrap();
        for relation in [Relation::LessEqual, Relation::GreaterEqual] {
            let inverted = compare(&mut a, Some(&pair("2", "0")), &relation, &target, 32).unwrap_err();
            assert_eq!(inverted, a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY));
        }
        let negative = rounded(&mut a, &pair("-1/2", "-1/4"), "1/4").unwrap_err();
        assert_eq!(negative, a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY));
    }
}
