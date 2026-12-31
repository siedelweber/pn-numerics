//! Reach from frozen sources, then the image at zero width (´alg:pnfirst:width´), (´alg:pnfirst:image´).
//! At a positive width the fence and then an exact hop or a proved trial (´alg:pnwidth:verdict´).
use super::super::ordering::sorted;
use super::super::values::{Cell, FaultKind, Fraction, Hull, Key, Pair, Source, Standing};
use super::accounts::{Edge, Frozen};
use super::fence::{FENCE, fence};
use super::hop::Mass as TrialMass;
use super::producer::Number;
use super::propose::{Map, outgoing, propose, trial};
use super::{
    Account, Attempt, Epoch, FUNDS, Fault, Image, Input, Ledger, Operand, Phase, Place, Quantity, RangeSupport, Shown, Solution,
    Subject, Support, Value, Verdict, at, calculate, current, integer, literal, place, producer, rows, show, zero,
};

fn order(a: &mut Account, left: &Value, right: &Value) -> Result<std::cmp::Ordering, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let x = producer::read(loc, &left.number, a)?;
    let y = producer::read(loc, &right.number, a)?;
    producer::order(loc, &x, &y, a)
}

type Ends<'a> = (&'a Value, &'a Value);

// Read the previous hop throughout. The diagonal carries an arrival even through a silent relay (´alg:pnwidth:reach´).
pub(in crate::epoch) fn reach(a: &mut Account, hops: usize, sources: &[Source], edges: &[Edge]) -> Result<Vec<Hull>, Fault> {
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let loc = place(Epoch, "Epoch.width");
    let nil = literal(a, loc, "0")?;
    let mut ends = rows::<Option<Ends<'_>>>(a, sources.len())?;
    let mut incoming = rows::<Option<Ends<'_>>>(a, sources.len())?;
    for source in sources {
        a.visit()?;
        let b = producer::read(loc, &source.emission.number, a)?;
        let emits = producer::order(loc, &b, &nil, a)?.is_gt();
        ends.push(emits.then_some((&source.rate, &source.rate)));
    }
    for _ in 0..hops {
        a.visit()?;
        incoming.clear();
        for pair in &ends {
            a.visit()?;
            incoming.push(*pair);
        }
        for edge in edges {
            a.visit()?;
            if let Some(sent) = ends[edge.from] {
                incoming[edge.to] = Some(include(a, incoming[edge.to], sent)?);
            }
        }
        std::mem::swap(&mut ends, &mut incoming);
    }
    let mut hulls = rows::<Hull>(a, sources.len())?;
    for (source, pair) in sources.iter().zip(ends) {
        a.visit()?;
        // What stays at home has the person's own rate. An emitter has it already by the diagonal (´arg:pnwidth:reach´).
        let (least, greatest) = include(a, pair, (&source.rate, &source.rate))?;
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            least: a.keep(least)?,
            greatest: a.keep(greatest)?,
        });
    }
    Ok(hulls)
}

// The first arrival at an empty place supplies both ends (´alg:pnwidth:reach´).
fn include<'a>(a: &mut Account, pair: Option<Ends<'a>>, (low, high): Ends<'a>) -> Result<Ends<'a>, Fault> {
    let Some((least, greatest)) = pair else {
        return Ok((low, high));
    };
    let least = if order(a, low, least)?.is_lt() { low } else { least };
    let greatest = if order(a, high, greatest)?.is_gt() { high } else { greatest };
    Ok((least, greatest))
}

// The largest difference over all hulls. None stands for zero, also without authors (´alg:pnwidth:join´).
pub(super) fn width(a: &mut Account, hulls: &[Hull]) -> Result<Option<Number>, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let mut widest = None;
    for hull in hulls {
        a.visit()?;
        let low = producer::read(loc, &hull.least.number, a)?;
        let high = producer::read(loc, &hull.greatest.number, a)?;
        if producer::order(loc, &low, &high, a)?.is_lt() {
            let span = producer::difference(loc, &high, &low, a)?;
            let wider = match &widest {
                Some(previous) => producer::order(loc, &span, previous, a)?.is_gt(),
                None => true,
            };
            if wider {
                widest = Some(span);
            }
        }
    }
    Ok(widest)
}

