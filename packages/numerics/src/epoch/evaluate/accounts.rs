//! Whole charges (´alg:pnfirst:books´), then the frozen sources, cells and edges of transport (´alg:pnfirst:cells´).
use super::super::ordering::{CellKey, cells, compare_cell, sorted};
use super::super::values::{Act, AuthorColumns, Cell, Charge, Key, Named, Source};
use super::request::{Family, PRIOR, Sales, act_field, family, row_for};
use super::{
    Account, CURRENT, Columns, FUNDS, Fault, FaultKind, Input, Ledger, Ordering, Personal, Quantity, Subject, Value, at,
    calculate, count_value, current, integer, literal, minimum, place, producer, rows, zero,
};
use crate::epoch::reason::Reason;

pub(super) struct Books {
    pub(super) ledger: Ledger,
    pub(super) solvency: Vec<Personal>,
    pub(super) frozen: Option<Frozen>,
}

// Offsets index sources in Actor order. One edge stands for all cells from one person to another (´alg:pnfirst:cells´).
pub(in crate::epoch) struct Edge {
    pub(in crate::epoch) from: usize,
    pub(in crate::epoch) to: usize,
}

pub(super) struct Frozen {
    pub(super) indices: Vec<usize>,
    pub(super) factors: Vec<super::Fraction>,
    pub(super) edges: Vec<Edge>,
    pub(super) cells: Vec<Cell>,
    pub(super) sources: Vec<Source>,
}

// Only writers add to the debit. Prior rows enter once, even when they complete now (´alg:pnsecond:books´).
struct Opening {
    gross: Value,
    debit: Value,
    closing: producer::Number,
    count: usize,
}

fn columns(
    a: &mut Account,
    subject: &Subject<'_>,
    (loc, count): (super::Place, usize),
    gross: &Value,
    charge: Value,
    balance: Value,
    opening: Option<Opening>,
) -> Result<Columns, Fault> {
    let frame = &subject.causes.frame;
    let unit = &subject.quantities.amount;
    let now = &frame.current;
    let added = count_value(a, frame, count)?;
    if let Some(old) = opening {
        let g = producer::read(loc, &old.gross.number, a)?;
        let d = producer::read(loc, &old.debit.number, a)?;
        let f = producer::read(loc, &gross.number, a)?;
        let residual = calculate(a, "subtract", "residual", None, |a| producer::difference(loc, &g, &d, a))?;
        let increment = calculate(a, "subtract", "increment", None, |a| producer::difference(loc, &f, &g, a))?;
        return Ok(Columns {
            prior_gross: old.gross,
            prior_debit: old.debit,
            prior_count: count_value(a, frame, old.count)?,
            residual: current(a, subject, unit, &residual)?,
            increment: current(a, subject, unit, &increment)?,
            new_count: added,
            debit: current(a, subject, unit, &old.closing)?,
            charge,
            gross: a.keep(gross)?,
            balance,
            count: count_value(a, frame, count + old.count)?,
        });
    }
    Ok(Columns {
        prior_gross: zero(a, unit, now, now)?,
        prior_debit: zero(a, unit, now, now)?,
        prior_count: zero(a, &Quantity::Count, now, now)?,
        residual: zero(a, unit, now, now)?,
        increment: a.keep(gross)?,
        new_count: a.keep(&added)?,
        debit: a.keep(&charge)?,
        charge,
        gross: a.keep(gross)?,
        balance,
        count: added,
    })
}

fn charges(a: &mut Account, subject: &Subject<'_>) -> Result<Vec<Charge>, Fault> {
    let maps = &subject.maps;
    let mut acts = rows::<Charge>(a, maps.acts.rows().len())?;
    let price = current(a, subject, &subject.quantities.per_act, &subject.price)?;
    for (_, act) in maps.acts.rows() {
        a.visit()?;
        acts.push(Charge {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            price: a.keep(&price)?,
        });
    }
    Ok(acts)
}

// Coverage and the common Actor order let each cursor advance just once (´alg:pnsecond:books´).
fn author_count(a: &mut Account, rest: &[(usize, &Act)], actor: &Key) -> Result<usize, Fault> {
    let mut count = 0;
    for (_, act) in rest {
        a.visit()?;
        if !a.same(&act.author, actor)? {
            break;
        }
        count += 1;
    }
    Ok(count)
}

