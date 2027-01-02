//! Answer columns (´alg:pnfirst:finish´).

use super::super::account::Receipt;
use super::*;
use crate::epoch::reason::Reason;
use Part::{Association, Declarations, Delivery};
use Relation::LessEqual;
use assessment::test;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Class {
    Malformed,
    Unsupported,
    Binding,
    Defective,
    Excluded,
    Policy,
    Success,
    Impossible,
}

/// Independent reasons from the guide, grouped by the first place that can decide.
#[derive(Clone, Copy, Debug)]
pub(super) enum Why {
    Copy,
    Edition,
    Quantity,
    Spelling,
    Unit,
    Relation,
    KnownKind,
    UnknownKind,
    Duplicate,
    Name,
    Missing,
    Extra,
    Positive,
    Range,
    Nonnegative,
    Price,
    BelowFloor,
    Floor,
    Successor,
    Boundary,
    ZeroLimit,
    Setting,
    Uncovered,
    Surplus,
    Use,
    Vintage,
    NextPolicy,
    Gate,
    Repeated,
    Absent,
    AttemptRung,
    AttemptOrder,
    Support,
    AttemptQuantity,
    AttemptUse,
    AttemptVintage,
    Size,
    AttemptSize,
    AttemptSpelling,
    Member,
    Gap,
    HoldSize,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Expect {
    pub class: Class,
    pub part: Part,
    pub field: &'static str,
    pub row: Option<u32>,
    pub reason: &'static str,
    others: &'static [(&'static str, Option<u32>, Why)],
}

pub(super) const fn expect(field: &'static str, row: Option<u32>, why: Why) -> Expect {
    #[rustfmt::skip]
    let (class,part,reason) = match why {
        Why::Copy => (Class::Binding, Part::Association, "binding"), // (´dec:pnfirst:order´)
        Why::Edition => (Class::Unsupported, Part::Association, "edition"), // (´tab:pnfirst:priority´)
        Why::Quantity => (Class::Malformed, Part::Declarations, "quantity"), // (´def:pnfirst:subjects´)
        Why::Spelling => (Class::Malformed, Part::Declarations, "spelling"), // (´alg:pnfirst:arithmetic´)
        Why::Unit => (Class::Malformed, Part::Declarations, "unit"), // (´def:pnfirst:subjects´)
        Why::Relation => (Class::Unsupported, Part::Association, "relation"), // (´tab:pnfirst:names´)
        Why::KnownKind => (Class::Malformed, Part::Association, "kind"), // (´tab:pnfirst:priority´)
        Why::UnknownKind => (Class::Unsupported, Part::Association, "kind"), // (´tab:pnfirst:priority´)
        Why::Duplicate => (Class::Malformed, Part::Association, "duplicate"), // (´tab:pnfirst:priority´)
        Why::Name => (Class::Unsupported, Part::Association, "name"), // (´tab:pnfirst:names´)
        Why::Missing => (Class::Malformed, Part::Association, "missing"), // (´tab:pnfirst:priority´)
        Why::Extra => (Class::Malformed, Part::Association, "extra"), // (´tab:pnfirst:priority´)
        Why::Member => (Class::Malformed, Part::Declarations, "grid"), // (´alg:pnwidth:declarations´)
        Why::Range => (Class::Malformed, Part::Declarations, "range"), // (´tab:pnset:tests´)
        Why::Nonnegative => (Class::Malformed, Part::Declarations, "nonnegative"), // (´tab:pnset:tests´)
        Why::Positive => (Class::Malformed, Part::Declarations, "positive"), // (´alg:pnfirst:subject´)
        Why::Price => (Class::Malformed, Part::Declarations, "price"), // (´alg:pnfirst:subject´)
        Why::BelowFloor => (Class::Malformed, Part::Declarations, "below floor"), // (´alg:pnfirst:subject´)
        Why::Floor => (Class::Malformed, Part::Declarations, "floor"), // (´alg:pnfirst:subject´)
        Why::Successor => (Class::Malformed, Part::Declarations, "successor"), // (´alg:pnfirst:subject´)
        Why::Boundary => (Class::Malformed, Part::Declarations, "boundary"), // (´alg:pnfirst:subject´)
        Why::ZeroLimit => (Class::Malformed, Part::Declarations, "zero limit"), // (´alg:pnfirst:subject´)
        Why::Setting => (Class::Unsupported, Part::Declarations, "setting"), // (´dec:pnfirst:settings´)
        Why::Uncovered => (Class::Malformed, Part::Declarations, "missing"), // (´alg:pnfirst:subject´)
        Why::Surplus => (Class::Malformed, Part::Declarations, "extra"), // (´alg:pnfirst:subject´)
        Why::Use => (Class::Malformed, Part::Declarations, "use"), // (´def:pnfirst:subjects´)
        Why::Vintage => (Class::Malformed, Part::Declarations, "vintage"), // (´def:pnfirst:subjects´)
        Why::NextPolicy => (Class::Impossible, Part::Delivery, "next policy"), // (´tab:pnwidth:price´)
        Why::Gap => (Class::Impossible, Part::Delivery, "grid"), // (´tab:pnwidth:price´)
        Why::Gate => (Class::Policy, Part::Policy, "policy"), // (´alg:pnfirst:gates´)
        Why::Repeated => (Class::Defective, Part::Attempts, "extra"), // (´alg:pnfirst:attempt´)
        Why::Absent => (Class::Defective, Part::Attempts, "missing"), // (´alg:pnfirst:attempt´)
        Why::AttemptRung => (Class::Defective, Part::Attempts, "rung"), // (´alg:pnfirst:attempt´)
        Why::AttemptOrder => (Class::Defective, Part::Attempts, "order"), // (´alg:pnfirst:attempt´)
        Why::Support => (Class::Excluded, Part::Attempts, "support"), // (´alg:pnfirst:attempt´)
        Why::AttemptQuantity => (Class::Defective, Part::Attempts, "quantity"), // (´def:pnfirst:subjects´)
        Why::AttemptUse => (Class::Defective, Part::Attempts, "use"), // (´def:pnfirst:subjects´)
        Why::AttemptVintage => (Class::Defective, Part::Attempts, "vintage"), // (´def:pnfirst:subjects´)
        Why::Size => (Class::Unsupported, Part::Declarations, "size"), // (´req:pnfirst:reserve´)
        Why::AttemptSize => (Class::Unsupported, Part::Attempts, "size"), // (´req:pnfirst:reserve´)
        Why::AttemptSpelling => (Class::Defective, Part::Attempts, "spelling"), // (´alg:pnfirst:arithmetic´)
        Why::HoldSize => (Class::Unsupported, Part::Delivery, "size"), // (´req:pnfirst:reserve´)
    };
    Expect {
        class,
        part,
        field,
        row,
        reason,
        others: &[],
    }
}

