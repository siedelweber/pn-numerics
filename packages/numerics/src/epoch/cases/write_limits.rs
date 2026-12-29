//! The reservation and the last unit of work, each call by its own receipts (´verif:pnwidth:order´).
use super::super::account::Phase;
use super::*;
use Category::{Storage, Work};
use Operation::{Check, Evaluate};

const RESERVE: u64 = 1 << 24;
/// Ample for an epoch without width, and too little for one reservation (´alg:pnwidth:reserve´).
const SMALL: Limits = Usage {
    storage: RESERVE / 2,
    ..AMPLE
};

/// The limits of a row. Two rows need no reservation and show it by a small one.
pub(super) fn room(id: &str, op: Operation) -> Limits {
    match (id, op) {
        ("SilentRoot", _) | ("NoAttempt", Check) => SMALL,
        _ => AMPLE,
    }
}

/// Compares the whole answer of Straddle and returns what the call spent.
fn complete(op: Operation, limits: Limits) -> Usage {
    let (c, r) = inputs::input("Straddle");
    let row = registrations::named("Straddle");
    match op {
        Evaluate => {
            let reply = evaluate::run(&c, limits);
            registrations::caller(row, &c, &reply);
            reply.receipt.usage
        }
        Check => {
            let reply = check::run(&c, &r, limits);
            registrations::replay_one(row, &c, &reply);
            reply.receipt.usage
        }
    }
}

/// Stops a call at a limit and returns what it spent and what it asked for beyond that.
fn stopped(id: &str, op: Operation, limits: Limits, category: Category) -> (Usage, u64) {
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
            let part = if category == Storage { Part::Attempts } else { Part::Door };
            let mut known = replay::recovered(id).findings;
            known.retain(|finding| finding.part < part);
            let (last, before) = reply.result.findings.split_last().expect("the unpaid finding");
            registrations::compare_prefix(&c, before, &known);
            assert_eq!((reply.result.reached, last.part), (part, part));
            assert_eq!((last.state, last.reason), (FindingState::Unresolved, Some("limit")));
            assert_eq!((last.place, &fault.witness), (fault.place, &None));
            // The guide leaves open what a door shows that is not paid.
            if category == Storage {
                assert_eq!((&last.subject, &last.detail), (&None, &None));
                assert!(last.evidence.is_empty(), "{last:?}");
            }
            (reply.receipt, fault)
        }
    };
    verdict::receipt(&c, &receipt, op);
    limits::exhausted(&fault, &receipt, category, limits);
    if category == Storage {
        let account = Place {
            projection: Projection::Epoch,
            field: "account",
            row: None,
        };
        let phase = match op {
            Evaluate => Phase::Production,
            Check => Phase::Verification,
        };
        assert_eq!((fault.place, fault.cause, fault.phase), (account, Cause::Limit, phase));
        assert_eq!(fault.witness, None);
    }
    let FaultKind::ResourceExhausted(event) = fault.kind else {
        unreachable!("a limit, as compared above")
    };
    (receipt.usage, event.requested)
}

fn reservation(op: Operation) {
    let short = |storage| stopped("Straddle", op, Usage { storage, ..AMPLE }, Storage);
    let first = short(SMALL.storage);
    assert_eq!(first.1, RESERVE);
    let enough = first.0.storage + RESERVE;
    assert_eq!(short(enough - 1), first);
    let (spent, more) = short(enough);
    assert_eq!(spent.storage, enough);
    assert!((1..RESERVE).contains(&more), "a second reservation of {more}");
}

fn last_unit(op: Operation) {
    let whole = complete(op, AMPLE);
    let short = |work| Usage { work, ..AMPLE };
    assert_eq!(complete(op, short(whole.work)), whole);
    let (spent, more) = stopped("Straddle", op, short(whole.work - 1), Work);
    assert_eq!(spent.work + more, whole.work);
}

/// Claim: Both calls reserve once, before the gain and its argument, and give no answer before its last unit is paid
/// (´verif:pnwidth:order´).
/// Evidence: Straddle just below and just at its own bills, and `BigWall` with too little storage to try its wall.
/// ´test:unit:verdict-order´
#[test]
fn verdict_order() {
    let mut runs = Runs::default();
    for op in [Evaluate, Check] {
        runs.row(&format!("Reservation {op:?}"), || reservation(op));
        runs.row(&format!("LastUnit {op:?}"), || last_unit(op));
        runs.row(&format!("BigWall {op:?}"), || {
            assert_eq!(stopped("BigWall", op, SMALL, Storage).1, RESERVE);
        });
    }
    runs.finish();
}