pub(super) fn account(a: &mut Account, subject: &Subject<'_>) -> Result<Books, Fault> {
    let maps = &subject.maps;
    let frame = &subject.causes.frame;
    let unit = &subject.quantities.amount;
    let mut authors = rows::<AuthorColumns>(a, maps.funding.rows().len())?;
    let mut solvency = rows::<Personal>(a, maps.funding.rows().len())?;
    let total = place(Input, FUNDS);
    let acts = charges(a, subject)?;
    let mut gross_sum = literal(a, total, "0")?;
    let mut debit_sum = literal(a, total, "0")?;
    let mut balance_sum = literal(a, total, "0")?;
    let mut opening = if maps.history.rows().is_empty() {
        None
    } else {
        Some((literal(a, total, "0")?, literal(a, total, "0")?))
    };
    let mut previous = 0;
    let mut solvent = true;
    let mut offset = 0;
    for &(i, row) in maps.funding.rows() {
        a.visit()?;
        let location = at(total, i);
        let count = author_count(a, &maps.writers.rows()[offset..], &row.actor)?;
        offset += count;
        let n = integer(a, location, count)?;
        let gross = producer::read(location, &row.amount.number, a)?;
        let payment = calculate(a, "multiply", "charge", None, |a| {
            producer::product(location, &n, &subject.price, a)
        })?;
        let mut start = None;
        if let Some((g, d)) = &mut opening
            && let Some((_, amounts)) = maps.amounts.find(a, (&row.actor, None))?
        {
            let prior_count = author_count(a, &maps.earlier.rows()[previous..], &row.actor)?;
            previous += prior_count;
            let old = producer::read(location, &amounts.gross.number, a)?;
            let due = producer::read(location, &amounts.debit.number, a)?;
            *g = calculate(a, "add", "prior_gross", Some(&row.actor), |a| {
                producer::sum(total, g, &old, a)
            })?;
            *d = calculate(a, "add", "prior_debit", Some(&row.actor), |a| {
                producer::sum(total, d, &due, a)
            })?;
            let closing = calculate(a, "add", "debit", None, |a| producer::sum(location, &due, &payment, a))?;
            start = Some(Opening {
                gross: a.keep(&amounts.gross)?,
                debit: a.keep(&amounts.debit)?,
                closing,
                count: prior_count,
            });
        }
        let balance = calculate(a, "subtract", "balance", None, |a| {
            producer::difference(location, &gross, start.as_ref().map_or(&payment, |old| &old.closing), a)
        })?;
        let actor = Some(&row.actor);
        gross_sum = calculate(a, "add", "gross", actor, |a| producer::sum(total, &gross_sum, &gross, a))?;
        debit_sum = calculate(a, "add", "charge", actor, |a| producer::sum(total, &debit_sum, &payment, a))?;
        balance_sum = calculate(a, "add", "balance", actor, |a| {
            producer::sum(total, &balance_sum, &balance, a)
        })?;
        let charge = current(a, subject, unit, &payment)?;
        let net = current(a, subject, unit, &balance)?;
        let nil = zero(a, unit, &frame.current, &frame.current)?;
        let (pass, comparison) = minimum(a, location, &row.actor, &net, &nil)?;
        solvent &= pass;
        solvency.push(Personal {
            actor: a.keep(&row.actor)?,
            comparison,
        });
        authors.push(AuthorColumns {
            actor: a.keep(&row.actor)?,
            columns: columns(a, subject, (location, count), &row.amount, charge, net, start)?,
        });
    }
    // The counts of all authors make k and its earlier part (´alg:pnfirst:books´). After the coverage only a mistake of this
    // call fails here.
    a.order(1, size_of::<(usize, usize)>())?;
    if (offset, previous) != (acts.len(), maps.history.rows().len()) {
        return Err(a.fault(FaultKind::BackendFailure, total, Reason::IDENTITY));
    }
    let gross = current(a, subject, unit, &gross_sum)?;
    let debit = current(a, subject, unit, &debit_sum)?;
    let balance = current(a, subject, unit, &balance_sum)?;
    let prior = opening
        .map(|(g, d)| -> Result<Opening, Fault> {
            Ok(Opening {
                gross: current(a, subject, unit, &g)?,
                debit: current(a, subject, unit, &d)?,
                closing: calculate(a, "add", "debit", None, |a| producer::sum(total, &d, &debit_sum, a))?,
                count: previous,
            })
        })
        .transpose()?;
    let total = columns(a, subject, (total, offset), &gross, debit, balance, prior)?;
    let ledger = Ledger { acts, authors, total };
    let frozen = if solvent { Some(freeze(a, subject, &ledger)?) } else { None };
    Ok(Books {
        ledger,
        solvency,
        frozen,
    })
}