pub(super) const fn delivered() -> Expect {
    Expect {
        class: Class::Success,
        part: Delivery,
        field: "",
        row: None,
        reason: "",
        others: &[],
    }
}

pub(super) const fn alternatives(choices: &'static [(&'static str, Option<u32>, Why)]) -> Expect {
    let (field, row, why) = choices[0];
    Expect {
        others: choices,
        ..expect(field, row, why)
    }
}

fn location(e: Expect, p: Place, reason: &str) {
    let allowed = |field: &str, row, word| {
        let copy = e.class == Class::Binding && !field.starts_with("record.");
        let name = if copy {
            format!("record.causes.{field}")
        } else {
            field.to_owned()
        };
        let projection = if name.starts_with("record.") {
            Projection::Record
        } else {
            Projection::Causes
        };
        p.projection == projection && p.field == name && p.row == row && reason == word
    };
    assert!(
        allowed(e.field, e.row, e.reason)
            || e.others
                .iter()
                .any(|&(field, row, why)| allowed(field, row, expect(field, row, why).reason)),
        "{p:?} {reason}, expected {e:?}"
    );
}

fn locked_revision() -> &'static str {
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .split("[[package]]")
        .find(|entry| entry.lines().any(|l| l == "name = \"nrz-cas\""))
        .and_then(|entry| entry.lines().find(|l| l.starts_with("source = ")))
        .expect("nrz-cas source in the lock");
    source.trim_end_matches('"').rsplit_once('#').expect("locked Git source").1
}
pub(super) fn receipt(c: &Causes, r: &Receipt, op: Operation) {
    assert_eq!(r.operation, op);
    assert_eq!(r.dependency, format!("nrz {}", locked_revision()));
    assert!(r.fresh);
    assert_eq!(r.package, env!("CARGO_PKG_VERSION"));
    assert_eq!(r.tariff, "first-epoch/tariff-1");
    assert_eq!(r.implementation, option_env!("PN_NUMERICS_REVISION"));
    assert_eq!(r.toolchain, option_env!("PN_NUMERICS_TOOLCHAIN"));
    let [prep, prod, verify] = r.phases;
    assert_eq!(
        r.usage,
        Usage {
            read: prep.read + prod.read + verify.read,
            storage: prep.storage + prod.storage + verify.storage,
            work: prep.work + prod.work + verify.work
        }
    );
    if op == Operation::Check {
        assert_eq!(prod, Usage::default());
    }
    assert!(r.child_work <= r.usage.work);
    let subject = r.subject.as_ref().expect("after full import");
    assert_eq!(subject.interpretation, c.frame.interpretation);
    assert_eq!(subject.current, c.frame.current);
    assert_eq!(subject.standing_rules, c.standing_rules.identity);
}

