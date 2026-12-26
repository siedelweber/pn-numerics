//! Certified scalar requests in fresh stores with independently replayable attachments.
//! (´def:pnextract:adapter´)
//! Source portion and adaptation: (´tab:pnextract:source´).

mod scope;
/// Private name for the source's prepared original-scope receiver.
/// (´def:pnextract:adapter´)
pub(crate) type Prepared = scope::Prepared;

use crate::evidence::{
    primitive::{Attachment, Outcome, PrimitiveEvidence, Query, Schema},
    procedure::{Precision, Primitive, Procedure},
};
use nrz_cas::{
    enclosure::{EnclosureOutcome, EnclosureReport, UndecidedReason},
    limits::Budget,
};

/// Closed names are checked independently of the backend's display name.
/// (´def:pnextract:adapter´)
pub(crate) const SCHEMAS: [&str; 9] = [
    "enclosure.rational-inclusion",
    "enclosure.root-grid",
    "enclosure.log-atanh",
    "enclosure.exp-taylor",
    "enclosure.sigmoid-compose",
    "enclosure.tanh-compose",
    "enclosure.positive-power",
    "enclosure.smooth-derivative",
    "enclosure.clamp-generalized",
];

/// The way a cap premise was established without changing the original profile.
/// (´def:pnextract:adapter´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CapMethod {
    RationalImplication,
    CheckedComparison,
}

/// Original operands and finite work remain visible with a cap admission or refusal.
/// (´def:pnextract:carriers´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CapReport {
    pub bleed_squared: String,
    pub wall: String,
    pub method: CapMethod,
    pub records: Vec<crate::evidence::primitive::PrimitiveRecord>,
    pub work: u64,
}

/// Refusals provide no mathematical verdict, including invalid certificate evidence.
/// (´def:pnextract:adapter´)
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Error {
    #[error("unsupported primitive or precision under open:design:numeric-backend")]
    Unsupported,
    #[error("inverse gain remains under open:design:reference-wall-route")]
    InverseGain,
    #[error("matrix or local inclusion remains under open:design:nrz-capabilities")]
    Composition,
    #[error("invalid numerical declaration or ordered query")]
    Declaration,
    #[error("wall-gain cap condition is certified false")]
    OutsideGainCap { report: Box<CapReport> },
    #[error("wall-gain cap comparison did not establish the condition")]
    GainCapUnestablished { report: Box<CapReport> },
    #[error("wall-gain cap comparison stopped: {outcome:?}; resource fault: {resource_fault:?}")]
    GainCapOperational {
        outcome: Outcome,
        resource_fault: Option<crate::evidence::primitive::FaultAssertion>,
        report: Box<CapReport>,
    },
    #[error("unknown schema, version or mismatched certificate inventory")]
    Schema,
    #[error("numerical resource refusal: {0:?}")]
    Resource(crate::evidence::primitive::FaultAssertion),
    #[error("invalid certificate or original-scope join: {0}")]
    InvalidCertificate(nrz_cas::Fault),
    #[error("nrz request or evidence refusal: {0}")]
    Backend(#[from] nrz_cas::Fault),
}

/// Preflight admits the explicit scalar inventory, never an inference from a backend name.
/// (´[PEERNETWORK-rule:design:backend-evidence]´)
/// # Errors
/// Refuses undeclared limits, binary-format precision and held compositions.
#[tracing::instrument(
    name = "sig:design:graph",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:graph",
        source_item = "backend::preflight"
    ),
    ret
)]
pub(crate) fn preflight(procedure: &Procedure) -> Result<(), Error> {
    if procedure.backend != "nrz-cas" {
        return Err(Error::Unsupported);
    }
    let policy = procedure.enclosure.as_ref().ok_or(Error::Unsupported)?;
    let Precision::AbsoluteWidthBits(bits) = &procedure.precision else {
        return Err(Error::Unsupported);
    };
    policy.store.validate()?;
    policy.operation.validate()?;
    if bits.is_empty()
        || bits[0] == 0
        || bits.windows(2).any(|pair| pair[0] >= pair[1])
        || policy.operation.work > policy.store.work
        || policy.operation.work > procedure.maximum_work
        || policy.refinement.version != 1
        || policy.refinement.rounds == 0
        || u64::from(policy.refinement.rounds) > procedure.maximum_iterations
        || !bits.contains(&policy.refinement.precision)
        || bits
            .iter()
            .any(|p| p.checked_add(2).is_none_or(|grid| grid > policy.refinement.grid_ceiling))
        || procedure.primitives.is_empty()
    {
        return Err(Error::Declaration);
    }
    for primitive in &procedure.primitives {
        match primitive {
            Primitive::Matrix | Primitive::Krawczyk => return Err(Error::Composition),
            Primitive::InverseGain => return Err(Error::InverseGain),
            Primitive::Rational
            | Primitive::Root
            | Primitive::Logarithm
            | Primitive::Exponential
            | Primitive::Sigmoid
            | Primitive::Tanh
            | Primitive::Power
            | Primitive::SmoothDerivative
            | Primitive::ClampGeneralized => {}
        }
    }
    Ok(())
}

