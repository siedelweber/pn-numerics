//! The search for a first point (´alg:pnwidth:point´): four rounds of the whole map in ordinary binary64, for everybody at
//! once (´alg:pnwidth:passes´). It proves nothing. Only fractions leave it, and the proof starts afresh from them
//! (´alg:pnwidth:proof´). Each operation is rounded once and in the order written here, so that 64-bit x86 and ARM find the
//! same point (´req:pninside:hint´).

use super::super::ordering::sorted;
use super::super::values::Pair;
use super::digits::{identity, leading, power_of_two};
use super::producer::{self, Number, quotient, sum};
use super::propose::{AT, Map, middle, project};
use super::{Account, Fault, Fraction, rows};

const ROUNDS: usize = 4;

/// The first 53 binary digits, the rest cut off, or nothing outside the range (´alg:pnwidth:convert´). The leading one of a
/// normal number is added into the exponent field, which is therefore one less here.
pub(in crate::epoch) fn convert(a: &mut Account, x: &Number) -> Result<Option<f64>, Fault> {
    if a.equal(x.text().as_bytes(), b"0")? {
        return Ok(Some(0.0));
    }
    let (k, [_, _, m]) = leading(a, x, 53)?;
    a.visit()?;
    if !(-1074..=1023).contains(&k) {
        return Ok(None);
    }
    a.visit()?;
    let bits = if k < -1022 {
        m >> (-1022 - k)
    } else {
        (u64::from((k + 1022).unsigned_abs()) << 52) + m
    };
    Ok(Some(f64::from_bits(bits)))
}

/// The same number as a fraction, from its digits and exponent (´alg:pnwidth:proof´). It is finite and not negative.
fn exact(a: &mut Account, x: f64) -> Result<Number, Fault> {
    a.visit()?;
    if x == 0.0 {
        return Number::paid("0", a);
    }
    let [high, low, ..] = x.to_be_bytes();
    let field = i32::from(u16::from_be_bytes([high, low]) >> 4);
    let m = (x.to_bits() & ((1 << 52) - 1)) | (u64::from(field != 0) << 52);
    a.visit()?;
    a.text(16)?;
    let index = Number::paid(&m.to_string(), a)?;
    producer::product(AT, &index, &power_of_two(a, field.max(1) - 1075)?, a)
}

fn exponential(a: &mut Account, y: f64) -> Result<f64, Fault> {
    let (mut term, mut total) = (1.0, 1.0);
    for j in 1..=20 {
        a.debit(0, 0, 4)?;
        term = term * y / f64::from(j);
        total += term;
    }
    Ok(total)
}

// Q of (´alg:pnwidth:activation´) in the order of (´alg:pnwidth:hint´). The quotient in the middle is 2 ln 2.
fn q(a: &mut Account, x: f64) -> Result<f64, Fault> {
    a.visit()?;
    let e = exponential(a, 2.0 * x)?;
    a.debit(0, 0, 3)?;
    let tangent = (e - 1.0) / (e + 1.0);
    a.visit()?;
    let z = exponential(a, (6_243_314_768_165_359.0 / 4_503_599_627_370_496.0) * x)?;
    a.debit(0, 0, 7)?;
    Ok((tangent * (1.0 - tangent / 400.0)).sqrt() * (z / (1.0 + z)))
}

/// The activation at a strength and its next three square roots, one for each hop (´alg:pnwidth:hint´). Doubling reads the
/// strength bit by bit without rounding, also below the normal range.
pub(in crate::epoch) fn powers(a: &mut Account, s: f64, strength: f64) -> Result<[f64; 4], Fault> {
    a.debit(0, 0, 2)?;
    let value = q(a, s / (1.0 + s))?;
    let unit = q(a, 1.0)?;
    a.debit(0, 0, 4)?;
    let mut base = (value / unit).sqrt().sqrt();
    if strength < 1.0 {
        let mut rest = strength;
        let mut product = 1.0;
        loop {
            a.visit()?;
            if rest == 0.0 {
                break;
            }
            a.debit(0, 0, 3)?;
            base = base.sqrt();
            rest *= 2.0;
            if rest >= 1.0 {
                a.debit(0, 0, 2)?;
                rest -= 1.0;
                product *= base;
            }
        }
        base = product;
    }
    a.debit(0, 0, 3)?;
    let second = base.sqrt();
    let third = second.sqrt();
    Ok([base, second, third, third.sqrt()])
}

