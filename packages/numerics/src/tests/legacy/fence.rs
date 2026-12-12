//! Frozen width fence and receiving replay controls.
//! (´tab:pnlegacy:tests´)

use super::{fixtures, oracle::Fraction};
use crate::{
    backend,
    evidence::{
        legacy_input::FrozenState,
        preparation_procedure::Procedure,
        primitive::{Goal, Node, Outcome, Query, Range},
        solve::{AttemptStop, Completion, Precision, validate_evidence},
    },
    legacy::{
        bound::BoundProcedure,
        conserved,
        fence::{self, Error, Search},
    },
};
use nrz_cas::limits::Limits;

fn bound(state: &FrozenState, procedure: Procedure) -> BoundProcedure<'_> {
    BoundProcedure::new(state, procedure, Limits::default()).unwrap()
}

fn search(state: &FrozenState, procedure: &Procedure) -> Search {
    fence::search(&bound(state, procedure.clone()), None).unwrap()
}

fn check_depth_fence() {
    for (name, expected) in [("depths-[\"third\", \"rest\"]", "5/3"), ("depths-[\"one\", \"zero\"]", "1")] {
        let state = fixtures::case(name);
        let procedure = fixtures::fence_procedure(&state);
        let result = search(&state, &procedure);
        let first = &result.evidence.primitives[0].query;
        assert_eq!(first.nodes[first.target - 1], Node::Rational(expected.into()));
        validate_evidence(&procedure, &result.evidence, Limits::default()).unwrap();
    }
}

fn check_width_factor(state: &FrozenState, result: &Search) {
    let expected = state.view().support.ranges.values().fold(Fraction(0, 1), |old, range| {
        let width = Fraction::parse(&range.maximum).minus(Fraction::parse(&range.minimum));
        if width.order(old).is_gt() { width } else { old }
    });
    for record in &result.evidence.primitives {
        let Node::Rational(width) = &record.query.nodes[record.query.target - 3] else {
            panic!("fence must retain its width factor");
        };
        assert_eq!(Fraction::parse(width), expected);
    }
}

fn check_fence_comparison(procedure: &Procedure) {
    for (value, expected) in [("1", Outcome::Pass), ("0", Outcome::Pass), ("2", Outcome::Fail)] {
        let query = Query {
            coordinates: vec![],
            nodes: vec![Node::Rational(value.into())],
            target: 0,
            goal: Goal::AtMost("1".into()),
        };
        let result = backend::evaluate(&procedure.core(), &query, None).unwrap();
        assert_eq!(result.outcome, expected);
        let replay = backend::replay(&procedure.core(), &query, result.attachment.as_ref().unwrap(), None).unwrap();
        assert_eq!(result.bounds, replay.bounds);
    }
}

fn check_fence_replay(state: &FrozenState, procedure: &Procedure, result: &Search) {
    let bound = bound(state, procedure.clone());
    for attempt in &result.evidence.attempts {
        for index in &attempt.primitives {
            let record = &result.evidence.primitives[*index];
            let checked = fence::replay(&bound, &attempt.rung, record).unwrap();
            assert_eq!(checked.bounds, record.evidence.bounds);
        }
    }
    let record = &result.evidence.primitives[0];
    for case in [2, 0, 1] {
        let mut changed = record.clone();
        match case {
            0 => changed.query.nodes[record.query.target - 3] = Node::Rational("7".into()),
            1 => changed.query.nodes[record.query.target - 1] = Node::Rational("7".into()),
            _ => {
                changed.query.coordinates[0] = Range {
                    lower: "3".into(),
                    upper: "3".into(),
                }
            }
        }
        assert_ne!(changed.query, record.query, "mutation {case} must change scope");
        let mut policy = procedure.clone();
        policy.enclosure.as_mut().unwrap().refinement.precision = record.precision;
        changed.evidence = backend::evaluate(&policy.core(), &changed.query, None).unwrap();
        assert!(changed.evidence.attachment.is_some());
        assert!(matches!(
            fence::replay(&bound, &result.evidence.attempts[0].rung, &changed),
            Err(Error::Profile)
        ));
        changed.query = record.query.clone();
        assert!(
            matches!(
                fence::replay(&bound, &result.evidence.attempts[0].rung, &changed),
                Err(Error::Numeric(_))
            ),
            "case {case}"
        );
    }
}

