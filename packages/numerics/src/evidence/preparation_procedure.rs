//! Private complete preparation procedure and its numerical-core projection.
//! (´def:pnprep:procedure´) (´tab:pnprep:carriers´)

pub(crate) use super::procedure::{Precision, Primitive};
use super::{
    primitive::EnclosurePolicy,
    procedure::{self},
};
use std::collections::BTreeSet;

/// Owned (namespace, name, edition) identity with fieldwise equality and source ordering.
/// (´def:pnprep:procedure´)
pub(crate) type DeclarationId = (String, String, u64);

/// Source equality declaration without an implicit default.
/// (´def:pnprep:procedure´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Equality {
    // Justified: This retained private item awaits its admitted caller; remove when that caller reaches this item.
    #[allow(dead_code)]
    ExactRationalOnly,
}

/// Public names retained as supplied values, without resolving constants.
/// (´def:pnprep:procedure´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FenceProfile {
    pub(crate) bleed_squared: String,
    pub(crate) shape: Vec<String>,
    pub(crate) inverse_wall: bool,
}

/// Complete source procedure payload for preparation and replay equality.
/// (´def:pnprep:procedure´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Procedure {
    pub(crate) edition: DeclarationId,
    pub(crate) boundary: u64,
    pub(crate) name: String,
    pub(crate) backend: String,
    pub(crate) primitives: BTreeSet<Primitive>,
    pub(crate) precision: Precision,
    pub(crate) equality: Equality,
    pub(crate) grid: Vec<String>,
    pub(crate) margin: String,
    pub(crate) maximum_work: u64,
    pub(crate) maximum_solve_work: u64,
    pub(crate) maximum_replay_work: u64,
    pub(crate) maximum_iterations: u64,
    pub(crate) endpoint_grid: String,
    pub(crate) enclosure: Option<EnclosurePolicy>,
    pub(crate) fence: Option<FenceProfile>,
}

impl Procedure {
    /// Project exactly the six fields selected by the existing scalar backend.
    /// (´def:pnprep:procedure´)
    pub(crate) fn core(&self) -> procedure::Procedure {
        procedure::Procedure {
            backend: self.backend.clone(),
            primitives: self.primitives.clone(),
            precision: self.precision.clone(),
            maximum_work: self.maximum_work,
            maximum_iterations: self.maximum_iterations,
            enclosure: self.enclosure.clone(),
        }
    }
}
