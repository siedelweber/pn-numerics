//! Numerical controls for the five retained procedure revisions.
//! (´tab:pnversion:tests´) (´tab:pnversion:projected-tests´)

use super::{fixtures, legacy_source_records, source_records};
use crate::evidence::{compact_input::CompactState, solve::Equality};
use crate::legacy::{bound, conserved, fence};
use crate::tests::legacy::map::{I, Q, independent_activation};
use crate::tests::legacy::oracle::{Fraction, dense_operator};
use crate::tests::legacy::records;
use conserved::{bounded, compact, memoized, prepared};
use nrz_cas::limits::Limits;

type RecordMutation = (&'static str, fn(&mut memoized::Record));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Refusal {
    Scope,
    PrimitiveDeclaration,
    Residual,
    Radius,
    Map,
    ReplayWork,
    FenceProfile,
}

fn refusal(error: conserved::Error) -> Refusal {
    match error {
        conserved::Error::Scope => Refusal::Scope,
        conserved::Error::Primitive(crate::backend::Error::Declaration) => Refusal::PrimitiveDeclaration,
        conserved::Error::Residual => Refusal::Residual,
        conserved::Error::Radius => Refusal::Radius,
        conserved::Error::Map => Refusal::Map,
        conserved::Error::ReplayWork => Refusal::ReplayWork,
        conserved::Error::Fence(fence::Error::Profile) => Refusal::FenceProfile,
        other => panic!("unexpected refusal {other:?}"),
    }
}

fn expected_record_refusal(name: &str) -> Refusal {
    match name {
        "boundary" | "edition" | "point" | "rung" | "precision" | "proposal-prefix" => Refusal::Scope,
        "primitive-query" | "primitive-attachment" | "primitive-bounds" | "primitive-outcome" | "primitive-fault" => {
            Refusal::PrimitiveDeclaration
        }
        "residual" | "contraction" | "standing" => Refusal::Residual,
        "radius" => Refusal::Radius,
        "image" | "scalar-work" | "scalar-refusal" | "memo-hits" => Refusal::Map,
        "mandatory-accounting" | "mandatory-work" => Refusal::ReplayWork,
        _ => panic!("missing refusal for {name}"),
    }
}

/// Claim: Complete memo keys distinguish input, plan, precision and revision, and expire after a pass.
/// ´claim:pnversion:memoized-key-scope´
/// ´test:crate:versioned-memoized-key-scope´
#[test]
fn versioned_memoized_key_scope() {
    memoized::versioned_memoized_key_scope_body();
}

/// Claim: The compact source fixture fields survive the local constructor.
/// ´claim:pnversion:input-projection´
/// ´test:crate:versioned-input-projection´
#[test]
fn versioned_input_projection() {
    for (n, shape) in [(2, "ring"), (2, "dense"), (3, "dense"), (4, "ring")] {
        for is_compact in [false, true] {
            let name = if is_compact {
                format!("compact-{shape}-{n}")
            } else {
                format!("{shape}-{n}")
            };
            let state = fixtures::legacy(n, shape);
            let compact = fixtures::compact(n, shape);
            let prefix = format!("CAP {name} ");
            let mut count = 0;
            for line in fixtures::CAPTURED.lines() {
                if let Some(pair) = line.strip_prefix(&prefix) {
                    let (key, expected) = pair.split_once('=').unwrap();
                    if key == "extrema_slots" {
                        assert_eq!(expected, (3 * n).to_string());
                    } else {
                        let got = std::panic::catch_unwind(|| {
                            if is_compact {
                                compact_field(&compact, key)
                            } else if key.starts_with("procedure") {
                                procedure_field(key)
                            } else {
                                records::field(&state, key)
                            }
                        });
                        assert!(got.is_ok(), "missing captured field {name} {key}");
                        let got = got.unwrap();
                        assert_eq!(got, expected, "{name} {key}");
                    }
                    count += 1;
                }
            }
            assert!(count > 0, "missing capture for {name}");
        }
    }
    match fixtures::procedure().equality {
        Equality::ExactRationalOnly => {}
    }
    let mut missing = fixtures::compact(2, "ring");
    missing.last_inputs = None;
    missing.last_wall = None;
    assert!(missing.last_inputs.is_none());
    assert!(missing.last_wall.is_none());
}

fn edition_text((namespace, name, edition): &(String, String, u64)) -> String {
    format!("DeclarationId {{ namespace: {namespace:?}, name: {name:?}, edition: {edition} }}")
}

fn procedure_field(key: &str) -> String {
    let mut procedure = fixtures::procedure();
    if key == "procedure.zero-shape" {
        procedure.fence.as_mut().unwrap().shape = vec!["zero".into()];
    } else if key == "procedure.third-rung" {
        procedure.grid = vec!["1/3".into(), "0".into()];
    } else {
        assert_eq!(key, "procedure");
    }
    let tuple = format!("{:?}", procedure.edition);
    format!("{procedure:?}").replacen(&tuple, &edition_text(&procedure.edition), 1)
}

