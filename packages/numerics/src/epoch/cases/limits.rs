//! Operations with fresh accounts (´alg:pnfirst:account´).
use super::super::account::{Account, Phase, Receipt};
use super::*;
use Category::{Read, Storage, Work};
use priority::{BARRIER, announcement};

fn usage(read: u64, storage: u64, work: u64) -> Usage {
    Usage { read, storage, work }
}

pub(super) fn exhausted(f: &Fault, r: &Receipt, category: Category, limits: Limits) {
    let FaultKind::ResourceExhausted(event) = f.kind else {
        panic!("{f:?}")
    };
    match f.origin {
        Origin::Limit => assert_eq!(f.reason.code(), "limit"),
        Origin::Backend => {
            assert_eq!(category, Work);
            assert_eq!(f.reason.code(), "limit");
        }
        Origin::Input => panic!("limit attributed to input"),
    }

    assert_eq!(f.spent, r.usage);
    assert_eq!(r.origin, Some(f.origin));
    assert_eq!(f.phase, r.phase);
    assert_eq!(f.operation, r.operation);
    let [one, two, three] = r.phases;
    assert_eq!(
        r.usage,
        usage(
            one.read + two.read + three.read,
            one.storage + two.storage + three.storage,
            one.work + two.work + three.work
        )
    );
    assert!(r.fresh);
    assert_eq!(f.child_work, r.child_work);
    assert_eq!(event.category, category);
    let u = f.spent;
    assert!(u.read <= limits.read && u.storage <= limits.storage && u.work <= limits.work);
    let (prior, limit) = match category {
        Read => (u.read, limits.read),
        Storage => (u.storage, limits.storage),
        Work => (u.work, limits.work),
    };
    assert_eq!(event.limit, limit);
    assert!(event.requested > limit - prior);
}

fn stop(c: &Causes, op: Operation, limits: Limits, category: Category) -> (Receipt, Fault) {
    interrupt(c, &record(c), op, limits, category)
}

pub(super) fn interrupt(c: &Causes, r: &Record, op: Operation, limits: Limits, category: Category) -> (Receipt, Fault) {
    match op {
        Operation::Evaluate => {
            let a = evaluate::run(c, limits);
            let Evaluation::Stopped { fault: f, findings } = a.result else {
                panic!("expected stop")
            };
            assert!(findings.is_empty(), "a limit cannot prove a diagnostic: {findings:?}");
            (a.receipt, f)
        }
        Operation::Check => {
            let a = check::run(c, r, limits);
            let Conclusion::NotEstablished { fault: f } = a.result.conclusion else {
                panic!("expected unresolved")
            };
            if limits.storage < 131_072 || limits.work == 0 {
                assert_eq!(a.result.reached, Part::Opening);
                assert_eq!(a.result.findings, Vec::<Finding>::new());
            } else {
                let last = a.result.findings.last().unwrap();
                assert_eq!(last.part, a.result.reached);
                assert_eq!(last.state, FindingState::Unresolved);
                assert_eq!(last.place, f.place);
            }
            assert!(
                a.result
                    .findings
                    .iter()
                    .all(|finding| finding.part != Part::Opening && finding.part <= a.result.reached)
            );
            assert_eq!(a.receipt.phases[1], Usage::default());
            if category == Read {
                // After a successful opening, import stops belong to Association (´alg:pnfirst:finish´).
                assert_eq!(a.result.reached, Part::Association);
            }
            (a.receipt, f)
        }
    }
}

/// Claim: Opening is atomic and precedes edition checks.
/// Evidence: The first import needs another debit after the exact opening. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-opening´
/// ´test:unit:cases-opening´
#[test]
fn cases_opening() {
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        for (id, limits, category, inc) in [
            ("L1", usage(0, 0, 0).into(), Storage, 131_072),
            ("L2", usage(0, 131_071, 1).into(), Storage, 131_072),
            ("L3", usage(0, 131_072, 0).into(), Work, 1),
            ("L4", usage(0, 131_072, 1).into(), Read, 0),
            ("Q13", usage(0, 0, 0).into(), Storage, 131_072),
        ] {
            runs.row(&format!("{id} {op:?}"), || {
                let c = if id == "Q13" { priority::combined(1) } else { base() };
                let (r, f) = stop(&c, op, limits, category);
                exhausted(&f, &r, category, limits);
                assert_eq!(r.phase, Phase::Preparation);
                assert!(r.subject.is_none());
                assert_eq!(r.package, env!("CARGO_PKG_VERSION"));
                assert_eq!(r.tariff, "first-epoch/tariff-1");
                assert_eq!(r.implementation, option_env!("PN_NUMERICS_REVISION"));
                assert_eq!(r.toolchain, option_env!("PN_NUMERICS_TOOLCHAIN"));
                if id == "L4" {
                    assert_eq!(r.usage, usage(0, 131_072, 1));
                } else {
                    assert_eq!(r.usage, Usage::default());

                    assert!(matches!(f.kind,FaultKind::ResourceExhausted(event) if event.requested==inc));
                }
            });
        }
    }
    runs.finish();
}

