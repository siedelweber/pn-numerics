//! The trial keeps one set of bases per precision and tilts them afresh at each proposed point (´alg:pnwidth:bases´).

use std::cmp::Ordering::{Equal, Greater, Less};

use super::super::ordering::sorted;
use super::super::values::Pair;
use super::digits::{Digits, Powers, enclose, identity, product, sum};
use super::producer::{Number, first, order, root};
use super::{Account, Epoch, Fault, Fraction, Place, place, rows};

const AT: Place = place(Epoch, "Epoch.trial");

pub(in crate::epoch) struct Score {
    pub(in crate::epoch) from: usize,
    pub(in crate::epoch) to: usize,
    pub(in crate::epoch) weight: Digits,
}

// The keys borrow canonical text. Offsets into the answers survive insertion of an earlier key (´conv:pnwidth:scores´).
struct Questions<'a, T> {
    keys: Vec<([&'a str; 2], usize)>,
    answers: Vec<T>,
}

impl<'a, T> Questions<'a, T> {
    fn ask(
        &mut self,
        a: &mut Account,
        key: [&'a str; 2],
        question: impl FnOnce(&mut Account) -> Result<Option<T>, Fault>,
    ) -> Result<Option<usize>, Fault> {
        a.visit()?;
        let (mut low, mut high) = (0, self.keys.len());
        while low < high {
            a.visit()?;
            let mid = low + (high - low) / 2;
            let (other, index) = self.keys[mid];
            a.order(1, key[0].len().max(other[0].len()))?;
            let mut side = key[0].cmp(other[0]);
            if side.is_eq() {
                a.order(1, key[1].len().max(other[1].len()))?;
                side = key[1].cmp(other[1]);
            }
            match side {
                Equal => return Ok(Some(index)),
                Less => high = mid,
                Greater => low = mid + 1,
            }
        }
        let Some(answer) = question(a)? else {
            return Ok(None);
        };
        let index = self.answers.len();
        a.row::<([&str; 2], usize)>()?;
        a.row::<T>()?;
        // One more place can move a whole list, and that grows with the square of the different keys. Paid by blocks it stays
        // far below the question just asked. One sort of all keys would avoid it, but then a hit would need storage.
        a.order(1, size_of_val(self.keys.as_slice()))?;
        a.order(1, size_of_val(self.answers.as_slice()))?;
        // `insert` and `push` alone would request several rows at once, and only one is paid (´dec:pnfirst:charges´).
        self.keys.reserve_exact(1);
        self.answers.reserve_exact(1);
        self.keys.insert(low, (key, index));
        self.answers.push(answer);
        Ok(Some(index))
    }
}

fn rounded(a: &mut Account, p: &mut Powers, bits: u32, pair: &Pair) -> Result<Digits, Fault> {
    let lower = Number::paid(&pair.lower.0, a)?;
    let upper = Number::paid(&pair.upper.0, a)?;
    enclose(a, p, bits, (&lower, &upper))
}

/// Cells already stand in first-act order. The frozen recipient survives removal of the signs (´alg:pnwidth:bases´).
pub(in crate::epoch) fn bases(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    map: &super::propose::Map<'_>,
) -> Result<Option<Vec<Score>>, Fault> {
    // The first slot holds the own base and the next ones each positive factor. A cell with c=1 takes the slot of its family.
    // Any other cell gets one of its own (´alg:pnset:bases´).
    let actors = map.actors;
    let cells = map.cells;
    let people = sorted(a, actors, |key| (key, None))?;
    let mut contributions = rows::<Digits>(a, 1 + map.factors.len() + cells.len())?;
    contributions.push(enclose(a, p, bits, (map.own, map.own))?);
    let mut factors = rows(a, map.factors.len())?;
    for f in map.factors {
        a.visit()?;
        if a.equal(f.0.as_bytes(), b"0")? {
            factors.push(None);
        } else {
            let value = Number::paid(&f.0, a)?;
            let index = contributions.len();
            contributions.push(enclose(a, p, bits, (&value, &value))?);
            factors.push(Some(index));
        }
    }
    let mut weights = Questions {
        keys: Vec::new(),
        answers: Vec::new(),
    };
    let mut terms = rows::<(usize, usize, usize)>(a, actors.len() + cells.len())?;
    for home in 0..actors.len() {
        terms.push((home, home, 0));
    }
    for (cell, &family) in cells.iter().zip(map.indices) {
        a.visit()?;
        a.visit()?; // Its factor (´conv:pnset:cost´).
        let Some(index) = factors[family] else { continue };
        let mut key = ["1"; 2];
        for (slot, coordinate) in key.iter_mut().zip(&cell.coordinates) {
            a.visit()?;
            *slot = coordinate.value.number.0.trim_start_matches('-');
        }
        let [x, y] = key;
        if a.equal(x.as_bytes(), b"0")? || a.equal(y.as_bytes(), b"0")? {
            continue;
        }
        let weight = if a.equal(x.as_bytes(), b"1")? && a.equal(y.as_bytes(), b"1")? {
            index
        } else {
            // A single x is its own weight and asks nothing of nrz. It is rounded here, before any sum. No magnitude is
            // empty, so this question is never that for the root of x and one (´alg:pnwidth:bases´).
            if cell.coordinates.len() == 1 {
                key[1] = "";
            }
            let Some(coefficient) = weights.ask(a, key, |a| {
                if key[1].is_empty() {
                    let magnitude = Number::paid(x, a)?;
                    return enclose(a, p, bits, (&magnitude, &magnitude)).map(Some);
                }
                let answer = root(&Number::paid(x, a)?, &Number::paid(y, a)?, bits + 16, a)?;
                answer.map(|pair| rounded(a, p, bits, &pair)).transpose()
            })?
            else {
                return Ok(None);
            };
            a.visit()?;
            let enclosed = &weights.answers[coefficient];
            let scaled = if a.equal(map.factors[family].0.as_bytes(), b"1")? {
                enclosed.copy(a)?
            } else {
                product(a, p, bits, &contributions[index], enclosed)?
            };
            let next = contributions.len();
            contributions.push(scaled);
            next
        };
        let mut offset = |key| people.find(a, (key, None))?.map(|(i, _)| i).ok_or_else(|| identity(a));
        terms.push((offset(&cell.author)?, offset(&cell.recipient)?, weight));
    }
    // The own base has the first slot and so stays in front. A stable sort would take scratch that nobody has paid.
    a.order(terms.len(), size_of::<(usize, usize, usize)>())?;
    terms.sort_unstable();
    let mut result = rows::<Score>(a, terms.len())?;
    for group in terms.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (from, to, _) = group[0];
        let mut parts = rows::<&Digits>(a, group.len())?;
        for &(_, _, index) in group {
            a.visit()?;
            a.order(1, size_of::<(usize, usize)>())?;
            parts.push(&contributions[index]);
        }
        result.push(Score {
            from,
            to,
            weight: sum(a, p, bits, &parts)?,
        });
    }
    Ok(Some(result))
}

/// The pairs as nrz gave them, in order of first recipient, and for each person the place of theirs (´alg:pnwidth:roots´).
#[derive(Default)]
pub(in crate::epoch) struct Roots {
    pairs: Vec<Pair>,
    targets: Vec<Option<usize>>,
}

/// Equal ends need just one question (´conv:pnwidth:roots´).
pub(in crate::epoch) fn next(a: &mut Account, g: u32, pair: &Pair) -> Result<Option<Pair>, Fault> {
    let one = Number::paid("1", a)?;
    let ask = |a: &mut Account, x: &Fraction| root(&Number::paid(&x.0, a)?, &one, g, a);
    let Some(mut answer) = ask(a, &pair.lower)? else {
        return Ok(None);
    };
    if !a.equal(pair.lower.0.as_bytes(), pair.upper.0.as_bytes())? {
        let Some(last) = ask(a, &pair.upper)? else {
            return Ok(None);
        };
        answer.upper = last.upper;
    }
    Ok(Some(answer))
}

/// Only incoming off-diagonal entries need an activation. At zero tilt the caller passes the bases directly
/// (´alg:pnwidth:tilt´).
// Justified: The eight arguments follow the independent controls of (´alg:pnwidth:roots´).
#[expect(clippy::too_many_arguments)]
pub(in crate::epoch) fn tilt(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    bases: &[Score],
    wall: &Fraction,
    point: &[Fraction],
    roots: &mut Roots,
    strength: &Number,
) -> Result<Option<Vec<Score>>, Fault> {
    if roots.targets.is_empty() {
        let Some(fresh) = activate(a, bits + 16, bases, wall, point, strength)? else {
            return Ok(None);
        };
        *roots = fresh;
    } else {
        for pair in &mut roots.pairs {
            a.visit()?;
            let Some(answer) = next(a, bits + 16, pair)? else {
                return Ok(None);
            };
            *pair = answer;
        }
    }
    // Only this hop sees the rounded powers. The next root is taken of the pair (´arg:pninside:roots´).
    let mut powers = rows::<Digits>(a, roots.pairs.len())?;
    for pair in &roots.pairs {
        a.visit()?;
        powers.push(rounded(a, p, bits, pair)?);
    }
    let mut result = rows::<Score>(a, bases.len())?;
    for score in bases {
        a.visit()?;
        a.order(1, size_of::<usize>())?;
        let weight = match roots.targets[score.to] {
            Some(index) if score.from != score.to => product(a, p, bits, &score.weight, &powers[index])?,
            _ => score.weight.copy(a)?,
        };
        result.push(Score { weight, ..*score });
    }
    Ok(Some(result))
}

fn activate(
    a: &mut Account,
    g: u32,
    bases: &[Score],
    wall: &Fraction,
    point: &[Fraction],
    strength: &Number,
) -> Result<Option<Roots>, Fault> {
    let mut targets = rows::<Option<usize>>(a, point.len())?;
    targets.resize(point.len(), None);
    for score in bases {
        a.visit()?;
        a.order(1, size_of::<usize>())?;
        if score.from != score.to {
            targets[score.to] = Some(0);
        }
    }
    let mut cache = Questions {
        keys: Vec::new(),
        answers: Vec::new(),
    };
    let w = Number::paid(&wall.0, a)?;
    for (slot, z) in targets.iter_mut().zip(point) {
        a.visit()?;
        if slot.is_some() {
            let value = Number::paid(&z.0, a)?;
            let (text, s) = if order(AT, &value, &w, a)?.is_gt() {
                (&z.0, &value)
            } else {
                (&wall.0, &w)
            };
            *slot = cache.ask(a, [text, ""], |a| first(a, s, strength, g))?;
            if slot.is_none() {
                return Ok(None);
            }
        }
    }
    Ok(Some(Roots {
        pairs: cache.answers,
        targets,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::Limits;
    use crate::epoch::values::Operation;

    /// Claim: The first power and three roots in a row hold the four cells, and no pair is wider than 2⁻⁶⁴
    /// (´verif:pnwidth:first-power´).
    /// Evidence: The argument lies below the floor, where a joint exponent has no answer. Ends rounded outward on the way would
    /// still hold every cell, and only the width shows them (´arg:pninside:roots´). What a hop makes of the pairs does not
    /// show here.
    /// ´claim:pnwidth:evaluate-power-chain´
    /// ´test:unit:evaluate-power-chain´
    #[test]
    fn evaluate_power_chain() -> Result<(), Fault> {
        use std::cmp::Ordering::{Greater, Less};

        use super::super::producer;

        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let s = Number::paid("1/500", &mut a)?;
        let strength = Number::paid("2/3", &mut a)?;
        let mut pair = first(&mut a, &s, &strength, 64)?.unwrap();
        let cells = [
            41_590_910_150_753_849_727_u128,
            55_397_360_057_807_989_789,
            63_934_370_203_999_781_305,
            68_684_232_969_932_349_748,
        ];
        for (i, k) in cells.into_iter().enumerate() {
            if i > 0 {
                pair = next(&mut a, 64, &pair)?.unwrap();
            }
            let mut proof = Account::new(Operation::Evaluate, super::super::tests::wide());
            let unit = Number::paid("73786976294838206464", &mut proof)?;
            let low = Number::paid(&pair.lower.0, &mut proof)?;
            let high = Number::paid(&pair.upper.0, &mut proof)?;
            for (end, bound, side) in [(&low, k, Greater), (&high, k + 1, Less)] {
                let scaled = producer::product(AT, end, &unit, &mut proof)?;
                let edge = Number::paid(&bound.to_string(), &mut proof)?;
                assert_ne!(order(AT, &scaled, &edge, &mut proof)?, side, "{pair:?} at {k}");
            }
            let width = producer::difference(AT, &high, &low, &mut proof)?;
            let step = Number::paid("1/18446744073709551616", &mut proof)?;
            assert!(!order(AT, &width, &step, &mut proof)?.is_gt(), "{pair:?} at {k}");
        }
        Ok(())
    }

    /// Claim: Equal ends take the work of one root (´conv:pnwidth:roots´).
    /// Evidence: Asking twice gives the same pair. Compare work against one direct loan with the literal
    /// and one equality test. A second loan or an unpaid comparison changes the spend.
    /// ´claim:pnwidth:evaluate-single-root´
    /// ´test:unit:equal-ends-take-one-root´
    #[test]
    fn equal_ends_take_one_root() -> Result<(), Fault> {
        let limits = super::super::tests::wide();
        let mut a = Account::new(Operation::Evaluate, limits);
        let mut reference = Account::new(Operation::Evaluate, limits);
        let pair = Pair {
            lower: Fraction("1/256".into()),
            upper: Fraction("1/256".into()),
        };
        let one = Number::paid("1", &mut reference)?;
        let x = Number::paid("1/256", &mut reference)?;
        let expected = root(&x, &one, 64, &mut reference)?;
        reference.equal(b"1/256", b"1/256")?;
        assert_eq!(next(&mut a, 64, &pair)?, expected);
        assert_eq!(a.usage(), reference.usage());
        Ok(())
    }

    /// Claim: A repeated key finds its own answer again, without a question, storage or a loan.
    /// Evidence: Each of the three keys goes before the earlier ones, and two share their first magnitude. In the second round
    /// a question would have no answer. By hand its work is the lookup, a visit for each key met and one or two comparisons
    /// with it, together 6, 4 and 7. A place in the list taken for the answer, half a key compared or a hit that costs more
    /// changes a text or the sum. No case demands this spend.
    /// (´conv:pnwidth:scores´) ´claim:pnwidth:evaluate-question-hit´
    /// ´test:unit:repeated-keys-ask-nothing´
    #[test]
    fn repeated_keys_ask_nothing() {
        let limits = Limits {
            storage: 1 << 20,
            work: 1 << 40,
            ..Limits::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        let mut questions = Questions {
            keys: Vec::new(),
            answers: Vec::new(),
        };
        let keys = [(["1/4", "1/2"], "3/8"), (["1/2", "1/8"], "1/4"), (["1/2", "1/4"], "5/16")];
        for (key, text) in keys {
            questions.ask(&mut a, key, |_| Ok(Some(text))).unwrap();
        }
        let first = a.usage();
        for (key, text) in keys {
            let index = questions.ask(&mut a, key, |_| Ok(None)).unwrap().unwrap();
            assert_eq!(questions.answers[index], text);
        }
        let second = a.usage();
        assert_eq!((second.storage, second.work - first.work), (first.storage, 6 + 4 + 7));
    }
}
