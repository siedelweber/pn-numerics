//! Writer displays, stamps and admission (´alg:pnfirst:gates´), (´alg:pnfirst:views´).

use std::cmp::Ordering;

use super::super::account::Account;
use super::super::arithmetic::producer;
use super::super::leaves::{at, place};
use super::super::ordering::{self, sorted};
use super::super::values::Projection::Causes as Input;
use super::super::values::{
    Admission, Benchmarks, Comparison, Fault, FaultKind, Key, Ledger, Personal, Place, Quantity, Relation, Solution, Stamp,
    Support, Thresholds, Value, Verdict,
};
use super::fence::Calls;
use super::refusal::{calculate, evidence, tell};
use super::{CURRENT, Epoch, FUNDS, Subject, current, literal, rows};

pub(super) fn minimum(
    a: &mut Account,
    location: Place,
    actor: &Key,
    left: &Value,
    right: &Value,
) -> Result<(bool, Comparison), Fault> {
    let x = producer::read(location, &left.number, a)?;
    let y = producer::read(location, &right.number, a)?;
    let pass = producer::order(location, &x, &y, a)? != Ordering::Less;
    let verdict = if pass { Verdict::Pass } else { Verdict::Fail };
    Ok((pass, tell(a, Some(actor), left, Relation::GreaterEqual, right, verdict)?))
}

// Read each operand once for the gate and any later use, such as capacity slack.
pub(super) fn at_most(
    account: &mut Account,
    location: Place,
    (left, a): (&Value, &producer::Number),
    (right, b): (&Value, &producer::Number),
) -> Result<(bool, Comparison), Fault> {
    let passes = producer::order(location, a, b, account)? != Ordering::Greater;
    let verdict = if passes { Verdict::Pass } else { Verdict::Fail };
    Ok((passes, evidence(account, left, right, verdict)?))
}

// Balances against the price and the three benchmarks (´alg:pnfirst:views´).
pub(super) fn displays(
    a: &mut Account,
    s: &Subject<'_>,
    ledger: &Ledger,
    threshold: &Value,
) -> Result<(Vec<Personal>, Vec<Benchmarks>), Fault> {
    let mut balances = rows::<Personal>(a, ledger.authors.len())?;
    let mut benchmarks = rows::<Benchmarks>(a, ledger.authors.len())?;
    let price = current(a, s, &s.quantities.per_act, &s.price)?;
    for (author, (i, _)) in ledger.authors.iter().zip(s.maps.funding.rows()) {
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let actor = &author.actor;
        let columns = &author.columns;
        let (_, comparison) = minimum(a, loc, actor, &columns.balance, &price)?;
        balances.push(Personal {
            actor: a.keep(actor)?,
            comparison,
        });
        let h = producer::read(loc, &columns.count.number, a)?;
        let debit = producer::read(loc, &columns.debit.number, a)?;
        let level = |a: &mut Account, limit: &Value, column| {
            let x = producer::read(loc, &limit.number, a)?;
            let units = calculate(a, "multiply", column, None, |a| producer::product(loc, &s.u, &h, a))?;
            let addition = calculate(a, "multiply", column, None, |a| producer::product(loc, &units, &x, a))?;
            let amount = calculate(a, "add", column, None, |a| producer::sum(loc, &debit, &addition, a))?;
            current(a, s, &s.quantities.amount, &amount)
        };
        benchmarks.push(Benchmarks {
            actor: a.keep(actor)?,
            payment: a.keep(&columns.debit)?,
            wall: level(a, &s.causes.present.wall, "wall")?,
            door: level(a, threshold, "door")?,
        });
    }
    Ok((balances, benchmarks))
}

// A singleton and the hop at rung zero both give an exact standing (´req:pnwidth:hop´).
fn point<'a>(a: &Account, support: &'a Support) -> Result<&'a Value, Fault> {
    match support {
        Support::Exact(value) => Ok(value),
        Support::Range(_) => Err(a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.anchor"), "identity")),
    }
}

pub(super) struct Term<'a> {
    pub(super) actor: &'a Key,
    pub(super) product: producer::Number,
}

fn term_order(a: &mut Account, left: &Term<'_>, right: &Term<'_>, calls: Calls<'_>) -> Result<Ordering, Fault> {
    match calls.order(&left.product, &right.product, a)? {
        Ordering::Equal => ordering::compare(a, (left.actor, None), (right.actor, None)),
        order => Ok(order),
    }
}

