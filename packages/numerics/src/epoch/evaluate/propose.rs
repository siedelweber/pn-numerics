//! Standing proposes a point after the fence has passed and checks the outgoing Trial (´alg:pnwidth:goal´).

use std::cmp::Ordering::{self, Greater, Less};

use super::super::values::{Cell, Pair, TrialRow};
use super::digits::{Powers, identity};
use super::fence::{exhausted, outward};
use super::hop::{Mass, pass};
use super::producer::{Number, difference, order, quotient, sum};
use super::scores::{Roots, Score, bases, tilt};
use super::{
    Account, Epoch, Fault, FaultKind, Fraction, Image, Key, Measure, Phase, Place, Quantity, RangeSupport, place, recover, rows,
};

const AT: Place = place(Epoch, "Epoch.trial");

/// Frozen inputs in Actor order, except cells in order of first act (´alg:pnwidth:bases´).
pub(in crate::epoch) struct Map<'a> {
    pub(in crate::epoch) actors: &'a [&'a Key],
    pub(in crate::epoch) cells: &'a [&'a Cell],
    pub(in crate::epoch) masses: &'a [Mass<'a>],
    pub(in crate::epoch) u: &'a Fraction,
    pub(in crate::epoch) wall: &'a Fraction,
}

// Only the bases survive a correction at the same precision (´conv:pnwidth:proof´).
fn image(
    a: &mut Account,
    map: &Map<'_>,
    b: u32,
    point: &[Fraction],
    base: &mut Option<Vec<Score>>,
) -> Result<Option<Vec<Pair>>, Fault> {
    a.visit()?;
    let mut p = Powers::new(map.actors.len() + map.cells.len());
    if base.is_none() {
        *base = bases(a, &mut p, b, map.actors, map.cells)?;
    }
    let Some(scores) = base else { return Ok(None) };
    let Some(scores) = tilt(a, &mut p, b, scores, map.wall, point, &mut Roots::default())? else {
        return Ok(None);
    };
    ordered(a, &scores)?;
    let raw = pass(a, &mut p, b, map.u, map.masses, &scores)?;
    let mut pairs = rows::<Pair>(a, raw.len())?;
    for row in raw {
        a.visit()?;
        pairs.push(row.image.into_pair());
    }
    Ok(Some(pairs))
}

fn ordered(a: &mut Account, scores: &[Score]) -> Result<(), Fault> {
    // The hop consumes a prefix per source. A late score would be lost (´alg:pnwidth:pass´).
    for pair in scores.windows(2) {
        a.visit()?;
        a.order(1, size_of::<(usize, usize)>())?;
        if (pair[0].from, pair[0].to) >= (pair[1].from, pair[1].to) {
            return Err(identity(a));
        }
    }
    Ok(())
}

/// The point and the clipped image go out. The ranges recovered from them contain that image, and the outgoing check
/// compares its own with them (´alg:pnwidth:goal´).
#[derive(Debug, PartialEq)]
pub(in crate::epoch) struct Accepted {
    pub(in crate::epoch) point: Vec<Fraction>,
    pub(in crate::epoch) image: Vec<Pair>,
    pub(in crate::epoch) ranges: Vec<Pair>,
}

/// A correction owns its coordinates because the discarded pass need not survive (´alg:pnwidth:correct´).
#[derive(Debug, PartialEq)]
pub(in crate::epoch) enum Step {
    Accepted(Accepted),
    Again { b: u32, nth: u32, point: Vec<Fraction> },
}

/// Intersect only after a complete pass. Disjoint supports contradict (´alg:pnwidth:clip´).
pub(in crate::epoch) fn clip(a: &mut Account, hulls: &[Pair], raw: &[Pair]) -> Result<Vec<Pair>, Fault> {
    let zero = Number::paid("0", a)?;
    let mut image = rows::<Pair>(a, hulls.len())?;
    for (hull, pair) in hulls.iter().zip(raw) {
        a.visit()?;
        image.push(recover::intersect(a, hull, pair, &zero)?);
    }
    Ok(image)
}

