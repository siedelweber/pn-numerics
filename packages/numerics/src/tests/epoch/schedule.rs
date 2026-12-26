// SPDX-License-Identifier: AGPL-3.0-only
//! Controls of the initial value and the steps of a schedule.
//! (´tab:pnepoch:additional´) (´proposal:pnepoch:schedules´)

use super::{
    controller::{StageFixture, bind, redeclared, ridge_evidence, stage_fixture},
    declaration_causes,
};
use crate::{
    evidence::{
        floor::Floor,
        primitive::Range,
        ridge::{Definition, Inputs as RidgeInputs, Record as RidgeRecord},
    },
    exact::value::{NumericContext, units::Numeraire},
    legacy::bound::BoundProcedure,
    preparation::{
        epoch::{compiler::OrdinaryPrepared, controller::ControllerError, schedules, values},
        ridge,
    },
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::{
    Fault, Location,
    limits::{Budget, BudgetKind, Limits},
};

/// From the wall 1/2 every step goes down by the absolute cap 1/8.
fn descending(input: &mut schedules::ScheduleInput) {
    input.initialization.wall = "1/2".into();
    input.initialization.policy_floor = "1/2".into();
    input.initialization.parameters.absolute_cap = "1/8".into();
    input.initialization.parameters.relative_cap = "3/4".into();
    input.initialization.parameters.deadband = "0".into();
}

/// The compiled subject with another last price, which the controller reads as the wall before the step.
fn priced(fixture: &StageFixture, wall: &str, numeraire: &Numeraire) -> OrdinaryPrepared {
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(100, 100)).unwrap();
    let literal = numeric.literal(wall).unwrap();
    let wall = numeric.computed(&literal).unwrap();
    let mut prepared = fixture.prepared.clone();
    prepared.last_price = numeric
        .charged_price(&wall, numeraire, Floor::RationalThreeThirtySevenths)
        .unwrap();
    prepared
}

/// One completed step without a supplied proposal or a policy floor of its own.
fn step<'a>(
    fixture: &'a StageFixture,
    prepared: &'a OrdinaryPrepared,
    bound: &'a BoundProcedure<'a>,
    effective_at: u64,
) -> schedules::ScheduleStep<'a> {
    schedules::ScheduleStep {
        prepared,
        bound,
        search: &fixture.search,
        completed: true,
        proposal: None,
        effective_at,
        policy_floor: None,
    }
}

/// Claim: the policy floor may equal the wall, a lower one refuses, and the charge
/// uses the declared numeraire once. Accepting a lower policy or omitting the
/// numeraire fails the literal charge and refusal assertions.
/// (´tab:pnepoch:additional´)
/// ´claim:pnepoch:policy-below-wall-refuses-and-equal-policy-passes´
/// ´test:crate:policy-below-wall-refuses-and-equal-policy-passes´
#[test]
fn policy_below_wall_refuses_and_equal_policy_passes() {
    let mut equal = declaration_causes();
    equal.input.initialization.policy_floor = "1/2".into();
    let checked = schedules::declare(equal.clone(), Limits::default()).unwrap();
    let stage = schedules::ScheduleStage::new(&checked, None, Limits::default()).unwrap();
    assert_eq!(stage.current().boundary, 1);
    assert_eq!(stage.current().wall, "1/2");
    assert_eq!(stage.current().policy_floor, "1/2");
    assert_eq!(stage.current().charge, "1/2");

    let mut lower = equal.clone();
    lower.input.initialization.policy_floor = "1/4".into();
    assert!(matches!(
        schedules::declare(lower, Limits::default()),
        Err(schedules::DeclarationError::InitialWall)
    ));
    let mut budget = Budget::new(Limits::default()).unwrap();
    assert!(matches!(
        values::effective(2, "1/2", "1/4", &checked.input().numeraire, &mut budget),
        Err(schedules::ScheduleError::ScheduleValidity)
    ));
    for wall in ["0", "-1/4"] {
        assert!(matches!(
            values::effective(2, wall, "1/2", &checked.input().numeraire, &mut budget),
            Err(schedules::ScheduleError::ScheduleValidity)
        ));
    }
    assert_eq!(
        values::effective(2, "1/2", "1/2", &checked.input().numeraire, &mut budget)
            .unwrap()
            .charge,
        "1/2"
    );

    let mut doubled = equal;
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(100, 100)).unwrap();
    let two = numeric.literal("2").unwrap();
    let amount = numeric.burn_per_action(&two, "burn").unwrap();
    doubled.input.numeraire = numeric.numeraire("nu", &amount).unwrap();
    let checked = schedules::declare(doubled, Limits::default()).unwrap();
    let stage = schedules::ScheduleStage::new(&checked, None, Limits::default()).unwrap();
    assert_eq!(stage.current().charge, "1");
}