// Finish every source before visiting the first cell (´alg:pnfirst:width´).
fn freeze(a: &mut Account, subject: &Subject<'_>, ledger: &Ledger) -> Result<Frozen, Fault> {
    // Without participants no cell asks for a factor (´alg:pnset:factors´).
    let factors = if ledger.authors.is_empty() {
        Vec::new()
    } else {
        super::request::scales(a, &subject.maps)?
    };
    let mut sources = rows::<Source>(a, ledger.authors.len())?;
    for (author, (i, _)) in ledger.authors.iter().zip(subject.maps.funding.rows()) {
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let balance = producer::read(loc, &author.columns.balance.number, a)?;
        let h = producer::read(loc, &author.columns.count.number, a)?;
        let denominator = calculate(a, "multiply", "rate", None, |a| producer::product(loc, &subject.u, &h, a))?;
        let rate = calculate(a, "divide", "rate", None, |a| {
            producer::quotient(loc, &balance, &denominator, a)
        })?;
        let paid = calculate(a, "multiply", "emission", None, |a| {
            producer::product(loc, &subject.price, &h, a)
        })?;
        let emission = if producer::order(loc, &balance, &paid, a)? == Ordering::Less {
            calculate(a, "divide", "emission", None, |a| producer::quotient(loc, &balance, &paid, a))?
        } else {
            literal(a, loc, "1")?
        };
        sources.push(Source {
            actor: a.keep(&author.actor)?,
            rate: current(a, subject, &Quantity::Ratio, &rate)?,
            emission: current(a, subject, &Quantity::Ratio, &emission)?,
        });
    }
    let cells = allocation(a, subject)?;
    let indices = cell_families(a, subject, &cells)?;
    let edges = accumulate(a, &ledger.authors, &cells, &indices, &factors)?;
    Ok(Frozen {
        indices,
        factors,
        edges,
        cells,
        sources,
    })
}

fn projection(act: &Act) -> (CellKey<'_>, &Key) {
    // The leg pass and the check immediately before indexing establish this offset (´alg:pnfirst:legs´).
    let leg = &act.incidence[0];
    (
        (
            [&act.author, &act.family, &act.source, &act.target],
            (&leg.role, &leg.endpoint, leg.position),
            act.incidence.get(1).map(|leg| (&leg.role, &leg.endpoint, leg.position)),
        ),
        &act.identity,
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Member<'a> {
    pub(super) prior: bool,
    pub(super) row: usize,
    pub(super) act: &'a Act,
}

impl Member<'_> {
    fn mandatory(&self) -> super::Place {
        at(place(Input, act_field!(self.prior, "mandatory")), self.row)
    }
}

pub(super) type Run<'a> = Vec<Member<'a>>;

// An act of a family that shares no cell closes its own run. A member keeps its list and its supplied row
// (´alg:pnsecond:cells´). The projection reads one leg or two, so their number has to be that of the family.
pub(super) fn groups<'a>(a: &mut Account, prior: &'a [Act], current: &'a [Act]) -> Result<Vec<Run<'a>>, Fault> {
    let mut members = rows::<Member<'_>>(a, prior.len() + current.len())?;
    for (old, list) in [(true, prior), (false, current)] {
        for (row, act) in list.iter().enumerate() {
            a.visit()?;
            if act.incidence.len() != row_for(a, act)?.map_or(1, Family::legs) {
                let loc = place(Input, if old { PRIOR } else { CURRENT });
                return Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
            }
            members.push(Member { prior: old, row, act });
        }
    }
    let index = cells(a, &members, |member| projection(member.act))?;
    let mut groups = rows::<Run<'_>>(a, members.len())?;
    let mut rest = index.rows();
    while let Some(&(_, first)) = rest.first() {
        a.visit()?;
        let mut length = 1;
        if row_for(a, first.act)?.is_some_and(|row| row.shared) {
            for (_, next) in &rest[1..] {
                a.visit()?;
                if !compare_cell(a, index.group(first), index.group(next))?.is_eq() {
                    break;
                }
                length += 1;
            }
        }
        let mut group = rows::<Member<'_>>(a, length)?;
        group.extend(rest[..length].iter().map(|(_, m)| **m));
        groups.push(group);
        rest = &rest[length..];
    }
    Ok(groups)
}

