//! Evaluate through one hop: the entry, the assessment, the schedule and its delivery (´alg:pnfirst:finish´).
//! The subject is established in request.rs. The books stand in accounts.rs, the standings in standing.rs and the attempt
//! at a positive width in fence.rs. The gates stand in gates.rs, refusals and their evidence in refusal.rs. The branch
//! of the next price is proved in price.rs (´alg:pnwidth:probe´), and the nearest allowed price is found in grid.rs
//! (´alg:pnwidth:grid´). That file waits for the piece that uses it (´tab:pnwidth:controls´). Both ends of the stamp sum
//! in wide arithmetic stand in door.rs.

mod accounts;
pub(super) mod door;
pub(super) mod fence;
mod gates;
mod grid;
pub(super) mod price;
mod refusal;
mod request;
pub(super) mod standing;

use std::cmp::Ordering;

use super::account::{Account, Limits, Measure, Phase, Reply};
use super::arithmetic::producer;
use super::leaves::{at, place};
use super::values::Projection::{Causes as Input, Epoch};
use super::values::{
    Admission, AfterSolvency, Aids, Assessment, Attempt, Barrier, Causes, Choice, Columns, Comparison, Evaluation, Fault,
    FaultKind, Fraction, Frame, Ideal, Image, Key, Ledger, NextPolicy, Operand, Operation, Personal, Place, Quantity,
    RangeSupport, Record, Relation, Schedule, Shown, Solution, Support, Value, Verdict,
};
use gates::{at_most, displays, gates, minimum};
// Justified: only the cases call these until the schedule does, and then the allowance goes (´verif:pnwidth:grid´).
#[allow(unused_imports)]
pub(super) use grid::{halve, select};
pub(super) use price::choose;
use refusal::{both, calculate, compared, evidence, show, unequal};
use request::{Subject, prepare};

pub(super) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = prepare(&mut account, causes).and_then(|subject| produced(&mut account, &subject));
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

fn produced(account: &mut Account, subject: &Subject<'_>) -> Result<Evaluation, Fault> {
    account.phase(Phase::Production);
    let (assessment, gates_pass) = assess(account, subject)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected(Box::new(assessment)));
    }
    // W decides here, not the rung. At a positive W the fence has failed (´arg:pnwidth:upper´).
    let AfterSolvency::Judged(answer) = &assessment.after else {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "identity"));
    };
    let Support::Exact(width) = &answer.solution.width else {
        return Err(account.fault(FaultKind::BackendFailure, place(Input, "Present.w"), "identity"));
    };
    let choice = if account.equal(width.number.0.as_bytes(), b"0")? {
        price::choose_at_zero(account, &subject.wall, &subject.causes.present.wall)?
    } else {
        choose(account, &width.number, &subject.causes.present.wall)?
    };
    match choice {
        Choice::Undecided(test) => {
            account.row::<Barrier>()?;
            Ok(Evaluation::Undelivered(
                Box::new(assessment),
                Barrier {
                    predicate: "branch",
                    evidence: test,
                },
            ))
        }
        Choice::Inverse { .. } => Err(account.fault(FaultKind::Unsupported, place(Input, "Present.w"), "target")),
        Choice::Chosen { branch, ideal } => {
            let frame = &subject.causes.frame;
            let hold = account.equal(&branch.bytes, b"hold")?;
            let vintage = if hold { &frame.current } else { &frame.successor };
            let wall = account.value(&Quantity::Ratio, &frame.successor, vintage, ideal)?;
            let proof = Proof { branch, wall, hold };
            let schedule = schedule(account, subject, &proof)?;
            deliver(account, subject, assessment, schedule, &proof)
        }
    }
}

// Keep the choice apart from all fields of the assembled copy (´conv:pnwidth:schedule´).
struct Proof {
    branch: Key,
    wall: Value,
    hold: bool,
}

// The price is always new, even when the wall keeps its vintage (´alg:pnwidth:schedule´).
fn schedule(account: &mut Account, subject: &Subject<'_>, proof: &Proof) -> Result<Schedule, Fault> {
    let causes = subject.causes;
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let ratio = Quantity::Ratio;
    let next_policy = match &controller.next_policy {
        NextPolicy::Carry => {
            let copied = account.keep(&present.policy.number)?;
            account.value(&ratio, &frame.successor, &frame.current, copied)?
        }
        NextPolicy::Announced(value) => account.keep(value)?,
    };
    let loc = place(Input, "Controller.next-u");
    let wall = producer::read(loc, &proof.wall.number, account)?;
    let next_price = producer::product(loc, &subject.next_u, &wall, account)?;
    let floor = account.keep(&controller.floor.number)?;
    account.row::<Schedule>()?;
    Ok(Schedule {
        boundary: account.keep(&frame.successor)?,
        numeraire: account.keep(&controller.next_numeraire)?,
        wall: account.keep(&proof.wall)?,
        price: account.value(
            &subject.quantities.per_act,
            &frame.successor,
            &frame.successor,
            next_price.into_fraction(),
        )?,
        floor: account.value(&ratio, &frame.successor, &proof.wall.vintage, floor)?,
        policy: next_policy,
        branch: account.keep(&proof.branch)?,
        ideal: Ideal::Rational(account.keep(&proof.wall)?),
    })
}

