// SPDX-License-Identifier: AGPL-3.0-only
//! Controller delivery and first-refusal controls over private checked values.
//! (´tab:pnepoch:controls´) (´tab:pnepoch:additional´)

use super::{declaration_causes, numeraire, support};
use crate::{
    evidence::{
        controller::{Delivery, Inputs, Relation, Stage},
        floor::Floor,
        preparation_procedure::FenceProfile,
        primitive::{EnclosurePolicy, Range},
        ridge::ChargeEvidence,
        solve::{Equality, Precision, Primitive, Procedure},
    },
    exact::value::NumericContext,
    legacy::bound::BoundProcedure,
    preparation::{
        epoch::{compiler, controller, schedules},
        ridge,
    },
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::enclosure::RefinementPolicy;
use nrz_cas::limits::Limits;
use std::collections::BTreeSet;

pub(super) struct StageFixture {
    pub(super) prepared: compiler::OrdinaryPrepared,
    pub(super) procedure: Procedure,
    pub(super) declaration: schedules::CheckedDeclaration,
    pub(super) search: controller::InverseSearch,
}

pub(super) fn stage_fixture() -> StageFixture {
    stage_fixture_with_last_burn("3")
}

fn stage_fixture_with_last_burn(last_burn: &str) -> StageFixture {
    let mut causes = support::fixture();
    // At price two the first two burns leave one reduced unit per act:
    // (18−12)/6 and (6−4)/2. A last burn of three makes the hull a singleton.
    let mut amounts = NumericContext::new(Limits::default(), ComparisonLimits::new(100, 100)).unwrap();
    for (key, value) in [("r1", "6"), ("r2", last_burn)] {
        let literal = amounts.literal(value).unwrap();
        causes.ledger.markers[1].destructions.get_mut(key).unwrap().amount = amounts.burn(&literal, "burn").unwrap();
    }
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let prepared = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    let frozen = &prepared.frozen;
    let limits = Limits {
        work: 2_000_000_000,
        output_bytes: 32 * 1024 * 1024,
        arithmetic_steps: 1_000_000_000,
        literal_bytes: 4096,
        ..Limits::default()
    };
    let precision = if last_burn == "3" { vec![2] } else { vec![8, 16] };
    let procedure = Procedure {
        edition: frozen.last_inputs.as_ref().unwrap().parameters.edition.clone(),
        boundary: frozen.last_inputs.as_ref().unwrap().parameters.boundary,
        name: "exact-rational".into(),
        backend: "nrz-cas".into(),
        primitives: BTreeSet::from([
            Primitive::Rational,
            Primitive::Root,
            Primitive::Exponential,
            Primitive::Logarithm,
            Primitive::Power,
            Primitive::Sigmoid,
            Primitive::Tanh,
            Primitive::SmoothDerivative,
            Primitive::ClampGeneralized,
        ]),
        precision: Precision::AbsoluteWidthBits(precision.clone()),
        equality: Equality::ExactRationalOnly,
        grid: vec!["1".into(), "1/2".into(), "0".into()],
        margin: "5/4".into(),
        maximum_work: limits.work,
        maximum_solve_work: limits.work,
        maximum_replay_work: limits.work,
        maximum_iterations: 20,
        endpoint_grid: "1/1000".into(),
        fence: Some(FenceProfile {
            bleed_squared: "bleed".into(),
            shape: vec!["one".into(), "rest".into(), "third".into(), "zero".into()],
            inverse_wall: false,
        }),
        enclosure: Some(EnclosurePolicy {
            store: limits.clone(),
            operation: limits,
            refinement: RefinementPolicy {
                version: 1,
                precision: precision[0],
                grid_ceiling: 96,
                rounds: 1,
                reduction_ceiling: 4,
                term_ceiling: 64,
                checking_work: 0,
            },
        }),
    };
    let mut declaration = declaration_causes();
    declaration.input.initialization.floor = prepared.floor;
    declaration.input.initialization.wall = prepared.last_price.wall().exact().into();
    declaration.input.initialization.policy_floor = prepared.last_price.wall().exact().into();
    declaration.input.initialization.parameters.margin = procedure.margin.clone();
    declaration.input.numeraire = prepared.last_price.numeraire().clone();
    declaration.input.delivery = schedules::Delivery::ExactRational;
    declaration.input.refinement.precision_bits = precision;
    declaration.input.refinement.maximum_work = 2_000_000_000;
    declaration.input.refinement.maximum_replay_work = 2_000_000_000;
    let declaration = schedules::declare(declaration, Limits::default()).unwrap();
    StageFixture {
        prepared,
        procedure,
        declaration,
        search: controller::InverseSearch {
            bracket: Range {
                lower: "1/8".into(),
                upper: "1".into(),
            },
            stopping_width: "1/1024".into(),
            maximum_steps: 64,
        },
    }
}

/// The fixture's frozen input under one procedure.
pub(super) fn bind<'a>(fixture: &'a StageFixture, procedure: &Procedure) -> BoundProcedure<'a> {
    BoundProcedure::new(&fixture.prepared.frozen, procedure.clone(), Limits::default()).unwrap()
}