fn fault(e: Expect, f: &Fault, r: &Receipt) {
    assert_eq!(f.operation, r.operation);
    assert_eq!(r.origin, Some(f.origin));
    assert_eq!(
        f.kind,
        if e.class == Class::Malformed {
            FaultKind::InvalidRequest
        } else {
            FaultKind::Unsupported
        }
    );
    location(e, f.place, f.reason.code());
    if e.field.starts_with("standing_rules.masses[") && e.reason == "setting" {
        assert_eq!(f.witness, None, "{e:?}");
    }
    if e.part == Delivery {
        assert_eq!(f.origin, Origin::Backend, "{e:?}");
    }
    if f.operation == Operation::Check {
        assert_eq!(f.phase, super::super::account::Phase::Verification);
    }
    assert_eq!(f.phase, r.phase);
    assert_eq!(f.spent, r.usage);
    assert_eq!(f.child_work, r.child_work);
}
// Only reached parts can leave diagnostics (´tab:pnfirst:output´). The choice itself always stops with none
// (´tab:pnwidth:delivery´).
fn diagnostics_at_stop(e: Expect, f: &Fault, diagnostics: &[Finding]) {
    for d in diagnostics {
        assert!(
            d.part != Part::Opening && d.part <= e.part,
            "diagnostic outside reached parts: {d:?}"
        );
        assert!(d.subject.is_none());
        if d.part == Part::Safety {
            // Without acts nobody's safety is at stake (´alg:pnfirst:finish´).
            assert_eq!(
                (d.state, d.reason.map(Reason::code)),
                (FindingState::Inapplicable, Some("no acts"))
            );
            assert_eq!(d.evidence, Vec::<Comparison>::new());
        } else if d.state == FindingState::Established {
            assert!(d.reason.is_none());
            assert!(
                !d.evidence
                    .iter()
                    .any(|x| matches!(x, Comparison::Tested(t) if t.verdict == Verdict::Fail))
            );
        } else {
            assert_eq!(d.part, e.part);
            assert_eq!(d.place, f.place);
            assert_eq!(d.reason, Some(f.reason));
            let state = match e.class {
                Class::Unsupported => FindingState::Unresolved,
                Class::Malformed => request_state(e.reason),
                _ => unreachable!(),
            };
            assert_eq!(d.state, state);
        }
    }
}

fn request_state(reason: &str) -> FindingState {
    match reason {
        "kind" | "duplicate" | "spelling" => FindingState::Defective,
        _ => FindingState::Contradicted,
    }
}

pub(super) fn verify_eval(c: &Causes, e: Expect, answer: &Reply<Evaluation>) {
    receipt(c, &answer.receipt, Operation::Evaluate);
    if !matches!(answer.result, Evaluation::Stopped { .. }) {
        assert_eq!(answer.receipt.origin, None);
    }
    match (&answer.result, e.class) {
        (
            Evaluation::Stopped {
                fault: f,
                findings: diagnostics,
            },
            Class::Malformed | Class::Unsupported,
        ) => {
            fault(e, f, &answer.receipt);
            diagnostics_at_stop(e, f, diagnostics);
        }
        (
            Evaluation::Delivered {
                assessment,
                schedule,
                record: output,
            },
            Class::Success,
        ) => {
            compare_output(c, output);
            compare_delivery(c, &assessment.ledger, schedule);
            verify_assessment(c, assessment, true);
        }
        (Evaluation::Rejected { assessment }, Class::Policy) => verify_assessment(c, assessment, false),
        (Evaluation::Undelivered { assessment, barrier: b }, Class::Impossible) => {
            verify_assessment(c, assessment, true);
            barrier(c, e, b);
        }
        _ => panic!("expected {e:?}, got {:?}", answer.result),
    }
}

pub(super) fn verify_check(c: &Causes, input: &Record, e: Expect, answer: &Reply<Judgment>) {
    receipt(c, &answer.receipt, Operation::Check);
    let judgment = &answer.result;
    // Opening precedes import. Refusals through binding reach Association (´alg:pnfirst:finish´).
    assert_eq!(judgment.reached, e.part, "{e:?}, {:?}", judgment.conclusion);
    if !matches!(judgment.conclusion, Conclusion::NotEstablished { .. }) {
        assert_eq!(answer.receipt.origin, None);
    }
    match (&judgment.conclusion, e.class) {
        (
            Conclusion::Valid {
                ledger,
                standing,
                schedule,
            },
            Class::Success,
        ) => {
            assert!(standing.is_empty(), "unexpected standing");
            compare_delivery(c, ledger, schedule);
            assert!(answer.receipt.phases[2].work > 0);
        }
        (Conclusion::Undelivered { barrier: b }, Class::Impossible) => {
            barrier(c, e, b);
            location(e, judgment.findings.last().unwrap().place, b.reason.code());
        }
        (Conclusion::NotEstablished { fault: f }, Class::Unsupported) => {
            fault(e, f, &answer.receipt);
            let deciding = judgment.findings.last().unwrap();
            assert_eq!(deciding.place, f.place);
            if e.field.starts_with("standing_rules.masses[") && e.reason == "setting" {
                assert_eq!(deciding.detail, None);
            }
        }
        (Conclusion::Invalid, Class::Malformed | Class::Defective | Class::Binding | Class::Excluded | Class::Policy) => {
            let last = judgment.findings.last().unwrap();
            location(e, last.place, last.reason.unwrap().code());
            if e.class == Class::Malformed {
                let state = request_state(e.reason);
                assert_eq!(last.state, state, "{e:?}");
                failed_declaration(c, e, &last.evidence);
            } else {
                if e.reason == "rung" {
                    rung_evidence(input, last);
                }
                assert_eq!(
                    last.state,
                    if e.class == Class::Defective {
                        FindingState::Defective
                    } else {
                        FindingState::Contradicted
                    }
                );
            }
        }
        _ => panic!("expected {e:?}, got {:?}", judgment.conclusion),
    }
    prefix(input, judgment, e);
}

