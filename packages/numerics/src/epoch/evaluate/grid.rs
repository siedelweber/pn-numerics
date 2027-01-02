//! Evaluate's own way to the nearest allowed price (´alg:pnwidth:grid´): the indices between the old wall and the end
//! of the step, then at an inverse a halving between two neighbours (´alg:pnwidth:halve´). The branch is proved before,
//! and for an inverse the fence has reserved the gain scratch (´cond:pnwidth:halve´).

use super::super::grid::{Branch, Direction, Halving, Inverse, Search, Selection, Winner};
use super::super::values::{Metric, Tested};
use super::producer::{Number, difference, negate, order, product, quotient, read, sum};
use super::{Account, Comparison, Fault, FaultKind, Fraction, Input, Key, Place, Quantity, Relation, Verdict, literal, place};
use super::{fence, price, price::ChoiceProbe, standing};
use crate::epoch::reason::Reason;

/// Only a split and its question stand here (´tab:pnwidth:cut´).
const WALL: Place = place(Input, "present.wall");
/// Everything else on the grid, a test of its ends included (´alg:pnwidth:grid´).
const GRID: Place = place(Input, "controller.next_representation");

/// Origin and quantum in price units, with the numeraire of the same boundary (´alg:pnwidth:grid´).
struct Grid {
    origin: Number,
    quantum: Number,
    unit: Number,
}

impl Grid {
    // In Wall both count in walls and take the numeraire, the origin first (´alg:pnwidth:grid´).
    fn new(a: &mut Account, q: &Selection<'_>) -> Result<Self, Fault> {
        let unit = read(GRID, &q.numeraire.number, a)?;
        let mut price = |field: &Fraction| {
            let n = read(GRID, field, a)?;
            match q.metric {
                Metric::Price => Ok(n),
                Metric::Wall => product(GRID, &n, &unit, a),
            }
        };
        let origin = price(q.origin)?;
        let quantum = price(q.quantum)?;
        Ok(Self { origin, quantum, unit })
    }

    // The index at a wall, rounded up or down. A negative one is rounded by its magnitude, so up and down change places
    // (´alg:pnwidth:indices´).
    fn index(&self, a: &mut Account, wall: &Number, up: bool) -> Result<Number, Fault> {
        let price = product(GRID, &self.unit, wall, a)?;
        let offset = difference(GRID, &price, &self.origin, a)?;
        let x = quotient(GRID, &offset, &self.quantum, a)?;
        let one = literal(a, GRID, "1")?;
        if order(GRID, &x, &literal(a, GRID, "0")?, a)?.is_lt() {
            let magnitude = negate(GRID, &x, a)?;
            let rounded = fence::outward(a, GRID, &magnitude, &one, !up)?;
            negate(GRID, &rounded, a)
        } else {
            fence::outward(a, GRID, &x, &one, up)
        }
    }

    // Price and wall at an index or halfway between two. Only the sum with the origin has to be positive
    // (´alg:pnwidth:halve´).
    fn pair(&self, a: &mut Account, at: Place, index: &Number) -> Result<(Number, Number), Fault> {
        let offset = product(at, &self.quantum, index, a)?;
        let price = sum(at, &self.origin, &offset, a)?;
        let wall = quotient(at, &price, &self.unit, a)?;
        Ok((price, wall))
    }
}

// An integer prints without a slash. A fraction can satisfy both orders, so look at the denominator first. The orders make
// either half smaller than the interval (´alg:pnwidth:halve´).
fn split(a: &mut Account, low: &Number, high: &Number, k: &Number) -> Result<Number, Fault> {
    if k.text().contains('/') {
        return Err(a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY));
    }
    let j = sum(WALL, low, k, a)?;
    if order(WALL, low, &j, a)?.is_gt() || order(WALL, &j, high, a)?.is_ge() {
        return Err(a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY));
    }
    Ok(j)
}

// The visit also pays for recognizing the denominator, which is one or two (´alg:pnwidth:cut´).
fn neighbours(a: &mut Account, low: &Number, high: &Number) -> Result<(Number, Number), Fault> {
    a.visit()?;
    let gap = difference(WALL, high, low, a)?;
    let r = quotient(WALL, &gap, &literal(a, WALL, "2")?, a)?;
    let k = if r.text().ends_with("/2") {
        difference(WALL, &r, &literal(a, WALL, "1/2")?, a)?
    } else {
        r
    };
    let j = split(a, low, high, &k)?;
    let next = sum(WALL, &j, &literal(a, WALL, "1")?, a)?;
    Ok((j, next))
}

// A pass keeps the half toward the old wall, equality included (´tab:pnwidth:halve´). Each question starts at the first
// precision and leaves nothing behind but an overlap at the last one, which ends the search (´conv:pnwidth:cuts´).
fn search(
    a: &mut Account,
    grid: &Grid,
    mut low: Number,
    mut high: Number,
    inverse: Inverse<'_>,
    boundary: &Key,
) -> Result<Search<Number>, Fault> {
    let target = read(WALL, inverse.target, a)?;
    while order(GRID, &low, &high, a)?.is_lt() {
        let (j, next) = neighbours(a, &low, &high)?;
        let middle = sum(WALL, &j, &literal(a, WALL, "1/2")?, a)?;
        let (_, x) = grid.pair(a, WALL, &middle)?;
        let relation = match inverse.direction {
            Direction::Up => Relation::LessEqual,
            Direction::Down => Relation::GreaterEqual,
        };
        let passed = match price::probe(a, &x, relation, &target, boundary)? {
            ChoiceProbe::Pass => true,
            ChoiceProbe::Fail(_) => false,
            ChoiceProbe::Open(test) => {
                a.row::<Comparison>()?;
                return Ok(Search::Ended(Comparison::Gain(test)));
            }
        };
        if passed == (inverse.direction == Direction::Up) {
            high = j;
        } else {
            low = next;
        }
    }
    Ok(Search::Chosen(low))
}