/// Claim: a completed controller step returns its checked charge for the
/// consumer's next publication comparison; a changed burn image refuses.
/// Dropping that comparison fails the charge assertion on a changed proposal.
/// (´proposal:pnepoch:schedules´) (´tab:pnepoch:controls´)
/// ´claim:pnepoch:schedule-step-returns-checked-charge´
/// ´test:crate:schedule-step-returns-checked-charge´
#[test]
fn schedule_step_returns_checked_charge() {
    let fixture = stage_fixture();
    let bound = BoundProcedure::new(&fixture.prepared.frozen, fixture.procedure.clone(), Limits::default()).unwrap();
    let stage = schedules::ScheduleStage::new(&fixture.declaration, None, Limits::default()).unwrap();
    let (stage, first) = stage
        .advance(&schedules::ScheduleStep {
            prepared: &fixture.prepared,
            bound: &bound,
            search: &fixture.search,
            completed: true,
            proposal: None,
            effective_at: 2,
            policy_floor: None,
        })
        .unwrap();
    assert_eq!(stage.current(), &first.effective);
    assert_eq!(first.proposal.burn_image.as_deref(), Some(first.effective.charge.as_str()));
    let mut changed = first.proposal.clone();
    changed.burn_image = Some("0".into());
    let stage = schedules::ScheduleStage::new(&fixture.declaration, None, Limits::default()).unwrap();
    assert!(matches!(
        stage.advance(&schedules::ScheduleStep {
            prepared: &fixture.prepared,
            bound: &bound,
            search: &fixture.search,
            completed: true,
            proposal: Some(&changed),
            effective_at: 2,
            policy_floor: None,
        }),
        Err(schedules::ScheduleError::Controller(ControllerError::Evidence))
    ));
}

/// Claim: a refused ridge replay remains distinct from an absent or undecided
/// floor comparison in the subsequent schedule stage.
/// Collapsing the replay into the floor comparison fails the variant assertions.
/// (´def:pnepoch:stage-errors´) (´tab:pnepoch:confirmations´)
/// ´claim:pnepoch:ridge-replay-precedes-schedule-floor´
/// ´test:crate:ridge-replay-precedes-schedule-floor´
#[test]
fn ridge_replay_precedes_schedule_floor() {
    let fixture = stage_fixture();
    let input = RidgeInputs {
        definition: Definition {
            schema: "wrong".into(),
            inverse_temperature: "2*ln(2)".into(),
            bleed_squared: "0".into(),
            core_power: "1".into(),
        },
        bracket: Range {
            lower: "1/32".into(),
            upper: "1/16".into(),
        },
        maximum_depth: 1,
        maximum_work: 1000,
        maximum_replay_work: 1000,
    };
    let record = RidgeRecord {
        input: input.clone(),
        queries: Vec::new(),
        cells: Vec::new(),
        image: None,
        work: 0,
    };
    assert!(matches!(
        schedules::replay_ridge(&fixture.procedure, &input, &record),
        Err(ridge::Error::Definition)
    ));
    let mut causes = declaration_causes();
    causes.input.initialization.floor = Floor::RidgeImage;
    let declaration = schedules::declare(causes, Limits::default()).unwrap();
    assert!(matches!(
        schedules::ScheduleStage::new(&declaration, None, Limits::default()),
        Err(schedules::ScheduleError::FloorUndecided)
    ));
}

