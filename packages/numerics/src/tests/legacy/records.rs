//! Frozen input projection and retained record controls.
//! (´tab:pnlegacy:projected-tests´) (´tab:pnlegacy:tests´)

use super::fixtures;
use crate::evidence::{
    legacy_input::FrozenState,
    primitive::Range,
    solve::{
        Attempt, AttemptStop, Bounds, Completion, Equality, Evidence, Precision, Primitive, RecordError, Residual,
        validate_evidence, validate_procedure,
    },
};
use crate::legacy::bound::BoundProcedure;
use nrz_cas::limits::Limits;
use std::collections::BTreeMap;

fn edition_text((namespace, name, edition): &(String, String, u64)) -> String {
    format!("DeclarationId {{ namespace: {namespace:?}, name: {name:?}, edition: {edition} }}")
}

pub(crate) fn field(state: &FrozenState, key: &str) -> String {
    let input = state.last_inputs.as_ref().unwrap();
    let view = state.view();
    if key == "input.present" || key == "wall.present" {
        return "true".into();
    }
    if key == "parameters.boundary" {
        return input.parameters().boundary.to_string();
    }
    if key == "parameters.edition" {
        return edition_text(&input.parameters().edition);
    }
    if key == "parameters.hop_limit" {
        return format!("{:?}", input.parameters().hop_limit);
    }
    if key == "parameters.depth_mass" {
        return format!("{:?}", input.parameters().depth_mass);
    }
    if key == "wall" {
        return format!("{:?}", state.last_wall.as_ref().unwrap());
    }
    if key == "base.boundary" {
        return view.base.boundary.to_string();
    }
    if key == "base.edition" {
        return edition_text(&view.base.edition);
    }
    if key == "depth.keys" {
        return format!("{:?}", view.support.by_depth.iter().copied().collect::<Vec<_>>());
    }
    if let Some(index) = key.strip_prefix("literal[").and_then(|tail| tail.strip_suffix(']')) {
        let literal = &input.constants()[index.parse::<usize>().unwrap()];
        return format!("({:?}, {:?})", literal.name, literal.value);
    }
    let names: Vec<_> = key.split('"').collect();
    if key.starts_with("base[") {
        return format!("{:?}", view.base.rows[names[1]][names[3]].score);
    }
    if key.starts_with("count[") {
        return view.ledger.counts[names[1]].to_string();
    }
    if key.starts_with("source[") {
        let source = &view.support.sources[names[1]];
        return format!("({:?}, {:?}, {:?})", source.reduced_rate, source.emission, source.retained);
    }
    if key.starts_with("range[") {
        let range = &view.support.ranges[names[1]];
        return format!("({:?}, {:?}, {:?})", range.minimum, range.maximum, range.width);
    }
    panic!("unrecognized captured field: {key}");
}