fn complete(op: Operation, c: &Causes, r: &Record, limits: Limits, want: Expect) -> Receipt {
    observe(op, c, r, limits, want, &mut None)
}

// Save the measurement before testing the answer. A wrong witness must not suppress the limit trials.
fn observe(op: Operation, c: &Causes, r: &Record, limits: Limits, want: Expect, measured: &mut Option<Usage>) -> Receipt {
    match op {
        Operation::Evaluate => {
            let reply = evaluate::run(c, limits);
            *measured = Some(reply.receipt.usage);
            verify_eval(c, want, &reply);
            reply.receipt
        }
        Operation::Check => {
            let reply = check::run(c, r, limits);
            *measured = Some(reply.receipt.usage);
            verify_check(c, r, want, &reply);
            reply.receipt
        }
    }
}

// Whole-call work is measured. An extra fixed visit in every replay survives
// these relative limits by design (´tab:pnfirst:controls´).
fn edge(runs: &mut Runs, id: &str, op: Operation, used: Usage) {
    let c = base();
    let r = record(&c);
    runs.row(&format!("{id} {op:?} equal"), || {
        assert_eq!(complete(op, &c, &r, used.into(), delivered()).usage, used);
    });
    let exact = Limits::from(used);
    for (category, limits) in [
        (
            Read,
            Limits {
                read: used.read - 1,
                ..exact
            },
        ),
        (
            Storage,
            Limits {
                storage: used.storage - 1,
                ..exact
            },
        ),
        (
            Work,
            Limits {
                work: used.work - 1,
                ..exact
            },
        ),
    ] {
        runs.row(&format!("{id} {op:?} {category:?}"), || {
            let (receipt, f) = stop(&c, op, limits, category);
            exhausted(&f, &receipt, category, limits);
            if category == Read {
                if op == Operation::Evaluate {
                    assert!(receipt.subject.is_none());
                } else {
                    assert_eq!(
                        receipt.subject,
                        Some(Subject {
                            interpretation: key(7, "I"),
                            standing_rules: key(7, "P"),
                            current: key(0, "0")
                        })
                    );
                }
            }
        });
    }
}

/// Claim: Limits admit equality and refuse one less in each category.
/// Evidence: A failed handoff separates the two sets of fresh measurements. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-edges´
/// ´test:unit:cases-edges´
#[test]
fn cases_edges() {
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        let c = base();
        let r = record(&c);
        let mut used = None;
        runs.row(&format!("L17 {op:?}"), || {
            observe(op, &c, &r, AMPLE, delivered(), &mut used);
        });
        if let Some(total) = used {
            edge(&mut runs, "L18", op, total);
        }
        let changed = announcement();
        runs.row(&format!("L19 {op:?} G1"), || {
            complete(op, &changed, &record(&changed), AMPLE, BARRIER);
        });
        runs.row(&format!("L19 {op:?} B"), || {
            assert_eq!(Some(complete(op, &c, &r, AMPLE, delivered()).usage), used);
        });
        if let Some(total) = used {
            edge(&mut runs, "L19", op, total);
        }
    }
    runs.finish();
}

