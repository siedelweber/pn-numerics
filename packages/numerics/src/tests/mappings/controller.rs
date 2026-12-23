//! Typed numerical projections of packages/host/tests/data/controller-carriers.json at 69badaa8 (blob 78a13e337a0f783e41822d3f0c4058020af8fae3).
//! Source licence: AGPL-3.0-only. (´dec:pnmap:fixtures´)

use super::corpus::{comparison, field, floor, item, number, text, wall as corpus_wall};
use crate::evidence::{
    comparison::{ComparisonRecordV2, DefiningProof},
    controller::{
        Delivery, Inputs,
        v2::{Attempt, Branches, Context, Error, Record, ResultKind, Stage},
    },
    preparation_procedure::{Equality, Procedure},
    primitive::Range,
    procedure::Precision,
    wall,
};
use crate::exact::value::Floor;
use nrz_cas::limits::{Budget, Limits};
use serde_json::Value;
use std::collections::BTreeSet;

fn decimal(value: &Value) -> u64 {
    text(value).parse().expect("pinned controller corpus decimal")
}

fn exact(value: &Value) -> String {
    text(item(value, 0)).into()
}

fn range(value: &Value) -> Range {
    Range {
        lower: exact(item(value, 0)),
        upper: exact(item(value, 1)),
    }
}

fn stage(value: &Value) -> Stage {
    match number(item(value, 0)) {
        0 => Stage::Floor,
        1 => Stage::InverseGain,
        2 => Stage::Deadband,
        3 => Stage::Direction,
        4 => Stage::AbsoluteCap,
        5 => Stage::RelativeCap,
        6 => Stage::Delivery,
        _ => panic!("pinned controller corpus stage code"),
    }
}

fn optional<T>(value: &Value, f: impl FnOnce(&Value) -> T) -> Option<T> {
    if value.is_null() { None } else { Some(f(value)) }
}

fn comparison_record(value: &Value) -> ComparisonRecordV2 {
    assert!(
        item(value, 3).as_array().expect("query array").is_empty(),
        "selected floor checks carry no query records"
    );
    ComparisonRecordV2 {
        wall: corpus_wall(item(value, 1)),
        floor: floor(item(value, 2)),
        queries: Vec::new(),
        comparison: comparison(item(value, 4)),
        work: decimal(item(value, 5)),
    }
}

fn procedure(value: &Value) -> Procedure {
    let edition = item(value, 0);
    let precision = item(value, 5);
    let sequence = || {
        item(precision, 1)
            .as_array()
            .expect("precision sequence")
            .iter()
            .map(|bits| u32::try_from(decimal(bits)).expect("precision fits u32"))
            .collect()
    };
    Procedure {
        edition: (
            text(item(edition, 0)).into(),
            text(item(edition, 1)).into(),
            decimal(item(edition, 2)),
        ),
        boundary: decimal(item(value, 1)),
        name: text(item(value, 2)).into(),
        backend: text(item(value, 3)).into(),
        primitives: BTreeSet::new(),
        precision: match number(item(precision, 0)) {
            0 => Precision::ExactRational,
            1 => Precision::BinaryBits(sequence()),
            2 => Precision::AbsoluteWidthBits(sequence()),
            _ => panic!("pinned precision code"),
        },
        equality: Equality::ExactRationalOnly,
        grid: Vec::new(),
        margin: exact(item(value, 8)),
        maximum_work: decimal(item(value, 9)),
        maximum_solve_work: decimal(item(value, 10)),
        maximum_replay_work: decimal(item(value, 11)),
        maximum_iterations: decimal(item(value, 12)),
        endpoint_grid: exact(item(value, 13)),
        enclosure: None,
        fence: None,
    }
}

