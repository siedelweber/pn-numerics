//! The scores of Check's trial, built once per precision and tilted afresh at each point (´alg:pnwidth:transport´). The
//! proof of an image supplies the frozen cells and the stated point (´alg:pnwidth:read´). At zero tilt it hands the bases
//! to the hop as they are.

use super::super::values::{Cell, Pair};
use super::books::{Weight, keep_list, weight};
use super::digits::{Digits, Powers, enclose, product, sum};
use super::hop::Score;
use super::{Account, Fault, Fraction, Key, Number, epoch, mistake, sorted, verifier};
use std::cmp::Ordering;

type Answer<T> = Result<T, Fault>;

/// The answers of one run by the texts asked for, two magnitudes for a weight or one clamped standing and nothing
/// (´conv:pnwidth:scores´). A later key can move the earlier ones, so whoever has asked keeps the position of the answer.
#[derive(Default)]
struct Questions<'a> {
    keys: Vec<((&'a str, &'a str), usize)>,
    answers: Vec<Digits>,
}

impl<'a> Questions<'a> {
    /// No position means that nrz gave no sufficient range at b+16.
    fn ask(&mut self, a: &mut Account, powers: &mut Powers, b: u32, key: (&'a str, &'a str)) -> Answer<Option<usize>> {
        a.visit()?;
        let (mut low, mut high) = (0, self.keys.len());
        while low < high {
            a.visit()?;
            let middle = low + (high - low) / 2;
            let (other, index) = self.keys[middle];
            a.order(1, key.0.len().max(other.0.len()))?;
            let mut order = key.0.cmp(other.0);
            if order.is_eq() {
                a.order(1, key.1.len().max(other.1.len()))?;
                order = key.1.cmp(other.1);
            }
            match order {
                Ordering::Equal => return Ok(Some(index)),
                Ordering::Less => high = middle,
                Ordering::Greater => low = middle + 1,
            }
        }
        let x = Number::paid(key.0, a)?;
        let answer = if key.1.is_empty() {
            verifier::activation(&x, b + 16, a)?
        } else {
            let y = Number::paid(key.1, a)?;
            verifier::root(&x, &y, b + 16, a)?
        };
        let Some(Pair { lower, upper }) = answer else {
            return Ok(None);
        };
        let ends = (Number::paid(&lower.0, a)?, Number::paid(&upper.0, a)?);
        let answer = enclose(a, powers, b, (&ends.0, &ends.1))?;
        a.row::<Digits>()?;
        a.row::<((&str, &str), usize)>()?;
        let index = self.answers.len();
        self.answers.reserve_exact(1);
        self.answers.push(answer);
        self.keys.reserve_exact(1);
        self.keys.insert(low, (key, index));
        Ok(Some(index))
    }
}

/// The positions in a score are those of the supplied Actors. The questions follow the first acts of the cells across
/// all authors, also of those who emit nothing (´alg:pnwidth:bases´).
pub(in crate::epoch) fn bases(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    actors: &[&Key],
    cells: &[&Cell],
) -> Answer<Option<Vec<Score>>> {
    let place = epoch("Epoch.trial");
    let lost = |a: &Account| *mistake(a, place).fault;
    let people = sorted(a, actors, |key| (*key, None))?;
    let ordered = sorted(a, cells, |cell| (&cell.acts[0], None))?;
    let mut questions = Questions::default();
    // Source, recipient and the position of the weight. Without a position it is one, like the self base of everybody.
    let mut terms = keep_list(a, actors.len() + cells.len())?;
    for person in 0..actors.len() {
        terms.push((person, person, None));
    }
    for (_, cell) in ordered.rows() {
        a.visit()?;
        let index = match weight(a, place, cell)? {
            Weight::Zero => continue,
            Weight::One => None,
            Weight::Root(x, y) => {
                let index = questions.ask(a, powers, b, (x, y))?;
                if index.is_none() {
                    return Ok(None);
                }
                index
            }
        };
        let (from, _) = people.find(a, (&cell.author, None))?.ok_or_else(|| lost(a))?;
        let (to, _) = people.find(a, (&cell.recipient, None))?.ok_or_else(|| lost(a))?;
        terms.push((from, to, index));
    }
    // This order puts one before the roots in each sum, and those in the order of their first questions.
    a.order(terms.len(), size_of::<(usize, usize, Option<usize>)>())?;
    terms.sort_unstable();
    let unit = Number::paid("1", a)?;
    let one = enclose(a, powers, b, (&unit, &unit))?;
    // No more scores than terms.
    let mut scores = keep_list(a, terms.len())?;
    for group in terms.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (from, to, _) = group[0];
        let mut weights: Vec<&Digits> = keep_list(a, group.len())?;
        for (_, _, index) in group {
            a.visit()?;
            weights.push(index.map_or(&one, |i| &questions.answers[i]));
        }
        let weight = sum(a, powers, b, &weights)?;
        scores.push(Score { from, to, weight });
    }
    Ok(Some(scores))
}