/// The fixture's declaration, checked again after one change.
pub(super) fn redeclared(
    declaration: &schedules::CheckedDeclaration,
    change: impl FnOnce(&mut schedules::ScheduleInput),
) -> schedules::CheckedDeclaration {
    let mut input = declaration.input().clone();
    change(&mut input);
    schedules::declare(schedules::DeclarationCauses { input }, Limits::default()).unwrap()
}

/// The question of the completed fixture epoch without a ridge.
fn ask<'a>(
    fixture: &'a StageFixture,
    bound: &'a BoundProcedure<'a>,
    declaration: &'a schedules::CheckedDeclaration,
) -> controller::ControllerQuestion<'a> {
    controller::ControllerQuestion {
        prepared: &fixture.prepared,
        bound,
        declaration,
        search: &fixture.search,
        ridge: None,
        completed: true,
    }
}

/// The clean ridge of the kernel's controls, certified again between 1/32 and 17/250, so that its image runs from 1/31 to 17/233.
/// Without a subdivision its concavity stays undecided, and it has no image.
pub(super) fn ridge_evidence(decided: bool) -> ChargeEvidence {
    let mut evidence = crate::tests::preparation::mapping_ridge_evidence();
    evidence.input.bracket.lower = "1/32".into();
    if !decided {
        evidence.input.maximum_depth = 0;
    }
    evidence.record = ridge::evaluate(&evidence.procedure, &evidence.input).unwrap();
    let image = decided.then(|| Range {
        lower: "1/31".into(),
        upper: "17/233".into(),
    });
    assert_eq!(evidence.record.image, image);
    evidence
}

/// Claim: absent delivery has no burn image and does not inspect a missing enclosure;
/// delivered evidence without that enclosure refuses as Evidence.
/// Inspecting the enclosure before delivery would fail the first assertion.
/// (´tab:pnepoch:additional´)
/// ´claim:pnepoch:absent-delivery-gives-no-burn-image´
/// ´test:crate:absent-delivery-gives-no-burn-image´
#[test]
fn absent_delivery_gives_no_burn_image() {
    let declaration = schedules::declare(declaration_causes(), Limits::default()).unwrap();
    assert!(controller::image(None, &declaration, None).unwrap().is_none());
    assert!(matches!(
        controller::image(None, &declaration, Some("1/2")),
        Err(controller::ControllerError::Evidence)
    ));
    assert_eq!(
        controller::image(Some(&Limits::default()), &declaration, Some("1/2")).unwrap(),
        Some("1/2".into())
    );
}

/// Claim: a candidate refuses after a sound fence, while a defective fence keeps
/// its own earlier refusal. Changed declaration, search or controller width
/// refuses against the original question.
/// (´def:pnepoch:stage-causes´) (´tab:pnepoch:controls´)
/// ´claim:pnepoch:controller-question-retains-fence-and-original-declaration´
/// ´test:crate:controller-question-retains-fence-and-original-declaration´
#[test]
pub(super) fn controller_question_retains_fence_and_original_declaration() {
    let fixture = stage_fixture();
    let bound = BoundProcedure::new(&fixture.prepared.frozen, fixture.procedure.clone(), Limits::default()).unwrap();
    let mut question = controller::ControllerQuestion {
        prepared: &fixture.prepared,
        bound: &bound,
        declaration: &fixture.declaration,
        search: &fixture.search,
        ridge: None,
        completed: false,
    };
    assert!(matches!(
        controller::evaluate(&question),
        Err(controller::ControllerError::Evidence)
    ));
    let mut broken = fixture.procedure.clone();
    broken.fence.as_mut().unwrap().bleed_squared = "absent".into();
    let bad_bound = BoundProcedure::new(&fixture.prepared.frozen, broken, Limits::default()).unwrap();
    let bad_question = controller::ControllerQuestion {
        prepared: &fixture.prepared,
        bound: &bad_bound,
        declaration: &fixture.declaration,
        search: &fixture.search,
        ridge: None,
        completed: false,
    };
    assert!(matches!(
        controller::evaluate(&bad_question),
        Err(controller::ControllerError::Fence(_))
    ));
    question.completed = true;
    let evidence = controller::evaluate(&question).unwrap();
    assert_eq!(evidence.declaration, *fixture.declaration.input());
    assert_eq!(
        evidence.controller.inputs.previous,
        fixture.prepared.last_price.wall().exact()
    );
    assert_eq!(evidence.controller.inputs.width, "0");
    assert_eq!(evidence.controller.inputs.accepted_rung, "1");
    assert!(controller::replay(&question, &evidence).is_ok());
    let substitutions: [fn(&mut schedules::DeclarationCauses); 3] = [
        |causes| causes.input.numeraire = numeraire("other"),
        |causes| causes.input.initialization.floor = Floor::RidgeImage,
        |causes| causes.input.initialization.parameters.margin = "3/2".into(),
    ];
    for substitute in substitutions {
        let mut causes = declaration_causes();
        substitute(&mut causes);
        let changed_declaration = schedules::declare(causes, Limits::default()).unwrap();
        let changed_question = controller::ControllerQuestion {
            prepared: &fixture.prepared,
            bound: &bound,
            declaration: &changed_declaration,
            search: &fixture.search,
            ridge: None,
            completed: true,
        };
        assert!(matches!(
            controller::evaluate(&changed_question),
            Err(controller::ControllerError::Evidence)
        ));
    }
    let mut changed = evidence.clone();
    changed.declaration.controller = "other".into();
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Evidence)
    ));
    let mut changed = evidence.clone();
    changed.search.stopping_width = "1/2048".into();
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Evidence)
    ));
    let mut changed = evidence.clone();
    changed.controller.inputs.width = "1".into();
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Kernel(
            crate::preparation::controller::Error::Evidence
        ))
    ));
    let mut changed = evidence;
    changed.burn_image = Some("0".into());
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Evidence)
    ));
}