fn rung_evidence(input: &Record, last: &Finding) {
    let supplied = &input.attempts[0].rung;
    let one = ratio("1", &input.causes.0.frame.current);
    let relation = match supplied.number.0.as_str() {
        "2" => Relation::LessEqual,
        "0" | "1/2" => Relation::GreaterEqual,
        _ => {
            // nrz cannot order this rung, so both Values stand there without a relation (´tab:pnfirst:tests´).
            assert_eq!(supplied.number, oversized());
            assert_eq!(last.evidence, [] as [Comparison; 0]);
            let shown = Shown::Both {
                expected: Some(Operand::Value(one)),
                actual: Some(Operand::Value(supplied.clone())),
            };
            assert_eq!(last.detail, Some(Detail::Refusal(Box::new(Witness { within: None, shown }))));
            return;
        }
    };
    assert_eq!(last.detail, None);
    assert_eq!(
        last.evidence,
        [Comparison::Tested(Tested {
            subject: None,
            left: exact(supplied.clone()),
            relation,
            right: exact(one),
            verdict: Verdict::Fail,
        })],
        "attempt rung"
    );
}

fn prefix(input: &Record, judgment: &Judgment, e: Expect) {
    use Part::{Allocation, Attempts, Capacity, Certificate, Door, Equilibrium, Ledger, Policy, Safety};
    // Where each part of an epoch without acts stands once it is established (´tab:pnfirst:findings´).
    let parts = [
        (Association, "record.causes"),
        (Declarations, "present.price"),
        (Ledger, "Epoch.ledger"),
        (Allocation, "Epoch.width"),
        (Attempts, "record.attempts.support"),
        (Equilibrium, "record.image"),
        (Capacity, "present.capacity"),
        (Policy, "present.policy"),
        (Certificate, "Epoch.certificate"),
        (Safety, "Epoch.safety"),
        (Door, "Epoch.door"),
        (Delivery, "Epoch.schedule"),
    ];
    let reached = &parts[..=parts.iter().position(|(part, _)| *part == e.part).unwrap()];
    // Check later evidence even if the answer supplied a spurious opening finding.
    let mut rest = judgment.findings.as_slice();
    let mut differences = Vec::new();
    if e.class == Class::Success && rest.len() != parts.len() {
        differences.push("valid requires twelve findings");
    }
    if rest.first().is_some_and(|f| f.part == Part::Opening) {
        differences.push("opening has no finding");
        rest = &rest[1..];
    }
    for &(part, field) in reached {
        let n = rest.iter().take_while(|f| f.part == part).count();
        let (group, tail) = rest.split_at(n);
        assert!(!group.is_empty(), "missing {part:?}");
        let mut evidence = Vec::new();
        for (index, f) in group.iter().enumerate() {
            assert!(f.subject.is_none());
            for comparison in &f.evidence {
                if let Comparison::Tested(test) = comparison {
                    assert!(test.subject.is_none());
                }
            }
            evidence.extend_from_slice(&f.evidence);
            // Delivery has a complete literal list below. A failed band edge can establish a step.
            if part != Delivery && f.state == FindingState::Established {
                for item in &f.evidence {
                    if let Comparison::Tested(test) = item {
                        assert_ne!(test.verdict, Verdict::Fail, "{part:?}");
                    }
                }
            }
            if part != e.part || e.class == Class::Success {
                assert_eq!(f.place, replay::place(field, (part == Attempts).then_some(0)));
            }
            if part == Safety {
                assert_eq!(f.state, FindingState::Inapplicable);
                assert_eq!(f.reason.map(Reason::code), Some("no acts"));
                assert_eq!(f.evidence, Vec::<Comparison>::new());
            } else if part != e.part || e.class == Class::Success || index + 1 < group.len() {
                assert_eq!(f.state, FindingState::Established, "{f:?}");
                assert!(f.reason.is_none());
            }
        }
        let last = group.last().unwrap();
        if part == e.part && e.class != Class::Success {
            match e.class {
                Class::Unsupported => {
                    assert_eq!(last.state, FindingState::Unresolved);
                    // The next grid is asked for only once the branch stands (´alg:pnwidth:grid´).
                    if e.part == Delivery && e.field == "controller.next_representation" {
                        assert_eq!(evidence, branch(&input.causes.0));
                    }
                }
                Class::Policy => assert!(evidence.contains(&policy_test(&input.causes.0, false))),
                Class::Impossible => {
                    let Conclusion::Undelivered { barrier: b } = &judgment.conclusion else {
                        unreachable!()
                    };
                    assert_eq!(last.reason.map(Reason::code), Some(e.reason));
                    assert_eq!(last.state, FindingState::Contradicted);
                    assert_eq!(last.evidence.last(), Some(&b.evidence));
                    delivery_evidence(&input.causes.0, false, &evidence);
                }
                Class::Excluded => exclusion(input, &evidence),
                _ => {}
            }
        } else {
            witnesses(input, part, &evidence);
            // Even a later gate failure retains this decision (´alg:pnfirst:attempt´).
            if part == Attempts && !evidence.iter().any(|entry| selection(entry, &input.attempts[0].support)) {
                differences.push("missing selection on Attempts");
            }
        }
        rest = tail;
    }
    assert!(differences.is_empty(), "{differences:?}");
    assert!(rest.is_empty(), "finding in unvisited suffix");
}

