//! Selected numerical preparation controls.
//! (´tab:pnprep:test-source´)

use super::*;
use crate::evidence::{
    controller::{Delivery, Inputs, Relation, Verdict},
    numerics::Floor,
};
use crate::preparation::controller as kernel;

fn value(id: NumberId) -> String {
    id.value().into()
}
fn bits(id: NumberId) -> u32 {
    u32::try_from(id.integer()).unwrap()
}
fn published(key: &str) -> String {
    super::fixtures::published(key).to_owned()
}

pub(crate) fn input() -> Inputs {
    Inputs {
        width: published("fixture.wall.width"),
        empty_live_domain: false,
        accepted_rung: "1".into(),
        cumulative_tilt: value(NumberId::ControllerTestCharteredTilt),
        bleed_squared: published("const.activation.eta_sq"),
        previous: value(NumberId::ControllerTestPrevious),
        floor: Floor::RationalThreeThirtySevenths,
        absolute_cap: published("const.epoch.step_abs"),
        relative_cap: published("const.epoch.step_rel"),
        deadband: published("const.epoch.deadband"),
        bracket: range(
            NumberId::ControllerTestBracketLower.value(),
            NumberId::ControllerTestBracketUpper.value(),
        ),
        stopping_width: value(NumberId::ControllerTestStoppingWidth),
        maximum_steps: NumberId::ControllerTestSteps.integer(),
        maximum_work: NumberId::ControllerTestWork.integer(),
        maximum_replay_work: NumberId::ControllerTestWork.integer(),
        delivery: Delivery::Grid {
            quantum: value(NumberId::ControllerTestQuantum),
            maximum_error: value(NumberId::ControllerTestError),
        },
    }
}
pub(crate) fn policy(precision: u32) -> Procedure {
    let mut p = verification_policy();
    p.precision = Precision::AbsoluteWidthBits(vec![precision]);
    let e = p.enclosure.as_mut().unwrap();
    e.refinement.precision = precision;
    e.operation.work = NumberId::ControllerTestWork.integer();
    e.store.work = e.operation.work;
    p
}
fn checked(p: &Procedure, i: &Inputs) -> crate::evidence::controller::Record {
    let r = kernel::evaluate(p, i, None).unwrap();
    assert_eq!(kernel::replay(p, i, None, &r).unwrap(), r);
    r.record
}
fn rational(x: &str, b: &mut nrz_cas::limits::Budget) -> nrz_cas::Rational {
    nrz_cas::Rational::parse(x, b).unwrap()
}

/// Claim: Controller replay refuses each independently changed multi-valued procedure field before evaluation, while its sole equality variant remains exhaustively named and the backend projection preserves the six original numerical fields.
/// ´claim:pnprep:preparation-procedure-identity´
/// ´test:crate:preparation-procedure-identity´
#[test]
fn preparation_procedure_identity() {
    let procedure = policy(bits(NumberId::ControllerTestScopePrecision));
    let mut inputs = input();
    inputs.width = "0".into();
    inputs.delivery = Delivery::ExactRational;
    inputs.previous = wall_floor_rational();
    inputs.deadband = "0".into();
    let record = checked(&procedure, &inputs);

    let core = procedure.core();
    assert_eq!(core.backend, procedure.backend);
    assert_eq!(core.primitives, procedure.primitives);
    assert_eq!(core.precision, procedure.precision);
    assert_eq!(core.maximum_work, procedure.maximum_work);
    assert_eq!(core.maximum_iterations, procedure.maximum_iterations);
    assert_eq!(core.enclosure, procedure.enclosure);
    match &record.procedure.equality {
        Equality::ExactRationalOnly => {}
    }

    let mut unevaluable = inputs.clone();
    unevaluable.maximum_steps = 0;
    let mut supplied = record.clone();
    supplied.inputs = unevaluable.clone();
    assert!(matches!(
        kernel::replay(&procedure, &unevaluable, None, &supplied),
        Err(kernel::Error::Declaration)
    ));

    for field in 0..15 {
        let mut changed = supplied.clone();
        let p = &mut changed.procedure;
        match field {
            0 => p.edition.2 += 1,
            1 => p.boundary += 1,
            2 => p.name.push_str("-changed"),
            3 => p.backend = "other-backend".into(),
            4 => {
                p.primitives.remove(&Primitive::Power);
            }
            5 => p.precision = Precision::AbsoluteWidthBits(vec![8]),
            6 => p.grid.push("1/2".into()),
            7 => p.margin = "6/5".into(),
            8 => p.maximum_work += 1,
            9 => p.maximum_solve_work += 1,
            10 => p.maximum_replay_work += 1,
            11 => p.maximum_iterations += 1,
            12 => p.endpoint_grid = "1/32".into(),
            13 => p.enclosure = None,
            14 => {
                p.fence = Some(crate::evidence::preparation_procedure::FenceProfile {
                    bleed_squared: "1/400".into(),
                    shape: vec!["1".into()],
                    inverse_wall: false,
                });
            }
            _ => unreachable!(),
        }
        assert_ne!(*p, procedure, "field {field}");
        assert!(
            matches!(
                kernel::replay(&procedure, &unevaluable, None, &changed),
                Err(kernel::Error::Evidence)
            ),
            "field {field}"
        );
    }
}

