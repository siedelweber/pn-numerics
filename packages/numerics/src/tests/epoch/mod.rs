//! Checked epoch-input controls over private original causes.
//! (´def:pnepoch:checked-inputs´) (´tab:pnepoch:controls´)

use crate::{
    evidence::{floor::Floor, legacy_input::LiteralDefinition},
    exact::value::NumericContext,
    preparation::epoch::{inputs, schedules},
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::limits::Limits;
use std::collections::BTreeMap;

mod base;
mod cells;
mod conservation;
mod controller;
mod gates;
mod ledger;
mod schedule;
mod support;

fn numeraire(identity: &str) -> crate::exact::value::units::Numeraire {
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(100, 100)).unwrap();
    let one = numeric.literal("1").unwrap();
    let amount = numeric.burn_per_action(&one, "burn").unwrap();
    numeric.numeraire(identity, &amount).unwrap()
}

pub(crate) fn parameter_causes() -> inputs::ParameterCauses {
    // These literals transcribe the source capture (´fact:pnepoch:measured-d1´).
    let edition = ("numeric".into(), "constants".into(), 1);
    let nu = numeraire("nu");
    let families = [
        ("Registration", "Identity"),
        ("Publish", "Economic"),
        ("Owner", "Economic"),
        ("Bid", "Economic"),
        ("Opinion", "Tribal"),
        ("Affinity", "Epistemic"),
        ("Tag", "Epistemic"),
        ("Participant", "Relational"),
        ("Invitation", "Relational"),
        ("Review", "Tribal"),
        ("Reference", "Epistemic"),
        ("Join Request", "Relational"),
        ("Accept", "Relational"),
        ("Ratify", "Relational"),
        ("Send", "Minimal"),
        ("De-invite", "Minimal"),
        ("Leave", "Minimal"),
        ("Withdraw", "Minimal"),
        ("Rescind", "Minimal"),
    ];
    let mut profiles: Vec<_> = families
        .iter()
        .map(|(family, domain)| inputs::FamilyProfile {
            family: (*family).into(),
            name: "declared".into(),
            edition: edition.clone(),
            weights: BTreeMap::from([((*domain).into(), "one".into())]),
        })
        .collect();
    profiles[7].weights = BTreeMap::from([("Relational".into(), "third".into()), ("Epistemic".into(), "rest".into())]);
    let mut profile_domains: BTreeMap<String, Vec<String>> = families
        .iter()
        .map(|(family, domain)| ((*family).into(), vec![(*domain).into()]))
        .collect();
    for family in ["Participant", "Invitation"] {
        profile_domains.get_mut(family).unwrap().push("Epistemic".into());
    }
    for family in ["Review", "Reference"] {
        profile_domains.insert(family.into(), vec!["Tribal".into(), "Epistemic".into()]);
    }
    profile_domains.insert("Send".into(), vec!["Relational".into(), "Minimal".into()]);
    let domain_weights = ["Identity", "Economic", "Tribal", "Epistemic", "Relational", "Minimal"]
        .into_iter()
        .map(|domain| (domain.into(), if domain == "Economic" { "rest" } else { "one" }.into()))
        .collect();
    inputs::ParameterCauses {
        input: inputs::ParameterInput {
            boundary: 1,
            edition: edition.clone(),
            numeraire: nu.clone(),
            profiles,
            domain_weights,
            hop_limit: "hops".into(),
            self_base: "one".into(),
            depth_mass: vec!["third".into(), "rest".into()],
        },
        edition: inputs::ResolvedEdition {
            id: edition,
            floor: Floor::RationalThreeThirtySevenths,
            numeraire: nu,
            domain_profiles: vec!["declared".into()],
            constants: [
                ("one", "1"),
                ("zero", "0"),
                ("negative", "-1/3"),
                ("third", "1/3"),
                ("rest", "2/3"),
                ("hops", "4"),
                ("bleed", "1/400"),
            ]
            .into_iter()
            .map(|(name, value)| LiteralDefinition {
                name: name.into(),
                value: value.into(),
            })
            .collect(),
        },
        profile_domains,
    }
}