/// The search alone on a grid already in price units (´cond:pnwidth:halve´). One index is the answer without a question.
pub(in crate::epoch) fn halve(a: &mut Account, question: &Halving<'_>) -> Result<Search<Fraction>, Fault> {
    let grid = Grid {
        origin: read(GRID, question.origin, a)?,
        quantum: read(GRID, question.quantum, a)?,
        unit: read(GRID, question.numeraire, a)?,
    };
    let low = read(GRID, &question.indices.lower, a)?;
    let high = read(GRID, &question.indices.upper, a)?;
    Ok(match search(a, &grid, low, high, question.inverse, question.boundary)? {
        Search::Chosen(index) => Search::Chosen(index.into_fraction()),
        Search::Ended(test) => Search::Ended(test),
    })
}

// The lowest and the highest eligible wall and whether the ideal lies above the old one, which is always the other end
// (´alg:pnwidth:grid´). A hold, a cap and a floor are themselves the far end. Only an inverse still needs its step.
fn bounds(a: &mut Account, q: &Selection<'_>, caps: &price::Steps) -> Result<(Number, Number, bool), Fault> {
    let old = read(GRID, &q.wall.number, a)?;
    let far = match q.branch {
        Branch::Rational { ideal } => read(GRID, ideal, a)?,
        Branch::Inverse(inverse) => {
            let step = price::largest_step(a, GRID, &old, caps)?;
            match inverse.direction {
                Direction::Up => sum(GRID, &old, &step, a)?,
                Direction::Down => {
                    let end = difference(GRID, &old, &step, a)?;
                    let floor = literal(a, GRID, "3/37")?;
                    if order(GRID, &end, &floor, a)?.is_lt() { floor } else { end }
                }
            }
        }
    };
    Ok(if order(GRID, &far, &old, a)?.is_lt() {
        (far, old, false)
    } else {
        (old, far, true)
    })
}

// The comparison l ≤ h that failed, dated like the price that it rules out (´alg:pnwidth:select´). Both indices are paid
// and move in (´conv:pnwidth:cuts´).
fn empty(a: &mut Account, next: &Key, low: Number, high: Number) -> Result<Comparison, Fault> {
    a.row::<Comparison>()?;
    Ok(Comparison::Tested(Tested {
        subject: None,
        left: standing::point(a, next, &Quantity::Ratio, low)?,
        relation: Relation::LessEqual,
        right: standing::point(a, next, &Quantity::Ratio, high)?,
        verdict: Verdict::Fail,
    }))
}

/// The nearest allowed price to the ideal, or the one comparison that rules it out or leaves it open
/// (´alg:pnwidth:select´). At a hold, a cap or a floor the ideal is an end of the interval, so the last index toward it
/// wins without a question (´arg:pnwidth:nearest´).
pub(in crate::epoch) fn select(a: &mut Account, q: &Selection<'_>, caps: &price::Steps) -> Result<Search<Winner>, Fault> {
    let grid = Grid::new(a, q)?;
    let (bottom, top, up) = bounds(a, q, caps)?;
    let low = grid.index(a, &bottom, true)?;
    let high = grid.index(a, &top, false)?;
    if order(GRID, &low, &high, a)?.is_gt() {
        return Ok(Search::Ended(empty(a, &q.numeraire.boundary, low, high)?));
    }
    let index = match q.branch {
        Branch::Rational { .. } if up => high,
        Branch::Rational { .. } => low,
        Branch::Inverse(inverse) => match search(a, &grid, low, high, inverse, &q.wall.boundary)? {
            Search::Chosen(index) => index,
            Search::Ended(test) => return Ok(Search::Ended(test)),
        },
    };
    let (price, wall) = grid.pair(a, GRID, &index)?;
    Ok(Search::Chosen(Winner {
        index: index.into_fraction(),
        price: price.into_fraction(),
        wall: wall.into_fraction(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::{Limits, Phase};
    use crate::epoch::values::Operation;

    /// Claim: An offset that is no integer or leaves the interval stops at the wall, and zero passes.
    /// Evidence: On [0,1] the offset 1/2 satisfies both orders, so only the look at its denominator refuses it. The
    /// offset one would leave the upper half empty and the lower one as it was, and −1 starts below the interval. Exact
    /// halving yields none of them, so no case that enters at the search can show these stops.
    /// (´alg:pnwidth:halve´) (´verif:pnwidth:cut-limits´) ´claim:pnwidth:producer-split-guard´
    /// ´test:unit:split-rejects-fraction-and-upper-endpoint´
    #[test]
    fn split_rejects_fraction_and_upper_endpoint() {
        let limits = Limits {
            storage: 1 << 20,
            work: 1_000_000_000,
            ..Limits::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        a.phase(Phase::Production);
        let low = literal(&mut a, WALL, "0").unwrap();
        let high = literal(&mut a, WALL, "1").unwrap();
        for offset in ["1/2", "1", "-1"] {
            let k = literal(&mut a, WALL, offset).unwrap();
            let fault = split(&mut a, &low, &high, &k).unwrap_err();
            assert_eq!(
                fault,
                a.fault(FaultKind::BackendFailure, WALL, Reason::IDENTITY),
                "k={offset}"
            );
        }
        assert_eq!(split(&mut a, &low, &high, &low).unwrap(), low);
    }
}