fn amount_per_act(c: &Causes, number: &str, at: &Key) -> Support {
    exact(base::value(Quantity::AmountPerAct(c.frame.unit.clone()), number, at, at))
}

fn zero_like(value: &Value) -> Value {
    Value {
        number: fraction("0"),
        ..value.clone()
    }
}

/// Everything that established declarations have compared: both numeraires, the floor, the amount of each person in
/// key order and the error limit (´alg:pnfirst:subject´).
pub(super) fn declarations(c: &Causes, evidence: &[Comparison]) {
    assert_eq!(evidence, declaration_evidence(c), "declarations");
}

pub(super) fn declaration_evidence(c: &Causes) -> Vec<Comparison> {
    let holds = |subject: Option<&Key>, left: &Value, relation, right: &Value| {
        Comparison::Tested(Tested {
            subject: subject.cloned(),
            left: exact(left.clone()),
            relation,
            right: exact(right.clone()),
            verdict: Verdict::Pass,
        })
    };
    let positive = |u: &Value| holds(None, u, Relation::Greater, &zero_like(u));
    let mut expected = vec![
        positive(&c.present.numeraire),
        positive(&c.controller.next_numeraire),
        holds(None, &c.controller.floor, Relation::LessEqual, &c.present.wall),
    ];
    let history: std::collections::BTreeMap<_, _> = c.entering.prior_amounts.iter().map(|p| (&p.actor, p)).collect();
    for (actor, p) in history {
        expected.push(holds(Some(actor), &p.debit, Relation::Greater, &zero_like(&p.debit)));
        expected.push(holds(Some(actor), &p.gross, Relation::GreaterEqual, &p.debit));
    }
    let people: std::collections::BTreeMap<_, _> = c.entering.gross.iter().map(|row| (&row.actor, &row.amount)).collect();
    for (person, amount) in people {
        expected.push(holds(Some(person), amount, Relation::GreaterEqual, &zero_like(amount)));
    }
    let present = &c.present.representation;
    expected.extend(present.delivery.grid().map(|grid| positive(&grid.quantum)));
    expected.push(error(present));
    expected
}

/// The quantum of a grid, or zero for Exact, against the limit (´alg:pnwidth:declarations´).
pub(super) fn error(r: &Representation) -> Comparison {
    let zero = zero_like(&r.limit);
    let measured = r.delivery.grid().map_or(zero, |grid| grid.quantum.clone());
    test(None, measured, LessEqual, r.limit.clone(), true)
}

fn witnesses(input: &Record, part: Part, evidence: &[Comparison]) {
    let c = &input.causes.0;
    let t = &c.frame.current;
    let count = |n: &str| exact(base::value(Quantity::Count, n, t, t));
    match part {
        Part::Declarations => declarations(c, evidence),
        Part::Attempts => attempt_evidence(input, evidence),
        Part::Door => assert_eq!(evidence, [Comparison::Empty(Reason::NO_ACTS)]),
        Part::Ledger | Part::Allocation | Part::Equilibrium => assert_eq!(evidence, [Comparison::Empty(Reason::NO_AUTHORS)]),
        Part::Capacity => assert!(evidence.contains(&passed(count("0"), exact(c.present.capacity.clone())))),
        Part::Policy => assert!(evidence.contains(&policy_test(c, true))),
        Delivery => delivery_evidence(c, true, evidence),
        _ => {}
    }
}

fn exclusion(input: &Record, evidence: &[Comparison]) {
    let t = &input.causes.0.frame.current;
    let (low, high) = bounds(&input.attempts[0].support);
    let mut counter = match (low.0.as_str(), high.0.as_str()) {
        ("1", "2" | "1") => passed(exact(ratio("1", t)), exact(ratio("0", t))),
        ("-2", "-1") => passed(exact(ratio("0", t)), exact(ratio("-1", t))),
        _ => panic!("unlisted exclusion"),
    };
    let Comparison::Tested(test) = &mut counter else {
        unreachable!()
    };
    test.verdict = Verdict::Fail;
    assert!(evidence.contains(&counter));
}

