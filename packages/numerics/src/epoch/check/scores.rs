//! The scores of Check's trial, built once per precision and tilted afresh at each point (´alg:pnwidth:transport´). The
//! proof of an image supplies the frozen cells and the stated point (´alg:pnwidth:read´). At zero tilt it hands the bases
//! to the hop as they are.

use super::super::values::{Cell, Goal, Node, Pair, Power, Question};
use super::books::{Weight, keep_list, weight};
use super::digits::{Digits, Powers, enclose, product, sum};
use super::hop::Score;
use super::{Account, Fault, Fraction, Key, Number, epoch, mistake, sorted, verifier};
use std::cmp::Ordering;

type Answer<T> = Result<T, Fault>;

/// The answers of one run by the texts asked for, one or two magnitudes for a weight or one clamped standing. Where there
/// is only one, the second text is empty (´conv:pnwidth:scores´). A later key can move the earlier ones, so whoever has
/// asked keeps the position of the answer.
#[derive(Default)]
struct Questions<'a> {
    keys: Vec<((&'a str, &'a str), usize)>,
    answers: Vec<Digits>,
    // As nrz gave them, because the next root starts from there. A weight has no next root (´alg:pnwidth:roots´).
    activations: Vec<Pair>,
}

impl<'a> Questions<'a> {
    /// No position means that nrz gave no sufficient range at b+16.
    fn ask(
        &mut self,
        a: &mut Account,
        powers: &mut Powers,
        b: u32,
        key: (&'a str, &'a str),
        strength: Option<&Number>,
    ) -> Answer<Option<usize>> {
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
        // A single magnitude is the weight itself, so no question goes to nrz (´alg:pnwidth:bases´).
        let answer = if strength.is_none() && key.1.is_empty() {
            enclose(a, powers, b, (&x, &x))?
        } else {
            let answer = if let Some(strength) = strength {
                first(a, &x, strength, b + 16)?
            } else {
                let y = Number::paid(key.1, a)?;
                verifier::root(&x, &y, b + 16, a)?
            };
            let Some(pair) = answer else {
                return Ok(None);
            };
            let answer = rounded(a, powers, b, &pair)?;
            if strength.is_some() {
                a.row::<Pair>()?;
                self.activations.reserve_exact(1);
                self.activations.push(pair);
            }
            answer
        };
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
/// all authors, also of those who emit nothing (´alg:pnwidth:bases´). A cell brings its coefficient times the factor of its
/// family, rounded once after both were enclosed, and the own base comes first at home (´alg:pnset:bases´).
pub(in crate::epoch) fn bases(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    actors: &[&Key],
    cells: &[&Cell],
    factors: Option<&super::Factors<'_>>,
) -> Answer<Option<Vec<Score>>> {
    let place = epoch("Epoch.trial");
    let lost = |a: &Account| *mistake(a, place).fault;
    let people = sorted(a, actors, |key| (*key, None))?;
    let ordered = sorted(a, cells, |cell| (&cell.acts[0], None))?;
    let mut questions = Questions::default();
    let own = Number::paid(factors.map_or("1", |table| &table.own.0), a)?;
    let diagonal = enclose(a, powers, b, (&own, &own))?;
    let rows = factors.map_or(&[][..], |table| table.rows.as_slice());
    // A factor of zero has no pair. Beside any other pair stands whether the factor is exactly one.
    let mut scales = keep_list(a, rows.len())?;
    for (_, factor) in rows {
        a.visit()?;
        let digits = if a.equal(factor.text().as_bytes(), b"0")? {
            None
        } else {
            let one = a.equal(factor.text().as_bytes(), b"1")?;
            Some((enclose(a, powers, b, (factor, factor))?, one))
        };
        scales.push(digits);
    }
    // A diagonal term precedes every cell. Each other term owns its single rounded product.
    let mut terms = keep_list(a, actors.len() + cells.len())?;
    for person in 0..actors.len() {
        terms.push((person, person, None));
    }
    let mut contributions = keep_list(a, cells.len())?;
    for (_, cell) in ordered.rows() {
        a.visit()?;
        let (factor, one) = match factors {
            None => (&diagonal, true),
            Some(table) => match &scales[table.position(a, place, cell)?] {
                None => continue,
                Some((digits, one)) => (digits, *one),
            },
        };
        let index = match weight(a, place, cell)? {
            Weight::Zero => continue,
            Weight::One => None,
            Weight::Factors(x, y) => {
                let index = questions.ask(a, powers, b, (x, y), None)?;
                if index.is_none() {
                    return Ok(None);
                }
                index
            }
        };
        let (from, _) = people.find(a, (&cell.author, None))?.ok_or_else(|| lost(a))?;
        let (to, _) = people.find(a, (&cell.recipient, None))?.ok_or_else(|| lost(a))?;
        // An exact one on either side leaves the other pair as it is.
        let contribution = match index.map(|i| &questions.answers[i]) {
            None => factor.duplicate(a)?,
            Some(coefficient) if one => coefficient.duplicate(a)?,
            Some(coefficient) => product(a, powers, b, factor, coefficient)?,
        };
        terms.push((from, to, Some(contributions.len())));
        contributions.push(contribution);
    }
    a.order(terms.len(), size_of::<(usize, usize, Option<usize>)>())?;
    terms.sort_unstable();
    // No more scores than terms.
    let mut scores = keep_list(a, terms.len())?;
    for group in terms.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (from, to, _) = group[0];
        let mut weights: Vec<&Digits> = keep_list(a, group.len())?;
        for (_, _, index) in group {
            a.visit()?;
            weights.push(index.map_or(&diagonal, |i| &contributions[i]));
        }
        let weight = sum(a, powers, b, &weights)?;
        scores.push(Score { from, to, weight });
    }
    Ok(Some(scores))
}

/// Both ends at g, enclosed directly in b digits (´alg:pnwidth:tilt´).
fn rounded(a: &mut Account, powers: &mut Powers, b: u32, pair: &Pair) -> Answer<Digits> {
    let ends = (Number::paid(&pair.lower.0, a)?, Number::paid(&pair.upper.0, a)?);
    enclose(a, powers, b, (&ends.0, &ends.1))
}

/// At one the activation itself starts the chain. Otherwise only its original ends enter the two questions
/// (´alg:pnwidth:first-power´).
pub(in crate::epoch) fn first(a: &mut Account, s: &Number, strength: &Number, g: u32) -> Answer<Option<Pair>> {
    let Some(pair) = verifier::activation(s, g, a)? else {
        return Ok(None);
    };
    if a.equal(strength.text().as_bytes(), b"1")? {
        Ok(Some(pair))
    } else {
        raise(a, &pair, strength, g)
    }
}

// Each end has its own literal and exponent. Only the returned texts survive the loan (´bound:pnwidth:power-memory´).
fn endpoint(a: &mut Account, end: &Fraction, strength: &Number, g: u32) -> Answer<Option<Pair>> {
    a.row::<Question>()?;
    a.row::<Node>()?;
    let base = Node::Literal(Number::paid(&end.0, a)?.into_fraction());
    a.row::<Node>()?;
    let exponent = Number::paid(strength.text(), a)?.into_fraction();
    let power = Node::PositivePower(Power { base: 0, exponent });
    let question = Question {
        pairs: vec![],
        nodes: vec![base, power],
        goal: Goal::Width,
    };
    verifier::ask_width(&question, g, a)
}

/// A base that is not positive ends the pass before any loan, because nrz would answer it with a fault
/// (´conv:pnwidth:first-power´). Monotonicity lets equal ends share the answer (´alg:pnwidth:first-power´).
pub(in crate::epoch) fn raise(a: &mut Account, pair: &Pair, strength: &Number, g: u32) -> Answer<Option<Pair>> {
    a.order(1, pair.lower.0.len())?;
    if pair.lower.0.starts_with(['0', '-']) {
        return Ok(None);
    }
    let Some(left) = endpoint(a, &pair.lower, strength, g)? else {
        return Ok(None);
    };
    if a.same(&pair.lower, &pair.upper)? {
        return Ok(Some(left));
    }
    let Some(right) = endpoint(a, &pair.upper, strength, g)? else {
        return Ok(None);
    };
    join(a, &left, &right, g)
}

/// Both answers passed alone. Check the width across them too before the first root (´conv:pnwidth:first-power´).
pub(in crate::epoch) fn join(a: &mut Account, low: &Pair, high: &Pair, g: u32) -> Answer<Option<Pair>> {
    let place = epoch("Epoch.trial");
    let left = Number::paid(&low.lower.0, a)?;
    let right = Number::paid(&high.upper.0, a)?;
    let width = verifier::difference(place, &right, &left, a)?;
    let one = Number::paid("1", a)?;
    let scale = super::digits::power(a, g)?;
    let step = verifier::quotient(place, &one, &scale, a)?;
    if verifier::order(place, &width, &step, a)?.is_gt() {
        return Ok(None);
    }
    Ok(Some(Pair {
        lower: left.into_fraction(),
        upper: right.into_fraction(),
    }))
}

/// The square root of a pair as nrz gave it, or nothing if either end is insufficient. Equal ends need one question
/// (´conv:pnwidth:roots´).
pub(in crate::epoch) fn next(a: &mut Account, g: u32, pair: &Pair) -> Answer<Option<Pair>> {
    let one = Number::paid("1", a)?;
    let x = Number::paid(&pair.lower.0, a)?;
    let Some(mut range) = verifier::root(&x, &one, g, a)? else {
        return Ok(None);
    };
    if !a.same(&pair.lower, &pair.upper)? {
        let y = Number::paid(&pair.upper.0, a)?;
        let Some(high) = verifier::root(&y, &one, g, a)? else {
            return Ok(None);
        };
        range.upper = high.upper;
    }
    Ok(Some(range))
}

/// What one pass keeps from hop to hop, for each person the position of their pair and the pairs themselves at g, never
/// their digits (´arg:pninside:roots´). After a stop it serves no further call (´conv:pnwidth:roots´).
#[derive(Default)]
pub(in crate::epoch) struct Roots {
    targets: Vec<Option<usize>>,
    pairs: Vec<Pair>,
}

/// The first call of a pass asks for the activations, each later one for the roots of what the last one left
/// (´alg:pnwidth:roots´). A recipient counts as reached by any score of somebody else, even if that person emits nothing.
/// The point itself is not raised to the wall (´alg:pnwidth:tilt´).
#[expect(
    clippy::too_many_arguments,
    reason = "the hop takes the arguments of tilt in (´alg:pnwidth:roots´)"
)]
pub(in crate::epoch) fn tilt(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    bases: &[Score],
    wall: &Fraction,
    point: &[Fraction],
    roots: &mut Roots,
    strength: &Number,
) -> Answer<Option<Vec<Score>>> {
    let answers = if roots.targets.is_empty() {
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
                *target = questions.ask(a, powers, b, (&s.0, ""), Some(strength))?;
                if target.is_none() {
                    return Ok(None);
                }
            }
        }
        roots.targets = targets;
        roots.pairs = questions.activations;
        questions.answers
    } else {
        // In the order of their first recipients, all roots before any digits.
        for pair in &mut roots.pairs {
            a.visit()?;
            let Some(root) = next(a, b + 16, pair)? else {
                return Ok(None);
            };
            *pair = root;
        }
        let mut answers = keep_list(a, roots.pairs.len())?;
        for pair in &roots.pairs {
            a.visit()?;
            answers.push(rounded(a, powers, b, pair)?);
        }
        answers
    };
    let mut scores = keep_list(a, bases.len())?;
    for score in bases {
        a.visit()?;
        let (from, to) = (score.from, score.to);
        let weight = match roots.targets[to] {
            Some(index) if from != to => product(a, powers, b, &score.weight, &answers[index])?,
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

    /// Claim: Every hop of a pass keeps one pair for each clamped key, however many people share it (´alg:pnwidth:roots´).
    /// Evidence: B and C stand below the wall and share its key, D stands at one. Each kept pair is one question at the
    /// next hop. A pair for each recipient or new ones at each hop would give the same scores and only cost more, so no
    /// result shows them (´conv:pnwidth:roots´).
    /// At strength 1/2 D starts one root ahead, with the second and then the third cell at one (´tab:pnwidth:roots´).
    /// The cuts stand around these two. Ignoring the strength, taking it twice at once or taking it again at the second
    /// hop puts a pair beyond a cut (´alg:pnwidth:first-power´).
    /// ´claim:pnwidth:check-root-rows´
    /// ´test:unit:check-root-rows´
    #[test]
    fn check_root_rows() {
        let limits = Limits {
            read: 0,
            storage: u64::MAX,
            work: u64::MAX,
        };
        let a = &mut Account::new(Operation::Check, limits);
        let powers = &mut Powers::new(9);
        let one = Number::paid("1", a).unwrap();
        let mut from_first = |to| Score {
            from: 0,
            to,
            weight: enclose(a, powers, 32, (&one, &one)).unwrap(),
        };
        let bases = [from_first(0), from_first(1), from_first(2), from_first(3)];
        let wall = Fraction("1/3".into());
        let point = ["1/2", "1/8", "1/4", "1"].map(|z| Fraction(z.into()));
        let mut roots = Roots::default();
        let strength = Number::paid("1/2", a).unwrap();
        let cuts = ["47/50", "24/25", "49/50"].map(|cut| Number::paid(cut, a).unwrap());
        for hop in 1..=4 {
            let scores = tilt(a, powers, 32, &bases, &wall, &point, &mut roots, &strength).unwrap();
            assert!(scores.is_some(), "no scores at hop {hop}");
            assert_eq!(roots.pairs.len(), 2, "hop {hop}");
            if hop <= 2 {
                let pair = &roots.pairs[1];
                for (cut, end, side) in [
                    (&cuts[hop - 1], &pair.lower, Ordering::Less),
                    (&cuts[hop], &pair.upper, Ordering::Greater),
                ] {
                    let value = Number::paid(&end.0, a).unwrap();
                    let order = verifier::order(epoch("Epoch.trial"), cut, &value, a).unwrap();
                    assert_eq!(order, side, "hop {hop}");
                }
            }
        }
    }

    /// Claim: Equal ends take the work of one question and a comparison, for a root (´conv:pnwidth:roots´) as for a first
    /// power behind its test of the low end (´conv:pnwidth:first-power´).
    /// Evidence: Asking twice gives identical ends but pays a second loan.
    /// ´claim:pnwidth:check-single-root´
    /// ´test:unit:check-single-root´
    #[test]
    fn check_single_root() {
        let limits = Limits {
            read: 0,
            storage: u64::MAX,
            work: u64::MAX,
        };
        let mut a = Account::new(Operation::Check, limits);
        let mut single = Account::new(Operation::Check, limits);
        let one = Number::paid("1", &mut single).unwrap();
        let x = Number::paid("1/4", &mut single).unwrap();
        let expected = verifier::root(&x, &one, 64, &mut single).unwrap();
        let end = x.into_fraction();
        single.same(&end, &end).unwrap();
        let pair = Pair {
            lower: end.clone(),
            upper: end,
        };
        assert_eq!(next(&mut a, 64, &pair).unwrap(), expected);
        assert_eq!(a.usage(), single.usage());
        let half = Number::paid("1/2", &mut Account::new(Operation::Check, limits)).unwrap();
        single.order(1, pair.lower.0.len()).unwrap();
        let expected = endpoint(&mut single, &pair.lower, &half, 64).unwrap();
        single.same(&pair.lower, &pair.upper).unwrap();
        assert_eq!(raise(&mut a, &pair, &half, 64).unwrap(), expected);
        assert_eq!(a.usage(), single.usage());
    }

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
            assert_eq!(questions.ask(&mut a, &mut powers, 32, key, None).unwrap(), Some(position));
        }
        for (key, position, work) in [(("1", "1/3"), 0, 4), (("1", "1/2"), 1, 7)] {
            let before = a.usage();
            assert_eq!(questions.ask(&mut a, &mut powers, 32, key, None).unwrap(), Some(position));
            assert_eq!(a.usage().storage, before.storage);
            assert_eq!(a.usage().work - before.work, work);
        }
    }
}