/// The reduced amount and the count.
type Channels = [f64; 2];
/// Source, recipient and base score.
type Edge = (usize, usize, f64);

/// What stays the same in every round (´alg:pnwidth:passes´).
pub(in crate::epoch) struct Frozen {
    wall: f64,
    strength: f64,
    hops: [f64; 4],
    people: Vec<Person>,
    edges: Vec<Edge>,
}

/// The emitted part moves and the rest is kept. Only somebody whom another person reaches needs powers.
struct Person {
    lower: f64,
    upper: f64,
    moving: Channels,
    kept: Channels,
    reached: bool,
}

// Each sum takes its terms in increasing order, so that neither names nor enumeration can steer it (´alg:pnwidth:passes´).
fn collect(a: &mut Account, terms: &mut [(usize, f64)], sums: &mut [f64]) -> Result<(), Fault> {
    a.order(terms.len(), size_of::<(usize, f64)>())?;
    terms.sort_unstable_by(|x, y| x.0.cmp(&y.0).then_with(|| x.1.total_cmp(&y.1)));
    for total in &mut *sums {
        a.visit()?;
        *total = 0.0;
    }
    for &(i, value) in terms.iter() {
        a.debit(0, 0, 2)?;
        sums[i] += value;
    }
    Ok(())
}

/// One round by itself, for the controls.
#[cfg(test)]
pub(in crate::epoch) fn update(a: &mut Account, frozen: &Frozen, point: &[f64]) -> Result<Vec<f64>, Fault> {
    let mut start = rows(a, point.len())?;
    start.extend_from_slice(point);
    rounds(a, frozen, start, 1)
}

/// Every hop of a round reads the same old point, and only what arrived travels on (´alg:pninside:transport´),
/// (´alg:pnwidth:passes´). The lists are paid once for all rounds, which a call for each round could not do
/// (´conv:pnwidth:hint´).
fn rounds(a: &mut Account, frozen: &Frozen, mut point: Vec<f64>, count: usize) -> Result<Vec<f64>, Fault> {
    let n = point.len();
    let mut roots = rows(a, n)?;
    let mut moving = rows(a, n)?;
    let mut total = rows(a, n)?;
    let mut sums = rows(a, n)?;
    sums.resize(n, 0.0);
    let mut terms = rows(a, frozen.edges.len())?;
    let mut shares = rows(a, frozen.edges.len())?;
    for _ in 0..count {
        a.visit()?;
        roots.clear();
        moving.clear();
        total.clear();
        for (p, &x) in frozen.people.iter().zip(&point) {
            a.visit()?;
            moving.push(p.moving);
            total.push(p.kept);
            roots.push(if p.reached {
                a.visit()?;
                powers(a, x.max(frozen.wall), frozen.strength)?
            } else {
                [1.0; 4]
            });
        }
        for (hop, mass) in frozen.hops.into_iter().enumerate() {
            terms.clear();
            shares.clear();
            for &(from, to, base) in &frozen.edges {
                a.debit(0, 0, 2)?;
                let weight = if from == to {
                    base
                } else {
                    a.visit()?;
                    base * roots[to][hop]
                };
                terms.push((from, weight));
                shares.push(weight);
            }
            collect(a, &mut terms, &mut sums)?;
            for (&(from, _, _), weight) in frozen.edges.iter().zip(&mut shares) {
                a.debit(0, 0, 2)?;
                *weight /= sums[from];
            }
            for channel in 0..2 {
                terms.clear();
                for (&(from, to, _), share) in frozen.edges.iter().zip(&shares) {
                    a.debit(0, 0, 2)?;
                    terms.push((to, share * moving[from][channel]));
                }
                collect(a, &mut terms, &mut sums)?;
                for ((sent, kept), &arrival) in moving.iter_mut().zip(&mut total).zip(&sums) {
                    a.debit(0, 0, 3)?;
                    sent[channel] = arrival;
                    kept[channel] += arrival * mass;
                }
            }
        }
        // The list of sums is free again and becomes the next point.
        for (((slot, &old), person), [amount, count]) in sums.iter_mut().zip(&point).zip(&frozen.people).zip(total.drain(..)) {
            a.debit(0, 0, 7)?;
            let next = amount / count;
            // Adding zero turns a negative zero into the positive one on every machine. `max` may return either.
            *slot = if count > 0.0 && next.is_finite() {
                next.clamp(person.lower, person.upper) + 0.0
            } else {
                old
            };
        }
        std::mem::swap(&mut point, &mut sums);
    }
    Ok(point)
}