/// Claim: Frozen support and first-pass questions retain depth, width and scope.
/// ´claim:pnlegacy:legacy-fence-shapes´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `fence_shapes`.
/// ´test:crate:legacy-fence-shapes´
#[test]
fn legacy_fence_shapes() {
    let left = fixtures::case("fence-4");
    let right = fixtures::case("fence-1");
    let third = fixtures::case("fence-9");
    assert_ne!(left.view().base, right.view().base);
    assert_eq!(left.view().support.ranges, right.view().support.ranges);
    let procedure = fixtures::fence_procedure(&left);
    check_depth_fence();
    check_fence_comparison(&procedure);
    let a = search(&left, &procedure);
    let b = search(&right, &fixtures::fence_procedure(&right));
    assert_eq!(a, b);
    assert_eq!(a, search(&third, &fixtures::fence_procedure(&third)));
    check_width_factor(&left, &a);
    check_fence_replay(&left, &procedure, &a);
    assert!(
        a.evidence
            .attempts
            .iter()
            .any(|attempt| attempt.completion == Completion::Fail)
    );
    assert!(a.selected.is_some());
    validate_evidence(&procedure, &a.evidence, Limits::default()).unwrap();
    for record in &a.evidence.primitives {
        let mut policy = procedure.clone();
        policy.enclosure.as_mut().unwrap().refinement.precision = record.precision;
        let replay = backend::replay(
            &policy.core(),
            &record.query,
            record.evidence.attachment.as_ref().unwrap(),
            None,
        )
        .unwrap();
        assert_eq!(replay.bounds, record.evidence.bounds);
    }
    assert!(
        backend::replay(
            &procedure.core(),
            &a.evidence.primitives[1].query,
            a.evidence.primitives[0].evidence.attachment.as_ref().unwrap(),
            None
        )
        .is_err()
    );
    for name in ["state", "anchor-empty"] {
        let state = fixtures::case(name);
        let before = state.view().clone();
        let procedure = fixtures::fence_procedure(&state);
        let got = search(&state, &procedure);
        assert_eq!(got.selected, Some("1".into()));
        assert_eq!(got.evidence.attempts[0].work, 0);
        assert_eq!(got.evidence.attempts[0].margined_fence.lower, "0");
        assert_eq!(got.evidence.attempts[0].margined_fence.upper, "0");
        assert_eq!(state.view(), &before);
    }
    let mut anchor = procedure.clone();
    anchor.grid = vec!["0".into()];
    let got = search(&left, &anchor);
    assert_eq!(got.selected, Some("0".into()));
    assert_eq!(got.evidence.primitives.len(), 0);
    for case in 0..3 {
        let mut bad = procedure.clone();
        let profile = bad.fence.as_mut().unwrap();
        match case {
            0 => profile.inverse_wall = true,
            1 => profile.shape.swap(0, 3),
            _ => profile.bleed_squared = "zero".into(),
        }
        assert!(fence::search(&bound(&left, bad), None).is_err());
    }
}

/// Claim: Declared precision order and Work-limited attempts retain the selected rung and fault.
/// ´claim:pnlegacy:legacy-fence-refinement´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `fence_refinement`.
/// ´test:crate:legacy-fence-refinement´
#[test]
fn legacy_fence_refinement() {
    let state = fixtures::case("fence-1");
    let mut procedure = fixtures::fence_procedure(&state);
    let preliminary = search(&state, &procedure);
    let first = &preliminary.evidence.primitives[0];
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    let bounds = first.evidence.bounds.as_ref().unwrap();
    let middle = bounds
        .lower()
        .add(bounds.upper(), &mut budget)
        .unwrap()
        .div(&nrz_cas::Rational::parse("2", &mut budget).unwrap(), &mut budget)
        .unwrap();
    let rung = nrz_cas::Rational::parse("1", &mut budget)
        .unwrap()
        .div(&middle, &mut budget)
        .unwrap()
        .exact_string(&mut budget)
        .unwrap();
    procedure.grid = vec![rung, "0".into()];
    procedure.precision = Precision::AbsoluteWidthBits(vec![4]);
    let first = search(&state, &procedure);
    assert_eq!(first.evidence.attempts[0].completion, Completion::Indecisive);
    assert_eq!(first.evidence.attempts[0].stop, AttemptStop::PrecisionSequenceExhausted);
    assert_eq!(first.selected, Some("0".into()));
    validate_evidence(&procedure, &first.evidence, Limits::default()).unwrap();
    let mut capped = procedure.clone();
    capped.endpoint_grid = "1/16".into();
    capped.precision = Precision::AbsoluteWidthBits(vec![4, 8]);
    capped.maximum_work = first.evidence.attempts[0].work + 1_000_000;
    let cap = capped.maximum_work;
    let policy = capped.enclosure.as_mut().unwrap();
    policy.store.work = cap;
    policy.operation.work = cap;
    let limited = search(&state, &capped);
    assert_eq!(limited.evidence.attempts[0].stop, AttemptStop::WorkLimit);
    assert!(limited.evidence.attempts[0].work < cap);
    assert_eq!(limited.selected, Some("0".into()));
    validate_evidence(&capped, &limited.evidence, Limits::default()).unwrap();
    let mut alternate = capped.clone();
    alternate.enclosure.as_mut().unwrap().refinement.precision = 8;
    assert_eq!(search(&state, &alternate), limited);
    let bound = bound(&state, capped);
    assert!(conserved::solve(&bound, &limited).is_ok());
    for field in 0..3 {
        let mut changed = limited.clone();
        let fault = changed
            .evidence
            .primitives
            .iter_mut()
            .find_map(|primitive| primitive.evidence.resource_fault.as_mut())
            .unwrap();
        match field {
            0 => fault.operation.push_str(" altered"),
            1 => fault.logical_id = Some(fault.logical_id.unwrap_or(0) + 1),
            _ => {
                fault.kind = nrz_cas::FaultKind::Invalid(nrz_cas::InvalidCode::UnsupportedCertificate);
            }
        }
        assert_ne!(changed, limited);
        assert!(conserved::solve(&bound, &changed).is_err());
    }
    let interrupted = fence::search(&bound, Some(0)).unwrap();
    assert_eq!(interrupted.operational_stop, Some(Outcome::Interrupted));
    assert!(interrupted.selected.is_none());
}