pub(super) fn bounds(support: &Support) -> (&Fraction, &Fraction) {
    match support {
        Support::Range(b) => (&b.lower, &b.upper),
        Support::Exact(v) => (&v.number, &v.number),
    }
}

// One selected attempt, independent of the grouping of its two endpoints.
fn attempt_evidence(input: &Record, evidence: &[Comparison]) {
    let t = &input.causes.0.frame.current;
    let support = &input.attempts[0].support;
    let (low, high) = bounds(support);
    let q = |x: &str| exact(ratio(x, t));
    assert!(evidence.contains(&passed(q(&low.0), q("0"))));
    assert!(evidence.contains(&passed(q("0"), q(&high.0))));
}

/// Requires every comparison of Delivery at zero width in order.
pub(super) fn delivery_evidence(c: &Causes, admitted: bool, evidence: &[Comparison]) {
    assert_eq!(evidence, delivery(c, admitted), "delivery");
}

/// The branch, then the declared quantum or zero against the limit, and last the next policy (´alg:pnwidth:show´). Without a
/// price between the two ends their failed comparison is the last (´alg:pnwidth:select´).
fn delivery(c: &Causes, admitted: bool) -> Vec<Comparison> {
    let numeraire = c.controller.next_numeraire.number.0.as_str();
    let mut list = branch(c);
    let end = match (c.present.wall.number.0.as_str(), quantum(c), numeraire) {
        ("87/1000", "1/40", "2") => Some(["7", "6"]),
        ("41/500", "1/500", "21/10") => Some(["87", "86"]),
        _ => None,
    };
    if let Some(ends) = end {
        let [low, high] = ends.map(|n| ratio(n, &c.frame.successor));
        list.push(test(None, low, LessEqual, high, false));
        return list;
    }
    list.push(error(&c.controller.next_representation));
    let plan = successor(c);
    list.push(test(None, plan.wall, LessEqual, plan.policy, admitted));
    list
}

/// The tests of the branch at zero width. A failed edge selects a step (´alg:pnfirst:hold´).
fn branch(c: &Causes) -> Vec<Comparison> {
    let (low, high) = sound::brackets();
    let (low, high, step) = match c.present.wall.number.0.as_str() {
        "1/10" => ("19/200", "21/200", Some(("9/100", false))),
        "1/5" => ("19/100", "21/100", Some(("19/100", false))),
        "87/1000" => ("1653/20000", "1827/20000", Some(("783/10000", true))),
        "61/703" => ("61/740", "1281/14060", Some(("549/7030", true))),
        "60/703" => ("3/37", "63/703", None),
        "41/500" => ("779/10000", "861/10000", None),
        n if n == sound::wide_wall() => (low.as_str(), high.as_str(), None),
        "3/37" if c.controller.deadband.number == fraction("1/10") => ("27/370", "33/370", None),
        _ => ("57/740", "63/740", None),
    };
    let now = |n| ratio(n, &c.frame.current);
    let mut list = vec![
        test(None, now(low), LessEqual, now("3/37"), step.is_none()),
        test(None, now("3/37"), LessEqual, now(high), true),
    ];
    list.extend(step.map(|(capped, reaches)| test(None, now(capped), LessEqual, now("3/37"), reaches)));
    list
}

/// The quantum of the next grid, or nothing for Exact.
fn quantum(c: &Causes) -> &str {
    let grid = c.controller.next_representation.delivery.grid();
    grid.map_or("", |grid| grid.quantum.number.0.as_str())
}

fn passed(left: Support, right: Support) -> Comparison {
    Comparison::Tested(Tested {
        subject: None,
        left,
        relation: Relation::LessEqual,
        right,
        verdict: Verdict::Pass,
    })
}

fn selection(comparison: &Comparison, support: &Support) -> bool {
    let Comparison::Tested(test) = comparison else { return false };
    let (upper, t) = match support {
        Support::Range(b) => (&b.upper, &b.boundary),
        Support::Exact(v) => (&v.number, &v.boundary),
    };
    let verdict = match upper.0.as_str() {
        "0" | "1" => Verdict::Pass,
        "2" | "3/2" => Verdict::Indecisive,
        _ => panic!("unlisted upper {upper:?}"),
    };
    test.relation == Relation::LessEqual
        && test.right == exact(ratio("1", t))
        && (test.left == *support || (zero(support, t) && zero(&test.left, t)))
        && test.verdict == verdict
}

// Inequalities keep the order of the guide, a failed equality shows the supplied operand first (´conv:pnfirst:comparisons´).
fn failed_declaration(c: &Causes, e: Expect, evidence: &[Comparison]) {
    if let Some(failed) = rejected_test(c, e) {
        assert_eq!(evidence.last(), Some(&failed), "failed declaration");
    }
}