fn inputs(value: &Value) -> Inputs {
    Inputs {
        width: text(field(value, "width")).into(),
        empty_live_domain: false,
        accepted_rung: "0".into(),
        cumulative_tilt: "1".into(),
        bleed_squared: "1/400".into(),
        previous: text(field(value, "previous")).into(),
        floor: match number(field(value, "floor")) {
            0 => Floor::RationalThreeThirtySevenths,
            1 => Floor::RidgeImage,
            _ => panic!("floor code"),
        },
        absolute_cap: text(field(value, "absolute_cap")).into(),
        relative_cap: text(field(value, "relative_cap")).into(),
        deadband: text(field(value, "deadband")).into(),
        bracket: Range {
            lower: "1/20".into(),
            upper: "3/4".into(),
        },
        stopping_width: "1/100".into(),
        maximum_steps: 10,
        maximum_work: 1_000_000,
        maximum_replay_work: 1_000_000,
        delivery: if field(value, "delivery") == "exact" {
            Delivery::ExactRational
        } else {
            Delivery::Grid {
                quantum: text(field(value, "quantum")).into(),
                maximum_error: text(field(value, "maximum_error")).into(),
            }
        },
    }
}

fn inputs_payload(value: &Value) -> Inputs {
    let delivery = item(value, 15);
    Inputs {
        width: exact(item(value, 0)),
        empty_live_domain: item(value, 1).as_bool().expect("encoded live-domain flag"),
        accepted_rung: exact(item(value, 2)),
        cumulative_tilt: exact(item(value, 3)),
        bleed_squared: exact(item(value, 4)),
        previous: exact(item(value, 5)),
        floor: floor(item(value, 6)),
        absolute_cap: exact(item(value, 7)),
        relative_cap: exact(item(value, 8)),
        deadband: exact(item(value, 9)),
        bracket: range(item(value, 10)),
        stopping_width: exact(item(value, 11)),
        maximum_steps: decimal(item(value, 12)),
        maximum_work: decimal(item(value, 13)),
        maximum_replay_work: decimal(item(value, 14)),
        delivery: match number(item(delivery, 0)) {
            0 => Delivery::ExactRational,
            1 => Delivery::Grid {
                quantum: exact(item(delivery, 1)),
                maximum_error: exact(item(delivery, 2)),
            },
            _ => panic!("encoded delivery code"),
        },
    }
}

fn inverse(value: &Value) -> wall::Record {
    assert!(
        item(value, 1).as_array().expect("inverse steps").is_empty(),
        "selected inverse has no steps"
    );
    assert!(
        item(value, 3).as_array().expect("inverse work").is_empty(),
        "selected inverse has no bisection work"
    );
    wall::Record {
        target: optional(item(value, 0), range),
        steps: Vec::new(),
        bisections: decimal(item(value, 2)),
        bisection_work: Vec::new(),
        branches: None,
        indecisive: item(value, 5).as_bool().expect("inverse indecision flag"),
        work: decimal(item(value, 6)),
    }
}

fn branches(value: &Value) -> Branches {
    Branches {
        zero_width: item(value, 0).as_bool().expect("zero width flag"),
        floor: optional(item(value, 1), comparison),
        deadband: optional(item(value, 2), comparison),
        absolute_cap: optional(item(value, 3), comparison),
        relative_cap: optional(item(value, 4), comparison),
        direction: optional(item(value, 5), comparison),
        proposal: range(item(value, 6)),
        ideal: optional(item(value, 7), range),
    }
}

fn result(value: &Value) -> ResultKind {
    match number(item(value, 0)) {
        0 => ResultKind::Delivered,
        1 => ResultKind::Indecisive {
            stage: stage(item(value, 1)),
            comparison: comparison(item(value, 2)),
        },
        2 => ResultKind::Operational {
            stage: stage(item(value, 1)),
            cause: number(item(value, 2)),
        },
        3 => ResultKind::Refused {
            stage: stage(item(value, 1)),
            comparison: comparison(item(value, 2)),
        },
        _ => panic!("pinned controller result code"),
    }
}