// Both names are present and distinct after step three (´tab:pnfirst:places´).
fn pair<'a>(a: &mut Account, member: Member<'a>, names: &[&str]) -> Result<[&'a Named; 2], Fault> {
    let [first, second] = member.act.mandatory.as_slice() else {
        return Err(a.fault(FaultKind::BackendFailure, member.mandatory(), Reason::IDENTITY));
    };
    a.visit()?;
    a.visit()?;
    if a.equal(&first.name.bytes, names[0].as_bytes())? {
        Ok([first, second])
    } else {
        Ok([second, first])
    }
}

fn add(
    a: &mut Account,
    member: Member<'_>,
    column: &'static str,
    prior: &producer::Number,
    row: &Named,
) -> Result<producer::Number, Fault> {
    let loc = member.mandatory();
    let next = producer::read(loc, &row.value.number, a)?;
    calculate(a, "add", column, None, |a| producer::sum(loc, prior, &next, a))
}

fn clip(a: &mut Account, loc: super::Place, sum: producer::Number) -> Result<producer::Number, Fault> {
    let low = literal(a, loc, "-1")?;
    if producer::order(loc, &sum, &low, a)?.is_lt() {
        return Ok(low);
    }
    let high = literal(a, loc, "1")?;
    Ok(if producer::order(loc, &sum, &high, a)?.is_gt() {
        high
    } else {
        sum
    })
}

// The coordinates of a cell in the order of the table and dated now (´alg:pnacts:recipient´). With at most one there is
// nothing to add, because only an own act has so few. Two are folded before either is clipped, and a root is identified by
// its operands (´dec:pnfirst:weights´). An own act with two goes the same way. Its sums from zero change nothing, and a way
// of its own would save work but add lines.
fn fold(a: &mut Account, s: &Subject<'_>, members: &[Member<'_>], names: &[&'static str]) -> Result<Vec<Named>, Fault> {
    let loc = members[0].mandatory();
    if names.len() < 2 {
        let mut result = rows::<Named>(a, names.len())?;
        for row in &members[0].act.mandatory {
            a.visit()?;
            let n = producer::read(loc, &row.value.number, a)?;
            result.push(Named {
                name: a.keep(&row.name)?,
                value: current(a, s, &Quantity::Ratio, &n)?,
            });
        }
        return Ok(result);
    }
    let mut x = literal(a, loc, "0")?;
    let mut y = literal(a, loc, "0")?;
    for &member in members {
        a.visit()?;
        let [first, second] = pair(a, member, names)?;
        x = add(a, member, names[0], &x, first)?;
        y = add(a, member, names[1], &y, second)?;
    }
    let names = pair(a, members[0], names)?;
    let mut result = rows::<Named>(a, 2)?;
    for (row, sum) in names.into_iter().zip([x, y]) {
        let clipped = clip(a, loc, sum)?;
        result.push(Named {
            name: a.keep(&row.name)?,
            value: current(a, s, &Quantity::Ratio, &clipped)?,
        });
    }
    Ok(result)
}

// The event that names an act sends an Accept to its buyer and a Ratify to its seller, and an act without one stays at home
// (´alg:pntrade:events´). Both lists are asked in every epoch, because the event of an earlier Accept can be new
// (´alg:pntrade:later´).
pub(super) fn sale_recipient(a: &mut Account, sales: &Sales<'_>, act: &Act, accept: bool) -> Result<Key, Fault> {
    let lists = if accept { &sales.accepts } else { &sales.ratifies };
    for list in lists {
        if let Some((_, row)) = list.find(a, (&act.identity, None))? {
            return a.keep(if accept { &row.buyer } else { &row.seller });
        }
    }
    a.keep(&act.author)
}

// With two positive coordinates a shared cell reaches the person of its target (´alg:pnfirst:recipient´), and an Accept or
// Ratify the person of its event, each by its own two signs. The anchors name only Profiles, so the whole Key of any other
// node finds none (´alg:pnacts:recipient´).
fn recipient(a: &mut Account, s: &Subject<'_>, member: Member<'_>, family: &Family, coordinates: &[Named]) -> Result<Key, Fault> {
    let act = member.act;
    let loc = at(place(Input, act_field!(member.prior, "target")), member.row);
    let nil = literal(a, loc, "0")?;
    for row in coordinates {
        a.visit()?;
        let term = producer::read(loc, &row.value.number, a)?;
        if !producer::order(loc, &term, &nil, a)?.is_gt() {
            return a.keep(&act.author);
        }
    }
    if !family.shared {
        return sale_recipient(a, &s.maps.sales, act, family.name == "Accept");
    }
    if let Some((_, anchor)) = s.profiles.find(a, (&act.target, None))? {
        return a.keep(&anchor.actor);
    }
    a.keep(&act.author)
}

