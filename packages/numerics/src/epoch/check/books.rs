//! Independent ledger and incoming columns (´alg:pnfirst:books´).

use super::super::ordering::{self, CellIndex, CellKey};
use super::super::values::{AuthorColumns, Cell, Charge, Detail, Hull, Named, Pair, Source, Stamp, Standing};
use super::image::Proved;
use super::{
    Account, Act, Anchor, Causes, Check, Checked, Columns, Comparison, Fault, FindingState, Fraction, Key, Ledger, Maps, Number,
    Operand, Part, Place, PriceForm, Quantity, RangeSupport, Refusal, Relation, Shown, Support, Tested, Value, Verdict, Witness,
    acts, at, compare_values, computed, computed_range, empty_ledger, epoch, exact, field, literal, mistake, number, prove,
    record, sorted, verifier, zero_columns, zero_like,
};
use crate::epoch::reason::Reason;
use std::fmt::Write;

pub(super) struct Books {
    pub ledger: Ledger,
    offsets: Vec<usize>,
    price: Value,
    // The offsets of each person's charges in the ledger.
    groups: Vec<Vec<usize>>,
}

impl Books {
    fn charge(&self, account: &Account, place: Place, offset: usize) -> Checked<&Charge> {
        self.ledger.acts.get(offset).ok_or_else(|| mistake(account, place))
    }
}

pub(super) fn keep_list<T>(account: &mut Account, count: usize) -> Result<Vec<T>, Fault> {
    for _ in 0..count {
        account.row::<T>()?;
    }
    Ok(Vec::with_capacity(count))
}

pub(super) struct Units<'a> {
    pub(super) amount: Quantity,
    pub(super) boundary: &'a Key,
}

impl Units<'_> {
    fn value(&self, account: &mut Account, unit: &Quantity, number: Number) -> Checked<Value> {
        Ok(account.value(unit, self.boundary, self.boundary, number.into_fraction())?)
    }

    fn amount(&self, account: &mut Account, value: Number) -> Checked<Value> {
        self.value(account, &self.amount, value)
    }

    fn ratio(&self, account: &mut Account, value: Number) -> Checked<Value> {
        self.value(account, &Quantity::Ratio, value)
    }

    fn count(&self, account: &mut Account, place: Place, count: usize) -> Checked<Value> {
        let value = whole(account, place, count)?;
        self.value(account, &Quantity::Count, value)
    }
}

// A length that Check has counted itself, as an exact number.
fn whole(account: &mut Account, place: Place, count: usize) -> Checked<Number> {
    let length = if count == 0 { 1 } else { count.ilog10() as usize + 1 };
    account.text(length)?;
    let mut text = String::with_capacity(length);
    write!(text, "{count}").expect("writing to a string");
    Ok(verifier::read(place, &Fraction(text), account)?)
}

fn price(account: &mut Account, causes: &Causes) -> Checked<Value> {
    let present = &causes.present;
    if let PriceForm::Supplied(value) = &present.price {
        return Ok(account.keep(value)?);
    }
    let place = field("present.price");
    let numeraire = number(account, place, &present.numeraire)?;
    let wall = number(account, place, &present.wall)?;
    let price = verifier::product(place, &numeraire, &wall, account)?;
    let current = &causes.frame.current;
    Ok(account.value(
        &present.numeraire.quantity,
        current,
        &present.numeraire.vintage,
        price.into_fraction(),
    )?)
}

fn plus(account: &mut Account, place: Place, x: &Value, y: &Value, column: &'static str, actor: &Key) -> Checked<Value> {
    let left = number(account, place, x)?;
    let right = number(account, place, y)?;
    let total =
        verifier::sum(place, &left, &right, account).map_err(|fault| calculation(account, fault, "add", column, Some(actor)))?;
    Ok(account.value(&x.quantity, &x.boundary, &x.vintage, total.into_fraction())?)
}

fn calculation(account: &mut Account, fault: Fault, operation: &'static str, name: &'static str, actor: Option<&Key>) -> Refusal {
    stopped(account, fault, operation, Some(name), actor)
}

// The sum of the shares and a factor fill no field of the answer, so for them there is no column (´conv:pnset:cost´).
pub(super) fn stopped(
    account: &mut Account,
    fault: Fault,
    operation: &'static str,
    column: Option<&'static str>,
    key: Option<&Key>,
) -> Refusal {
    let mut error = Refusal::from(fault);
    if matches!(
        error.fault.reason,
        Reason::SIZE | Reason::TEXT_LENGTH | Reason::NONZERO_DIVISOR
    ) {
        if let Err(stop) = account.row::<Witness>() {
            return stop.into();
        }
        let key = key.filter(|_| error.fault.reason == Reason::SIZE);
        let term = match key.map(|key| account.keep(key)).transpose() {
            Ok(key) => key,
            Err(stop) => return stop.into(),
        };
        error.fault.witness = Some(Box::new(Witness {
            within: None,
            shown: Shown::Calculation {
                step: operation,
                column: column.filter(|_| error.fault.reason == Reason::SIZE),
                term,
            },
        }));
    }
    error
}

// Two results of Check that have to be one, shown beside each other.
fn disagreement(account: &mut Account, place: Place, expected: Operand, actual: Operand) -> Refusal {
    if let Err(stop) = account.row::<Witness>() {
        return stop.into();
    }
    let mut error = mistake(account, place);
    error.fault.witness = Some(Box::new(Witness {
        within: None,
        shown: Shown::Both {
            expected: Some(expected),
            actual: Some(actual),
        },
    }));
    error
}

