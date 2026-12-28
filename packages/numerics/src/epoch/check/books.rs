//! Independent ledger and singleton home columns (´alg:pnfirst:books´).

use super::super::values::{AuthorColumns, Cell, Charge, Detail, Hull, Source, Stamp, Standing};
use super::{
    Account, Causes, Check, Checked, Columns, Fault, FindingState, Fraction, Key, Ledger, Maps, Number, Operand, Part, Place,
    PriceForm, Quantity, Refusal, Relation, Shown, Support, Value, Witness, at, compare_values, computed, empty_ledger, epoch,
    exact, field, literal, mistake, number, prove, record, sorted, verifier, zero_columns, zero_like,
};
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

fn keep_list<T>(account: &mut Account, count: usize) -> Checked<Vec<T>> {
    for _ in 0..count {
        account.row::<T>()?;
    }
    Ok(Vec::with_capacity(count))
}

struct Units<'a> {
    amount: Quantity,
    boundary: &'a Key,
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
        let length = if count == 0 { 1 } else { count.ilog10() as usize + 1 };
        account.text(length)?;
        let mut text = String::with_capacity(length);

        write!(text, "{count}").expect("writing to a string");
        let value = verifier::read(place, &Fraction(text), account)?;
        self.value(account, &Quantity::Count, value)
    }
}

