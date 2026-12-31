//! The trial scatters emitted amounts and counts hop by hop before intersecting the image with the hulls (´alg:pnwidth:pass´).
//! A step that gives back an operand, such as a factor of one or nothing kept back, is calculated like any other. Over one
//! hop at full emission nearly half of the exact calls could go. But a pass of two people costs about a hundredth of one
//! activation, and each operation would need a second way.

use super::digits::{Digits, Powers, enclose, product, quotient, sum};
use super::producer::{self, Number};
use super::scores::Score;
use super::{Account, Epoch, Fault, Fraction, Place, place, rows};

const AT: Place = place(Epoch, "Epoch.trial");

pub(in crate::epoch) struct Mass<'a> {
    pub(in crate::epoch) balance: &'a Fraction,
    pub(in crate::epoch) count: &'a Fraction,
    pub(in crate::epoch) emission: &'a Fraction,
}

pub(in crate::epoch) struct Raw {
    pub(in crate::epoch) amount: Digits,
    pub(in crate::epoch) count: Digits,
    pub(in crate::epoch) image: Digits,
}

type Channels = (Digits, Digits);

// Both factors start from the exact emission. Subtracting its enclosure could erase a positive retention
// (´alg:pnwidth:round´).
fn split(a: &mut Account, p: &mut Powers, bits: u32, u: &Number, person: &Mass<'_>) -> Result<(Channels, Channels), Fault> {
    let balance = Number::paid(&person.balance.0, a)?;
    let reduced = producer::quotient(AT, &balance, u, a)?;
    let count = Number::paid(&person.count.0, a)?;
    let emission = Number::paid(&person.emission.0, a)?;
    let retained = producer::difference(AT, &Number::paid("1", a)?, &emission, a)?;
    let mut point = |x: &Number| enclose(a, p, bits, (x, x));
    let (amount, count) = (point(&reduced)?, point(&count)?);
    let (emission, retained) = (point(&emission)?, point(&retained)?);
    let mut scale = |part: &Digits| Ok::<_, Fault>((product(a, p, bits, part, &amount)?, product(a, p, bits, part, &count)?));
    Ok((scale(&emission)?, scale(&retained)?))
}

/// The first pair travels and the second stays home (´alg:pnwidth:rolling´).
pub(in crate::epoch) struct Rolling(Vec<(Channels, Channels)>);

pub(in crate::epoch) fn start(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    u: &Fraction,
    people: &[Mass<'_>],
) -> Result<Rolling, Fault> {
    let unit = Number::paid(&u.0, a)?;
    let mut state = rows(a, people.len())?;
    for person in people {
        a.visit()?;
        state.push(split(a, p, bits, &unit, person)?);
    }
    Ok(Rolling(state))
}

// The rounded arrival travels whole. Only its separately rounded contribution stays (´alg:pnwidth:advance´).
fn collect(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    arrivals: &[Channels],
    mass: &Digits,
    state: &mut (Channels, Channels),
) -> Result<(), Fault> {
    let (sent, kept) = state;
    let mut total = |side: fn(&Channels) -> &Digits, moving: &mut Digits, home: &mut Digits| {
        let mut terms = rows::<&Digits>(a, arrivals.len())?;
        for pair in arrivals {
            a.visit()?;
            terms.push(side(pair));
        }
        *moving = sum(a, p, bits, &terms)?;
        let part = product(a, p, bits, moving, mass)?;
        *home = sum(a, p, bits, &[home, &part])?;
        Ok::<_, Fault>(())
    };
    total(|x| &x.0, &mut sent.0, &mut kept.0)?;
    total(|x| &x.1, &mut sent.1, &mut kept.1)
}

/// Scores stand in source and recipient order. Each recipient therefore sees sources in order without a second sort
/// (´alg:pnwidth:transport´). An absent row has the empty sum, subject to the same test as any other divisor.
pub(in crate::epoch) fn advance(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    rolling: &mut Rolling,
    scores: &[Score],
    mass: &Fraction,
) -> Result<(), Fault> {
    a.visit()?;
    let people = &mut rolling.0;
    // Each list of arrivals is paid whole before it is requested, so they are counted first (´dec:pnfirst:charges´).
    let mut counts = rows::<usize>(a, people.len())?;
    counts.resize(people.len(), 0);
    for score in scores {
        a.visit()?;
        counts[score.to] += 1;
    }
    let mut arrivals = rows::<Vec<Channels>>(a, people.len())?;
    for count in counts {
        arrivals.push(rows(a, count)?);
    }
    let mut rest = scores;
    for (from, (sent, _)) in people.iter().enumerate() {
        a.visit()?;
        let mut length = 0;
        for score in rest {
            a.visit()?;
            a.order(1, size_of::<usize>())?;
            if score.from != from {
                break;
            }
            length += 1;
        }
        let (row, tail) = rest.split_at(length);
        rest = tail;
        let mut terms = rows::<&Digits>(a, length)?;
        terms.extend(row.iter().map(|score| &score.weight));
        let divisor = sum(a, p, bits, &terms)?;
        divisor.positive(a)?;
        for score in row {
            a.visit()?;
            let share = quotient(a, p, bits, &score.weight, &divisor)?;
            arrivals[score.to].push((product(a, p, bits, &sent.0, &share)?, product(a, p, bits, &sent.1, &share)?));
        }
    }
    let value = Number::paid(&mass.0, a)?;
    let weight = enclose(a, p, bits, (&value, &value))?;
    for (incoming, state) in arrivals.iter().zip(people) {
        a.visit()?;
        collect(a, p, bits, incoming, &weight, state)?;
    }
    Ok(())
}

pub(in crate::epoch) fn finish(a: &mut Account, p: &mut Powers, bits: u32, rolling: Rolling) -> Result<Vec<Raw>, Fault> {
    let mut result = rows::<Raw>(a, rolling.0.len())?;
    for (_, (amount, count)) in rolling.0 {
        a.visit()?;
        count.positive(a)?;
        let image = quotient(a, p, bits, &amount, &count)?;
        result.push(Raw { amount, count, image });
    }
    Ok(result)
}

/// The one-hop pass for private controls, a single prefix of mass one (´alg:pnwidth:rolling´).
pub(in crate::epoch) fn pass(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    u: &Fraction,
    people: &[Mass<'_>],
    scores: &[Score],
) -> Result<Vec<Raw>, Fault> {
    let mut rolling = start(a, p, bits, u, people)?;
    let one = Number::paid("1", a)?.into_fraction();
    advance(a, p, bits, &mut rolling, scores, &one)?;
    finish(a, p, bits, rolling)
}
