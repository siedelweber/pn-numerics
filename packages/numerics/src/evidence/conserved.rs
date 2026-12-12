//! Private ordered evidence for the frozen numerical map and residual.
//! (´tab:pnlegacy:source´) (´tab:pnlegacy:functions´)
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/records/src/conserved.rs`, blob `e6b0de654cdd951fdd21169f0d15c3e95c3e42b8`; selected map, solve and round records, with existing verification carriers re-exported.

pub(crate) use super::verification::{
    BoxMapRecord, LocalDeclaration, LocalRecord, LocalVerdict, TwoMapRecord, VerificationEdge, VerificationInput,
    VerificationSource,
};
use super::{primitive::PrimitiveRecord, solve::Bounds};
use std::collections::BTreeMap;

/// A map's original point, ordered scalar premises and exact endpoint composition.
/// Work is the producer's consumption; replay measures its own independent consumption.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRecord {
    pub edition: super::preparation_procedure::DeclarationId,
    pub boundary: u64,
    pub point: BTreeMap<String, String>,
    pub rung: String,
    pub precision: u32,
    pub wall_enclosure: Option<super::primitive::Range>,
    pub primitives: Vec<PrimitiveRecord>,
    pub image: BTreeMap<String, Bounds>,
    pub transport_input: super::transport::TransportInput<nrz_cas::enclosure::Interval>,
    pub transport: super::transport::TransportOutput<nrz_cas::enclosure::Interval>,
    pub work: u64,
    pub composition_work: u64,
}

/// The rational proposal prefix and final certified map remain separately accounted.
/// These carriers make no formation or publication claim; numerical consistency is checked separately.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SolveRecord {
    pub fence: super::solve::Evidence,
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