/// Claim: Every operand of a positive-width question reaches the kernel, and a gain that stays undecided at each declared precision refuses as `InverseGain`, with its inverse kept and without a burn image.
/// A width of zero, a fixed or exchanged operand, or the precisions of the bound procedure instead of the declared ones changes the retained inputs or attempts.
/// The coarse precisions keep the control short: at 1/2 the gain and its target 16/75 differ by about 1/1000, which one and two bits cannot decide. The kernel's `controller_delivery` completes a positive-width inversion.
/// (´proposal:pnepoch:schedules´) (´tab:pnepoch:controls´)
/// ´claim:pnepoch:positive-width-controller-keeps-inverse-evidence´
/// ´test:crate:positive-width-controller-keeps-inverse-evidence´
#[test]
fn positive_width_controller_keeps_inverse_evidence() {
    // (33/8−2)/1 = 17/8 beside two rates of 1: the range spans 9/8, and the tilt 1 + 2/3 makes the product 15/8.
    let mut fixture = stage_fixture_with_last_burn("33/8");
    let refinement = &mut fixture.procedure.enclosure.as_mut().unwrap().refinement;
    refinement.rounds = 2;
    refinement.reduction_ceiling = 2;
    fixture.search = controller::InverseSearch {
        bracket: Range {
            lower: "1/2".into(),
            upper: "1".into(),
        },
        stopping_width: "1/128".into(),
        maximum_steps: 5,
    };
    let declaration = redeclared(&fixture.declaration, |input| {
        input.refinement.precision_bits = vec![1, 2];
        input.refinement.maximum_replay_work = 1_900_000_000;
    });
    let bound = bind(&fixture, &fixture.procedure);
    let question = ask(&fixture, &bound, &declaration);
    let evidence = controller::evaluate(&question).unwrap();
    let expected = Inputs {
        width: "9/8".into(),
        empty_live_domain: false,
        accepted_rung: evidence.fence.selected.clone().unwrap(),
        cumulative_tilt: "5/3".into(),
        bleed_squared: "1/400".into(),
        previous: "2".into(),
        floor: Floor::RationalThreeThirtySevenths,
        absolute_cap: "1/8".into(),
        relative_cap: "1/4".into(),
        deadband: "1/16".into(),
        bracket: fixture.search.bracket.clone(),
        stopping_width: "1/128".into(),
        maximum_steps: 5,
        maximum_work: 2_000_000_000,
        maximum_replay_work: 1_900_000_000,
        delivery: Delivery::ExactRational,
    };
    assert_eq!(evidence.controller.inputs, expected);
    let attempts: Vec<_> = evidence
        .controller
        .attempts
        .iter()
        .map(|attempt| (attempt.precision, attempt.stopped_at, attempt.inverse.is_some()))
        .collect();
    let undecided = Some(Stage::InverseGain);
    assert_eq!(attempts, [(1, undecided, true), (2, undecided, true)]);
    assert_eq!(evidence.burn_image, None);
    assert!(matches!(
        controller::replay(&question, &evidence),
        Err(controller::ControllerError::Undecided(Stage::InverseGain))
    ));
}