/// Claim: Every selected source fixture field survives the private frozen projection.
/// ´claim:pnlegacy:input-projection´
/// ´test:crate:legacy-input-projection´
#[test]
fn legacy_input_projection() {
    for &name in fixtures::NAMES {
        let state = fixtures::case(name);
        let prefix = format!("CAP {name} ");
        let mut count = 0;
        for line in fixtures::CAPTURED.lines() {
            if let Some(pair) = line.strip_prefix(&prefix) {
                let (key, expected) = pair.split_once('=').unwrap();
                assert_eq!(field(&state, key), expected, "{name} {key}");
                count += 1;
            }
        }
        assert!(count > 0, "missing source fixture case: {name}");
    }
    let state = fixtures::case("fence-1");
    let procedure = fixtures::fence_procedure(&state);
    let bound = BoundProcedure::new(&state, procedure.clone(), Limits::default()).unwrap();
    let rebound = bound
        .with_enclosed_wall(Range {
            lower: "2".into(),
            upper: "2".into(),
        })
        .unwrap();
    assert!(std::ptr::eq(rebound.inputs().0, &raw const state));
    assert_eq!(rebound.inputs().1, &procedure);
    assert_eq!(
        rebound.enclosed_wall(),
        Some(&Range {
            lower: "2".into(),
            upper: "2".into()
        })
    );
    match &procedure.equality {
        Equality::ExactRationalOnly => {}
    }
    for field in 0..15 {
        let mut changed = procedure.clone();
        match field {
            0 => changed.edition.2 += 1,
            1 => changed.boundary += 1,
            2 => changed.name.push_str("-other"),
            3 => changed.backend.push_str("-other"),
            4 => {
                changed.primitives.remove(&Primitive::Power);
            }
            5 => changed.precision = Precision::AbsoluteWidthBits(vec![8]),
            6 => changed.grid.push("1/4".into()),
            7 => changed.margin = "6/5".into(),
            8 => changed.maximum_work += 1,
            9 => changed.maximum_solve_work += 1,
            10 => changed.maximum_replay_work += 1,
            11 => changed.maximum_iterations += 1,
            12 => changed.endpoint_grid = "1/32".into(),
            13 => changed.enclosure = None,
            14 => changed.fence = None,
            _ => unreachable!(),
        }
        assert_ne!(changed, *rebound.inputs().1, "field {field}");
    }
}

/// Claim: Malformed finite limits, precision, margin, endpoint grid and rung grid refuse.
/// ´claim:pnlegacy:legacy-procedure-records´
/// ´test:crate:legacy-procedure-records´
#[test]
fn legacy_procedure_records() {
    let procedure = fixtures::procedure(&fixtures::case("state"));
    validate_procedure(&procedure, Limits::default()).unwrap();
    for grid in [vec![], vec!["1"], vec!["0", "1"], vec!["1", "1/1", "0"], vec!["-1", "0"]] {
        let mut bad = procedure.clone();
        bad.grid = grid.iter().map(ToString::to_string).collect();
        assert!(validate_procedure(&bad, Limits::default()).is_err());
    }
    for case in 0..10 {
        let mut bad = procedure.clone();
        match case {
            0 => bad.maximum_work = 0,
            1 => bad.maximum_iterations = 0,
            2 => bad.margin = "1".into(),
            3 => bad.endpoint_grid = "0".into(),
            4 => bad.precision = Precision::BinaryBits(vec![]),
            5 => bad.precision = Precision::BinaryBits(vec![64, 32]),
            6 => bad.primitives.clear(),
            7 => bad.maximum_solve_work = 0,
            8 => bad.maximum_replay_work = 0,
            _ => bad.backend.clear(),
        }
        assert_eq!(validate_procedure(&bad, Limits::default()), Err(RecordError::Procedure));
    }
}

fn interval(lower: &str, upper: &str) -> Bounds {
    Bounds {
        lower: lower.into(),
        upper: upper.into(),
    }
}

fn attempt(rung: &str, range: Bounds, completion: Completion) -> Attempt {
    let stop = match completion {
        Completion::Pass | Completion::Fail => AttemptStop::ComparisonSeparated,
        Completion::Indecisive => AttemptStop::PrecisionSequenceExhausted,
        Completion::Interrupted => AttemptStop::Interrupted,
    };
    Attempt {
        rung: rung.into(),
        margined_fence: range,
        work: 10,
        completion,
        stop,
        primitives: Vec::new(),
    }
}