// One score for each occupied pair, added in increasing order like every other sum (´alg:pnwidth:bases´),
// (´alg:pnwidth:passes´).
fn combine(a: &mut Account, terms: &mut [Edge], people: &mut [Person]) -> Result<Vec<Edge>, Fault> {
    a.order(terms.len(), size_of::<Edge>())?;
    terms.sort_unstable_by(|x, y| (x.0, x.1).cmp(&(y.0, y.1)).then_with(|| x.2.total_cmp(&y.2)));
    let mut edges = rows::<Edge>(a, terms.len())?;
    for group in terms.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let (from, to, _) = group[0];
        let mut weight = 0.0;
        for term in group {
            a.debit(0, 0, 4)?;
            weight += term.2;
        }
        people[to].reached |= from != to;
        edges.push((from, to, weight));
    }
    Ok(edges)
}

/// Converts everything once in the order of (´conv:pnwidth:hint´) and gives the means of the hulls beside it as the first
/// point. The first number outside the range ends it without an answer. It is the only way to a `Frozen`, also for a case
/// that asks for a single round.
pub(in crate::epoch) fn freeze(a: &mut Account, map: &Map<'_>, hulls: &[Pair]) -> Result<Option<(Frozen, Vec<f64>)>, Fault> {
    macro_rules! take {
        ($x:expr) => {{
            let number = &$x;
            let Some(value) = convert(a, number)? else { return Ok(None) };
            value
        }};
    }
    let wall = take!(Number::paid(&map.wall.0, a)?);
    let strength = take!(*map.strength);
    let mut hops = [0.0; 4];
    for (slot, mass) in hops.iter_mut().zip(map.hops) {
        a.visit()?;
        *slot = take!(Number::paid(&mass.0, a)?);
    }
    let own = take!(*map.own);
    let mut factors = rows(a, map.factors.len())?;
    for factor in map.factors {
        a.visit()?;
        factors.push(take!(Number::paid(&factor.0, a)?));
    }
    let mut people = rows(a, hulls.len())?;
    let mut point = rows(a, hulls.len())?;
    let two = Number::paid("2", a)?;
    let unit = Number::paid(&map.u.0, a)?;
    for (pair, mass) in hulls.iter().zip(map.masses) {
        a.visit()?;
        let lo = Number::paid(&pair.lower.0, a)?;
        let lower = take!(lo);
        let hi = Number::paid(&pair.upper.0, a)?;
        let upper = take!(hi);
        point.push(take!(quotient(AT, &sum(AT, &lo, &hi, a)?, &two, a)?));
        let emission = take!(Number::paid(&mass.emission.0, a)?);
        let count = take!(Number::paid(&mass.count.0, a)?);
        let balance = take!(quotient(AT, &Number::paid(&mass.balance.0, a)?, &unit, a)?);
        a.debit(0, 0, 5)?;
        let rest = 1.0 - emission;
        people.push(Person {
            lower,
            upper,
            moving: [balance * emission, count * emission],
            kept: [balance * rest, count * rest],
            reached: false,
        });
    }
    let actors = sorted(a, map.actors, |key| (key, None))?;
    let mut terms = rows::<Edge>(a, people.len() + map.cells.len())?;
    for i in 0..people.len() {
        terms.push((i, i, own));
    }
    for (cell, &family) in map.cells.iter().zip(map.indices) {
        a.visit()?;
        a.visit()?; // Its factor (´conv:pnset:cost´).
        let factor = factors[family];
        if factor == 0.0 {
            continue;
        }
        let mut sides = [1.0; 2];
        for (slot, c) in sides.iter_mut().zip(&cell.coordinates) {
            a.visit()?;
            let text = &c.value.number.0;
            a.order(1, text.len())?;
            *slot = take!(Number::paid(text.trim_start_matches('-'), a)?);
        }
        a.debit(0, 0, 2)?;
        if sides.contains(&0.0) {
            continue;
        }
        let mut index = |key| actors.find(a, (key, None))?.map(|(i, _)| i).ok_or_else(|| identity(a));
        let from = index(&cell.author)?;
        let to = index(&cell.recipient)?;
        a.debit(0, 0, 2)?;
        let weight = if cell.coordinates.len() == 1 {
            sides[0]
        } else {
            (sides[0] * sides[1]).sqrt()
        };
        a.debit(0, 0, 1)?;
        terms.push((from, to, weight * factor));
    }
    let edges = combine(a, &mut terms, &mut people)?;
    let frozen = Frozen {
        wall,
        strength,
        hops,
        people,
        edges,
    };
    Ok(Some((frozen, point)))
}