fn accumulate(account: &mut Account, total: &mut Columns, row: &AuthorColumns) -> Checked {
    let place = field("entering.gross");
    macro_rules! add {
        ($($column:ident => $name:literal),+) => {$(
            total.$column=plus(account,place,&total.$column,&row.columns.$column,$name,&row.actor)?;
        )+};
    }
    add!(
        prior_gross => "prior_gross",
        prior_debit => "prior_debit",
        prior_count => "prior_count",
        residual => "residual",
        increment => "increment",
        new_count => "new_count",
        charge => "charge",
        gross => "gross",
        debit => "debit",
        balance => "balance",
        count => "count"
    );
    Ok(())
}

fn columns(
    account: &mut Account,
    causes: &Causes,
    supplied: (usize, &super::super::values::Gross),
    price: &Value,
    paid: Number,
    sizes: (usize, usize),
    carried: Option<&super::super::values::PriorAmounts>,
) -> Checked<Columns> {
    let (index, author) = supplied;
    let place = at(field("entering.gross"), index);
    let unit = Units {
        amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
        boundary: &causes.frame.current,
    };
    let (old, size) = sizes;
    let count = unit.count(account, place, size)?;
    let n = number(account, place, &count)?;
    let p = number(account, place, price)?;
    // The sum of these charges is the same number and comes first, so no caller sees this product stop at its size.
    let charge = verifier::product(place, &n, &p, account).map_err(|f| calculation(account, f, "multiply", "charge", None))?;
    let gross = number(account, place, &author.amount)?;
    let mut columns = zero_columns(account, &causes.frame)?;
    if let Some(row) = carried {
        columns.prior_gross = account.keep(&row.gross)?;
        columns.prior_debit = account.keep(&row.debit)?;
        columns.prior_count = unit.count(account, place, old)?;
    }
    let g = number(account, place, &columns.prior_gross)?;
    let d = number(account, place, &columns.prior_debit)?;
    let subtract = |a: &mut Account, x: &Number, y: &Number, name| {
        verifier::difference(place, x, y, a).map_err(|f| calculation(a, f, "subtract", name, None))
    };
    let residual = subtract(account, &g, &d, "residual")?;
    let increment = subtract(account, &gross, &g, "increment")?;
    let debit = verifier::sum(place, &d, &charge, account).map_err(|f| calculation(account, f, "add", "debit", None))?;
    let balance = subtract(account, &gross, &debit, "balance")?;
    // Reconcile independently against the sum of the individual charges (´alg:pnfirst:books´).
    let available =
        verifier::sum(place, &residual, &increment, account).map_err(|f| calculation(account, f, "add", "balance", None))?;
    let alternative = subtract(account, &available, &paid, "balance")?;
    if !verifier::order(place, &balance, &alternative, account)?.is_eq() {
        let expected = Operand::Number(alternative.into_fraction());
        let actual = Operand::Number(balance.into_fraction());
        return Err(disagreement(account, place, expected, actual));
    }
    columns.gross = account.keep(&author.amount)?;
    columns.residual = unit.amount(account, residual)?;
    columns.increment = unit.amount(account, increment)?;
    columns.charge = unit.amount(account, paid)?;
    columns.debit = unit.amount(account, debit)?;
    columns.balance = unit.amount(account, balance)?;
    columns.new_count = count;
    columns.count = unit.count(account, place, old + size)?;
    Ok(columns)
}

// A finding pairs outgoing cells with an incoming hull. The hull stays outside the column, because over several hops it
// stands only after the last one (´alg:pnwidth:reach´).
pub(super) struct Column {
    pub(super) source: Source,
    pub(super) cells: Vec<Cell>,
    place: Place,
    evidence: Vec<Comparison>,
}

fn binding(act: &Act) -> (CellKey<'_>, &Key) {
    (
        (
            [&act.author, &act.family, &act.source, &act.target],
            acts::leg(&act.incidence[0]),
            act.incidence.get(1).map(acts::leg),
        ),
        &act.identity,
    )
}

// An act with its list and its position there, because a row alone no longer names it (´alg:pnsecond:cells´).
#[derive(Clone, Copy)]
pub(super) struct Member<'a> {
    pub(super) prior: bool,
    pub(super) row: usize,
    pub(super) act: &'a Act,
}

impl Member<'_> {
    // Its numbers, in the list that holds it.
    fn numbers(&self) -> Place {
        let name = if self.prior {
            "entering.prior.mandatory"
        } else {
            "entering.current.mandatory"
        };
        at(field(name), self.row)
    }
}

// The acts of one cell in the order of their identities across both lists.
type Run<'a> = Vec<Member<'a>>;

// Only acts of a shared family have parallel partners. The identity orders a run without splitting it
// (´alg:pnfirst:cells´).
pub(super) fn runs<'a>(account: &mut Account, prior: &'a [Act], current: &'a [Act]) -> Checked<Vec<Run<'a>>> {
    let place = field("entering.current");
    let mut acts = keep_list(account, prior.len() + current.len())?;
    for (prior, list) in [(true, prior), (false, current)] {
        for (row, act) in list.iter().enumerate() {
            account.visit()?;
            let family = acts::listed(account, &act.family, place)?;
            if act.incidence.len() != 1 + usize::from(family.last.is_some()) {
                return Err(mistake(account, place));
            }
            acts.push(Member { prior, row, act });
        }
    }
    let index: CellIndex<'_, Member<'_>> = ordering::cells(account, &acts, |member| binding(member.act))?;
    let mut rest = index.rows();
    // No more runs than acts.
    let mut groups = keep_list(account, acts.len())?;
    while let Some(&(_, first)) = rest.first() {
        account.visit()?;
        let mut size = 1;
        if acts::listed(account, &first.act.family, place)?.shared {
            for (_, next) in &rest[1..] {
                account.visit()?;
                if !ordering::compare_cell(account, index.group(first), index.group(next))?.is_eq() {
                    break;
                }
                size += 1;
            }
        }
        let mut members = keep_list(account, size)?;
        members.extend(rest[..size].iter().map(|(_, member)| **member));
        groups.push(members);
        rest = &rest[size..];
    }
    Ok(groups)
}

