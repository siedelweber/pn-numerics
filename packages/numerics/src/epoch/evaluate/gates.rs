//! Displays, stamps and admission (´alg:pnfirst:gates´), (´alg:pnfirst:views´). Who counts where says (´tab:pnsecond:who´).

use crate::epoch::reason::Reason;
use std::cmp::Ordering;

use super::super::account::Account;
use super::super::arithmetic::producer::{self, Number};
use super::super::leaves::{at, place};
use super::super::ordering::sorted;
use super::super::values::Projection::Causes as Input;
use super::super::values::{
    Admission, Benchmarks, Comparison, Fault, FaultKind, Key, Ledger, Personal, Place, Quantity, Relation, Solution, Stamp,
    Support, Tested, Thresholds, Value, Verdict,
};
use super::door::sum_ends;
use super::refusal::{calculate, evidence, tell};
use super::standing::support;
use super::{CURRENT, FUNDS, Subject, current, literal, rows};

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

// A writer has a current act. Without history coverage has already proved this for every participant (´tab:pnsecond:who´).
fn silent(a: &mut Account, s: &Subject<'_>, actor: &Key) -> Result<bool, Fault> {
    Ok(!s.maps.history.rows().is_empty() && s.maps.writers.find(a, (actor, None))?.is_none())
}

// Room for the writers before anybody has counted them. They are at most the participants and at most the current acts.
fn writer_bound(s: &Subject<'_>, ledger: &Ledger) -> usize {
    ledger.authors.len().min(s.maps.acts.rows().len())
}

