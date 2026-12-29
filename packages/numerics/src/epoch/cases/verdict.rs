//! Answer columns (´alg:pnfirst:finish´).

use super::super::account::Receipt;
use super::*;
use Part::{Association, Declarations, Delivery};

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
    Hold,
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
        Why::NextPolicy => (Class::Impossible, Part::Delivery, "next policy"), // (´alg:pnfirst:hold´)
        Why::Hold => (Class::Unsupported, Part::Delivery, "hold"), // (´alg:pnfirst:hold´)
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
        let copy = e.class == Class::Binding && !field.starts_with("Record.");
        let name = if copy {
            format!("Record.causes.{field}")
        } else {
            field.to_owned()
        };
        let projection = if name.starts_with("Record.") {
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
    assert!(r.fresh && r.toolchain.is_none() && !r.implementation.is_empty() && !r.dependency.is_empty());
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
    assert_eq!(subject.profile, c.standing.identity);
}

fn fault(e: Expect, f: &Fault, r: &Receipt) {
    assert_eq!(f.operation, r.operation);
    assert_eq!(
        f.kind,
        if e.class == Class::Malformed {
            FaultKind::InvalidRequest
        } else {
            FaultKind::Unsupported
        }
    );
    location(e, f.place, f.predicate);
    if e.field.starts_with("Profile.masses[") && e.reason == "setting" {
        assert_eq!(f.witness, None, "{e:?}");
    }
    if f.operation == Operation::Check {
        assert_eq!(f.phase, super::super::account::Phase::Verification);
    }
    assert_eq!(f.phase, r.phase);
    assert_eq!(f.spent, r.usage);
    assert_eq!(f.child_work, r.child_work);
}
// A partial list may be empty (´tab:pnfirst:output´). Only reached parts can supply diagnostics.
fn diagnostics_at_stop(e: Expect, f: &Fault, diagnostics: &[Finding]) {
    for d in diagnostics {
        assert!(
            d.part != Part::Opening && d.part <= e.part,
            "diagnostic outside reached parts: {d:?}"
        );
        assert!(d.subject.is_none());
        if d.part == Part::Safety {
            // Without acts nobody's safety is at stake (´alg:pnfirst:finish´).
            assert_eq!((d.state, d.reason), (FindingState::Inapplicable, Some("no acts")));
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
            assert_eq!(d.reason, Some(f.predicate));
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
    match (&answer.result, e.class) {
        (Evaluation::Stopped(f, diagnostics), Class::Malformed | Class::Unsupported) => {
            fault(e, f, &answer.receipt);
            diagnostics_at_stop(e, f, diagnostics);
        }
        (Evaluation::Delivered(assessment, schedule, output), Class::Success) => {
            compare_output(c, output);
            compare_delivery(c, &assessment.ledger, schedule);
            verify_assessment(c, assessment, true);
        }
        (Evaluation::Rejected(assessment), Class::Policy) => verify_assessment(c, assessment, false),
        (Evaluation::Undelivered(assessment, b), Class::Impossible) => {
            verify_assessment(c, assessment, true);
            barrier(b);
        }
        _ => panic!("expected {e:?}, got {:?}", answer.result),
    }
}

pub(super) fn verify_check(c: &Causes, input: &Record, e: Expect, answer: &Reply<Judgment>) {
    receipt(c, &answer.receipt, Operation::Check);
    let judgment = &answer.result;
    // Opening precedes import. Refusals through binding reach Association (´alg:pnfirst:finish´).
    assert_eq!(judgment.reached, e.part, "{e:?}, {:?}", judgment.conclusion);
    match (&judgment.conclusion, e.class) {
        (Conclusion::Valid(ledger, standing, schedule), Class::Success) => {
            assert!(standing.is_empty(), "unexpected standing");
            compare_delivery(c, ledger, schedule);
            assert!(answer.receipt.phases[2].work > 0);
        }
        (Conclusion::Undelivered(b), Class::Impossible) => barrier(b),
        (Conclusion::NotEstablished(f), Class::Unsupported) => {
            fault(e, f, &answer.receipt);
            let deciding = judgment.findings.last().unwrap();
            assert_eq!(deciding.place, f.place);
            if e.field.starts_with("Profile.masses[") && e.reason == "setting" {
                assert_eq!(deciding.detail, None);
            }
        }
        (Conclusion::Invalid, Class::Malformed | Class::Defective | Class::Binding | Class::Excluded | Class::Policy) => {
            let last = judgment.findings.last().unwrap();
            location(e, last.place, last.reason.unwrap());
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
    let one = ratio("1", &input.causes.frame.current);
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
    let parts = [
        Association,
        Declarations,
        Ledger,
        Allocation,
        Attempts,
        Equilibrium,
        Capacity,
        Policy,
        Certificate,
        Safety,
        Door,
        Delivery,
    ];
    let reached = &parts[..=parts.iter().position(|part| *part == e.part).unwrap()];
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
    for &part in reached {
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
            if f.state == FindingState::Established {
                for item in &f.evidence {
                    if let Comparison::Tested(test) = item {
                        assert_ne!(test.verdict, Verdict::Fail, "{part:?}");
                    }
                }
            }
            if part == Safety {
                assert_eq!(f.state, FindingState::Inapplicable);
                assert_eq!(f.reason, Some("no acts"));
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
                    if e.reason == "hold" {
                        let lhs = match input.causes.present.wall.number.0.as_str() {
                            "1/10" => "19/200",
                            "61/703" => "61/740",
                            n => panic!("unexpected hold {n}"),
                        };
                        let current = &input.causes.frame.current;
                        let mut miss = passed(exact(ratio(lhs, current)), exact(ratio("3/37", current)));
                        let Comparison::Tested(proof) = &mut miss else {
                            unreachable!()
                        };
                        proof.verdict = Verdict::Fail;
                        assert!(evidence.contains(&miss), "missing failed lower bracket");
                    }
                }
                Class::Policy => assert!(evidence.contains(&policy_test(&input.causes, false))),
                Class::Impossible => {
                    let Conclusion::Undelivered(b) = &judgment.conclusion else {
                        unreachable!()
                    };
                    assert_eq!(last.reason, Some("next policy"));
                    assert_eq!(last.state, FindingState::Contradicted);
                    assert_eq!(last.evidence.last(), Some(&b.evidence));
                    delivery_evidence(&input.causes, false, &evidence);
                }
                Class::Excluded => exclusion(input, &evidence),
                _ => {}
            }
        } else {
            witnesses(input, part, &evidence);
            // Even a later gate failure retains this decision (´alg:pnfirst:attempt´).
            if part == Attempts && !evidence.iter().any(|entry| selection(entry, &input.attempts[0].mc)) {
                differences.push("missing selection on Attempts");
            }
        }
        rest = tail;
    }
    assert!(differences.is_empty(), "{differences:?}");
    assert!(rest.is_empty(), "finding in unvisited suffix");
}

fn empty(comparison: &Comparison) {
    assert!(matches!(comparison, Comparison::Empty("no acts" | "no authors")));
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
    let people: std::collections::BTreeMap<_, _> = c.entering.completed.iter().map(|row| (&row.actor, &row.amount)).collect();
    for (person, amount) in people {
        expected.push(holds(Some(person), amount, Relation::GreaterEqual, &zero_like(amount)));
    }
    let limit = &c.present.representation.limit;
    expected.push(holds(None, &zero_like(limit), Relation::LessEqual, limit));
    expected
}

fn witnesses(input: &Record, part: Part, evidence: &[Comparison]) {
    let c = &input.causes;
    let t = &c.frame.current;
    let count = |n: &str| exact(base::value(Quantity::Count, n, t, t));
    match part {
        Part::Declarations => declarations(c, evidence),
        Part::Attempts => attempt_evidence(input, evidence),
        Part::Door => assert_eq!(evidence, [Comparison::Empty("no acts")]),
        Part::Ledger | Part::Allocation | Part::Equilibrium => {
            assert_eq!(evidence.len(), 1);
            empty(&evidence[0]);
        }
        Part::Capacity => assert!(evidence.contains(&passed(count("0"), exact(c.present.capacity.clone())))),
        Part::Policy => assert!(evidence.contains(&policy_test(c, true))),
        Delivery => delivery_evidence(c, true, evidence),
        _ => {}
    }
}

fn exclusion(input: &Record, evidence: &[Comparison]) {
    let t = &input.causes.frame.current;
    let (low, high) = bounds(&input.attempts[0].mc);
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

pub(super) fn bounds(mc: &Support) -> (&Fraction, &Fraction) {
    match mc {
        Support::Range(b) => (&b.lower, &b.upper),
        Support::Exact(v) => (&v.number, &v.number),
    }
}

// One selected attempt, independent of the grouping of its two endpoints.
fn attempt_evidence(input: &Record, evidence: &[Comparison]) {
    let t = &input.causes.frame.current;
    let mc = &input.attempts[0].mc;
    let (low, high) = bounds(mc);
    let q = |x: &str| exact(ratio(x, t));
    assert!(evidence.contains(&passed(q(&low.0), q("0"))));
    assert!(evidence.contains(&passed(q("0"), q(&high.0))));
}

/// Everything that a delivery has compared: both ends of the hold, the error limit and the next policy, which can fail
/// (´alg:pnfirst:hold´).
pub(super) fn delivery_evidence(c: &Causes, admitted: bool, evidence: &[Comparison]) {
    let (broad_low, broad_high) = sound::brackets();
    let (low, high) = match c.present.wall.number.0.as_str() {
        "60/703" => ("3/37", "63/703"),
        n if n == sound::wide_wall() => (broad_low.as_str(), broad_high.as_str()),
        _ => ("57/740", "63/740"),
    };
    let t = &c.frame.current;
    let now = |n: &str| exact(ratio(n, t));
    let carried = |n: &Fraction| exact(base::value(Quantity::Ratio, &n.0, &c.frame.successor, t));
    let policy = match &c.controller.next_policy {
        NextPolicy::Carry => carried(&c.present.policy.number),
        NextPolicy::Announced(v) => exact(v.clone()),
    };
    let limit = &c.controller.next_representation.limit;
    let scheduled = Comparison::Tested(Tested {
        subject: None,
        left: carried(&c.present.wall.number),
        relation: Relation::LessEqual,
        right: policy,
        verdict: if admitted { Verdict::Pass } else { Verdict::Fail },
    });
    let expected = [
        passed(now(low), now("3/37")),
        passed(now("3/37"), now(high)),
        passed(exact(zero_like(limit)), exact(limit.clone())),
        scheduled,
    ];
    assert_eq!(evidence, expected, "delivery");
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

fn selection(comparison: &Comparison, mc: &Support) -> bool {
    let Comparison::Tested(test) = comparison else { return false };
    let (upper, t) = match mc {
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
        && (test.left == *mc || (zero(mc, t) && zero(&test.left, t)))
        && test.verdict == verdict
}

// Inequalities keep the order of the guide, a failed equality shows the supplied operand first (´conv:pnfirst:comparisons´).
fn failed_declaration(c: &Causes, e: Expect, evidence: &[Comparison]) {
    let t = &c.frame.current;
    let next = &c.frame.successor;
    let price = |number: &str| amount_per_act(c, number, t);
    let (left, relation, right) = match (e.field, e.reason) {
        ("Present.u" | "Controller.next-u", "positive") => {
            let (given, at) = if e.field == "Present.u" {
                (&c.present.numeraire.number.0, t)
            } else {
                (&c.controller.next_numeraire.number.0, next)
            };
            assert!(matches!(given.as_str(), "0" | "-1"));
            (amount_per_act(c, given, at), Relation::Greater, amount_per_act(c, "0", at))
        }
        ("Present.w", "below floor") => (exact(ratio("3/37", t)), Relation::LessEqual, exact(ratio("2/37", t))),
        ("Controller.floor", "floor") => (exact(ratio("2/37", t)), Relation::GreaterEqual, exact(ratio("3/37", t))),
        (_, "zero limit") => {
            let (representation, at) = match e.field {
                "Present.representation.limit" => (&c.present.representation, t),
                "Controller.next-representation.limit" => (&c.controller.next_representation, next),
                field => panic!("unlisted limit {field}"),
            };
            let limit = |n: &str| match representation.metric {
                Metric::Wall => exact(ratio(n, at)),
                Metric::Price => amount_per_act(c, n, at),
            };
            let (n, op) = match representation.limit.number.0.as_str() {
                "1/100" => ("1/100", Relation::LessEqual),
                "-1/100" => ("-1/100", Relation::GreaterEqual),
                n => panic!("unlisted limit {n}"),
            };
            (limit(n), op, limit("0"))
        }
        ("Present.price", "price") => {
            let tiny = wide_denominator();
            if matches!(&c.present.price, PriceForm::Supplied(v) if v.number == tiny) {
                (price(&tiny.0), Relation::GreaterEqual, price("3/37"))
            } else {
                (price("4/37"), Relation::LessEqual, price("3/37"))
            }
        }
        _ => return,
    };
    let failed = Comparison::Tested(Tested {
        subject: None,
        left,
        relation,
        right,
        verdict: Verdict::Fail,
    });
    assert_eq!(evidence.last(), Some(&failed), "failed declaration");
}

fn barrier(b: &Barrier) {
    assert_eq!(b.predicate, "next policy");
    let Comparison::Tested(t) = &b.evidence else {
        panic!("no pair")
    };
    assert_eq!(t.verdict, Verdict::Fail);
    assert_eq!(t.relation, Relation::LessEqual);
    let s = key(0, "1");
    assert_eq!(t.left, exact(base::value(Quantity::Ratio, "3/37", &s, &key(0, "0"))));
    assert_eq!(t.right, exact(ratio("1/20", &s)));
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

    assert!(zero(&attempts[0].mc, t));
}
fn compare_output(c: &Causes, output: &Record) {
    compare_attempts(c, &output.attempts);
    let mut expected = record(c);
    // Quantity, both dates, both endpoints and the rung were checked above.
    expected.attempts.clone_from(&output.attempts);
    assert_eq!(*output, expected);
}

fn compare_delivery(c: &Causes, ledger: &Ledger, schedule: &Schedule) {
    let current = &c.frame.current;
    let next = &c.frame.successor;
    let zero = base::value(Quantity::Amount(c.frame.unit.clone()), "0", current, current);
    assert_eq!(
        *ledger,
        Ledger {
            acts: Vec::new(),
            authors: Vec::new(),
            total: crate::epoch::values::Columns {
                prior_gross: zero.clone(),
                prior_debit: zero.clone(),
                prior_count: base::value(Quantity::Count, "0", current, current),
                residual: zero.clone(),
                increment: zero.clone(),
                added: base::value(Quantity::Count, "0", current, current),
                charge: zero.clone(),
                gross: zero.clone(),
                debit: zero.clone(),
                balance: zero.clone(),
                count: base::value(Quantity::Count, "0", current, current),
            },
        }
    );
    let carried = |n: &str| base::value(Quantity::Ratio, n, next, current);
    let here = |n: &str| base::value(Quantity::AmountPerAct(c.frame.unit.clone()), n, next, next);
    let (price, wall) = match c.present.wall.number.0.as_str() {
        "60/703" => ("60/703", "60/703"),
        n if n == sound::wide_wall() => (n, n),
        _ if c.controller.next_numeraire.number.0 == "2" => ("6/37", "3/37"),
        _ => ("3/37", "3/37"),
    };
    let policy = match &c.controller.next_policy {
        NextPolicy::Carry => carried(&c.present.policy.number.0),
        NextPolicy::Announced(v) => v.clone(),
    };
    assert_eq!(
        *schedule,
        Schedule {
            boundary: next.clone(),
            numeraire: c.controller.next_numeraire.clone(),
            wall: carried(wall),
            price: here(price),
            floor: carried("3/37"),
            policy,
            branch: key(7, "hold"),
            ideal: carried(wall)
        }
    );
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
    let crate::epoch::values::AfterSolvency::Judged(after) = &assessment.after else {
        panic!("no solvency for the empty epoch");
    };
    assert_eq!(after.mean, None);
    empty(&after.certificate);
    assert_eq!(after.headroom, ratio("0", t));
    assert_eq!(after.stamp_sum, ratio("0", t));
    assert_eq!(after.door, Comparison::Empty("no acts"));
    assert_eq!(after.solution.rung, ratio("1", t));
    compare_attempts(c, &after.solution.attempts);
    assert_eq!(after.solution.image, Image::Unique);
    assert!(zero(&after.solution.width, t));
}