/// Claim: The finite canonical-controller fixtures retain separate floor, deadband, direction and cap decisions, exact equality controls, signed updates and zero-width empty-domain behavior, with independent replay; they establish no schedule activation or admission guarantee.
/// ´claim:pnprep:controller-branches´
/// Source provenance: `packages/graph/tests/numeric/controller.rs` at 62a35947, ´´claim:numerics:controller-branches-retain-ordered-comparisons´´ and ´´test:integration:controller-branches´´.
/// ´test:crate:controller-branches´
#[test]
fn controller_branches() {
    let procedure = policy(bits(NumberId::ControllerTestScopePrecision));
    let mut inputs = input();
    inputs.width = "0".into();
    inputs.delivery = Delivery::ExactRational;
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    // Complete scalar inputs arrive in deliberately reversed scenario order.
    for case in (0..4).rev() {
        let mut scenario = inputs.clone();
        match case {
            0 => {
                scenario.previous = wall_floor_rational();
                scenario.deadband = "0".into();
            }
            1 => {
                scenario.previous = value(NumberId::ControllerTestDeadbandEqualityPrevious);
                scenario.deadband = value(NumberId::ControllerTestDeadbandEquality);
            }
            2 => {
                scenario.previous = value(NumberId::ControllerTestDeadbandEqualityPrevious);
                scenario.deadband = value(NumberId::ControllerTestCapRelease);
                scenario.absolute_cap = value(NumberId::ControllerTestCapEquality);
                scenario.relative_cap = value(NumberId::ControllerTestDeadbandEquality);
            }
            _ => {
                scenario.previous = value(NumberId::ControllerTestCapPrevious);
            }
        }
        let record = checked(&procedure, &scenario);
        assert_eq!(record.verdict, Verdict::Delivered);
        let attempt = record.attempts.last().unwrap();
        let branches = attempt.branches.as_ref().unwrap();
        assert!(branches.zero_width);
        assert_eq!(branches.floor, Relation::Equal);
        match case {
            0 => {
                assert_eq!(branches.deadband, Relation::Equal);
                assert_eq!(attempt.delivered.as_ref().unwrap(), &wall_floor_rational());
            }
            1 => {
                assert_eq!(branches.deadband, Relation::Equal);
                assert_eq!(attempt.delivered.as_ref().unwrap(), &scenario.previous);
            }
            2 => {
                assert_eq!(branches.deadband, Relation::Above);
                assert_eq!(branches.absolute_cap, Relation::Equal);
                assert_eq!(branches.relative_cap, Relation::Equal);
                assert_eq!(attempt.delivered.as_ref().unwrap(), &wall_floor_rational());
            }
            _ => {
                assert_eq!(branches.direction, Relation::Below);
                assert_eq!(branches.absolute_cap, Relation::Above);
                assert_eq!(branches.relative_cap, Relation::Above);
                let expected = rational(&scenario.previous, &mut budget)
                    .sub(&rational(&scenario.absolute_cap, &mut budget), &mut budget)
                    .unwrap();
                assert_eq!(rational(attempt.delivered.as_ref().unwrap(), &mut budget), expected);
            }
        }
        scenario.empty_live_domain = true;
        let empty = checked(&procedure, &scenario);
        assert_eq!(empty.attempts, record.attempts);
    }
}