/// Check the declared closed inventory before either producer or checker runs.
/// (´def:pnextract:adapter´)
pub(crate) fn schemas(input: &[Schema]) -> Result<(), Error> {
    for (index, schema) in input.iter().enumerate() {
        if schema.version != 1
            || !SCHEMAS.contains(&schema.name.as_str())
            || input[..index].iter().any(|old| old.name == schema.name)
        {
            return Err(Error::Schema);
        }
    }
    if input.is_empty() {
        return Err(Error::Schema);
    }
    Ok(())
}

/// Preserve checked bounds, attachment and operational outcome as separate fields.
/// (´def:pnextract:adapter´)
fn mapped(report: EnclosureReport, usage: &nrz_cas::limits::BudgetUsage, width_only: bool) -> Result<PrimitiveEvidence, Error> {
    if width_only && matches!(report.outcome, EnclosureOutcome::Proved | EnclosureOutcome::Refuted)
        || !width_only && report.outcome == EnclosureOutcome::Bound
    {
        return Err(Error::Declaration);
    }
    let (bounds, attachment) = if let Some(checked) = report.checked {
        let schemas = checked
            .formal_schemas()
            .iter()
            .map(|schema| Schema {
                name: schema.name.into(),
                version: schema.version,
            })
            .collect::<Vec<_>>();
        self::schemas(&schemas)?;
        (
            Some(checked.interval().clone()),
            Some(Attachment {
                schemas,
                certificate: checked.certificate().clone(),
            }),
        )
    } else {
        (None, None)
    };
    let outcome = match report.outcome {
        EnclosureOutcome::Proved => Outcome::Pass,
        EnclosureOutcome::Refuted => Outcome::Fail,
        EnclosureOutcome::Bound => Outcome::Bound,
        EnclosureOutcome::Undecided(UndecidedReason::DomainBoundary) if bounds.is_none() => Outcome::DomainBoundary,
        EnclosureOutcome::Undecided(reason) => Outcome::Indecisive(reason),
        EnclosureOutcome::Exhausted => Outcome::Exhausted,
        EnclosureOutcome::Unsupported => Outcome::Unsupported,
        EnclosureOutcome::Interrupted => Outcome::Interrupted,
    };
    if matches!(
        outcome,
        Outcome::Pass | Outcome::Fail | Outcome::Bound | Outcome::Indecisive(_)
    ) && bounds.is_none()
    {
        return Err(Error::Declaration);
    }
    Ok(PrimitiveEvidence {
        outcome,
        bounds,
        attachment,
        work: usage.work,
        usage: *usage,
        evaluation_work: report.work,
        precision_met: report.precision_met,
        completed_rounds: report.completed_rounds,
        resource_fault: report.resource_fault.map(Into::into),
    })
}

/// Validate the procedure and supplied schema list before opening a fresh budget.
/// (´def:pnextract:adapter´)
fn run(
    procedure: &Procedure,
    query: &Query,
    evidence: Option<&Attachment>,
    interrupt_at: Option<u64>,
) -> Result<PrimitiveEvidence, Error> {
    preflight(procedure)?;
    let policy = procedure.enclosure.as_ref().ok_or(Error::Unsupported)?;
    if let Some(evidence) = evidence {
        schemas(&evidence.schemas)?;
    }
    let mut budget = Budget::new(policy.operation.clone())?;
    run_budget(procedure, query, evidence, interrupt_at, &mut budget)
}