/// Claim: A zero width or rung does not bypass procedure, wall, shape or reference-bleed checks.
/// ´claim:pnlegacy:cap-before-shortcut´
/// ´test:crate:legacy-cap-before-shortcut´
#[test]
fn legacy_cap_before_shortcut() {
    let state = fixtures::case("state");
    let p = fixtures::fence_procedure(&state);
    let ordinary = search(&state, &p);
    assert_eq!(ordinary.selected.as_deref(), Some("1"));
    assert_eq!(ordinary.evidence.attempts[0].work, 0);
    let mut zero = p.clone();
    zero.grid = vec!["0".into()];
    let at_zero = search(&state, &zero);
    assert_eq!(at_zero.selected.as_deref(), Some("0"));
    assert_eq!(at_zero.evidence.attempts[0].work, 0);
    let mut invalid = p.clone();
    invalid.maximum_work = 0;
    assert!(BoundProcedure::new(&state, invalid, Limits::default()).is_err());
    for wall in ["0", "-1"] {
        let mut changed = state.clone();
        changed.last_wall = Some(wall.into());
        assert!(
            matches!(
                BoundProcedure::new(&changed, p.clone(), Limits::default()),
                Err(crate::legacy::bound::ProcedureError::WallRange)
            ),
            "wall {wall}"
        );
    }
    let mut changed = p.clone();
    changed.fence.as_mut().unwrap().shape.clear();
    assert!(fence::search(&bound(&state, changed), None).is_err());
    let mut changed = p;
    changed.fence.as_mut().unwrap().bleed_squared = "zero".into();
    assert!(fence::search(&bound(&state, changed), None).is_err());
}

/// Claim: Fence replay binds the original expression, coordinate, rung, precision and attachment.
/// ´claim:pnlegacy:legacy-proof-epoch-scope´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `proof_epoch_scope`.
/// ´test:crate:legacy-proof-epoch-scope´
#[test]
fn legacy_proof_epoch_scope() {
    let state = fixtures::case("fence-1");
    let mut p = fixtures::fence_procedure(&state);
    p.grid = vec!["1".into(), "0".into()];
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    let original = bound(&state, p.clone());
    let made = fence::search(&original, None).unwrap();
    let rung = &made.evidence.attempts[0].rung;
    let record = &made.evidence.primitives[0];
    fence::replay(&original, rung, record).unwrap();
    for case in [1, 0] {
        let mut changed = record.clone();
        match case {
            0 => changed.query.nodes[record.query.target - 1] = Node::Rational("7".into()),
            _ => {
                changed.query.coordinates[0] = Range {
                    lower: "3".into(),
                    upper: "3".into(),
                }
            }
        }
        let mut policy = p.clone();
        policy.enclosure.as_mut().unwrap().refinement.precision = record.precision;
        changed.evidence = backend::evaluate(&policy.core(), &changed.query, None).unwrap();
        assert!(changed.evidence.attachment.is_some());
        assert!(
            matches!(fence::replay(&original, rung, &changed), Err(Error::Profile)),
            "changed question or domain {case}"
        );
    }
    assert!(
        matches!(fence::replay(&original, "0", record), Err(Error::Profile)),
        "changed declared rung"
    );
    let mut other = p.clone();
    other.grid = vec!["1/3".into(), "0".into()];
    let other_bound = bound(&state, other);
    let other_made = fence::search(&other_bound, None).unwrap();
    let other_record = &other_made.evidence.primitives[0];
    fence::replay(&other_bound, "1/3", other_record).unwrap();
    assert!(
        matches!(fence::replay(&original, "1/3", other_record), Err(Error::Profile)),
        "undeclared rung"
    );
    let mut other = p;
    other.precision = Precision::AbsoluteWidthBits(vec![5]);
    other.enclosure.as_mut().unwrap().refinement.precision = 5;
    let other_bound = bound(&state, other);
    let other_made = fence::search(&other_bound, None).unwrap();
    let other_record = &other_made.evidence.primitives[0];
    fence::replay(&other_bound, rung, other_record).unwrap();
    assert_eq!(other_record.precision, 5);
    assert!(
        matches!(fence::replay(&original, rung, other_record), Err(Error::Profile)),
        "undeclared precision"
    );
    let mut missing = record.clone();
    missing.evidence.attachment = None;
    assert!(
        matches!(fence::replay(&original, rung, &missing), Err(Error::Profile)),
        "missing attachment"
    );
}