/// Claim: Import differences count each changed projection once.
/// Evidence: Signed differences use literal field lengths including omitted price and skipped aids. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-read´
/// ´test:unit:cases-read´
#[test]
fn cases_read() {
    let mut runs = Runs::default();
    for (op, side) in [(Operation::Evaluate, 0), (Operation::Check, 1)] {
        let mut baseline = None;
        for (id, delta) in [
            ("B", [0, 0]),
            ("V1", [0, 0]),
            ("V2", [0, 0]),
            ("V11", [0, 0]),
            ("V13", [0, 0]),
            ("V14", [0, 0]),
            ("V16", [0, 0]),
            ("V17", [0, 0]),
            ("V18", [0, 0]),
            ("V19", [0, 0]),
            ("V21", [0, 0]),
            ("V25", [0, 0]),
            ("V3", [69, 138]),
            ("V4", [70, 140]),
            ("V5", [1, 2]),
            ("V6", [-87, -174]),
            ("V7", [-17, -34]),
            ("V8", [-17, -34]),
            ("V9", [-34, -68]),
            ("V10", [-121, -242]),
            ("V12", [4, 8]),
            ("V15", [84, 168]),
            ("V20", [0, -17]),
            ("V22", [0, 1]),
            ("V23", [0, 2]),
            ("V24", [24, 48]),
            ("I+", [1, 2]),
        ] {
            runs.row(&format!("L24 {id} {op:?}"), || {
                let (c, r) = sound::variant(id);
                let read = if id == "B" {
                    observe(op, &c, &r, AMPLE, delivered(), &mut baseline).usage.read
                } else {
                    complete(op, &c, &r, AMPLE, delivered()).usage.read
                };
                let read = i128::from(read);
                assert_eq!(read - i128::from(baseline.expect("B required").read), delta[side]);
            });
        }
    }
    runs.finish();
}

/// Claim: Check verifies the declarations of names before doing any production.
/// Evidence: Two shape stops and a full delivery separate verification from import. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-phases´
/// ´test:unit:cases-phases´
#[test]
fn cases_phases() {
    let mut runs = Runs::default();
    for (id, c, want) in [
        ("B", base(), delivered()),
        ("Q3", priority::combined(3), priority::NAME),
        ("Q9", priority::missing(), priority::MISSING),
    ] {
        for op in [Operation::Evaluate, Operation::Check] {
            runs.row(&format!("L25 {id} {op:?}"), || {
                let receipt = complete(op, &c, &record(&c), AMPLE, want);
                let [prep, production, verification] = receipt.phases;
                assert!(prep.read > 0);
                if op == Operation::Check {
                    assert_eq!(production, Usage::default());
                    assert!(verification.work > 0);
                } else if id == "B" {
                    // Subject, derivation and the final evidence replay (´alg:pnfirst:account´).
                    assert!(prep.work > 0 && production.work > 0 && verification.work > 0);
                } else {
                    assert_eq!([production, verification], [Usage::default(); 2]);
                }
            });
        }
    }
    runs.finish();
}

/// Claim: Naming the caller separates import from edition decisions.
/// Evidence: An exact tariff-derived read allowance admits causes but no Record (´alg:pnfirst:account´).
/// ´claim:pnfirst:cases-import´
/// ´test:unit:cases-import´
#[test]
fn cases_import() {
    let c = base();
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        let mut bare = Account::new(op, AMPLE);
        bare.open().unwrap();
        bare.import(&c).unwrap();
        let limit = Limits {
            read: bare.usage().read,
            ..AMPLE
        };
        runs.row(&format!("L26a {op:?}"), || {
            let mut caller = base();
            caller.frame.math = key(7, "OtherMath");
            complete(op, &caller, &record(&caller), limit, expect("frame.math", None, Why::Edition));
        });
        runs.row(&format!("L26b {op:?}"), || {
            let mut bad = record(&c);
            bad.form = key(7, "Other");
            if op == Operation::Evaluate {
                complete(op, &c, &bad, limit, delivered());
            } else {
                let (receipt, f) = interrupt(&c, &bad, op, limit, Read);
                exhausted(&f, &receipt, Read, limit);
                assert_eq!(receipt.usage.read, limit.read);
                assert!(receipt.subject.is_some());
            }
        });
        runs.row(&format!("L27 {op:?}"), || {
            let copy = record(&c);
            if op == Operation::Check {
                bare.import(&copy).unwrap();
            }
            let receipt = complete(op, &c, &copy, AMPLE, delivered());
            assert_eq!(receipt.usage.read, bare.usage().read);
        });
    }
    runs.finish();
}

/// Claim: No fractional budget releases an unfinished result.
/// Evidence: L28 probes all fifteen interior sixteenths on success, failed delivery and refutation (´alg:pnfirst:account´).
/// ´claim:pnfirst:cases-sixteenths´
/// ´test:unit:cases-sixteenths´
#[test]
fn cases_sixteenths() {
    let mut runs = Runs::default();
    let mut bad = record(&base());
    sound::range(&mut bad, "1", "2");
    let g = announcement();
    let refusal = expect("record.attempts.support", Some(0), Why::Support);
    for (id, c, r, want) in [
        ("B", base(), Box::new(record(&base())), delivered()),
        ("G1", g.clone(), Box::new(record(&g)), BARRIER),
        ("R10a", base(), Box::new(bad), refusal),
    ] {
        for op in [Operation::Evaluate, Operation::Check] {
            let expected = if id == "R10a" && op == Operation::Evaluate {
                delivered()
            } else {
                want
            };
            let mut full = None;
            runs.row(&format!("L28 {id} {op:?} full"), || {
                observe(op, &c, &r, AMPLE, expected, &mut full);
            });
            let work = full.expect("measured full trial").work;
            for k in 1..16 {
                runs.row(&format!("L28 {id} {op:?} {k}/16"), || {
                    let cap = Limits {
                        work: work * k / 16,
                        ..AMPLE
                    };
                    let (receipt, f) = interrupt(&c, &r, op, cap, Work);
                    exhausted(&f, &receipt, Work, cap);
                });
            }
        }
    }
    runs.finish();
}