// Accumulate both signed sums before either clip. The position for a failed addition belongs to the supplied act,
// even when its neighbours in the index came from the other list or the other end of its own (´alg:pnfirst:cells´).
fn fold(account: &mut Account, units: &Units<'_>, members: &[Member<'_>], names: &[&'static str]) -> Checked<(Vec<Named>, bool)> {
    let place = field("entering.current.mandatory");
    let mut totals = [literal(account, place, "0")?, literal(account, place, "0")?];
    for member in members {
        account.visit()?;
        let here = member.numbers();
        let [a, b] = member.act.mandatory.as_slice() else {
            return Err(mistake(account, here));
        };
        let pair = if account.equal(&a.name.bytes, names[0].as_bytes())? {
            [a, b]
        } else {
            [b, a]
        };
        for ((total, row), name) in totals.iter_mut().zip(pair).zip(names.iter().copied()) {
            let term = number(account, here, &row.value)?;
            *total = verifier::sum(here, total, &term, account).map_err(|f| calculation(account, f, "add", name, None))?;
        }
    }
    let low = literal(account, place, "-1")?;
    let high = literal(account, place, "1")?;
    let zero = literal(account, place, "0")?;
    let mut positive = true;
    let mut coordinates = keep_list(account, 2)?;
    for (name, sum) in names.iter().copied().zip(totals) {
        let clipped = if verifier::order(place, &sum, &low, account)?.is_lt() {
            literal(account, place, "-1")?
        } else if verifier::order(place, &sum, &high, account)?.is_gt() {
            literal(account, place, "1")?
        } else {
            sum
        };
        positive &= verifier::order(place, &clipped, &zero, account)?.is_gt();
        coordinates.push(Named {
            name: acts::declared(account, name)?,
            value: units.ratio(account, clipped)?,
        });
    }
    Ok((coordinates, positive))
}

// The numbers of a single act by name, in the order of the table and dated now even if the act is an earlier one
// (´alg:pnacts:recipient´). Their spelling has passed and nothing is added, so nrz has no part in this.
fn own(account: &mut Account, units: &Units<'_>, act: &Act, names: &[&str]) -> Checked<Vec<Named>> {
    let mut coordinates = keep_list(account, names.len())?;
    for name in names {
        let mut found = None;
        for row in &act.mandatory {
            account.visit()?;
            if account.equal(&row.name.bytes, name.as_bytes())? {
                found = Some(row);
                break;
            }
        }
        let row = found.ok_or_else(|| mistake(account, field("entering.current.mandatory")))?;
        let number = account.keep(&row.value.number)?;
        coordinates.push(Named {
            name: account.keep(&row.name)?,
            value: account.value(&Quantity::Ratio, units.boundary, units.boundary, number)?,
        });
    }
    Ok(coordinates)
}

// The signs of one half alone. Whatever stops here stands at the numbers of its act (´tab:pnfirst:stops´).
fn both_positive(account: &mut Account, place: Place, coordinates: &[Named]) -> Checked<bool> {
    let zero = literal(account, place, "0")?;
    for row in coordinates {
        account.visit()?;
        let value = number(account, place, &row.value)?;
        if !verifier::order(place, &value, &zero, account)?.is_gt() {
            return Ok(false);
        }
    }
    Ok(true)
}

// Either act of an event beside the other party, whom its cell can reach (´alg:pntrade:events´).
type Half<'a> = (&'a Key, &'a Key);

// An identity stands here at most once, since each key names one event alone and no act has two families. A carried
// event serves as well as a new one, so an older act is looked up afresh in every epoch (´alg:pntrade:later´).
fn halves<'a>(account: &mut Account, causes: &'a Causes) -> Checked<Vec<Half<'a>>> {
    let (old, new) = (&causes.entering.persistent_settlements, &causes.entering.new_settlements);
    let mut rows = keep_list(account, 2 * (old.len() + new.len()))?;
    for sale in old.iter().chain(new) {
        account.visit()?;
        rows.extend([(&sale.accept, &sale.buyer), (&sale.ratify, &sale.seller)]);
    }
    Ok(rows)
}

// Direction belongs to the cell, even when the author emits nothing (´alg:pnfirst:recipient´). A shared family reaches
// somebody through the target (´alg:pnacts:recipient´), and a half of a sale through its event alone, each by its own
// signs (´alg:pntrade:events´).
fn cell(
    account: &mut Account,
    units: &Units<'_>,
    profiles: &super::Index<'_, Anchor>,
    sales: &super::Index<'_, Half<'_>>,
    members: &[Member<'_>],
) -> Checked<Cell> {
    let first = members[0].act;
    let mut ids = keep_list(account, members.len())?;
    for Member { act, .. } in members {
        account.visit()?;
        ids.push(account.keep(&act.identity)?);
    }
    let row = acts::listed(account, &first.family, field("entering.current.family"))?;
    let mut recipient = &first.author;
    let coordinates = if row.shared {
        let (coordinates, positive) = fold(account, units, members, row.names)?;
        if positive && let Some((_, anchor)) = profiles.find(account, (&first.target, None))? {
            recipient = &anchor.actor;
        }
        coordinates
    } else {
        let coordinates = own(account, units, first, row.names)?;
        if let Some((_, &(_, person))) = sales.find(account, (&first.identity, None))?
            && both_positive(account, members[0].numbers(), &coordinates)?
        {
            recipient = person;
        }
        coordinates
    };
    Ok(Cell {
        acts: ids,
        author: account.keep(&first.author)?,
        recipient: account.keep(recipient)?,
        coordinates,
    })
}

// The least and the greatest rate that have reached a person, or nothing yet.
pub(super) type Ends<'a> = Option<(&'a Value, &'a Value)>;

fn include<'a>(a: &mut Account, slot: &mut Ends<'a>, (low, high): (&'a Value, &'a Value)) -> Checked {
    let Some((least, greatest)) = slot else {
        *slot = Some((low, high));
        return Ok(());
    };
    let place = epoch("Epoch.width");
    let lower = number(a, place, low)?;
    let old = number(a, place, least)?;
    if verifier::order(place, &lower, &old, a)?.is_lt() {
        *least = low;
    }
    let upper = number(a, place, high)?;
    let old = number(a, place, greatest)?;
    if verifier::order(place, &upper, &old, a)?.is_gt() {
        *greatest = high;
    }
    Ok(())
}

