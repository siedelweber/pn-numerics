//! The two channels of Check's trial over one hop or several on given scores, before any hull (´alg:pnwidth:rolling´).
//! The proof of an image goes over all hops of its map (´alg:pnwidth:map-four´).
//!
//! A factor of one and a term of zero are calculated like any other, although their step could be left out
//! (´alg:pnwidth:pass´). The mass of a single hop is such a factor too. Where everybody emits everything to ten others,
//! about ten of the fifty rounded steps for each person could go. The activations of the same pass far exceed all fifty,
//! and each way around a step would need a case of its own.

use super::super::arithmetic::verifier as exact;
use super::books::keep_list;
use super::digits::{Digits, Powers, enclose, product, quotient, sum};
use super::{Account, Fault, Fraction, Number, epoch};

type Answer<T> = Result<T, Fault>;

/// What one person gives another before the row is divided. Both stand as positions among the frozen Actors.
pub(in crate::epoch) struct Score {
    pub from: usize,
    pub to: usize,
    pub weight: Digits,
}

/// The frozen balance, cumulative count and emission of one person.
pub(in crate::epoch) struct Mass<'a> {
    pub balance: &'a Fraction,
    pub count: &'a Fraction,
    pub emission: &'a Fraction,
}

/// What one person has after the hop, the amount already divided by u, and the quotient of the two.
pub(in crate::epoch) struct Raw {
    pub amount: Digits,
    pub count: Digits,
    pub image: Digits,
}

// Whoever reaches one person, each with the share that this person gets.
type Column = Vec<(usize, Digits)>;

// Of one person's mass the part on its way and the part collected, which begins as what stays (´alg:pnwidth:rolling´).
type Split = (Digits, Digits);

/// An empty list for each person, with a paid slot for every time that the person is named. A list that grew slot by
/// slot would be moved each time, and nobody pays for that.
fn slots<T>(a: &mut Account, people: usize, named: impl Iterator<Item = usize>) -> Answer<Vec<Vec<T>>> {
    let mut counts = keep_list(a, people)?;
    counts.resize(people, 0_usize);
    for person in named {
        a.visit()?;
        counts[person] += 1;
    }
    let mut lists = keep_list(a, people)?;
    for count in counts {
        a.visit()?;
        lists.push(keep_list(a, count)?);
    }
    Ok(lists)
}

/// Scan the columns twice, first for the row of each source and then for its shares (´alg:pnwidth:transport´). In this
/// order each row is added by increasing recipient, and each recipient finds its sources in order.
fn shares(a: &mut Account, powers: &mut Powers, b: u32, people: usize, scores: &[Score]) -> Answer<Vec<Column>> {
    let mut columns: Vec<&Score> = keep_list(a, scores.len())?;
    columns.extend(scores);
    a.order(columns.len(), size_of::<(usize, usize)>())?;
    columns.sort_unstable_by_key(|score| (score.to, score.from));
    let mut rows = slots(a, people, scores.iter().map(|score| score.from))?;
    for score in &columns {
        a.visit()?;
        rows[score.from].push(&score.weight);
    }
    let mut totals = keep_list(a, people)?;
    for row in &rows {
        a.visit()?;
        totals.push(sum(a, powers, b, row)?.divisor(a)?);
    }
    let mut incoming = slots(a, people, scores.iter().map(|score| score.to))?;
    for score in columns {
        a.visit()?;
        let share = quotient(a, powers, b, &score.weight, &totals[score.from])?;
        incoming[score.to].push((score.from, share));
    }
    Ok(incoming)
}

/// Both channels between two hops, people in Actor order.
pub(in crate::epoch) struct Rolling {
    amounts: Vec<Split>,
    counts: Vec<Split>,
}

