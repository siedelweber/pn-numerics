//! Certified scalar requests in fresh stores with independently replayable attachments.
//! (´def:pnextract:adapter´)
//! Source portion and adaptation: (´tab:pnextract:source´).

mod scope;
/// Private name for the source's prepared original-scope receiver.
/// (´def:pnextract:adapter´)
// Justified: The private prepared type awaits the later facade caller.
#[allow(dead_code)]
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
// Justified: The closed schema inventory is exercised by controls before a facade caller exists.
#[allow(dead_code)]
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
// Justified: The retained cap error shape awaits the later cap calculation and facade caller.
#[allow(dead_code)]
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
// Justified: The retained adapter error shape includes variants whose callers enter with later numerical portions.
#[allow(dead_code)]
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
// Justified: Preflight is exercised by local controls before a facade caller exists.
#[allow(dead_code)]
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
fn schemas(input: &[Schema]) -> Result<(), Error> {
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
fn run_budget(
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
            .map_err(|fault| match fault.kind {
                nrz_cas::FaultKind::Invalid(_) => Error::InvalidCertificate(fault),
                nrz_cas::FaultKind::Exhausted { .. } => Error::Backend(fault),
            })?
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
// Justified: Fresh evaluation is exercised by local controls before a facade caller exists.
#[allow(dead_code)]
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
// Justified: Fresh replay is exercised by local controls before a facade caller exists.
#[allow(dead_code)]
pub(crate) fn replay(
    procedure: &Procedure,
    expected: &Query,
    evidence: &Attachment,
    interrupt_at: Option<u64>,
) -> Result<PrimitiveEvidence, Error> {
    run(procedure, expected, Some(evidence), interrupt_at)
}