/// The failed comparison of this refusal, if it has one.
pub(super) fn rejected_test(c: &Causes, e: Expect) -> Option<Comparison> {
    let t = &c.frame.current;
    let next = &c.frame.successor;
    let price = |number: &str| amount_per_act(c, number, t);
    let declared = if e.field.starts_with("present.") {
        &c.present.representation
    } else {
        &c.controller.next_representation
    };
    let (left, relation, right) = match (e.field, e.reason, declared.delivery.grid()) {
        ("standing_rules.margin", "range", _) => (
            exact(c.standing_rules.margin.clone()),
            Relation::Greater,
            exact(ratio("1", t)),
        ),
        (f, "range", _) if f.starts_with("standing_rules.masses[") => {
            let sum = match c.standing_rules.masses.len() {
                1 => "0",
                2 => "1/2",
                3 => "2",
                _ => panic!("unknown fixture"),
            };
            (
                exact(ratio(sum, t)),
                if sum == "2" { LessEqual } else { Relation::GreaterEqual },
                exact(ratio("1", t)),
            )
        }
        ("standing_rules.self_base", "positive", _) => (exact(ratio("0", t)), Relation::Greater, exact(ratio("0", t))),
        ("controller.absolute_cap" | "controller.relative_cap", "positive", _) => {
            (exact(ratio("-1", t)), Relation::Greater, exact(ratio("0", t)))
        }
        (_, "nonnegative", _) => (exact(ratio("-1", t)), Relation::GreaterEqual, exact(ratio("0", t))),
        (_, "positive", Some(grid)) if e.field.ends_with(".quantum") => (
            exact(grid.quantum.clone()),
            Relation::Greater,
            exact(zero_like(&grid.quantum)),
        ),
        (_, "setting", Some(grid)) if e.field.ends_with("representation.limit") => {
            (exact(grid.quantum.clone()), LessEqual, exact(declared.limit.clone()))
        }
        ("present.numeraire" | "controller.next_numeraire", "positive", _) => {
            let (given, at) = if e.field == "present.numeraire" {
                (&c.present.numeraire.number.0, t)
            } else {
                (&c.controller.next_numeraire.number.0, next)
            };
            assert!(matches!(given.as_str(), "0" | "-1"));
            (amount_per_act(c, given, at), Relation::Greater, amount_per_act(c, "0", at))
        }
        ("present.wall", "below floor", _) => (exact(ratio("3/37", t)), Relation::LessEqual, exact(ratio("2/37", t))),
        ("controller.floor", "floor", _) => (exact(ratio("2/37", t)), Relation::GreaterEqual, exact(ratio("3/37", t))),
        (_, "zero limit", _) => {
            let (representation, at) = match e.field {
                "present.representation.limit" => (&c.present.representation, t),
                "controller.next_representation.limit" => (&c.controller.next_representation, next),
                field => panic!("unlisted limit {field}"),
            };
            let limit = |n: &str| match representation.metric {
                Metric::Wall => exact(ratio(n, at)),
                Metric::Price => amount_per_act(c, n, at),
            };
            let (n, op) = match representation.limit.number.0.as_str() {
                n @ ("1/100" | "1/500") => (n, Relation::LessEqual),
                "-1/100" => ("-1/100", Relation::GreaterEqual),
                n => panic!("unlisted limit {n}"),
            };
            (limit(n), op, limit("0"))
        }
        ("present.price", "price", _) if c.present.wall.number.0 == "41/500" => (price("1/5"), LessEqual, price("41/250")),
        ("present.price", "price", _) => {
            let tiny = wide_denominator();
            if matches!(&c.present.price, PriceForm::Supplied(v) if v.number == tiny) {
                (price(&tiny.0), Relation::GreaterEqual, price("3/37"))
            } else {
                (price("4/37"), Relation::LessEqual, price("3/37"))
            }
        }
        _ => return None,
    };
    Some(Comparison::Tested(Tested {
        subject: None,
        left,
        relation,
        right,
        verdict: Verdict::Fail,
    }))
}

fn barrier(c: &Causes, e: Expect, b: &Barrier) {
    assert_eq!(b.reason.code(), e.reason);
    assert_eq!(Some(&b.evidence), delivery(c, false).last());
}

fn zero(input: &Support, t: &Key) -> bool {
    match input {
        Support::Exact(value) => **value == ratio("0", t),
        Support::Range(range) => {
            **range
                == RangeSupport {
                    quantity: Quantity::Ratio,
                    boundary: t.clone(),
                    vintage: t.clone(),
                    lower: fraction("0"),
                    upper: fraction("0"),
                }
        }
    }
}
fn compare_attempts(c: &Causes, attempts: &[Attempt]) {
    let t = &c.frame.current;
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].rung, ratio("1", t));

    assert!(zero(&attempts[0].support, t));
}
fn compare_output(c: &Causes, output: &Record) {
    compare_attempts(c, &output.attempts);
    let mut expected = record(c);
    // Quantity, both dates, both endpoints and the rung were checked above.
    expected.attempts.clone_from(&output.attempts);
    assert_eq!(*output, expected);
}

fn compare_delivery(c: &Causes, ledger: &Ledger, schedule: &Schedule) {
    assert_eq!(*ledger, empty_ledger(c));
    assert_eq!(*schedule, successor(c));
}

