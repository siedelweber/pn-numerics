//! The reservations and the last payments, each call by its own receipts (´verif:pnwidth:order´),
//! (´verif:pnwidth:door-work´).
use super::super::account::{Phase, Receipt};
use super::*;
use crate::epoch::reason::Reason;
use Category::{Read, Storage, Work};
use Operation::{Check, Evaluate};
use fence::ACCOUNT;

const RESERVE: u64 = 1 << 24;
/// Ample for an epoch without width, and too little for one reservation (´alg:pnwidth:reserve´).
pub(super) const SMALL: Limits = Limits {
    storage: RESERVE / 2,
    ..AMPLE
};

/// The limits of a row. A row that needs no reservation shows it by a small one.
pub(super) fn room(id: &str, op: Operation) -> Limits {
    match (id, op) {
        // Nobody reaches the door of an insolvent epoch, and its reservation would not fit (´alg:pnwidth:start´).
        ("N1", _) => Limits {
            storage: wide::RESERVE,
            ..AMPLE
        },
        ("NoAttempt", Check) => SMALL,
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

/// Stops a call at a limit. The findings are those of Check, and Evaluate has none.
fn halted(id: &str, op: Operation, limits: Limits) -> (Receipt, Fault, Vec<Finding>) {
    let (c, r) = inputs::input(id);
    let (receipt, fault, findings) = match op {
        Evaluate => {
            let reply = evaluate::run(&c, limits);
            let Evaluation::Stopped {
                fault,
                findings: diagnostics,
            } = reply.result
            else {
                panic!("{id} pays with {limits:?}")
            };
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
            (reply.receipt, fault, diagnostics)
        }
        Check => {
            let reply = check::run(&c, &r, limits);
            let Conclusion::NotEstablished { fault } = reply.result.conclusion else {
                panic!("{id} pays with {limits:?}")
            };
            let findings = reply.result.findings;
            assert_eq!(findings.last().map(|last| last.part), Some(reply.result.reached));
            (reply.receipt, fault, findings)
        }
    };
    verdict::receipt(&c, &receipt, op);
    (receipt, fault, findings)
}

/// The same with all that Check says. It keeps the findings before `part` and shows there the comparisons that are paid.
fn stopped(id: &str, op: Operation, limits: Limits, part: Part, paid: &[Comparison]) -> (Receipt, Fault) {
    let (receipt, fault, findings) = halted(id, op, limits);
    if op == Check {
        // Before the image is proved nobody has a range of their own.
        let ranged: &[Finding] = if part > Part::Equilibrium { &findings } else { &[] };
        let mut known = replay::beside(id, ranged).findings;
        known.retain(|finding| finding.part < part);
        let (last, before) = findings.split_last().expect("the unpaid finding");
        registrations::compare_prefix(&inputs::input(id).0, before, &known);
        assert_eq!((last.part, &last.subject, &last.detail), (part, &None, &None));
        assert_eq!(
            (last.state, last.reason.map(Reason::code)),
            (FindingState::Unresolved, Some("limit"))
        );
        assert_eq!((last.place, &fault.witness), (fault.place, &None));
        // An open door may leave out the comparison that it has paid (´alg:pnwidth:door-stop´).
        if part != Part::Door || !last.evidence.is_empty() {
            assert_eq!(last.evidence, paid);
        }
    }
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
    assert_eq!((fault.place, fault.origin, fault.phase), (ACCOUNT, Origin::Limit, phase(op)));
    assert_eq!(fault.witness, None);
    asked(&receipt, &fault, category, limits)
}

/// One byte too few refuse the whole amount, and behind it comes a smaller payment. Returns the spend before it.
fn reservation(id: &str, op: Operation, amount: u64, part: Part) -> Usage {
    let short = |storage| refused(id, op, Limits { storage, ..AMPLE }, Storage, part);
    let first = short(amount);
    assert_eq!(first.1, amount);
    let enough = first.0.storage + amount;
    assert_eq!(short(enough - 1), first);
    let (spent, more) = short(enough);
    assert_eq!(spent.storage, enough);
    assert!((1..amount).contains(&more), "a second reservation of {more}");
    first.0
}

/// The door reserves once in S9, even for a second start, and before its first product. Each run gives up the last unit of
/// work that the one before has paid, back to the last loan before the reservation.
fn before_products(op: Operation) {
    let paid = reservation("S9", op, wide::RESERVE, Part::Door);
    let enough = paid.storage + wide::RESERVE;
    let whole = complete("S9", op, AMPLE).usage.storage;
    assert!((enough..enough + wide::RESERVE).contains(&whole), "{whole} in all");
    let mut work = paid.work;
    let place = loop {
        let limits = Limits {
            storage: wide::RESERVE,
            work: work - 1,
            ..AMPLE
        };
        let (receipt, fault, _) = halted("S9", op, limits);
        let (spent, more) = asked(&receipt, &fault, Work, limits);
        assert_eq!((spent.work + more, fault.phase), (work, phase(op)));
        if fault.origin == Origin::Backend {
            break fault.place;
        }
        assert_eq!(fault.place, ACCOUNT);
        work = spent.work;
    };
    match op {
        Evaluate => assert_ne!(place, wide::CURRENT),
        Check => assert_eq!(place, replay::place("present.wall", None)),
    }
}

/// The last two loans of Check in S13, the product kf and the comparison with it (´alg:pnwidth:door-stop´). Only the policy
/// is long there and nothing starts again, so a whole epoch costs little.
fn last_loans(whole: Usage) {
    let bytes = |storage| refused("S13", Check, Limits { storage, ..AMPLE }, Storage, Part::Door);
    let loan = |work, place| {
        let limits = Limits { work, ..AMPLE };
        let (receipt, fault) = stopped("S13", Check, limits, Part::Door, &[]);
        let (spent, more) = asked(&receipt, &fault, Work, limits);
        assert_eq!(spent.work + more, work + 1);
        assert_eq!(
            (fault.place, fault.origin, fault.phase),
            (place, Origin::Backend, phase(Check))
        );
    };
    // The row of the comparison is paid last. Its two operands cost one unit of work each after the loan.
    let (spent, more) = bytes(whole.storage - 1);
    assert_eq!(spent.storage + more, whole.storage);
    loan(spent.work - 3, replay::place("present.policy", None));
    // Before these three rows with four dates comes the text of kf, and right before that the loan of the product.
    let rows = 2 * size_of::<Value>() + size_of::<Comparison>() + 4 * inputs::t().bytes.len();
    let text = amounts::numbers("S13").door[3].len() as u64;
    let (spent, more) = bytes(whole.storage - rows as u64 - 1);
    assert_eq!((spent.storage + more, more), (whole.storage - rows as u64, text));
    loan(spent.work - 1, wide::CURRENT);
}

/// The same answer at its own spend, and one unit less stops the last payment behind every comparison.
fn last_unit(id: &str, op: Operation, whole: Usage) {
    let short = |work| Limits { work, ..AMPLE };
    assert_eq!(complete(id, op, short(whole.work)).usage, whole);
    let last = replay::recovered(id).findings.pop().expect("a finding");
    let limits = short(whole.work - 1);
    let (receipt, fault) = stopped(id, op, limits, last.part, &last.evidence);
    let (spent, more) = asked(&receipt, &fault, Work, limits);
    assert_eq!(spent.work + more, whole.work);
}

/// With 30,000,000 units less than it needs, a row stops inside its last gain (´verif:pnwidth:work´). Check shows just the
/// first tests of the branch, and nothing of a search that has not ended (´alg:pnwidth:show´).
fn inside_gain(id: &str, tests: usize, op: Operation, whole: Usage) {
    let work = whole.work - 30_000_000;
    let limits = Limits { work, ..AMPLE };
    let (receipt, fault) = stopped(id, op, limits, Part::Delivery, &replay::evidence(id)[..tests]);
    assert_eq!(fault.place, replay::place("Epoch.expression", None));
    assert_eq!(
        (fault.reason.code(), fault.origin, fault.phase),
        ("limit", Origin::Backend, phase(op))
    );
    assert_eq!(fault.spent, receipt.usage);
    let FaultKind::ResourceExhausted(event) = fault.kind else {
        panic!("{fault:?}")
    };
    assert_eq!((event.category, event.limit), (Work, work));
    assert!(receipt.usage.work <= work);
    assert!(event.requested == 0 || receipt.usage.work + event.requested > work);
}

/// Cut the work budget inside verification (´verif:pnwidth:order´).
fn inside_certificate(paid: &Receipt) {
    let work = paid.usage.work - paid.phases[2].work / 32;
    let limits = Limits { work, ..AMPLE };
    let (receipt, fault) = stopped("Lead", Evaluate, limits, Part::Delivery, &[]);
    assert_eq!(fault.phase, Phase::Verification);
    limits::exhausted(&fault, &receipt, Work, limits);
}

/// The same answer at exactly its own spend in all three categories, and none at one unit less in any of them.
fn exact_spend(id: &str, op: Operation) {
    let whole = complete(id, op, AMPLE).usage;
    assert_eq!(complete(id, op, whole.into()).usage, whole);
    last_unit(id, op, whole);
    let limits = Limits {
        storage: whole.storage - 1,
        ..AMPLE
    };
    let (receipt, fault, _) = halted(id, op, limits);
    let (spent, more) = asked(&receipt, &fault, Storage, limits);
    assert_eq!(spent.storage + more, whole.storage);
    // The import reads the last byte, so nothing is established by then.
    let limits = Limits {
        read: whole.read - 1,
        ..AMPLE
    };
    let (c, r) = inputs::input(id);
    let (receipt, fault) = limits::interrupt(&c, &r, op, limits, Read);
    let (spent, more) = asked(&receipt, &fault, Read, limits);
    assert_eq!(spent.read + more, whole.read);
}

/// Evaluate pays for the mean once more when the comparison of the door copies it. One byte below that payment refuses the
/// box of the copy. Behind it come the texts of the copy, the threshold, the sum, the headroom and the keys of the slack.
fn copied_mean(whole: Usage) {
    let data = amounts::numbers("S13");
    let keys = 5 * 2 * inputs::t().bytes.len();
    let behind = 3 * size_of::<Value>() + keys + data.policy.len() + data.door[1].len();
    let paid = whole.storage - behind as u64;
    let storage = paid - 1;
    let (spent, more) = refused("S13", Evaluate, Limits { storage, ..AMPLE }, Storage, Part::Door);
    assert_eq!((spent.storage + more, more), (paid, size_of::<Value>() as u64));
}

// In Evaluate the last two rows are the gain and its Barrier. Both endpoints are prepaid.
// Check retains its paid comparison when the Barrier copy fails (´alg:pnwidth:show´) (´tab:pnfirst:charges´).
fn undecided(op: Operation) {
    let id = "Open144";
    let whole = complete(id, op, AMPLE).usage;
    let short = |limits, category| refused(id, op, limits, category, Part::Delivery);
    let bytes = |storage| short(Limits { storage, ..AMPLE }, Storage);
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
        let (spent, more) = short(Limits { work, ..AMPLE }, Work);
        assert_eq!(spent.work + more, whole.work);
        let (spent, more) = bytes(whole.storage - 1);
        assert_eq!(spent.storage + more, whole.storage);
    }
}

/// Claim: Both calls reserve once, before the gain and its argument, and give no answer before its last unit is paid
/// (´verif:pnwidth:order´).
/// Evidence: Straddle, Lead and Q12 at their own spend and one unit short, each measured by one ample call. The same call
/// of Lead sets the limits inside its last gain (´verif:pnwidth:work´) and its certification, and shows one reservation of
/// the gain and another one of the door (´alg:pnwidth:start´).
/// `BigWall` has too little storage to try its wall.
/// ´test:unit:verdict-order´
#[test]
fn verdict_order() {
    let mut runs = Runs::default();
    for op in [Evaluate, Check] {
        runs.row(&format!("Reservation {op:?}"), || {
            reservation("Straddle", op, RESERVE, Part::Attempts);
        });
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
            runs.row(&format!("Lead gain {op:?}"), || inside_gain("Lead", 2, op, paid.usage));
            runs.row(&format!("Lead storage {op:?}"), || {
                let (before, more) = refused("Lead", op, SMALL, Storage, Part::Attempts);
                assert_eq!(more, RESERVE);
                let enough = before.storage + RESERVE;
                assert!((enough..enough + RESERVE).contains(&paid.usage.storage));
                let storage = enough + wide::RESERVE - 1;
                let (spent, more) = refused("Lead", op, Limits { storage, ..AMPLE }, Storage, Part::Door);
                assert!(spent.storage >= enough);
                assert_eq!(more, wide::RESERVE);
            });
            if op == Evaluate {
                runs.row("Lead certification", || inside_certificate(&paid));
            }
        }
    }
    runs.finish();
}