// Only the seed depends on emission. Whoever emits nothing starts empty and passes on what arrives (´alg:pnwidth:reach´).
pub(super) fn seeds<'a>(a: &mut Account, columns: &'a [Column]) -> Checked<Vec<Ends<'a>>> {
    let mut old = keep_list(a, columns.len())?;
    let place = epoch("Epoch.width");
    let zero = literal(a, place, "0")?;
    for column in columns {
        a.visit()?;
        let source = &column.source;
        let emission = number(a, place, &source.emission)?;
        let sends = verifier::order(place, &emission, &zero, a)?.is_gt();
        old.push(sends.then_some((&source.rate, &source.rate)));
    }
    Ok(old)
}

/// Gather one depth at a time, keeping each diagonal and comparing arrivals against earlier arrivals at this depth
/// (´verif:pnwidth:reach-meet´). Only the last scan includes the retained part (´arg:pnwidth:reach´).
pub(super) fn reach(
    a: &mut Account,
    hops: usize,
    columns: &[Column],
    factors: Option<&super::Factors<'_>>,
) -> Checked<Vec<Hull>> {
    if columns.is_empty() {
        return Ok(Vec::new());
    }
    let edges = gather(a, columns, factors)?;
    let mut old = seeds(a, columns)?;
    let mut next = keep_list(a, columns.len())?;
    for _ in 0..hops {
        a.visit()?;
        next.clear();
        for pair in &old {
            a.visit()?;
            next.push(*pair);
        }
        for &(to, from) in &edges {
            a.visit()?;
            if let Some(pair) = old[from] {
                include(a, &mut next[to], pair)?;
            }
        }
        std::mem::swap(&mut old, &mut next);
    }
    let place = epoch("Epoch.width");
    let one = literal(a, place, "1")?;
    let mut hulls = keep_list(a, columns.len())?;
    for (column, mut pair) in columns.iter().zip(old) {
        a.visit()?;
        let source = &column.source;
        let emission = number(a, place, &source.emission)?;
        // Whoever emits a part finds their own rate there already. One test still covers every retained part.
        if verifier::order(place, &emission, &one, a)?.is_lt() {
            include(a, &mut pair, (&source.rate, &source.rate))?;
        }
        let (least, greatest) = pair.ok_or_else(|| mistake(a, place))?;
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            lower: a.keep(least)?,
            upper: a.keep(greatest)?,
        });
    }
    Ok(hulls)
}

#[cfg(test)]
pub(super) fn supplied(source: &Source, cells: &[Cell]) -> Column {
    Column {
        source: source.clone(),
        cells: cells.to_vec(),
        place: epoch("Epoch.width"),
        evidence: Vec::new(),
    }
}

// Return recipient and origin of each cell that goes outward, sorted by recipient, also from people who emit nothing.
// Only a positive cell does (´alg:pnfirst:cells´), and only if its family has a positive factor (´alg:pnset:cells´). A
// repeated pair leaves extrema unchanged, while combining them here would require a second grouping. Stops in this shared
// pass have no personal subject (´dec:pnfirst:hop´).
pub(super) fn gather(
    account: &mut Account,
    columns: &[Column],
    factors: Option<&super::Factors<'_>>,
) -> Checked<Vec<(usize, usize)>> {
    let actors = sorted(account, columns, |column| (&column.source.actor, None))?;
    // Runs partition the acts of both lists, so the sum fits the room that their members had together.
    let mut count = 0;
    for column in columns {
        account.visit()?;
        count += column.cells.len();
    }
    let mut edges = keep_list(account, count)?;
    for (origin, column) in columns.iter().enumerate() {
        account.visit()?;
        for cell in &column.cells {
            account.visit()?;
            if let Some(table) = factors {
                let index = table.position(account, epoch("Epoch.width"), cell)?;
                if account.equal(table.rows[index].1.text().as_bytes(), b"0")? {
                    continue;
                }
            }
            if !account.same(&cell.recipient, &column.source.actor)? {
                let (target, _) = actors
                    .find(account, (&cell.recipient, None))?
                    .ok_or_else(|| mistake(account, epoch("Epoch.width")))?;
                edges.push((target, origin));
            }
        }
    }
    account.order(edges.len(), size_of::<(usize, usize)>())?;
    edges.sort_unstable();
    Ok(edges)
}

impl Check {
    fn person(&mut self, key: &Key) -> Checked {
        self.subject = Some(self.account.keep(key)?);
        Ok(())
    }

    fn detail(&mut self, place: Place, detail: Detail) {
        self.finding(place, FindingState::Established, None).detail = Some(detail);
    }

    // Keep the comparison, also of a gate that fails. A failure contradicts the claim.
    pub(super) fn gate(&mut self, place: Place, left: &Value, relation: Relation, right: &Value, reason: Reason) -> Checked {
        let (pass, evidence) = compare_values(&mut self.account, place, left, relation, right)?;
        self.witness(evidence)?;
        prove(&self.account, pass, place, reason)
    }

