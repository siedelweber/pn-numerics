//! The reservation and the last unit of work, each call by its own receipts (´verif:pnwidth:order´).
use super::super::account::{Phase, Receipt};
use super::*;
use Category::{Storage, Work};
use Operation::{Check, Evaluate};

const RESERVE: u64 = 1 << 24;
/// Ample for an epoch without width, and too little for one reservation (´alg:pnwidth:reserve´).
const SMALL: Limits = Usage {
    storage: RESERVE / 2,
    ..AMPLE
};

/// The limits of a row. A row that needs no reservation shows it by a small one.
pub(super) fn room(id: &str, op: Operation) -> Limits {
    match (id, op) {
        ("SilentRoot", _) | ("NoAttempt", Check) => SMALL,
        _ if write::terms(id).is_some() && !write::open(id) => SMALL,
        _ => AMPLE,
    }
}

/// Compares the whole answer of the row and returns what the call spent.
fn complete(id: &str, op: Operation, limits: Limits) -> Receipt {
    let (c, r) = inputs::input(id);
    let row = registrations::named(id);
    match op {
        Evaluate => {
            let reply = evaluate::run(&c, limits);
            registrations::caller(row, &c, &reply);
            reply.receipt
        }
        Check => {
            let reply = check::run(&c, &r, limits);
            registrations::replay_one(row, &c, &reply);
            reply.receipt
        }
    }
}

/// Stops a call at a limit. Check keeps the findings before `part` and shows there the comparisons that are paid.
fn stopped(id: &str, op: Operation, limits: Limits, part: Part, paid: &[Comparison]) -> (Receipt, Fault) {
    let (c, r) = inputs::input(id);
    let (receipt, fault) = match op {
        Evaluate => {
            let reply = evaluate::run(&c, limits);
            let Evaluation::Stopped(fault, diagnostics) = reply.result else {
                panic!("{id} pays with {limits:?}")
            };
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
            (reply.receipt, fault)
        }
        Check => {
            let reply = check::run(&c, &r, limits);
            let Conclusion::NotEstablished(fault) = reply.result.conclusion else {
                panic!("{id} pays with {limits:?}")
            };
            let mut known = replay::recovered(id).findings;
            known.retain(|finding| finding.part < part);
            let (last, before) = reply.result.findings.split_last().expect("the unpaid finding");
            registrations::compare_prefix(&c, before, &known);
            assert_eq!((reply.result.reached, last.part), (part, part));
            assert_eq!((last.state, last.reason), (FindingState::Unresolved, Some("limit")));
            assert_eq!((last.place, &fault.witness), (fault.place, &None));
            // The guide leaves open what a door shows that is not paid.
            if part != Part::Door {
                assert_eq!((&last.subject, &last.detail), (&None, &None));
                assert_eq!(last.evidence, paid);
            }
            (reply.receipt, fault)
        }
    };
    verdict::receipt(&c, &receipt, op);
    (receipt, fault)
}

/// The phase in which each call calculates.
fn phase(op: Operation) -> Phase {
    match op {
        Evaluate => Phase::Production,
        Check => Phase::Verification,
    }
}

/// What a stopped call has spent and what it asked for beyond that.
fn asked(receipt: &Receipt, fault: &Fault, category: Category, limits: Limits) -> (Usage, u64) {
    limits::exhausted(fault, receipt, category, limits);
    let FaultKind::ResourceExhausted(event) = fault.kind else {
        unreachable!("a limit, as compared above")
    };
    (receipt.usage, event.requested)
}

/// The same where the account itself refuses.
fn refused(id: &str, op: Operation, limits: Limits, category: Category, part: Part) -> (Usage, u64) {
    let paid = match part {
        Part::Delivery => replay::evidence(id),
        _ => vec![],
    };
    let (receipt, fault) = stopped(id, op, limits, part, &paid);
    let account = Place {
        projection: Projection::Epoch,
        field: "account",
        row: None,
    };
    assert_eq!((fault.place, fault.cause, fault.phase), (account, Cause::Limit, phase(op)));
    assert_eq!(fault.witness, None);
    asked(&receipt, &fault, category, limits)
}

fn reservation(op: Operation) {
    let short = |storage| refused("Straddle", op, Usage { storage, ..AMPLE }, Storage, Part::Attempts);
    let first = short(SMALL.storage);
    assert_eq!(first.1, RESERVE);
    let enough = first.0.storage + RESERVE;
    assert_eq!(short(enough - 1), first);
    let (spent, more) = short(enough);
    assert_eq!(spent.storage, enough);
    assert!((1..RESERVE).contains(&more), "a second reservation of {more}");
}