/// Claim: Each call reserves once for a door with acts and before any product, pays its last unit before it answers, and
/// shows no comparison that is not paid. Check changes the place of a stop exactly at its last comparison.
/// Evidence: S9 starts again, and S13 fails with a long threshold. The empty epoch has no room for a reservation
/// (´verif:pnwidth:door-work´).
/// ´test:unit:door-debits´
#[test]
fn door_debits() {
    let mut runs = Runs::default();
    for op in [Evaluate, Check] {
        runs.row(&format!("S9 {op:?}"), || before_products(op));
        runs.row(&format!("S13 {op:?}"), || {
            let whole = complete("S13", op, AMPLE).usage;
            last_unit("S13", op, whole);
            match op {
                Evaluate => copied_mean(whole),
                Check => last_loans(whole),
            }
        });
    }
    let c = base();
    let limits = Limits {
        storage: wide::RESERVE,
        ..AMPLE
    };
    runs.row("Empty Evaluate", || verify_eval(&c, delivered(), &evaluate::run(&c, limits)));
    runs.row("Empty Check", || {
        let r = record(&c);
        verify_check(&c, &r, delivered(), &check::run(&c, &r, limits));
    });
    runs.finish();
}

/// Claim: Every split of a search uses the one reservation of the branch, and a grid gives no price before its last payment
/// (´alg:pnwidth:show´), (´verif:pnwidth:order´).
/// Evidence: `UpToGrid` at ample limits and again inside its last gain, which belongs to a split. `WallFloor` has no gain
/// and recovers its price, so it can run at its own spend often.
/// ´test:unit:grid-debits´
#[test]
fn grid_debits() {
    let mut runs = Runs::default();
    for op in [Evaluate, Check] {
        runs.row(&format!("UpToGrid {op:?}"), || {
            let whole = complete("UpToGrid", op, AMPLE).usage;
            assert!((RESERVE..2 * RESERVE).contains(&whole.storage));
            inside_gain("UpToGrid", 3, op, whole);
        });
        runs.row(&format!("WallFloor {op:?}"), || exact_spend("WallFloor", op));
    }
    runs.finish();
}

