//! Producer controls for refusal priority and exact-operation fault places.

use super::*;
use crate::epoch::fixtures::empty_causes;

fn limits() -> Limits {
    Limits {
        read: 1_000_000,
        storage: 1_000_000,
        work: 1_000_000,
    }
}

fn fault(causes: &Causes) -> Fault {
    fault_with_limits(causes, limits())
}

fn fault_with_limits(causes: &Causes, budget: Limits) -> Fault {
    match run(causes, budget).result {
        Evaluation::Stopped(fault, _) => fault,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Claim: Value faults and missing rule rows precede a missing family in their own steps.
/// Evidence: Repairing each earlier defect exposes the missing Registration row.
/// ´claim:pnfirst:evaluate-family-order´
/// ´test:unit:evaluate-family-order´
#[test]
fn evaluate_family_order() {
    let mut causes = empty_causes();
    causes.standing.families.retain(|family| family.bytes != b"Registration");
    causes.present.wall.number.0 = "2/2".into();
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!((stopped.predicate, stopped.place.field), ("spelling", "Present.w"));

    causes.present.wall.number.0 = "1".repeat(2471);
    let stopped = fault(&causes);
    assert_eq!(stopped.kind, FaultKind::Unsupported);
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Present.w"));

    causes.present.wall.number.0 = "3/37".into();
    causes.controller.rules.retain(|rule| rule.name.bytes != b"deadband");
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("missing", "Controller.rules[deadband]")
    );

    causes.controller.rules = empty_causes().controller.rules;
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("missing", "Profile.clips[Registration]")
    );
}

/// Claim: The supplied order of maps does not change an admitted empty epoch.
/// Evidence: Distinct domain rows and all six map lists are reversed independently of the fixture.
/// ´claim:pnfirst:evaluate-map-order´
/// ´test:unit:evaluate-map-order´
#[test]
fn evaluate_map_order() {
    let mut causes = empty_causes();
    let mut second_weight = causes.standing.weights[0].clone();
    second_weight.name.bytes = b"Y".to_vec();
    causes.standing.weights.push(second_weight);
    causes.standing.masses[1].domain.bytes = b"Y".to_vec();
    causes.standing.families.reverse();
    causes.standing.coordinates.reverse();
    causes.standing.masses.reverse();
    causes.standing.weights.reverse();
    causes.controller.rules.reverse();
    causes.standing.thresholds.reverse();
    assert!(matches!(run(&causes, limits()).result, Evaluation::Delivered(..)));
}

/// Claim: A held-wall size stop names the wall and a next-price stop names its numeraire.
/// Evidence: The wall's exact difference and the next price's exact product exceed a component bound.
/// ´claim:pnfirst:evaluate-size-places´
/// ´test:unit:evaluate-size-places´
#[test]
fn evaluate_size_places() {
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let wall = format!("{}09/1{}1", &"081".repeat(410)[1..], "0".repeat(1231));
    let mut causes = empty_causes();
    causes.present.wall.number.0 = wall.clone();
    let PriceForm::Supplied(price) = &mut causes.present.price else {
        panic!("the fixture has a price")
    };
    price.number.0 = wall;
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::Unsupported);
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Present.w"));
    assert_eq!(stopped.phase, Phase::Production);

    let mut causes = empty_causes();
    causes.controller.next_numeraire.number.0 = format!("1/1{}1", "0".repeat(1232));
    let stopped = fault_with_limits(&causes, budget);
    assert!(matches!(stopped.kind, FaultKind::Unsupported));
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Controller.next-u"));
    assert_eq!(stopped.phase, Phase::Production);
}

/// Claim: A proved representation defect precedes a present-price product that cannot fit.
/// Evidence: Each representation's nonzero limit refuses before the oversized product.
/// ´claim:pnfirst:evaluate-representation-priority´
/// ´test:unit:evaluate-representation-priority´
#[test]
fn evaluate_representation_priority() {
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let mut causes = empty_causes();
    causes.present.numeraire.number.0 = format!("1/1{}1", "0".repeat(1232));
    causes.present.representation.limit.number.0 = "1".into();
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::InvalidRequest);
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("zero limit", "Present.representation.limit")
    );

    causes.present.representation.limit.number.0 = "0".into();
    causes.controller.next_representation.limit.number.0 = "1".into();
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::InvalidRequest);
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("zero limit", "Controller.next-representation.limit")
    );
}