    // The lower end alone can establish safety. If only the upper one reaches the wall, safety stays open, and that
    // defeats the write as well (´alg:pnwidth:write´), (´alg:pninside:gates´).
    fn safety(&mut self, rate: &Support, wall: &Value) -> Checked {
        let place = field("present.wall");
        let range = match rate {
            Support::Exact(value) => return self.gate(place, value, Relation::GreaterEqual, wall, Reason::SAFETY),
            Support::Range(range) => range,
        };
        let account = &mut self.account;
        let low = Number::paid(&range.lower.0, account)?;
        let least = number(account, place, wall)?;
        let verdict = if verifier::order(place, &low, &least, account)?.is_ge() {
            Verdict::Pass
        } else {
            let high = Number::paid(&range.upper.0, account)?;
            if verifier::order(place, &high, &least, account)?.is_lt() {
                Verdict::Fail
            } else {
                Verdict::Indecisive
            }
        };
        let passes = verdict == Verdict::Pass;
        let evidence = Comparison::Tested(Tested {
            subject: None,
            left: Support::Range(Box::new(account.copy(range.as_ref())?)),
            relation: Relation::GreaterEqual,
            right: exact(account, wall)?,
            verdict,
        });
        self.witness(evidence)?;
        prove(&self.account, passes, place, Reason::SAFETY)
    }

    pub(super) fn books(&mut self, causes: &Causes, maps: &Maps<'_>) -> Checked<Books> {
        let authors = maps.gross.rows();
        self.begin(Part::Ledger, authors.len() + 1)?;
        let account = &mut self.account;
        let mut ledger = empty_ledger(account, &causes.frame)?;
        let price = price(account, causes)?;
        ledger.acts = keep_list(account, maps.acts.rows().len())?;
        ledger.authors = keep_list(account, authors.len())?;
        let mut offsets = keep_list(account, authors.len())?;
        // Offsets keep the supplied F positions while the answer follows actor order.
        for (_, act) in maps.acts.rows() {
            account.visit()?;
            ledger.acts.push(Charge {
                act: account.keep(&act.identity)?,
                author: account.keep(&act.author)?,
                price: account.keep(&price)?,
            });
        }
        // Preserve act order in the answer. Reuse a second order for each writer’s charges and stamps.
        let grouped = sorted(account, &ledger.acts, |row| (&row.author, Some(&row.act)))?;
        let mut groups = keep_list(account, authors.len())?;
        let history = sorted(account, &causes.entering.prior, |act| (&act.author, None))?;
        let mut earlier = history.rows();
        let mut rest = grouped.rows();
        for &(index, author) in authors {
            let place = at(field("entering.gross"), index);
            self.person(&author.actor)?;
            let account = &mut self.account;
            account.visit()?;
            offsets.push(index);
            let mut size = 0;
            for (_, act) in rest {
                account.visit()?;
                if !account.same(&author.actor, &act.author)? {
                    break;
                }
                size += 1;
            }
            let (own, others) = rest.split_at(size);
            rest = others;
            let mut group = keep_list(account, size)?;
            let mut ids = keep_list(account, size)?;
            let mut paid = literal(account, place, "0")?;
            for (offset, act) in own {
                account.visit()?;
                group.push(*offset);
                ids.push(account.keep(&act.act)?);
                let amount = number(account, place, &act.price)?;
                paid =
                    verifier::sum(place, &paid, &amount, account).map_err(|f| calculation(account, f, "add", "charge", None))?;
            }
            groups.push(group);
            // D already holds the charges of the earlier acts, so only their number counts (´alg:pnsecond:books´).
            let mut old = 0;
            while let Some((_, act)) = earlier.first() {
                account.visit()?;
                if !account.same(&author.actor, &act.author)? {
                    break;
                }
                earlier = &earlier[1..];
                old += 1;
            }
            let carried = maps.amounts.find(account, (&author.actor, None))?.map(|(_, row)| row);
            let columns = columns(account, causes, (index, author), &price, paid, (old, size), carried)?;
            let row = AuthorColumns {
                actor: account.keep(&author.actor)?,
                columns,
            };
            let zero = zero_like(account, place, &row.columns.balance)?;
            self.gate(place, &row.columns.balance, Relation::GreaterEqual, &zero, Reason::SOLVENCY)?;
            let detail = Detail::Ledger {
                account: Box::new(self.account.copy(&row)?),
                acts: ids,
            };
            self.detail(place, detail);
            ledger.authors.push(row);
        }
        // An act that met no author would stop the count for everybody after it (´alg:pnsecond:books´).
        if !earlier.is_empty() {
            return Err(mistake(&self.account, field("entering.prior")));
        }
        if authors.is_empty() {
            self.vacuous(epoch("Epoch.ledger"), Reason::NO_AUTHORS)?;
        } else {
            self.totals(&mut ledger)?;
        }
        Ok(Books {
            ledger,
            offsets,
            price,
            groups,
        })
    }

    // Sum the eleven columns over all authors and check that every act was counted once.
    fn totals(&mut self, ledger: &mut Ledger) -> Checked {
        let account = &mut self.account;
        for row in &ledger.authors {
            account.visit()?;
            accumulate(account, &mut ledger.total, row)?;
        }
        let place = field("entering.current");
        let added = verifier::natural(place, &ledger.total.new_count, account)?;
        if usize::try_from(added).ok() != Some(ledger.acts.len()) {
            let expected = Operand::Length(ledger.acts.len());
            let actual = Operand::Value(account.keep(&ledger.total.new_count)?);
            return Err(disagreement(account, place, expected, actual));
        }
        let total = account.copy(&ledger.total)?;
        self.detail(epoch("Epoch.ledger"), Detail::Totals(Box::new(total)));
        Ok(())
    }