/// Claim: at the exact 71/74 fraction of the preceding wall, the zero-width
/// floor proposal is equal to the deadband; adjacent declared fractions lie
/// on opposite sides without changing the prior wall or floor.
/// Treating equality as either strict branch fails the literal relation.
/// (´tab:pnepoch:controls´) (´rule:practice:independent-expectations´)
/// ´claim:pnepoch:controller-deadband-equality-and-neighbors´
/// ´test:crate:controller-deadband-equality-and-neighbors´
#[test]
fn controller_deadband_equality_and_neighbors() {
    // The prior wall is 2 and the rational floor is 3/37:
    // (2 - 3/37) / 2 = 71/74.
    let fixture = stage_fixture();
    let bound = BoundProcedure::new(&fixture.prepared.frozen, fixture.procedure.clone(), Limits::default()).unwrap();
    for (deadband, expected) in [
        ("70/74", Relation::Above),
        ("71/74", Relation::Equal),
        ("72/74", Relation::Below),
    ] {
        let mut input = fixture.declaration.input().clone();
        input.initialization.parameters.deadband = deadband.into();
        let declaration = schedules::declare(schedules::DeclarationCauses { input }, Limits::default()).unwrap();
        let question = controller::ControllerQuestion {
            prepared: &fixture.prepared,
            bound: &bound,
            declaration: &declaration,
            search: &fixture.search,
            ridge: None,
            completed: true,
        };
        let evidence = controller::evaluate(&question).unwrap();
        let branches = evidence.controller.attempts.last().unwrap().branches.as_ref().unwrap();
        assert_eq!(branches.floor, Relation::Equal);
        assert_eq!(branches.deadband, expected);
    }
}

/// Claim: the same downward proposal binds the absolute and relative step caps
/// separately, using the prior wall of two rather than the floor as their base.
/// Ignoring either cap changes one of the exact selected ideals.
/// (´tab:pnepoch:controls´) (´rule:practice:independent-expectations´)
/// ´claim:pnepoch:controller-absolute-and-relative-caps-bind-independently´
/// ´test:crate:controller-absolute-and-relative-caps-bind-independently´
#[test]
fn controller_absolute_and_relative_caps_bind_independently() {
    let fixture = stage_fixture();
    let bound = BoundProcedure::new(&fixture.prepared.frozen, fixture.procedure.clone(), Limits::default()).unwrap();
    for (absolute, relative, ideal) in [("1/8", "3/4", "15/8"), ("2", "1/4", "3/2")] {
        let mut input = fixture.declaration.input().clone();
        input.initialization.parameters.absolute_cap = absolute.into();
        input.initialization.parameters.relative_cap = relative.into();
        let declaration = schedules::declare(schedules::DeclarationCauses { input }, Limits::default()).unwrap();
        let question = controller::ControllerQuestion {
            prepared: &fixture.prepared,
            bound: &bound,
            declaration: &declaration,
            search: &fixture.search,
            ridge: None,
            completed: true,
        };
        let evidence = controller::evaluate(&question).unwrap();
        let selected = &evidence.controller.attempts.last().unwrap().branches.as_ref().unwrap().ideal;
        assert_eq!((selected.lower.as_str(), selected.upper.as_str()), (ideal, ideal));
    }
}

/// Claim: a finite low-precision fence with no accepted rung refuses before the
/// controller kernel can invent a delivered wall, and after a candidate or a foreign
/// numeraire. Treating a missing selected rung as zero, or looking for it first, fails
/// the refusal assertions.
/// (´def:pnepoch:stage-errors´) (´tab:pnepoch:controls´)
/// ´claim:pnepoch:unselected-fence-refuses-before-controller´
/// ´test:crate:unselected-fence-refuses-before-controller´
#[test]
fn unselected_fence_refuses_before_controller() {
    let mut fixture = stage_fixture_with_last_burn("6");
    fixture.procedure.precision = Precision::AbsoluteWidthBits(vec![2]);
    fixture.procedure.grid = vec!["1".into(), "0".into()];
    fixture.procedure.maximum_iterations = 2;
    fixture.procedure.endpoint_grid = "1/64".into();
    let limits = Limits {
        work: 2_000_000_000,
        ..Limits::default()
    };
    let enclosure = fixture.procedure.enclosure.as_mut().unwrap();
    enclosure.store = limits.clone();
    enclosure.operation = limits;
    enclosure.refinement.precision = 2;
    enclosure.refinement.grid_ceiling = 64;
    let bound = BoundProcedure::new(&fixture.prepared.frozen, fixture.procedure.clone(), Limits::default()).unwrap();
    let question = controller::ControllerQuestion {
        prepared: &fixture.prepared,
        bound: &bound,
        declaration: &fixture.declaration,
        search: &fixture.search,
        ridge: None,
        completed: true,
    };
    let result = controller::evaluate(&question);
    assert!(
        matches!(&result, Err(controller::ControllerError::NoAcceptedRung)),
        "{result:?}"
    );
    let candidate = controller::ControllerQuestion {
        completed: false,
        ..ask(&fixture, &bound, &fixture.declaration)
    };
    let foreign = redeclared(&fixture.declaration, |input| input.numeraire = numeraire("other"));
    for earlier in [candidate, ask(&fixture, &bound, &foreign)] {
        assert!(matches!(
            controller::evaluate(&earlier),
            Err(controller::ControllerError::Evidence)
        ));
    }
}