/// Claim: Ledger rows and stamps follow their own keys through a profile update.
/// Evidence: The first act belongs to B. Only A writes again, with and without funds.
/// ´claim:pnfirst:evaluate-registration-joins´
/// ´test:unit:evaluate-registration-joins´
#[test]
fn evaluate_registration_joins() {
    use crate::epoch::fixtures::{fraction, key, value};
    let mut c = empty_causes();
    let now = &c.frame.current;
    for (writer, id, target, number) in [("B", "a", "PB", "40/37"), ("A", "b", "PA", "80/37")] {
        let author = key(Key::ACTOR, writer);
        let profile = key(Key::PROFILE, target);
        let identity = key(Key::ACT, id);
        c.frame.anchors.push(Anchor {
            actor: author.clone(),
            profile: profile.clone(),
            registration: identity.clone(),
        });
        c.entering.completed.push(Completed {
            actor: author.clone(),
            amount: value(Quantity::Amount(c.frame.unit.clone()), number, now, now),
        });
        c.entering.current.push(Act {
            identity,
            source: author.clone(),
            author,
            family: key(Key::DECLARATION, "Registration"),
            target: profile.clone(),
            incidence: vec![Incidence {
                role: key(Key::ROLE, "Binary"),
                endpoint: profile,
                position: 0,
            }],
            mandatory: vec![],
            contextual: vec![],
            act_references: vec![],
            profile_references: vec![],
            completion: Completion::Complete(now.clone()),
        });
    }
    c.frame.anchors.reverse();
    let Evaluation::Delivered(answer, _, _) = run(&c, limits()).result else {
        panic!("two funded authors")
    };
    let AfterSolvency::Judged(admission) = answer.after else {
        panic!("both are solvent")
    };
    assert_eq!(answer.ledger.authors[0].columns.balance.number.0, "77/37");
    assert_eq!(answer.ledger.authors[1].columns.balance.number.0, "1");
    assert_eq!(admission.stamp_sum.number.0, "114/37");
    assert_eq!(admission.mean.unwrap().number.0, "57/37");
    assert_eq!(admission.headroom.number.0, "77/37");
    assert_eq!(answer.benchmarks[0].door.number.0, "43/74");
    let mut update = c.entering.current[1].clone();
    update.act_references.push(update.identity.clone());
    update.identity = key(Key::ACT, "c");
    c.entering.current.push(update);
    let Evaluation::Delivered(answer, _, _) = run(&c, limits()).result else {
        panic!("funded update")
    };
    let AfterSolvency::Judged(admission) = answer.after else {
        panic!("both are solvent")
    };
    assert_eq!(admission.solution.sources[0].home.number.0, "3");
    assert_eq!(admission.stamp_sum.number.0, "3");
    assert_eq!(admission.solution.cells.len(), 3);

    c.entering.completed[1].amount.number = fraction("2/37");
    let Evaluation::Rejected(answer) = run(&c, limits()).result else {
        panic!("the update overdraws A")
    };
    assert_eq!(answer.after, AfterSolvency::Inapplicable);
    assert_eq!(answer.ledger.total.added.number.0, "3");
    assert_eq!(answer.benchmarks.len(), 2);
    assert_eq!(answer.slack.number.0, "1");
}

/// Claim: Equal weighted rates enter the sum in Actor key order.
/// Evidence: The three products include two equal fractions on either side of a smaller one.
/// ´claim:pnfirst:evaluate-stamp-ties´
/// ´test:unit:evaluate-stamp-ties´
#[test]
fn evaluate_stamp_ties() -> Result<(), Fault> {
    use crate::epoch::fixtures::key;
    let mut account = Account::new(Operation::Evaluate, limits());
    account.open()?;
    let loc = place(Input, CURRENT);
    let first = key(Key::ACTOR, "A");
    let second = key(Key::ACTOR, "B");
    let third = key(Key::ACTOR, "C");
    let mut terms = [
        Term {
            actor: &first,
            product: literal(&mut account, loc, "2")?,
        },
        Term {
            actor: &third,
            product: literal(&mut account, loc, "1")?,
        },
        Term {
            actor: &second,
            product: literal(&mut account, loc, "2")?,
        },
    ];
    let sum = stamp_sum(&mut account, &mut terms, loc)?;
    assert_eq!(sum.text(), "5");
    assert_eq!(terms.map(|term| term.actor), [&third, &first, &second]);
    Ok(())
}