fn allocation(a: &mut Account, subject: &Subject<'_>) -> Result<Vec<Cell>, Fault> {
    let input = &subject.causes.entering;
    let groups = groups(a, &input.prior, &input.current)?;
    let mut result = rows::<Cell>(a, groups.len())?;
    let mut longest = 0;
    for group in groups {
        a.visit()?;
        let act = group[0].act;
        longest = longest.max(act.identity.bytes.len());
        let family = family(a, act)?;
        let coordinates = fold(a, subject, &group, family.names)?;
        // Every other family stays at home, whatever its signs and its target (´alg:pnacts:recipient´).
        let recipient = if family.shared || matches!(family.name, "Accept" | "Ratify") {
            recipient(a, subject, group[0], family, &coordinates)?
        } else {
            a.keep(&act.author)?
        };
        let mut acts = rows::<Key>(a, group.len())?;
        for member in group {
            a.visit()?;
            acts.push(a.keep(&member.act.identity)?);
        }
        result.push(Cell {
            author: a.keep(&act.author)?,
            acts,
            recipient,
            coordinates,
        });
    }
    a.order(result.len(), longest)?;
    result.sort_unstable_by(|x, y| x.acts[0].cmp(&y.acts[0]));
    Ok(result)
}

// The sorted family index returns supplied offsets. Translate them once into the order of the factor table
// (´alg:pnset:cells´). A cell names acts from either catalogue, with the first fixing its family.
fn cell_families(a: &mut Account, s: &Subject<'_>, cells: &[Cell]) -> Result<Vec<usize>, Fault> {
    let families = &s.maps.families;
    let mut offsets = rows::<usize>(a, families.rows().len())?;
    offsets.resize(families.rows().len(), 0);
    for (rank, &(i, _)) in families.rows().iter().enumerate() {
        a.visit()?;
        offsets[i] = rank;
    }
    let mut indices = rows(a, cells.len())?;
    let missing = |a: &Account| a.fault(FaultKind::BackendFailure, place(Input, CURRENT), Reason::IDENTITY);
    for cell in cells {
        a.visit()?;
        let first = cell.acts.first().ok_or_else(|| missing(a))?;
        let (_, _, act) = s.maps.lookup(a, first)?.ok_or_else(|| missing(a))?;
        let (i, _) = families.find(a, (&act.family, None))?.ok_or_else(|| missing(a))?;
        a.visit()?;
        indices.push(offsets[i]);
    }
    Ok(indices)
}

// Only a positive cell goes outward, so the first one with a positive factor makes the edge of its pair. The own base covers
// every diagonal (´alg:pnfirst:cells´), (´alg:pnset:cells´).
pub(super) fn accumulate(
    a: &mut Account,
    authors: &[AuthorColumns],
    cells: &[Cell],
    indices: &[usize],
    factors: &[super::Fraction],
) -> Result<Vec<Edge>, Fault> {
    let loc = place(Input, CURRENT);
    let ordered = sorted(a, cells, |cell| (&cell.author, Some(&cell.recipient)))?;
    let actors = sorted(a, authors, |author| (&author.actor, None))?;
    // One directed pair at most per cell. Pay before reserving even when all recipients are local (´tab:pnfirst:charges´).
    let mut edges = rows::<Edge>(a, cells.len())?;
    for &(i, cell) in ordered.rows() {
        a.visit()?;
        a.visit()?; // Its factor (´conv:pnset:cost´).
        if a.equal(factors[indices[i]].0.as_bytes(), b"0")? {
            continue;
        }
        let mut lookup = |key| {
            actors
                .find(a, (key, None))?
                .map(|(offset, _)| offset)
                .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))
        };
        let from = lookup(&cell.author)?;
        let to = lookup(&cell.recipient)?;
        a.order(1, size_of::<usize>())?;
        if from == to {
            continue;
        }
        if let Some(last) = edges.last() {
            a.visit()?;
            a.order(1, size_of::<usize>())?;
            if last.from == from {
                a.order(1, size_of::<usize>())?;
                if last.to == to {
                    continue;
                }
            }
        }
        edges.push(Edge { from, to });
    }
    Ok(edges)
}
