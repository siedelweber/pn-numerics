//! Whole charges (´alg:pnfirst:books´), then the frozen sources, cells and edges of transport (´alg:pnfirst:cells´).
use super::super::ordering::{CellKey, cells, compare_cell, sorted};
use super::super::values::{Act, AuthorColumns, Cell, Charge, Key, Named, Source};
use super::request::{MANDATORY, NAMES};
use super::{
    Account, CURRENT, Columns, FUNDS, Fault, FaultKind, Input, Ledger, Ordering, Personal, Quantity, Subject, Value, at,
    calculate, count_value, current, integer, literal, minimum, place, producer, rows, zero,
};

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
    pub(super) edges: Vec<Edge>,
    pub(super) cells: Vec<Cell>,
    pub(super) sources: Vec<Source>,
}

fn columns(
    a: &mut Account,
    subject: &Subject<'_>,
    count: usize,
    gross: &Value,
    charge: Value,
    balance: Value,
) -> Result<Columns, Fault> {
    let frame = &subject.causes.frame;
    let unit = &subject.quantities.amount;
    let now = &frame.current;
    let added = count_value(a, frame, count)?;
    Ok(Columns {
        prior_gross: zero(a, unit, now, now)?,
        prior_debit: zero(a, unit, now, now)?,
        prior_count: zero(a, &Quantity::Count, now, now)?,
        residual: zero(a, unit, now, now)?,
        increment: a.keep(gross)?,
        added: a.keep(&added)?,
        debit: a.keep(&charge)?,
        charge,
        gross: a.keep(gross)?,
        balance,
        count: added,
    })
}

pub(super) fn account(a: &mut Account, subject: &Subject<'_>) -> Result<Books, Fault> {
    let maps = &subject.maps;
    let frame = &subject.causes.frame;
    let unit = &subject.quantities.amount;
    let mut acts = rows::<Charge>(a, maps.acts.rows().len())?;
    let mut authors = rows::<AuthorColumns>(a, maps.funding.rows().len())?;
    let mut solvency = rows::<Personal>(a, maps.funding.rows().len())?;
    let total = place(Input, FUNDS);
    let price = current(a, subject, &subject.quantities.per_act, &subject.price)?;
    for (_, act) in maps.acts.rows() {
        a.visit()?;
        acts.push(Charge {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            price: a.keep(&price)?,
        });
    }
    let mut gross_sum = literal(a, total, "0")?;
    let mut debit_sum = literal(a, total, "0")?;
    let mut balance_sum = literal(a, total, "0")?;
    let mut solvent = true;
    let mut offset = 0;
    for &(i, row) in maps.funding.rows() {
        a.visit()?;
        let location = at(total, i);
        let mut count = 0;
        for (_, act) in &maps.writers.rows()[offset..] {
            a.visit()?;
            if !a.same(&act.author, &row.actor)? {
                break;
            }
            count += 1;
        }
        offset += count;
        let n = integer(a, location, count)?;
        let gross = producer::read(location, &row.amount.number, a)?;
        let payment = calculate(a, "multiply", "charge", None, |a| {
            producer::product(location, &n, &subject.price, a)
        })?;
        let balance = calculate(a, "subtract", "balance", None, |a| {
            producer::difference(location, &gross, &payment, a)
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
            columns: columns(a, subject, count, &row.amount, charge, net)?,
        });
    }
    // The counts of all authors make k (´alg:pnfirst:books´). After the coverage only a mistake of this call fails here.
    a.order(1, size_of::<usize>())?;
    if offset != acts.len() {
        return Err(a.fault(FaultKind::BackendFailure, total, "identity"));
    }
    let gross = current(a, subject, unit, &gross_sum)?;
    let debit = current(a, subject, unit, &debit_sum)?;
    let balance = current(a, subject, unit, &balance_sum)?;
    let total = columns(a, subject, offset, &gross, debit, balance)?;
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
    let edges = accumulate(a, &ledger.authors, &cells)?;
    Ok(Frozen { edges, cells, sources })
}

fn projection(act: &Act) -> (CellKey<'_>, &Key) {
    // The leg pass and the check immediately before indexing establish this offset (´alg:pnfirst:legs´).
    let leg = &act.incidence[0];
    (
        (
            [&act.author, &act.family, &act.source, &act.target],
            (&leg.role, &leg.endpoint, leg.position),
        ),
        &act.identity,
    )
}

type Run<'a> = Vec<(usize, &'a Act)>;