/// Claim: a rational wall at the declared 3/37 floor is admissible and its
/// exact equality survives schedule initialization; an adjacent lower wall
/// refuses in the checked declaration before the schedule can run.
/// (´def:pnepoch:checked-inputs´) (´proposal:pnepoch:schedules´)
/// ´claim:pnepoch:schedule-rational-floor-keeps-equality´
/// ´test:crate:schedule-rational-floor-keeps-equality´
#[test]
fn schedule_rational_floor_keeps_equality() {
    let mut at = declaration_causes();
    at.input.initialization.wall = "3/37".into();
    at.input.initialization.policy_floor = "3/37".into();
    at.input.delivery = schedules::Delivery::ExactRational;
    let checked = schedules::declare(at.clone(), Limits::default()).unwrap();
    let stage = schedules::ScheduleStage::new(&checked, None, Limits::default()).unwrap();
    assert_eq!(stage.current().wall, "3/37");
    assert_eq!(stage.current().charge, "3/37");
    let mut below = at;
    below.input.initialization.wall = "2/37".into();
    below.input.initialization.policy_floor = "2/37".into();
    assert!(matches!(
        schedules::declare(below, Limits::default()),
        Err(schedules::DeclarationError::InitialWall)
    ));
}

/// Claim: The replayed ridge decides the first value and is handed on to the controller of each step, and changed ridge evidence refuses in its own replay.
/// Reporting a wall below the floor as undecided, or an undecided floor as an invalid wall, changes the refusals; a stage that keeps the ridge to itself refuses in the kernel instead, with `Declaration`.
/// (´def:pnepoch:stage-errors´) (´tab:pnepoch:confirmations´)
/// ´claim:pnepoch:replayed-ridge-decides-the-first-value-and-reaches-the-controller´
/// ´test:crate:replayed-ridge-decides-the-first-value-and-reaches-the-controller´
#[test]
fn replayed_ridge_decides_the_first_value_and_reaches_the_controller() {
    let mut fixture = stage_fixture();
    fixture.prepared.floor = Floor::RidgeImage;
    let [wide, short] = [true, false].map(|decided| {
        let evidence = ridge_evidence(decided);
        schedules::replay_ridge(&evidence.procedure, &evidence.input, &evidence.record).unwrap()
    });
    let mut changed = ridge_evidence(true);
    changed.record.image = None;
    assert!(matches!(
        schedules::replay_ridge(&changed.procedure, &changed.input, &changed.record),
        Err(ridge::Error::Record)
    ));

    // The clean floor is about 0.0729, between 1/20 and 1/10.
    let [below, above] = ["1/20", "1/10"].map(|wall| {
        redeclared(&fixture.declaration, |input| {
            input.initialization.floor = Floor::RidgeImage;
            input.initialization.wall = wall.into();
            input.initialization.policy_floor = wall.into();
        })
    });
    assert!(matches!(
        schedules::ScheduleStage::new(&below, Some(&wide), Limits::default()),
        Err(schedules::ScheduleError::ScheduleValidity)
    ));
    assert!(matches!(
        schedules::ScheduleStage::new(&below, Some(&short), Limits::default()),
        Err(schedules::ScheduleError::FloorUndecided)
    ));
    let stage = schedules::ScheduleStage::new(&above, Some(&wide), Limits::default()).unwrap();
    assert_eq!(stage.current().wall, "1/10");

    // With caps beyond the distance to the floor, the controller proposes the whole range of the ridge.
    let declaration = redeclared(&fixture.declaration, |input| {
        input.initialization.floor = Floor::RidgeImage;
        input.initialization.parameters.absolute_cap = "2".into();
        input.initialization.parameters.relative_cap = "99/100".into();
        input.initialization.parameters.deadband = "0".into();
    });
    let bound = bind(&fixture, &fixture.procedure);
    let stage = schedules::ScheduleStage::new(&declaration, Some(&wide), Limits::default()).unwrap();
    assert!(matches!(
        stage.advance(&step(&fixture, &fixture.prepared, &bound, 2)),
        Err(schedules::ScheduleError::Controller(ControllerError::Delivery))
    ));
}

