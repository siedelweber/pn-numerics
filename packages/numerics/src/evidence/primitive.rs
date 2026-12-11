//! Internal numerical requests and typed upstream evidence, without publication bytes.
//! (´def:pnextract:carriers´) (´tab:pnextract:source´)

use nrz_cas::{
    enclosure::{EnclosureCertificate, RefinementPolicy},
    limits::Limits,
};

/// A public procedure supplies every effective limit; the adapter selects no defaults.
/// (´def:pnextract:carriers´)
// Justified: The private policy carrier awaits the later facade conversion.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EnclosurePolicy {
    pub(crate) store: Limits,
    pub(crate) operation: Limits,
    pub(crate) refinement: RefinementPolicy,
}

/// Original ordered expression nodes; references must point strictly backwards.
/// (´def:pnextract:carriers´)
// Justified: The retained private node inventory includes forms not constructed by the first controls.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Node {
    Rational(String),
    Coordinate(usize),
    Negate(usize),
    Add(usize, usize),
    Subtract(usize, usize),
    Multiply(usize, usize),
    Divide(usize, usize),
    SquareRoot(usize),
    Logarithm(usize),
    Exponential(usize),
    Sigmoid(usize),
    Tanh(usize),
    PositivePower(usize, String),
    Derivative(usize, usize),
    Clamp(usize, usize),
    GeneralizedDerivative(usize, usize),
}

/// An exact question about the original target, not a rounded display.
/// (´def:pnextract:carriers´)
// Justified: The retained goal variants await the later facade conversion.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Goal {
    Width,
    AtMost(String),
    LessThan(String),
    Equal(String),
}

/// A signed rational box bound; standing hull nonnegativity is a separate contract.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Range {
    pub(crate) lower: String,
    pub(crate) upper: String,
}

/// Empty-assumption real context, ordered coordinates and original expression.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Query {
    pub(crate) coordinates: Vec<Range>,
    pub(crate) nodes: Vec<Node>,
    pub(crate) target: usize,
    pub(crate) goal: Goal,
}

/// Names and semantic versions travel with evidence; names grant no checker authority.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Schema {
    pub(crate) name: String,
    pub(crate) version: u32,
}

/// Supplied, untrusted evidence in nrz's own typed format; no new digest or wire format.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Attachment {
    pub(crate) schemas: Vec<Schema>,
    pub(crate) certificate: EnclosureCertificate,
}

/// Checked stopping reasons are kept apart from mathematical verdicts.
/// (´def:pnextract:carriers´)
// Justified: The retained outcome variants await the later facade conversion.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Pass,
    Fail,
    Bound,
    Indecisive(nrz_cas::enclosure::UndecidedReason),
    Exhausted,
    Interrupted,
    Unsupported,
    DomainBoundary,
}

/// Owned projection of an evaluator fault, with no operation vocabulary or authority.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FaultAssertion {
    pub(crate) kind: nrz_cas::FaultKind,
    pub(crate) operation: String,
    pub(crate) logical_id: Option<u64>,
}

impl From<nrz_cas::Fault> for FaultAssertion {
    /// Preserve every fault field at its producer, including diagnostic identity.
    /// (´def:pnextract:carriers´)
    /// Justified: Pure field projection inherits the enclosing numerical operation.
    fn from(fault: nrz_cas::Fault) -> Self {
        Self {
            kind: fault.kind,
            operation: fault.location.operation.into(),
            logical_id: fault.location.logical_id,
        }
    }
}

/// Actual consumed Work and checked bounds; never padded to a declared limit.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrimitiveEvidence {
    pub(crate) outcome: Outcome,
    pub(crate) bounds: Option<nrz_cas::enclosure::Interval>,
    pub(crate) attachment: Option<Attachment>,
    pub(crate) work: u64,
    pub(crate) usage: nrz_cas::limits::BudgetUsage,
    pub(crate) evaluation_work: u64,
    pub(crate) precision_met: bool,
    pub(crate) completed_rounds: u32,
    pub(crate) resource_fault: Option<FaultAssertion>,
}

/// One original primitive request, its declared policy and its untrusted evidence.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrimitiveRecord {
    pub(crate) query: Query,
    pub(crate) precision: u32,
    pub(crate) evidence: PrimitiveEvidence,
}