/// Claim: Each comparison that stays undecided names its own stage, and an undecided wall that lacks only an exact representation refuses as an uncertified delivery; none of them has a burn image.
/// Reporting one stage for another, or the missing representation as an undecided comparison, changes the refusal below.
/// The ridge floor is set by hand beside the compiled subject, because at zero width only a wide ridge leaves a comparison undecided.
/// (´def:pnepoch:stage-errors´) (´rule:practice:focused-floor´)
/// ´claim:pnepoch:each-undecided-comparison-names-its-stage´
/// ´test:crate:each-undecided-comparison-names-its-stage´
#[test]
fn each_undecided_comparison_names_its_stage() {
    let mut fixture = stage_fixture();
    fixture.prepared.floor = Floor::RidgeImage;
    let bound = bind(&fixture, &fixture.procedure);
    let [wide, short] = [true, false].map(|decided| {
        let evidence = ridge_evidence(decided);
        ridge::replay(&evidence.procedure, &evidence.input, &evidence.record).unwrap()
    });
    let exact = schedules::Delivery::ExactRational;
    let grid = schedules::Delivery::Grid {
        quantum: "1/20".into(),
        maximum_error: "3/50".into(),
    };
    // The wall is 2 and the wide floor lies between 1/31 and 17/233, so the distance lies between 449/233 and 61/31.
    for (checked, [deadband, absolute, relative], delivery, stage) in [
        (&short, ["1/16", "1/8", "1/4"], &exact, Some(Stage::Floor)),
        // The deadband 39/40 of the wall is 39/20, inside that distance; so is the absolute cap of the next case.
        (&wide, ["39/40", "1/8", "1/4"], &exact, Some(Stage::Deadband)),
        (&wide, ["0", "39/20", "1/2"], &exact, Some(Stage::StepCap)),
        // The first grid point above the floor is 1/10. Its error can be 21/310, more than 3/50.
        (&wide, ["0", "2", "99/100"], &grid, Some(Stage::Delivery)),
        (&wide, ["0", "2", "99/100"], &exact, None),
    ] {
        let declaration = redeclared(&fixture.declaration, |input| {
            input.initialization.floor = Floor::RidgeImage;
            input.initialization.parameters.deadband = deadband.into();
            input.initialization.parameters.absolute_cap = absolute.into();
            input.initialization.parameters.relative_cap = relative.into();
            input.delivery = delivery.clone();
        });
        let question = controller::ControllerQuestion {
            ridge: Some(checked),
            ..ask(&fixture, &bound, &declaration)
        };
        let evidence = controller::evaluate(&question).unwrap();
        assert_eq!(evidence.burn_image, None);
        let stopped = match controller::replay(&question, &evidence) {
            Err(controller::ControllerError::Undecided(stage)) => Some(stage),
            Err(controller::ControllerError::Delivery) => None,
            other => panic!("unexpected outcome {other:?}"),
        };
        assert_eq!(stopped, stage);
    }
}