fn exact(a: &mut Account, value: &Value) -> Result<Support, Fault> {
    Ok(Support::Exact(Box::new(a.copy(value)?)))
}

const RUNG: Place = place(Epoch, "Epoch.rung");

fn ratio(a: &mut Account, now: &Key, loc: Place, text: &'static str) -> Result<Value, Fault> {
    let n = literal(a, loc, text)?;
    a.value(&Quantity::Ratio, now, now, n.into_fraction())
}

// The sole attempt stands at rung one with both ends of its product (´alg:pnwidth:choose´).
fn attempt(a: &mut Account, now: &Key, ends: Pair) -> Result<Attempt, Fault> {
    a.row::<RangeSupport>()?;
    let range = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: a.keep(now)?,
        vintage: a.keep(now)?,
        lower: ends.lower,
        upper: ends.upper,
    };
    a.row::<Attempt>()?;
    Ok(Attempt {
        rung: ratio(a, now, RUNG, "1")?,
        mc: Support::Range(Box::new(range)),
    })
}

fn recover(a: &mut Account, s: &Subject<'_>, frozen: &Frozen, hulls: &[Hull], ledger: &Ledger) -> Result<Vec<Arrival>, Fault> {
    // Sources, hulls and ledger rows all follow the sorted funding index. B and H have not changed since the freeze
    // (´alg:pnwidth:hop´).
    let mut people = rows::<FrozenRow<'_>>(a, hulls.len())?;
    for (((source, hull), author), (i, _)) in frozen
        .sources
        .iter()
        .zip(hulls)
        .zip(&ledger.authors)
        .zip(s.maps.funding.rows())
    {
        a.visit()?;
        people.push(FrozenRow {
            funding: *i,
            balance: &author.columns.balance,
            count: &author.columns.count,
            source,
            hull,
        });
    }
    anchor(a, &s.causes.frame.current, &s.quantities.amount, &s.u, &people, &frozen.cells)
}

// Compare the assembled answer with the product and the hop on which it rests, without repeating either
// (´alg:pnwidth:verdict´), (´req:pninside:certify´). Only a rung that did not pass leads here, so zero is selected.
pub(super) fn verify(
    a: &mut Account,
    s: &Subject<'_>,
    solution: &Solution,
    pair: &Pair,
    arrivals: &[Arrival],
) -> Result<(), Fault> {
    verify_attempt(a, s, solution, pair, "0")?;
    if !a.same(&solution.image, &Image::Unique)? {
        return Err(a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.trial"), "identity"));
    }
    compare_rows(a, &solution.standing, arrivals.iter().map(|arrival| &arrival.standing))?;
    a.phase(Phase::Production);
    Ok(())
}

// Attempt and selection come first on either rung (´alg:pnwidth:release´). The phase stays open for what follows.
fn verify_attempt(a: &mut Account, s: &Subject<'_>, solution: &Solution, pair: &Pair, rung: &'static str) -> Result<(), Fault> {
    a.phase(Phase::Verification);
    let [out] = solution.attempts.as_slice() else {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    };
    a.visit()?;
    let Support::Range(range) = &out.mc else {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    };
    let now = &s.causes.frame.current;
    let unit = ratio(a, now, FENCE, "1")?;
    let selected = ratio(a, now, FENCE, rung)?;
    if !a.same(&out.rung, &unit)?
        || !a.same(&solution.rung, &selected)?
        || !a.same(&range.quantity, &unit.quantity)?
        || !a.same(&range.boundary, &unit.boundary)?
        || !a.same(&range.vintage, &unit.vintage)?
        || !a.same(&range.lower, &pair.lower)?
        || !a.same(&range.upper, &pair.upper)?
    {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    }
    Ok(())
}

pub(super) fn solve(a: &mut Account, subject: &Subject<'_>, frozen: Frozen, ledger: &Ledger) -> Result<Solution, Fault> {
    let now = &subject.causes.frame.current;
    let hulls = reach(a, subject.depth(), &frozen.sources, &frozen.edges)?;
    if let Some(w) = width(a, &hulls)? {
        return anchored(a, subject, frozen, ledger, hulls, w);
    }
    let standing = image(a, subject, &hulls)?;
    let nil = zero(a, &Quantity::Ratio, now, now)?;
    let loc = place(Epoch, "Epoch.width");
    let ends = Pair {
        lower: literal(a, loc, "0")?.into_fraction(),
        upper: literal(a, loc, "0")?.into_fraction(),
    };
    let attempt = attempt(a, now, ends)?;
    let rung = a.keep(&attempt.rung)?;
    Ok(Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: exact(a, &nil)?,
        attempts: vec![attempt],
        rung,
        image: Image::Unique,
    })
}

