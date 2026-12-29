//! Evaluate through one hop: the entry, the assessment, the schedule and its delivery (´alg:pnfirst:finish´).
//! The subject is established in request.rs. The books stand in accounts.rs, the standings in standing.rs and the attempt
//! at a positive width in fence.rs. The gates stand in gates.rs, refusals and their evidence in refusal.rs. The choice of
//! the next wall stands in price.rs, and the entry does not call it yet.

mod accounts;
pub(super) mod fence;
mod gates;
pub(super) mod price;
mod refusal;
mod request;
pub(super) mod standing;

use std::cmp::Ordering;

use super::account::{Account, Limits, Phase, Reply};
use super::arithmetic::producer;
use super::leaves::{at, place};
use super::values::Projection::{Causes as Input, Epoch};
use super::values::{
    Admission, AfterSolvency, Aids, Assessment, Attempt, Barrier, Causes, Columns, Comparison, Evaluation, Fault, FaultKind,
    Fraction, Frame, Image, Key, Ledger, NextPolicy, Operand, Operation, Personal, Place, Quantity, RangeSupport, Record,
    Relation, Schedule, Shown, Solution, Support, Tested, Value, Verdict,
};
use gates::{at_most, displays, gates, minimum};
// Justified: the independent cases call this before delivery joins the entry.
#[allow(unused_imports)]
pub(super) use price::choose;
use refusal::{both, calculate, compared, evidence, show, unequal};
use request::{Subject, prepare};

pub(super) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = prepare(&mut account, causes).and_then(|subject| produced(&mut account, subject));
    account.reply(result.unwrap_or_else(|fault| Evaluation::Stopped(fault, Vec::new())))
}

fn literal(account: &mut Account, location: Place, text: &'static str) -> Result<producer::Number, Fault> {
    account.text(text.len())?;
    producer::read(location, &Fraction(text.into()), account)
}

fn current_zero(a: &mut Account, v: &Value) -> Result<Value, Fault> {
    zero(a, &v.quantity, &v.boundary, &v.vintage)
}

const CURRENT: &str = "Entering.current";
const FUNDS: &str = "Entering.F";

fn integer(a: &mut Account, loc: Place, count: usize) -> Result<producer::Number, Fault> {
    let n = u64::try_from(count).map_err(|_| a.fault(FaultKind::Unsupported, loc, "u64 overflow"))?;
    a.text(n.checked_ilog10().map_or(1, |x| x as usize + 1))?;
    producer::read(loc, &Fraction(n.to_string()), a)
}

fn count_value(a: &mut Account, frame: &Frame, count: usize) -> Result<Value, Fault> {
    let number = integer(a, place(Input, CURRENT), count)?;
    a.value(&Quantity::Count, &frame.current, &frame.current, number.into_fraction())
}

fn current(a: &mut Account, subject: &Subject<'_>, q: &Quantity, n: &producer::Number) -> Result<Value, Fault> {
    let date = &subject.causes.frame.current;
    a.text(n.text().len())?;
    a.value(q, date, date, Fraction(n.text().to_owned()))
}

fn zero(account: &mut Account, quantity: &Quantity, boundary: &Key, vintage: &Key) -> Result<Value, Fault> {
    let number = literal(account, place(Epoch, "Epoch.zero"), "0")?.into_fraction();
    account.value(quantity, boundary, vintage, number)
}

fn rows<T>(a: &mut Account, count: usize) -> Result<Vec<T>, Fault> {
    for _ in 0..count {
        a.row::<T>()?;
    }
    Ok(Vec::with_capacity(count))
}

// Capacity, policy and displays stand also without solvency (´alg:pnfirst:books´).
fn assess(a: &mut Account, s: &Subject<'_>) -> Result<(Assessment, bool), Fault> {
    let frame = &s.causes.frame;
    let present = &s.causes.present;
    a.row::<Assessment>()?;
    let accounts::Books {
        ledger,
        solvency,
        frozen,
    } = accounts::account(a, s)?;
    let k = &ledger.total.added;
    let loc = place(Input, "Present.K");
    let count = producer::read(loc, &k.number, a)?;
    let capacity_number = producer::read(loc, &present.capacity.number, a)?;
    let (room, capacity) = at_most(a, loc, (k, &count), (&present.capacity, &capacity_number))?;
    let slack = producer::difference(loc, &capacity_number, &count, a)?;
    let policy = producer::read(place(Input, "Present.d"), &present.policy.number, a)?;
    let (allowed, policy_test) = at_most(
        a,
        place(Input, "Present.d"),
        (&present.wall, &s.wall),
        (&present.policy, &policy),
    )?;
    // f = max(w,d), and the gate has just decided w ≤ d.
    let threshold = if allowed { &present.policy } else { &present.wall };
    let (balances, benchmarks) = displays(a, s, &ledger, threshold)?;
    let (after, pass) = if let Some(rows) = frozen {
        let solution = standing::solve(a, s, rows, &ledger)?;
        a.row::<Admission>()?;
        let (answer, pass) = gates(a, s, solution, threshold, &count, &ledger)?;
        (AfterSolvency::Judged(Box::new(answer)), pass)
    } else {
        (AfterSolvency::Inapplicable, false)
    };
    let assessment = Assessment {
        ledger,
        solvency,
        capacity,
        slack: a.value(&Quantity::Count, &frame.current, &frame.current, slack.into_fraction())?,
        policy: policy_test,
        balances,
        benchmarks,
        after,
    };
    Ok((assessment, room && allowed && pass))
}