// Everybody's balance against the price, and the three benchmarks of each writer (´alg:pnfirst:views´).
pub(super) fn displays(
    a: &mut Account,
    s: &Subject<'_>,
    ledger: &Ledger,
    threshold: &Value,
) -> Result<(Vec<Personal>, Vec<Benchmarks>), Fault> {
    let mut balances = rows::<Personal>(a, ledger.authors.len())?;
    let mut benchmarks = rows::<Benchmarks>(a, writer_bound(s, ledger))?;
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
        if silent(a, s, actor)? {
            continue;
        }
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

// Lower equality settles the whole range. Upper equality still admits a failure below (´alg:pnwidth:write´).
fn standing_minimum(
    a: &mut Account,
    location: Place,
    actor: &Key,
    left: &Support,
    right: &Value,
) -> Result<(bool, Comparison), Fault> {
    let range = match left {
        Support::Exact(value) => return minimum(a, location, actor, value, right),
        Support::Range(range) => range,
    };
    let lower = producer::read(location, &range.lower, a)?;
    let limit = producer::read(location, &right.number, a)?;
    let pass = producer::order(location, &lower, &limit, a)?.is_ge();
    let verdict = if pass {
        Verdict::Pass
    } else {
        let upper = producer::read(location, &range.upper, a)?;
        if producer::order(location, &upper, &limit, a)?.is_lt() {
            Verdict::Fail
        } else {
            Verdict::Indecisive
        }
    };
    let test = Tested {
        subject: Some(a.keep(actor)?),
        left: a.keep(left)?,
        relation: Relation::GreaterEqual,
        right: Support::Exact(Box::new(a.copy(right)?)),
        verdict,
    };
    Ok((pass, Comparison::Tested(test)))
}

// Rung zero has no attempt and its fence is exactly zero, so there the certificate is 0 ≤ 1 (´alg:pnfirst:gates´). A selected
// strength needs its proof without new acts too, so only an epoch without participants has none (´alg:pnsecond:gates´).
fn certify(a: &mut Account, s: &Subject<'_>, solution: &Solution) -> Result<(bool, Comparison), Fault> {
    if s.maps.funding.rows().is_empty() {
        return Ok((true, Comparison::Empty(Reason::NO_ACTS)));
    }
    let loc = place(Input, CURRENT);
    let one = literal(a, loc, "1")?;
    let unit = current(a, s, &Quantity::Ratio, &one)?;
    for attempt in &solution.attempts {
        a.visit()?;
        if !a.same(&attempt.rung, &solution.rung)? {
            continue;
        }
        let left = match &attempt.support {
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
    Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))
}

// Sum, mean and headroom are current ratios without a person (´def:pnwidth:aggregates´).
fn aggregate(a: &mut Account, now: &Key, lower: Number, upper: Option<Number>) -> Result<Support, Fault> {
    support(a, now, &Quantity::Ratio, lower, upper)
}

fn stamps_for(a: &mut Account, s: &Subject<'_>, solution: &Solution) -> Result<Vec<Stamp>, Fault> {
    let loc = place(Input, CURRENT);
    let mut stamps = rows::<Stamp>(a, s.maps.acts.rows().len())?;
    let ordered = sorted(a, &solution.standing, |r| (&r.actor, None))?;
    for (_, act) in s.maps.acts.rows() {
        a.visit()?;
        let (_, person) = ordered
            .find(a, (&act.author, None))?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))?;
        stamps.push(Stamp {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            reduced: a.keep(&person.reduced)?,
        });
    }
    Ok(stamps)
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
    let mut thresholds = rows::<Thresholds>(a, ledger.authors.len())?;
    let mut safety = rows::<Personal>(a, writer_bound(s, ledger))?;
    let (mut passes, certificate) = certify(a, s, &solution)?;
    let stamps = stamps_for(a, s, &solution)?;
    // Both comparisons are shown for everybody, but only a writer has to pass the first one (´tab:pnsecond:who´).
    for (person, (i, _)) in solution.standing.iter().zip(s.maps.funding.rows()) {
        a.visit()?;
        let actor = &person.actor;
        let rate = &person.reduced;
        let field = at(place(Input, FUNDS), *i);
        let (safe, wall) = standing_minimum(a, field, actor, rate, &s.causes.present.wall)?;
        let (_, door) = standing_minimum(a, field, actor, rate, threshold)?;
        if !silent(a, s, actor)? {
            passes &= safe;
            safety.push(Personal {
                actor: a.keep(actor)?,
                comparison: a.keep(&wall)?,
            });
        }
        thresholds.push(Thresholds {
            actor: a.keep(actor)?,
            wall,
            door,
        });
    }
    let now = &s.causes.frame.current;
    let (stamp_sum, headroom, mean, door) = if stamps.is_empty() {
        let nil = literal(a, loc, "0")?;
        let zero = aggregate(a, now, nil, None)?;
        (a.keep(&zero)?, zero, None, Comparison::Empty(Reason::NO_ACTS))
    } else {
        // Both tables follow funding keys. Only the private sum forms weighted products (´alg:pnwidth:start´).
        let permit = producer::reserve_wide(a)?;
        let mut writers = rows::<_>(a, writer_bound(s, ledger))?;
        for (author, person) in ledger.authors.iter().zip(&solution.standing) {
            a.visit()?;
            if silent(a, s, &author.actor)? {
                continue;
            }
            writers.push((&author.actor, &person.reduced, &author.columns.new_count));
        }
        let (lower, upper) = sum_ends(a, &permit, &writers, &ledger.total.new_count)?;
        let upper = (!a.equal(lower.text().as_bytes(), upper.text().as_bytes())?).then_some(upper);
        let limit = Number::paid(&threshold.number.0, a)?;
        let target = producer::wide_product(loc, count, &limit, &permit, a)?;
        let difference = |x: &Number, a: &mut Account| producer::wide_difference(loc, x, &target, &permit, a);
        let free = difference(&lower, a)?;
        let spare = upper.as_ref().map(|x| difference(x, a)).transpose()?;
        let quotient = |x: &Number, a: &mut Account| producer::wide_quotient(loc, x, count, &permit, a);
        let low = quotient(&lower, a)?;
        let high = upper.as_ref().map(|x| quotient(x, a)).transpose()?;

        // Upper contact still leaves the inequality open (´alg:pnwidth:door-test´).
        let meets = |x: &Number, a: &mut Account| producer::wide_order(loc, x, &limit, &permit, a);
        let verdict = if meets(&low, a)? != Ordering::Less {
            Verdict::Pass
        } else if let Some(end) = &high
            && meets(end, a)? != Ordering::Less
        {
            Verdict::Indecisive
        } else {
            Verdict::Fail
        };
        passes &= matches!(verdict, Verdict::Pass);
        let mean = aggregate(a, now, low, high)?;
        let test = Comparison::Tested(Tested {
            subject: None,
            left: a.keep(&mean)?,
            relation: Relation::GreaterEqual,
            right: Support::Exact(Box::new(a.copy(threshold)?)),
            verdict,
        });
        (
            aggregate(a, now, lower, upper)?,
            aggregate(a, now, free, spare)?,
            Some(mean),
            test,
        )
    };
    Ok((
        Admission {
            solution,
            certificate,
            stamps,
            stamp_sum,
            mean,
            headroom,
            safety,
            door,
            thresholds,
        },
        passes,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::tests::limits;
    use super::super::{Operation, RangeSupport};
    use super::*;

    /// Claim: An aggregate pays for the value behind its pointer and not for its texts again.
    /// Evidence: Each box pays one row and two date texts. The digits of both ends are already paid
    /// (´tab:pnfirst:charges´).
    /// ´claim:pnwidth:evaluate-aggregate-payment´
    /// ´test:unit:evaluate-aggregate-payment´
    #[test]
    fn evaluate_aggregate_payment() -> Result<(), Fault> {
        use crate::epoch::fixtures::key;
        let mut account = Account::new(Operation::Evaluate, limits());
        let now = key(Key::BOUNDARY, "0");
        let value = Number::paid("5/2", &mut account)?;
        let before = account.usage();
        aggregate(&mut account, &now, value, None)?;
        let spent = account.usage();
        let charge = (spent.storage - before.storage, spent.work - before.work);
        assert_eq!(charge, (size_of::<Value>() as u64 + 2, 1));

        let lower = Number::paid("1/3", &mut account)?;
        let upper = Number::paid("2/3", &mut account)?;
        let before = account.usage();
        aggregate(&mut account, &now, lower, Some(upper))?;
        let spent = account.usage();
        let charge = (spent.storage - before.storage, spent.work - before.work);
        assert_eq!(charge, (size_of::<RangeSupport>() as u64 + 2, 1));
        Ok(())
    }
}