/// Claim: Attempt outcomes, stops, Work and residual claims have consistent source records.
/// ´claim:pnlegacy:legacy-evidence-records´
/// ´test:crate:legacy-evidence-records´
#[test]
fn legacy_evidence_records() {
    let procedure = fixtures::procedure(&fixtures::case("state"));
    let evidence = Evidence {
        primitives: Vec::new(),
        hull: BTreeMap::from([("a".into(), interval("0", "2"))]),
        attempts: vec![
            attempt("1", interval("9/10", "11/10"), Completion::Indecisive),
            attempt("1/2", interval("0", "1"), Completion::Pass),
        ],
        residual: Some(Residual {
            candidate: BTreeMap::from([("a".into(), "1".into())]),
            residual_upper: "1/10".into(),
            contraction_upper: "1/2".into(),
            radius: "1/5".into(),
        }),
    };
    validate_evidence(&procedure, &evidence, Limits::default()).unwrap();
    let mut partial_work = evidence.clone();
    partial_work.attempts[0].work = 9;
    validate_evidence(&procedure, &partial_work, Limits::default()).unwrap();
    partial_work.attempts[0].stop = AttemptStop::WorkLimit;
    assert_eq!(
        validate_evidence(&procedure, &partial_work, Limits::default()),
        Err(RecordError::Attempt)
    );
    work_limited_record();
    for stop in [AttemptStop::ComparisonSeparated, AttemptStop::Interrupted] {
        partial_work.attempts[0].stop = stop;
        assert_eq!(
            validate_evidence(&procedure, &partial_work, Limits::default()),
            Err(RecordError::Attempt)
        );
    }
    let mut failed = evidence.clone();
    failed.attempts[0] = attempt("1", interval("11/10", "6/5"), Completion::Fail);
    validate_evidence(&procedure, &failed, Limits::default()).unwrap();
    let mut interrupted = evidence.clone();
    interrupted.attempts = vec![attempt("1", interval("9/10", "11/10"), Completion::Interrupted)];
    assert_eq!(
        validate_evidence(&procedure, &interrupted, Limits::default()),
        Err(RecordError::Residual)
    );
    interrupted.residual = None;
    validate_evidence(&procedure, &interrupted, Limits::default()).unwrap();
    for case in 0..10 {
        let mut bad = evidence.clone();
        match case {
            0 => {
                bad.hull.insert("a".into(), interval("2", "1"));
            }
            1 => {
                bad.attempts[0].completion = Completion::Fail;
                bad.attempts[0].stop = AttemptStop::ComparisonSeparated;
            }
            2 => {
                bad.attempts[0].completion = Completion::Pass;
                bad.attempts[0].stop = AttemptStop::ComparisonSeparated;
            }
            3 => bad.attempts[0].work = 11,
            4 => bad.attempts[0].rung = "0".into(),
            5 => bad.attempts.push(attempt("0", interval("0", "0"), Completion::Pass)),
            6 => bad.residual.as_mut().unwrap().radius = "1/6".into(),
            7 => bad.residual.as_mut().unwrap().contraction_upper = "1".into(),
            8 => {
                bad.residual.as_mut().unwrap().candidate.insert("a".into(), "3".into());
            }
            _ => bad.residual.as_mut().unwrap().candidate.clear(),
        }
        assert!(validate_evidence(&procedure, &bad, Limits::default()).is_err(), "case {case}");
    }
}