fn produced(account: &mut Account, subject: Subject<'_>) -> Result<Evaluation, Fault> {
    account.phase(Phase::Production);
    let (assessment, gates_pass) = assess(account, &subject)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected(Box::new(assessment)));
    }
    // Only a positive width selects rung zero here, and no price follows from one yet (´tab:pnwidth:stops´).
    if let AfterSolvency::Judged(answer) = &assessment.after
        && account.equal(answer.solution.rung.number.0.as_bytes(), b"0")?
    {
        return Err(account.fault(FaultKind::Unsupported, place(Input, "Present.w"), "target"));
    }
    let causes = subject.causes;
    let schedule = schedule(account, subject)?;
    deliver(account, causes, assessment, schedule)
}

// Only after passing gates (´alg:pnfirst:hold´).
fn schedule(account: &mut Account, subject: Subject<'_>) -> Result<Schedule, Fault> {
    let causes = subject.causes;
    let w = subject.wall;
    let next_u = subject.next_u;
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let ratio = Quantity::Ratio;
    let fixed = literal(account, place(Input, "Controller.floor"), "3/37")?;
    let target_error = producer::difference(place(Input, "Present.w"), &fixed, &w, account)?;
    let deadband = producer::read(place(Input, "Controller.deadband"), &controller.deadband.number, account)?;
    let allowed = producer::product(place(Input, "Present.w"), &w, &deadband, account)?;
    let negative_allowed = producer::negate(place(Input, "Present.w"), &allowed, account)?;
    let above = producer::order(place(Input, "Present.w"), &target_error, &allowed, account)? == Ordering::Greater;
    if above || producer::order(place(Input, "Present.w"), &target_error, &negative_allowed, account)? == Ordering::Less {
        let fault = account.fault(FaultKind::Unsupported, place(Input, "Present.w"), "hold");
        let now = &frame.current;
        let delta = account.value(&ratio, now, now, target_error.into_fraction())?;
        let upper = account.value(&ratio, now, now, allowed.into_fraction())?;
        let lower = account.value(&ratio, now, now, negative_allowed.into_fraction())?;
        account.row::<Comparison>()?;
        account.row::<Comparison>()?;
        let (lo, hi) = if above {
            (Verdict::Pass, Verdict::Fail)
        } else {
            (Verdict::Fail, Verdict::Pass)
        };
        let tests = vec![evidence(account, &lower, &delta, lo)?, evidence(account, &delta, &upper, hi)?];
        return Err(show(account, fault, None, Shown::Compared(tests))?);
    }
    let next_policy = match &controller.next_policy {
        NextPolicy::Carry => {
            let copied = account.keep(&present.policy.number)?;
            account.value(&ratio, &frame.successor, &frame.current, copied)?
        }
        NextPolicy::Announced(value) => account.keep(value)?,
    };
    let next_price = producer::product(place(Input, "Controller.next-u"), &next_u, &w, account)?;
    let next_wall = account.value(&ratio, &frame.successor, &frame.current, w.into_fraction())?;
    let next_floor = literal(account, place(Input, "Controller.floor"), "3/37")?;
    account.row::<Schedule>()?;
    account.text(4)?;
    Ok(Schedule {
        boundary: account.keep(&frame.successor)?,
        numeraire: account.keep(&controller.next_numeraire)?,
        wall: account.keep(&next_wall)?,
        price: account.value(
            &subject.quantities.per_act,
            &frame.successor,
            &frame.successor,
            next_price.into_fraction(),
        )?,
        floor: account.value(&ratio, &frame.successor, &frame.current, next_floor.into_fraction())?,
        policy: next_policy,
        branch: Key {
            tag: Key::DECLARATION,
            bytes: b"hold".to_vec(),
        },
        ideal: account.keep(&next_wall)?,
    })
}