// Each Registration closes its own run. Preserve supplied positions alongside identities (´alg:pnfirst:cells´).
pub(super) fn groups<'a>(a: &mut Account, acts: &'a [Act]) -> Result<Vec<Run<'a>>, Fault> {
    let loc = place(Input, CURRENT);
    for act in acts {
        a.visit()?;
        if act.incidence.len() != 1 {
            return Err(a.fault(FaultKind::BackendFailure, loc, "identity"));
        }
    }
    let index = cells(a, acts, projection)?;
    let mut groups = rows::<Run<'_>>(a, acts.len())?;
    let mut rest = index.rows();
    while let Some(&(_, first)) = rest.first() {
        a.visit()?;
        let mut length = 1;
        if a.equal(&first.family.bytes, b"Opinion")? {
            for (_, next) in &rest[1..] {
                a.visit()?;
                if !compare_cell(a, index.group(first), index.group(next))?.is_eq() {
                    break;
                }
                length += 1;
            }
        }
        let mut group = rows::<(usize, &Act)>(a, length)?;
        group.extend_from_slice(&rest[..length]);
        groups.push(group);
        rest = &rest[length..];
    }
    Ok(groups)
}

// Both names are present and distinct after step three (´tab:pnfirst:places´).
fn pair<'a>(a: &mut Account, act: &'a Act) -> Result<[&'a Named; 2], Fault> {
    let [first, second] = act.mandatory.as_slice() else {
        return Err(a.fault(FaultKind::BackendFailure, place(Input, MANDATORY), "identity"));
    };
    a.visit()?;
    a.visit()?;
    if a.equal(&first.name.bytes, NAMES[0].as_bytes())? {
        Ok([first, second])
    } else {
        Ok([second, first])
    }
}

fn add(
    a: &mut Account,
    i: usize,
    column: &'static str,
    prior: &producer::Number,
    row: &Named,
) -> Result<producer::Number, Fault> {
    let loc = at(place(Input, MANDATORY), i);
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

// Fold both axes before clipping either. A root is identified by its operands (´dec:pnfirst:weights´).
fn fold(a: &mut Account, s: &Subject<'_>, members: &[(usize, &Act)]) -> Result<Vec<Named>, Fault> {
    let loc = at(place(Input, MANDATORY), members[0].0);
    let mut x = literal(a, loc, "0")?;
    let mut y = literal(a, loc, "0")?;
    for &(i, act) in members {
        a.visit()?;
        let [polarity, reaction] = pair(a, act)?;
        x = add(a, i, NAMES[0], &x, polarity)?;
        y = add(a, i, NAMES[1], &y, reaction)?;
    }
    let names = pair(a, members[0].1)?;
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

// Only an Opinion with two positive coordinates can reach another person (´alg:pnfirst:recipient´).
fn recipient(a: &mut Account, s: &Subject<'_>, (i, act): (usize, &Act), coordinates: &[Named]) -> Result<Key, Fault> {
    let loc = at(place(Input, "Entering.current.target"), i);
    let nil = literal(a, loc, "0")?;
    for row in coordinates {
        a.visit()?;
        let term = producer::read(loc, &row.value.number, a)?;
        if !producer::order(loc, &term, &nil, a)?.is_gt() {
            return a.keep(&act.author);
        }
    }
    if let Some((_, anchor)) = s.profiles.find(a, (&act.target, None))? {
        return a.keep(&anchor.actor);
    }
    a.keep(&act.author)
}

fn allocation(a: &mut Account, subject: &Subject<'_>) -> Result<Vec<Cell>, Fault> {
    let groups = groups(a, &subject.causes.entering.current)?;
    let mut result = rows::<Cell>(a, groups.len())?;
    let mut longest = 0;
    for group in groups {
        a.visit()?;
        let (_, act) = group[0];
        longest = longest.max(act.identity.bytes.len());
        let (coordinates, recipient) = if a.equal(&act.family.bytes, b"Registration")? {
            (Vec::new(), a.keep(&act.author)?)
        } else {
            let folded = fold(a, subject, &group)?;
            let reached = recipient(a, subject, group[0], &folded)?;
            (folded, reached)
        };
        let mut acts = rows::<Key>(a, group.len())?;
        for (_, member) in group {
            a.visit()?;
            acts.push(a.keep(&member.identity)?);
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

// Only a positive cell goes outward, so the first one makes the edge of its pair. The self base covers every diagonal
// (´alg:pnfirst:cells´).
pub(super) fn accumulate(a: &mut Account, authors: &[AuthorColumns], cells: &[Cell]) -> Result<Vec<Edge>, Fault> {
    let loc = place(Input, CURRENT);
    let ordered = sorted(a, cells, |cell| (&cell.author, Some(&cell.recipient)))?;
    let actors = sorted(a, authors, |author| (&author.actor, None))?;
    // One directed pair at most per cell. Pay before reserving even when all recipients are local (´tab:pnfirst:charges´).
    let mut edges = rows::<Edge>(a, cells.len())?;
    for (_, cell) in ordered.rows() {
        a.visit()?;
        let mut lookup = |key| {
            actors
                .find(a, (key, None))?
                .map(|(offset, _)| offset)
                .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))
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