/// Claim: A limit inside the image cannot refute a claim or start a weaker trial (´verif:pniface:envelope-replay´).
/// Evidence: Two true images leave the door open, two lies fail separately, and zero strength would also pass the last row.
/// ´test:unit:image-limits´
#[test]
fn image_limits() {
    let mut runs = Runs::default();
    for id in ["AlmostThere", "ExchangedRanges", "FalseClaimForA", "DoorPasses"] {
        runs.row(id, || {
            let op = if id == "DoorPasses" { Evaluate } else { Check };
            let whole = complete(id, op, AMPLE).usage;
            let limit = |work| Limits { work, ..AMPLE };
            assert_eq!(complete(id, op, limit(whole.work)).usage, whole);
            let short = limit(whole.work - 1);
            let (receipt, fault, findings) = halted(id, op, short);
            let (spent, more) = asked(&receipt, &fault, Work, short);
            assert_eq!(spent.work + more, whole.work);
            if op == Check {
                let last = findings.last().unwrap();
                assert_eq!(
                    (last.state, last.reason.map(Reason::code)),
                    (FindingState::Unresolved, Some("limit"))
                );
                assert!(findings.iter().all(|f| f.state != FindingState::Contradicted));
            }
            // The claim for A falls with the hulls, before any image is calculated.
            if id == "FalseClaimForA" {
                return;
            }
            // One activation for B costs Check about 120 million units, and only small steps follow it. Evaluate pays about as
            // much for the gain before its image as for the one behind it, so that half of its work ends inside the image.
            let work = if op == Check {
                whole.work - 30_000_000
            } else {
                whole.work / 2
            };
            let limits = limit(work);
            let (receipt, fault, findings) = halted(id, op, limits);
            limits::exhausted(&fault, &receipt, Work, limits);
            // At strength zero nobody asks for an activation, so that a call which goes on to it cannot stop at this place.
            assert_eq!(fault.place, replay::place("Epoch.expression", None));
            if op == Check {
                let (last, before) = findings.split_last().unwrap();
                assert_eq!((last.part, &last.subject, &last.detail), (Part::Equilibrium, &None, &None));
                assert_eq!(
                    (last.state, last.reason.map(Reason::code)),
                    (FindingState::Unresolved, Some("limit"))
                );
                assert_eq!(last.evidence, []);
                // Nothing before the stop judges an image, for or against.
                registrations::compare_prefix(&inputs::input(id).0, before, &replay::before_stop(id));
            }
        });
    }
    runs.finish();
}