fn certify_hold(account: &mut Account, causes: &Causes, schedule: &Schedule) -> Result<bool, Fault> {
    let frame = &causes.frame;
    if !account.same(&schedule.boundary, &frame.successor)? {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "hold");
        let expected = Operand::Key(account.keep(&frame.successor)?);
        let actual = Operand::Key(account.keep(&schedule.boundary)?);
        return Err(both(account, fault, expected, actual)?);
    }
    if !account.same(&schedule.wall.number, &causes.present.wall.number)? {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "hold");
        let expected = Operand::Value(account.keep(&causes.present.wall)?);
        let actual = Operand::Value(account.keep(&schedule.wall)?);
        return Err(both(account, fault, expected, actual)?);
    }
    let wall = producer::read(place(Epoch, "Epoch.schedule.wall"), &schedule.wall.number, account)?;
    let floor = producer::read(place(Epoch, "Epoch.schedule.floor"), &schedule.floor.number, account)?;
    if producer::order(place(Epoch, "Epoch.schedule.floor"), &floor, &wall, account)? == Ordering::Greater {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.floor"), "floor");
        return Err(compared(
            account,
            fault,
            None,
            &schedule.floor,
            Relation::LessEqual,
            &schedule.wall,
        )?);
    }
    let numeraire = producer::read(place(Epoch, "Epoch.schedule.u"), &schedule.numeraire.number, account)?;
    let loc = place(Epoch, "Epoch.schedule.price");
    let expected = producer::product(loc, &numeraire, &wall, account)?;
    let value = account.value(
        &schedule.price.quantity,
        &schedule.boundary,
        &schedule.boundary,
        expected.into_fraction(),
    )?;
    if let Err(fault) = unequal(account, loc, "identity", &schedule.price, &value) {
        if fault.predicate != "identity" {
            return Err(fault);
        }
        // Only a mistake of this call fails here, so neither the kind nor the cause is that of an input.
        let own = account.fault(FaultKind::BackendFailure, loc, "identity");
        return Err(Fault {
            witness: fault.witness,
            ..own
        });
    }
    // A hold changes nothing, so the step is zero and neither cap can refuse it yet. The relative cap counts in walls.
    let zero = literal(account, place(Epoch, "Epoch.schedule.wall"), "0")?;
    let one = literal(account, place(Epoch, "Epoch.schedule.wall"), "1")?;
    for (field, cap, scale) in [
        ("Controller.absolute-cap", &causes.controller.absolute_cap, &one),
        ("Controller.relative-cap", &causes.controller.relative_cap, &wall),
    ] {
        let loc = place(Input, field);
        let share = producer::read(loc, &cap.number, account)?;
        let limit = producer::product(loc, &share, scale, account)?;
        if producer::order(loc, &zero, &limit, account)? == Ordering::Greater {
            let step = current_zero(account, cap)?;
            let bound = account.value(&cap.quantity, &cap.boundary, &cap.vintage, limit.into_fraction())?;
            let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.wall"), "cap");
            return Err(compared(account, fault, None, &step, Relation::LessEqual, &bound)?);
        }
    }
    let policy = producer::read(place(Epoch, "Epoch.schedule.policy"), &schedule.policy.number, account)?;
    Ok(producer::order(place(Epoch, "Epoch.schedule.policy"), &wall, &policy, account)? != Ordering::Greater)
}

// The finished schedule is tested again, then the record is copied or the barrier named (´alg:pnfirst:finish´).
fn deliver(account: &mut Account, causes: &Causes, assessment: Assessment, schedule: Schedule) -> Result<Evaluation, Fault> {
    let frame = &causes.frame;
    account.phase(Phase::Verification);
    let deliverable = certify_hold(account, causes, &schedule)?;
    if !deliverable {
        account.row::<Tested>()?;
        return Ok(Evaluation::Undelivered(
            Box::new(assessment),
            Barrier {
                predicate: "next policy",
                evidence: evidence(account, &schedule.wall, &schedule.policy, Verdict::Fail)?,
            },
        ));
    }
    account.phase(Phase::Production);
    let AfterSolvency::Judged(answer) = &assessment.after else {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "identity"));
    };
    account.row::<Record>()?;
    let record = Record {
        form: account.keep(&frame.form)?,
        math: account.keep(&frame.math)?,
        causes: account.keep(causes)?,
        attempts: account.keep(&answer.solution.attempts)?,
        image: Image::Unique,
        aids: Aids(None),
    };
    Ok(Evaluation::Delivered(
        Box::new(assessment),
        Box::new(schedule),
        Box::new(record),
    ))
}

#[cfg(test)]
mod tests;