fn attempt(value: &Value) -> Attempt {
    Attempt {
        precision: u32::try_from(decimal(item(value, 1))).expect("precision fits u32"),
        stopped_at: optional(item(value, 2), stage),
        inverse: optional(item(value, 3), inverse),
        floor_checks: item(value, 4)
            .as_array()
            .expect("floor checks")
            .iter()
            .map(comparison_record)
            .collect(),
        branches: optional(item(value, 5), branches),
        delivered: optional(item(value, 6), exact),
        delivery_error: optional(item(value, 7), range),
        result: result(item(value, 8)),
    }
}

fn limits() -> Limits {
    Limits {
        work: 20_000_000,
        literal_bytes: 4096,
        ..Limits::default()
    }
}

fn corpus() -> Value {
    serde_json::from_str(include_str!("data/controller-carriers.json")).expect("pinned controller corpus JSON")
}

fn valid_case(name: &str) -> Value {
    field(&corpus(), "cases")
        .as_array()
        .expect("controller cases")
        .iter()
        .find(|row| text(field(row, "case")) == name && field(row, "result") == "valid")
        .expect("named valid controller case")
        .clone()
}

fn verify(row: &Value, evidence: &crate::evidence::ridge::ChargeEvidence) -> Result<(), Error> {
    verify_with_limits(row, evidence, limits())
}

fn verify_with_limits(row: &Value, evidence: &crate::evidence::ridge::ChargeEvidence, limits: Limits) -> Result<(), Error> {
    let actual_procedure = procedure(field(row, "procedure"));
    let expected_procedure = procedure(field(row, "expected_procedure"));
    let actual_inputs = inputs(field(row, "inputs"));
    let expected_inputs = inputs(field(row, "expected"));
    let proof = DefiningProof {
        evidence,
        verifier: &super::Permissive,
    };
    let present = if field(row, "proof") == "missing" {
        None
    } else {
        Some(&proof)
    };
    let mut budget = Budget::new(limits).expect("valid arithmetic limits");
    if field(row, "edition") == "attempt" {
        let value = attempt(field(row, "value"));
        let context = Context {
            procedure: &actual_procedure,
            inputs: &actual_inputs,
            index: usize::try_from(number(field(row, "index"))).expect("index fits"),
            proof: present,
        };
        let expected = Context {
            procedure: &expected_procedure,
            inputs: &expected_inputs,
            index: usize::try_from(number(field(row, "expected_index"))).expect("index fits"),
            proof: present,
        };
        value.validate(&context, &expected, &mut budget)
    } else {
        let payload = field(row, "value");
        let value = Record {
            procedure: procedure(item(payload, 1)),
            inputs: inputs_payload(item(payload, 2)),
            attempts: item(payload, 3)
                .as_array()
                .expect("record attempts")
                .iter()
                .map(attempt)
                .collect(),
        };
        value.validate(&expected_procedure, &expected_inputs, present, &mut budget)
    }
}

fn error_name(error: Error) -> String {
    match error {
        Error::Comparison(inner) => format!("Comparison::{inner:?}"),
        other => format!("{other:?}"),
    }
}