/// The checked map and the proposal take the same selected strength (´alg:pnwidth:selected´), (´alg:pnwidth:hint´).
fn guess(a: &mut Account, map: &Map<'_>, hulls: &[Pair]) -> Result<Option<Vec<f64>>, Fault> {
    let Some((frozen, start)) = freeze(a, map, hulls)? else {
        return Ok(None);
    };
    rounds(a, &frozen, start, ROUNDS).map(Some)
}

/// Everybody's first point. If a number lies outside the range, everybody starts from the middle of the hull instead
/// (´alg:pnwidth:convert´). A round gives finite numbers from the converted hulls alone, and the exact hull has the last word.
pub(in crate::epoch) fn search(a: &mut Account, map: &Map<'_>, hulls: &[Pair]) -> Result<Vec<Fraction>, Fault> {
    let Some(point) = guess(a, map, hulls)? else {
        return middle(a, 32, hulls, hulls);
    };
    let step = Number::paid("1/4294967296", a)?;
    let two = Number::paid("2", a)?;
    let mut result = rows(a, hulls.len())?;
    for (x, hull) in point.into_iter().zip(hulls) {
        a.visit()?;
        let value = exact(a, x)?;
        result.push(project(a, &value, &step, &two, hull)?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::super::hop::Mass;
    use super::*;
    use crate::epoch::fixtures::{fraction, key};
    use crate::epoch::values::{Cell, Key, Operation};

    /// Claim: A bad last quotient keeps just its own old standing (´alg:pnwidth:passes´).
    /// Evidence: `NoCount`, Overflow and Undefined have a second person who can move (´verif:pnwidth:convert´).
    /// ´test:unit:hint-quotients´
    #[test]
    fn hint_quotients() -> Result<(), Fault> {
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        for (name, moving) in [
            ("NoCount", [1., 0.]),
            ("Overflow", [f64::from_bits(2046 << 52), f64::from_bits(1)]),
            ("Undefined", [f64::INFINITY, 1.]),
        ] {
            let home = |moving| Person {
                lower: 0.,
                upper: 3.,
                moving,
                kept: [0.; 2],
                reached: false,
            };
            let frozen = Frozen {
                wall: 0.5,
                strength: 1.,
                hops: if name == "Overflow" {
                    [1., 0., 0., 0.]
                } else {
                    [0.5, 0.25, 0.125, 0.125]
                },
                people: vec![home(moving), home([1., 2.])],
                edges: vec![(0, 0, 2.), (1, 1, 2.)],
            };
            assert_eq!(update(&mut a, &frozen, &[1., 1.])?, [1., 0.5], "{name}");
        }
        Ok(())
    }

    /// Claim: What is cut off on the way in stays off on the way back (´alg:pnwidth:convert´), (´alg:pnwidth:proof´).
    /// Evidence: One tenth lies nearer to the next number above. Rounding to nearest gives that one, and its shortest decimal
    /// spelling gives one tenth again.
    /// ´claim:pnwidth:hint-return´
    /// ´test:unit:hint-return´
    #[test]
    fn hint_return() -> Result<(), Fault> {
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let tenth = Number::paid("1/10", &mut a)?;
        let x = convert(&mut a, &tenth)?.unwrap();
        assert_eq!(exact(&mut a, x)?.text(), "7205759403792793/72057594037927936");
        Ok(())
    }

    /// Claim: The search weighs a single coordinate by its magnitude as the scores do (´verif:pnacts:one´).
    /// Evidence: Each of two attachments of three quarters adds itself and not its root. Only the start of the search would
    /// get worse by a root, so no verdict shows it, while the scores have rows of their own (´tab:pnacts:one´).
    /// ´claim:pnacts:evaluate-attachments´
    /// ´test:unit:evaluate-attachments´
    #[test]
    fn evaluate_attachments() -> Result<(), Fault> {
        use crate::epoch::fixtures::ratio;
        use crate::epoch::values::Named;

        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let [x, y] = ["A", "B"].map(|name| key(Key::ACTOR, name));
        let attachment = Named {
            name: key(Key::DECLARATION, "attachment"),
            value: ratio("-3/4", &key(Key::BOUNDARY, "t")),
        };
        let cells = [vec![], vec![attachment.clone()], vec![attachment]].map(|coordinates| Cell {
            author: x.clone(),
            acts: vec![],
            recipient: x.clone(),
            coordinates,
        });
        let refs: Vec<_> = cells.iter().collect();
        let hulls = [("3/2", "3/2"), ("1/2", "3/2")].map(|(lower, upper)| Pair {
            lower: fraction(lower),
            upper: fraction(upper),
        });
        let [half, one, two, three] = ["1/2", "1", "2", "3"].map(fraction);
        let hops = ["1/2", "1/4", "1/8", "1/8"].map(fraction);
        let person = |balance, count| Mass {
            balance,
            count,
            emission: &one,
        };
        let map = Map {
            actors: &[&x, &y],
            cells: &refs,
            own: &Number::ONE,
            factors: std::slice::from_ref(&one),
            indices: &[0; 3],
            masses: &[person(&three, &two), person(&half, &one)],
            u: &one,
            hops: &hops,
            wall: &half,
            margin: &Number::ONE,
            strength: &Number::ONE,
        };
        let (frozen, _) = freeze(&mut a, &map, &hulls)?.unwrap();
        assert_eq!(frozen.edges[0].2.to_bits(), 3.5_f64.to_bits());
        Ok(())
    }

    /// Claim: The rounds of the search are four calls of one round. Only somebody whom another person reaches needs powers
    /// (´alg:pnwidth:passes´), (´conv:pnwidth:hint´).
    /// Evidence: On the cells of (´ex:pncase:door´) only B is reached by another. A list that kept something from the round
    /// before would separate the two ways.
    /// ´claim:pnwidth:hint-rounds´
    /// ´test:unit:hint-rounds´
    #[test]
    fn hint_rounds() -> Result<(), Fault> {
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let [x, y] = ["A", "B"].map(|name| key(Key::ACTOR, name));
        let cells = [(&x, &x), (&x, &y), (&y, &y)].map(|(from, to)| Cell {
            author: from.clone(),
            acts: vec![],
            recipient: to.clone(),
            coordinates: vec![],
        });
        let hulls = [("3/2", "3/2"), ("1/2", "3/2")].map(|(lower, upper)| Pair {
            lower: fraction(lower),
            upper: fraction(upper),
        });
        let [half, one, two, three] = ["1/2", "1", "2", "3"].map(fraction);
        let hops = ["1/2", "1/4", "1/8", "1/8"].map(fraction);
        let person = |balance, count| Mass {
            balance,
            count,
            emission: &one,
        };
        let map = Map {
            actors: &[&x, &y],
            cells: &cells.each_ref(),
            own: &Number::ONE,
            factors: std::slice::from_ref(&one),
            indices: &[0; 3],
            masses: &[person(&three, &two), person(&half, &one)],
            u: &one,
            hops: &hops,
            wall: &half,
            margin: &Number::ONE,
            strength: &Number::ONE,
        };
        let (frozen, mut point) = freeze(&mut a, &map, &hulls)?.unwrap();
        assert_eq!(frozen.people.iter().map(|p| p.reached).collect::<Vec<_>>(), [false, true]);
        for _ in 0..4 {
            point = update(&mut a, &frozen, &point)?;
        }
        assert_eq!(guess(&mut a, &map, &hulls)?.unwrap(), point);
        Ok(())
    }

    /// Claim: Each family scales its coefficient before the proposal normalizes the row (´verif:pnset:search´).
    /// Evidence: The diagonal and off-diagonal scores are half those in the simultaneous update. Scaling inside the root
    /// leaves a difference of 0.173479150 instead of 0.116009873. The final proof could conceal the wrong proposal.
    /// ´claim:pnset:hint-weighted-step´
    /// ´test:unit:hint-weighted-step´
    #[test]
    fn hint_weighted_step() -> Result<(), Fault> {
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let [x, y] = ["A", "B"].map(|name| key(Key::ACTOR, name));
        let now = key(Key::BOUNDARY, "t");
        let cells = [(&x, &x), (&y, &y), (&x, &y), (&y, &x)].map(|(from, to)| Cell {
            author: from.clone(),
            acts: vec![],
            recipient: to.clone(),
            coordinates: if from == to {
                vec![]
            } else {
                ["polarity", "reaction"]
                    .map(|name| crate::epoch::values::Named {
                        name: key(Key::DECLARATION, name),
                        value: crate::epoch::fixtures::ratio("1/4", &now),
                    })
                    .to_vec()
            },
        });
        let hulls = [(); 2].map(|()| Pair {
            lower: fraction("1/2"),
            upper: fraction("3/2"),
        });
        let [half, one, two, three] = ["1/2", "1", "2", "3"].map(fraction);
        let hops = ["1/2", "1/4", "1/8", "1/8"].map(fraction);
        let person = |balance| Mass {
            balance,
            count: &two,
            emission: &one,
        };
        let map = Map {
            actors: &[&x, &y],
            cells: &cells.each_ref(),
            own: &Number::paid("1/2", &mut a)?,
            factors: &[fraction("2"), fraction("1/2")],
            indices: &[1, 1, 0, 0],
            masses: &[person(&three), person(&one)],
            u: &one,
            hops: &hops,
            wall: &half,
            margin: &Number::ONE,
            strength: &Number::ONE,
        };
        let (frozen, _) = freeze(&mut a, &map, &hulls)?.unwrap();
        let point = update(&mut a, &frozen, &[1., 1.])?;
        for (value, delta) in point.iter().zip([0.116_009_873, -0.116_009_873]) {
            assert!((value - (1.0 + delta)).abs() < 1e-9, "{point:?}");
        }
        Ok(())
    }
}