/// A recipient counts as reached by any score of somebody else, even if that person emits nothing. The point itself is
/// not raised to the wall (´alg:pnwidth:tilt´).
pub(in crate::epoch) fn tilt(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    bases: &[Score],
    wall: &Fraction,
    point: &[Fraction],
) -> Answer<Option<Vec<Score>>> {
    // Whoever is reached gets a position here, and below that of their activation.
    let mut targets = keep_list(a, point.len())?;
    targets.resize(point.len(), None);
    for score in bases {
        a.visit()?;
        if score.from != score.to {
            targets[score.to] = Some(0);
        }
    }
    let mut questions = Questions::default();
    let w = Number::paid(&wall.0, a)?;
    for (target, z) in targets.iter_mut().zip(point) {
        a.visit()?;
        if target.is_some() {
            let coordinate = Number::paid(&z.0, a)?;
            let below = verifier::order(epoch("Epoch.trial"), &coordinate, &w, a)?.is_lt();
            let s = if below { wall } else { z };
            *target = questions.ask(a, powers, b, (&s.0, ""))?;
            if target.is_none() {
                return Ok(None);
            }
        }
    }
    let mut scores = keep_list(a, bases.len())?;
    for score in bases {
        a.visit()?;
        let (from, to) = (score.from, score.to);
        let weight = match targets[to] {
            Some(index) if from != to => product(a, powers, b, &score.weight, &questions.answers[index])?,
            _ => score.weight.duplicate(a)?,
        };
        scores.push(Score { from, to, weight });
    }
    Ok(Some(scores))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Limits, values::Operation};

    /// Claim: A weight that was asked for before costs its lookup alone, wherever its key stands by now
    /// (´conv:pnwidth:scores´).
    /// Evidence: Both keys share their first magnitude, and the second key moves the first one. One visit opens a lookup.
    /// Each key that it meets then costs a visit and a comparison of either magnitude. That makes four at the first look
    /// and seven at the second. A loan, a copy or a new row would show beside that.
    /// ´claim:pnwidth:check-weight-hit´
    /// ´test:unit:check-weight-hit´
    #[test]
    fn check_weight_hit() {
        let limits = Limits {
            read: 0,
            storage: u64::MAX,
            work: u64::MAX,
        };
        let mut a = Account::new(Operation::Check, limits);
        let mut powers = Powers::new(16);
        let mut questions = Questions::default();
        for (key, position) in [(("1", "1/3"), 0), (("1", "1/2"), 1)] {
            assert_eq!(questions.ask(&mut a, &mut powers, 32, key).unwrap(), Some(position));
        }
        for (key, position, work) in [(("1", "1/3"), 0, 4), (("1", "1/2"), 1, 7)] {
            let before = a.usage();
            assert_eq!(questions.ask(&mut a, &mut powers, 32, key).unwrap(), Some(position));
            assert_eq!(a.usage().storage, before.storage);
            assert_eq!(a.usage().work - before.work, work);
        }
    }
}
