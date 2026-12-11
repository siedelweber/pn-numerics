//! Private projection of the six numerical procedure settings.
//! (´def:pnextract:procedure´) (´tab:pnextract:source´)

use super::primitive::EnclosurePolicy;
use std::collections::BTreeSet;

/// Required operations are declarations, never evidence of backend support.
/// (´def:pnextract:procedure´)
// Justified: The retained primitive declarations await the later complete procedures.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Primitive {
    Rational,
    Root,
    Exponential,
    Logarithm,
    Power,
    Sigmoid,
    Tanh,
    SmoothDerivative,
    ClampGeneralized,
    Matrix,
    Krawczyk,
    InverseGain,
}

/// Precision requests do not select or install a backend.
/// (´def:pnextract:procedure´)
// Justified: Held precision variants remain declared before the complete procedures reach the facade.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Precision {
    ExactRational,
    BinaryBits(Vec<u32>),
    AbsoluteWidthBits(Vec<u32>),
}

/// The selected numerical operands and ceilings, without consumer binding fields.
/// (´def:pnextract:procedure´)
// Justified: The private projected procedure awaits its later facade caller.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Procedure {
    pub(crate) backend: String,
    pub(crate) primitives: BTreeSet<Primitive>,
    pub(crate) precision: Precision,
    pub(crate) maximum_work: u64,
    pub(crate) maximum_iterations: u64,
    pub(crate) enclosure: Option<EnclosurePolicy>,
}