/// Charge original-scope construction and keep checker refusal distinct from construction failure.
/// (´def:pnextract:adapter´)
pub(crate) fn run_budget(
    procedure: &Procedure,
    query: &Query,
    evidence: Option<&Attachment>,
    interrupt_at: Option<u64>,
    budget: &mut Budget,
) -> Result<PrimitiveEvidence, Error> {
    let policy = procedure.enclosure.as_ref().ok_or(Error::Unsupported)?;
    let (mut cas, request) = match scope::build(procedure, query, budget) {
        Ok(scope) => scope,
        Err(Error::Backend(fault))
            if matches!(
                fault.kind,
                nrz_cas::FaultKind::Exhausted {
                    budget: nrz_cas::limits::BudgetKind::Work,
                    ..
                }
            ) =>
        {
            return Ok(PrimitiveEvidence {
                outcome: Outcome::Exhausted,
                bounds: None,
                attachment: None,
                work: budget.usage().work,
                usage: budget.usage(),
                evaluation_work: 0,
                precision_met: false,
                completed_rounds: 0,
                resource_fault: Some(fault.into()),
            });
        }
        Err(error) => return Err(error),
    };
    let mut interrupt = |usage: nrz_cas::limits::BudgetUsage| interrupt_at.is_some_and(|limit| usage.work >= limit);
    let report = if let Some(evidence) = evidence {
        cas.check_enclosure(&request, policy.refinement, &evidence.certificate, budget, &mut interrupt)
            .map_err(checker_fault)?
    } else {
        cas.enclose(&request, policy.refinement, budget, &mut interrupt)?
    };
    let result = mapped(
        report,
        &budget.usage(),
        matches!(query.goal, crate::evidence::primitive::Goal::Width),
    )?;
    if let (Some(supplied), Some(checked)) = (evidence, &result.attachment)
        && supplied.schemas != checked.schemas
    {
        return Err(Error::Schema);
    }
    Ok(result)
}

/// Distinguish the two canonical pair errors before any receiver merges causes.
/// (´tab:pnextract:lost-causes´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaultClass {
    /// Literal syntax or a zero denominator.
    InvalidPair,
    /// Another pinned invalid code.
    Invalid,
    /// An admitted exhaustion reason, independent of the budget charged.
    Exhausted,
}