fn declaration_causes() -> schedules::DeclarationCauses {
    // These literals transcribe the source capture (´fact:pnepoch:measured-d1´).
    schedules::DeclarationCauses {
        input: schedules::ScheduleInput {
            controller: "canonical-interim-v1".into(),
            announced_at: 0,
            initialization: schedules::InitializationInput {
                floor: Floor::RationalThreeThirtySevenths,
                wall: "1/2".into(),
                parameters: schedules::ControllerParameters {
                    absolute_cap: "1/8".into(),
                    relative_cap: "1/4".into(),
                    deadband: "1/16".into(),
                    margin: "5/4".into(),
                },
                policy_floor: "3/2".into(),
                effective_boundary: 1,
            },
            numeraire: numeraire("nu"),
            delivery: schedules::Delivery::Grid {
                quantum: "1/128".into(),
                maximum_error: "1/64".into(),
            },
            refinement: schedules::Refinement {
                precision_bits: vec![8, 16],
                maximum_work: 10_000,
                maximum_replay_work: 12_000,
            },
        },
    }
}

/// Claim: In a selected edition, domain, profile and literal defects retain the source's first numerical refusal.
/// Moving weight parsing before the absent-domain check fails `ProfileIdentity`.
/// (´def:pnepoch:checked-inputs´)
/// ´claim:pnepoch:inputs-with-several-defects-report-the-first´
/// ´test:crate:inputs-with-several-defects-report-the-first´
#[test]
fn inputs_with_several_defects_report_the_first() {
    let good = parameter_causes();
    let checked = inputs::bind(good.clone(), Limits::default()).unwrap();
    assert_eq!(checked.input(), &good.input);
    assert_eq!(checked.edition(), &good.edition);
    let mut wrong = good.clone();
    wrong.input.edition.2 = 2;
    wrong.input.domain_weights.insert("unknown".into(), "negative".into());
    assert_eq!(inputs::bind(wrong, Limits::default()), Err(inputs::InputError::Edition));
    let mut wrong = good.clone();
    wrong.input.edition.2 = 2;
    wrong.input.numeraire = numeraire("other");
    assert_eq!(inputs::bind(wrong, Limits::default()), Err(inputs::InputError::Edition));
    let mut wrong = good.clone();
    wrong.input.domain_weights.remove("Identity");
    wrong.input.domain_weights.insert("unknown".into(), "negative".into());
    assert_eq!(inputs::bind(wrong, Limits::default()), Err(inputs::InputError::UnknownDomain));
    let mut wrong = good.clone();
    wrong.input.profiles[0].edition.2 = 2;
    wrong.profile_domains.remove("Registration");
    wrong.input.profiles[0].weights.insert("Identity".into(), "negative".into());
    assert_eq!(inputs::bind(wrong, Limits::default()), Err(inputs::InputError::MixedEdition));
    let mut wrong = good.clone();
    wrong.profile_domains.remove("Registration");
    wrong.input.profiles[0].weights.insert("Identity".into(), "negative".into());
    assert_eq!(
        inputs::bind(wrong, Limits::default()),
        Err(inputs::InputError::ProfileIdentity)
    );
    // The weight is negative and its domain is foreign; the sign is checked first.
    let mut wrong = good.clone();
    wrong.input.profiles[0].weights.insert("Economic".into(), "negative".into());
    assert_eq!(
        inputs::bind(wrong, Limits::default()),
        Err(inputs::InputError::NegativeProfile)
    );
}