/// Claim: Generic controller admission separates an outside cap before zero-width floor selection.
/// ´claim:pnprep:controller-cap-admission´
/// Source provenance: `packages/graph/tests/numeric/controller.rs` at 62a35947, ´´test:integration:controller-cap-admission´´.
/// ´test:crate:controller-cap-admission´
#[test]
fn controller_cap_admission() {
    let mut procedure = policy(bits(NumberId::ControllerTestScopePrecision));
    procedure.precision = Precision::AbsoluteWidthBits(vec![8, 16, 24]);
    let numerical = procedure.enclosure.as_mut().unwrap();
    numerical.refinement.precision = 8;
    numerical.refinement.reduction_ceiling = 4;
    numerical.refinement.checking_work = 30_000_000;
    let mut inputs = input();
    inputs.width = "0".into();
    inputs.delivery = Delivery::ExactRational;
    inputs.bleed_squared = "3/4".into();
    let result = kernel::evaluate(&procedure, &inputs, None);
    assert!(
        matches!(result, Err(kernel::Error::Numeric(Error::OutsideGainCap { .. }))),
        "{result:?}"
    );
    inputs.bleed_squared = "1/400".into();
    assert!(kernel::evaluate(&procedure, &inputs, None).is_ok());
}

/// Claim: The finite positive-width controller fixture encloses the tagged inverse target, certifies upward and downward caps and grid delivery, retains unresolved inverse and representation refusals, and independently rejects substituted inputs and evidence; finite controls establish no universal precision improvement.
/// ´claim:pnprep:controller-delivery´
/// Source provenance: `packages/graph/tests/numeric/controller.rs` at 62a35947, ´´claim:numerics:controller-delivery-retains-defining-and-replay-evidence´´ and ´´test:integration:controller-delivery´´.
/// ´test:crate:controller-delivery´
#[test]
fn controller_delivery() {
    let procedure = policy(bits(NumberId::ControllerTestPrecision));
    let inputs = input();
    let record = checked(&procedure, &inputs);
    assert_eq!(record.verdict, Verdict::Delivered);
    let attempt = record.attempts.last().unwrap();
    let target = attempt.inverse.as_ref().unwrap().target.as_ref().unwrap();
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    assert!(
        rational(&target.lower, &mut budget)
            .compare(&rational(NumberId::PublishedWallLower.value(), &mut budget), &mut budget)
            .unwrap()
            .is_le()
    );
    assert!(
        rational(&target.upper, &mut budget)
            .compare(&rational(NumberId::PublishedWallUpper.value(), &mut budget), &mut budget)
            .unwrap()
            .is_ge()
    );
    let width = rational(&target.upper, &mut budget)
        .sub(&rational(&target.lower, &mut budget), &mut budget)
        .unwrap();
    assert!(
        width
            .compare(&rational(&inputs.stopping_width, &mut budget), &mut budget)
            .unwrap()
            .is_le()
    );
    assert_eq!(attempt.branches.as_ref().unwrap().deadband, Relation::Below);
    assert_eq!(attempt.delivered.as_ref().unwrap(), &inputs.previous);
    let mut moving = inputs.clone();
    moving.deadband = "0".into();
    let mut straddle = moving.clone();
    straddle.stopping_width = value(NumberId::ControllerTestStraddlingWidth);
    let unresolved = checked(&procedure, &straddle);
    assert_eq!(unresolved.verdict, Verdict::Indecisive);
    assert_eq!(
        unresolved.attempts.last().unwrap().stopped_at,
        Some(crate::evidence::controller::Stage::Deadband)
    );
    let grid = checked(&procedure, &moving);
    assert_eq!(grid.verdict, Verdict::Delivered);
    assert_eq!(grid.attempts.last().unwrap().delivered.as_ref().unwrap(), &inputs.previous);
    let error = grid.attempts.last().unwrap().delivery_error.as_ref().unwrap();
    assert!(
        rational(&error.upper, &mut budget)
            .compare(&rational(NumberId::ControllerTestError.value(), &mut budget), &mut budget)
            .unwrap()
            .is_le()
    );
    let mut exact = moving.clone();
    exact.delivery = Delivery::ExactRational;
    assert_eq!(checked(&procedure, &exact).verdict, Verdict::DeliveryRefused);
    signed_caps(&procedure, &inputs, &mut budget);
    let failed = policy(bits(NumberId::ControllerTestFailedPrecision));
    let refused = checked(&failed, &inputs);
    assert_eq!(refused.verdict, Verdict::Indecisive);
    assert_eq!(
        refused
            .attempts
            .last()
            .unwrap()
            .inverse
            .as_ref()
            .unwrap()
            .steps
            .last()
            .unwrap()
            .sign,
        crate::evidence::wall::Sign::Indecisive
    );
    replay_controls(&procedure, &inputs, &record);
}