// A pass at rung one needs a trial. A failure and a settled straddle both select zero, where the hop is exact
// (´tab:pnwidth:choose´), (´alg:pnwidth:verdict´).
fn anchored(
    a: &mut Account,
    subject: &Subject<'_>,
    frozen: Frozen,
    ledger: &Ledger,
    hulls: Vec<Hull>,
    w: Number,
) -> Result<Solution, Fault> {
    let now = &subject.causes.frame.current;
    let (pair, verdict) = fence(a, subject.depth(), &w, &subject.wall)?;
    if verdict == Verdict::Pass {
        return tilted(a, subject, frozen, ledger, hulls, w, &pair);
    }
    let arrivals = recover(a, subject, &frozen, &hulls, ledger)?;
    let mut standing = rows::<Standing>(a, arrivals.len())?;
    for arrival in &arrivals {
        a.visit()?;
        standing.push(a.keep(&arrival.standing)?);
    }
    let ends = a.keep(&pair)?;
    let attempt = attempt(a, now, ends)?;
    let solution = Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: point(a, now, &Quantity::Ratio, w)?,
        attempts: vec![attempt],
        rung: ratio(a, now, RUNG, "0")?,
        image: Image::Unique,
    };
    verify(a, subject, &solution, &pair, &arrivals)?;
    Ok(solution)
}

// The frozen order binds each mass to its actor and the same hull throughout (´conv:pnwidth:trial-join´).
fn tilted(
    a: &mut Account,
    s: &Subject<'_>,
    frozen: Frozen,
    ledger: &Ledger,
    hulls: Vec<Hull>,
    w: Number,
    pair: &Pair,
) -> Result<Solution, Fault> {
    let now = &s.causes.frame.current;
    let count = hulls.len();
    let mut actors = rows::<&Key>(a, count)?;
    let mut masses = rows::<TrialMass<'_>>(a, count)?;
    let mut bounds = rows::<Pair>(a, count)?;
    for ((source, author), hull) in frozen.sources.iter().zip(&ledger.authors).zip(&hulls) {
        a.visit()?;
        a.visit()?;
        a.visit()?;
        actors.push(&author.actor);
        masses.push(TrialMass {
            balance: &author.columns.balance.number,
            count: &author.columns.count.number,
            emission: &source.emission.number,
        });
        bounds.push(Pair {
            lower: a.keep(&hull.least.number)?,
            upper: a.keep(&hull.greatest.number)?,
        });
    }
    let mut cells = rows::<&Cell>(a, frozen.cells.len())?;
    for cell in &frozen.cells {
        a.visit()?;
        cells.push(cell);
    }
    // The accepted masses in their order, one for each hop (´alg:pnwidth:map-four´).
    let mut hops = rows::<Fraction>(a, s.depth())?;
    for mass in &s.causes.standing.depth_masses {
        a.visit()?;
        hops.push(a.keep(&mass.number)?);
    }
    let map = Map {
        hops: &hops,
        actors: &actors,
        cells: &cells,
        masses: &masses,
        u: &s.causes.present.numeraire.number,
        wall: &s.causes.present.wall.number,
    };
    let accepted = propose(a, &map, &bounds, &pair.upper)?;
    let image = trial(a, now, &actors, &accepted)?;
    let expected = recovered(a, s, &actors, &accepted.ranges)?;
    let mut standing = rows::<Standing>(a, count)?;
    for row in &expected {
        a.visit()?;
        standing.push(a.keep(row)?);
    }
    let ends = a.keep(pair)?;
    let attempt = attempt(a, now, ends)?;
    let solution = Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: point(a, now, &Quantity::Ratio, w)?,
        attempts: vec![attempt],
        rung: ratio(a, now, RUNG, "1")?,
        image,
    };
    verify_attempt(a, s, &solution, pair, "1")?;
    outgoing(a, now, &actors, &pair.upper, &bounds, &accepted, &solution.image)?;
    a.phase(Phase::Verification);
    compare_rows(a, &solution.standing, expected.iter())?;
    a.phase(Phase::Production);
    Ok(solution)
}

