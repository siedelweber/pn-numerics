//! Evaluate's own way to the nearest allowed price: halving between two neighbours (´alg:pnwidth:halve´).
//! The branch has proved the inverse, and the fence has reserved the gain scratch (´cond:pnwidth:halve´).

use super::super::grid::{Direction, Halving, Inverse, Search};
use super::producer::{Number, difference, order, product, quotient, read, sum};
use super::{Account, Comparison, Fault, FaultKind, Fraction, Input, Key, Place, Relation, literal, place};
use super::{price, price::ChoiceProbe};

/// Only a split and its question stand here (´tab:pnwidth:cut´).
const WALL: Place = place(Input, "Present.w");
/// Everything else on the grid, a test of its ends included (´alg:pnwidth:grid´).
const GRID: Place = place(Input, "Controller.next-representation");

/// Origin and quantum in price units, with the numeraire of the same boundary (´alg:pnwidth:grid´).
struct Grid {
    origin: Number,
    quantum: Number,
    unit: Number,
}

impl Grid {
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
        return Err(a.fault(FaultKind::BackendFailure, WALL, "identity"));
    }
    let j = sum(WALL, low, k, a)?;
    if order(WALL, low, &j, a)?.is_gt() || order(WALL, &j, high, a)?.is_ge() {
        return Err(a.fault(FaultKind::BackendFailure, WALL, "identity"));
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
            ChoiceProbe::Fail => false,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::{Phase, Usage};
    use crate::epoch::values::Operation;

    /// Claim: An offset that is no integer or leaves the interval stops at the wall, and zero passes.
    /// Evidence: On [0,1] the offset 1/2 satisfies both orders, so only the look at its denominator refuses it. The
    /// offset one would leave the upper half empty and the lower one as it was, and −1 starts below the interval. Exact
    /// halving yields none of them, so no case that enters at the search can show these stops.
    /// (´alg:pnwidth:halve´) (´verif:pnwidth:cut-limits´) ´claim:pnwidth:producer-split-guard´
    /// ´test:unit:split-rejects-fraction-and-upper-endpoint´
    #[test]
    fn split_rejects_fraction_and_upper_endpoint() {
        let limits = Usage {
            storage: 1 << 20,
            work: 1_000_000_000,
            ..Usage::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        a.phase(Phase::Production);
        let low = literal(&mut a, WALL, "0").unwrap();
        let high = literal(&mut a, WALL, "1").unwrap();
        for offset in ["1/2", "1", "-1"] {
            let k = literal(&mut a, WALL, offset).unwrap();
            let fault = split(&mut a, &low, &high, &k).unwrap_err();
            assert_eq!(fault, a.fault(FaultKind::BackendFailure, WALL, "identity"), "k={offset}");
        }
        assert_eq!(split(&mut a, &low, &high, &low).unwrap(), low);
    }
}