// The first search proves the lower neighbour. One step more gives the other unless the point was exact.
// At a tie the lower index is even precisely when dividing by twice the step leaves an integer (´alg:pnwidth:middle´).
fn nearest(a: &mut Account, x: &Number, t: &Number, two: &Number) -> Result<Number, Fault> {
    let lo = outward(a, AT, x, t, false)?;
    let down = difference(AT, x, &lo, a)?;
    if a.equal(down.text().as_bytes(), b"0")? {
        return Ok(lo);
    }
    let hi = sum(AT, &lo, t, a)?;
    let up = difference(AT, &hi, x, a)?;
    let cmp = order(AT, &down, &up, a)?;
    if cmp.is_eq() {
        let index = quotient(AT, &quotient(AT, &lo, t, a)?, two, a)?;
        a.order(1, index.text().len())?;
        return Ok(if index.text().contains('/') { hi } else { lo });
    }
    Ok(if cmp.is_lt() { lo } else { hi })
}

fn bound(a: &mut Account, x: Number, end: &Fraction, outside: Ordering) -> Result<Number, Fault> {
    let edge = Number::paid(&end.0, a)?;
    let cmp = order(AT, &x, &edge, a)?;
    Ok(if cmp == outside { edge } else { x })
}

/// Add before halving, even when the sum may exceed the exact limit (´verif:pnwidth:correct´). The hull comes after the
/// rounding, so every point lies in it (´alg:pnwidth:middle´).
pub(in crate::epoch) fn middle(a: &mut Account, bits: u32, ends: &[Pair], hulls: &[Pair]) -> Result<Vec<Fraction>, Fault> {
    let step = match bits {
        32 => "1/4294967296",
        64 => "1/18446744073709551616",
        _ => return Err(identity(a)),
    };
    let t = Number::paid(step, a)?;
    let two = Number::paid("2", a)?;
    let mut point = rows::<Fraction>(a, ends.len())?;
    for (pair, hull) in ends.iter().zip(hulls) {
        a.visit()?;
        let total = sum(AT, &Number::paid(&pair.lower.0, a)?, &Number::paid(&pair.upper.0, a)?, a)?;
        let mid = quotient(AT, &total, &two, a)?;
        let rounded = nearest(a, &mid, &t, &two)?;
        let raised = bound(a, rounded, &hull.lower, Less)?;
        point.push(bound(a, raised, &hull.upper, Greater)?.into_fraction());
    }
    Ok(point)
}

// Equality meets either target. End the scan on the first miss (´alg:pnwidth:goal´), (´alg:pnwidth:correct´).
fn narrow(a: &mut Account, pairs: &[Pair], limit: &str) -> Result<bool, Fault> {
    let goal = Number::paid(limit, a)?;
    for pair in pairs {
        a.visit()?;
        let width = difference(AT, &Number::paid(&pair.upper.0, a)?, &Number::paid(&pair.lower.0, a)?, a)?;
        if order(AT, &width, &goal, a)?.is_gt() {
            return Ok(false);
        }
    }
    Ok(true)
}

// Borrow rather than copy all three supports for the two recovery scans (´alg:pnwidth:radii´).
fn reduce<'a>(
    a: &mut Account,
    q: &Fraction,
    hulls: &[Pair],
    point: impl Iterator<Item = &'a Fraction>,
    image: &[Pair],
) -> Result<Vec<Pair>, Fault> {
    let mut people = rows(a, hulls.len())?;
    for ((h, x), y) in hulls.iter().zip(point).zip(image) {
        a.visit()?;
        people.push((h, x, y));
    }
    Ok(recover(a, q, &people)?.1)
}

