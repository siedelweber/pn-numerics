//! Evaluate through four hops: the entry, the assessment, the schedule and its delivery (´alg:pnfirst:finish´).
//! The subject is established in request.rs. The books stand in accounts.rs, the standings in standing.rs and the attempts
//! at a positive width in fence.rs. The gates stand in gates.rs, refusals and their evidence in refusal.rs. The branch
//! of the next price is proved in price.rs (´alg:pnwidth:probe´), and the nearest allowed price is found in grid.rs
//! (´alg:pnwidth:grid´). Both ends of the stamp sum in wide arithmetic stand in door.rs.
//! Both images in propose.rs take their scores from scores.rs (´alg:pnwidth:bases´) and move both masses
//! in hop.rs with rounding from digits.rs (´alg:pnwidth:rolling´). The first point of a Trial comes from the search in
//! hint.rs, on which nothing rests (´req:pninside:hint´). A Trial needs the residual bound in recover.rs.
//! A `ZeroAnchor` needs only the intersection with the hulls (´arg:pnwidth:constant-path´).

use crate::epoch::reason::Reason;
pub(super) mod accounts;
pub(super) mod digits;
pub(super) mod door;
pub(super) mod fence;
mod gates;
mod grid;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(super) mod hint;
pub(super) mod hop;
pub(super) mod price;
pub(super) mod propose;
mod recover;
mod refusal;
pub(super) mod request;
pub(super) mod scores;
pub(super) mod standing;

use std::cmp::Ordering;

use super::account::{Account, Limits, Measure, Phase, Reply};
use super::arithmetic::producer;
use super::grid::{Branch, Direction, Inverse, Search, Selection, Winner};
use super::leaves::{at, place};
use super::values::Projection::{Causes as Input, Epoch};
use super::values::{
    Admission, AfterSolvency, Aids, Assessment, Attempt, Barrier, Causes, Choice, Columns, Comparison, Evaluation, Fault,
    FaultKind, Fraction, Frame, Grid, Ideal, Image, InverseIdeal, Key, Ledger, NextPolicy, Operand, Operation, Personal, Place,
    Quantity, RangeSupport, Record, Relation, Schedule, Solution, Support, Value, Verdict,
};
use gates::{at_most, displays, gates, minimum};
// Justified: the independent halving control enters here (´verif:pnwidth:grid´).
#[allow(unused_imports)]
pub(super) use grid::halve;
pub(super) use grid::select;
// Justified: the independent price controls call this directly (´alg:pnwidth:probe´).
#[allow(unused_imports)]
#[cfg(test)]
pub(super) use price::choose;
pub(super) use recover::recover;
use refusal::{both, calculate, compared, evidence, unequal, weigh};
use request::{Subject, prepare};

pub(crate) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = prepare(&mut account, causes).and_then(|subject| produced(&mut account, &subject));
    let result = result.unwrap_or_else(|fault| Evaluation::Stopped {
        fault,
        findings: Vec::new(),
    });
    let origin = match &result {
        Evaluation::Stopped { fault, .. } => Some(fault.origin),
        _ => None,
    };
    account.finish(result, origin)
}

fn literal(account: &mut Account, location: Place, text: &'static str) -> Result<producer::Number, Fault> {
    account.text(text.len())?;
    producer::read(location, &Fraction(text.into()), account)
}

fn current_zero(a: &mut Account, v: &Value) -> Result<Value, Fault> {
    zero(a, &v.quantity, &v.boundary, &v.vintage)
}

const CURRENT: &str = "entering.current";
const FUNDS: &str = "entering.gross";

