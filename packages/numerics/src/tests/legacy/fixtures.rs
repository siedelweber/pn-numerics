//! Test-only frozen inputs transcribed from the selected source fixture builders.
//! The separately captured source fields below are compared through local accessors.
//! (´dec:pnlegacy:fixtures´) (´tab:pnlegacy:test-source´)

// Local exact-value fixture account (CC0-1.0 source data; Rust test code AGPL-3.0-only).
// Id/value mapping: packages/documents/src/pins_epoch.rs blob b19a7050730fa8f214cc6e2a52da516857218153;
// selected values: packages/documents/src/pins_epoch.toml blob ba3769271a7ece98cf0b18e186834ab30961c251;
// originating rows and units: docs/inputs/numbers.toml blob d99596ebbcab3a69d7760a6173a07e50aee3921f.
// Every row names its original id, exact value, unit, request/policy scope and source test line.
// num:numbers:candidate-total-work | 64097175 | Work | conserved solve/replay request | solve.rs:3378
// num:numbers:certified-map-work | 51033270 | Work | conserved solve/replay request | solve.rs:3397
// num:numbers:certified-transport-work | 583937 | Work | conserved solve/replay request | solve.rs:3414,3415,3421
// num:numbers:enclosed-depth-mass-count | 4 | dimensionless | enclosed wall request/policy | solve.rs:1397,1406
// num:numbers:enclosed-wall-production-work | 612584299 | Work | enclosed wall request/policy | solve.rs:1513
// num:numbers:enclosed-wall-replay-work | 380980787 | Work | enclosed wall request/policy | solve.rs:1514
// num:numbers:enclosed-work-ceiling | 2000000000 | Work | enclosed wall request/policy | solve.rs:1418
// num:numbers:first-proposal-work | 20450944 | Work | conserved solve/replay request | solve.rs:3398
// num:numbers:frozen-box-map-work | 411904756 | Work | two-map verification request | solve.rs:3099,3105,3106,3113
// num:numbers:frozen-declared-depth-count | 4 | dimensionless | two-map verification request | solve.rs:3047,3479
// num:numbers:frozen-image-first-radius | 12934495/4302372864 | dimensionless | two-map verification request | solve.rs:3101
// num:numbers:frozen-one-map-radius | 115395727595/4302372864 | dimensionless | two-map verification request | solve.rs:3100
// num:numbers:frozen-point-map-work | 394358227 | Work | two-map verification request | solve.rs:3098
// num:numbers:frozen-supported-depth-count | 3 | dimensionless | two-map verification request | solve.rs:3052,3484
// num:numbers:proposal-prefix-work | 4219729 | Work | proposal/replay prefix policy | solve.rs:4076
// num:numbers:rational-wall-production-work | 455927402 | Work | enclosed wall request/policy | solve.rs:1523
// num:numbers:rational-wall-replay-work | 252822503 | Work | enclosed wall request/policy | solve.rs:1524
// num:numbers:reference-squared-bleed | 1/400 | dimensionless | shared frozen profile | solve.rs:1646,3431,3439,3453,4085; common/mod.rs:34
// num:numbers:reference-work-ceiling | 2000000000 | Work | enclosed wall request/policy | solve.rs:1445,1446
// num:numbers:second-proposal-work | 43330725 | Work | conserved solve/replay request | solve.rs:3396
// num:numbers:solve-certifying-prefix-work | 4924286 | Work | proposal/replay prefix policy | solve.rs:3448,4077
// num:numbers:solve-quarter-alice-width | 4379964147582925249900990/204216272147387762307073 | dimensionless | conserved solve/replay request | solve.rs:4016
// num:numbers:solve-quarter-bob-width | 4914179380769986304243500/204216272147387762307073 | dimensionless | conserved solve/replay request | solve.rs:4017
// num:numbers:solve-quarter-carol-width | 4895274571658931454953260/204216272147387762307073 | dimensionless | conserved solve/replay request | solve.rs:4018
// num:numbers:solve-quarter-dave-width | 4847976380148668165378860/204216272147387762307073 | dimensionless | conserved solve/replay request | solve.rs:4019
// num:numbers:solve-quarter-one-work | 71352757 | Work | conserved solve/replay request | solve.rs:3957
// num:numbers:solve-quarter-radius | 554880343262225/43841845855598 | dimensionless | conserved solve/replay request | solve.rs:4014
// num:numbers:solve-quarter-residual | 110976068652445/43841845855598 | dimensionless | conserved solve/replay request | solve.rs:4013
// num:numbers:solve-quarter-two-work | 114618499 | Work | conserved solve/replay request | solve.rs:3337,3339,3340,3346,3959
// num:numbers:solve-sixteenth-alice-width | 17480737461808201588044445/816865088589551049228292 | dimensionless | conserved solve/replay request | solve.rs:4006
// num:numbers:solve-sixteenth-bob-width | 9789239633016473196927485/408432544294775524614146 | dimensionless | conserved solve/replay request | solve.rs:4007
// num:numbers:solve-sixteenth-carol-width | 9751430014794363498347005/408432544294775524614146 | dimensionless | conserved solve/replay request | solve.rs:4008
// num:numbers:solve-sixteenth-dave-width | 9656833631773836919198205/408432544294775524614146 | dimensionless | conserved solve/replay request | solve.rs:4009
// num:numbers:solve-sixteenth-one-work | 71819896 | Work | conserved solve/replay request | solve.rs:3958
// num:numbers:solve-sixteenth-radius | 4418047176245575/350734766844784 | dimensionless | conserved solve/replay request | solve.rs:4004
// num:numbers:solve-sixteenth-residual | 883609435249115/350734766844784 | dimensionless | conserved solve/replay request | solve.rs:4003
// num:numbers:solve-sixteenth-two-work | 115287737 | Work | conserved solve/replay request | solve.rs:3293,3367,3368,3374,3956
// num:numbers:split-endpoint-grid | 1/16 | dimensionless | mandatory replay request | replay_work.rs:9,47
// num:numbers:verification-trial-work-ceiling | 20000000000 | Work | two-map verification request | solve.rs:3068
// num:numbers:solve-work-ceiling | 200000000 | Work | shared fence procedure limits | solve.rs:2567,2568,2569
// EpochWallFloorRational | 3/37 | dimensionless | enclosed-wall below-range refusal input | solve.rs:19–21,1629; packages/documents/src/design_constants.rs blob 560b56cdc9f0fd3d9b628bd4aa09f2f237244f26

