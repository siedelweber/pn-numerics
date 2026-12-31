//! One hop of Check's trial on given scores, before any hull (´alg:pnwidth:pass´). The reading of a trial will call it at
//! the supplied point (´alg:pnwidth:read´).
//!
//! A factor of one and a term of zero are calculated like any other, although their step could be left out. Where
//! everybody emits everything to ten others that would save about a tenth of the hop, which the activations of the same
//! pass far exceed. Each way around a step would need a case of its own.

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

// What one person emits of a mass, and what stays.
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

/// Gather one channel. What arrives is rounded before the retained part joins it (´verif:pnwidth:roundings´).
fn gather(a: &mut Account, powers: &mut Powers, b: u32, incoming: &[Column], masses: &[Split]) -> Answer<Vec<Digits>> {
    let mut result = keep_list(a, masses.len())?;
    for (column, (_, kept)) in incoming.iter().zip(masses) {
        a.visit()?;
        let mut arrivals = keep_list(a, column.len())?;
        for (from, share) in column {
            a.visit()?;
            arrivals.push(product(a, powers, b, &masses[*from].0, share)?);
        }
        let mut terms: Vec<&Digits> = keep_list(a, arrivals.len())?;
        terms.extend(&arrivals);
        let received = sum(a, powers, b, &terms)?;
        result.push(sum(a, powers, b, &[&received, kept])?);
    }
    Ok(result)
}

/// B/u and 1−b are formed exactly, and every input is enclosed before its first use (´alg:pnwidth:round´). Each mass is
/// split into the emitted and the retained part before anything moves, so nothing travels two hops.
pub(in crate::epoch) fn pass(
    a: &mut Account,
    powers: &mut Powers,
    b: u32,
    u: &Fraction,
    people: &[Mass<'_>],
    scores: &[Score],
) -> Answer<Vec<Raw>> {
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
    let incoming = shares(a, powers, b, people.len(), scores)?;
    let amounts = gather(a, powers, b, &incoming, &amounts)?;
    let counts = gather(a, powers, b, &incoming, &counts)?;
    let mut result = keep_list(a, people.len())?;
    for (amount, count) in amounts.into_iter().zip(counts) {
        a.visit()?;
        let count = count.divisor(a)?;
        let image = quotient(a, powers, b, &amount, &count)?;
        result.push(Raw { amount, count, image });
    }
    Ok(result)
}