fn integer(a: &mut Account, loc: Place, count: usize) -> Result<producer::Number, Fault> {
    let n = u64::try_from(count).map_err(|_| a.fault(FaultKind::Unsupported, loc, Reason::U64_OVERFLOW))?;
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

// Capacity, policy and displays stand also without solvency (´alg:pnfirst:books´). The caller names the way to the
// standings, so that given ones meet the same gates (´verif:pnwidth:safety´).
fn assess(
    a: &mut Account,
    s: &Subject<'_>,
    solve: impl FnOnce(&mut Account, &Subject<'_>, accounts::Frozen, &Ledger) -> Result<Solution, Fault>,
) -> Result<(Assessment, bool), Fault> {
    let frame = &s.causes.frame;
    let present = &s.causes.present;
    a.row::<Assessment>()?;
    let accounts::Books {
        ledger,
        solvency,
        frozen,
    } = accounts::account(a, s)?;
    let k = &ledger.total.new_count;
    let loc = place(Input, "present.capacity");
    let count = producer::read(loc, &k.number, a)?;
    let capacity_number = producer::read(loc, &present.capacity.number, a)?;
    let (room, capacity) = at_most(a, loc, (k, &count), (&present.capacity, &capacity_number))?;
    let slack = producer::difference(loc, &capacity_number, &count, a)?;
    let policy = producer::read(place(Input, "present.policy"), &present.policy.number, a)?;
    let (allowed, policy_test) = at_most(
        a,
        place(Input, "present.policy"),
        (&present.wall, &s.wall),
        (&present.policy, &policy),
    )?;
    // f = max(w,d), and the gate has just decided w ≤ d.
    let threshold = if allowed { &present.policy } else { &present.wall };
    let (balances, benchmarks) = displays(a, s, &ledger, threshold)?;
    let (admission, pass) = if let Some(rows) = frozen {
        let solution = solve(a, s, rows, &ledger)?;
        a.row::<Admission>()?;
        let (answer, pass) = gates(a, s, solution, threshold, &count, &ledger)?;
        (AfterSolvency::Judged(Box::new(answer)), pass)
    } else {
        (AfterSolvency::Insolvent, false)
    };
    let assessment = Assessment {
        ledger,
        solvency,
        capacity,
        slack: a.value(&Quantity::Count, &frame.current, &frame.current, slack.into_fraction())?,
        policy: policy_test,
        balances,
        benchmarks,
        admission,
    };
    Ok((assessment, room && allowed && pass))
}

fn produced(account: &mut Account, subject: &Subject<'_>) -> Result<Evaluation, Fault> {
    account.phase(Phase::Production);
    let (assessment, gates_pass) = assess(account, subject, standing::solve)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected {
            assessment: Box::new(assessment),
        });
    }
    let AfterSolvency::Judged(answer) = &assessment.admission else {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), Reason::IDENTITY));
    };
    let Support::Exact(width) = &answer.solution.width else {
        return Err(account.fault(FaultKind::BackendFailure, place(Input, "present.wall"), Reason::IDENTITY));
    };
    let controller = &subject.causes.controller;
    let grid = controller.next_representation.delivery.grid();
    let choice = next_wall(account, subject, width, &answer.solution.rung.number, grid.is_none())?;
    let frame = &subject.causes.frame;
    let next = &frame.successor;
    let (proof, price) = match choice {
        Choice::Undecided(evidence) => {
            let reason = match &evidence {
                Comparison::Gain(gain) if gain.verdict == Verdict::Fail => Reason::NO_EXACT_PRICE,
                _ => Reason::BRANCH,
            };
            account.row::<Barrier>()?;
            return Ok(Evaluation::Undelivered {
                assessment: Box::new(assessment),
                barrier: Barrier { reason, evidence },
            });
        }
        Choice::Chosen { branch, ideal } => {
            let loc = place(Input, "present.wall");
            let number = producer::read(loc, &ideal, account)?;
            let side = producer::order(loc, &number, &subject.wall, account)?;
            let vintage = if side.is_eq() { &frame.current } else { next };
            let ideal = account.value(&Quantity::Ratio, next, vintage, ideal)?;
            let question = Branch::Rational { ideal: &ideal.number };
            let found = grid.map(|grid| winner(account, subject, grid, question)).transpose()?;
            let (wall, price) = match found {
                None => (account.keep(&ideal)?, None),
                Some(Search::Chosen(pair)) => {
                    // On a hold the old wall is the proof, so the product tests the selected price (´alg:pnwidth:certify´).
                    let wall = if side.is_eq() {
                        account.keep(&ideal)?
                    } else {
                        account.value(&Quantity::Ratio, next, next, pair.wall)?
                    };
                    (wall, Some(pair.price))
                }
                Some(Search::Ended(test)) => return refused_grid(account, assessment, test),
            };
            let ideal = Ideal::Rational(ideal);
            let proof = Proof {
                branch,
                ideal,
                wall,
                side,
            };
            (proof, price)
        }
        Choice::Inverse {
            branch,
            direction,
            target,
        } => {
            // Exact has ended at its last probe (´alg:pnwidth:show´).
            let Some(grid) = grid else {
                return Err(account.fault(FaultKind::BackendFailure, place(Input, "present.wall"), Reason::IDENTITY));
            };
            let question = Branch::Inverse(Inverse {
                direction,
                target: &target,
            });
            let pair = match winner(account, subject, grid, question)? {
                Search::Chosen(pair) => pair,
                Search::Ended(test) => return refused_grid(account, assessment, test),
            };
            let proof = Proof {
                branch,
                ideal: equation(account, subject.causes, target)?,
                wall: account.value(&Quantity::Ratio, next, next, pair.wall)?,
                side: match direction {
                    Direction::Up => Ordering::Greater,
                    Direction::Down => Ordering::Less,
                },
            };
            (proof, Some(pair.price))
        }
    };
    let schedule = schedule(account, subject, &proof, price)?;
    deliver(account, subject, assessment, schedule, &proof)
}

