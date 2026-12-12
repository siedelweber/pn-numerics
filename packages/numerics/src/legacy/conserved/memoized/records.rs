//! (´tab:pnversion:source´)
//! Source `e0e2bf3b2863b00433072efc50bd63816a68048f`, `packages/epoch/src/conserved/memoized/records.rs`, blob `766ec8080b8e876016d228dd8fd8e3b19c08744a`.
//! Ordered evidence for the frozen conserved map and its projected residual.
//! (´[PEERNETWORK-alg:design:residual]´)

use crate::evidence::{primitive::PrimitiveRecord, solve::Bounds};
use std::collections::BTreeMap;

/// A map's original point, ordered scalar premises and outward dyadic composition.
/// Work is the producer's consumption; replay measures its own independent consumption.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRecord {
    pub edition: crate::evidence::preparation_procedure::DeclarationId,
    pub boundary: u64,
    pub point: BTreeMap<String, String>,
    pub rung: String,
    pub precision: u32,
    pub wall_enclosure: Option<crate::evidence::primitive::Range>,
    pub primitives: Vec<PrimitiveRecord>,
    pub bounded: Vec<ScalarRecord>,
    pub memo: MemoStats,
    pub image: BTreeMap<String, Bounds>,
    pub transport: crate::preparation::transport::applied::Output,
    pub work: u64,
    pub composition_work: u64,
}

/// The rational proposal prefix and final certified map remain separately accounted.
/// These carriers grant no authority until the frozen-package checker accepts them.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SolveRecord {
    pub fence: crate::evidence::solve::Evidence,
    pub rounds: Vec<ResidualRound>,
    pub work: u64,
    /// Actual cumulative Work charged to the mandatory solve replay budget.
    /// Fence validation retains its separate operation limits.
    pub replay_work: u64,
}

/// One declared precision's complete proposal prefix and residual construction.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidualRound {
    pub proposals: Vec<MapRecord>,
    pub certified: MapRecord,
    pub residual: String,
    pub contraction: String,
    pub radius: String,
    pub standing: BTreeMap<String, Bounds>,
    pub candidate_work: u64,
    pub work: u64,
}

/// Original operands and the bounded plan's measured result, before any exact fallback.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalarRecord {
    pub input: ScalarInput,
    pub result: Result<nrz_cas::enclosure::Interval, crate::preparation::activation::bounded::Refusal>,
    pub work: u64,
}
/// Activation and hop-power requests retain different original input theories.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScalarInput {
    Activation(crate::preparation::activation::Request),
    Power {
        base: crate::evidence::primitive::Range,
        exponent: String,
    },
}

/// Exact request lookups in this pass, independently reproduced by replay.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoStats {
    pub hits: u64,
    pub previous_hits: u64,
    pub misses: u64,
    pub retained: usize,
}