fn replay_controls(procedure: &Procedure, inputs: &Inputs, record: &crate::evidence::controller::Record) {
    let mut changed = inputs.clone();
    changed.width = value(NumberId::ControllerTestUpWidth);
    assert!(matches!(
        kernel::replay(procedure, &changed, None, record),
        Err(kernel::Error::Evidence)
    ));
    let mut changed = record.clone();
    changed.attempts[0].delivered = Some(wall_floor_rational());
    assert!(matches!(
        kernel::replay(procedure, inputs, None, &changed),
        Err(kernel::Error::Evidence)
    ));
    let mut changed = record.clone();
    changed.attempts[0].inverse.as_mut().unwrap().steps[0].primitive.query.target = 0;
    assert!(matches!(
        kernel::replay(procedure, inputs, None, &changed),
        Err(kernel::Error::Inverse(crate::preparation::wall::Error::Query))
    ));
    let mut changed = record.clone();
    changed.attempts[0].inverse.as_mut().unwrap().steps[0]
        .primitive
        .evidence
        .attachment = None;
    assert!(matches!(
        kernel::replay(procedure, inputs, None, &changed),
        Err(kernel::Error::Inverse(crate::preparation::wall::Error::Attachment))
    ));
    let mut limits = inputs.clone();
    limits.maximum_replay_work = limits.maximum_replay_work.checked_add(1).unwrap();
    // Production does not consume this replay-only ceiling. Replay the same
    // production evidence under the larger ceiling without producing it twice.
    let mut larger_replay = record.clone();
    larger_replay.inputs = limits.clone();
    assert_eq!(
        kernel::replay(procedure, &limits, None, &larger_replay).unwrap().verdict,
        Verdict::Delivered
    );
    let mut refinement = procedure.clone();
    refinement.precision = Precision::AbsoluteWidthBits(vec![
        bits(NumberId::ControllerTestFailedPrecision),
        bits(NumberId::ControllerTestUpwardPrecision),
    ]);
    refinement.enclosure.as_mut().unwrap().refinement.precision = bits(NumberId::ControllerTestFailedPrecision);
    let refined = checked(&refinement, inputs);
    assert_eq!(refined.verdict, Verdict::Delivered);
    assert_eq!(
        refined.attempts[0].stopped_at,
        Some(crate::evidence::controller::Stage::InverseGain)
    );
    assert_eq!(refined.attempts.len(), 2);
}