fn compact_field(state: &CompactState, key: &str) -> String {
    let input = state.last_inputs.as_ref().unwrap();
    let view = state.view();
    if key == "input.present" || key == "wall.present" {
        return "true".into();
    }
    if key == "parameters.boundary" {
        return input.parameters.boundary.to_string();
    }
    if key == "parameters.edition" {
        return edition_text(&input.parameters.edition);
    }
    if key == "parameters.hop_limit" {
        return format!("{:?}", input.parameters.hop_limit);
    }
    if key == "parameters.depth_mass" {
        return format!("{:?}", input.parameters.depth_mass);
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
    if key == "depth" {
        return view.support.depth.to_string();
    }
    if key.starts_with("procedure") {
        return procedure_field(key);
    }
    if let Some(index) = key.strip_prefix("literal[").and_then(|tail| tail.strip_suffix(']')) {
        let literal = &input.constants[index.parse::<usize>().unwrap()];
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
    panic!("unrecognized compact capture field: {key}");
}

/// Claim: Compact numerical binding and fence search refuse unsatisfied wall and profile premises.
/// ´claim:pnversion:binding-cap´
/// ´test:crate:versioned-binding-cap´
#[test]
fn versioned_binding_cap() {
    for wall in ["2", "1/8"] {
        let mut state = fixtures::compact(2, "ring");
        state.last_wall = Some(wall.into());
        for ceiling in [3, 1, 4, 2] {
            let mut procedure = fixtures::procedure();
            procedure.enclosure.as_mut().unwrap().refinement.reduction_ceiling = ceiling;
            let got = bound::compact::BoundProcedure::new(&state, procedure, Limits::default());
            if ceiling < 2 || (wall == "1/8" && ceiling < 4) {
                assert!(matches!(got, Err(bound::ProcedureError::WallRange)), "{wall} {ceiling}");
            } else {
                assert!(got.is_ok(), "{wall} {ceiling}");
            }
        }
    }
    let state = fixtures::compact(2, "ring");
    for (bleed, shape) in [("missing", "zero"), ("bleed", "missing")] {
        let mut procedure = fixtures::procedure();
        let profile = procedure.fence.as_mut().unwrap();
        profile.bleed_squared = bleed.into();
        profile.shape = vec![shape.into()];
        let bound = bound::compact::BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
        assert!(fence::compact::search(&bound, None).is_err(), "{bleed} {shape}");
    }
    let mut invalid_wall = state.clone();
    invalid_wall.last_wall = Some("0".into());
    assert!(matches!(
        bound::compact::BoundProcedure::new(&invalid_wall, fixtures::procedure(), Limits::default()),
        Err(bound::ProcedureError::WallRange)
    ));
    let mut missing_wall = state.clone();
    missing_wall.last_wall = None;
    assert!(matches!(
        bound::compact::BoundProcedure::new(&missing_wall, fixtures::procedure(), Limits::default()),
        Err(bound::ProcedureError::Binding)
    ));
    let mut missing_inputs = state.clone();
    missing_inputs.last_inputs = None;
    let bound = bound::compact::BoundProcedure::new(&missing_inputs, fixtures::procedure(), Limits::default()).unwrap();
    assert!(fence::compact::search(&bound, None).is_err());
    let mut limited = fixtures::procedure();
    limited.enclosure.as_mut().unwrap().operation.work = 1;
    let bound = bound::compact::BoundProcedure::new(&state, limited, Limits::default()).unwrap();
    let got = fence::compact::prepare(&bound);
    assert!(
        matches!(
            &got,
            Err(fence::Error::Input(crate::legacy::InputError::Arithmetic(nrz_cas::Fault {
                kind: nrz_cas::FaultKind::Exhausted {
                    reason: nrz_cas::Exhaustion::Limit,
                    budget: nrz_cas::limits::BudgetKind::Work,
                    limit: 1,
                    needed: 5,
                },
                ..
            })))
        ),
        "{got:?}"
    );
}

/// Claim: Original-scope compact replay answers only the current frozen numerical question.
/// ´claim:pnversion:current-question´
/// ´test:crate:versioned-current-question´
#[test]
fn versioned_current_question() {
    let state = fixtures::compact(4, "ring");
    let procedure = fixtures::procedure();
    let bound = bound::compact::BoundProcedure::new(&state, procedure.clone(), Limits::default()).unwrap();
    let accepted = fence::compact::search(&bound, None).unwrap();
    let plan = memoized::Plan { working_precision: 32 };
    let record = memoized::solve(plan, &bound, &accepted).unwrap();
    memoized::replay(plan, &bound, &record).unwrap();
    assert!(
        record
            .solve
            .rounds
            .iter()
            .flat_map(|round| &round.proposals)
            .any(|map| map.memo.previous_hits > 0)
    );
    let other = fixtures::compact(3, "dense");
    let other_bound = bound::compact::BoundProcedure::new(&other, procedure.clone(), Limits::default()).unwrap();
    drop(memoized::solve(plan, &other_bound, &fence::compact::search(&other_bound, None).unwrap()).unwrap());
    let repeated = memoized::solve(plan, &bound, &accepted).unwrap();
    assert_eq!(record.solve.rounds.len(), repeated.solve.rounds.len());
    for (left, right) in record.solve.rounds.iter().zip(&repeated.solve.rounds) {
        assert_eq!(left.standing, right.standing);
        assert_eq!(left.certified.image, right.certified.image);
    }
    for field in 0..3 {
        let mut changed = state.clone();
        match field {
            0 => changed.last_wall = Some("3".into()),
            1 => {
                changed
                    .view
                    .base
                    .rows
                    .values_mut()
                    .next()
                    .unwrap()
                    .values_mut()
                    .next()
                    .unwrap()
                    .score = crate::evidence::legacy_input::BaseScore::Exact("3".into());
            }
            2 => changed.view.support.depth += 1,
            _ => unreachable!(),
        }
        let changed_bound = bound::compact::BoundProcedure::new(&changed, procedure.clone(), Limits::default()).unwrap();
        let expected = if field == 1 { Refusal::Map } else { Refusal::FenceProfile };
        assert_eq!(
            refusal(memoized::replay(plan, &changed_bound, &record).unwrap_err()),
            expected,
            "field {field}"
        );
    }
    let mut changed_point = record.clone();
    changed_point.solve.rounds[0]
        .certified
        .point
        .values_mut()
        .next()
        .unwrap()
        .push('0');
    assert_eq!(
        refusal(memoized::replay(plan, &bound, &changed_point).unwrap_err()),
        Refusal::Scope
    );
    let mut changed_edition = record.clone();
    changed_edition.solve.rounds[0].certified.edition.2 += 1;
    assert_eq!(
        refusal(memoized::replay(plan, &bound, &changed_edition).unwrap_err()),
        Refusal::Scope
    );
}

/// Claim: Original-scope replay rejects changed retained evidence fields.
/// ´claim:pnversion:retained-fields´
/// ´test:crate:versioned-retained-fields´
#[test]
fn versioned_retained_fields() {
    use crate::evidence::primitive::{FaultAssertion, Outcome};
    let state = fixtures::compact(2, "ring");
    let bound = bound::compact::BoundProcedure::new(&state, fixtures::procedure(), Limits::default()).unwrap();
    let accepted = fence::compact::search(&bound, None).unwrap();
    let plan = memoized::Plan { working_precision: 32 };
    let record = memoized::solve(plan, &bound, &accepted).unwrap();
    memoized::replay(plan, &bound, &record).unwrap();
    let cases: Vec<RecordMutation> = vec![
        ("boundary", |r| r.solve.rounds[0].certified.boundary += 1),
        ("edition", |r| r.solve.rounds[0].certified.edition.2 += 1),
        ("point", |r| {
            r.solve.rounds[0].certified.point.values_mut().next().unwrap().push('0');
        }),
        ("rung", |r| r.solve.rounds[0].certified.rung = "0".into()),
        ("precision", |r| r.solve.rounds[0].certified.precision += 1),
        ("primitive-query", |r| {
            r.solve.rounds[0].certified.primitives[0].query.nodes.clear();
        }),
        ("primitive-attachment", |r| {
            r.solve.rounds[0].certified.primitives[0].evidence.attachment = None;
        }),
        ("primitive-bounds", |r| {
            r.solve.rounds[0].certified.primitives[0].evidence.bounds = None;
        }),
        ("primitive-outcome", |r| {
            r.solve.rounds[0].certified.primitives[0].evidence.outcome = Outcome::Unsupported;
        }),
        ("primitive-fault", |r| {
            r.solve.rounds[0].certified.primitives[0].evidence.resource_fault = Some(FaultAssertion {
                kind: nrz_cas::FaultKind::Invalid(nrz_cas::InvalidCode::UnsupportedCertificate),
                operation: "changed".into(),
                logical_id: None,
            });
        }),
        ("residual", |r| r.solve.rounds[0].residual.push('0')),
        ("radius", |r| r.solve.rounds[0].radius.push('0')),
        ("contraction", |r| r.solve.rounds[0].contraction.push('0')),
        ("standing", |r| {
            r.solve.rounds[0].standing.values_mut().next().unwrap().upper.push('0');
        }),
        ("image", |r| {
            r.solve.rounds[0].certified.image.values_mut().next().unwrap().upper.push('0');
        }),
        ("proposal-prefix", |r| {
            r.solve.rounds[0].proposals.remove(0);
        }),
        ("scalar-work", |r| r.solve.rounds[0].certified.bounded[0].work += 1),
        ("scalar-refusal", |r| {
            r.solve.rounds[0].certified.bounded[0].result = Err(crate::preparation::activation::bounded::Refusal::OutsideDomain);
        }),
        ("memo-hits", |r| r.solve.rounds[0].certified.memo.hits += 1),
        ("mandatory-accounting", |r| r.mandatory_replay.setup += 1),
        ("mandatory-work", |r| r.solve.replay_work += 1),
    ];
    for (name, mutate) in cases {
        let mut changed = record.clone();
        mutate(&mut changed);
        assert_ne!(changed, record, "mutation did not change {name}");
        assert_eq!(
            refusal(memoized::replay(plan, &bound, &changed).unwrap_err()),
            expected_record_refusal(name),
            "retained {name}"
        );
    }
    assert_eq!(
        refusal(memoized::replay(memoized::Plan { working_precision: 48 }, &bound, &record).unwrap_err()),
        Refusal::Scope
    );
}

/// Claim: Each retained solve and replay observes its own Work ceiling and claim checks refuse exhaustion.
/// ´claim:pnversion:limits´
/// ´test:crate:versioned-limits´
#[test]
fn versioned_limits() {
    let legacy = fixtures::legacy(2, "ring");
    let compact_state = fixtures::compact(2, "ring");
    let full = fixtures::procedure();
    let old_bound = bound::BoundProcedure::new(&legacy, full.clone(), Limits::default()).unwrap();
    let new_bound = bound::compact::BoundProcedure::new(&compact_state, full.clone(), Limits::default()).unwrap();
    let old_fence = fence::search(&old_bound, None).unwrap();
    let new_fence = fence::compact::search(&new_bound, None).unwrap();
    let old_record = prepared::solve(&old_bound, &old_fence).unwrap();
    let compact_record = compact::solve(&new_bound, &new_fence).unwrap();
    let bounded_plan = bounded::Plan { working_precision: 32 };
    let bounded_record = bounded::solve(bounded_plan, &new_bound, &new_fence).unwrap();
    let memo_plan = memoized::Plan { working_precision: 32 };
    let memo_record = memoized::solve(memo_plan, &new_bound, &new_fence).unwrap();
    let domain_record = memoized::domain_solve(memo_plan, &new_bound, &new_fence).unwrap();
    assert!(old_record.solve.work > 1 && old_record.solve.replay_work > 1);
    for (production, mandatory) in [
        (compact_record.solve.work, compact_record.solve.replay_work),
        (bounded_record.solve.work, bounded_record.solve.replay_work),
        (memo_record.solve.work, memo_record.solve.replay_work),
        (domain_record.solve.work, domain_record.solve.replay_work),
    ] {
        assert!(production > 1 && mandatory > 1);
    }
    let mut limited = full.clone();
    limited.maximum_solve_work = 1;
    let old_low = bound::BoundProcedure::new(&legacy, limited.clone(), Limits::default()).unwrap();
    let new_low = bound::compact::BoundProcedure::new(&compact_state, limited, Limits::default()).unwrap();
    work_limit_refusal(&prepared::solve(&old_low, &old_fence), 6);
    work_limit_refusal(&compact::solve(&new_low, &new_fence), 6);
    work_limit_refusal(&bounded::solve(bounded_plan, &new_low, &new_fence), 6);
    work_limit_refusal(&memoized::solve(memo_plan, &new_low, &new_fence), 6);
    work_limit_refusal(&memoized::domain_solve(memo_plan, &new_low, &new_fence), 6);
    let mut limited = full;
    limited.maximum_replay_work = 1;
    let old_low = bound::BoundProcedure::new(&legacy, limited.clone(), Limits::default()).unwrap();
    let new_low = bound::compact::BoundProcedure::new(&compact_state, limited, Limits::default()).unwrap();
    work_limit_refusal(&prepared::replay(&old_low, &old_record), 6);
    work_limit_refusal(&compact::replay(&new_low, &compact_record), 6);
    work_limit_refusal(&bounded::replay(bounded_plan, &new_low, &bounded_record), 6);
    work_limit_refusal(&memoized::replay(memo_plan, &new_low, &memo_record), 6);
    work_limit_refusal(&memoized::domain_replay(memo_plan, &new_low, &domain_record), 6);
    let round = &compact_record.solve.rounds[0];
    let thresholds = round
        .standing
        .iter()
        .map(|(actor, bounds)| (actor.clone(), bounds.lower.clone()))
        .collect();
    assert!(
        compact::check_claim(&new_bound, &new_fence, &round.certified.point, 16, &thresholds)
            .unwrap()
            .thresholds
            .values()
            .all(|verdict| *verdict == compact::Threshold::Pass)
    );
    work_limit_refusal(
        &compact::check_claim(&new_low, &new_fence, &round.certified.point, 16, &thresholds),
        8,
    );
    independent_claim_thresholds();
}

fn work_limit_refusal<T>(result: &Result<T, conserved::Error>, needed: u64) {
    assert!(matches!(
        result,
        Err(conserved::Error::Arithmetic(nrz_cas::Fault {
            kind: nrz_cas::FaultKind::Exhausted {
                reason: nrz_cas::Exhaustion::Limit,
                budget: nrz_cas::limits::BudgetKind::Work,
                limit: 1,
                needed: actual,
            },
            ..
        })) if *actual == needed
    ));
}

macro_rules! compared {
    ($source:expr, $checked:expr) => {{
        let source = $source;
        let checked = $checked;
        assert_eq!(checked.solve.replay_work, source.solve.replay_work);
        assert_eq!(checked.mandatory_replay, source.mandatory_replay);
        assert_eq!(checked.solve.fence, source.solve.fence);
        assert_eq!(checked.solve.rounds.len(), source.solve.rounds.len());
        for (checked_round, source_round) in checked.solve.rounds.iter().zip(&source.solve.rounds) {
            assert_eq!(checked_round.proposals.len(), source_round.proposals.len());
        }
        (source, checked)
    }};
}

/// Claim: Source-produced retained records replay with every receiving comparison intact.
/// ´claim:pnversion:source-replay´
/// ´test:crate:versioned-source-replay´
#[test]
fn versioned_source_replay() {
    for (n, shape, record) in [
        (2, "ring", source_records::v1_ring_2()),
        (2, "dense", source_records::v1_dense_2()),
    ] {
        let state = fixtures::legacy(n, shape);
        let bound = bound::BoundProcedure::new(&state, fixtures::procedure(), Limits::default()).unwrap();
        drop(compared!(record.clone(), prepared::replay(&bound, &record).unwrap()));
    }
    for (n, shape, record) in [
        (2, "ring", source_records::v2_ring_2()),
        (3, "dense", source_records::v2_dense_3()),
    ] {
        let state = fixtures::compact(n, shape);
        let bound = bound::compact::BoundProcedure::new(&state, fixtures::procedure(), Limits::default()).unwrap();
        drop(compared!(record.clone(), compact::replay(&bound, &record).unwrap()));
    }
    for (n, shape, record) in [
        (2, "ring", source_records::v3_ring_2()),
        (3, "dense", source_records::v3_dense_3()),
    ] {
        let state = fixtures::compact(n, shape);
        let bound = bound::compact::BoundProcedure::new(&state, fixtures::procedure(), Limits::default()).unwrap();
        let plan = bounded::Plan { working_precision: 32 };
        let (source, checked) = compared!(record.clone(), bounded::replay(plan, &bound, &record).unwrap());
        for (left, right) in source.solve.rounds.iter().zip(&checked.solve.rounds) {
            for (supplied, replayed) in left
                .proposals
                .iter()
                .chain([&left.certified])
                .zip(right.proposals.iter().chain([&right.certified]))
            {
                assert_eq!(supplied.bounded, replayed.bounded);
            }
        }
    }
    for (n, shape, zero, record) in [
        (4, "ring", false, source_records::v4_ring_4()),
        (3, "dense", false, source_records::v4_dense_3()),
        (2, "ring", false, source_records::v5_ring_2()),
        (2, "ring", true, source_records::v5_zero_ring_2()),
    ] {
        let state = fixtures::compact(n, shape);
        let mut procedure = fixtures::procedure();
        if zero {
            procedure.fence.as_mut().unwrap().shape.fill("zero".into());
        }
        let bound = bound::compact::BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
        let plan = memoized::Plan { working_precision: 32 };
        let checked = if record.revision == "memoized-dyadic-v4" {
            memoized::replay(plan, &bound, &record).unwrap()
        } else {
            memoized::domain_replay(plan, &bound, &record).unwrap()
        };
        let (source, checked) = compared!(record, checked);
        for (left, right) in source.solve.rounds.iter().zip(&checked.solve.rounds) {
            for (supplied, replayed) in left
                .proposals
                .iter()
                .chain([&left.certified])
                .zip(right.proposals.iter().chain([&right.certified]))
            {
                assert_eq!(supplied.bounded, replayed.bounded);
                assert_eq!(supplied.memo, replayed.memo);
            }
        }
    }
    source_worklimit_replay();
}

fn source_worklimit_replay() {
    let procedure = source_worklimit_procedure();
    let legacy = fixtures::legacy(2, "ring");
    let old_bound = bound::BoundProcedure::new(&legacy, procedure.clone(), Limits::default()).unwrap();
    let old_record = source_records::prepared_worklimit();
    drop(compared!(
        old_record.clone(),
        prepared::replay(&old_bound, &old_record).unwrap()
    ));
    let state = fixtures::compact(2, "ring");
    let new_bound = bound::compact::BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
    let compact_record = source_records::compact_worklimit();
    drop(compared!(
        compact_record.clone(),
        compact::replay(&new_bound, &compact_record).unwrap()
    ));
    let bounded_plan = bounded::Plan { working_precision: 32 };
    let bounded_record = source_records::bounded_worklimit();
    drop(compared!(
        bounded_record.clone(),
        bounded::replay(bounded_plan, &new_bound, &bounded_record).unwrap()
    ));
    let memo_plan = memoized::Plan { working_precision: 32 };
    let memo_record = source_records::memoized_worklimit();
    drop(compared!(
        memo_record.clone(),
        memoized::replay(memo_plan, &new_bound, &memo_record).unwrap()
    ));
    let domain_record = source_records::domain_worklimit();
    drop(compared!(
        domain_record.clone(),
        memoized::domain_replay(memo_plan, &new_bound, &domain_record).unwrap()
    ));
}

fn source_worklimit_procedure() -> crate::evidence::solve::Procedure {
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["524288/34937".into(), "0".into()];
    procedure.endpoint_grid = "1/16".into();
    procedure.precision = crate::evidence::solve::Precision::AbsoluteWidthBits(vec![4, 8]);
    procedure.maximum_work = 26_915_605;
    let enclosure = procedure.enclosure.as_mut().unwrap();
    enclosure.refinement.precision = 4;
    enclosure.store.work = procedure.maximum_work;
    enclosure.operation.work = procedure.maximum_work;
    procedure
}

fn independent_claim_thresholds() {
    let mut state = fixtures::compact(2, "ring");
    let actors: Vec<_> = state.view().base.rows.keys().cloned().collect();
    state.view.ledger.counts.insert(actors[0].clone(), 2);
    state.view.ledger.counts.insert(actors[1].clone(), 3);
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["0".into()];
    let bound = bound::compact::BoundProcedure::new(&state, procedure.clone(), Limits::default()).unwrap();
    let fence = fence::compact::search(&bound, None).unwrap();
    let record = compact::solve(&bound, &fence).unwrap();
    let point = &record.solve.rounds[0].certified.point;
    let exact = [Fraction::parse("73/7"), Fraction::parse("43/4")];
    let equality = actors
        .iter()
        .zip(exact)
        .map(|(actor, q)| (actor.clone(), format!("{}/{}", q.0, q.1)))
        .collect();
    let check = compact::check_claim(&bound, &fence, point, 16, &equality).unwrap();
    for (actor, q) in actors.iter().zip(exact) {
        let support = &check.residual.standing[actor];
        rational_contains(&support.lower, &support.upper, q);
    }
    assert!(check.thresholds.values().all(|v| *v == compact::Threshold::Indecisive));
    let below = actors
        .iter()
        .zip(exact)
        .map(|(actor, q)| (actor.clone(), format!("{}/{}", q.0 - q.1, q.1)))
        .collect();
    let above = actors
        .iter()
        .zip(exact)
        .map(|(actor, q)| (actor.clone(), format!("{}/{}", q.0 + q.1, q.1)))
        .collect();
    assert!(
        compact::check_claim(&bound, &fence, point, 16, &below)
            .unwrap()
            .thresholds
            .values()
            .all(|v| *v == compact::Threshold::Pass)
    );
    assert!(
        compact::check_claim(&bound, &fence, point, 16, &above)
            .unwrap()
            .thresholds
            .values()
            .all(|v| *v == compact::Threshold::Fail)
    );
    for limit in [1, check.work.saturating_sub(1)] {
        let mut limited = procedure.clone();
        limited.maximum_replay_work = limit;
        let bound = bound::compact::BoundProcedure::new(&state, limited, Limits::default()).unwrap();
        assert!(
            compact::check_claim(&bound, &fence, point, 16, &equality).is_err(),
            "limit {limit}"
        );
    }
}

fn rational_contains(lower: &str, upper: &str, expected: Fraction) {
    assert!(
        !Fraction::parse(lower).order(expected).is_gt(),
        "lower {lower} > {expected:?}"
    );
    assert!(
        !Fraction::parse(upper).order(expected).is_lt(),
        "upper {upper} < {expected:?}"
    );
}

/// Claim: Every retained revision contains an independently calculated zero-tilt transport image.
/// ´claim:pnversion:exact-composition´
/// ´test:crate:versioned-exact-composition´
#[test]
fn versioned_exact_composition() {
    use nrz_cas::limits::Budget;
    let mut legacy = fixtures::legacy(2, "ring");
    let mut compact_state = fixtures::compact(2, "ring");
    let actors: Vec<_> = compact_state.view().base.rows.keys().cloned().collect();
    legacy.view.ledger.counts.insert(actors[0].clone(), 2);
    legacy.view.ledger.counts.insert(actors[1].clone(), 3);
    compact_state.view.ledger = legacy.view.ledger.clone();
    let before_legacy = legacy.view.ledger.clone();
    let before_compact = compact_state.view.ledger.clone();
    let f = Fraction::parse;
    let flow = dense_operator(
        &[vec![vec![f("2"), f("1")], vec![f("1"), f("2")]]],
        &[f("1")],
        &[f("1"), f("1")],
    );
    let counts = [f("2"), f("3")];
    let rates = [f("10"), f("11")];
    let expected: Vec<_> = (0..2)
        .map(|target| {
            let numerator = (0..2)
                .map(|source| counts[source].times(rates[source]).times(flow[source][target]))
                .fold(f("0"), Fraction::plus);
            let denominator = (0..2)
                .map(|source| counts[source].times(flow[source][target]))
                .fold(f("0"), Fraction::plus);
            (numerator, denominator, numerator.over(denominator))
        })
        .collect();
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["0".into()];
    let old_bound = bound::BoundProcedure::new(&legacy, procedure.clone(), Limits::default()).unwrap();
    let new_bound = bound::compact::BoundProcedure::new(&compact_state, procedure, Limits::default()).unwrap();
    let old_fence = fence::search(&old_bound, None).unwrap();
    let new_fence = fence::compact::search(&new_bound, None).unwrap();
    assert_eq!(old_fence.selected.as_deref(), Some("0"));
    assert_eq!(new_fence.selected.as_deref(), Some("0"));
    let prepared = prepared::solve(&old_bound, &old_fence).unwrap();
    let compact = compact::solve(&new_bound, &new_fence).unwrap();
    let bounded = bounded::solve(bounded::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let memoized = memoized::solve(memoized::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let domain = memoized::domain_solve(memoized::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let mut budget = Budget::new(Limits::default()).unwrap();
    for (actor, (_, _, exact)) in actors.iter().zip(&expected) {
        for bounds in [
            &prepared.solve.rounds[0].certified.image[actor],
            &compact.solve.rounds[0].certified.image[actor],
            &bounded.solve.rounds[0].certified.image[actor],
            &memoized.solve.rounds[0].certified.image[actor],
            &domain.solve.rounds[0].certified.image[actor],
        ] {
            rational_contains(&bounds.lower, &bounds.upper, *exact);
        }
        for bounds in [
            &prepared.solve.rounds[0].standing[actor],
            &compact.solve.rounds[0].standing[actor],
            &bounded.solve.rounds[0].standing[actor],
            &memoized.solve.rounds[0].standing[actor],
            &domain.solve.rounds[0].standing[actor],
        ] {
            rational_contains(&bounds.lower, &bounds.upper, *exact);
        }
    }
    for output in [
        &compact.solve.rounds[0].certified.transport,
        &bounded.solve.rounds[0].certified.transport,
        &memoized.solve.rounds[0].certified.transport,
        &domain.solve.rounds[0].certified.transport,
    ] {
        for (i, (numerator, denominator, _)) in expected.iter().enumerate() {
            let num = &output.numerator[i];
            rational_contains(
                &num.lower().exact_string(&mut budget).unwrap(),
                &num.upper().exact_string(&mut budget).unwrap(),
                *numerator,
            );
            let den = &output.denominator[i];
            rational_contains(
                &den.lower().exact_string(&mut budget).unwrap(),
                &den.upper().exact_string(&mut budget).unwrap(),
                *denominator,
            );
        }
    }
    assert_eq!(legacy.view().ledger, before_legacy);
    assert_eq!(compact_state.view().ledger, before_compact);
    nonzero_power_composition(&legacy, &compact_state, &actors);
    held_domain_composition();
}

fn held_domain_composition() {
    use crate::evidence::legacy_input::{BaseScore, CellIdentity, HeldCoefficient};
    let mut state = fixtures::compact(2, "ring");
    let actors: Vec<_> = state.view().base.rows.keys().cloned().collect();
    state
        .view
        .base
        .rows
        .get_mut(&actors[0])
        .unwrap()
        .get_mut(&actors[1])
        .unwrap()
        .score = BaseScore::Held {
        exact_part: "0".into(),
        terms: vec![HeldCoefficient {
            cell: CellIdentity {
                author: actors[0].clone(),
                family: "numerical fixture".into(),
                incidence: vec![],
                singleton: None,
            },
            radicand: "1/4".into(),
            domain_factor: "2".into(),
        }],
    };
    state.view.ledger.counts.insert(actors[0].clone(), 2);
    state.view.ledger.counts.insert(actors[1].clone(), 3);
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["0".into()];
    let bound = bound::compact::BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
    let accepted = fence::compact::search(&bound, None).unwrap();
    let record = memoized::domain_solve(memoized::Plan { working_precision: 32 }, &bound, &accepted).unwrap();
    for (actor, exact) in actors.iter().zip([Fraction::parse("73/7"), Fraction::parse("43/4")]) {
        let image = &record.solve.rounds[0].certified.image[actor];
        rational_contains(&image.lower, &image.upper, exact);
    }
}

fn nonzero_power_composition(
    legacy: &crate::evidence::legacy_input::FrozenState,
    compact_state: &CompactState,
    actors: &[String],
) {
    let mut procedure = fixtures::procedure();
    procedure.precision = crate::evidence::solve::Precision::AbsoluteWidthBits(vec![8]);
    procedure.enclosure.as_mut().unwrap().refinement.precision = 8;
    procedure.grid = vec!["1/3".into(), "0".into()];
    let old_bound = bound::BoundProcedure::new(legacy, procedure.clone(), Limits::default()).unwrap();
    let new_bound = bound::compact::BoundProcedure::new(compact_state, procedure, Limits::default()).unwrap();
    let old_fence = fence::search(&old_bound, None).unwrap();
    let new_fence = fence::compact::search(&new_bound, None).unwrap();
    assert_eq!(old_fence.selected.as_deref(), Some("1/3"));
    assert_eq!(new_fence.selected.as_deref(), Some("1/3"));
    let prepared = prepared::solve(&old_bound, &old_fence).unwrap();
    let compact = compact::solve(&new_bound, &new_fence).unwrap();
    let bounded = bounded::solve(bounded::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let memoized = memoized::solve(memoized::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let domain = memoized::domain_solve(memoized::Plan { working_precision: 32 }, &new_bound, &new_fence).unwrap();
    let points = [
        &prepared.solve.rounds[0].certified.point,
        &compact.solve.rounds[0].certified.point,
        &bounded.solve.rounds[0].certified.point,
        &memoized.solve.rounds[0].certified.point,
        &domain.solve.rounds[0].certified.point,
    ];
    let images = [
        &prepared.solve.rounds[0].certified.image,
        &compact.solve.rounds[0].certified.image,
        &bounded.solve.rounds[0].certified.image,
        &memoized.solve.rounds[0].certified.image,
        &domain.solve.rounds[0].certified.image,
    ];
    let one = I::point(Q(1, 1));
    let base = I::point(Q(2, 1));
    let counts = [I::point(Q(2, 1)), I::point(Q(3, 1))];
    let rates = [I::point(Q(10, 1)), I::point(Q(11, 1))];
    for (version, (point, image)) in points.iter().zip(images).enumerate() {
        for value in point.values() {
            assert!(Q(2, 1).le(Q::parse(value)), "wall clamp premise");
        }
        let factors: Vec<_> = actors
            .iter()
            .map(|actor| independent_activation(Q::parse(&point[actor]), false, false).root(3))
            .collect();
        let operator = dense_operator(&[vec![vec![base, factors[1]], vec![factors[0], base]]], &[one], &[one, one]);
        for (target, actor) in actors.iter().enumerate() {
            let denominator = (0..2)
                .map(|source| operator[source][target].mul(counts[source]))
                .fold(I::point(Q(0, 1)), I::add);
            let numerator = (0..2)
                .map(|source| operator[source][target].mul(counts[source]).mul(rates[source]))
                .fold(I::point(Q(0, 1)), I::add);
            let expected = numerator.div(denominator);
            let actual = &image[actor];
            let lower = Q::parse(&actual.lower);
            let upper = Q::parse(&actual.upper);
            assert!(
                lower.le(expected.0),
                "nonzero lower version {version} {actor}: actual {lower:?}, oracle {expected:?}"
            );
            assert!(
                expected.1.le(upper),
                "nonzero upper version {version} {actor}: actual {upper:?}, oracle {expected:?}"
            );
        }
    }
}

/// Claim: Prepared solve and original solve retain overlapping standing and replay scope.
/// ´claim:pnversion:prepared-solve-agreement´
/// ´test:crate:versioned-prepared-solve-agreement´
#[test]
fn versioned_prepared_solve_agreement() {
    use nrz_cas::{Rational, limits::Budget};
    for shape in ["ring", "dense"] {
        let state = fixtures::legacy(2, shape);
        let p = fixtures::procedure();
        let bound = bound::BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
        let fence = fence::search(&bound, None).unwrap();
        let legacy = conserved::solve(&bound, &fence).unwrap();
        let old_checked = conserved::replay(&bound, &legacy).unwrap();
        let fresh = prepared::solve(&bound, &fence).unwrap();
        let checked = prepared::replay(&bound, &fresh).unwrap();
        assert_eq!(legacy.fence, fresh.solve.fence);
        assert_eq!(checked.solve.rounds.len(), old_checked.rounds.len());
        let mut budget = Budget::new(Limits::default()).unwrap();
        for (old, new) in old_checked.rounds.iter().zip(&checked.solve.rounds) {
            assert_eq!(
                old.standing.keys().collect::<Vec<_>>(),
                new.standing.keys().collect::<Vec<_>>()
            );
            for (actor, a) in &old.standing {
                let b = &new.standing[actor];
                let al = Rational::parse(&a.lower, &mut budget).unwrap();
                let au = Rational::parse(&a.upper, &mut budget).unwrap();
                let bl = Rational::parse(&b.lower, &mut budget).unwrap();
                let bu = Rational::parse(&b.upper, &mut budget).unwrap();
                assert!(!al.compare(&bu, &mut budget).unwrap().is_gt());
                assert!(!bl.compare(&au, &mut budget).unwrap().is_gt());
            }
        }
        for (a, total) in [
            (&fresh.production, fresh.solve.work),
            (&fresh.mandatory_replay, fresh.solve.replay_work),
        ] {
            assert!(a.setup > 0);
            assert_eq!(
                a.setup + a.driver_work + a.map_passes.iter().sum::<u64>() + a.final_checks.iter().sum::<u64>(),
                total
            );
        }
        let mut wrong = fresh.clone();
        let primitives = &mut wrong.solve.rounds[0].proposals[0].primitives;
        assert_eq!(primitives[2].query, primitives[3].query);
        primitives[3].evidence.bounds = None;
        assert!(matches!(
            prepared::replay(&bound, &wrong),
            Err(conserved::Error::Primitive(crate::backend::Error::Declaration))
        ));
        let mut wrong = fresh.clone();
        wrong.revision = "unknown".into();
        assert!(matches!(prepared::replay(&bound, &wrong), Err(conserved::Error::Scope)));
        let mut wrong = fresh.clone();
        wrong.solve.replay_work += 1;
        assert!(matches!(prepared::replay(&bound, &wrong), Err(conserved::Error::ReplayWork)));
        let mut wrong = fresh.clone();
        wrong.solve.rounds[0].certified.point.values_mut().next().unwrap().push('0');
        assert!(prepared::replay(&bound, &wrong).is_err());
    }
}

/// Claim: Compact solve retains certified standing, fences and threshold decisions.
/// ´claim:pnversion:compact-solve-agreement´
/// ´test:crate:versioned-compact-solve-agreement´
#[test]
fn versioned_compact_solve_agreement() {
    use nrz_cas::{Rational, limits::Budget};
    for (n, shape) in [(2, "ring"), (3, "dense")] {
        let old = fixtures::legacy(n, shape);
        let fresh = fixtures::compact(n, shape);
        assert_eq!(old.view().support.sources, fresh.view().support.sources);
        assert_eq!(old.view().support.ranges, fresh.view().support.ranges);
        assert_eq!(fresh.view().support.depth, 1);
        let procedure = fixtures::procedure();
        assert_eq!(procedure, fixtures::procedure());
        let old_bound = bound::BoundProcedure::new(&old, procedure.clone(), Limits::default()).unwrap();
        let new_bound = bound::compact::BoundProcedure::new(&fresh, procedure.clone(), Limits::default()).unwrap();
        let af = fence::search(&old_bound, None).unwrap();
        let bf = fence::compact::search(&new_bound, None).unwrap();
        assert_eq!(af.evidence, bf.evidence);
        let old_record = prepared::solve(&old_bound, &af).unwrap();
        let old_checked = prepared::replay(&old_bound, &old_record).unwrap();
        let record = compact::solve(&new_bound, &bf).unwrap();
        let checked = compact::replay(&new_bound, &record).unwrap();
        assert!(compact_counters(&record.solve).contains("K="));
        let limits = Limits {
            work: 100_000_000,
            ..Limits::default()
        };
        let mut budget = Budget::new(limits).unwrap();
        for (old, new) in old_checked.solve.rounds.iter().zip(&checked.solve.rounds) {
            for (actor, r) in &old.standing {
                let interval = &new.standing[actor];
                assert!(
                    !Rational::parse(&r.lower, &mut budget)
                        .unwrap()
                        .compare(&Rational::parse(&interval.upper, &mut budget).unwrap(), &mut budget)
                        .unwrap()
                        .is_gt()
                );
                assert!(
                    !Rational::parse(&interval.lower, &mut budget)
                        .unwrap()
                        .compare(&Rational::parse(&r.upper, &mut budget).unwrap(), &mut budget)
                        .unwrap()
                        .is_gt()
                );
            }
            let thresholds = new
                .standing
                .iter()
                .map(|(old_bound, r)| (old_bound.clone(), r.lower.clone()))
                .collect();
            let check = compact::check_claim(&new_bound, &bf, &new.certified.point, 16, &thresholds).unwrap();
            assert_eq!(check.residual.proposals, Vec::new());
            assert_eq!(check.residual.standing, new.standing);
            assert!(check.thresholds.values().all(|v| *v == compact::Threshold::Pass));
            assert!(compact::check_claim(&new_bound, &bf, &new.certified.point, 17, &thresholds).is_err());
            let middle = new
                .standing
                .iter()
                .map(|(old_bound, r)| {
                    (
                        old_bound.clone(),
                        Rational::parse(&r.lower, &mut budget)
                            .unwrap()
                            .add(&Rational::parse(&r.upper, &mut budget).unwrap(), &mut budget)
                            .unwrap()
                            .div(&Rational::parse("2", &mut budget).unwrap(), &mut budget)
                            .unwrap()
                            .exact_string(&mut budget)
                            .unwrap(),
                    )
                })
                .collect();
            let check = compact::check_claim(&new_bound, &bf, &new.certified.point, 16, &middle).unwrap();
            assert!(check.thresholds.values().any(|v| *v == compact::Threshold::Indecisive));
            fail_thresholds(&new_bound, &bf, new, &mut budget);
        }
        let mut bad = record.clone();
        bad.solve.replay_work += 1;
        assert!(matches!(compact::replay(&new_bound, &bad), Err(conserved::Error::ReplayWork)));
        let mut bad = record.clone();
        bad.revision = "prepared-rational-v1".into();
        assert!(matches!(compact::replay(&new_bound, &bad), Err(conserved::Error::Scope)));
    }
}

/// Claim: Bounded scalar evidence replays and retains the compact standing scope.
/// ´claim:pnversion:bounded-activation-solves´
/// ´test:crate:versioned-bounded-activation-solves´
#[test]
fn versioned_bounded_activation_solves() {
    use nrz_cas::{Rational, limits::Budget};
    for (n, shape) in [(3, "dense"), (2, "ring")] {
        let state = fixtures::compact(n, shape);
        let procedure = fixtures::procedure();
        let bound = bound::compact::BoundProcedure::new(&state, procedure.clone(), Limits::default()).unwrap();
        let fence = fence::compact::search(&bound, None).unwrap();
        let old = compact::solve(&bound, &fence).unwrap();
        compact::replay(&bound, &old).unwrap();
        let plan = bounded::Plan { working_precision: 32 };
        let result = bounded::solve(plan, &bound, &fence).unwrap();
        let checked = bounded::replay(plan, &bound, &result).unwrap();
        assert!(bounded_counters(&result.solve).contains("K="));
        assert_eq!(checked.solve.rounds.len(), result.solve.rounds.len());
        for (a, b) in checked.solve.rounds.iter().zip(&result.solve.rounds) {
            assert_eq!(a.standing, b.standing);
            assert_eq!(a.residual, b.residual);
            assert_eq!(a.radius, b.radius);
            assert_eq!(a.certified.bounded, b.certified.bounded);
            assert_eq!(a.proposals.len(), b.proposals.len());
            for (a, b) in a.proposals.iter().zip(&b.proposals) {
                assert_eq!(a.bounded, b.bounded);
                assert_eq!(a.image, b.image);
            }
        }
        assert_eq!(
            result.solve.work,
            result.production.setup
                + result.production.driver_work
                + result.production.map_passes.iter().sum::<u64>()
                + result.production.final_checks.iter().sum::<u64>()
        );
        assert_eq!(
            result.solve.replay_work,
            result.mandatory_replay.setup
                + result.mandatory_replay.driver_work
                + result.mandatory_replay.map_passes.iter().sum::<u64>()
                + result.mandatory_replay.final_checks.iter().sum::<u64>()
        );
        let mut budget = Budget::new(Limits::default()).unwrap();
        for (a, b) in old.solve.rounds.iter().zip(&checked.solve.rounds) {
            for (actor, a) in &a.standing {
                let b = &b.standing[actor];
                assert!(
                    !Rational::parse(&a.lower, &mut budget)
                        .unwrap()
                        .compare(&Rational::parse(&b.upper, &mut budget).unwrap(), &mut budget)
                        .unwrap()
                        .is_gt()
                );
                assert!(
                    !Rational::parse(&b.lower, &mut budget)
                        .unwrap()
                        .compare(&Rational::parse(&a.upper, &mut budget).unwrap(), &mut budget)
                        .unwrap()
                        .is_gt()
                );
            }
        }
        assert!(
            result
                .solve
                .rounds
                .iter()
                .any(|r| r.certified.bounded.iter().any(|s| s.result.is_ok()))
        );
        bounded_refusals(&bound, &old, &result, &fence);
        if n == 2 {
            bounded_non_dyadic(&state);
        }
    }
}

fn bounded_non_dyadic(state: &crate::evidence::compact_input::CompactState) {
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["1/3".into(), "0".into()];
    let bound = bound::compact::BoundProcedure::new(state, procedure, Limits::default()).unwrap();
    let fence = fence::compact::search(&bound, None).unwrap();
    assert_eq!(fence.selected.as_deref(), Some("1/3"));
    let plan = bounded::Plan { working_precision: 32 };
    let record = bounded::solve(plan, &bound, &fence).unwrap();
    bounded::replay(plan, &bound, &record).unwrap();
    assert!(record.solve.rounds.iter().any(|r| {
        r.certified
            .bounded
            .iter()
            .any(|s| s.result == Err(crate::preparation::activation::bounded::Refusal::NonDyadicExponent))
    }));
    assert!(record.solve.rounds.iter().any(|r| r.certified.primitives.iter().any(|s| {
        s.query
            .nodes
            .iter()
            .any(|n| matches!(n, crate::evidence::primitive::Node::PositivePower(_, exponent) if exponent == "1/3"))
    })));
}

fn bounded_refusals(
    bound: &bound::compact::BoundProcedure<'_>,
    old: &conserved::compact::Record,
    result: &conserved::bounded::Record,
    fence: &fence::Search,
) {
    let plan = result.plan;
    let mut changed = result.clone();
    changed.revision.clone_from(&old.revision);
    assert!(matches!(bounded::replay(plan, bound, &changed), Err(conserved::Error::Scope)));
    let mut changed_old = old.clone();
    changed_old.revision.clone_from(&result.revision);
    assert!(matches!(compact::replay(bound, &changed_old), Err(conserved::Error::Scope)));
    assert!(matches!(
        bounded::replay(bounded::Plan { working_precision: 48 }, bound, result),
        Err(conserved::Error::Scope)
    ));
    let mut changed = result.clone();
    changed.solve.rounds[0].certified.bounded[0].work += 1;
    assert!(matches!(bounded::replay(plan, bound, &changed), Err(conserved::Error::Map)));
    let mut changed = result.clone();
    changed.solve.rounds[0].certified.bounded[0].result = Err(crate::preparation::activation::bounded::Refusal::OutsideDomain);
    assert!(matches!(bounded::replay(plan, bound, &changed), Err(conserved::Error::Map)));
    let fallback_plan = bounded::Plan { working_precision: 16 };
    let fallback = bounded::solve(fallback_plan, bound, fence).unwrap();
    bounded::replay(fallback_plan, bound, &fallback).unwrap();
    assert!(fallback.solve.rounds.iter().any(|r| {
        r.certified
            .bounded
            .iter()
            .any(|s| s.result == Err(crate::preparation::activation::bounded::Refusal::TargetNotCertifiable))
    }));
    assert!(fallback.solve.rounds.iter().any(|r| r.certified.primitives.len() > 2));
}

fn compact_counters(r: &conserved::compact::records::SolveRecord) -> String {
    let k: usize = r.rounds.iter().map(|r| r.proposals.len()).sum();
    let primitive_count: usize = r
        .rounds
        .iter()
        .map(|r| r.certified.primitives.len() + r.proposals.iter().map(|p| p.primitives.len()).sum::<usize>())
        .sum();
    let transcript = format!("{r:?}");
    format!(
        "K={k} precision_rounds={} primitive_count={primitive_count} solve_work={} replay_work={} diagnostic_transcript_bytes={} retained_heap_bytes=unavailable-no-allocator-counter residuals={:?}",
        r.rounds.len(),
        r.work,
        r.replay_work,
        transcript.len(),
        r.rounds.iter().map(|r| &r.residual).collect::<Vec<_>>()
    )
}

/// Claim: Previous-pass memoization preserves exact request evidence and scope.
/// ´claim:pnversion:memoized-solve-agreement´
/// ´test:crate:versioned-memoized-solve-agreement´
#[test]
fn versioned_memoized_solve_agreement() {
    for (n, shape) in [(4, "ring"), (3, "dense")] {
        let state = fixtures::compact(n, shape);
        let p = fixtures::procedure();
        let bound = bound::compact::BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
        let fence = fence::compact::search(&bound, None).unwrap();
        let old = bounded::solve(bounded::Plan { working_precision: 32 }, &bound, &fence).unwrap();
        let plan = memoized::Plan { working_precision: 32 };
        let fresh = memoized::solve(plan, &bound, &fence).unwrap();
        assert!(memoized_counters(&fresh.solve).contains("K="));
        let checked = memoized::replay(plan, &bound, &fresh).unwrap();
        assert!(fresh.solve.work < old.solve.work);
        if n == 4 {
            assert!(
                fresh
                    .solve
                    .rounds
                    .iter()
                    .flat_map(|r| &r.proposals)
                    .any(|m| m.memo.previous_hits > 0)
            );
        }
        for (a, b) in old.solve.rounds.iter().zip(&checked.solve.rounds) {
            assert_eq!(a.standing, b.standing);
            for (a, b) in a
                .proposals
                .iter()
                .chain([&a.certified])
                .zip(b.proposals.iter().chain([&b.certified]))
            {
                assert_eq!(a.image, b.image);
                assert_eq!(a.bounded.len(), b.bounded.len());
                for (a, b) in a.bounded.iter().zip(&b.bounded) {
                    assert_eq!(format!("{:?}", a.input), format!("{:?}", b.input));
                    assert_eq!(a.result, b.result);
                    assert_eq!(a.work, b.work);
                }
                assert_eq!(b.memo.hits + b.memo.misses, u64::try_from(b.bounded.len()).unwrap());
                assert!(b.memo.retained <= 3 * n);
            }
        }
        if n == 3 {
            let fallback_plan = memoized::Plan { working_precision: 16 };
            let fallback = memoized::solve(fallback_plan, &bound, &fence).unwrap();
            memoized::replay(fallback_plan, &bound, &fallback).unwrap();
            assert!(fallback.solve.rounds.iter().any(|r| r.certified.primitives.len() > 2));
            let old_fallback = bounded::solve(bounded::Plan { working_precision: 16 }, &bound, &fence).unwrap();
            assert_fallback_equivalence(&old_fallback.solve, &fallback.solve);
        }
        let mut bad = fresh.clone();
        bad.solve.rounds[0].proposals[0].memo.hits += 1;
        assert!(matches!(memoized::replay(plan, &bound, &bad), Err(conserved::Error::Map)));
        let mut bad = fresh.clone();
        bad.revision = old.revision.clone();
        assert!(matches!(memoized::replay(plan, &bound, &bad), Err(conserved::Error::Scope)));
        let mut bad = old.clone();
        bad.revision = fresh.revision.clone();
        assert!(matches!(
            bounded::replay(bad.plan, &bound, &bad),
            Err(conserved::Error::Scope)
        ));
    }
}

fn bounded_counters(r: &conserved::bounded::records::SolveRecord) -> String {
    let k: usize = r.rounds.iter().map(|r| r.proposals.len()).sum();
    let primitive_count: usize = r
        .rounds
        .iter()
        .map(|r| r.certified.primitives.len() + r.proposals.iter().map(|p| p.primitives.len()).sum::<usize>())
        .sum();
    let transcript = format!("{r:?}");
    format!(
        "K={k} precision_rounds={} primitive_count={primitive_count} solve_work={} replay_work={} diagnostic_transcript_bytes={} retained_heap_bytes=unavailable-no-allocator-counter residuals={:?}",
        r.rounds.len(),
        r.work,
        r.replay_work,
        transcript.len(),
        r.rounds.iter().map(|r| &r.residual).collect::<Vec<_>>()
    )
}

fn memoized_counters(r: &conserved::memoized::records::SolveRecord) -> String {
    let k: usize = r.rounds.iter().map(|round| round.proposals.len()).sum();
    let primitive_count: usize = r
        .rounds
        .iter()
        .map(|round| round.certified.primitives.len() + round.proposals.iter().map(|map| map.primitives.len()).sum::<usize>())
        .sum();
    let transcript = format!("{r:?}");
    format!(
        "K={k} precision_rounds={} primitive_count={primitive_count} solve_work={} replay_work={} diagnostic_transcript_bytes={} retained_heap_bytes=unavailable-no-allocator-counter residuals={:?}",
        r.rounds.len(),
        r.work,
        r.replay_work,
        transcript.len(),
        r.rounds.iter().map(|round| &round.residual).collect::<Vec<_>>()
    )
}

fn fail_thresholds(
    bound: &bound::compact::BoundProcedure<'_>,
    fence: &fence::Search,
    new: &conserved::compact::records::ResidualRound,
    budget: &mut nrz_cas::limits::Budget,
) {
    use nrz_cas::Rational;
    let above = new
        .standing
        .iter()
        .map(|(actor, r)| {
            let upper = Rational::parse(&r.upper, budget).unwrap();
            let one = Rational::parse("1", budget).unwrap();
            (actor.clone(), upper.add(&one, budget).unwrap().exact_string(budget).unwrap())
        })
        .collect();
    let check = compact::check_claim(bound, fence, &new.certified.point, 16, &above).unwrap();
    assert!(check.thresholds.values().all(|v| *v == compact::Threshold::Fail));
}

/// Claim: Domain solve retains the strict-power fallback and independent replay.
/// ´claim:pnversion:domain-solve-agreement´
/// ´test:crate:versioned-domain-solve-agreement´
#[test]
fn versioned_domain_solve_agreement() {
    for zero in [false, true] {
        let state = fixtures::compact(2, "ring");
        let mut p = fixtures::procedure();
        if zero {
            p.fence.as_mut().unwrap().shape.fill("zero".into());
        }
        let bound = bound::compact::BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
        let fence = fence::compact::search(&bound, None).unwrap();
        assert_ne!(fence.selected.as_deref(), Some("0"));
        let plan = memoized::Plan { working_precision: 32 };
        let old = memoized::solve(plan, &bound, &fence).unwrap();
        let fresh = memoized::domain_solve(plan, &bound, &fence).unwrap();
        memoized::replay(plan, &bound, &old).unwrap();
        memoized::domain_replay(plan, &bound, &fresh).unwrap();
        assert!(matches!(memoized::replay(plan, &bound, &fresh), Err(conserved::Error::Scope)));
        assert!(matches!(
            memoized::domain_replay(plan, &bound, &old),
            Err(conserved::Error::Scope)
        ));
        assert_ne!(fresh.solve.work, old.solve.work);
        assert_eq!(old.solve.rounds.len(), fresh.solve.rounds.len());
        let mut refusals = 0;
        for (old, new) in old.solve.rounds.iter().zip(&fresh.solve.rounds) {
            assert_eq!(old.standing, new.standing);
            for (a, b) in old
                .proposals
                .iter()
                .chain([&old.certified])
                .zip(new.proposals.iter().chain([&new.certified]))
            {
                assert_eq!(a.image, b.image);
                for scalar in &b.bounded {
                    if let memoized::records::ScalarInput::Power { exponent, .. } = &scalar.input {
                        if zero {
                            assert_eq!(exponent, "0");
                            assert_eq!(
                                scalar.result,
                                Err(crate::preparation::activation::bounded::Refusal::OutsideDomain)
                            );
                            refusals += 1;
                        } else {
                            assert!(scalar.result.is_ok());
                        }
                    }
                }
            }
        }
        if zero {
            assert!(refusals > 0);
        }
    }
}

fn assert_fallback_equivalence(
    old_fallback: &conserved::bounded::records::SolveRecord,
    fallback: &conserved::memoized::records::SolveRecord,
) {
    assert_eq!(old_fallback.rounds.len(), fallback.rounds.len());
    for (a, b) in old_fallback.rounds.iter().zip(&fallback.rounds) {
        assert_eq!(a.proposals.len(), b.proposals.len());
        for (a, b) in a
            .proposals
            .iter()
            .chain([&a.certified])
            .zip(b.proposals.iter().chain([&b.certified]))
        {
            assert_eq!(a.primitives.len(), b.primitives.len());
            for (a, b) in a.primitives.iter().zip(&b.primitives) {
                assert_eq!(a.query, b.query);
                assert_eq!(a.evidence.bounds, b.evidence.bounds);
                assert_eq!(a.evidence.outcome, b.evidence.outcome);
                assert_eq!(a.evidence.attachment, b.evidence.attachment);
            }
        }
    }
}

fn rational_le(a: &str, b: &str, budget: &mut nrz_cas::limits::Budget) -> bool {
    let a = nrz_cas::Rational::parse(a, budget).unwrap();
    let b = nrz_cas::Rational::parse(b, budget).unwrap();
    !a.compare(&b, budget).unwrap().is_gt()
}

/// Claim: At rung one, the support of every admitted solve contains an exact rational box around the standing.
/// The question is worked in (´sec:pnnum:worked-standing´); the boxes and the least contraction were calculated in fractions outside this code.
/// A standing without the activation misses the box. A contraction below the exact fence bound of at least 0.0533103 fails its own assertion,
/// because the certified image alone already contains the box.
/// (´cor:pnnum:soundness´) (´inv:evidence:outward-support´)
/// ´claim:pnnum:standing-positive-contraction´
/// ´test:crate:positive-contraction-support-contains-exact-standing´
#[test]
fn positive_contraction_support_contains_exact_standing() {
    let mut legacy = fixtures::legacy(2, "ring");
    let mut compact_state = fixtures::compact(2, "ring");
    let actors: Vec<_> = compact_state.view().base.rows.keys().cloned().collect();
    legacy.view.ledger.counts.insert(actors[0].clone(), 2);
    legacy.view.ledger.counts.insert(actors[1].clone(), 3);
    compact_state.view.ledger = legacy.view.ledger.clone();
    let mut procedure = fixtures::procedure();
    procedure.grid = vec!["1".into(), "0".into()];
    let old_bound = bound::BoundProcedure::new(&legacy, procedure.clone(), Limits::default()).unwrap();
    let new_bound = bound::compact::BoundProcedure::new(&compact_state, procedure, Limits::default()).unwrap();
    let old_fence = fence::search(&old_bound, None).unwrap();
    let new_fence = fence::compact::search(&new_bound, None).unwrap();
    assert_eq!(old_fence.selected.as_deref(), Some("1"));
    assert_eq!(new_fence.selected.as_deref(), Some("1"));
    let legacy_result = conserved::solve(&old_bound, &old_fence).unwrap();
    let prepared_result = prepared::solve(&old_bound, &old_fence).unwrap();
    let compact_result = compact::solve(&new_bound, &new_fence).unwrap();
    let plan = bounded::Plan { working_precision: 32 };
    let bounded_result = bounded::solve(plan, &new_bound, &new_fence).unwrap();
    let memo_plan = memoized::Plan { working_precision: 32 };
    let memo_result = memoized::solve(memo_plan, &new_bound, &new_fence).unwrap();
    let domain_result = memoized::domain_solve(memo_plan, &new_bound, &new_fence).unwrap();
    let rounds = [
        (
            "legacy",
            &legacy_result.rounds[0].standing,
            legacy_result.rounds[0].contraction.as_str(),
        ),
        (
            "prepared",
            &prepared_result.solve.rounds[0].standing,
            prepared_result.solve.rounds[0].contraction.as_str(),
        ),
        (
            "compact",
            &compact_result.solve.rounds[0].standing,
            compact_result.solve.rounds[0].contraction.as_str(),
        ),
        (
            "bounded",
            &bounded_result.solve.rounds[0].standing,
            bounded_result.solve.rounds[0].contraction.as_str(),
        ),
        (
            "memoized",
            &memo_result.solve.rounds[0].standing,
            memo_result.solve.rounds[0].contraction.as_str(),
        ),
        (
            "domain",
            &domain_result.solve.rounds[0].standing,
            domain_result.solve.rounds[0].contraction.as_str(),
        ),
    ];
    let fixed = [("10.4254279", "10.4254285"), ("10.7523760", "10.7523773")];
    let broad = [("10.4216", "10.4293"), ("10.7485", "10.7562")];
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    for (name, standing, contraction) in rounds {
        assert!(
            rational_le("533103/10000000", contraction, &mut budget),
            "{name} contraction {contraction}"
        );
        assert!(rational_le(contraction, "9/125", &mut budget), "{name} fence {contraction}");
        for (actor, (sharp, outer)) in actors.iter().zip(fixed.iter().zip(broad)) {
            let support = &standing[actor];
            assert!(
                rational_le(&support.lower, outer.1, &mut budget) && rational_le(outer.0, &support.upper, &mut budget),
                "{name} broad overlap {actor}"
            );
            assert!(
                rational_le(&support.lower, sharp.0, &mut budget) && rational_le(sharp.1, &support.upper, &mut budget),
                "{name} sharp containment {actor}: {}..{}",
                support.lower,
                support.upper
            );
        }
    }
}

/// Claim: Source-produced unwrapped records retain their mandatory replay Work and refuse a changed radius.
/// The second record holds a fence attempt stopped by its Work limit, inside a solve that finished at rung zero.
/// A receiver that does not compare the radius fails the last assertion. (´inv:extraction:reasonable-transfer´)
/// ´claim:pnlegacy:source-record-replay´
/// ´test:crate:legacy-source-records-replay-and-refuse-a-changed-radius´
#[test]
fn legacy_source_records_replay_and_refuse_a_changed_radius() {
    for (record, limited, source_work, source_replay_work) in [
        (legacy_source_records::pass(), false, 149_845_848, 76_669_526),
        (legacy_source_records::limit(), true, 273_432, 273_432),
    ] {
        let state = fixtures::legacy(2, "ring");
        let procedure = if limited {
            source_worklimit_procedure()
        } else {
            fixtures::procedure()
        };
        let bound = bound::BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
        assert_eq!(record.work, source_work);
        assert_eq!(record.replay_work, source_replay_work);
        if limited {
            assert_eq!(record.fence.attempts[0].stop, crate::evidence::solve::AttemptStop::WorkLimit);
        }
        let checked = crate::legacy::conserved::replay(&bound, &record).unwrap();
        assert_eq!(checked.work, source_replay_work);
        assert_eq!(checked.rounds.len(), record.rounds.len());
        for (supplied, replayed) in record.rounds.iter().zip(&checked.rounds) {
            assert_eq!(replayed.residual, supplied.residual);
            assert_eq!(replayed.contraction, supplied.contraction);
            assert_eq!(replayed.radius, supplied.radius);
            assert_eq!(replayed.standing, supplied.standing);
            assert_eq!(replayed.certified.point, supplied.certified.point);
        }
        let mut changed = record;
        changed.rounds[0].radius = "0".into();
        assert!(matches!(
            crate::legacy::conserved::replay(&bound, &changed),
            Err(crate::legacy::conserved::Error::Radius)
        ));
    }
}

fn assert_solve_work_fault(
    route: &str,
    result: Option<conserved::Error>,
    inside_map: bool,
    limit: u64,
    needed: u64,
    operation: &str,
) {
    use crate::evidence::primitive::FaultAssertion;
    use nrz_cas::{Exhaustion, FaultKind, limits::BudgetKind};

    let actual = match result {
        Some(conserved::Error::Primitive(crate::preparation::Error::Resource(fault))) if !inside_map => fault,
        Some(conserved::Error::Arithmetic(fault)) if inside_map => fault.into(),
        other => panic!("{route}: expected Work exhaustion in the named scope, got {other:?}"),
    };
    assert_eq!(
        actual,
        FaultAssertion {
            kind: FaultKind::Exhausted {
                reason: Exhaustion::Limit,
                budget: BudgetKind::Work,
                limit,
                needed,
            },
            operation: operation.into(),
            logical_id: None,
        },
        "{route}"
    );
}

/// Claim: Work stops in shared preparation and in each reached map retain their full typed causes.
/// ´claim:pnversion:solve-resource-cause´
/// Source provenance: `packages/epoch/tests/workload_correctness.rs:147` at 69badaa8881ecde17785311f64be5332af2611aa, `solve_resource_cause`.
/// ´test:crate:solve-resource-cause´
#[test]
fn solve_resource_cause() {
    let legacy = fixtures::legacy(4, "ring");
    let compact_state = fixtures::compact(4, "ring");
    let mut p = fixtures::procedure();
    p.maximum_work = 200_000_000;
    p.maximum_solve_work = p.maximum_work;
    p.maximum_replay_work = p.maximum_work;
    let e = p.enclosure.as_mut().unwrap();
    e.operation.work = p.maximum_work;
    e.operation.arithmetic_steps = 5_000_000;
    e.store = e.operation.clone();
    let bound = bound::BoundProcedure::new(&legacy, p.clone(), Limits::default()).unwrap();
    let search = fence::search(&bound, None).unwrap();
    assert_eq!(search.selected.as_deref(), Some("1"));
    let refusal = conserved::solve(&bound, &search).err();
    let full_compact = bound::compact::BoundProcedure::new(&compact_state, p.clone(), Limits::default()).unwrap();
    let full_compact_search = fence::compact::search(&full_compact, None).unwrap();
    assert_eq!(full_compact_search.selected.as_deref(), Some("1"));
    let prepared_full = prepared::solve(&bound, &search).err();
    let compact_full = compact::solve(&full_compact, &full_compact_search).err();

    // The last three routes finish at the original ceiling. A smaller solve
    // allowance reaches a primitive on all six without changing the fence.
    p.maximum_solve_work = 1_000_000;
    let old = bound::BoundProcedure::new(&legacy, p.clone(), Limits::default()).unwrap();
    let new = bound::compact::BoundProcedure::new(&compact_state, p.clone(), Limits::default()).unwrap();
    let a = fence::search(&old, None).unwrap();
    let b = fence::compact::search(&new, None).unwrap();
    assert_eq!(a.selected.as_deref(), Some("1"));
    assert_eq!(b.selected, a.selected);
    let bounded_plan = bounded::Plan { working_precision: 32 };
    let plan = memoized::Plan { working_precision: 32 };
    let comparison = (125_034, 125_058, "rational comparison");
    let product = (122_103, 122_124, "rational multiplication");
    for (route, result, (limit, needed, operation)) in [
        ("original", refusal, (28_715_013, 28_715_058, "rational multiplication")),
        (
            "prepared at 200 million",
            prepared_full,
            (9_221_705, 9_221_749, "rational comparison"),
        ),
        (
            "compact at 200 million",
            compact_full,
            (14_997_862, 14_997_911, "rational comparison"),
        ),
        ("legacy", conserved::solve(&old, &a).err(), comparison),
        ("prepared", prepared::solve(&old, &a).err(), product),
        ("compact", compact::solve(&new, &b).err(), product),
        ("bounded", bounded::solve(bounded_plan, &new, &b).err(), product),
        ("memoized", memoized::solve(plan, &new, &b).err(), product),
        ("domain", memoized::domain_solve(plan, &new, &b).err(), product),
    ] {
        assert_solve_work_fault(route, result, false, limit, needed, operation);
    }
    // At ten million the shared setup completes and each remaining route
    // spends its allowance inside its own map.
    p.maximum_solve_work = 10_000_000;
    let own_map = bound::compact::BoundProcedure::new(&compact_state, p, Limits::default()).unwrap();
    let own_search = fence::compact::search(&own_map, None).unwrap();
    assert_eq!(own_search.selected.as_deref(), Some("1"));
    for (route, result, needed, operation) in [
        (
            "bounded",
            bounded::solve(bounded_plan, &own_map, &own_search).err(),
            9_960_295,
            "rational comparison",
        ),
        (
            "memoized",
            memoized::solve(plan, &own_map, &own_search).err(),
            9_960_293,
            "rational division",
        ),
        (
            "domain",
            memoized::domain_solve(plan, &own_map, &own_search).err(),
            9_960_291,
            "rational division",
        ),
    ] {
        assert_solve_work_fault(route, result, true, 9_960_266, needed, operation);
    }
}
