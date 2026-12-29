//! One hop from immutable sources, then the image at zero width (´alg:pnfirst:width´), (´alg:pnfirst:image´).
//! For a positive width one exact hop of both masses, which the entry does not reach yet (´alg:pnwidth:hop´).
use super::super::ordering::sorted;
use super::super::values::{Cell, FaultKind, Fraction, Hull, Key, Source, Standing};
use super::accounts::{Edge, Frozen};
use super::producer::Number;
use super::{
    Account, Attempt, Epoch, FUNDS, Fault, Image, Input, Operand, Place, Quantity, RangeSupport, Relation, Shown, Solution,
    Subject, Support, Value, at, calculate, compared, current, integer, literal, place, producer, rows, show, zero,
};

fn order(a: &mut Account, left: &Value, right: &Value) -> Result<std::cmp::Ordering, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let x = producer::read(loc, &left.number, a)?;
    let y = producer::read(loc, &right.number, a)?;
    producer::order(loc, &x, &y, a)
}

// Only source rates travel. Incoming extrema never become senders (´arg:pniface:extrema´).
pub(super) fn hop(a: &mut Account, sources: &[Source], edges: &[Edge]) -> Result<Vec<Hull>, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let nil = literal(a, loc, "0")?;
    let mut sends = rows::<bool>(a, sources.len())?;
    let mut ends = rows::<(&Value, &Value)>(a, sources.len())?;
    for source in sources {
        a.visit()?;
        let b = producer::read(loc, &source.emission.number, a)?;
        sends.push(producer::order(loc, &b, &nil, a)?.is_gt());
        // Retention or the positive self base always contributes (´alg:pnfirst:width´).
        ends.push((&source.rate, &source.rate));
    }
    for edge in edges {
        a.visit()?;
        if sends[edge.from] {
            let rate = &sources[edge.from].rate;
            let (low, high) = &mut ends[edge.to];
            if order(a, rate, low)?.is_lt() {
                *low = rate;
            }
            if order(a, rate, high)?.is_gt() {
                *high = rate;
            }
        }
    }
    let mut hulls = rows::<Hull>(a, sources.len())?;
    for (source, (least, greatest)) in sources.iter().zip(ends) {
        a.visit()?;
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            least: a.keep(least)?,
            greatest: a.keep(greatest)?,
        });
    }
    Ok(hulls)
}

// A positive diameter anywhere proves positive width without a subtraction (´alg:pnfirst:width´).
fn singleton(a: &mut Account, hull: &Hull) -> Result<(), Fault> {
    if order(a, &hull.least, &hull.greatest)?.is_lt() {
        let stop = a.fault(FaultKind::Unsupported, place(Epoch, "Epoch.width"), "width");
        return Err(compared(
            a,
            stop,
            Some(&hull.actor),
            &hull.least,
            Relation::GreaterEqual,
            &hull.greatest,
        )?);
    }
    Ok(())
}

fn exact(a: &mut Account, value: &Value) -> Result<Support, Fault> {
    Ok(Support::Exact(Box::new(a.copy(value)?)))
}

pub(super) fn solve(a: &mut Account, subject: &Subject<'_>, frozen: Frozen) -> Result<Solution, Fault> {
    let frame = &subject.causes.frame;
    let hulls = hop(a, &frozen.sources, &frozen.edges)?;
    let standing = image(a, subject, &hulls)?;
    // A singleton has zero diameter. With no actors the same width gives the same attempt.
    let zero_width = zero(a, &Quantity::Ratio, &frame.current, &frame.current)?;
    a.row::<RangeSupport>()?;
    let bound = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: a.keep(&frame.current)?,
        vintage: a.keep(&frame.current)?,
        lower: literal(a, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
        upper: literal(a, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
    };
    let one = literal(a, place(Epoch, "Epoch.rung"), "1")?;
    a.row::<Attempt>()?;
    let attempt = Attempt {
        rung: a.value(&Quantity::Ratio, &frame.current, &frame.current, one.into_fraction())?,
        mc: Support::Range(Box::new(bound)),
    };
    let rung = a.keep(&attempt.rung)?;
    let solution = Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: exact(a, &zero_width)?,
        attempts: vec![attempt],
        rung,
        image: Image::Unique,
    };
    Ok(solution)
}

pub(super) fn image(a: &mut Account, subject: &Subject<'_>, hulls: &[Hull]) -> Result<Vec<Standing>, Fault> {
    for hull in hulls {
        a.visit()?;
        singleton(a, hull)?;
    }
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

fn point(a: &mut Account, now: &Key, quantity: &Quantity, n: Number) -> Result<Support, Fault> {
    a.row::<Value>()?;
    Ok(Support::Exact(Box::new(a.value(quantity, now, now, n.into_fraction())?)))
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
