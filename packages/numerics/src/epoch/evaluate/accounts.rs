//! Whole charges before transport (´alg:pnfirst:books´).
use super::super::values::{AuthorColumns, Charge};
use super::{
    Account, Cell, Columns, FUNDS, Fault, FaultKind, Input, Ledger, Ordering, Personal, Quantity, Source, Subject, Value, at,
    calculate, count_value, current, integer, literal, minimum, place, producer, rows, zero,
};

pub(super) struct Books {
    pub(super) ledger: Ledger,
    pub(super) solvency: Vec<Personal>,
    pub(super) frozen: Option<Frozen>,
}

// Portion two has only diagonal entries. The ordered author rows own the rates.
pub(super) struct Frozen {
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

// Cells of the Registrations, rates and emissions (´alg:pnfirst:cells´), (´alg:pnfirst:width´).
// Without a prior count n is H, so np is pH, and without Opinions the diagonal is one more than H.
fn freeze(a: &mut Account, subject: &Subject<'_>, ledger: &Ledger) -> Result<Frozen, Fault> {
    let mut cells = rows::<Cell>(a, ledger.acts.len())?;
    let mut sources = rows::<Source>(a, ledger.authors.len())?;
    let one = literal(a, place(Input, FUNDS), "1")?;
    for charge in &ledger.acts {
        a.visit()?;
        cells.push(Cell {
            act: a.keep(&charge.act)?,
            author: a.keep(&charge.author)?,
            recipient: a.keep(&charge.author)?,
            term: current(a, subject, &Quantity::Ratio, &one)?,
        });
    }
    for (author, (i, _)) in ledger.authors.iter().zip(subject.maps.funding.rows()) {
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let balance = producer::read(loc, &author.columns.balance.number, a)?;
        let h = producer::read(loc, &author.columns.count.number, a)?;
        let denominator = calculate(a, "multiply", "rate", None, |a| producer::product(loc, &subject.u, &h, a))?;
        let rate = calculate(a, "divide", "rate", None, |a| {
            producer::quotient(loc, &balance, &denominator, a)
        })?;
        let paid = producer::read(loc, &author.columns.charge.number, a)?;
        let emission = if producer::order(loc, &balance, &paid, a)? == Ordering::Less {
            calculate(a, "divide", "emission", None, |a| producer::quotient(loc, &balance, &paid, a))?
        } else {
            literal(a, loc, "1")?
        };
        let home = producer::sum(loc, &one, &h, a)?;
        sources.push(Source {
            actor: a.keep(&author.actor)?,
            rate: current(a, subject, &Quantity::Ratio, &rate)?,
            emission: current(a, subject, &Quantity::Ratio, &emission)?,
            home: current(a, subject, &Quantity::Ratio, &home)?,
        });
    }
    Ok(Frozen { cells, sources })
}