// Stop at the first whole-field discrepancy (´conv:pnwidth:schedule´).
fn field<T: Measure + Clone>(
    a: &mut Account,
    expected: &T,
    actual: &T,
    operand: fn(T) -> Operand,
    reason: &'static str,
) -> Result<(), Fault> {
    if a.same(expected, actual)? {
        return Ok(());
    }
    let fault = a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), reason);
    let left = operand(a.keep(expected)?);
    let right = operand(a.keep(actual)?);
    Err(both(a, fault, left, right)?)
}

// Every field is compared whole, only the price without its number, which the product tests (´conv:pnwidth:schedule´).
fn certify(account: &mut Account, subject: &Subject<'_>, proof: &Proof, schedule: &Schedule) -> Result<bool, Fault> {
    let causes = subject.causes;
    let frame = &causes.frame;
    let next = &frame.successor;
    let controller = &causes.controller;
    let moved = if proof.hold { "hold" } else { "identity" };
    field(account, next, &schedule.boundary, Operand::Key, moved)?;
    field(account, &proof.branch, &schedule.branch, Operand::Key, "identity")?;
    let ideal = Ideal::Rational(account.keep(&proof.wall)?);
    field(account, &ideal, &schedule.ideal, Operand::Ideal, "identity")?;
    field(account, &proof.wall, &schedule.wall, Operand::Value, moved)?;
    field(
        account,
        &controller.next_numeraire,
        &schedule.numeraire,
        Operand::Value,
        "identity",
    )?;
    let fixed = account.keep(&controller.floor.number)?;
    let expected_floor = account.value(&Quantity::Ratio, next, &proof.wall.vintage, fixed)?;
    field(account, &expected_floor, &schedule.floor, Operand::Value, "identity")?;
    let carried;
    let (expected_policy, policy_place) = match &controller.next_policy {
        NextPolicy::Carry => {
            let d = account.keep(&causes.present.policy.number)?;
            carried = account.value(&Quantity::Ratio, next, &frame.current, d)?;
            (&carried, place(Input, "Present.d"))
        }
        NextPolicy::Announced(d) => (d, place(Input, "Controller.policy")),
    };
    field(account, expected_policy, &schedule.policy, Operand::Value, "identity")?;
    let amount = account.keep(&schedule.price.number)?;
    let tagged = account.value(&subject.quantities.per_act, next, next, amount)?;
    field(account, &tagged, &schedule.price, Operand::Value, "identity")?;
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
    let loc = place(Epoch, "Epoch.schedule.price");
    let numeraire = producer::read(loc, &schedule.numeraire.number, account)?;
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
    // The branch proves direction. Both caps constrain the magnitude from the old wall (´alg:pnwidth:certify´).
    let loc = place(Epoch, "Epoch.schedule.wall");
    let old = &subject.wall;
    let step = if producer::order(loc, &wall, old, account)?.is_lt() {
        producer::difference(loc, old, &wall, account)?
    } else {
        producer::difference(loc, &wall, old, account)?
    };
    let one = literal(account, loc, "1")?;
    for (cap, scale) in [(&controller.absolute_cap, &one), (&controller.relative_cap, old)] {
        let share = producer::read(loc, &cap.number, account)?;
        let limit = producer::product(loc, &share, scale, account)?;
        if producer::order(loc, &step, &limit, account)? == Ordering::Greater {
            let step = current(account, subject, &Quantity::Ratio, &step)?;
            let bound = account.value(&cap.quantity, &cap.boundary, &cap.vintage, limit.into_fraction())?;
            let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.wall"), "cap");
            return Err(compared(account, fault, None, &step, Relation::LessEqual, &bound)?);
        }
    }
    // The ideal wall and product have both been recovered exactly, in either metric (´alg:pnwidth:certify´).
    let loc = place(Input, "Controller.next-representation.limit");
    let zero = literal(account, loc, "0")?;
    let limit = producer::read(loc, &controller.next_representation.limit.number, account)?;
    if producer::order(loc, &zero, &limit, account)?.is_gt() {
        return Err(account.fault(FaultKind::BackendFailure, loc, "identity"));
    }
    let policy = producer::read(policy_place, &schedule.policy.number, account)?;
    Ok(producer::order(policy_place, &wall, &policy, account)?.is_le())
}

// The finished schedule is tested again, then the record is copied or the barrier named (´alg:pnfirst:finish´).
fn deliver(
    account: &mut Account,
    subject: &Subject<'_>,
    assessment: Assessment,
    schedule: Schedule,
    proof: &Proof,
) -> Result<Evaluation, Fault> {
    let causes = subject.causes;
    let frame = &causes.frame;
    account.phase(Phase::Verification);
    let deliverable = certify(account, subject, proof, &schedule)?;
    account.phase(Phase::Production);
    if !deliverable {
        account.row::<Barrier>()?;
        return Ok(Evaluation::Undelivered(
            Box::new(assessment),
            Barrier {
                predicate: "next policy",
                evidence: evidence(account, &schedule.wall, &schedule.policy, Verdict::Fail)?,
            },
        ));
    }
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
pub(super) mod tests;
