//! Check's private choice of a price on a grid (´alg:pnwidth:grid´) and, for an inverse, its search by halving
//! (´cond:pnwidth:halve´).

use super::super::arithmetic::verifier::{difference, negate, order, product, quotient, read, sum};
use super::super::grid::{Branch, Cuts, Direction, Halving, Inverse, Search, Selection, Winner};
use super::super::values::{Key, Metric, Tested};
use super::fence::outward;
use super::price::{Limits, distance};
use super::{
    Account, Check, Checked, Comparison, Fraction, Number, Relation, Verdict, computed, field, literal, mistake, number,
};

/// Even a bad offset must leave no way to repeat a split (´alg:pnwidth:halve´).
fn guarded(account: &mut Account, low: &Number, high: &Number, offset: &Number) -> Checked<Number> {
    let place = field("present.wall");
    if offset.text().contains('/') {
        return Err(mistake(account, place));
    }
    let j = sum(place, low, offset, account)?;
    if order(place, low, &j, account)?.is_gt() || order(place, &j, high, account)?.is_ge() {
        return Err(mistake(account, place));
    }
    Ok(j)
}

/// Split the distance, which stays nonnegative even across the origin (´alg:pnwidth:halve´).
fn split(account: &mut Account, low: &Number, high: &Number) -> Checked<(Number, Number, Number)> {
    let place = field("present.wall");
    account.visit()?;
    let gap = difference(place, high, low, account)?;
    let two = literal(account, place, "2")?;
    let radius = quotient(place, &gap, &two, account)?;
    let half = literal(account, place, "1/2")?;
    let offset = if radius.text().ends_with("/2") {
        difference(place, &radius, &half, account)?
    } else {
        radius
    };
    let j = guarded(account, low, high, &offset)?;
    let one = literal(account, place, "1")?;
    let next = sum(place, &j, &one, account)?;
    let middle = sum(place, &j, &half, account)?;
    Ok((j, next, middle))
}

impl Check {
    /// The search alone, on operands that are proved already (´cond:pnwidth:halve´).
    pub(in crate::epoch) fn halve(&mut self, question: &Halving<'_>) -> Checked<Search<(Fraction, Cuts)>> {
        let place = field("present.wall");
        let account = &mut self.account;
        let low = read(place, &question.indices.lower, account)?;
        let high = read(place, &question.indices.upper, account)?;
        let origin = read(place, question.origin, account)?;
        let quantum = read(place, question.quantum, account)?;
        let unit = read(place, question.numeraire, account)?;
        let grid = Prices { origin, quantum, unit };
        Ok(match self.search(&grid, question.boundary, question.inverse, low, high)? {
            Search::Chosen((index, cuts)) => Search::Chosen((index.into_fraction(), cuts)),
            Search::Ended(proof) => Search::Ended(proof),
        })
    }

    /// Keep the proofs local until the price and wall can both be recovered (´conv:pnwidth:cuts´).
    fn search(
        &mut self,
        grid: &Prices,
        boundary: &Key,
        inverse: Inverse<'_>,
        mut low: Number,
        mut high: Number,
    ) -> Checked<Search<(Number, Cuts)>> {
        let place = field("present.wall");
        let account = &mut self.account;
        let mut cuts = Cuts::default();
        if order(place, &low, &high, account)?.is_eq() {
            return Ok(Search::Chosen((low, cuts)));
        }

        let target = read(place, inverse.target, account)?;
        loop {
            let account = &mut self.account;
            let (j, next, middle) = split(account, &low, &high)?;
            let shift = product(place, &grid.quantum, &middle, account)?;
            let price = sum(place, &grid.origin, &shift, account)?;
            let wall = quotient(place, &price, &grid.unit, account)?;

            // A pass keeps the side toward the old wall, including contact (´tab:pnwidth:halve´).
            let up = inverse.direction == Direction::Up;
            let relation = if up { Relation::LessEqual } else { Relation::GreaterEqual };
            let (verdict, proof) = self.gain_test(boundary, &wall, relation, &target)?;
            self.account.row::<Comparison>()?;
            let proof = Comparison::Gain(proof);
            if verdict == Verdict::Indecisive {
                return Ok(Search::Ended(proof));
            }
            if up == (verdict == Verdict::Pass) {
                high = j;
                cuts.upper = Some(proof);
            } else {
                low = next;
                cuts.lower = Some(proof);
            }
            if order(place, &low, &high, &mut self.account)?.is_eq() {
                return Ok(Search::Chosen((low, cuts)));
            }
        }
    }
}

/// Sign reverses the rounding direction (´alg:pnwidth:indices´). The fence accepts magnitudes alone.
/// Its test against zero is an exact call, and so is this one, since no other payment covers it (´tab:pnfirst:charges´).
fn inward(account: &mut Account, index: &Number, up: bool) -> Checked<Number> {
    let place = field("controller.next_representation");
    let one = literal(account, place, "1")?;
    let zero = literal(account, place, "0")?;
    if order(place, index, &zero, account)?.is_lt() {
        let magnitude = negate(place, index, account)?;
        let rounded = outward(account, place, &magnitude, &one, !up)?;
        Ok(negate(place, &rounded, account)?)
    } else {
        outward(account, place, index, &one, up)
    }
}

/// Convert the declaration once, before forming either end (´alg:pnwidth:grid´).
struct Prices {
    origin: Number,
    quantum: Number,
    unit: Number,
}

