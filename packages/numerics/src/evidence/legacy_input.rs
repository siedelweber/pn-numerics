//! Supplied frozen numerical operands; construction does not attest formation or publication.
//! (´def:pnlegacy:input´) (´dec:pnlegacy:provenance-carriers´) (´tab:pnlegacy:source´)
//! Source revision: `1f79788f82acef7754cd392f3a639f4555567ea5`.
//! Source `packages/epoch/src/base.rs`: `5353d9c5fa0053ff5e339d6cc64e602d18c9573e` (score and held terms).
//! Source `packages/epoch/src/cells.rs`: `3101b8dae685f019df619db151fbf640fc1d2118` (cell identity).
//! Source `packages/records/src/lib.rs`: `3b5d2fe4af09eda38da77abf0e14e94339e39f41` (act and reference leaves).
//! Source `packages/epoch/src/support.rs`: `e0ca7c424cc1ad41d614c3f71eed226d875e03bb` (sources, depth keys and ranges).
//! Source `packages/epoch/src/ledger.rs`: `f2dd878b0d98057161908a532e5cfa2117a3d0c0` (count payloads).
//! Source `packages/epoch/src/compiler.rs`: `6fa571922c9ab9df773271570c75dc20599aa738` (selected frozen view).
//! Source `packages/epoch/src/lib.rs`: `a982f5add4e184f07875aa7bbf48c82771cab789` (last inputs and literal names).

use super::preparation_procedure::DeclarationId;
use std::collections::{BTreeMap, BTreeSet};

/// Authored identity before finalization or host ordering; retained as an opaque cause key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ActId {
    pub(crate) author: String,
    pub(crate) sequence: u64,
    pub(crate) family: String,
}

/// The declared role in one complete act projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Binary,
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    A,
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    T,
}

/// An edge cause is exactly its parent act and declared role.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct EdgeId {
    pub(crate) act: ActId,
    pub(crate) role: Role,
}

/// Exact structural reference; resolving it remains with the consumer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PublicReference {
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Act(ActId),
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Edge(EdgeId),
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Named { namespace: String, name: String },
    // Justified: Frozen cause variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Minted(ActId),
}

/// Full semantic incidence; no act cause is replaced by an edge key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct CellIdentity {
    pub(crate) author: String,
    pub(crate) family: String,
    pub(crate) incidence: Vec<(Role, PublicReference, PublicReference)>,
    pub(crate) singleton: Option<ActId>,
}

/// A positive irrational term retained without an approximate base entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldCoefficient {
    pub(crate) cell: CellIdentity,
    pub(crate) radicand: String,
    pub(crate) domain_factor: String,
}

/// Exact magnitude or an explicitly incomplete magnitude with its ordered causes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BaseScore {
    // Justified: Frozen score variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Exact(String),
    // Justified: Frozen score variants await the consumer projection; remove when construction arrives.
    #[allow(dead_code)]
    Held {
        exact_part: String,
        terms: Vec<HeldCoefficient>,
    },
}

/// One sparse entry; the unread source cells set is excluded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BaseEntry {
    pub(crate) score: BaseScore,
}

/// Sparse unnormalized rows on the original address spelling and edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BaseAllocation {
    pub(crate) boundary: u64,
    pub(crate) edition: DeclarationId,
    pub(crate) rows: BTreeMap<String, BTreeMap<String, BaseEntry>>,
}

/// One source's reduced rate, emission and self retention fractions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceEmission {
    pub(crate) reduced_rate: String,
    pub(crate) emission: String,
    pub(crate) retained: String,
}

/// Exact extrema of source rates reaching a target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContributingRange {
    pub(crate) minimum: String,
    pub(crate) maximum: String,
    pub(crate) width: String,
}

/// Only the support fields read by the selected numerical calculation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StandingSupport {
    pub(crate) sources: BTreeMap<String, SourceEmission>,
    pub(crate) by_depth: BTreeSet<usize>,
    pub(crate) ranges: BTreeMap<String, ContributingRange>,
}

/// Exact action counts keyed by the original address spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FinalLedger {
    pub(crate) counts: BTreeMap<String, u64>,
}

/// The named parameter fields read by the selected numerical operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FrozenParameters {
    pub(crate) boundary: u64,
    pub(crate) edition: DeclarationId,
    pub(crate) hop_limit: String,
    pub(crate) depth_mass: Vec<String>,
}

/// One ordered literal definition, retaining duplicate names and exact spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteralDefinition {
    pub(crate) name: String,
    pub(crate) value: String,
}

/// Last supplied numerical inputs, including the original literal order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FrozenInputs {
    pub(crate) parameters: FrozenParameters,
    pub(crate) constants: Vec<LiteralDefinition>,
}

impl FrozenInputs {
    pub(crate) fn parameters(&self) -> &FrozenParameters {
        &self.parameters
    }

    pub(crate) fn constants(&self) -> &[LiteralDefinition] {
        &self.constants
    }
}

/// The selected immutable compiler view, without formation outputs no operation reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FrozenView {
    pub(crate) ledger: FinalLedger,
    pub(crate) base: BaseAllocation,
    pub(crate) support: StandingSupport,
}

/// A supplied projection of one frozen consumer state; numerical code does not admit it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FrozenState {
    pub(crate) last_inputs: Option<FrozenInputs>,
    pub(crate) last_wall: Option<String>,
    pub(crate) view: FrozenView,
}

impl FrozenState {
    // Justified: The frozen constructor awaits the consumer-owned projection; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn new(last_inputs: Option<FrozenInputs>, last_wall: Option<String>, view: FrozenView) -> Self {
        Self {
            last_inputs,
            last_wall,
            view,
        }
    }

    pub(crate) fn view(&self) -> &FrozenView {
        &self.view
    }
}