fn unchanged<T: Measure>(a: &mut Account, old: &[T], new: &[T]) -> Result<bool, Fault> {
    if old.len() != new.len() {
        return Ok(false);
    }
    for (x, y) in old.iter().zip(new) {
        a.visit()?;
        if !a.same(x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

// The private step borrows the old point, even when it must return it (´conv:pnwidth:proof´).
fn retain(a: &mut Account, point: &[Fraction]) -> Result<Vec<Fraction>, Fault> {
    let mut saved = rows(a, point.len())?;
    for x in point {
        a.visit()?;
        saved.push(a.keep(x)?);
    }
    Ok(saved)
}

/// The last image can still pass. Only a miss needs another midpoint (´alg:pnwidth:correct´).
pub(in crate::epoch) fn step(
    a: &mut Account,
    b: u32,
    nth: u32,
    q: &Fraction,
    hulls: &[Pair],
    point: &[Fraction],
    raw: Option<&[Pair]>,
) -> Result<Step, Fault> {
    let Some(raw) = raw else {
        if b == 80 || nth == 33 {
            return Err(exhausted(a, place(Epoch, "Epoch.expression")));
        }
        let point = retain(a, point)?;
        let nth = nth + 1;
        return Ok(Step::Again { b: 80, nth, point });
    };
    let image = clip(a, hulls, raw)?;
    let ranges = reduce(a, q, hulls, point.iter(), &image)?;
    if narrow(a, &ranges, "1/1048576")? {
        let point = retain(a, point)?;
        return Ok(Step::Accepted(Accepted { point, image, ranges }));
    }
    if nth == 33 {
        return Err(exhausted(a, AT));
    }
    let next = middle(a, 64, &image, hulls)?;
    if b == 80 && unchanged(a, point, &next)? {
        return Err(exhausted(a, AT));
    }
    let b = if b == 48 && narrow(a, &image, "1/33554432")? { 48 } else { 80 };
    let nth = nth + 1;
    Ok(Step::Again { b, nth, point: next })
}

/// Start at the projected hull midpoints, without an unproved update (´alg:pnwidth:proof´). Here q is the upper end of a fence
/// that passed. Nothing below tests it, and above 5/4 a negative radius would shrink the ranges (´alg:pnwidth:radii´).
pub(in crate::epoch) fn propose(a: &mut Account, map: &Map<'_>, hulls: &[Pair], q: &Fraction) -> Result<Accepted, Fault> {
    // All later scans pair these lists by position. Somebody missing from one would drop out of the proof unseen, and scores of
    // a source without a mass would be lost in the hop (´alg:pnwidth:pass´).
    if map.masses.len() != map.actors.len() || hulls.len() != map.actors.len() {
        return Err(identity(a));
    }
    let mut point = middle(a, 32, hulls, hulls)?;
    let mut base = None;
    let (mut b, mut nth) = (48, 1);
    loop {
        let raw = image(a, map, b, &point, &mut base)?;
        match step(a, b, nth, q, hulls, &point, raw.as_deref())? {
            Step::Accepted(proof) => return Ok(proof),
            Step::Again {
                b: bits,
                nth: count,
                point: update,
            } => {
                if bits != b {
                    base = None;
                }
                (b, nth, point) = (bits, count, update);
            }
        }
    }
}

/// Both ends travel even at equality (´def:pnwidth:trial-rows´). A person without a point or an image leaves a row out, which
/// the outgoing check refuses.
pub(in crate::epoch) fn trial(a: &mut Account, now: &Key, actors: &[&Key], accepted: &Accepted) -> Result<Image, Fault> {
    let mut result = rows::<TrialRow>(a, actors.len())?;
    for ((actor, point), pair) in actors.iter().zip(&accepted.point).zip(&accepted.image) {
        a.visit()?;
        let actor = a.keep(*actor)?;
        let number = a.keep(point)?;
        result.push(TrialRow {
            actor,
            point: a.value(&Quantity::Ratio, now, now, number)?,
            range: RangeSupport {
                quantity: Quantity::Ratio,
                boundary: a.keep(now)?,
                vintage: a.keep(now)?,
                lower: a.keep(&pair.lower)?,
                upper: a.keep(&pair.upper)?,
            },
        });
    }
    Ok(Image::Trial(result))
}

/// Compare each row with the accepted pass before its numbers enter the second recovery (´alg:pnwidth:trial-copy´).
pub(in crate::epoch) fn outgoing(
    a: &mut Account,
    now: &Key,
    actors: &[&Key],
    q: &Fraction,
    hulls: &[Pair],
    accepted: &Accepted,
    image: &Image,
) -> Result<(), Fault> {
    a.phase(Phase::Verification);
    a.visit()?;
    let Image::Trial(data) = image else { return Err(identity(a)) };
    let people = actors.len();
    if [data.len(), hulls.len(), accepted.point.len(), accepted.image.len()] != [people; 4] {
        return Err(identity(a));
    }
    let mut pairs = rows::<Pair>(a, people)?;
    for (((actor, row), point), pair) in actors.iter().zip(data).zip(&accepted.point).zip(&accepted.image) {
        a.visit()?;
        let (x, y) = (&row.point, &row.range);
        if !a.same(*actor, &row.actor)?
            || !a.same(&x.quantity, &Quantity::Ratio)?
            || !a.same(&x.boundary, now)?
            || !a.same(&x.vintage, now)?
            || !a.same(&x.number, point)?
            || !a.same(&y.quantity, &Quantity::Ratio)?
            || !a.same(&y.boundary, now)?
            || !a.same(&y.vintage, now)?
            || !a.same(&y.lower, &pair.lower)?
            || !a.same(&y.upper, &pair.upper)?
        {
            return Err(identity(a));
        }
        pairs.push(Pair {
            lower: a.keep(&y.lower)?,
            upper: a.keep(&y.upper)?,
        });
    }
    let points = data.iter().map(|row| &row.point.number);
    let ranges = reduce(a, q, hulls, points, &pairs)?;
    if !unchanged(a, &ranges, &accepted.ranges)? {
        return Err(a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.anchor"), "identity"));
    }
    a.phase(Phase::Production);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Usage, fixtures::key, values::Operation};

    /// Claim: An image refuses a late score, which the hop would lose without a stop.
    /// Evidence: Two people who send everything home have the image one each and need no activation. With both home scores
    /// repeated behind them each source still finds its row, so the hop alone would give the same images and leave two scores
    /// over. Reversed scores would not show a missing test, because the hop refuses an empty row itself.
    /// (´alg:pnwidth:pass´) ´claim:pnwidth:ordered-sources´
    /// ´test:unit:late-source-stops-before-pass´
    #[test]
    fn late_source_stops_before_pass() {
        let limits = Usage {
            storage: 1 << 20,
            work: 1 << 30,
            ..Usage::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        let [x, y] = ["A", "B"].map(|s| key(Key::ACTOR, s));
        let one = Fraction("1".into());
        let person = || Mass {
            balance: &one,
            count: &one,
            emission: &one,
        };
        let map = Map {
            actors: &[&x, &y],
            cells: &[],
            masses: &[person(), person()],
            u: &one,
            wall: &one,
        };
        let point = [one.clone(), one.clone()];
        let mut base = None;
        let pairs = image(&mut a, &map, 48, &point, &mut base).unwrap().unwrap();
        assert_eq!(pairs.len(), 2);
        assert!(pairs.iter().all(|pair| pair.lower == one && pair.upper == one));
        let late = bases(&mut a, &mut Powers::new(2), 48, map.actors, &[]).unwrap().unwrap();
        base.as_mut().unwrap().extend(late);
        assert_eq!(image(&mut a, &map, 48, &point, &mut base).unwrap_err(), identity(&a));
    }
}