/// The same answer at its own spend, and one unit less stops the last payment behind every comparison.
fn last_unit(id: &str, op: Operation, whole: Usage) {
    let short = |work| Usage { work, ..AMPLE };
    assert_eq!(complete(id, op, short(whole.work)).usage, whole);
    let part = if id == "Straddle" { Part::Door } else { Part::Delivery };
    let limits = short(whole.work - 1);
    let (receipt, fault) = stopped(id, op, limits, part, &replay::evidence(id));
    let (spent, more) = asked(&receipt, &fault, Work, limits);
    assert_eq!(spent.work + more, whole.work);
}

/// With 30,000,000 units less than it needs, Lead stops inside its last gain (´verif:pnwidth:work´). Check shows just the
/// two failed tests before it.
fn inside_gain(op: Operation, whole: Usage) {
    let work = whole.work - 30_000_000;
    let limits = Usage { work, ..AMPLE };
    let (receipt, fault) = stopped("Lead", op, limits, Part::Delivery, &replay::evidence("Lead")[..2]);
    assert_eq!(fault.place, replay::place("Epoch.expression", None));
    assert_eq!((fault.predicate, fault.cause, fault.phase), ("limit", Cause::Nrz, phase(op)));
    assert_eq!(fault.spent, receipt.usage);
    let FaultKind::ResourceExhausted(event) = fault.kind else {
        panic!("{fault:?}")
    };
    assert_eq!((event.category, event.limit), (Work, work));
    assert!(receipt.usage.work <= work);
    assert!(event.requested == 0 || receipt.usage.work + event.requested > work);
}

/// Half of the spend in verification is missing. Evaluate gives no price that it has not certified.
fn inside_certificate(paid: &Receipt) {
    let work = paid.usage.work - paid.phases[2].work / 2;
    let limits = Usage { work, ..AMPLE };
    let (receipt, fault) = stopped("Lead", Evaluate, limits, Part::Delivery, &[]);
    assert_eq!(fault.phase, Phase::Verification);
    limits::exhausted(&fault, &receipt, Work, limits);
}

// In Evaluate the last two rows are the gain and its Barrier. Both endpoints are prepaid.
// Check retains its paid comparison when the Barrier copy fails (´alg:pnwidth:show´) (´tab:pnfirst:charges´).
fn undecided(op: Operation) {
    let id = "Open144";
    let whole = complete(id, op, AMPLE).usage;
    let short = |limits, category| refused(id, op, limits, category, Part::Delivery);
    let bytes = |storage| short(Usage { storage, ..AMPLE }, Storage);
    if op == Evaluate {
        let Comparison::Gain(test) = replay::contact(id, op) else {
            unreachable!()
        };
        let row = size_of::<GainComparison>() as u64;
        let keys = 6 * inputs::t().bytes.len();
        let texts = keys + test.wall.number.0.len() + test.right.number.0.len();
        let before = whole.storage - size_of::<Barrier>() as u64 - texts as u64 - row;
        let (spent, more) = bytes(before + row - 1);
        assert_eq!((spent.storage, more), (before, row));
    } else {
        let work = whole.work - 1;
        let (spent, more) = short(Usage { work, ..AMPLE }, Work);
        assert_eq!(spent.work + more, whole.work);
        let (spent, more) = bytes(whole.storage - 1);
        assert_eq!(spent.storage + more, whole.storage);
    }
}

/// Claim: Both calls reserve once, before the gain and its argument, and give no answer before its last unit is paid
/// (´verif:pnwidth:order´).
/// Evidence: Straddle, Lead and Q12 at their own spend and one unit short, each measured by one ample call. The same call
/// of Lead sets the limits inside its last gain (´verif:pnwidth:work´) and its certification, and shows one reservation.
/// `BigWall` has too little storage to try its wall.
/// ´test:unit:verdict-order´
#[test]
fn verdict_order() {
    let mut runs = Runs::default();
    for op in [Evaluate, Check] {
        runs.row(&format!("Reservation {op:?}"), || reservation(op));
        runs.row(&format!("BigWall {op:?}"), || {
            assert_eq!(refused("BigWall", op, SMALL, Storage, Part::Attempts).1, RESERVE);
        });
        runs.row(&format!("Open144 {op:?}"), || undecided(op));
        for id in ["Straddle", "Lead", "Q12"] {
            let mut paid = None;
            runs.row(&format!("{id} {op:?}"), || paid = Some(complete(id, op, AMPLE)));
            let Some(paid) = paid else { continue };
            runs.row(&format!("{id} last {op:?}"), || last_unit(id, op, paid.usage));
            if id != "Lead" {
                continue;
            }
            runs.row(&format!("Lead gain {op:?}"), || inside_gain(op, paid.usage));
            runs.row(&format!("Lead storage {op:?}"), || {
                let (before, more) = refused("Lead", op, SMALL, Storage, Part::Attempts);
                assert_eq!(more, RESERVE);
                assert!((before.storage + RESERVE..before.storage + 2 * RESERVE).contains(&paid.usage.storage));
            });
            if op == Evaluate {
                runs.row("Lead certification", || inside_certificate(&paid));
            }
        }
    }
    runs.finish();
}