/// Claim: Payment for evidence can stop a remembered refusal (´dec:pnfirst:charges´).
/// Evidence: Remove the final work unit separately from each ample account.
/// ´test:unit:remembered-kind-limit´
#[test]
fn remembered_kind_limit() {
    let mut runs = Runs::default();
    let mut c = base();
    c.frame.current.tag = 9;
    for op in [Operation::Evaluate, Operation::Check] {
        runs.row(&format!("L18 {op:?}"), || {
            let want = expect("frame.current", None, Why::UnknownKind);
            let mut limits = Limits::from(complete(op, &c, &record(&c), AMPLE, want).usage);
            limits.work -= 1;
            let (receipt, fault) = stop(&c, op, limits, Work);
            exhausted(&fault, &receipt, Work, limits);
        });
    }
    runs.finish();
}

/// Claim: Each calculation of the next price stops at its own place and keeps the comparisons before it
/// (´tab:pnwidth:delivery´).
/// Evidence: Check on the empty epoch, each time with one unit of work less than its last stop has spent, until the stop
/// lies before Delivery.
/// ´test:unit:delivery-places´
#[test]
fn delivery_places() {
    let c = base();
    let r = record(&c);
    let whole = check::run(&c, &r, AMPLE);
    verify_check(&c, &r, delivered(), &whole);
    let shown = &whole.result.findings.last().expect("Delivery").evidence;
    let mut spent = whole.receipt.usage.work;
    let mut places = Vec::new();
    loop {
        let limits = Limits {
            work: spent - 1,
            ..AMPLE
        };
        let reply = check::run(&c, &r, limits);
        let Conclusion::NotEstablished { fault } = reply.result.conclusion else {
            panic!("paid with {limits:?}")
        };
        exhausted(&fault, &reply.receipt, Work, limits);
        if reply.result.reached != Part::Delivery {
            break;
        }
        let paid = &reply.result.findings.last().expect("the unpaid finding").evidence;
        assert!(shown.starts_with(paid), "{paid:?}");
        let stop = (fault.place.field, paid.len());
        if fault.origin == Origin::Backend && places.last() != Some(&stop) {
            places.push(stop);
        }
        spent = reply.receipt.usage.work;
    }
    let expected = [
        ("present.policy", 3),
        ("controller.next_representation.limit", 2),
        ("controller.next_numeraire", 2),
        ("present.wall", 1),
        ("present.wall", 0),
    ];
    assert_eq!(places, expected);
}

/// Claim: A registration pays each whole charge on its own projection.
/// Evidence: Change just one component at a time (´alg:pnfirst:account´).
/// ´test:unit:registration-limits´
#[test]
fn registration_limits() {
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        for (name, id) in [("L15", "R"), ("L16", "V3"), ("L20", "H8"), ("L21", "Q3")] {
            runs.row(&format!("{name} {id} {op:?}"), || {
                let (c, r) = inputs::input(id);
                let mut fresh = None;
                for sample in [id, "V2", id] {
                    let (input, independent) = inputs::input(sample);
                    let row = registrations::named(sample);
                    let measure = |limits| match op {
                        Operation::Evaluate => {
                            let a = evaluate::run(&input, limits);
                            registrations::caller(row, &input, &a);
                            a.receipt.usage
                        }
                        Operation::Check => {
                            let a = check::run(&input, &independent, limits);
                            registrations::replay_one(row, &input, &a);
                            a.receipt.usage
                        }
                    };
                    let used = measure(AMPLE);
                    if sample == id {
                        assert_eq!(used, *fresh.get_or_insert(used));
                        assert_eq!(measure(used.into()), used);
                        for (category, limit) in charges::short(used) {
                            let (receipt, f) = interrupt(&c, &r, op, limit, category);
                            exhausted(&f, &receipt, category, limit);
                        }
                    }
                }
            });
        }
    }
    runs.finish();
}
