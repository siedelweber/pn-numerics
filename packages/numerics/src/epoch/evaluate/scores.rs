//! The trial will keep one set of bases per precision and tilt them afresh at each proposed point (´alg:pnwidth:bases´).

use std::cmp::Ordering::{Equal, Greater, Less};

use super::super::ordering::sorted;
use super::super::values::{Cell, Pair};
use super::digits::{Digits, Powers, enclose, identity, product, sum};
use super::producer::{Number, activation, order, root};
use super::{Account, Epoch, Fault, Fraction, Key, Place, place, rows};

const AT: Place = place(Epoch, "Epoch.trial");

pub(in crate::epoch) struct Score {
    pub(in crate::epoch) from: usize,
    pub(in crate::epoch) to: usize,
    pub(in crate::epoch) weight: Digits,
}

// The keys borrow canonical text. Offsets into the answers survive insertion of an earlier key (´conv:pnwidth:scores´).
#[derive(Default)]
struct Questions<'a> {
    keys: Vec<([&'a str; 2], usize)>,
    answers: Vec<Digits>,
}

impl<'a> Questions<'a> {
    fn ask(
        &mut self,
        a: &mut Account,
        p: &mut Powers,
        bits: u32,
        key: [&'a str; 2],
        question: impl FnOnce(&mut Account) -> Result<Option<Pair>, Fault>,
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
        let Some(pair) = question(a)? else {
            return Ok(None);
        };
        let lower = Number::paid(&pair.lower.0, a)?;
        let upper = Number::paid(&pair.upper.0, a)?;
        let answer = enclose(a, p, bits, (&lower, &upper))?;
        let index = self.answers.len();
        a.row::<([&str; 2], usize)>()?;
        a.row::<Digits>()?;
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

/// Cells already stand in first-act order. The frozen recipient survives removal of the signs (´alg:pnwidth:bases´).
pub(in crate::epoch) fn bases(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    actors: &[&Key],
    cells: &[&Cell],
) -> Result<Option<Vec<Score>>, Fault> {
    let people = sorted(a, actors, |key| (key, None))?;
    let mut weights = Questions::default();
    let unit = Number::paid("1", a)?;
    weights.answers = rows(a, 1)?;
    weights.answers.push(enclose(a, p, bits, (&unit, &unit))?);
    let mut terms = rows::<(usize, usize, usize)>(a, actors.len() + cells.len())?;
    for home in 0..actors.len() {
        terms.push((home, home, 0));
    }
    for cell in cells {
        a.visit()?;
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
            0
        } else {
            let Some(index) = weights.ask(a, p, bits, key, |a| {
                root(&Number::paid(x, a)?, &Number::paid(y, a)?, bits + 16, a)
            })?
            else {
                return Ok(None);
            };
            index
        };
        let mut offset = |key| people.find(a, (key, None))?.map(|(i, _)| i).ok_or_else(|| identity(a));
        terms.push((offset(&cell.author)?, offset(&cell.recipient)?, weight));
    }
    // One at home has the first answer and so stays in front. A stable sort would take scratch that nobody has paid.
    a.order(terms.len(), size_of::<(usize, usize, usize)>())?;
    terms.sort_unstable();
    let mut result = rows::<Score>(a, terms.len())?;
    for group in terms.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (from, to, _) = group[0];
        let mut parts = rows::<&Digits>(a, group.len())?;
        for &(_, _, index) in group {
            a.visit()?;
            a.order(1, size_of::<(usize, usize)>())?;
            parts.push(&weights.answers[index]);
        }
        result.push(Score {
            from,
            to,
            weight: sum(a, p, bits, &parts)?,
        });
    }
    Ok(Some(result))
}

/// Only incoming off-diagonal entries need an activation. At zero tilt the caller passes the bases directly
/// (´alg:pnwidth:tilt´).
pub(in crate::epoch) fn tilt(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    bases: &[Score],
    wall: &Fraction,
    point: &[Fraction],
) -> Result<Option<Vec<Score>>, Fault> {
    let mut targets = rows::<Option<usize>>(a, point.len())?;
    targets.resize(point.len(), None);
    for score in bases {
        a.visit()?;
        a.order(1, size_of::<usize>())?;
        if score.from != score.to {
            targets[score.to] = Some(0);
        }
    }
    let mut cache = Questions::default();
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
            *slot = cache.ask(a, p, bits, [text, ""], |a| activation(s, bits + 16, a))?;
            if slot.is_none() {
                return Ok(None);
            }
        }
    }
    let mut result = rows::<Score>(a, bases.len())?;
    for score in bases {
        a.visit()?;
        a.order(1, size_of::<usize>())?;
        let weight = match targets[score.to] {
            Some(index) if score.from != score.to => product(a, p, bits, &score.weight, &cache.answers[index])?,
            _ => score.weight.copy(a)?,
        };
        result.push(Score { weight, ..*score });
    }
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::Usage;
    use crate::epoch::values::Operation;

    /// Claim: A repeated key finds its own answer again, without a question, storage or a loan.
    /// Evidence: Each of the three keys goes before the earlier ones, and two share their first magnitude. In the second round
    /// a question would have no answer. By hand its work is the lookup, a visit for each key met and one or two comparisons
    /// with it, together 6, 4 and 7. A place in the list taken for the answer, half a key compared or a hit that costs more
    /// changes a text or the sum. No case demands this spend.
    /// (´conv:pnwidth:scores´) ´claim:pnwidth:evaluate-question-hit´
    /// ´test:unit:repeated-keys-ask-nothing´
    #[test]
    fn repeated_keys_ask_nothing() {
        let limits = Usage {
            storage: 1 << 20,
            work: 1 << 40,
            ..Usage::default()
        };
        let mut a = Account::new(Operation::Evaluate, limits);
        let mut other = Account::new(Operation::Evaluate, limits);
        let mut p = Powers::new(4);
        let mut questions = Questions::default();
        let keys = [(["1/4", "1/2"], "3/8"), (["1/2", "1/8"], "1/4"), (["1/2", "1/4"], "5/16")];
        for (key, text) in keys {
            let pair = Pair {
                lower: Fraction(text.into()),
                upper: Fraction(text.into()),
            };
            questions.ask(&mut a, &mut p, 4, key, |_| Ok(Some(pair))).unwrap();
        }
        let first = a.usage();
        for (key, text) in keys {
            let index = questions.ask(&mut a, &mut p, 4, key, |_| Ok(None)).unwrap().unwrap();
            let answer = questions.answers[index].copy(&mut other).unwrap().into_pair();
            assert_eq!(answer.lower.0, text);
        }
        let second = a.usage();
        assert_eq!((second.storage, second.work - first.work), (first.storage, 6 + 4 + 7));
    }
}