fn work_limited_record() {
    use crate::evidence::primitive::{Goal, Node, Outcome, PrimitiveRecord, Query, Range};
    let query = Query {
        coordinates: vec![Range {
            lower: "9/10".into(),
            upper: "11/10".into(),
        }],
        nodes: vec![Node::Coordinate(0)],
        target: 0,
        goal: Goal::AtMost("1".into()),
    };
    let mut p = fixtures::procedure(&fixtures::case("state"));
    p.backend = "nrz-cas".into();
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    p.maximum_work = 10_000_000;
    let limits = Limits {
        work: p.maximum_work,
        ..Limits::default()
    };
    p.enclosure = Some(crate::evidence::primitive::EnclosurePolicy {
        store: limits.clone(),
        operation: limits,
        refinement: nrz_cas::enclosure::RefinementPolicy {
            version: 1,
            precision: 4,
            grid_ceiling: 64,
            rounds: 2,
            reduction_ceiling: 4,
            term_ceiling: 64,
            checking_work: 1_000_000,
        },
    });
    p.enclosure.as_mut().unwrap().refinement.checking_work = 0;
    p.enclosure.as_mut().unwrap().refinement.rounds = 1;
    let first = crate::preparation::evaluate(&p, &query, None).unwrap();
    p.maximum_work = first.work + 1;
    let policy = p.enclosure.as_mut().unwrap();
    policy.store.work = p.maximum_work;
    policy.operation.work = p.maximum_work;
    policy.refinement.rounds = 2;
    let stopped = crate::preparation::evaluate(&p, &query, None).unwrap();
    assert_eq!(
        stopped.outcome,
        Outcome::Indecisive(nrz_cas::enclosure::UndecidedReason::WorkExhausted)
    );
    assert!(stopped.work < p.maximum_work);
    let mut first_attempt = attempt("1", interval("9/10", "11/10"), Completion::Indecisive);
    first_attempt.stop = AttemptStop::WorkLimit;
    first_attempt.work = stopped.work;
    first_attempt.primitives = vec![0];
    let evidence = Evidence {
        hull: BTreeMap::new(),
        attempts: vec![first_attempt, attempt("1/2", interval("0", "1"), Completion::Pass)],
        residual: None,
        primitives: vec![PrimitiveRecord {
            query,
            precision: 4,
            evidence: stopped,
        }],
    };
    validate_evidence(&p, &evidence, Limits::default()).unwrap();
    for case in 0..5 {
        let mut bad = evidence.clone();
        match case {
            0 => bad.attempts[0].primitives.clear(),
            1 => bad.attempts[0].primitives.push(0),
            2 => bad.attempts[0].work += 1,
            3 => bad.primitives[0].evidence.resource_fault = None,
            _ => bad.primitives[0].evidence.outcome = Outcome::Interrupted,
        }
        assert_eq!(validate_evidence(&p, &bad, Limits::default()), Err(RecordError::Attempt));
    }
}

/// Claim: Literal lookup selects the first matching spelling and spends the caller's Budget.
/// ´claim:pnlegacy:constant-lookup´
/// ´test:crate:legacy-constant-lookup´
#[test]
fn legacy_constant_lookup() {
    use crate::{
        evidence::legacy_input::LiteralDefinition,
        legacy::{InputError, constant},
    };
    use nrz_cas::limits::Budget;
    let literals = vec![
        LiteralDefinition {
            name: "selected".into(),
            value: "123456789/987654321".into(),
        },
        LiteralDefinition {
            name: "selected".into(),
            value: "9".into(),
        },
        LiteralDefinition {
            name: "malformed".into(),
            value: "not-a-rational".into(),
        },
    ];
    let mut budget = Budget::new(Limits::default()).unwrap();
    let selected = constant(&literals, "selected", &mut budget).unwrap();
    let work = budget.usage().work;
    assert!(work > 0);
    let mut oracle_budget = Budget::new(Limits::default()).unwrap();
    assert_eq!(
        selected,
        nrz_cas::Rational::parse("13717421/109739369", &mut oracle_budget).unwrap()
    );
    let mut exact = Budget::new(Limits {
        work,
        ..Limits::default()
    })
    .unwrap();
    assert_eq!(constant(&literals, "selected", &mut exact).unwrap(), selected);
    let mut short = Budget::new(Limits {
        work: work - 1,
        ..Limits::default()
    })
    .unwrap();
    assert!(matches!(
        constant(&literals, "selected", &mut short),
        Err(InputError::Arithmetic(_))
    ));
    let mut empty = Budget::new(Limits {
        work: 1,
        ..Limits::default()
    })
    .unwrap();
    assert_eq!(constant(&literals, "absent", &mut empty), Err(InputError::Constant));
    assert!(matches!(
        constant(&literals, "malformed", &mut empty),
        Err(InputError::Arithmetic(_))
    ));
}