fn next_wall(account: &mut Account, subject: &Subject<'_>, width: &Value, rung: &Fraction, exact: bool) -> Result<Choice, Fault> {
    let present = &subject.causes.present;
    // W is asked before the rung, which is one at W=0 too, where T would divide by zero (´alg:pnwidth:controller´). At a
    // positive W the rung tells which side the fence has settled (´arg:pnwidth:upper´).
    if account.equal(width.number.0.as_bytes(), b"0")? {
        price::choose_at_zero(account, &subject.wall, &present.wall, &subject.steps)
    } else {
        let passed = account.equal(rung.0.as_bytes(), b"1")?;
        let direction = if passed { Direction::Down } else { Direction::Up };
        price::decide(
            account,
            subject.depth(),
            &width.number,
            &present.wall,
            exact,
            direction,
            &subject.steps,
        )
    }
}

// The search has paid for its comparison, so only the reason beside it is due (´conv:pnwidth:cuts´).
fn refused_grid(a: &mut Account, assessment: Assessment, evidence: Comparison) -> Result<Evaluation, Fault> {
    let reason = match &evidence {
        Comparison::Tested(_) => Reason::GRID,
        _ => Reason::SELECTION,
    };
    a.row::<Reason>()?;
    Ok(Evaluation::Undelivered {
        assessment: Box::new(assessment),
        barrier: Barrier { reason, evidence },
    })
}

fn winner(a: &mut Account, subject: &Subject<'_>, grid: &Grid, branch: Branch<'_>) -> Result<Search<Winner>, Fault> {
    let controller = &subject.causes.controller;
    let question = Selection {
        metric: &controller.next_representation.metric,
        origin: &grid.origin.number,
        quantum: &grid.quantum.number,
        numeraire: &controller.next_numeraire,
        wall: &subject.causes.present.wall,
        branch,
    };
    select(a, &question, &subject.steps)
}

// The ideal of an inverse is the equation that defines it (´alg:pnwidth:schedule´).
fn equation(a: &mut Account, causes: &Causes, target: Fraction) -> Result<Ideal, Fault> {
    let next = &causes.frame.successor;
    let profile = &causes.standing_rules;
    // Admission proves the single parameter e.
    let [bleed] = profile.parameters.as_slice() else {
        return Err(a.fault(
            FaultKind::BackendFailure,
            place(Input, "standing_rules.parameters"),
            Reason::IDENTITY,
        ));
    };
    a.row::<InverseIdeal>()?;
    Ok(Ideal::Inverse(Box::new(InverseIdeal {
        quantity: Quantity::Ratio,
        boundary: a.keep(next)?,
        vintage: a.keep(next)?,
        gain: a.keep(&profile.gain)?,
        bleed: a.keep(&bleed.value.number)?,
        target,
    })))
}