/// Every producer-valid typed controller case reaches its numerical receiver,
/// including the three delivery-grid stops and their complete comparisons.
/// Failure disproves the source-case result or its first numerical refusal.
/// (´verif:pnmap:controller-records´)
/// ´claim:pnmap:mapping-controller-records´
/// ´test:crate:mapping-controller-records´
#[test]
fn mapping_controller_records() {
    let evidence = super::ridge_evidence();
    let data = corpus();
    let mut count = 0;
    for row in field(&data, "cases").as_array().expect("controller cases") {
        if field(row, "result") == "valid" {
            assert_eq!(
                verify(row, &evidence),
                Ok(()),
                "valid typed case {}",
                text(field(row, "case"))
            );
            count += 1;
        }
    }
    assert_eq!(count, 77, "all producer-valid controller cases reached");

    // These are numerical receiver refusals. The listed exclusions belong to
    // the consumer byte codec's arity, tag or canonical spelling boundary.
    let codec_only = [
        "framing-trailing",
        "framing-indefinite",
        "record-old-attempt",
        "result-3-extra",
        "order-edition-arity",
        "delivered-extra-member",
        "result-code",
        "stage-code",
        "edition",
        "attempt-arity",
        "stage-arity",
        "operational-extra-verdict",
        "result-stage-code",
        "result-1-extra",
        "record-summary",
        "framing-tag",
    ];
    let mut refused = 0;
    for row in field(&data, "cases").as_array().expect("controller cases") {
        let expected = text(field(row, "result"));
        if expected == "valid" || codec_only.contains(&text(field(row, "case"))) {
            continue;
        }
        let actual = verify(row, &evidence).expect_err("source-refused numerical case must refuse locally");
        assert_eq!(
            error_name(actual),
            expected,
            "source first refusal: {}",
            text(field(row, "case"))
        );
        refused += 1;
    }
    assert_eq!(refused, 144, "all numerical source refusal cases reached");

    let row = valid_case("delivered-grid-clip");
    let actual_procedure = procedure(field(&row, "procedure"));
    let actual_inputs = inputs(field(&row, "inputs"));
    let payload = field(&row, "value");
    let mut value = attempt(payload);
    let proof = DefiningProof {
        evidence: &evidence,
        verifier: &super::Permissive,
    };
    let context = Context {
        procedure: &actual_procedure,
        inputs: &actual_inputs,
        index: 0,
        proof: Some(&proof),
    };
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        value.validate(&context, &context, &mut budget),
        Ok(()),
        "grid clip source neighbour"
    );
    value.delivered = Some("3/5".into());
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        value.validate(&context, &context, &mut budget),
        Err(Error::DeliveryErrorRange)
    );

    let mut swapped = attempt(payload);
    let branch = swapped.branches.as_mut().expect("delivered source branch");
    std::mem::swap(&mut branch.deadband, &mut branch.direction);
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        swapped.validate(&context, &context, &mut budget),
        Err(Error::Comparison(crate::evidence::comparison::Error::ExactLeft))
    );

    let row = valid_case("grid-selection-straddle");
    assert_eq!(verify(&row, &evidence), Ok(()), "grid tie source case");
    let mut changed = row.clone();
    changed["expected"]["previous"] = Value::String("2".into());
    assert_eq!(verify(&changed, &evidence), Err(Error::Inputs), "independent context binding");
}

/// Claim: The least complete arithmetic allowance accepts a source-valid controller attempt, and one less refuses as Resource.
/// Failure disproves the source boundary transition for this finite attempt.
/// (´rule:practice:focused-floor´)
/// ´claim:pnmap:controller-work-boundary´
/// ´test:crate:controller-at-least-work-accepts-and-one-below-refuses´
#[test]
fn controller_at_least_work_accepts_and_one_below_refuses() {
    let row = valid_case("floor-target-straddle");
    let evidence = super::ridge_evidence();
    let run = |work| {
        let mut declaration = limits();
        declaration.work = work;
        verify_with_limits(&row, &evidence, declaration)
    };
    let mut lower = 1;
    let mut upper = limits().work;
    assert_eq!(run(upper), Ok(()), "selected attempt is valid");
    while lower < upper {
        let middle = lower + (upper - lower) / 2;
        if run(middle).is_ok() {
            upper = middle;
        } else {
            lower = middle + 1;
        }
    }
    assert!(lower > 1, "controller charges positive Work");
    assert_eq!(run(lower), Ok(()), "least complete Work admits");
    assert_eq!(
        run(lower - 1),
        Err(Error::Comparison(crate::evidence::comparison::Error::Resource)),
        "one below least refuses"
    );
    assert_eq!(run(1), Err(Error::Resource), "one unit cannot pay the first context numbers");
}