/// Claim: A controller record belongs to one prepared subject and one fence, its tilt starts from the first declared rung, and declaration and search are compared before the fence is prepared.
/// Accepting a foreign subject or an exchanged rung passes a record that this question never gave; another order changes the last two refusals.
/// (´def:pnepoch:stage-causes´) (´inv:meaning:caller-authority´)
/// ´claim:pnepoch:controller-record-belongs-to-its-subject-and-fence´
/// ´test:crate:controller-record-belongs-to-its-subject-and-fence´
#[test]
pub(super) fn controller_record_belongs_to_its_subject_and_fence() {
    let fixture = stage_fixture();
    let bound = bind(&fixture, &fixture.procedure);
    let question = ask(&fixture, &bound, &fixture.declaration);
    let other = stage_fixture_with_last_burn("7/2");
    let foreign = controller::ControllerQuestion {
        prepared: &other.prepared,
        ..ask(&fixture, &bound, &fixture.declaration)
    };
    assert!(matches!(
        controller::evaluate(&foreign),
        Err(controller::ControllerError::Evidence)
    ));
    let evidence = controller::evaluate(&question).unwrap();
    let mut exchanged = evidence.clone();
    exchanged.fence.selected = Some("0".into());
    exchanged.controller.inputs.accepted_rung = "0".into();
    assert!(matches!(
        controller::replay(&question, &exchanged),
        Err(controller::ControllerError::Evidence)
    ));

    let mut lower = fixture.procedure.clone();
    lower.grid = vec!["1/2".into(), "0".into()];
    let bound = bind(&fixture, &lower);
    let inputs = controller::evaluate(&ask(&fixture, &bound, &fixture.declaration))
        .unwrap()
        .controller
        .inputs;
    assert_eq!(inputs.accepted_rung, "1/2");
    // Half of 1 + 2/3.
    assert_eq!(inputs.cumulative_tilt, "5/6");

    let mut broken = fixture.procedure.clone();
    broken.fence.as_mut().unwrap().bleed_squared = "absent".into();
    let bound = bind(&fixture, &broken);
    let question = ask(&fixture, &bound, &fixture.declaration);
    assert!(matches!(
        controller::replay(&question, &evidence),
        Err(controller::ControllerError::Fence(_))
    ));
    let mut changed = evidence;
    changed.declaration.controller = "other".into();
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Evidence)
    ));
}

/// The subject of the source's own record, compiled again through the joined call: four Actors with one Registration each, who all burn 7/3 at price 2.
/// Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/tests/solve.rs, `singleton_hull_state`.
/// (´verif:pnepoch:captures´)
fn captured_subject() -> compiler::OrdinaryPrepared {
    use super::base::{named, row};
    use crate::{
        evidence::legacy_input::Role,
        preparation::epoch::{inputs, ledger::Destruction},
    };
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let burn = numeric.literal("7/3").unwrap();
    let mut parameters = super::parameter_causes();
    parameters.input.depth_mass = vec!["third".into(), "third".into(), "third".into(), "zero".into()];
    let mut causes = support::fixture();
    causes.ledger.boundaries[0].parameters = inputs::bind(parameters, Limits::default()).unwrap();
    causes.ledger.markers[1].destructions.clear();
    causes.ledger.acts.clear();
    causes.destinations.clear();
    causes.anchors.clear();
    for (sequence, actor) in (1..).zip(["third", "fourth", "seller", "buyer"]) {
        let act = row(
            sequence,
            actor,
            "Registration",
            vec![(Role::Binary, named("addr", actor), named("prof", actor))],
            &[],
        );
        let destruction = Destruction {
            address: actor.into(),
            amount: numeric.burn(&burn, "burn").unwrap(),
        };
        causes.ledger.markers[1].destructions.insert(actor.into(), destruction);
        causes.destinations.insert(act.cell.clone(), actor.into());
        causes.anchors.insert(actor.into());
        causes.ledger.acts.push(act);
    }
    compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 10_000).unwrap()
}

/// That subject with the operands of the source's question. Its declaration is the one of `stage_fixture`; its limits and the lower end of its bracket differ.
/// (´verif:pnepoch:captures´)
fn captured_fixture() -> StageFixture {
    let mut fixture = stage_fixture();
    fixture.prepared = captured_subject();
    fixture.search.bracket.lower = "1/2".into();
    let limits = Limits {
        work: 200_000_000,
        arithmetic_steps: 5_000_000,
        output_bytes: 32 * 1024 * 1024,
        ..Limits::default()
    };
    let procedure = &mut fixture.procedure;
    procedure.maximum_work = limits.work;
    procedure.maximum_solve_work = limits.work;
    procedure.maximum_replay_work = limits.work;
    let enclosure = procedure.enclosure.as_mut().unwrap();
    enclosure.store = limits.clone();
    enclosure.operation = limits;
    fixture
}