// Keep the choice apart from all fields of the assembled copy (´conv:pnwidth:schedule´).
struct Proof {
    branch: Key,
    ideal: Ideal,
    wall: Value,
    /// Where the ideal lies from the old wall, on it only on a hold.
    side: Ordering,
}

// The price is always new, even when the wall keeps its vintage (´alg:pnwidth:schedule´).
fn schedule(account: &mut Account, subject: &Subject<'_>, proof: &Proof, selected: Option<Fraction>) -> Result<Schedule, Fault> {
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
    let next_price = if let Some(price) = selected {
        price
    } else {
        let loc = place(Input, "controller.next_numeraire");
        let wall = producer::read(loc, &proof.wall.number, account)?;
        producer::product(loc, &subject.next_u, &wall, account)?.into_fraction()
    };
    let floor = account.keep(&controller.floor.number)?;
    account.row::<Schedule>()?;
    Ok(Schedule {
        boundary: account.keep(&frame.successor)?,
        numeraire: account.keep(&controller.next_numeraire)?,
        wall: account.keep(&proof.wall)?,
        price: account.value(&subject.quantities.per_act, &frame.successor, &frame.successor, next_price)?,
        floor: account.value(&ratio, &frame.successor, &proof.wall.vintage, floor)?,
        policy: next_policy,
        branch: account.keep(&proof.branch)?,
        ideal: account.keep(&proof.ideal)?,
    })
}

// Stop at the first whole-field discrepancy (´conv:pnwidth:schedule´).
fn field<T: Measure + Clone>(
    a: &mut Account,
    expected: &T,
    actual: &T,
    operand: fn(T) -> Operand,
    reason: Reason,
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
    let moved = if proof.side.is_eq() { Reason::HOLD } else { Reason::IDENTITY };
    field(account, next, &schedule.boundary, Operand::Key, moved)?;
    field(account, &proof.branch, &schedule.branch, Operand::Key, Reason::IDENTITY)?;
    field(account, &proof.ideal, &schedule.ideal, Operand::Ideal, Reason::IDENTITY)?;
    field(account, &proof.wall, &schedule.wall, Operand::Value, moved)?;
    field(
        account,
        &controller.next_numeraire,
        &schedule.numeraire,
        Operand::Value,
        Reason::IDENTITY,
    )?;
    let fixed = account.keep(&controller.floor.number)?;
    let expected_floor = account.value(&Quantity::Ratio, next, &proof.wall.vintage, fixed)?;
    field(account, &expected_floor, &schedule.floor, Operand::Value, Reason::IDENTITY)?;
    let carried;
    let (expected_policy, policy_place) = match &controller.next_policy {
        NextPolicy::Carry => {
            let d = account.keep(&causes.present.policy.number)?;
            carried = account.value(&Quantity::Ratio, next, &frame.current, d)?;
            (&carried, place(Input, "present.policy"))
        }
        NextPolicy::Announced(d) => (d, place(Input, "controller.next_policy")),
    };
    field(account, expected_policy, &schedule.policy, Operand::Value, Reason::IDENTITY)?;
    let amount = account.keep(&schedule.price.number)?;
    let tagged = account.value(&subject.quantities.per_act, next, next, amount)?;
    field(account, &tagged, &schedule.price, Operand::Value, Reason::IDENTITY)?;
    let wall = producer::read(place(Epoch, "Epoch.schedule.wall"), &schedule.wall.number, account)?;
    let floor = producer::read(place(Epoch, "Epoch.schedule.floor"), &schedule.floor.number, account)?;
    if producer::order(place(Epoch, "Epoch.schedule.floor"), &floor, &wall, account)? == Ordering::Greater {
        let fault = account.fault(
            FaultKind::BackendFailure,
            place(Epoch, "Epoch.schedule.floor"),
            Reason::IDENTITY,
        );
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
    if let Err(fault) = unequal(account, loc, Reason::IDENTITY, &schedule.price, &value) {
        if fault.reason != Reason::IDENTITY {
            return Err(fault);
        }
        // Only a mistake of this call fails here, so neither the kind nor the origin is that of an input.
        let own = account.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY);
        return Err(Fault {
            witness: fault.witness,
            ..own
        });
    }
    motion(account, subject, proof, &schedule.wall, &wall)?;
    // One quantum bounds the error even for an inverse (´arg:pnwidth:quantum´).
    let loc = place(Input, "controller.next_representation.limit");
    let rep = &controller.next_representation;
    let error = match rep.delivery.grid() {
        Some(grid) => producer::read(loc, &grid.quantum.number, account)?,
        None => literal(account, loc, "0")?,
    };
    let limit = producer::read(loc, &rep.limit.number, account)?;
    if producer::order(loc, &error, &limit, account)?.is_gt() {
        return Err(account.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
    }
    let policy = producer::read(policy_place, &schedule.policy.number, account)?;
    Ok(producer::order(policy_place, &wall, &policy, account)?.is_le())
}

// A selected wall may stay at the old one but never moves against the ideal. Both caps constrain the magnitude from the old
// wall (´alg:pnwidth:certify´).
fn motion(a: &mut Account, subject: &Subject<'_>, proof: &Proof, given: &Value, wall: &producer::Number) -> Result<(), Fault> {
    let loc = place(Epoch, "Epoch.schedule.wall");
    let (old, controller) = (&subject.wall, &subject.causes.controller);
    let side = producer::order(loc, wall, old, a)?;
    if side.is_ne() && side != proof.side {
        let required = if side.is_lt() {
            Relation::GreaterEqual
        } else {
            Relation::LessEqual
        };
        let fault = a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY);
        return Err(compared(a, fault, None, given, required, &subject.causes.present.wall)?);
    }
    let step = if side.is_lt() {
        producer::difference(loc, old, wall, a)?
    } else {
        producer::difference(loc, wall, old, a)?
    };
    let one = literal(a, loc, "1")?;
    for (cap, share, scale) in [
        (&controller.absolute_cap, &subject.steps.absolute, &one),
        (&controller.relative_cap, &subject.steps.relative, old),
    ] {
        let limit = producer::product(loc, share, scale, a)?;
        if producer::order(loc, &step, &limit, a)? == Ordering::Greater {
            let step = current(a, subject, &Quantity::Ratio, &step)?;
            let bound = a.value(&cap.quantity, &cap.boundary, &cap.vintage, limit.into_fraction())?;
            let fault = a.fault(FaultKind::BackendFailure, loc, Reason::CAP);
            return Err(compared(a, fault, None, &step, Relation::LessEqual, &bound)?);
        }
    }
    Ok(())
}