// Exact comparisons can stop the call. Keep a max heap so each comparison can return its own fault. Inserting each
// term into an ordered list would be shorter, but moves a number of rows that grows with the square and is not paid.
fn sift(a: &mut Account, terms: &mut [Term<'_>], mut root: usize, calls: Calls<'_>) -> Result<(), Fault> {
    while root < terms.len() / 2 {
        a.visit()?;
        let mut child = 2 * root + 1;
        if child + 1 < terms.len() && term_order(a, &terms[child], &terms[child + 1], calls)? == Ordering::Less {
            child += 1;
        }
        if term_order(a, &terms[root], &terms[child], calls)? != Ordering::Less {
            break;
        }
        terms.swap(root, child);
        root = child;
    }
    Ok(())
}

// Weight first, then add by product and break ties by Actor key (´alg:pninside:stamp-size´).
pub(super) fn sort_terms(a: &mut Account, terms: &mut [Term<'_>], calls: Calls<'_>) -> Result<(), Fault> {
    let mut longest = 0;
    for term in terms.iter() {
        a.visit()?;
        longest = longest.max(term.product.text().len());
    }
    a.order(terms.len(), longest)?;
    for root in (0..terms.len() / 2).rev() {
        sift(a, terms, root, calls)?;
    }
    for end in (1..terms.len()).rev() {
        terms.swap(0, end);
        sift(a, &mut terms[..end], 0, calls)?;
    }
    Ok(())
}

fn stamp_sum(a: &mut Account, terms: &mut [Term<'_>], loc: Place) -> Result<producer::Number, Fault> {
    sort_terms(a, terms, Calls { at: loc, permit: None })?;
    let mut sum = literal(a, loc, "0")?;
    for term in terms {
        a.visit()?;
        sum = calculate(a, "add", "stamp-sum", Some(term.actor), |a| {
            producer::sum(loc, &sum, &term.product, a)
        })?;
    }
    Ok(sum)
}

// Rung zero has no attempt and its fence is exactly zero, so there the certificate is 0 ≤ 1 (´alg:pnfirst:gates´).
fn certify(a: &mut Account, s: &Subject<'_>, solution: &Solution) -> Result<(bool, Comparison), Fault> {
    if s.maps.acts.rows().is_empty() {
        return Ok((true, Comparison::Empty("no acts")));
    }
    let loc = place(Input, CURRENT);
    let one = literal(a, loc, "1")?;
    let unit = current(a, s, &Quantity::Ratio, &one)?;
    for attempt in &solution.attempts {
        a.visit()?;
        if !a.same(&attempt.rung, &solution.rung)? {
            continue;
        }
        let left = match &attempt.mc {
            Support::Exact(value) => a.keep(value.as_ref())?,
            Support::Range(range) => {
                let upper = a.keep(&range.upper)?;
                a.value(&range.quantity, &range.boundary, &range.vintage, upper)?
            }
        };
        let bound = producer::read(loc, &left.number, a)?;
        return at_most(a, loc, (&left, &bound), (&unit, &one));
    }
    if a.equal(solution.rung.number.0.as_bytes(), b"0")? {
        let nil = literal(a, loc, "0")?;
        return at_most(a, loc, (&solution.rung, &nil), (&unit, &one));
    }
    Err(a.fault(FaultKind::BackendFailure, loc, "identity"))
}

// Admission pays for the tag and pointer. The current ratio already owns its paid texts (´tab:pnfirst:charges´).
fn aggregate(a: &mut Account, value: Value) -> Result<Support, Fault> {
    a.row::<Value>()?;
    Ok(Support::Exact(Box::new(value)))
}

// Everything that needs the standing: certificate, stamps, safety, mean and door (´alg:pnfirst:gates´).
pub(super) fn gates(
    a: &mut Account,
    s: &Subject<'_>,
    solution: Solution,
    threshold: &Value,
    count: &producer::Number,
    ledger: &Ledger,
) -> Result<(Admission, bool), Fault> {
    let loc = place(Input, CURRENT);
    let mut stamps = rows::<Stamp>(a, s.maps.acts.rows().len())?;
    let mut thresholds = rows::<Thresholds>(a, ledger.authors.len())?;
    let mut safety = rows::<Personal>(a, ledger.authors.len())?;
    let (mut passes, certificate) = certify(a, s, &solution)?;
    let ordered = sorted(a, &solution.standing, |r| (&r.actor, None))?;
    let mut terms = rows::<Term<'_>>(a, ledger.authors.len())?;
    for (_, act) in s.maps.acts.rows() {
        a.visit()?;
        let (_, person) = ordered
            .find(a, (&act.author, None))?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))?;
        stamps.push(Stamp {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            reduced: a.keep(&person.reduced)?,
        });
    }
    for (person, (i, _)) in solution.standing.iter().zip(s.maps.funding.rows()) {
        a.visit()?;
        let actor = &person.actor;
        let rate = point(a, &person.reduced)?;
        let field = at(place(Input, FUNDS), *i);
        let (safe, wall) = minimum(a, field, actor, rate, &s.causes.present.wall)?;
        passes &= safe;
        let (_, door) = minimum(a, field, actor, rate, threshold)?;
        safety.push(Personal {
            actor: a.keep(actor)?,
            comparison: a.keep(&wall)?,
        });
        thresholds.push(Thresholds {
            actor: a.keep(actor)?,
            wall,
            door,
        });
    }
    // Every author table is built in funding key order. Stamps instead follow acts.
    for (author, person) in ledger.authors.iter().zip(&solution.standing) {
        a.visit()?;
        let actor = &author.actor;
        let n = producer::read(loc, &author.columns.added.number, a)?;
        let rate = producer::read(loc, &point(a, &person.reduced)?.number, a)?;
        let product = calculate(a, "multiply", "stamp-sum", Some(actor), |a| {
            producer::product(loc, &rate, &n, a)
        })?;
        terms.push(Term { actor, product });
    }
    let sum = stamp_sum(a, &mut terms, loc)?;
    let limit = producer::read(loc, &threshold.number, a)?;
    let product = calculate(a, "multiply", "headroom", None, |a| producer::product(loc, count, &limit, a))?;
    let free = calculate(a, "subtract", "headroom", None, |a| {
        producer::difference(loc, &sum, &product, a)
    })?;
    let (mean, door) = if stamps.is_empty() {
        (None, Comparison::Empty("no acts"))
    } else {
        let average = calculate(a, "divide", "mean", None, |a| producer::quotient(loc, &sum, count, a))?;
        let enough = producer::order(loc, &average, &limit, a)? != Ordering::Less;
        passes &= enough;
        let value = current(a, s, &Quantity::Ratio, &average)?;
        let verdict = if enough { Verdict::Pass } else { Verdict::Fail };
        let test = tell(a, None, &value, Relation::GreaterEqual, threshold, verdict)?;
        (Some(aggregate(a, value)?), test)
    };
    let sum = current(a, s, &Quantity::Ratio, &sum)?;
    let stamp_sum = aggregate(a, sum)?;
    let headroom = current(a, s, &Quantity::Ratio, &free)?;
    Ok((
        Admission {
            solution,
            certificate,
            stamps,
            stamp_sum,
            mean,
            headroom: aggregate(a, headroom)?,
            safety,
            door,
            thresholds,
        },
        passes,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::Operation;
    use super::super::tests::limits;
    use super::*;

    /// Claim: Equal weighted rates enter the sum in Actor key order.
    /// Evidence: The three products include two equal fractions on either side of a smaller one.
    /// ´claim:pnfirst:evaluate-stamp-ties´
    /// ´test:unit:evaluate-stamp-ties´
    #[test]
    fn evaluate_stamp_ties() -> Result<(), Fault> {
        use crate::epoch::fixtures::key;
        let mut account = Account::new(Operation::Evaluate, limits());
        account.open()?;
        let loc = place(Input, CURRENT);
        let first = key(Key::ACTOR, "A");
        let second = key(Key::ACTOR, "B");
        let third = key(Key::ACTOR, "C");
        let mut terms = [
            Term {
                actor: &first,
                product: literal(&mut account, loc, "2")?,
            },
            Term {
                actor: &third,
                product: literal(&mut account, loc, "1")?,
            },
            Term {
                actor: &second,
                product: literal(&mut account, loc, "2")?,
            },
        ];
        let sum = stamp_sum(&mut account, &mut terms, loc)?;
        assert_eq!(sum.text(), "5");
        assert_eq!(terms.map(|term| term.actor), [&third, &first, &second]);
        Ok(())
    }

    /// Claim: An aggregate pays for the value behind its pointer and not for its texts again.
    /// Evidence: One row by the tariff. A free box or a second payment for the texts leaves every answer as it is
    /// (´tab:pnfirst:charges´).
    /// ´claim:pnwidth:evaluate-aggregate-payment´
    /// ´test:unit:evaluate-aggregate-payment´
    #[test]
    fn evaluate_aggregate_payment() -> Result<(), Fault> {
        use crate::epoch::fixtures::{key, ratio};
        let mut account = Account::new(Operation::Evaluate, limits());
        aggregate(&mut account, ratio("5/2", &key(Key::BOUNDARY, "0")))?;
        let spent = account.usage();
        assert_eq!((spent.storage, spent.work), (size_of::<Value>() as u64, 1));
        Ok(())
    }
}