use crate::evidence::legacy_input::{
    BaseAllocation, BaseEntry, BaseScore, CellIdentity, ContributingRange, FinalLedger, FrozenInputs, FrozenParameters,
    FrozenState, FrozenView, HeldCoefficient, LiteralDefinition, PublicReference, Role, SourceEmission, StandingSupport,
};
use crate::evidence::{
    preparation_procedure::FenceProfile,
    primitive::EnclosurePolicy,
    solve::{Equality, Precision, Primitive, Procedure},
};
use nrz_cas::{enclosure::RefinementPolicy, limits::Limits};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn epoch_wall_floor_rational() -> &'static str {
    "3/37"
}

fn edition() -> (String, String, u64) {
    ("numeric".into(), "constants".into(), 1)
}

fn held_score() -> BaseScore {
    BaseScore::Held {
        exact_part: "0".into(),
        terms: vec![HeldCoefficient {
            cell: CellIdentity {
                author: "seller".into(),
                family: "Opinion".into(),
                incidence: vec![(
                    Role::Binary,
                    PublicReference::Named {
                        namespace: "addr".into(),
                        name: "seller".into(),
                    },
                    PublicReference::Named {
                        namespace: "prof".into(),
                        name: "buyer".into(),
                    },
                )],
                singleton: None,
            },
            radicand: "1/2".into(),
            domain_factor: "1".into(),
        }],
    }
}

pub(super) fn procedure(state: &FrozenState) -> Procedure {
    let input = state.last_inputs.as_ref().unwrap();
    Procedure {
        edition: input.parameters.edition.clone(),
        boundary: input.parameters.boundary,
        name: "exact-rational".into(),
        backend: "unselected".into(),
        primitives: BTreeSet::from([
            Primitive::Rational,
            Primitive::Root,
            Primitive::Exponential,
            Primitive::Logarithm,
            Primitive::Power,
        ]),
        precision: Precision::BinaryBits(vec![32, 64]),
        equality: Equality::ExactRationalOnly,
        grid: vec!["1".into(), "1/2".into(), "0".into()],
        margin: "5/4".into(),
        maximum_work: 10,
        maximum_solve_work: 10,
        maximum_replay_work: 10,
        maximum_iterations: 20,
        endpoint_grid: "1/1000".into(),
        fence: None,
        enclosure: None,
    }
}

pub(super) fn proof_procedure(state: &FrozenState) -> Procedure {
    let mut p = procedure(state);
    let limits = Limits {
        work: 10_000_000,
        ..Limits::default()
    };
    p.backend = "nrz-cas".into();
    p.primitives.extend([
        Primitive::Sigmoid,
        Primitive::Tanh,
        Primitive::SmoothDerivative,
        Primitive::ClampGeneralized,
    ]);
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    p.grid = vec!["0".into()];
    p.maximum_work = limits.work;
    p.maximum_solve_work = limits.work;
    p.maximum_replay_work = limits.work;
    p.maximum_iterations = 2;
    p.endpoint_grid = "1/64".into();
    p.fence = Some(FenceProfile {
        bleed_squared: "bleed".into(),
        shape: vec!["one".into(), "rest".into(), "third".into(), "zero".into()],
        inverse_wall: false,
    });
    p.enclosure = Some(EnclosurePolicy {
        store: limits.clone(),
        operation: limits,
        refinement: RefinementPolicy {
            version: 1,
            precision: 4,
            grid_ceiling: 64,
            rounds: 1,
            reduction_ceiling: 4,
            term_ceiling: 64,
            checking_work: 0,
        },
    });
    p
}

pub(super) fn fence_procedure(state: &FrozenState) -> Procedure {
    let mut p = procedure(state);
    let limits = Limits {
        work: 200_000_000,
        arithmetic_steps: 5_000_000,
        output_bytes: 32 * 1024 * 1024,
        ..Limits::default()
    };
    p.backend = "nrz-cas".into();
    p.primitives.extend([
        Primitive::Sigmoid,
        Primitive::Tanh,
        Primitive::SmoothDerivative,
        Primitive::ClampGeneralized,
    ]);
    p.precision = Precision::AbsoluteWidthBits(vec![4, 8]);
    p.maximum_work = limits.work;
    p.maximum_solve_work = limits.work;
    p.maximum_replay_work = limits.work;
    p.enclosure = Some(EnclosurePolicy {
        store: limits.clone(),
        operation: limits,
        refinement: RefinementPolicy {
            version: 1,
            precision: 4,
            grid_ceiling: 96,
            rounds: 1,
            reduction_ceiling: 4,
            term_ceiling: 64,
            checking_work: 0,
        },
    });
    p.fence = Some(FenceProfile {
        bleed_squared: "bleed".into(),
        shape: vec!["one".into(), "rest".into(), "third".into(), "zero".into()],
        inverse_wall: false,
    });
    p
}

pub(super) fn conserved_policy(state: &FrozenState) -> Procedure {
    let mut p = fence_procedure(state);
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    p.grid = vec!["1/4".into(), "0".into()];
    p.endpoint_grid = "1/16".into();
    p.maximum_iterations = 2;
    let limits = p.enclosure.as_mut().unwrap();
    limits.refinement.precision = 4;
    limits.refinement.reduction_ceiling = 2;
    p
}