// The finished schedule is tested again, then the record is copied and compared, or the barrier named
// (´alg:pnfirst:finish´).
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
        return Ok(Evaluation::Undelivered {
            assessment: Box::new(assessment),
            barrier: Barrier {
                reason: Reason::NEXT_POLICY,
                evidence: evidence(account, &schedule.wall, &schedule.policy, Verdict::Fail)?,
            },
        });
    }
    let AfterSolvency::Judged(answer) = &assessment.admission else {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), Reason::IDENTITY));
    };
    account.row::<Record>()?;
    let record = Record {
        form: account.keep(&frame.form)?,
        math: account.keep(&frame.math)?,
        causes: crate::epoch::values::Claimed(account.keep(causes)?),
        attempts: account.keep(&answer.solution.attempts)?,
        image: account.keep(&answer.solution.image)?,
        aids: Aids(None),
    };
    account.phase(Phase::Verification);
    check_record(account, &answer.solution, &record)?;
    account.phase(Phase::Production);
    Ok(Evaluation::Delivered {
        assessment: Box::new(assessment),
        schedule: Box::new(schedule),
        record: Box::new(record),
    })
}

// The copies travel in the record, so they are compared with the proved originals (´alg:pnwidth:release´).
fn check_record(a: &mut Account, solution: &Solution, record: &Record) -> Result<(), Fault> {
    if !a.same(&solution.attempts, &record.attempts)? {
        return Err(a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.fence"), Reason::IDENTITY));
    }
    if !a.same(&solution.image, &record.image)? {
        return Err(a.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.trial"), Reason::IDENTITY));
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests;