/// Claim: A changed edition, numeraire or unanchored cell author refuses despite equal-looking numerical values, and so does a foreign price in the joined call, or a foreign subject, numeraire, margin or floor in a controller question.
/// Without the numeraire comparison its question passes; without the edition comparison the refusal is only a later `MixedEdition`; a base that passes over an unanchored cell accepts the changed author, and a controller without one of its comparisons the changed question.
/// (´inv:meaning:caller-authority´) (´def:pnepoch:checked-inputs´)
/// ´claim:pnepoch:exchanged-question-with-equal-result-refuses´
/// ´test:crate:exchanged-question-with-equal-result-refuses´
#[test]
fn exchanged_question_with_equal_result_refuses() {
    let good = parameter_causes();
    let mut edition = good.clone();
    edition.input.edition.2 += 1;
    assert_eq!(inputs::bind(edition, Limits::default()), Err(inputs::InputError::Edition));
    let mut unit = good;
    unit.input.numeraire = numeraire("other");
    assert_eq!(inputs::bind(unit, Limits::default()), Err(inputs::InputError::Units));
    ledger::exchanged_price_with_equal_result_refuses();
    base::exchanged_cell_author_refuses();
    support::exchanged_join_price_refuses();
    controller::controller_question_retains_fence_and_original_declaration();
    controller::controller_record_belongs_to_its_subject_and_fence();
}

/// Claim: The numerical declaration, the ledger, the cells, the base, the support, the schedule and the gates keep captured fields, first refusals and exhausted operations in source order.
/// Reordering wall, parameter and delivery checks changes the first refusal below.
/// Sorting the ledger's acts changes the operation at which the second of two supplied orders stops; clipping a cell while it is summed changes the operation one step below; a context renewed between ledger and support removes the refusal at 357 steps, an allowance renewed after the debits or between rounds the one at 1127, and one renewed between the steps of a schedule the one at 178.
/// (´def:pnepoch:checked-inputs´) (´fact:pnepoch:measured-d2´) (´fact:pnepoch:measured-d3´) (´fact:pnepoch:measured-d4´) (´fact:pnepoch:measured-d5-gates´) (´fact:pnepoch:measured-d5-controller´)
/// ´claim:pnepoch:captured-source-case-keeps-fields-and-refusal´
/// ´test:crate:captured-source-case-keeps-fields-and-refusal´
#[test]
fn captured_source_case_keeps_fields_and_refusal() {
    let good = declaration_causes();
    let checked = schedules::declare(good.clone(), Limits::default()).unwrap();
    assert_eq!(checked.input(), &good.input);
    let mut wrong = good.clone();
    wrong.input.initialization.wall = "0".into();
    wrong.input.initialization.parameters.margin = "1".into();
    assert_eq!(
        schedules::declare(wrong, Limits::default()),
        Err(schedules::DeclarationError::InitialWall)
    );
    let mut wrong = good.clone();
    wrong.input.initialization.parameters.margin = "1".into();
    wrong.input.delivery = schedules::Delivery::Grid {
        quantum: "0".into(),
        maximum_error: "0".into(),
    };
    assert_eq!(
        schedules::declare(wrong, Limits::default()),
        Err(schedules::DeclarationError::Parameters)
    );
    let mut wrong = good;
    wrong.input.delivery = schedules::Delivery::Grid {
        quantum: "0".into(),
        maximum_error: "0".into(),
    };
    wrong.input.refinement.maximum_work = 0;
    assert_eq!(
        schedules::declare(wrong, Limits::default()),
        Err(schedules::DeclarationError::Delivery)
    );
    ledger::captured_source_ledger_order_keeps_fault();
    cells::source_cells_keep_fields_and_refusal();
    base::base_rows_keep_source_fractions_and_cells();
    support::support_matches_literal_reach_at_its_exact_limit();
    support::shared_allowance_exhausts_across_steps();
}