#[expect(
    clippy::too_many_lines,
    reason = "fixed source fixture cases keep every selected field visible"
)]
pub(super) fn case(name: &str) -> FrozenState {
    match name {
        "anchor-empty" => {
            let rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            let counts = BTreeMap::from([]);
            let sources = BTreeMap::from([]);
            let ranges = BTreeMap::from([]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "anchor-held" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into())
                .or_default()
                .insert("buyer".into(), BaseEntry { score: held_score() });
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "48".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "48".into(),
                        maximum: "98".into(),
                        width: "50".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "48".into(),
                        maximum: "48".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "anchor-opinion-100" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "1/2".into(),
                        emission: "1/4".into(),
                        retained: "3/4".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "98".into(),
                        width: "195/2".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "1/2".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "anchor-opinion-4" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "0".into(),
                        emission: "0".into(),
                        retained: "1".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "0".into(),
                        maximum: "0".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "anchor-plain" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 1), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "3".into(),
                        maximum: "3".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "anchor-settlement" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("3".into()),
                },
            );
            rows.entry("buyer".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("3".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 3), ("seller".into(), 3), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "94/3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "94/3".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "94/3".into(),
                        maximum: "94/3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "94/3".into(),
                        maximum: "94/3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 2,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 2,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "conserved" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("buyer".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("fourth".into()).or_default().insert(
                "fourth".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("fourth".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "fourth".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([
                ("buyer".into(), 2),
                ("fourth".into(), 2),
                ("seller".into(), 2),
                ("third".into(), 2),
            ]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "28".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "fourth".into(),
                    SourceEmission {
                        reduced_rate: "38".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "48".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "58".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "28".into(),
                        maximum: "58".into(),
                        width: "30".into(),
                    },
                ),
                (
                    "fourth".into(),
                    ContributingRange {
                        minimum: "28".into(),
                        maximum: "58".into(),
                        width: "30".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "28".into(),
                        maximum: "58".into(),
                        width: "30".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "28".into(),
                        maximum: "58".into(),
                        width: "30".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["third".into(), "third".into(), "third".into(), "zero".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1, 2, 3]),
                        ranges,
                    },
                },
            )
        }
        "depths-[\"one\", \"zero\"]" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1/2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "23".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "98".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "23".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into(), "zero".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "depths-[\"third\", \"rest\"]" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1/2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "23".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "98".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "23".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["third".into(), "rest".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1, 2]),
                        ranges,
                    },
                },
            )
        }
        "enclosed" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("buyer".into()).or_default().insert(
                "fourth".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("fifth".into()).or_default().insert(
                "fifth".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("fifth".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("fourth".into()).or_default().insert(
                "fourth".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("fourth".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "fifth".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([
                ("buyer".into(), 2),
                ("fifth".into(), 2),
                ("fourth".into(), 2),
                ("seller".into(), 2),
                ("third".into(), 2),
            ]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "3/4".into(),
                        emission: "3/8".into(),
                        retained: "5/8".into(),
                    },
                ),
                (
                    "fifth".into(),
                    SourceEmission {
                        reduced_rate: "1/2".into(),
                        emission: "1/4".into(),
                        retained: "3/4".into(),
                    },
                ),
                (
                    "fourth".into(),
                    SourceEmission {
                        reduced_rate: "5/4".into(),
                        emission: "5/8".into(),
                        retained: "3/8".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "3/2".into(),
                        emission: "3/4".into(),
                        retained: "1/4".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "1".into(),
                        emission: "1/2".into(),
                        retained: "1/2".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "3/2".into(),
                        width: "1".into(),
                    },
                ),
                (
                    "fifth".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "3/2".into(),
                        width: "1".into(),
                    },
                ),
                (
                    "fourth".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "3/2".into(),
                        width: "1".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "3/2".into(),
                        width: "1".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "1/2".into(),
                        maximum: "3/2".into(),
                        width: "1".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
                LiteralDefinition {
                    name: "half".into(),
                    value: "1/2".into(),
                },
                LiteralDefinition {
                    name: "quarter".into(),
                    value: "1/4".into(),
                },
                LiteralDefinition {
                    name: "eighth".into(),
                    value: "1/8".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["quarter".into(), "quarter".into(), "quarter".into(), "quarter".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1, 2, 3, 4]),
                        ranges,
                    },
                },
            )
        }
        "fence-1" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "23".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "98".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "23".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "fence-4" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1/2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "23".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "98".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "23".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "fence-9" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1/3".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "23".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "98".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "23".into(),
                        maximum: "23".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "proof-anchor" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("1".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 2)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "99".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "24".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "24".into(),
                        maximum: "99".into(),
                        width: "75".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "24".into(),
                        maximum: "24".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("1".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "proof-anchor-point" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "49".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "49".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "49".into(),
                        maximum: "49".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "49".into(),
                        maximum: "49".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("1".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "singleton-hull" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("fourth".into()).or_default().insert(
                "fourth".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([
                ("buyer".into(), 1),
                ("fourth".into(), 1),
                ("seller".into(), 1),
                ("third".into(), 1),
            ]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "1/3".into(),
                        emission: "1/6".into(),
                        retained: "5/6".into(),
                    },
                ),
                (
                    "fourth".into(),
                    SourceEmission {
                        reduced_rate: "1/3".into(),
                        emission: "1/6".into(),
                        retained: "5/6".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "1/3".into(),
                        emission: "1/6".into(),
                        retained: "5/6".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "1/3".into(),
                        emission: "1/6".into(),
                        retained: "5/6".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "1/3".into(),
                        maximum: "1/3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "fourth".into(),
                    ContributingRange {
                        minimum: "1/3".into(),
                        maximum: "1/3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "1/3".into(),
                        maximum: "1/3".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "1/3".into(),
                        maximum: "1/3".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["third".into(), "third".into(), "third".into(), "zero".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1, 2, 3]),
                        ranges,
                    },
                },
            )
        }
        "state" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 1), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "wall-binding-1/8" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 1), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "479/8".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "399/8".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "799/8".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "479/8".into(),
                        maximum: "479/8".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "399/8".into(),
                        maximum: "399/8".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "799/8".into(),
                        maximum: "799/8".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("1/8".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        "wall-binding-2" => {
            let mut rows: BTreeMap<String, BTreeMap<String, BaseEntry>> = BTreeMap::new();
            rows.entry("buyer".into()).or_default().insert(
                "buyer".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("seller".into()).or_default().insert(
                "seller".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            rows.entry("third".into()).or_default().insert(
                "third".into(),
                BaseEntry {
                    score: BaseScore::Exact("2".into()),
                },
            );
            let counts = BTreeMap::from([("buyer".into(), 1), ("seller".into(), 1), ("third".into(), 1)]);
            let sources = BTreeMap::from([
                (
                    "buyer".into(),
                    SourceEmission {
                        reduced_rate: "58".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    SourceEmission {
                        reduced_rate: "48".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    SourceEmission {
                        reduced_rate: "98".into(),
                        emission: "1".into(),
                        retained: "0".into(),
                    },
                ),
            ]);
            let ranges = BTreeMap::from([
                (
                    "buyer".into(),
                    ContributingRange {
                        minimum: "58".into(),
                        maximum: "58".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "seller".into(),
                    ContributingRange {
                        minimum: "48".into(),
                        maximum: "48".into(),
                        width: "0".into(),
                    },
                ),
                (
                    "third".into(),
                    ContributingRange {
                        minimum: "98".into(),
                        maximum: "98".into(),
                        width: "0".into(),
                    },
                ),
            ]);
            let constants = vec![
                LiteralDefinition {
                    name: "one".into(),
                    value: "1".into(),
                },
                LiteralDefinition {
                    name: "zero".into(),
                    value: "0".into(),
                },
                LiteralDefinition {
                    name: "negative".into(),
                    value: "-1/3".into(),
                },
                LiteralDefinition {
                    name: "third".into(),
                    value: "1/3".into(),
                },
                LiteralDefinition {
                    name: "rest".into(),
                    value: "2/3".into(),
                },
                LiteralDefinition {
                    name: "hops".into(),
                    value: "4".into(),
                },
                LiteralDefinition {
                    name: "bleed".into(),
                    value: "1/400".into(),
                },
            ];
            FrozenState::new(
                Some(FrozenInputs {
                    parameters: FrozenParameters {
                        boundary: 1,
                        edition: edition(),
                        hop_limit: "hops".into(),
                        depth_mass: vec!["one".into()],
                    },
                    constants,
                }),
                Some("2".into()),
                FrozenView {
                    ledger: FinalLedger { counts },
                    base: BaseAllocation {
                        boundary: 1,
                        edition: edition(),
                        rows,
                    },
                    support: StandingSupport {
                        sources,
                        by_depth: BTreeSet::from([1]),
                        ranges,
                    },
                },
            )
        }
        _ => panic!("unknown source fixture case: {name}"),
    }
}

pub(super) const NAMES: &[&str] = &[
    "anchor-empty",
    "anchor-held",
    "anchor-opinion-100",
    "anchor-opinion-4",
    "anchor-plain",
    "anchor-settlement",
    "conserved",
    "depths-[\"one\", \"zero\"]",
    "depths-[\"third\", \"rest\"]",
    "enclosed",
    "fence-1",
    "fence-4",
    "fence-9",
    "proof-anchor",
    "proof-anchor-point",
    "singleton-hull",
    "state",
    "wall-binding-1/8",
    "wall-binding-2",
];

pub(super) const CAPTURED: &str = r#"
CAP anchor-empty input.present=true
CAP anchor-empty wall.present=true
CAP anchor-empty parameters.boundary=1
CAP anchor-empty parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-empty parameters.hop_limit="hops"
CAP anchor-empty parameters.depth_mass=["one"]
CAP anchor-empty literal[0]=("one", "1")
CAP anchor-empty literal[1]=("zero", "0")
CAP anchor-empty literal[2]=("negative", "-1/3")
CAP anchor-empty literal[3]=("third", "1/3")
CAP anchor-empty literal[4]=("rest", "2/3")
CAP anchor-empty literal[5]=("hops", "4")
CAP anchor-empty literal[6]=("bleed", "1/400")
CAP anchor-empty wall="2"
CAP anchor-empty base.boundary=1
CAP anchor-empty base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-empty depth.keys=[1]
CAP anchor-held input.present=true
CAP anchor-held wall.present=true
CAP anchor-held parameters.boundary=1
CAP anchor-held parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-held parameters.hop_limit="hops"
CAP anchor-held parameters.depth_mass=["one"]
CAP anchor-held literal[0]=("one", "1")
CAP anchor-held literal[1]=("zero", "0")
CAP anchor-held literal[2]=("negative", "-1/3")
CAP anchor-held literal[3]=("third", "1/3")
CAP anchor-held literal[4]=("rest", "2/3")
CAP anchor-held literal[5]=("hops", "4")
CAP anchor-held literal[6]=("bleed", "1/400")
CAP anchor-held wall="2"
CAP anchor-held base.boundary=1
CAP anchor-held base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-held base["buyer"]["buyer"]=Exact("2")
CAP anchor-held base["seller"]["buyer"]=Held { exact_part: "0", terms: [HeldCoefficient { cell: CellIdentity { author: "seller", family: "Opinion", incidence: [(Binary, Named { namespace: "addr", name: "seller" }, Named { namespace: "prof", name: "buyer" })], singleton: None }, radicand: "1/2", domain_factor: "1" }] }
CAP anchor-held base["seller"]["seller"]=Exact("2")
CAP anchor-held base["third"]["third"]=Exact("2")
CAP anchor-held count["buyer"]=1
CAP anchor-held count["seller"]=2
CAP anchor-held count["third"]=1
CAP anchor-held source["buyer"]=("98", "1", "0")
CAP anchor-held source["seller"]=("48", "1", "0")
CAP anchor-held source["third"]=("98", "1", "0")
CAP anchor-held depth.keys=[1]
CAP anchor-held range["buyer"]=("48", "98", "50")
CAP anchor-held range["seller"]=("48", "48", "0")
CAP anchor-held range["third"]=("98", "98", "0")
CAP anchor-opinion-100 input.present=true
CAP anchor-opinion-100 wall.present=true
CAP anchor-opinion-100 parameters.boundary=1
CAP anchor-opinion-100 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-opinion-100 parameters.hop_limit="hops"
CAP anchor-opinion-100 parameters.depth_mass=["one"]
CAP anchor-opinion-100 literal[0]=("one", "1")
CAP anchor-opinion-100 literal[1]=("zero", "0")
CAP anchor-opinion-100 literal[2]=("negative", "-1/3")
CAP anchor-opinion-100 literal[3]=("third", "1/3")
CAP anchor-opinion-100 literal[4]=("rest", "2/3")
CAP anchor-opinion-100 literal[5]=("hops", "4")
CAP anchor-opinion-100 literal[6]=("bleed", "1/400")
CAP anchor-opinion-100 wall="2"
CAP anchor-opinion-100 base.boundary=1
CAP anchor-opinion-100 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-opinion-100 base["buyer"]["buyer"]=Exact("2")
CAP anchor-opinion-100 base["seller"]["buyer"]=Exact("1")
CAP anchor-opinion-100 base["seller"]["seller"]=Exact("2")
CAP anchor-opinion-100 base["third"]["third"]=Exact("2")
CAP anchor-opinion-100 count["buyer"]=1
CAP anchor-opinion-100 count["seller"]=2
CAP anchor-opinion-100 count["third"]=1
CAP anchor-opinion-100 source["buyer"]=("98", "1", "0")
CAP anchor-opinion-100 source["seller"]=("1/2", "1/4", "3/4")
CAP anchor-opinion-100 source["third"]=("3", "1", "0")
CAP anchor-opinion-100 depth.keys=[1]
CAP anchor-opinion-100 range["buyer"]=("1/2", "98", "195/2")
CAP anchor-opinion-100 range["seller"]=("1/2", "1/2", "0")
CAP anchor-opinion-100 range["third"]=("3", "3", "0")
CAP anchor-opinion-4 input.present=true
CAP anchor-opinion-4 wall.present=true
CAP anchor-opinion-4 parameters.boundary=1
CAP anchor-opinion-4 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-opinion-4 parameters.hop_limit="hops"
CAP anchor-opinion-4 parameters.depth_mass=["one"]
CAP anchor-opinion-4 literal[0]=("one", "1")
CAP anchor-opinion-4 literal[1]=("zero", "0")
CAP anchor-opinion-4 literal[2]=("negative", "-1/3")
CAP anchor-opinion-4 literal[3]=("third", "1/3")
CAP anchor-opinion-4 literal[4]=("rest", "2/3")
CAP anchor-opinion-4 literal[5]=("hops", "4")
CAP anchor-opinion-4 literal[6]=("bleed", "1/400")
CAP anchor-opinion-4 wall="2"
CAP anchor-opinion-4 base.boundary=1
CAP anchor-opinion-4 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-opinion-4 base["buyer"]["buyer"]=Exact("2")
CAP anchor-opinion-4 base["seller"]["buyer"]=Exact("1")
CAP anchor-opinion-4 base["seller"]["seller"]=Exact("2")
CAP anchor-opinion-4 base["third"]["third"]=Exact("2")
CAP anchor-opinion-4 count["buyer"]=1
CAP anchor-opinion-4 count["seller"]=2
CAP anchor-opinion-4 count["third"]=1
CAP anchor-opinion-4 source["buyer"]=("3", "1", "0")
CAP anchor-opinion-4 source["seller"]=("0", "0", "1")
CAP anchor-opinion-4 source["third"]=("3", "1", "0")
CAP anchor-opinion-4 depth.keys=[1]
CAP anchor-opinion-4 range["buyer"]=("3", "3", "0")
CAP anchor-opinion-4 range["seller"]=("0", "0", "0")
CAP anchor-opinion-4 range["third"]=("3", "3", "0")
CAP anchor-plain input.present=true
CAP anchor-plain wall.present=true
CAP anchor-plain parameters.boundary=1
CAP anchor-plain parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-plain parameters.hop_limit="hops"
CAP anchor-plain parameters.depth_mass=["one"]
CAP anchor-plain literal[0]=("one", "1")
CAP anchor-plain literal[1]=("zero", "0")
CAP anchor-plain literal[2]=("negative", "-1/3")
CAP anchor-plain literal[3]=("third", "1/3")
CAP anchor-plain literal[4]=("rest", "2/3")
CAP anchor-plain literal[5]=("hops", "4")
CAP anchor-plain literal[6]=("bleed", "1/400")
CAP anchor-plain wall="2"
CAP anchor-plain base.boundary=1
CAP anchor-plain base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-plain base["buyer"]["buyer"]=Exact("2")
CAP anchor-plain base["seller"]["seller"]=Exact("2")
CAP anchor-plain base["third"]["third"]=Exact("2")
CAP anchor-plain count["buyer"]=1
CAP anchor-plain count["seller"]=1
CAP anchor-plain count["third"]=1
CAP anchor-plain source["buyer"]=("3", "1", "0")
CAP anchor-plain source["seller"]=("3", "1", "0")
CAP anchor-plain source["third"]=("3", "1", "0")
CAP anchor-plain depth.keys=[1]
CAP anchor-plain range["buyer"]=("3", "3", "0")
CAP anchor-plain range["seller"]=("3", "3", "0")
CAP anchor-plain range["third"]=("3", "3", "0")
CAP anchor-settlement input.present=true
CAP anchor-settlement wall.present=true
CAP anchor-settlement parameters.boundary=2
CAP anchor-settlement parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-settlement parameters.hop_limit="hops"
CAP anchor-settlement parameters.depth_mass=["one"]
CAP anchor-settlement literal[0]=("one", "1")
CAP anchor-settlement literal[1]=("zero", "0")
CAP anchor-settlement literal[2]=("negative", "-1/3")
CAP anchor-settlement literal[3]=("third", "1/3")
CAP anchor-settlement literal[4]=("rest", "2/3")
CAP anchor-settlement literal[5]=("hops", "4")
CAP anchor-settlement literal[6]=("bleed", "1/400")
CAP anchor-settlement wall="2"
CAP anchor-settlement base.boundary=2
CAP anchor-settlement base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP anchor-settlement base["buyer"]["buyer"]=Exact("3")
CAP anchor-settlement base["buyer"]["seller"]=Exact("1")
CAP anchor-settlement base["seller"]["buyer"]=Exact("1")
CAP anchor-settlement base["seller"]["seller"]=Exact("3")
CAP anchor-settlement base["third"]["third"]=Exact("2")
CAP anchor-settlement count["buyer"]=3
CAP anchor-settlement count["seller"]=3
CAP anchor-settlement count["third"]=1
CAP anchor-settlement source["buyer"]=("94/3", "1", "0")
CAP anchor-settlement source["seller"]=("94/3", "1", "0")
CAP anchor-settlement source["third"]=("98", "1", "0")
CAP anchor-settlement depth.keys=[1]
CAP anchor-settlement range["buyer"]=("94/3", "94/3", "0")
CAP anchor-settlement range["seller"]=("94/3", "94/3", "0")
CAP anchor-settlement range["third"]=("98", "98", "0")
CAP conserved input.present=true
CAP conserved wall.present=true
CAP conserved parameters.boundary=1
CAP conserved parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP conserved parameters.hop_limit="hops"
CAP conserved parameters.depth_mass=["third", "third", "third", "zero"]
CAP conserved literal[0]=("one", "1")
CAP conserved literal[1]=("zero", "0")
CAP conserved literal[2]=("negative", "-1/3")
CAP conserved literal[3]=("third", "1/3")
CAP conserved literal[4]=("rest", "2/3")
CAP conserved literal[5]=("hops", "4")
CAP conserved literal[6]=("bleed", "1/400")
CAP conserved wall="2"
CAP conserved base.boundary=1
CAP conserved base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP conserved base["buyer"]["buyer"]=Exact("2")
CAP conserved base["buyer"]["third"]=Exact("1")
CAP conserved base["fourth"]["fourth"]=Exact("2")
CAP conserved base["fourth"]["seller"]=Exact("1")
CAP conserved base["seller"]["buyer"]=Exact("1")
CAP conserved base["seller"]["seller"]=Exact("2")
CAP conserved base["third"]["fourth"]=Exact("1")
CAP conserved base["third"]["third"]=Exact("2")
CAP conserved count["buyer"]=2
CAP conserved count["fourth"]=2
CAP conserved count["seller"]=2
CAP conserved count["third"]=2
CAP conserved source["buyer"]=("28", "1", "0")
CAP conserved source["fourth"]=("38", "1", "0")
CAP conserved source["seller"]=("48", "1", "0")
CAP conserved source["third"]=("58", "1", "0")
CAP conserved depth.keys=[1, 2, 3]
CAP conserved range["buyer"]=("28", "58", "30")
CAP conserved range["fourth"]=("28", "58", "30")
CAP conserved range["seller"]=("28", "58", "30")
CAP conserved range["third"]=("28", "58", "30")
CAP depths-["one", "zero"] input.present=true
CAP depths-["one", "zero"] wall.present=true
CAP depths-["one", "zero"] parameters.boundary=1
CAP depths-["one", "zero"] parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP depths-["one", "zero"] parameters.hop_limit="hops"
CAP depths-["one", "zero"] parameters.depth_mass=["one", "zero"]
CAP depths-["one", "zero"] literal[0]=("one", "1")
CAP depths-["one", "zero"] literal[1]=("zero", "0")
CAP depths-["one", "zero"] literal[2]=("negative", "-1/3")
CAP depths-["one", "zero"] literal[3]=("third", "1/3")
CAP depths-["one", "zero"] literal[4]=("rest", "2/3")
CAP depths-["one", "zero"] literal[5]=("hops", "4")
CAP depths-["one", "zero"] literal[6]=("bleed", "1/400")
CAP depths-["one", "zero"] wall="2"
CAP depths-["one", "zero"] base.boundary=1
CAP depths-["one", "zero"] base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP depths-["one", "zero"] base["buyer"]["buyer"]=Exact("2")
CAP depths-["one", "zero"] base["seller"]["buyer"]=Exact("1/2")
CAP depths-["one", "zero"] base["seller"]["seller"]=Exact("2")
CAP depths-["one", "zero"] base["third"]["third"]=Exact("2")
CAP depths-["one", "zero"] count["buyer"]=1
CAP depths-["one", "zero"] count["seller"]=2
CAP depths-["one", "zero"] count["third"]=1
CAP depths-["one", "zero"] source["buyer"]=("98", "1", "0")
CAP depths-["one", "zero"] source["seller"]=("23", "1", "0")
CAP depths-["one", "zero"] source["third"]=("98", "1", "0")
CAP depths-["one", "zero"] depth.keys=[1]
CAP depths-["one", "zero"] range["buyer"]=("23", "98", "75")
CAP depths-["one", "zero"] range["seller"]=("23", "23", "0")
CAP depths-["one", "zero"] range["third"]=("98", "98", "0")
CAP depths-["third", "rest"] input.present=true
CAP depths-["third", "rest"] wall.present=true
CAP depths-["third", "rest"] parameters.boundary=1
CAP depths-["third", "rest"] parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP depths-["third", "rest"] parameters.hop_limit="hops"
CAP depths-["third", "rest"] parameters.depth_mass=["third", "rest"]
CAP depths-["third", "rest"] literal[0]=("one", "1")
CAP depths-["third", "rest"] literal[1]=("zero", "0")
CAP depths-["third", "rest"] literal[2]=("negative", "-1/3")
CAP depths-["third", "rest"] literal[3]=("third", "1/3")
CAP depths-["third", "rest"] literal[4]=("rest", "2/3")
CAP depths-["third", "rest"] literal[5]=("hops", "4")
CAP depths-["third", "rest"] literal[6]=("bleed", "1/400")
CAP depths-["third", "rest"] wall="2"
CAP depths-["third", "rest"] base.boundary=1
CAP depths-["third", "rest"] base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP depths-["third", "rest"] base["buyer"]["buyer"]=Exact("2")
CAP depths-["third", "rest"] base["seller"]["buyer"]=Exact("1/2")
CAP depths-["third", "rest"] base["seller"]["seller"]=Exact("2")
CAP depths-["third", "rest"] base["third"]["third"]=Exact("2")
CAP depths-["third", "rest"] count["buyer"]=1
CAP depths-["third", "rest"] count["seller"]=2
CAP depths-["third", "rest"] count["third"]=1
CAP depths-["third", "rest"] source["buyer"]=("98", "1", "0")
CAP depths-["third", "rest"] source["seller"]=("23", "1", "0")
CAP depths-["third", "rest"] source["third"]=("98", "1", "0")
CAP depths-["third", "rest"] depth.keys=[1, 2]
CAP depths-["third", "rest"] range["buyer"]=("23", "98", "75")
CAP depths-["third", "rest"] range["seller"]=("23", "23", "0")
CAP depths-["third", "rest"] range["third"]=("98", "98", "0")
CAP enclosed input.present=true
CAP enclosed wall.present=true
CAP enclosed parameters.boundary=1
CAP enclosed parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP enclosed parameters.hop_limit="hops"
CAP enclosed parameters.depth_mass=["quarter", "quarter", "quarter", "quarter"]
CAP enclosed literal[0]=("one", "1")
CAP enclosed literal[1]=("zero", "0")
CAP enclosed literal[2]=("negative", "-1/3")
CAP enclosed literal[3]=("third", "1/3")
CAP enclosed literal[4]=("rest", "2/3")
CAP enclosed literal[5]=("hops", "4")
CAP enclosed literal[6]=("bleed", "1/400")
CAP enclosed literal[7]=("half", "1/2")
CAP enclosed literal[8]=("quarter", "1/4")
CAP enclosed literal[9]=("eighth", "1/8")
CAP enclosed wall="2"
CAP enclosed base.boundary=1
CAP enclosed base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP enclosed base["buyer"]["buyer"]=Exact("2")
CAP enclosed base["buyer"]["fourth"]=Exact("1")
CAP enclosed base["fifth"]["fifth"]=Exact("2")
CAP enclosed base["fifth"]["seller"]=Exact("1")
CAP enclosed base["fourth"]["fourth"]=Exact("2")
CAP enclosed base["fourth"]["third"]=Exact("1")
CAP enclosed base["seller"]["buyer"]=Exact("1")
CAP enclosed base["seller"]["seller"]=Exact("2")
CAP enclosed base["third"]["fifth"]=Exact("1")
CAP enclosed base["third"]["third"]=Exact("2")
CAP enclosed count["buyer"]=2
CAP enclosed count["fifth"]=2
CAP enclosed count["fourth"]=2
CAP enclosed count["seller"]=2
CAP enclosed count["third"]=2
CAP enclosed source["buyer"]=("3/4", "3/8", "5/8")
CAP enclosed source["fifth"]=("1/2", "1/4", "3/4")
CAP enclosed source["fourth"]=("5/4", "5/8", "3/8")
CAP enclosed source["seller"]=("3/2", "3/4", "1/4")
CAP enclosed source["third"]=("1", "1/2", "1/2")
CAP enclosed depth.keys=[1, 2, 3, 4]
CAP enclosed range["buyer"]=("1/2", "3/2", "1")
CAP enclosed range["fifth"]=("1/2", "3/2", "1")
CAP enclosed range["fourth"]=("1/2", "3/2", "1")
CAP enclosed range["seller"]=("1/2", "3/2", "1")
CAP enclosed range["third"]=("1/2", "3/2", "1")
CAP fence-1 input.present=true
CAP fence-1 wall.present=true
CAP fence-1 parameters.boundary=1
CAP fence-1 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-1 parameters.hop_limit="hops"
CAP fence-1 parameters.depth_mass=["one"]
CAP fence-1 literal[0]=("one", "1")
CAP fence-1 literal[1]=("zero", "0")
CAP fence-1 literal[2]=("negative", "-1/3")
CAP fence-1 literal[3]=("third", "1/3")
CAP fence-1 literal[4]=("rest", "2/3")
CAP fence-1 literal[5]=("hops", "4")
CAP fence-1 literal[6]=("bleed", "1/400")
CAP fence-1 wall="2"
CAP fence-1 base.boundary=1
CAP fence-1 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-1 base["buyer"]["buyer"]=Exact("2")
CAP fence-1 base["seller"]["buyer"]=Exact("1")
CAP fence-1 base["seller"]["seller"]=Exact("2")
CAP fence-1 base["third"]["third"]=Exact("2")
CAP fence-1 count["buyer"]=1
CAP fence-1 count["seller"]=2
CAP fence-1 count["third"]=1
CAP fence-1 source["buyer"]=("98", "1", "0")
CAP fence-1 source["seller"]=("23", "1", "0")
CAP fence-1 source["third"]=("98", "1", "0")
CAP fence-1 depth.keys=[1]
CAP fence-1 range["buyer"]=("23", "98", "75")
CAP fence-1 range["seller"]=("23", "23", "0")
CAP fence-1 range["third"]=("98", "98", "0")
CAP fence-4 input.present=true
CAP fence-4 wall.present=true
CAP fence-4 parameters.boundary=1
CAP fence-4 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-4 parameters.hop_limit="hops"
CAP fence-4 parameters.depth_mass=["one"]
CAP fence-4 literal[0]=("one", "1")
CAP fence-4 literal[1]=("zero", "0")
CAP fence-4 literal[2]=("negative", "-1/3")
CAP fence-4 literal[3]=("third", "1/3")
CAP fence-4 literal[4]=("rest", "2/3")
CAP fence-4 literal[5]=("hops", "4")
CAP fence-4 literal[6]=("bleed", "1/400")
CAP fence-4 wall="2"
CAP fence-4 base.boundary=1
CAP fence-4 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-4 base["buyer"]["buyer"]=Exact("2")
CAP fence-4 base["seller"]["buyer"]=Exact("1/2")
CAP fence-4 base["seller"]["seller"]=Exact("2")
CAP fence-4 base["third"]["third"]=Exact("2")
CAP fence-4 count["buyer"]=1
CAP fence-4 count["seller"]=2
CAP fence-4 count["third"]=1
CAP fence-4 source["buyer"]=("98", "1", "0")
CAP fence-4 source["seller"]=("23", "1", "0")
CAP fence-4 source["third"]=("98", "1", "0")
CAP fence-4 depth.keys=[1]
CAP fence-4 range["buyer"]=("23", "98", "75")
CAP fence-4 range["seller"]=("23", "23", "0")
CAP fence-4 range["third"]=("98", "98", "0")
CAP fence-9 input.present=true
CAP fence-9 wall.present=true
CAP fence-9 parameters.boundary=1
CAP fence-9 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-9 parameters.hop_limit="hops"
CAP fence-9 parameters.depth_mass=["one"]
CAP fence-9 literal[0]=("one", "1")
CAP fence-9 literal[1]=("zero", "0")
CAP fence-9 literal[2]=("negative", "-1/3")
CAP fence-9 literal[3]=("third", "1/3")
CAP fence-9 literal[4]=("rest", "2/3")
CAP fence-9 literal[5]=("hops", "4")
CAP fence-9 literal[6]=("bleed", "1/400")
CAP fence-9 wall="2"
CAP fence-9 base.boundary=1
CAP fence-9 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP fence-9 base["buyer"]["buyer"]=Exact("2")
CAP fence-9 base["seller"]["buyer"]=Exact("1/3")
CAP fence-9 base["seller"]["seller"]=Exact("2")
CAP fence-9 base["third"]["third"]=Exact("2")
CAP fence-9 count["buyer"]=1
CAP fence-9 count["seller"]=2
CAP fence-9 count["third"]=1
CAP fence-9 source["buyer"]=("98", "1", "0")
CAP fence-9 source["seller"]=("23", "1", "0")
CAP fence-9 source["third"]=("98", "1", "0")
CAP fence-9 depth.keys=[1]
CAP fence-9 range["buyer"]=("23", "98", "75")
CAP fence-9 range["seller"]=("23", "23", "0")
CAP fence-9 range["third"]=("98", "98", "0")
CAP proof-anchor input.present=true
CAP proof-anchor wall.present=true
CAP proof-anchor parameters.boundary=1
CAP proof-anchor parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP proof-anchor parameters.hop_limit="hops"
CAP proof-anchor parameters.depth_mass=["one"]
CAP proof-anchor literal[0]=("one", "1")
CAP proof-anchor literal[1]=("zero", "0")
CAP proof-anchor literal[2]=("negative", "-1/3")
CAP proof-anchor literal[3]=("third", "1/3")
CAP proof-anchor literal[4]=("rest", "2/3")
CAP proof-anchor literal[5]=("hops", "4")
CAP proof-anchor literal[6]=("bleed", "1/400")
CAP proof-anchor wall="1"
CAP proof-anchor base.boundary=1
CAP proof-anchor base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP proof-anchor base["buyer"]["buyer"]=Exact("2")
CAP proof-anchor base["seller"]["buyer"]=Exact("1")
CAP proof-anchor base["seller"]["seller"]=Exact("2")
CAP proof-anchor count["buyer"]=1
CAP proof-anchor count["seller"]=2
CAP proof-anchor source["buyer"]=("99", "1", "0")
CAP proof-anchor source["seller"]=("24", "1", "0")
CAP proof-anchor depth.keys=[1]
CAP proof-anchor range["buyer"]=("24", "99", "75")
CAP proof-anchor range["seller"]=("24", "24", "0")
CAP proof-anchor-point input.present=true
CAP proof-anchor-point wall.present=true
CAP proof-anchor-point parameters.boundary=1
CAP proof-anchor-point parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP proof-anchor-point parameters.hop_limit="hops"
CAP proof-anchor-point parameters.depth_mass=["one"]
CAP proof-anchor-point literal[0]=("one", "1")
CAP proof-anchor-point literal[1]=("zero", "0")
CAP proof-anchor-point literal[2]=("negative", "-1/3")
CAP proof-anchor-point literal[3]=("third", "1/3")
CAP proof-anchor-point literal[4]=("rest", "2/3")
CAP proof-anchor-point literal[5]=("hops", "4")
CAP proof-anchor-point literal[6]=("bleed", "1/400")
CAP proof-anchor-point wall="1"
CAP proof-anchor-point base.boundary=1
CAP proof-anchor-point base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP proof-anchor-point base["buyer"]["buyer"]=Exact("2")
CAP proof-anchor-point base["seller"]["seller"]=Exact("2")
CAP proof-anchor-point count["buyer"]=1
CAP proof-anchor-point count["seller"]=1
CAP proof-anchor-point source["buyer"]=("49", "1", "0")
CAP proof-anchor-point source["seller"]=("49", "1", "0")
CAP proof-anchor-point depth.keys=[1]
CAP proof-anchor-point range["buyer"]=("49", "49", "0")
CAP proof-anchor-point range["seller"]=("49", "49", "0")
CAP singleton-hull input.present=true
CAP singleton-hull wall.present=true
CAP singleton-hull parameters.boundary=1
CAP singleton-hull parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP singleton-hull parameters.hop_limit="hops"
CAP singleton-hull parameters.depth_mass=["third", "third", "third", "zero"]
CAP singleton-hull literal[0]=("one", "1")
CAP singleton-hull literal[1]=("zero", "0")
CAP singleton-hull literal[2]=("negative", "-1/3")
CAP singleton-hull literal[3]=("third", "1/3")
CAP singleton-hull literal[4]=("rest", "2/3")
CAP singleton-hull literal[5]=("hops", "4")
CAP singleton-hull literal[6]=("bleed", "1/400")
CAP singleton-hull wall="2"
CAP singleton-hull base.boundary=1
CAP singleton-hull base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP singleton-hull base["buyer"]["buyer"]=Exact("2")
CAP singleton-hull base["fourth"]["fourth"]=Exact("2")
CAP singleton-hull base["seller"]["seller"]=Exact("2")
CAP singleton-hull base["third"]["third"]=Exact("2")
CAP singleton-hull count["buyer"]=1
CAP singleton-hull count["fourth"]=1
CAP singleton-hull count["seller"]=1
CAP singleton-hull count["third"]=1
CAP singleton-hull source["buyer"]=("1/3", "1/6", "5/6")
CAP singleton-hull source["fourth"]=("1/3", "1/6", "5/6")
CAP singleton-hull source["seller"]=("1/3", "1/6", "5/6")
CAP singleton-hull source["third"]=("1/3", "1/6", "5/6")
CAP singleton-hull depth.keys=[1, 2, 3]
CAP singleton-hull range["buyer"]=("1/3", "1/3", "0")
CAP singleton-hull range["fourth"]=("1/3", "1/3", "0")
CAP singleton-hull range["seller"]=("1/3", "1/3", "0")
CAP singleton-hull range["third"]=("1/3", "1/3", "0")
CAP state input.present=true
CAP state wall.present=true
CAP state parameters.boundary=1
CAP state parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP state parameters.hop_limit="hops"
CAP state parameters.depth_mass=["one"]
CAP state literal[0]=("one", "1")
CAP state literal[1]=("zero", "0")
CAP state literal[2]=("negative", "-1/3")
CAP state literal[3]=("third", "1/3")
CAP state literal[4]=("rest", "2/3")
CAP state literal[5]=("hops", "4")
CAP state literal[6]=("bleed", "1/400")
CAP state wall="2"
CAP state base.boundary=1
CAP state base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP state base["buyer"]["buyer"]=Exact("2")
CAP state base["seller"]["seller"]=Exact("2")
CAP state base["third"]["third"]=Exact("2")
CAP state count["buyer"]=1
CAP state count["seller"]=1
CAP state count["third"]=1
CAP state source["buyer"]=("98", "1", "0")
CAP state source["seller"]=("98", "1", "0")
CAP state source["third"]=("98", "1", "0")
CAP state depth.keys=[1]
CAP state range["buyer"]=("98", "98", "0")
CAP state range["seller"]=("98", "98", "0")
CAP state range["third"]=("98", "98", "0")
CAP wall-binding-1/8 input.present=true
CAP wall-binding-1/8 wall.present=true
CAP wall-binding-1/8 parameters.boundary=1
CAP wall-binding-1/8 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP wall-binding-1/8 parameters.hop_limit="hops"
CAP wall-binding-1/8 parameters.depth_mass=["one"]
CAP wall-binding-1/8 literal[0]=("one", "1")
CAP wall-binding-1/8 literal[1]=("zero", "0")
CAP wall-binding-1/8 literal[2]=("negative", "-1/3")
CAP wall-binding-1/8 literal[3]=("third", "1/3")
CAP wall-binding-1/8 literal[4]=("rest", "2/3")
CAP wall-binding-1/8 literal[5]=("hops", "4")
CAP wall-binding-1/8 literal[6]=("bleed", "1/400")
CAP wall-binding-1/8 wall="1/8"
CAP wall-binding-1/8 base.boundary=1
CAP wall-binding-1/8 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP wall-binding-1/8 base["buyer"]["buyer"]=Exact("2")
CAP wall-binding-1/8 base["seller"]["seller"]=Exact("2")
CAP wall-binding-1/8 base["third"]["third"]=Exact("2")
CAP wall-binding-1/8 count["buyer"]=1
CAP wall-binding-1/8 count["seller"]=1
CAP wall-binding-1/8 count["third"]=1
CAP wall-binding-1/8 source["buyer"]=("479/8", "1", "0")
CAP wall-binding-1/8 source["seller"]=("399/8", "1", "0")
CAP wall-binding-1/8 source["third"]=("799/8", "1", "0")
CAP wall-binding-1/8 depth.keys=[1]
CAP wall-binding-1/8 range["buyer"]=("479/8", "479/8", "0")
CAP wall-binding-1/8 range["seller"]=("399/8", "399/8", "0")
CAP wall-binding-1/8 range["third"]=("799/8", "799/8", "0")
CAP wall-binding-2 input.present=true
CAP wall-binding-2 wall.present=true
CAP wall-binding-2 parameters.boundary=1
CAP wall-binding-2 parameters.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP wall-binding-2 parameters.hop_limit="hops"
CAP wall-binding-2 parameters.depth_mass=["one"]
CAP wall-binding-2 literal[0]=("one", "1")
CAP wall-binding-2 literal[1]=("zero", "0")
CAP wall-binding-2 literal[2]=("negative", "-1/3")
CAP wall-binding-2 literal[3]=("third", "1/3")
CAP wall-binding-2 literal[4]=("rest", "2/3")
CAP wall-binding-2 literal[5]=("hops", "4")
CAP wall-binding-2 literal[6]=("bleed", "1/400")
CAP wall-binding-2 wall="2"
CAP wall-binding-2 base.boundary=1
CAP wall-binding-2 base.edition=DeclarationId { namespace: "numeric", name: "constants", edition: 1 }
CAP wall-binding-2 base["buyer"]["buyer"]=Exact("2")
CAP wall-binding-2 base["seller"]["seller"]=Exact("2")
CAP wall-binding-2 base["third"]["third"]=Exact("2")
CAP wall-binding-2 count["buyer"]=1
CAP wall-binding-2 count["seller"]=1
CAP wall-binding-2 count["third"]=1
CAP wall-binding-2 source["buyer"]=("58", "1", "0")
CAP wall-binding-2 source["seller"]=("48", "1", "0")
CAP wall-binding-2 source["third"]=("98", "1", "0")
CAP wall-binding-2 depth.keys=[1]
CAP wall-binding-2 range["buyer"]=("58", "58", "0")
CAP wall-binding-2 range["seller"]=("48", "48", "0")
CAP wall-binding-2 range["third"]=("98", "98", "0")
"#;