/// B/u and 1−b are formed exactly, and every input is enclosed before its first use (´alg:pnwidth:round´). Emission enters
/// here alone, so nothing is emitted or retained twice.
pub(in crate::epoch) fn start(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    u: &Fraction,
    people: &[Mass<'_>],
) -> Answer<Rolling> {
    let place = epoch("Epoch.trial");
    let unit = Number::paid(&u.0, a)?;
    let one = Number::paid("1", a)?;
    let mut amounts = keep_list(a, people.len())?;
    let mut counts = keep_list(a, people.len())?;
    for person in people {
        a.visit()?;
        let balance = Number::paid(&person.balance.0, a)?;
        let reduced = exact::quotient(place, &balance, &unit, a)?;
        let emission = Number::paid(&person.emission.0, a)?;
        let rest = exact::difference(place, &one, &emission, a)?;
        let sent = enclose(a, powers, b, (&emission, &emission))?;
        let kept = enclose(a, powers, b, (&rest, &rest))?;
        let heads = Number::paid(&person.count.0, a)?;
        let mut split = |mass: &Number| {
            let mass = enclose(a, powers, b, (mass, mass))?;
            Ok::<_, Fault>((product(a, powers, b, &mass, &sent)?, product(a, powers, b, &mass, &kept)?))
        };
        amounts.push(split(&reduced)?);
        counts.push(split(&heads)?);
    }
    Ok(Rolling { amounts, counts })
}

/// One channel over one hop. The complete arrival is rounded, then its product with the depth mass, then the sum with what
/// has been collected. Only the first of the three goes on (´alg:pnwidth:advance´).
fn gather(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    incoming: &[Column],
    masses: &[Split],
    depth: &Digits,
) -> Answer<Vec<Split>> {
    let mut result = keep_list(a, masses.len())?;
    for (column, (_, collected)) in incoming.iter().zip(masses) {
        a.visit()?;
        let mut arrivals = keep_list(a, column.len())?;
        for (from, share) in column {
            a.visit()?;
            arrivals.push(product(a, powers, b, &masses[*from].0, share)?);
        }
        let mut terms: Vec<&Digits> = keep_list(a, arrivals.len())?;
        terms.extend(&arrivals);
        let received = sum(a, powers, b, &terms)?;
        let part = product(a, powers, b, &received, depth)?;
        let total = sum(a, powers, b, &[collected, &part])?;
        result.push((received, total));
    }
    Ok(result)
}

/// Both channels are complete before either replaces the old one (´alg:pnwidth:advance´).
pub(in crate::epoch) fn advance(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    rolling: &mut Rolling,
    scores: &[Score],
    mass: &Fraction,
) -> Answer<()> {
    a.visit()?;
    let incoming = shares(a, powers, b, rolling.amounts.len(), scores)?;
    let value = Number::paid(&mass.0, a)?;
    let depth = enclose(a, powers, b, (&value, &value))?;
    let amounts = gather(a, powers, b, &incoming, &rolling.amounts, &depth)?;
    let counts = gather(a, powers, b, &incoming, &rolling.counts, &depth)?;
    *rolling = Rolling { amounts, counts };
    Ok(())
}

/// Divide what has been collected and drop what the last hop would send on (´alg:pnwidth:rolling´).
pub(in crate::epoch) fn finish(a: &mut Account, powers: &mut Powers, b: u32, rolling: Rolling) -> Answer<Vec<Raw>> {
    let Rolling { amounts, counts } = rolling;
    let mut result = keep_list(a, amounts.len())?;
    for ((_, amount), (_, count)) in amounts.into_iter().zip(counts) {
        a.visit()?;
        let count = count.divisor(a)?;
        let image = quotient(a, powers, b, &amount, &count)?;
        result.push(Raw { amount, count, image });
    }
    Ok(result)
}

/// One hop of mass one, for the controls of a single hop (´alg:pnwidth:rolling´).
#[cfg(test)]
pub(in crate::epoch) fn pass(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    u: &Fraction,
    people: &[Mass<'_>],
    scores: &[Score],
) -> Answer<Vec<Raw>> {
    let mut rolling = start(a, powers, b, u, people)?;
    let one = Number::paid("1", a)?.into_fraction();
    advance(a, powers, b, &mut rolling, scores, &one)?;
    finish(a, powers, b, rolling)
}