fn signed_caps(p: &Procedure, i: &Inputs, b: &mut nrz_cas::limits::Budget) {
    for upward in [false, true] {
        let mut x = i.clone();
        x.delivery = Delivery::ExactRational;
        if upward {
            x.width = value(NumberId::ControllerTestUpWidth);
        } else {
            x.previous = value(NumberId::ControllerTestDownPrevious);
        }
        let used = if upward {
            policy(bits(NumberId::ControllerTestUpwardPrecision))
        } else {
            p.clone()
        };
        let result = checked(&used, &x);
        assert_eq!(result.verdict, Verdict::Delivered);
        let branches = result.attempts.last().unwrap().branches.as_ref().unwrap();
        assert_eq!(branches.direction, if upward { Relation::Above } else { Relation::Below });
        assert_eq!(branches.absolute_cap, Relation::Above);
        let previous = rational(&x.previous, b);
        let cap = rational(&x.absolute_cap, b);
        let expected = if upward {
            previous.add(&cap, b).unwrap()
        } else {
            previous.sub(&cap, b).unwrap()
        };
        assert_eq!(
            rational(result.attempts.last().unwrap().delivered.as_ref().unwrap(), b),
            expected
        );
        relative_cap(&used, &x, upward, b);
        if upward {
            let failed = checked(p, &x);
            assert_eq!(failed.verdict, Verdict::Indecisive);
            assert_eq!(
                failed.attempts.last().unwrap().stopped_at,
                Some(crate::evidence::controller::Stage::InverseGain)
            );
        }
    }
}

fn relative_cap(p: &Procedure, input: &Inputs, upward: bool, budget: &mut nrz_cas::limits::Budget) {
    let mut scenario = input.clone();
    scenario.absolute_cap = value(NumberId::ControllerTestRelativeLimitedAbsoluteCap);
    let previous = rational(&scenario.previous, budget);
    let cap = rational(&scenario.relative_cap, budget).mul(&previous, budget).unwrap();
    assert!(
        cap.compare(&rational(&scenario.absolute_cap, budget), budget)
            .unwrap()
            .is_lt()
    );
    let record = checked(p, &scenario);
    assert_eq!(record.verdict, Verdict::Delivered);
    let attempt = record.attempts.last().unwrap();
    let branches = attempt.branches.as_ref().unwrap();
    assert_eq!(branches.relative_cap, Relation::Above);
    assert_eq!(branches.direction, if upward { Relation::Above } else { Relation::Below });
    let expected = if upward {
        previous.add(&cap, budget).unwrap()
    } else {
        previous.sub(&cap, budget).unwrap()
    };
    assert_eq!(rational(attempt.delivered.as_ref().unwrap(), budget), expected);
}