/// Sort every pinned code by name; no arm stands for the rest. Sorting a new code fixes its answer
/// at every receiver, so read each of them before choosing its class (´arg:pnextract:remainder´).
/// (´tab:pnextract:lost-causes´)
pub(crate) fn fault_class(kind: nrz_cas::FaultKind) -> FaultClass {
    use nrz_cas::{Exhaustion, FaultKind, InvalidCode};
    match kind {
        FaultKind::Invalid(code) => match code {
            InvalidCode::Literal | InvalidCode::ZeroDenominator => FaultClass::InvalidPair,
            InvalidCode::UnsupportedCertificate
            | InvalidCode::DecisionOptionMismatch
            | InvalidCode::DecisionBox
            | InvalidCode::DecisionBoundaryIntersection
            | InvalidCode::DecisionOutsideRegion
            | InvalidCode::DecisionIntegerRange
            | InvalidCode::DecisionMaterializationCapacity
            | InvalidCode::DecisionPartitionOverlap
            | InvalidCode::DecisionPartitionOutsideDomain
            | InvalidCode::StrictSignUnavailable
            | InvalidCode::JacobianReadingCycle
            | InvalidCode::JacobianFixedSource
            | InvalidCode::JacobianDuplicateSource
            | InvalidCode::JacobianDomain
            | InvalidCode::ReuseKeyMismatch
            | InvalidCode::ReadingSingular
            | InvalidCode::ReadingNonsingularity
            | InvalidCode::DependencyWitness
            | InvalidCode::SelectionExpected
            | InvalidCode::SelectionBase
            | InvalidCode::SelectionDeclaration
            | InvalidCode::SelectionDefinition
            | InvalidCode::SelectionShape
            | InvalidCode::SelectionOutOfRange
            | InvalidCode::SelectionDuplicate
            | InvalidCode::SelectionOrder
            | InvalidCode::ReadingShape
            | InvalidCode::ReadingDefinition
            | InvalidCode::ReadingUnrelated
            | InvalidCode::ReadingMismatch
            | InvalidCode::SpaceRegistrationUnavailable
            | InvalidCode::SpacePlacementUnavailable
            | InvalidCode::AmbientSpaceAmbiguous
            | InvalidCode::SymbolSortMismatch
            | InvalidCode::AmbientSpaceMismatch
            | InvalidCode::PullbackMultipleZero
            | InvalidCode::PullbackIncompleteZeros
            | InvalidCode::PullbackMapMismatch
            | InvalidCode::AnalyticDisagreement
            | InvalidCode::DistributionPointValue
            | InvalidCode::DistributionProductUndefined
            | InvalidCode::TestSpaceMismatch
            | InvalidCode::UnknownTotality
            | InvalidCode::PendingPremise
            | InvalidCode::OverlapConflict
            | InvalidCode::CoverageHole
            | InvalidCode::UndefinedPower
            | InvalidCode::Span
            | InvalidCode::ForeignHandle
            | InvalidCode::Reference
            | InvalidCode::Scope
            | InvalidCode::Sort
            | InvalidCode::Context
            | InvalidCode::Policy
            | InvalidCode::SourceConflict
            | InvalidCode::OccurrenceParent
            | InvalidCode::Receipt
            | InvalidCode::Encoding
            | InvalidCode::Rule
            | InvalidCode::EndpointMismatch
            | InvalidCode::ConditionMismatch
            | InvalidCode::UnsupportedVersion
            | InvalidCode::UnsupportedFragment
            | InvalidCode::PolynomialFragment
            | InvalidCode::CoefficientField
            | InvalidCode::ZeroPolynomial
            | InvalidCode::RefutedDomain
            | InvalidCode::EmptyDomain => FaultClass::Invalid,
        },
        FaultKind::Exhausted { reason, .. } => match reason {
            Exhaustion::Limit | Exhaustion::ArithmeticRange | Exhaustion::Allocation | Exhaustion::Capacity => {
                FaultClass::Exhausted
            }
        },
    }
}

/// Interpret an unprepared checker refusal without changing its complete fault.
/// (´dec:pnmap:mappings´)
pub(crate) fn checker_fault(fault: nrz_cas::Fault) -> Error {
    match fault_class(fault.kind) {
        FaultClass::InvalidPair | FaultClass::Invalid => Error::InvalidCertificate(fault),
        FaultClass::Exhausted => Error::Backend(fault),
    }
}

/// Evaluate one original request in a new explicitly bounded store; retain nothing across calls.
/// (´[PEERNETWORK-rule:design:refinement]´)
/// # Errors
/// Refuses declarations, domains and malformed scope; no refusal is a mathematical FAIL.
#[tracing::instrument(
    name = "sig:design:graph",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:graph",
        source_item = "backend::evaluate"
    ),
    ret
)]
pub(crate) fn evaluate(procedure: &Procedure, query: &Query, interrupt_at: Option<u64>) -> Result<PrimitiveEvidence, Error> {
    run(procedure, query, None, interrupt_at)
}

/// Rebuild the expected original scope in a fresh store and replay the supplied certificate.
/// (´[PEERNETWORK-rule:design:backend-evidence]´)
/// # Errors
/// Refuses changed scope, unknown schemas, invalid certificates or unavailable capabilities.
#[tracing::instrument(
    name = "sig:design:graph",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:graph",
        source_item = "backend::replay"
    ),
    ret
)]
pub(crate) fn replay(
    procedure: &Procedure,
    expected: &Query,
    evidence: &Attachment,
    interrupt_at: Option<u64>,
) -> Result<PrimitiveEvidence, Error> {
    run(procedure, expected, Some(evidence), interrupt_at)
}