    // For controls that start from the books. It takes the steps of the call in the same order.
    #[cfg(test)]
    pub(super) fn allocation(&mut self, causes: &Causes, books: &Books) -> Checked<(Vec<Value>, Option<Number>)> {
        let maps = Maps::index(&mut self.account, causes)?;
        self.begin(Part::Allocation, books.ledger.authors.len() + 1)?;
        let table = super::factors(&mut self.account, causes, &maps)?;
        self.allocate(causes, books, &table)
    }

    // Each member of a cell names its own list and row. The groups of charges instead index the ledger
    // (´alg:pnsecond:cells´). The caller has begun the part and formed the factors.
    pub(super) fn allocate(
        &mut self,
        causes: &Causes,
        books: &Books,
        table: &super::Factors<'_>,
    ) -> Checked<(Vec<Value>, Option<Number>)> {
        let units = Units {
            amount: Quantity::Amount(self.account.keep(&causes.frame.unit)?),
            boundary: &causes.frame.current,
        };
        let mut columns = self.freeze(causes, books, &units)?;
        let account = &mut self.account;
        let mut rest = columns.iter_mut();
        let mut current = rest.next();
        let profiles = sorted(account, &causes.frame.anchors, |row| (&row.profile, None))?;
        let pairs = halves(account, causes)?;
        let sales = sorted(account, &pairs, |row| (row.0, None))?;
        for members in runs(account, &causes.entering.prior, &causes.entering.current)? {
            account.visit()?;
            let act = members[0].act;
            while let Some(column) = &current {
                account.visit()?;
                if account.same(&column.source.actor, &act.author)? {
                    break;
                }
                current = rest.next();
            }
            let column = current.as_mut().ok_or_else(|| mistake(account, field("entering.current")))?;
            // While a cell is made, its author and their comparison wait for a stop (´conv:pnfirst:witness´).
            self.subject = Some(account.keep(&column.source.actor)?);
            std::mem::swap(&mut self.evidence, &mut column.evidence);
            column.cells.push(cell(account, &units, &profiles, &sales, &members)?);
            std::mem::swap(&mut self.evidence, &mut column.evidence);
            self.subject = None;
        }
        // Binding order can differ from first-act order across families (´tab:pnfirst:output´).
        for column in &mut columns {
            account.visit()?;
            let mut longest = 0;
            for cell in &column.cells {
                account.visit()?;
                longest = longest.max(cell.acts[0].bytes.len());
            }
            account.order(column.cells.len(), longest)?;
            column.cells.sort_unstable_by(|a, b| a.acts[0].cmp(&b.acts[0]));
        }
        self.width(&units, columns, causes.standing_rules.depth_masses.len(), Some(table))
    }

    // Each comparison waits in its column until the hull is known (´alg:pnfirst:width´). Until the emission stands it
    // is evidence of the person, so that a stop there still shows it (´conv:pnfirst:witness´).
    pub(super) fn freeze(&mut self, causes: &Causes, books: &Books, units: &Units<'_>) -> Checked<Vec<Column>> {
        let authors = &books.ledger.authors;
        let mut columns = keep_list(&mut self.account, authors.len())?;
        for (row, &offset) in authors.iter().zip(&books.offsets) {
            self.person(&row.actor)?;
            let account = &mut self.account;
            account.visit()?;
            let place = at(field("entering.gross"), offset);
            let count = number(account, place, &row.columns.count)?;
            let balance = number(account, place, &row.columns.balance)?;
            let u = number(account, place, &causes.present.numeraire)?;
            let scale =
                verifier::product(place, &u, &count, account).map_err(|f| calculation(account, f, "multiply", "rate", None))?;
            let rate = verifier::quotient(place, &balance, &scale, account)
                .map_err(|f| calculation(account, f, "divide", "rate", None))?;
            let p = number(account, place, &books.price)?;
            let paid = verifier::product(place, &p, &count, account)
                .map_err(|f| calculation(account, f, "multiply", "emission", None))?;
            let expense = units.amount(account, paid)?;
            let (enough, test) = compare_values(account, place, &row.columns.balance, Relation::GreaterEqual, &expense)?;
            self.witness(test)?;
            let account = &mut self.account;
            let paid = number(account, place, &expense)?;
            let emission = if enough {
                literal(account, place, "1")?
            } else {
                verifier::quotient(place, &balance, &paid, account)
                    .map_err(|f| calculation(account, f, "divide", "emission", None))?
            };
            let rate = units.ratio(account, rate)?;
            let source = Source {
                actor: account.keep(&row.actor)?,
                rate,
                emission: units.ratio(account, emission)?,
            };
            // An act forms at most one cell.
            let acts = verifier::natural(place, &row.columns.count, account)?;
            let acts = usize::try_from(acts).map_err(|_| mistake(account, place))?;
            let cells = keep_list(account, acts)?;
            columns.push(Column {
                source,
                cells,
                place,
                evidence: std::mem::take(&mut self.evidence),
            });
            self.subject = None;
        }
        Ok(columns)
    }

