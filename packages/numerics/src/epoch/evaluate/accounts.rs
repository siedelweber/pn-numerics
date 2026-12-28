//! Whole charges (´alg:pnfirst:books´), then the frozen sources, cells and edges of transport (´alg:pnfirst:cells´).
use super::super::ordering::{CellKey, cells, compare_cell, sorted};
use super::super::values::{Act, AuthorColumns, Cell, Charge, Key, Source};
use super::{
    Account, CURRENT, Columns, FUNDS, Fault, FaultKind, Input, Ledger, Ordering, Personal, Quantity, Subject, Value, at,
    calculate, count_value, current, integer, literal, minimum, place, producer, rows, zero,
};

pub(super) struct Books {
    pub(super) ledger: Ledger,
    pub(super) solvency: Vec<Personal>,
    pub(super) frozen: Option<Frozen>,
}

// Offsets index sources in Actor order. Home stays in Source (´alg:pnfirst:cells´).
pub(super) struct Edge {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) weight: producer::Number,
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
        let home = literal(a, loc, "1")?;
        sources.push(Source {
            actor: a.keep(&author.actor)?,
            rate: current(a, subject, &Quantity::Ratio, &rate)?,
            emission: current(a, subject, &Quantity::Ratio, &emission)?,
            home: current(a, subject, &Quantity::Ratio, &home)?,
        });
    }
    let cells = registrations(a, subject)?;
    let edges = accumulate(a, &ledger.authors, &mut sources, &cells)?;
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

// A Registration closes its own run even when the next binding is identical (´alg:pnfirst:cells´).
pub(super) fn groups<'a>(a: &mut Account, acts: &'a [Act]) -> Result<Vec<&'a Act>, Fault> {
    let loc = place(Input, CURRENT);
    for act in acts {
        a.visit()?;
        if act.incidence.len() != 1 {
            return Err(a.fault(FaultKind::BackendFailure, loc, "identity"));
        }
    }
    let index = cells(a, acts, projection)?;
    let mut groups = rows::<&Act>(a, acts.len())?;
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
        groups.push(first);
        rest = &rest[length..];
    }
    Ok(groups)
}

fn registrations(a: &mut Account, subject: &Subject<'_>) -> Result<Vec<Cell>, Fault> {
    let loc = place(Input, CURRENT);
    let acts = &subject.causes.entering.current;
    let mut result = rows::<Cell>(a, acts.len())?;
    let one = literal(a, loc, "1")?;
    let mut longest = 0;
    for act in groups(a, acts)? {
        a.visit()?;
        longest = longest.max(act.identity.bytes.len());
        result.push(Cell {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            recipient: a.keep(&act.author)?,
            term: current(a, subject, &Quantity::Ratio, &one)?,
        });
    }
    a.order(result.len(), longest)?;
    result.sort_unstable_by(|x, y| x.act.cmp(&y.act));
    Ok(result)
}

// Sum in act order within each pair. The self base has already been paid in freeze (´alg:pnfirst:cells´).
pub(super) fn accumulate(
    a: &mut Account,
    authors: &[AuthorColumns],
    sources: &mut [Source],
    terms: &[Cell],
) -> Result<Vec<Edge>, Fault> {
    let loc = place(Input, CURRENT);
    let ordered = sorted(a, terms, |cell| (&cell.author, Some(&cell.recipient)))?;
    let actors = sorted(a, authors, |author| (&author.actor, None))?;
    let mut edges = Vec::<Edge>::new();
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
        let value = producer::read(loc, &cell.term.number, a)?;
        if from == to {
            let home = &mut sources[from].home;
            let prior = producer::read(loc, &home.number, a)?;
            home.number = producer::sum(loc, &prior, &value, a)?.into_fraction();
        } else if let Some(edge) = edges.last_mut()
            && (edge.from, edge.to) == (from, to)
        {
            edge.weight = producer::sum(loc, &edge.weight, &value, a)?;
        } else {
            a.row::<Edge>()?;
            edges.push(Edge { from, to, weight: value });
        }
    }
    Ok(edges)
}
