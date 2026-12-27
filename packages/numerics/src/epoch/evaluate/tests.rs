//! Producer controls for the Value walk and exact-operation fault places.

use super::*;
use crate::epoch::fixtures::empty_causes;
use std::collections::HashSet;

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

/// Claim: The shared walk reaches each supplied Value of the empty epoch once.
/// Evidence: Six present, seven controller and fifteen Profile Values have distinct addresses.
/// ´claim:pnfirst:evaluate-value-walk´
/// ´test:unit:evaluate-value-walk´
#[test]
fn evaluate_value_walk() {
    let causes = empty_causes();
    let mut addresses = HashSet::new();
    let per_act = Quantity::AmountPerAct(causes.frame.unit.clone());
    each_value(&causes, &per_act, |_, value, _, _| {
        assert!(addresses.insert(std::ptr::from_ref(value)));
        Ok(())
    })
    .unwrap();
    assert_eq!(addresses.len(), 28);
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