// Only at width zero, where each hull is a single point (´alg:pnfirst:image´).
pub(super) fn image(a: &mut Account, subject: &Subject<'_>, hulls: &[Hull]) -> Result<Vec<Standing>, Fault> {
    let mut standing = rows::<Standing>(a, hulls.len())?;
    for (hull, (i, _)) in hulls.iter().zip(subject.maps.funding.rows()) {
        a.visit()?;
        let location = at(place(Input, FUNDS), *i);
        let rate = producer::read(location, &hull.least.number, a)?;
        let amount = calculate(a, "multiply", "full", None, |a| {
            producer::product(location, &subject.u, &rate, a)
        })?;
        a.row::<Value>()?;
        let full = current(a, subject, &subject.quantities.amount, &amount)?;
        standing.push(Standing {
            actor: a.keep(&hull.actor)?,
            reduced: exact(a, &hull.least)?,
            full: Support::Exact(Box::new(full)),
        });
    }
    Ok(standing)
}

const ANCHOR: Place = place(Epoch, "Epoch.anchor");

// The supplied position belongs to the funding list, independent of the Actor order here (´alg:pnwidth:hop´).
pub(in crate::epoch) struct FrozenRow<'a> {
    pub funding: usize,
    pub balance: &'a Value,
    pub count: &'a Value,
    pub source: &'a Source,
    pub hull: &'a Hull,
}

// The amount is already divided by u. Both fractions include the retained part (´req:pnwidth:hop´).
pub(in crate::epoch) struct Arrival {
    pub amount: Fraction,
    pub count: Fraction,
    pub standing: Standing,
}

fn identity(a: &Account) -> Fault {
    a.fault(FaultKind::BackendFailure, ANCHOR, "identity")
}

// Only clipped, canonical coordinates reach this point. A zero on either axis wins even beside a fraction
// (´alg:pnwidth:weight´).
fn positive(a: &mut Account, cell: &Cell) -> Result<bool, Fault> {
    let mut unit = true;
    for coordinate in &cell.coordinates {
        a.visit()?;
        let text = coordinate.value.number.0.as_bytes();
        if a.equal(text, b"0")? {
            return Ok(false);
        }
        if !a.equal(text, b"1")? && !a.equal(text, b"-1")? {
            unit = false;
        }
    }
    if !unit {
        let fault = a.fault(FaultKind::Unsupported, ANCHOR, "root");
        let author = a.keep(&cell.author)?;
        return Err(show(a, fault, None, Shown::One(Operand::Key(author)))?);
    }
    Ok(true)
}

type Scores = Vec<Vec<(usize, usize)>>;