/// Claim: Each numerical parameter refusal retains its distinct source path and nearest valid case.
/// A changed refusal or a rejected valid neighbour disproves that numerical projection.
/// (´rule:practice:focused-floor´) (´def:pnepoch:checked-inputs´)
/// ´claim:pnepoch:parameter-paths-retain-refusals´
/// ´test:crate:parameter-paths-retain-refusals´
#[test]
fn parameter_paths_retain_refusals() {
    let good = parameter_causes();
    let refuse = |mutate: fn(&mut inputs::ParameterCauses), expected| {
        let mut cause = good.clone();
        mutate(&mut cause);
        assert_eq!(inputs::bind(cause, Limits::default()), Err(expected));
    };
    // The hop limit is wrong too, so an exchanged order shows.
    refuse(
        |c| {
            c.input.domain_weights.remove("Identity");
            c.input.hop_limit = "negative".into();
        },
        inputs::InputError::MissingDomainWeight,
    );
    refuse(
        |c| {
            c.input.domain_weights.insert("Identity".into(), "negative".into());
        },
        inputs::InputError::NegativeDomainWeight,
    );
    refuse(
        |c| {
            c.input.domain_weights.insert("Identity".into(), "absent".into());
        },
        inputs::InputError::Constant,
    );
    refuse(
        |c| {
            c.input.hop_limit = "zero".into();
        },
        inputs::InputError::HopLimit,
    );
    refuse(
        |c| {
            c.input.hop_limit = "third".into();
        },
        inputs::InputError::HopLimit,
    );
    refuse(
        |c| {
            c.input.hop_limit = "absent".into();
        },
        inputs::InputError::Constant,
    );
    // An integer, so that only its sign refuses it.
    refuse(
        |c| {
            c.edition.constants[2].value = "-4".into();
            c.input.hop_limit = "negative".into();
        },
        inputs::InputError::HopLimit,
    );
    refuse(
        |c| {
            c.input.depth_mass.extend(["zero".into(), "zero".into(), "zero".into()]);
        },
        inputs::InputError::DepthMass,
    );
    parameter_later_refusals(&good);
    let mut valid = good.clone();
    valid.input.domain_weights.insert("Identity".into(), "zero".into());
    assert!(inputs::bind(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.profiles[0].weights.insert("Economic".into(), "zero".into());
    assert!(inputs::bind(valid, Limits::default()).is_ok());
    let mut valid = good;
    valid.input.depth_mass.extend(["zero".into(), "zero".into()]);
    assert!(inputs::bind(valid, Limits::default()).is_ok());
}

fn parameter_later_refusals(good: &inputs::ParameterCauses) {
    let refuse = |mutate: fn(&mut inputs::ParameterCauses), expected| {
        let mut cause = good.clone();
        mutate(&mut cause);
        assert_eq!(inputs::bind(cause, Limits::default()), Err(expected));
    };
    // The self base is wrong too, so an exchanged order shows.
    refuse(
        |c| {
            c.input.profiles.pop();
            c.input.self_base = "negative".into();
        },
        inputs::InputError::MissingProfile,
    );
    refuse(
        |c| {
            c.input.profiles[0].weights.insert("Identity".into(), "third".into());
        },
        inputs::InputError::ProfileSum,
    );
    refuse(
        |c| {
            c.input.profiles[0].weights = BTreeMap::from([("Economic".into(), "one".into())]);
        },
        inputs::InputError::ProfileSupport,
    );
    refuse(
        |c| {
            c.input.profiles[0].name = "other".into();
        },
        inputs::InputError::ProfileIdentity,
    );
    refuse(
        |c| {
            c.input.profiles.push(c.input.profiles[0].clone());
        },
        inputs::InputError::ProfileIdentity,
    );
    refuse(
        |c| {
            c.input.self_base = "zero".into();
        },
        inputs::InputError::SelfBase,
    );
    refuse(
        |c| {
            c.input.self_base = "negative".into();
        },
        inputs::InputError::SelfBase,
    );
    refuse(
        |c| {
            c.input.self_base = "absent".into();
        },
        inputs::InputError::Constant,
    );
    refuse(
        |c| {
            c.input.depth_mass.clear();
        },
        inputs::InputError::DepthMass,
    );
    refuse(
        |c| {
            c.input.depth_mass = vec!["rest".into(), "rest".into(), "negative".into()];
        },
        inputs::InputError::DepthMass,
    );
}

/// Claim: Each numerical declaration path keeps the selected source refusal and boundary.
/// A changed refusal or a rejected boundary disproves that declaration projection.
/// (´rule:practice:focused-floor´) (´def:pnepoch:checked-inputs´)
/// ´claim:pnepoch:declaration-paths-retain-refusals´
/// ´test:crate:declaration-paths-retain-refusals´
#[test]
fn declaration_paths_retain_refusals() {
    let good = declaration_causes();
    let refuse = |mutate: fn(&mut schedules::DeclarationCauses), expected| {
        let mut cause = good.clone();
        mutate(&mut cause);
        assert_eq!(schedules::declare(cause, Limits::default()), Err(expected));
    };
    refuse(
        |c| c.input.initialization.wall = "0".into(),
        schedules::DeclarationError::InitialWall,
    );
    refuse(
        |c| {
            c.input.initialization.floor = Floor::RidgeImage;
            c.input.initialization.wall = "0".into();
        },
        schedules::DeclarationError::InitialWall,
    );
    refuse(
        |c| c.input.initialization.policy_floor = "0".into(),
        schedules::DeclarationError::InitialWall,
    );
    refuse(
        |c| c.input.initialization.policy_floor = "1/4".into(),
        schedules::DeclarationError::InitialWall,
    );
    refuse(
        |c| c.input.initialization.wall = "1/16".into(),
        schedules::DeclarationError::InitialWall,
    );
    refuse(
        |c| c.input.initialization.parameters.absolute_cap = "0".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| c.input.initialization.parameters.relative_cap = "1".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| c.input.initialization.parameters.relative_cap = "0".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| c.input.initialization.parameters.deadband = "1".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| c.input.initialization.parameters.deadband = "-1/16".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| c.input.initialization.parameters.deadband = "x".into(),
        schedules::DeclarationError::Arithmetic(nrz_cas::Fault::invalid(
            nrz_cas::InvalidCode::Literal,
            nrz_cas::Location::new("rational parsing"),
        )),
    );
    refuse(
        |c| c.input.initialization.parameters.margin = "1".into(),
        schedules::DeclarationError::Parameters,
    );
    refuse(
        |c| {
            c.input.delivery = schedules::Delivery::Grid {
                quantum: "0".into(),
                maximum_error: "1/64".into(),
            }
        },
        schedules::DeclarationError::Delivery,
    );
    refuse(
        |c| {
            c.input.delivery = schedules::Delivery::Grid {
                quantum: "1/128".into(),
                maximum_error: "0".into(),
            }
        },
        schedules::DeclarationError::Delivery,
    );
    refuse(
        |c| {
            c.input.delivery = schedules::Delivery::Grid {
                quantum: "1/128".into(),
                maximum_error: "1/256".into(),
            }
        },
        schedules::DeclarationError::Delivery,
    );
    refuse(
        |c| c.input.initialization.wall = "1/3".into(),
        schedules::DeclarationError::Delivery,
    );
    declaration_refinement_refusals(&good);
    declaration_valid_boundaries(&good);
}

fn declaration_refinement_refusals(good: &schedules::DeclarationCauses) {
    let refuse = |mutate: fn(&mut schedules::DeclarationCauses), expected| {
        let mut cause = good.clone();
        mutate(&mut cause);
        assert_eq!(schedules::declare(cause, Limits::default()), Err(expected));
    };
    refuse(
        |c| c.input.refinement.precision_bits.clear(),
        schedules::DeclarationError::Refinement,
    );
    refuse(
        |c| c.input.refinement.precision_bits.reverse(),
        schedules::DeclarationError::Refinement,
    );
    refuse(
        |c| c.input.refinement.precision_bits = vec![8, 8],
        schedules::DeclarationError::Refinement,
    );
    refuse(
        |c| c.input.refinement.precision_bits[0] = 0,
        schedules::DeclarationError::Refinement,
    );
    refuse(
        |c| c.input.refinement.maximum_work = 0,
        schedules::DeclarationError::Refinement,
    );
    refuse(
        |c| c.input.refinement.maximum_replay_work = 0,
        schedules::DeclarationError::Refinement,
    );
}

fn declaration_valid_boundaries(good: &schedules::DeclarationCauses) {
    let mut valid = good.clone();
    valid.input.initialization.policy_floor = "1/2".into();
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.delivery = schedules::Delivery::ExactRational;
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.initialization.floor = Floor::RidgeImage;
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.initialization.parameters.deadband = "0".into();
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.initialization.wall = "3/37".into();
    valid.input.delivery = schedules::Delivery::ExactRational;
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.initialization.floor = Floor::RidgeImage;
    valid.input.initialization.wall = "1/16".into();
    valid.input.delivery = schedules::Delivery::ExactRational;
    assert!(schedules::declare(valid, Limits::default()).is_ok());
    let mut valid = good.clone();
    valid.input.delivery = schedules::Delivery::Grid {
        quantum: "1/128".into(),
        maximum_error: "1/128".into(),
    };
    assert!(schedules::declare(valid, Limits::default()).is_ok());
}

/// Claim: A spent constructor allowance returns an arithmetic refusal and no checked carrier.
/// A partial carrier, a changed fault or an allowance renewed for each profile fails this control.
/// (´rule:practice:focused-floor´) (´tab:pnepoch:allowances´)
/// ´claim:pnepoch:epoch-constructor-budgets-refuse-without-checked-values´
/// ´test:crate:epoch-constructor-budgets-refuse-without-checked-values´
#[test]
fn epoch_constructor_budgets_refuse_without_checked_values() {
    let limits = Limits {
        work: 1,
        ..Limits::default()
    };
    assert!(matches!(
        inputs::bind(parameter_causes(), limits.clone()),
        Err(inputs::InputError::Arithmetic(nrz_cas::Fault {
            kind: nrz_cas::FaultKind::Exhausted { .. },
            ..
        }))
    ));
    assert!(matches!(
        schedules::declare(declaration_causes(), limits),
        Err(schedules::DeclarationError::Arithmetic(nrz_cas::Fault {
            kind: nrz_cas::FaultKind::Exhausted { .. },
            ..
        }))
    ));
    // The three faults below are those of source runs at the same Work limits (´fact:pnepoch:measured-d1´).
    // The parameters pass at the limit 10,000 when each profile renews the allowance.
    let mid = Limits {
        work: 1000,
        ..Limits::default()
    };
    assert_eq!(
        inputs::bind(parameter_causes(), mid.clone()),
        Err(inputs::InputError::Arithmetic(nrz_cas::Fault::exhausted(
            nrz_cas::limits::BudgetKind::Work,
            1000,
            1031,
            nrz_cas::Location::new("decimal digits"),
        )))
    );
    let later = Limits {
        work: 10_000,
        ..Limits::default()
    };
    assert_eq!(
        inputs::bind(parameter_causes(), later),
        Err(inputs::InputError::Arithmetic(nrz_cas::Fault::exhausted(
            nrz_cas::limits::BudgetKind::Work,
            10_000,
            10_015,
            nrz_cas::Location::new("rational addition"),
        )))
    );
    assert_eq!(
        schedules::declare(declaration_causes(), mid),
        Err(schedules::DeclarationError::Arithmetic(nrz_cas::Fault::exhausted(
            nrz_cas::limits::BudgetKind::Work,
            1000,
            1003,
            nrz_cas::Location::new("decimal digits"),
        )))
    );
}