/// Claim: From the rows of the source's completed epoch of zero width, the controller gives the source's whole evidence, and a changed verdict refuses.
/// Any other hull, tilt, fence attempt, branch, wall or burn image fails the comparison. Declaration, search and procedure are captured operands and stay inputs; everything else is the source's output as literals, which the calculations beside them give as well.
/// (´fact:pnepoch:measured-controller-records´) (´verif:pnepoch:captures´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:completed-epoch-gives-the-source-evidence´
/// ´test:crate:completed-epoch-gives-the-source-evidence´
#[test]
fn completed_epoch_gives_the_source_evidence() {
    use crate::{
        evidence::{controller as record, solve},
        legacy::fence,
    };
    use std::collections::BTreeMap;
    let fixture = captured_fixture();
    let bound = bind(&fixture, &fixture.procedure);
    let question = ask(&fixture, &bound, &fixture.declaration);
    let evidence = controller::evaluate(&question).unwrap();
    // Every rate is (7/3−2)/1, so each hull is one point and the fence is zero.
    let rate = solve::Bounds {
        lower: "1/3".into(),
        upper: "1/3".into(),
    };
    let actors = ["buyer", "fourth", "seller", "third"];
    let fence = fence::Search {
        evidence: solve::Evidence {
            hull: BTreeMap::from(actors.map(|actor| (String::from(actor), rate.clone()))),
            attempts: vec![solve::Attempt {
                rung: "1".into(),
                margined_fence: solve::Bounds {
                    lower: "0".into(),
                    upper: "0".into(),
                },
                work: 0,
                completion: solve::Completion::Pass,
                stop: solve::AttemptStop::ComparisonSeparated,
                primitives: vec![],
            }],
            residual: None,
            primitives: vec![],
        },
        selected: Some("1".into()),
        operational_stop: None,
    };
    let inputs = Inputs {
        width: "0".into(),
        empty_live_domain: false,
        accepted_rung: "1".into(),
        // Three depths carry mass: 1 + 2/3 + 1/3.
        cumulative_tilt: "2".into(),
        bleed_squared: "1/400".into(),
        previous: "2".into(),
        floor: Floor::RationalThreeThirtySevenths,
        absolute_cap: "1/8".into(),
        relative_cap: "1/4".into(),
        deadband: "1/16".into(),
        bracket: fixture.search.bracket.clone(),
        stopping_width: "1/1024".into(),
        maximum_steps: 64,
        maximum_work: 2_000_000_000,
        maximum_replay_work: 2_000_000_000,
        delivery: Delivery::ExactRational,
    };
    let point = |value: &str| Range {
        lower: value.into(),
        upper: value.into(),
    };
    // The floor lies 71/37 below the wall 2, beyond the deadband 1/8 and the caps 1/8 and 1/2. The smaller cap leaves 2 − 1/8.
    let attempt = record::Attempt {
        precision: 2,
        stopped_at: None,
        inverse: None,
        floor_checks: vec![],
        branches: Some(record::Branches {
            zero_width: true,
            floor: Relation::Equal,
            deadband: Relation::Above,
            absolute_cap: Relation::Above,
            relative_cap: Relation::Above,
            direction: Relation::Below,
            proposal: point("3/37"),
            ideal: point("15/8"),
        }),
        delivered: Some("15/8".into()),
        delivery_error: Some(point("0")),
    };
    let expected = controller::Evidence {
        declaration: fixture.declaration.input().clone(),
        search: fixture.search.clone(),
        fence,
        controller: record::Record {
            procedure: fixture.procedure.clone(),
            inputs,
            attempts: vec![attempt],
            verdict: record::Verdict::Delivered,
        },
        burn_image: Some("15/8".into()),
    };
    assert_eq!(evidence, expected);
    assert_eq!(controller::replay(&question, &evidence).unwrap().evidence(), &expected);
    let mut changed = evidence;
    changed.controller.verdict = record::Verdict::Indecisive;
    assert!(matches!(
        controller::replay(&question, &changed),
        Err(controller::ControllerError::Kernel(
            crate::preparation::controller::Error::Evidence
        ))
    ));
}