// Keep one slot per positive pair. The implicit home base participates in the same normalization as the cells
// (´alg:pnwidth:masses´). A slice length plus one fits because the paid cells have nonzero size.
pub(super) fn scores(a: &mut Account, people: &[FrozenRow<'_>], cells: &[Cell]) -> Result<Scores, Fault> {
    let actors = sorted(a, people, |row| (&row.source.actor, None))?;
    let mut pairs = rows::<(usize, usize)>(a, cells.len())?;
    for cell in cells {
        a.visit()?;
        if positive(a, cell)? {
            let mut offset = |key: &Key| actors.find(a, (key, None))?.map(|(i, _)| i).ok_or_else(|| identity(a));
            pairs.push((offset(&cell.author)?, offset(&cell.recipient)?));
        }
    }
    a.order(pairs.len(), size_of::<(usize, usize)>())?;
    pairs.sort_unstable();
    let mut matrix = rows::<Vec<(usize, usize)>>(a, people.len())?;
    let mut rest = pairs.as_slice();
    for from in 0..people.len() {
        let mut length = 0;
        for &(author, _) in rest {
            a.visit()?;
            a.order(1, size_of::<usize>())?;
            if author != from {
                break;
            }
            length += 1;
        }
        let mut row = rows::<(usize, usize)>(a, length + 1)?;
        row.push((from, 1));
        for &(_, to) in &rest[..length] {
            a.visit()?;
            a.order(1, size_of::<usize>())?;
            if to == from {
                a.visit()?;
                row[0].1 += 1;
                continue;
            }
            let last = row.len() - 1;
            a.visit()?;
            a.order(1, size_of::<usize>())?;
            if row[last].0 == to {
                row[last].1 += 1;
            } else {
                row.push((to, 1));
            }
        }
        rest = &rest[length..];
        matrix.push(row);
    }
    Ok(matrix)
}

struct Mass {
    amount: Number,
    count: Number,
}

impl Mass {
    fn scaled(&self, a: &mut Account, factor: &Number) -> Result<Self, Fault> {
        Ok(Self {
            amount: producer::product(ANCHOR, &self.amount, factor, a)?,
            count: producer::product(ANCHOR, &self.count, factor, a)?,
        })
    }

    fn add(&mut self, a: &mut Account, part: &Self) -> Result<(), Fault> {
        a.visit()?;
        self.amount = producer::sum(ANCHOR, &self.amount, &part.amount, a)?;
        self.count = producer::sum(ANCHOR, &self.count, &part.count, a)?;
        Ok(())
    }
}

fn scatter(a: &mut Account, u: &Number, people: &[FrozenRow<'_>], cells: &[Cell]) -> Result<Vec<Mass>, Fault> {
    let matrix = scores(a, people, cells)?;
    let mut incoming = rows::<Mass>(a, people.len())?;
    for _ in people {
        incoming.push(Mass {
            amount: literal(a, ANCHOR, "0")?,
            count: literal(a, ANCHOR, "0")?,
        });
    }
    let one = literal(a, ANCHOR, "1")?;
    for (from, (person, row)) in people.iter().zip(matrix).enumerate() {
        a.visit()?;
        a.visit()?;
        let balance = producer::read(ANCHOR, &person.balance.number, a)?;
        let source = Mass {
            amount: producer::quotient(ANCHOR, &balance, u, a)?,
            count: producer::read(ANCHOR, &person.count.number, a)?,
        };
        let b = producer::read(ANCHOR, &person.source.emission.number, a)?;
        let retained = producer::difference(ANCHOR, &one, &b, a)?;
        let home = source.scaled(a, &retained)?;
        incoming[from].add(a, &home)?;
        let sent = source.scaled(a, &b)?;
        let mut total = 0;
        for &(_, weight) in &row {
            a.visit()?;
            total += weight;
        }
        let denominator = integer(a, ANCHOR, total)?;
        for (to, weight) in row {
            a.visit()?;
            let numerator = integer(a, ANCHOR, weight)?;
            let share = producer::quotient(ANCHOR, &numerator, &denominator, a)?;
            let part = sent.scaled(a, &share)?;
            incoming[to].add(a, &part)?;
        }
    }
    Ok(incoming)
}

pub(super) fn point(a: &mut Account, now: &Key, quantity: &Quantity, n: Number) -> Result<Support, Fault> {
    a.row::<Value>()?;
    Ok(Support::Exact(Box::new(a.value(quantity, now, now, n.into_fraction())?)))
}

// Equal ends come as one number. The row around the box pays for the tag and pointer, and the digits were paid when they
// were calculated. The value behind the pointer and its dates are left (´tab:pnfirst:charges´).
pub(super) fn support(
    a: &mut Account,
    now: &Key,
    quantity: &Quantity,
    lower: Number,
    upper: Option<Number>,
) -> Result<Support, Fault> {
    let Some(upper) = upper else {
        return point(a, now, quantity, lower);
    };
    a.row::<RangeSupport>()?;
    Ok(Support::Range(Box::new(RangeSupport {
        quantity: a.keep(quantity)?,
        boundary: a.keep(now)?,
        vintage: a.keep(now)?,
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    })))
}

// People come in Actor key order and cells by their first act, as both stand once frozen (´alg:pnwidth:weight´).
// The incoming quotient is bounded by the rates of contributors, even where it differs from the frozen home rate
// (´req:pnwidth:hop´). Only the final multiplication belongs to the funding row (´tab:pnwidth:anchor-stops´).
pub(in crate::epoch) fn anchor(
    a: &mut Account,
    now: &Key,
    unit: &Quantity,
    u: &Number,
    people: &[FrozenRow<'_>],
    cells: &[Cell],
) -> Result<Vec<Arrival>, Fault> {
    let incoming = scatter(a, u, people, cells)?;
    let mut result = rows::<Arrival>(a, people.len())?;
    let nil = literal(a, ANCHOR, "0")?;
    for (person, mass) in people.iter().zip(incoming) {
        a.visit()?;
        a.visit()?;
        if !producer::order(ANCHOR, &mass.count, &nil, a)?.is_gt() {
            return Err(identity(a));
        }
        let ratio = producer::quotient(ANCHOR, &mass.amount, &mass.count, a)?;
        a.visit()?;
        let low = producer::read(ANCHOR, &person.hull.least.number, a)?;
        if producer::order(ANCHOR, &ratio, &low, a)?.is_lt() {
            return Err(identity(a));
        }
        let high = producer::read(ANCHOR, &person.hull.greatest.number, a)?;
        if producer::order(ANCHOR, &ratio, &high, a)?.is_gt() {
            return Err(identity(a));
        }
        let loc = at(place(Input, FUNDS), person.funding);
        let full = calculate(a, "multiply", "full", None, |a| producer::product(loc, u, &ratio, a))?;
        a.visit()?;
        let standing = Standing {
            actor: a.keep(&person.source.actor)?,
            reduced: point(a, now, &Quantity::Ratio, ratio)?,
            full: point(a, now, unit, full)?,
        };
        result.push(Arrival {
            amount: mass.amount.into_fraction(),
            count: mass.count.into_fraction(),
            standing,
        });
    }
    Ok(result)
}

// Compare the complete supports, including their tags and dates (´alg:pnwidth:release´).
fn compare_rows<'a>(
    a: &mut Account,
    rows: &[Standing],
    expected: impl ExactSizeIterator<Item = &'a Standing>,
) -> Result<(), Fault> {
    if rows.len() != expected.len() {
        return Err(identity(a));
    }
    for (row, original) in rows.iter().zip(expected) {
        a.visit()?;
        a.visit()?;
        if !a.same(row, original)? {
            return Err(identity(a));
        }
    }
    Ok(())
}

// Each standing at the funding row of its person. The lower end is multiplied first, and equal ends once
// (´alg:pnwidth:recover´). The digits read for the product move into the reduced standing.
fn recovered(a: &mut Account, s: &Subject<'_>, actors: &[&Key], ranges: &[Pair]) -> Result<Vec<Standing>, Fault> {
    let now = &s.causes.frame.current;
    let mut standing = rows::<Standing>(a, actors.len())?;
    for ((actor, pair), (i, _)) in actors.iter().zip(ranges).zip(s.maps.funding.rows()) {
        a.visit()?;
        a.visit()?;
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let scale = |a: &mut Account, end: &Fraction| -> Result<(Number, Number), Fault> {
            let rate = producer::read(loc, end, a)?;
            let full = calculate(a, "multiply", "full", None, |a| producer::product(loc, &s.u, &rate, a))?;
            Ok((rate, full))
        };
        let (rate, full) = scale(a, &pair.lower)?;
        let single = a.equal(pair.lower.0.as_bytes(), pair.upper.0.as_bytes())?;
        let upper = if single { None } else { Some(scale(a, &pair.upper)?) };
        let (upper_rate, upper_full) = upper.unzip();
        standing.push(Standing {
            actor: a.keep(*actor)?,
            reduced: support(a, now, &Quantity::Ratio, rate, upper_rate)?,
            full: support(a, now, &s.quantities.amount, full, upper_full)?,
        });
    }
    Ok(standing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::fixtures::{fraction, key, power};
    use crate::epoch::values::Operation;

    /// Claim: Equal ends collapse on both scales, a product too large stops at its person's funding row, and the last end
    /// takes part in verification (´verif:pnwidth:standing´).
    /// Evidence: Doubling [1/2,3/4] gives [1,3/2]. At u=2⁴⁰⁹⁵ only the product of the upper end 2 is too large, and B comes
    /// first among the funds, so a place counted along the Actors shows. Altering only the last end defeats a lower-only
    /// check.
    /// ´claim:pnwidth:evaluate-full-ends´
    /// ´test:unit:evaluate-full-ends´
    #[test]
    fn evaluate_full_ends() -> Result<(), Fault> {
        let causes = super::super::tests::writers();
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let mut s = super::super::prepare(&mut a, &causes)?;
        let people = ["A", "B"].map(|id| key(Key::ACTOR, id));
        let actors = [&people[0], &people[1]];
        let ranges = |lower, upper| {
            [["1", "1"], [lower, upper]].map(|[lower, upper]| Pair {
                lower: fraction(lower),
                upper: fraction(upper),
            })
        };
        s.u = literal(&mut a, ANCHOR, "2")?;
        let original = recovered(&mut a, &s, &actors, &ranges("1/2", "3/4"))?;
        let [first, second] = original.as_slice() else {
            panic!("two persons")
        };
        for (form, number) in [(&first.reduced, "1"), (&first.full, "2")] {
            assert!(matches!(form, Support::Exact(x) if x.number == fraction(number)));
        }
        for (form, lower, upper) in [(&second.reduced, "1/2", "3/4"), (&second.full, "1", "3/2")] {
            assert!(matches!(form, Support::Range(x) if x.lower == fraction(lower) && x.upper == fraction(upper)));
        }
        s.u = Number::paid(&power(4095), &mut a)?;
        let stop = recovered(&mut a, &s, &actors, &ranges("1", "2")).unwrap_err();
        assert_eq!((stop.place, stop.predicate), (at(place(Input, FUNDS), 0), "size"));
        let product = Shown::Calculation {
            operation: "multiply",
            column: Some("full"),
            term: None,
        };
        assert_eq!(stop.witness.as_ref().map(|witness| &witness.shown), Some(&product));
        let mut sent = original.clone();
        let Support::Range(ends) = &mut sent[1].full else {
            panic!("missing full range")
        };
        ends.upper = fraction("2");
        a.phase(Phase::Verification);
        compare_rows(&mut a, &original, original.iter())?;
        let fault = compare_rows(&mut a, &sent, original.iter()).unwrap_err();
        assert_eq!((fault.place, fault.predicate), (ANCHOR, "identity"));
        Ok(())
    }
}