    // Beside the points give back the width that the closing finding shows, or nothing if it is zero.
    pub(super) fn width(
        &mut self,
        units: &Units<'_>,
        columns: Vec<Column>,
        depth: usize,
        factors: Option<&super::Factors<'_>>,
    ) -> Checked<(Vec<Value>, Option<Number>)> {
        let account = &mut self.account;
        if columns.is_empty() {
            self.vacuous(epoch("Epoch.width"), Reason::NO_AUTHORS)?;
            return Ok((Vec::new(), None));
        }
        let hulls = reach(account, depth, &columns, factors)?;
        let mut points = keep_list(account, columns.len())?;
        let start = self.findings.len();
        for hull in &hulls {
            account.visit()?;
            points.push(account.keep(&hull.lower)?);
        }
        for (column, hull) in columns.into_iter().zip(hulls) {
            self.person(&column.source.actor)?;
            self.evidence = column.evidence;
            self.account.visit()?;
            self.account.row::<Source>()?;
            self.account.row::<Hull>()?;
            self.detail(
                column.place,
                Detail::Allocation {
                    cells: column.cells,
                    source: Box::new(column.source),
                    hull: Box::new(hull),
                },
            );
        }
        // Close only after all personal findings. A difference that fails belongs to nobody
        // (´alg:pnwidth:join´).
        let place = epoch("Epoch.width");
        let account = &mut self.account;
        let mut maximum = None;
        for finding in &self.findings[start..] {
            account.visit()?;
            let Some(Detail::Allocation { hull, .. }) = &finding.detail else {
                return Err(mistake(account, place));
            };
            if account.same(&hull.lower, &hull.upper)? {
                continue;
            }
            let low = number(account, place, &hull.lower)?;
            let high = number(account, place, &hull.upper)?;
            let gap = verifier::difference(place, &high, &low, account)?;
            if let Some(best) = &maximum
                && verifier::order(place, &gap, best, account)?.is_le()
            {
                continue;
            }
            maximum = Some(gap);
        }
        let shown = if let Some(gap) = &maximum {
            account.text(gap.text().len())?;
            gap.clone()
        } else {
            literal(account, place, "0")?
        };
        let shown = computed(account, units.boundary, shown)?;
        self.detail(place, Detail::Width(shown));
        Ok((points, maximum))
    }

    // The standings after a proved image. The last product can still defeat the whole part, so every full standing is
    // formed before the first person gets a finding (´alg:pnwidth:verdict´). A proving pair only stands beside the claim
    // that it proves and enters no standing (´inv:evidence:supplied-verdict´).
    pub(super) fn standings(
        &mut self,
        causes: &Causes,
        books: &Books,
        claims: &[impl super::trial::Row],
        proof: &Proved,
    ) -> Checked<Vec<Standing>> {
        let now = &causes.frame.current;
        let account = &mut self.account;
        let units = Units {
            amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
            boundary: now,
        };
        let u = Number::paid(&causes.present.numeraire.number.0, account)?;
        let mut result = keep_list(account, claims.len())?;
        for ((claim, rate), &index) in claims.iter().zip(&proof.ranges).zip(&books.offsets) {
            self.account.visit()?;
            let place = at(field("entering.gross"), index);
            let standing = expand(&mut self.account, &units, &u, place, claim.actor(), rate);
            // A stop at the row belongs to its person, one at the account to nobody.
            if standing.as_ref().is_err_and(|stop| stop.fault.place == place) {
                self.person(claim.actor())?;
            }
            result.push(standing?);
        }
        for (((claim, pair), standing), &index) in claims.iter().zip(&proof.pairs).zip(&result).zip(&books.offsets) {
            self.person(&standing.actor)?;
            self.account.visit()?;
            // The own pair stays a Range even if its ends are equal (´verif:pnwidth:standing´).
            for (end, above) in [(&claim.range().lower, false), (&claim.range().upper, true)] {
                let account = &mut self.account;
                let end = Number::paid(&end.0, account)?;
                let claimed = computed(account, now, end)?;
                let low = Number::paid(&pair.lower.0, account)?;
                let high = Number::paid(&pair.upper.0, account)?;
                let own = computed_range(account, now, low, high)?;
                let (left, right) = if above { (own, claimed) } else { (claimed, own) };
                self.witness(Comparison::Tested(Tested {
                    subject: None,
                    left,
                    relation: Relation::LessEqual,
                    right,
                    verdict: Verdict::Pass,
                }))?;
            }
            let detail = Detail::Equilibrium(self.account.keep(standing)?);
            self.detail(at(field("entering.gross"), index), detail);
        }
        Ok(result)
    }

    // The standing r and ur from each point, with B = uHr as the check (´alg:pnfirst:image´).
    pub(super) fn equilibrium(&mut self, causes: &Causes, books: &Books, points: &[Value]) -> Checked<Vec<Standing>> {
        let authors = &books.ledger.authors;
        if points.len() != authors.len() {
            return Err(mistake(&self.account, epoch("Epoch.width")));
        }
        let mut result = keep_list(&mut self.account, authors.len())?;
        if authors.is_empty() {
            self.vacuous(record("record.image"), Reason::NO_AUTHORS)?;
        }
        let units = Units {
            amount: Quantity::Amount(self.account.keep(&causes.frame.unit)?),
            boundary: &causes.frame.current,
        };
        for ((row, &index), reduced) in authors.iter().zip(&books.offsets).zip(points) {
            self.person(&row.actor)?;
            let place = at(field("entering.gross"), index);
            let account = &mut self.account;
            account.visit()?;
            let rate = number(account, place, reduced)?;
            let count = number(account, place, &row.columns.count)?;
            let unit = number(account, place, &causes.present.numeraire)?;
            let full =
                verifier::product(place, &unit, &rate, account).map_err(|f| calculation(account, f, "multiply", "full", None))?;
            let check = verifier::product(place, &full, &count, account)
                .map_err(|f| calculation(account, f, "multiply", "full", None))?;
            let recovered = units.amount(account, check)?;
            if !account.same(&row.columns.balance, &recovered)? {
                let expected = Operand::Value(account.keep(&row.columns.balance)?);
                return Err(disagreement(account, place, expected, Operand::Value(recovered)));
            }
            let amount = units.amount(account, full)?;
            let value = Standing {
                actor: account.keep(&row.actor)?,
                reduced: exact(account, reduced)?,
                full: exact(account, &amount)?,
            };
            let detail = Detail::Equilibrium(account.keep(&value)?);
            self.detail(place, detail);
            result.push(value);
        }
        Ok(result)
    }