/// Claim: With the same operands, a width of 1/2 and a bracket from 1/8, the kernel repeats the source's inversion: four coordinates, each with the exact bounds of the gain less its target, its sign, its Work and the arithmetic steps so far. The fourth stays undecided.
/// Another target, order, rounding or stage changes a figure below. A changed bound, certificate or Work refuses, each by the comparison that owns it.
/// Work and steps belong to the pinned nrz revision and change with it. Its certificates are not repeated here.
/// (´fact:pnepoch:measured-controller-records´) (´verif:pnepoch:captures´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:kernel-repeats-the-source-inversion´
/// ´test:crate:kernel-repeats-the-source-inversion´
#[test]
fn kernel_repeats_the_source_inversion() {
    use crate::{
        evidence::{
            controller::{Attempt, Verdict},
            primitive::Node,
            wall::{Record, Sign},
        },
        preparation::{controller as kernel, wall},
    };
    use nrz_cas::limits::Budget;
    let fixture = captured_fixture();
    let bound = bind(&fixture, &fixture.procedure);
    let question = ask(&fixture, &bound, &fixture.declaration);
    let mut input = controller::evaluate(&question).unwrap().controller.inputs;
    input.width = "1/2".into();
    input.bracket.lower = "1/8".into();
    let record = kernel::evaluate(&fixture.procedure, &input, None).unwrap().record;
    let undecided = Attempt {
        precision: 2,
        stopped_at: Some(Stage::InverseGain),
        inverse: record.attempts[0].inverse.clone(),
        floor_checks: vec![],
        branches: None,
        delivered: None,
        delivery_error: None,
    };
    assert_eq!(record.attempts, [undecided]);
    assert_eq!(record.verdict, Verdict::Indecisive);

    let inverse = record.attempts[0].inverse.as_ref().unwrap();
    let expected = [
        ("1/8", ["9/16", "5/8"], Sign::Positive, 21_228_608, 580_402),
        ("1", ["-3/8", "-5/16"], Sign::Negative, 18_632_641, 1_089_043),
        ("9/16", ["-1/4", "-3/16"], Sign::Negative, 24_362_695, 1_744_481),
        ("11/32", ["-1/16", "0"], Sign::Indecisive, 23_103_647, 2_371_362),
    ];
    assert_eq!(inverse.steps.len(), expected.len());
    let mut b = Budget::new(Limits::default()).unwrap();
    for (step, (coordinate, exact, sign, work, arithmetic_steps)) in inverse.steps.iter().zip(expected) {
        let (query, evidence) = (&step.primitive.query, &step.primitive.evidence);
        assert_eq!(query.coordinates[0].lower, coordinate);
        // The target is 1/(2·5/4·2·1/2).
        assert_eq!(query.nodes[24], Node::Rational("2/5".into()));
        let bounds = evidence.bounds.as_ref().unwrap();
        let bounds = [bounds.lower(), bounds.upper()].map(|x| x.exact_string(&mut b).unwrap());
        assert_eq!(bounds, exact);
        assert_eq!((step.sign, step.work), (sign, work));
        assert_eq!(evidence.usage.arithmetic_steps, arithmetic_steps);
    }
    assert!(inverse.target.is_none() && inverse.indecisive);
    assert_eq!(inverse.bisections, 1);
    assert_eq!(inverse.bisection_work, [24_364_647]);
    assert_eq!(inverse.work, 87_342_017);

    assert!(kernel::replay(&fixture.procedure, &input, None, &record).is_ok());
    let refusal = |change: fn(&mut Record)| {
        let mut changed = record.clone();
        change(changed.attempts[0].inverse.as_mut().unwrap());
        kernel::replay(&fixture.procedure, &input, None, &changed).unwrap_err()
    };
    let without_bounds = refusal(|inverse| inverse.steps[0].primitive.evidence.bounds = None);
    assert!(matches!(without_bounds, kernel::Error::Inverse(wall::Error::Record)));
    let other_certificate = refusal(|inverse| {
        let evidence = &mut inverse.steps[0].primitive.evidence;
        evidence.attachment.as_mut().unwrap().certificate.grid += 1;
    });
    assert!(matches!(other_certificate, kernel::Error::Inverse(wall::Error::Attachment)));
    let other_work = refusal(|inverse| inverse.bisection_work[0] += 1);
    assert!(matches!(other_work, kernel::Error::Inverse(wall::Error::Record)));
}

/// Claim: a wide completed subject selects rung 1/2, and replay names the last
/// undecided attempt rather than the earlier inverse stop.
/// (´tab:pnepoch:controls´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:later-controller-attempt-keeps-its-stage´
/// ´test:crate:later-controller-attempt-keeps-its-stage´
#[test]
fn later_controller_attempt_keeps_its_stage() {
    let mut fixture = stage_fixture_with_last_burn("17");
    fixture.search.bracket = Range {
        lower: "2".into(),
        upper: "4".into(),
    };
    fixture.search.stopping_width = "4".into();
    fixture.procedure.precision = Precision::AbsoluteWidthBits(vec![2, 6]);
    fixture.procedure.enclosure.as_mut().unwrap().refinement.precision = 2;
    fixture.declaration = redeclared(&fixture.declaration, |input| {
        input.refinement.precision_bits = vec![2, 6];
    });
    let bound = bind(&fixture, &fixture.procedure);
    let question = ask(&fixture, &bound, &fixture.declaration);
    let evidence = controller::evaluate(&question).unwrap();
    assert_eq!(evidence.controller.inputs.width, "14");
    assert_eq!(evidence.controller.inputs.accepted_rung, "1/2");
    assert_eq!(evidence.controller.inputs.cumulative_tilt, "5/3");
    assert_eq!(evidence.controller.attempts.len(), 2);
    assert_eq!(evidence.controller.attempts[0].stopped_at, Some(Stage::InverseGain));
    assert_eq!(evidence.controller.attempts[1].stopped_at, Some(Stage::Deadband));
    assert!(matches!(
        controller::replay(&question, &evidence),
        Err(controller::ControllerError::Undecided(Stage::Deadband))
    ));
}