/// Claim: A policy floor of its own replaces the current one and is carried on by the next step, a lower one refuses there, and each step takes the boundary that it names and only a completed epoch.
/// Keeping the first floor, ignoring the step's own one or counting the boundaries changes the values; omitting the numeraire halves the charges.
/// (´proposal:pnepoch:schedules´) (´def:pnepoch:stage-causes´)
/// ´claim:pnepoch:own-policy-floor-carries-on-to-later-steps´
/// ´test:crate:own-policy-floor-carries-on-to-later-steps´
#[test]
fn own_policy_floor_carries_on_to_later_steps() {
    let fixture = stage_fixture();
    let bound = bind(&fixture, &fixture.procedure);
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(100, 100)).unwrap();
    let two = numeric.literal("2").unwrap();
    let amount = numeric.burn_per_action(&two, "burn").unwrap();
    let numeraire = numeric.numeraire("nu", &amount).unwrap();
    let declaration = redeclared(&fixture.declaration, |input| {
        descending(input);
        input.initialization.effective_boundary = 4;
        input.numeraire = numeraire.clone();
    });
    let value = |boundary, wall: &str, charge: &str, policy: &str| schedules::Effective {
        boundary,
        wall: wall.into(),
        charge: charge.into(),
        numeraire: numeraire.clone(),
        policy_floor: policy.into(),
    };
    let start = || schedules::ScheduleStage::new(&declaration, None, Limits::default()).unwrap();
    let [half, eighths] = ["1/2", "3/8"].map(|wall| priced(&fixture, wall, &numeraire));
    let mut own = step(&fixture, &half, &bound, 6);
    own.policy_floor = Some("5");
    let stage = start();
    assert_eq!(stage.current(), &value(4, "1/2", "1", "1/2"));
    let (stage, first) = stage.advance(&own).unwrap();
    assert_eq!(first.effective, value(6, "3/8", "3/4", "5"));
    assert_eq!(stage.current(), &first.effective);
    let (_, second) = stage.advance(&step(&fixture, &eighths, &bound, 9)).unwrap();
    assert_eq!(second.effective, value(9, "1/4", "1/2", "5"));

    let (stage, _) = start().advance(&step(&fixture, &half, &bound, 6)).unwrap();
    let mut lower = step(&fixture, &eighths, &bound, 9);
    lower.policy_floor = Some("1/8");
    assert!(matches!(
        stage.advance(&lower),
        Err(schedules::ScheduleError::ScheduleValidity)
    ));
    let mut candidate = step(&fixture, &half, &bound, 6);
    candidate.completed = false;
    assert!(matches!(
        start().advance(&candidate),
        Err(schedules::ScheduleError::Controller(ControllerError::Evidence))
    ));
}

/// The schedule's part of the shared allowance: the initial value and two steps complete at 179 arithmetic steps, and at 178 the last step refuses.
/// The source needs the same number for these values in either order (´fact:pnepoch:measured-d5-controller´). A renewed allowance removes the refusal.
/// The order that begins at 3/8 also shows that the stage compares no last price with its current value.
pub(super) fn shared_allowance_exhausts_across_steps() {
    let fixture = stage_fixture();
    let bound = bind(&fixture, &fixture.procedure);
    let declaration = redeclared(&fixture.declaration, descending);
    let [half, eighths] = ["1/2", "3/8"].map(|wall| priced(&fixture, wall, &declaration.input().numeraire));
    for [first, second] in [[(&half, "3/8"), (&eighths, "1/4")], [(&eighths, "1/4"), (&half, "3/8")]] {
        for arithmetic_steps in [179, 178] {
            let limits = Limits {
                arithmetic_steps,
                ..Limits::default()
            };
            let stage = schedules::ScheduleStage::new(&declaration, None, limits).unwrap();
            assert_eq!(stage.current().charge, "1/2");
            let (stage, done) = stage.advance(&step(&fixture, first.0, &bound, 2)).unwrap();
            assert_eq!(done.effective.charge, first.1);
            let last = stage.advance(&step(&fixture, second.0, &bound, 3));
            if arithmetic_steps == 179 {
                let (_, done) = last.unwrap();
                assert_eq!((done.effective.boundary, done.effective.charge.as_str()), (3, second.1));
                assert_eq!(done.effective.policy_floor, "1/2");
            } else {
                let Err(schedules::ScheduleError::Arithmetic(fault)) = last else {
                    panic!("the last step must exhaust the allowance");
                };
                assert_eq!(
                    fault,
                    Fault::exhausted(BudgetKind::ArithmeticSteps, 178, 179, Location::new("rational formatting"))
                );
            }
        }
    }
}