    // Certificate, individual safety and door, after capacity and policy (´alg:pnfirst:gates´).
    pub(super) fn gates(&mut self, causes: &Causes, books: &Books, standing: &[Standing], certificate: &Value) -> Checked {
        let now = &causes.frame.current;
        // A selected strength needs its proof as long as anybody participates, also without new acts (´alg:pnsecond:gates´).
        if books.ledger.authors.is_empty() {
            self.empty(Part::Certificate, epoch("Epoch.certificate"), Reason::NO_ACTS)?;
        } else {
            self.begin(Part::Certificate, 1)?;
            let place = epoch("Epoch.certificate");
            let one = literal(&mut self.account, place, "1")?.into_fraction();
            let maximum = self.account.value(&Quantity::Ratio, now, now, one)?;
            self.gate(place, certificate, Relation::LessEqual, &maximum, Reason::CERTIFICATE)?;
            self.establish(place);
        }
        if books.ledger.acts.is_empty() {
            self.begin(Part::Safety, 1)?;
            self.finding(epoch("Epoch.safety"), FindingState::Inapplicable, Some(Reason::NO_ACTS));
            return self.empty(Part::Door, epoch("Epoch.door"), Reason::NO_ACTS);
        }
        let mut writers = 0;
        for group in &books.groups {
            self.account.visit()?;
            writers += usize::from(!group.is_empty());
        }
        self.begin(Part::Safety, writers)?;

        for ((person, &index), group) in standing.iter().zip(&books.offsets).zip(&books.groups) {
            if group.is_empty() {
                continue;
            }
            self.person(&person.actor)?;
            let place = at(field("entering.gross"), index);
            let account = &mut self.account;
            account.visit()?;
            let mut stamps = keep_list(account, group.len())?;
            for &offset in group {
                account.visit()?;
                let charge = books.charge(account, place, offset)?;
                stamps.push(Stamp {
                    act: account.keep(&charge.act)?,
                    author: account.keep(&person.actor)?,
                    reduced: account.keep(&person.reduced)?,
                });
            }
            self.safety(&person.reduced, &causes.present.wall)?;
            self.detail(place, Detail::Safety(stamps));
        }
        self.begin(Part::Door, 1)?;
        let account = &mut self.account;
        // Paid before the first product, even beside the scratch of a gain (´alg:pnwidth:start´).
        let permit = verifier::reserve_wide(account)?;
        // The ledger has already grouped the charges by writer (´tab:pnsecond:who´).
        let mut rows = keep_list(account, writers)?;
        for ((row, person), group) in books.ledger.authors.iter().zip(standing).zip(&books.groups) {
            account.visit()?;
            if group.is_empty() {
                continue;
            }
            rows.push((&person.actor, &person.reduced, &row.columns.new_count));
        }
        let total = &books.ledger.total.new_count;
        let ends = super::door::sum_ends(account, &permit, &rows, total)?;
        // Policy has proved w ≤ d, so f = d (´alg:pnwidth:door-test´).
        let place = field("entering.current");
        let k = number(account, place, total)?;
        let policy = number(account, place, &causes.present.policy)?;
        let limit = verifier::wide_product(place, &k, &policy, &permit, account)?;
        self.door(&permit, now, ends, limit)?;
        self.establish(epoch("Epoch.door"));
        Ok(())
    }
}

/// What a cell weighs. Its signs have chosen the recipient and count no more (´alg:pnwidth:weight´). Two factors weigh the
/// product of their roots, for which the bases ask nrz. A single one stands beside an empty text and weighs itself
/// (´alg:pnwidth:bases´).
pub(super) enum Weight<'a> {
    Zero,
    One,
    Factors(&'a str, &'a str),
}

// A zero wins even beside a fraction, and only unit magnitudes make one (´alg:pnwidth:weight´).
pub(super) fn weight<'a>(account: &mut Account, place: Place, cell: &'a Cell) -> Result<Weight<'a>, Fault> {
    let magnitude = |row: &'a Named| row.value.number.0.trim_start_matches('-');
    let (x, y) = match cell.coordinates.as_slice() {
        [] => return Ok(Weight::One),
        [x] => (magnitude(x), ""),
        [x, y] => (magnitude(x), magnitude(y)),
        _ => return Err(*mistake(account, place).fault),
    };
    let alone = y.is_empty();
    if account.equal(x.as_bytes(), b"0")? || (!alone && account.equal(y.as_bytes(), b"0")?) {
        return Ok(Weight::Zero);
    }
    if account.equal(x.as_bytes(), b"1")? && (alone || account.equal(y.as_bytes(), b"1")?) {
        return Ok(Weight::One);
    }
    Ok(Weight::Factors(x, y))
}

// The lower end is multiplied first, and equal ends need only that one product (´alg:pnwidth:recover´).
fn expand(account: &mut Account, units: &Units<'_>, u: &Number, place: Place, actor: &Key, rate: &Pair) -> Checked<Standing> {
    let now = units.boundary;
    let product = |account: &mut Account, end: &Number| {
        verifier::product(place, u, end, account).map_err(|f| calculation(account, f, "multiply", "full", None))
    };
    let low = Number::paid(&rate.lower.0, account)?;
    let least = product(account, &low)?;
    let (reduced, full) = if account.same(&rate.lower, &rate.upper)? {
        let reduced = computed(account, now, low)?;
        account.row::<Value>()?;
        (reduced, Support::Exact(Box::new(units.amount(account, least)?)))
    } else {
        let high = Number::paid(&rate.upper.0, account)?;
        let greatest = product(account, &high)?;
        let reduced = computed_range(account, now, low, high)?;
        account.row::<RangeSupport>()?;
        let full = RangeSupport {
            quantity: account.keep(&units.amount)?,
            boundary: account.keep(now)?,
            vintage: account.keep(now)?,
            lower: least.into_fraction(),
            upper: greatest.into_fraction(),
        };
        (reduced, Support::Range(Box::new(full)))
    };
    Ok(Standing {
        actor: account.keep(actor)?,
        reduced,
        full,
    })
}