fn price(account: &mut Account, causes: &Causes) -> Checked<Value> {
    let present = &causes.present;
    if let PriceForm::Supplied(value) = &present.price {
        return Ok(account.keep(value)?);
    }
    let place = field("Present.price");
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
    let mut error = Refusal::from(fault);
    if matches!(error.fault.predicate, "size" | "text length" | "nonzero divisor") {
        if let Err(stop) = account.row::<Witness>() {
            return stop.into();
        }
        let actor = actor.filter(|_| error.fault.predicate == "size");
        let term = match actor.map(|key| account.keep(key)).transpose() {
            Ok(key) => key,
            Err(stop) => return stop.into(),
        };
        error.fault.witness = Some(Box::new(Witness {
            within: None,
            shown: Shown::Calculation {
                operation,
                column: (error.fault.predicate == "size").then_some(name),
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
    let place = field("Entering.F");
    macro_rules! add {
        ($($column:ident => $name:literal),+) => {$(
            total.$column=plus(account,place,&total.$column,&row.columns.$column,$name,&row.actor)?;
        )+};
    }
    add!(
        prior_gross => "prior-gross",
        prior_debit => "prior-debit",
        prior_count => "prior-count",
        residual => "residual",
        increment => "increment",
        added => "added",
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
    place: Place,
    author: &super::super::values::Completed,
    price: &Value,
    paid: Number,
    size: usize,
) -> Checked<Columns> {
    let unit = Units {
        amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
        boundary: &causes.frame.current,
    };
    let count = unit.count(account, place, size)?;
    let n = number(account, place, &count)?;
    let p = number(account, place, price)?;
    let debit = verifier::product(place, &n, &p, account).map_err(|f| calculation(account, f, "multiply", "debit", None))?;
    let gross = number(account, place, &author.amount)?;
    let balance =
        verifier::difference(place, &gross, &debit, account).map_err(|f| calculation(account, f, "subtract", "balance", None))?;
    let alternative =
        verifier::difference(place, &gross, &paid, account).map_err(|f| calculation(account, f, "subtract", "balance", None))?;
    if !verifier::order(place, &balance, &alternative, account)?.is_eq() {
        let expected = Operand::Number(alternative.into_fraction());
        let actual = Operand::Number(balance.into_fraction());
        return Err(disagreement(account, place, expected, actual));
    }
    let mut columns = zero_columns(account, &causes.frame)?;
    columns.gross = account.keep(&author.amount)?;
    columns.increment = account.keep(&author.amount)?;
    columns.charge = unit.amount(account, paid)?;
    columns.debit = unit.amount(account, debit)?;
    columns.balance = unit.amount(account, balance)?;
    columns.added = account.keep(&count)?;
    columns.count = count;
    Ok(columns)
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
    pub(super) fn gate(
        &mut self,
        place: Place,
        left: &Value,
        relation: Relation,
        right: &Value,
        reason: &'static str,
    ) -> Checked {
        let (pass, evidence) = compare_values(&mut self.account, place, left, relation, right)?;
        self.witness(evidence)?;
        prove(&self.account, pass, place, reason)
    }

    pub(super) fn books(&mut self, causes: &Causes, maps: &Maps<'_>) -> Checked<Books> {
        let authors = maps.completed.rows();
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
        // Preserve act order in the answer. Reuse a second order for each writer’s charges, cells and stamps.
        let grouped = sorted(account, &ledger.acts, |row| (&row.author, Some(&row.act)))?;
        let mut groups = keep_list(account, authors.len())?;
        let mut rest = grouped.rows();
        for &(index, author) in authors {
            let place = at(field("Entering.F"), index);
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
            let columns = columns(account, causes, place, author, &price, paid, size)?;
            let row = AuthorColumns {
                actor: account.keep(&author.actor)?,
                columns,
            };
            let zero = zero_like(account, place, &row.columns.balance)?;
            self.gate(place, &row.columns.balance, Relation::GreaterEqual, &zero, "solvency")?;
            let detail = Detail::Ledger {
                account: Box::new(self.account.copy(&row)?),
                acts: ids,
            };
            self.detail(place, detail);
            ledger.authors.push(row);
        }
        if authors.is_empty() {
            self.vacuous(epoch("Epoch.Ledger"), "no authors")?;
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
        let place = field("Entering.current");
        let added = verifier::natural(place, &ledger.total.added, account)?;
        if usize::try_from(added).ok() != Some(ledger.acts.len()) {
            let expected = Operand::Length(ledger.acts.len());
            let actual = Operand::Value(account.keep(&ledger.total.added)?);
            return Err(disagreement(account, place, expected, actual));
        }
        let total = account.copy(&ledger.total)?;
        self.detail(epoch("Epoch.Ledger"), Detail::Totals(Box::new(total)));
        Ok(())
    }

    // Rates and emissions, the cells of each person and the hull of each column (´alg:pnfirst:cells´), (´alg:pnfirst:width´).
    pub(super) fn allocation(&mut self, causes: &Causes, books: &Books) -> Checked {
        let authors = &books.ledger.authors;
        self.begin(Part::Allocation, authors.len() + 1)?;
        let now = &causes.frame.current;
        let units = Units {
            amount: Quantity::Amount(self.account.keep(&causes.frame.unit)?),
            boundary: now,
        };
        for ((row, &offset), group) in authors.iter().zip(&books.offsets).zip(&books.groups) {
            self.person(&row.actor)?;
            let account = &mut self.account;
            account.visit()?;
            let place = at(field("Entering.F"), offset);
            let count = number(account, place, &row.columns.count)?;
            let balance = number(account, place, &row.columns.balance)?;
            let u = number(account, place, &causes.present.numeraire)?;
            let p = number(account, place, &books.price)?;
            let scale =
                verifier::product(place, &u, &count, account).map_err(|f| calculation(account, f, "multiply", "rate", None))?;
            let rate = verifier::quotient(place, &balance, &scale, account)
                .map_err(|f| calculation(account, f, "divide", "rate", None))?;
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
            // The diagonal starts with the self base and gathers the term of each cell that stays at home.
            let mut home = number(account, place, &causes.standing.self_base)?;
            let mut cells = keep_list(account, group.len())?;
            for &offset in group {
                account.visit()?;
                let charge = books.charge(account, place, offset)?;
                let term = literal(account, place, "1")?;
                home = verifier::sum(place, &home, &term, account).map_err(|f| calculation(account, f, "add", "home", None))?;
                cells.push(Cell {
                    act: account.keep(&charge.act)?,
                    author: account.keep(&row.actor)?,
                    recipient: account.keep(&row.actor)?,
                    term: units.ratio(account, term)?,
                });
            }
            account.row::<Source>()?;
            let source = Source {
                actor: account.keep(&row.actor)?,
                rate: account.keep(&rate)?,
                emission: units.ratio(account, emission)?,
                home: units.ratio(account, home)?,
            };
            account.row::<Hull>()?;
            let hull = Hull {
                actor: account.keep(&row.actor)?,
                least: account.keep(&rate)?,
                greatest: rate,
            };
            self.detail(place, Detail::Allocation(cells, Box::new(source), Box::new(hull)));
        }
        if authors.is_empty() {
            return self.vacuous(epoch("Epoch.width"), "no authors");
        }
        // Every Registration stays with its author, so one rate reaches each column. All hulls are points and W is zero.
        let width = literal(&mut self.account, epoch("Epoch.width"), "0")?;
        let exact = computed(&mut self.account, now, width)?;
        self.detail(epoch("Epoch.width"), Detail::Width(exact));
        Ok(())
    }

    // The standing r and ur from balance and count, with B = uHr as the check (´alg:pnfirst:image´).
    pub(super) fn equilibrium(&mut self, causes: &Causes, books: &Books) -> Checked<Vec<Standing>> {
        let authors = &books.ledger.authors;
        self.begin(Part::Equilibrium, authors.len().max(1))?;
        let mut result = keep_list(&mut self.account, authors.len())?;
        if authors.is_empty() {
            self.vacuous(record("Record.image"), "no authors")?;
        }
        let units = Units {
            amount: Quantity::Amount(self.account.keep(&causes.frame.unit)?),
            boundary: &causes.frame.current,
        };
        for (row, &index) in authors.iter().zip(&books.offsets) {
            self.person(&row.actor)?;
            let place = at(field("Entering.F"), index);
            let account = &mut self.account;
            account.visit()?;
            let balance = number(account, place, &row.columns.balance)?;
            let count = number(account, place, &row.columns.count)?;
            let unit = number(account, place, &causes.present.numeraire)?;
            let full = verifier::quotient(place, &balance, &count, account)
                .map_err(|f| calculation(account, f, "divide", "full", None))?;
            let rate = verifier::quotient(place, &full, &unit, account)
                .map_err(|f| calculation(account, f, "divide", "reduced", None))?;
            let expected = verifier::product(place, &unit, &count, account)
                .map_err(|f| calculation(account, f, "multiply", "full", None))?;
            let check = verifier::product(place, &expected, &rate, account)
                .map_err(|f| calculation(account, f, "multiply", "full", None))?;
            let recovered = units.amount(account, check)?;
            if !account.same(&row.columns.balance, &recovered)? {
                let expected = Operand::Value(account.keep(&row.columns.balance)?);
                return Err(disagreement(account, place, expected, Operand::Value(recovered)));
            }
            let reduced = units.ratio(account, rate)?;
            let amount = units.amount(account, full)?;
            let value = Standing {
                actor: account.keep(&row.actor)?,
                reduced: exact(account, &reduced)?,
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
        if books.ledger.acts.is_empty() {
            self.empty(Part::Certificate, epoch("Epoch.certificate"), "no acts")?;
            self.begin(Part::Safety, 1)?;
            self.finding(epoch("Epoch.safety"), FindingState::Inapplicable, Some("no acts"));
            return self.empty(Part::Door, epoch("Epoch.door"), "no acts");
        }
        self.begin(Part::Certificate, 1)?;
        let place = epoch("Epoch.certificate");
        let one = literal(&mut self.account, place, "1")?.into_fraction();
        let now = &causes.frame.current;
        let maximum = self.account.value(&Quantity::Ratio, now, now, one)?;
        self.gate(place, certificate, Relation::LessEqual, &maximum, "certificate")?;
        self.establish(place);
        self.begin(Part::Safety, standing.len())?;

        for ((person, &index), group) in standing.iter().zip(&books.offsets).zip(&books.groups) {
            self.person(&person.actor)?;
            let place = at(field("Entering.F"), index);
            let account = &mut self.account;
            account.visit()?;
            let Support::Exact(rate) = &person.reduced else {
                return Err(mistake(account, place));
            };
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
            let wall = field("Present.w");
            self.gate(wall, rate, Relation::GreaterEqual, &causes.present.wall, "safety")?;
            self.detail(place, Detail::Safety(stamps));
        }
        self.begin(Part::Door, 1)?;
        let place = field("Entering.current");
        let account = &mut self.account;
        let sum = stamp_sum(account, books, standing)?;
        let policy = number(account, place, &causes.present.policy)?;
        // The policy gate has shown w ≤ d, so d is the greater of the two that the door asks for.
        let k = number(account, place, &books.ledger.total.added)?;
        let threshold =
            verifier::product(place, &k, &policy, account).map_err(|f| calculation(account, f, "multiply", "door", None))?;
        let unit = Units {
            amount: Quantity::Ratio,
            boundary: now,
        };
        let amount = unit.ratio(account, sum)?;
        let limit = unit.ratio(account, threshold)?;
        self.gate(field("Present.d"), &amount, Relation::GreaterEqual, &limit, "door")?;
        self.establish(epoch("Epoch.door"));
        Ok(())
    }
}

// Current counts weight the recovered endpoints. Width zero makes the two sides identical.
// The authors start in Actor key order. The merge takes the left product on a tie (´alg:pninside:stamp-size´).
fn stamp_sum(account: &mut Account, books: &Books, standing: &[Standing]) -> Checked<Number> {
    let place = field("Entering.current");
    let mut products = keep_list(account, standing.len())?;
    for (row, person) in books.ledger.authors.iter().zip(standing) {
        account.visit()?;
        let Support::Exact(value) = &person.reduced else {
            return Err(mistake(account, place));
        };
        let rate = number(account, place, value)?;
        let count = number(account, place, &row.columns.added)?;
        let product = verifier::product(place, &rate, &count, account)
            .map_err(|f| calculation(account, f, "multiply", "stamp-sum", Some(&person.actor)))?;
        products.push((product, &person.actor));
    }
    let mut order: Vec<&(Number, &Key)> = keep_list(account, products.len())?;
    order.extend(&products);
    let mut buffer = keep_list(account, products.len())?;
    let mut width = 1;
    while width < order.len() {
        for run in order.chunks(2 * width) {
            let (mut left, mut right) = run.split_at(width.min(run.len()));
            while let (Some((&x, after_x)), Some((&y, after_y))) = (left.split_first(), right.split_first()) {
                account.visit()?;
                if verifier::order(place, &x.0, &y.0, account)?.is_gt() {
                    buffer.push(y);
                    right = after_y;
                } else {
                    buffer.push(x);
                    left = after_x;
                }
            }
            buffer.extend_from_slice(left);
            buffer.extend_from_slice(right);
        }
        std::mem::swap(&mut order, &mut buffer);
        buffer.clear();
        width *= 2;
    }
    let mut total = literal(account, place, "0")?;
    for (product, actor) in order {
        account.visit()?;
        total = verifier::sum(place, &total, product, account)
            .map_err(|f| calculation(account, f, "add", "stamp-sum", Some(actor)))?;
    }
    Ok(total)
}