/// Claim: The zero-width ridge-floor controller retains its independent defining object, certifies an admissible grid wall above that object and refuses exact-rational delivery without equality evidence; the fixture does not charge a ridge enclosure endpoint.
/// ´claim:pnprep:controller-ridge´
/// Source provenance: `packages/graph/tests/numeric/controller.rs` at 62a35947, ´´claim:numerics:controller-ridge-delivery-retains-defining-floor´´ and ´´test:integration:controller-ridge´´.
/// ´test:crate:controller-ridge´
#[test]
fn controller_ridge() {
    let (p, defining, _, ridge) = super::ridge::certified(NumberId::RidgeCertificatePrecision);
    let mut i = input();
    i.floor = Floor::RidgeImage;
    i.width = "0".into();
    i.previous = value(NumberId::ControllerTestRidgePrevious);
    i.relative_cap = value(NumberId::ControllerTestRidgeRelativeCap);
    i.deadband = "0".into();
    i.delivery = Delivery::Grid {
        quantum: value(NumberId::ControllerTestRidgeQuantum),
        maximum_error: value(NumberId::ControllerTestRidgeQuantum),
    };
    let r = kernel::evaluate(&p, &i, Some(&ridge)).unwrap();
    assert_eq!(r.verdict, Verdict::Delivered);
    assert_eq!(kernel::replay(&p, &i, Some(&ridge), &r).unwrap(), r);
    let a = r.attempts.last().unwrap();
    let wall = a.delivered.as_ref().unwrap();
    assert_ne!(wall, &ridge.image().unwrap().lower);
    assert_ne!(wall, &ridge.image().unwrap().upper);
    let comparison = crate::preparation::ridge::compare(
        &ridge,
        &crate::evidence::ridge::Wall::Rational(wall.clone()),
        Floor::RidgeImage,
    )
    .unwrap();
    assert_eq!(comparison.verdict, crate::evidence::numerics::FloorComparison::Above);
    let mut failed = p.clone();
    let precision = bits(NumberId::RidgeCertificateFailedPrecision);
    failed.precision = Precision::AbsoluteWidthBits(vec![precision]);
    failed.enclosure.as_mut().unwrap().refinement.precision = precision;
    let failed_record = crate::preparation::ridge::evaluate(&failed, &defining).unwrap();
    let failed_ridge = crate::preparation::ridge::replay(&failed, &defining, &failed_record).unwrap();
    assert!(failed_ridge.image().is_none());
    assert_eq!(
        kernel::evaluate(&p, &i, Some(&failed_ridge)).unwrap().verdict,
        Verdict::Indecisive
    );
    i.delivery = Delivery::ExactRational;
    assert_eq!(
        kernel::evaluate(&p, &i, Some(&ridge)).unwrap().verdict,
        Verdict::DeliveryRefused
    );
}

/// Claim: The rational controller refuses each shorter inverse cap and independently replays delivery at the first sufficient cap.
/// ´claim:pnprep:scaling-scalar-procedure´
/// Source provenance: `packages/epoch/tests/workload_correctness.rs:194` at 69badaa8881ecde17785311f64be5332af2611aa, `scaling_scalar_procedure`.
/// ´test:crate:scaling-scalar-procedure´
#[test]
fn scaling_scalar_procedure() {
    let mut p = policy(bits(NumberId::RidgeCertificatePrecision));
    p.maximum_work = NumberId::ControllerTestWork.integer();
    let e = p.enclosure.as_mut().unwrap();
    e.refinement.rounds = 1;
    e.refinement.reduction_ceiling = 4;
    e.operation.arithmetic_steps = 1_000_000_000;
    e.operation.literal_bytes = 4096;
    e.operation.output_bytes = 32 * 1024 * 1024;
    e.store = e.operation.clone();

    let mut inputs = Inputs {
        width: "1".into(),
        previous: "2".into(),
        bleed_squared: "1/400".into(),
        absolute_cap: "1/4".into(),
        relative_cap: "1/4".into(),
        deadband: "0".into(),
        stopping_width: "1/64".into(),
        ..input()
    };
    // Five halvings take the bracket from 1/2 to exactly 1/64.
    for cap in 1..5 {
        inputs.maximum_steps = cap;
        assert!(
            matches!(
                kernel::evaluate(&p, &inputs, None),
                Err(kernel::Error::Inverse(crate::preparation::wall::Error::Iterations))
            ),
            "cap {cap}"
        );
    }
    inputs.maximum_steps = 5;
    let record = kernel::evaluate(&p, &inputs, None).unwrap().record;
    assert_eq!(record.verdict, Verdict::Delivered);
    assert_eq!(record.attempts.last().unwrap().inverse.as_ref().unwrap().bisections, 5);
    let (checked, work) = kernel::replay_with_work(&p, &inputs, None, &record).unwrap();
    assert_eq!(checked.record, record);
    assert_eq!(work, 410_630_295);
    assert!(work <= inputs.maximum_replay_work);
    assert_eq!(kernel::replay(&p, &inputs, None, &record).unwrap(), checked);
}