impl Prices {
    fn new(account: &mut Account, question: &Selection<'_>) -> Checked<Self> {
        let place = field("controller.next_representation");
        let unit = number(account, place, question.numeraire)?;
        let mut price = |value| -> Checked<Number> {
            let n = read(place, value, account)?;
            match question.metric {
                Metric::Price => Ok(n),
                Metric::Wall => Ok(product(place, &n, &unit, account)?),
            }
        };
        let origin = price(question.origin)?;
        let quantum = price(question.quantum)?;
        Ok(Self { origin, quantum, unit })
    }

    fn index(&self, account: &mut Account, wall: &Number, up: bool) -> Checked<Number> {
        let place = field("controller.next_representation");
        let price = product(place, &self.unit, wall, account)?;
        let shift = difference(place, &price, &self.origin, account)?;
        let index = quotient(place, &shift, &self.quantum, account)?;
        inward(account, &index, up)
    }

    fn winner(&self, account: &mut Account, index: Number) -> Checked<Winner> {
        let place = field("controller.next_representation");
        let shift = product(place, &self.quantum, &index, account)?;
        let price = sum(place, &self.origin, &shift, account)?;
        let wall = quotient(place, &price, &self.unit, account)?;
        Ok(Winner {
            index: index.into_fraction(),
            price: price.into_fraction(),
            wall: wall.into_fraction(),
        })
    }
}

/// The rational ideal already includes the cap and floor. Rebuild the bounds only for an inverse (´alg:pnwidth:grid´).
fn interval(
    account: &mut Account,
    question: &Selection<'_>,
    grid: &Prices,
    limits: &Limits<'_>,
) -> Checked<(Number, Number, bool)> {
    let place = field("controller.next_representation");
    let old = number(account, place, question.wall)?;
    let end = match question.branch {
        Branch::Rational { ideal } => read(place, ideal, account)?,
        Branch::Inverse(inverse) => {
            let step = distance(account, place, &old, limits)?;
            match inverse.direction {
                Direction::Up => sum(place, &old, &step, account)?,
                Direction::Down => {
                    let cap = difference(place, &old, &step, account)?;
                    let floor = literal(account, place, "3/37")?;
                    if order(place, &cap, &floor, account)?.is_lt() {
                        floor
                    } else {
                        cap
                    }
                }
            }
        }
    };
    let ascending = order(place, &old, &end, account)?.is_lt();
    let (low, high) = if ascending { (old, end) } else { (end, old) };
    let lower = grid.index(account, &low, true)?;
    let upper = grid.index(account, &high, false)?;
    Ok((lower, upper, ascending))
}

impl Check {
    /// An empty interval ends with its failed test, dated at the successor. On a hold, cap or floor the end itself wins
    /// without a cut (´alg:pnwidth:select´).
    pub(in crate::epoch) fn select(&mut self, question: &Selection<'_>, limits: &Limits<'_>) -> Checked<Search<(Winner, Cuts)>> {
        let place = field("controller.next_representation");
        let account = &mut self.account;
        let grid = Prices::new(account, question)?;
        let (lower, upper, ascending) = interval(account, question, &grid, limits)?;
        if order(place, &lower, &upper, account)?.is_gt() {
            let next = &question.numeraire.boundary;
            account.row::<Comparison>()?;
            return Ok(Search::Ended(Comparison::Tested(Tested {
                subject: None,
                left: computed(account, next, lower)?,
                relation: Relation::LessEqual,
                right: computed(account, next, upper)?,
                verdict: Verdict::Fail,
            })));
        }

        let (index, cuts) = match question.branch {
            Branch::Rational { .. } => (if ascending { upper } else { lower }, Cuts::default()),
            Branch::Inverse(inverse) => match self.search(&grid, &question.wall.boundary, inverse, lower, upper)? {
                Search::Chosen(answer) => answer,
                Search::Ended(proof) => return Ok(Search::Ended(proof)),
            },
        };
        Ok(Search::Chosen((grid.winner(&mut self.account, index)?, cuts)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Check, field, guarded, literal};
    use crate::epoch::account::Limits;

    /// Claim: Each guard in (´alg:pnwidth:halve´) rejects a distinct broken split.
    /// Evidence: Only zero can split [0,1]. A half passes the bounds alone, one passes integrality alone and minus one
    /// would move the lower end backwards (´verif:pnwidth:cut-limits´).
    /// ´claim:pnwidth:guarded-offset´
    /// ´test:unit:guarded-offset´
    #[test]
    fn guarded_offset() {
        let mut check = Check::new(Limits {
            read: u64::MAX,
            storage: u64::MAX,
            work: u64::MAX,
        });
        check.account.open().unwrap();
        let account = &mut check.account;
        let place = field("present.wall");
        let low = literal(account, place, "0").unwrap();
        let high = literal(account, place, "1").unwrap();
        assert_eq!(guarded(account, &low, &high, &low).ok(), Some(low.clone()));
        for text in ["1/2", "1", "-1"] {
            let offset = literal(account, place, text).unwrap();
            let Err(stop) = guarded(account, &low, &high, &offset) else {
                panic!("accepted offset {text} in [0,1]");
            };
            assert_eq!(stop.fault.reason.code(), "identity", "offset {text}");
            assert_eq!(stop.fault.place, place, "offset {text}");
        }
    }
}