fn empty_ledger(c: &Causes) -> Ledger {
    let current = &c.frame.current;
    let zero = base::value(Quantity::Amount(c.frame.unit.clone()), "0", current, current);
    let none = base::value(Quantity::Count, "0", current, current);
    Ledger {
        acts: Vec::new(),
        authors: Vec::new(),
        total: crate::epoch::values::Columns {
            prior_gross: zero.clone(),
            prior_debit: zero.clone(),
            prior_count: none.clone(),
            residual: zero.clone(),
            increment: zero.clone(),
            new_count: none.clone(),
            charge: zero.clone(),
            gross: zero.clone(),
            debit: zero.clone(),
            balance: zero,
            count: none,
        },
    }
}

/// The Schedule at zero width. A grid moves wall and price and leaves the ideal (´alg:pnwidth:schedule´).
fn successor(c: &Causes) -> Schedule {
    let current = &c.frame.current;
    let next = &c.frame.successor;
    let numeraire = &c.controller.next_numeraire;
    let (branch, ideal, wall, price) = match (c.present.wall.number.0.as_str(), quantum(c)) {
        ("1/10", "19/1000") => ("cap", "9/100", "19/200", "19/100"),
        ("1/10", _) => ("cap", "9/100", "9/100", "9/100"),
        ("1/5", _) => ("cap", "19/100", "1/5", "2/5"),
        ("87/1000", "1/500") => ("floor", "3/37", "41/500", "41/250"),
        ("87/1000", _) => ("floor", "3/37", "3/37", "6/37"),
        ("61/703", _) => ("floor", "3/37", "3/37", "3/37"),
        (held, _) => {
            let price = match (held, numeraire.number.0.as_str()) {
                ("41/500", "2") => "41/250",
                ("41/500", "3") => "123/500",
                ("41/500", "1110") => "4551/50",
                ("3/37", "2") => "6/37",
                _ => held,
            };
            ("hold", held, held, price)
        }
    };
    let carried = |n: &str| base::value(Quantity::Ratio, n, next, current);
    let dated = |n: &str| if branch == "hold" { carried(n) } else { ratio(n, next) };
    Schedule {
        boundary: next.clone(),
        numeraire: numeraire.clone(),
        wall: dated(wall),
        price: base::value(Quantity::AmountPerAct(c.frame.unit.clone()), price, next, next),
        floor: dated("3/37"),
        policy: match &c.controller.next_policy {
            NextPolicy::Carry => carried(&c.present.policy.number.0),
            NextPolicy::Announced(v) => v.clone(),
        },
        branch: key(7, branch),
        ideal: Ideal::Rational(dated(ideal)),
    }
}

fn policy_test(c: &Causes, allowed: bool) -> Comparison {
    Comparison::Tested(Tested {
        subject: None,
        left: exact(c.present.wall.clone()),
        relation: Relation::LessEqual,
        right: exact(c.present.policy.clone()),
        verdict: if allowed { Verdict::Pass } else { Verdict::Fail },
    })
}

fn verify_assessment(c: &Causes, assessment: &Assessment, allowed: bool) {
    let t = &c.frame.current;
    assert_eq!(assessment.policy, policy_test(c, allowed));
    let k = |n: &str| base::value(Quantity::Count, n, t, t);
    assert_eq!(
        assessment.capacity,
        Comparison::Tested(Tested {
            subject: None,
            left: exact(k("0")),
            relation: Relation::LessEqual,
            right: exact(c.present.capacity.clone()),
            verdict: Verdict::Pass
        })
    );
    let slack = match c.present.capacity.number.0.as_str() {
        "0" => "0",
        "4" => "4",
        "18446744073709551615" => "18446744073709551615",
        n => panic!("unlisted empty slack {n}"),
    };
    assert_eq!(assessment.slack, k(slack));
    let crate::epoch::values::AfterSolvency::Judged(admission) = &assessment.admission else {
        panic!("no solvency for the empty epoch");
    };
    assert_eq!(admission.mean, None);
    assert_eq!(admission.certificate, Comparison::Empty(Reason::NO_ACTS));
    assert_eq!(admission.headroom, exact(ratio("0", t)));
    assert_eq!(admission.stamp_sum, exact(ratio("0", t)));
    assert_eq!(admission.door, Comparison::Empty(Reason::NO_ACTS));
    assert_eq!(admission.solution.rung, ratio("1", t));
    compare_attempts(c, &admission.solution.attempts);
    assert_eq!(admission.solution.image, Image::Unique);
    assert!(zero(&admission.solution.width, t));
    assert_eq!(assessment.ledger, empty_ledger(c));
    assert!(assessment.solvency.is_empty() && assessment.balances.is_empty() && assessment.benchmarks.is_empty());
    assert!(admission.stamps.is_empty() && admission.safety.is_empty() && admission.thresholds.is_empty());
    let solution = &admission.solution;
    assert!(solution.cells.is_empty() && solution.sources.is_empty());
    assert!(solution.hulls.is_empty() && solution.standing.is_empty());
}
