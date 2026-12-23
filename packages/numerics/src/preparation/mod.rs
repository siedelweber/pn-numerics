//! Private preparation kernels and exact operand helpers.
//! (´dec:pnprep:modules´) (´tab:pnprep:graph-source´)

pub(crate) mod activation;
pub(crate) mod controller;
pub(crate) mod epoch;
pub(crate) mod profiled_charge;
pub(crate) mod real_base;
pub(crate) mod ridge;
pub(crate) mod transport;
pub(crate) mod verification;
pub(crate) mod wall;

use crate::{
    backend,
    evidence::{
        preparation_procedure::Procedure,
        primitive::{Attachment, PrimitiveEvidence, Query},
    },
};
pub(crate) use backend::{CapMethod, CapReport, Error};

/// A full preparation procedure projected only at the retained backend receiver.
/// (´def:pnprep:procedure´)
#[derive(Debug)]
pub(crate) struct Prepared {
    inner: backend::Prepared,
}

impl Prepared {
    /// Bind the source procedure's six scalar settings without changing its full identity.
    /// (´def:pnprep:procedure´)
    pub(crate) fn new(procedure: &Procedure) -> Self {
        Self {
            inner: backend::Prepared::new(&procedure.core()),
        }
    }
    /// Preserve source prepared setup accounting.
    /// (´def:pnprep:accounting´)
    pub(crate) fn setup_work(&self) -> u64 {
        self.inner.setup_work()
    }
    /// Run the retained backend receiver against the same original query.
    /// (´def:pnprep:accounting´)
    /// # Errors
    /// Returns the retained backend refusal without replacement.
    pub(crate) fn run(
        &mut self,
        query: &Query,
        supplied: Option<&Attachment>,
        remaining: u64,
    ) -> Result<PrimitiveEvidence, Error> {
        self.inner.run(query, supplied, remaining)
    }
}

/// Check only the scalar projection at the source's preflight call.
/// (´def:pnprep:procedure´)
/// # Errors
/// Returns the retained backend refusal.
pub(crate) fn preflight(procedure: &Procedure) -> Result<(), Error> {
    backend::preflight(&procedure.core())
}

/// Evaluate an original scalar query under the projected settings.
/// (´def:pnprep:procedure´)
/// # Errors
/// Returns the retained backend refusal.
pub(crate) fn evaluate(procedure: &Procedure, query: &Query, interrupt_at: Option<u64>) -> Result<PrimitiveEvidence, Error> {
    backend::evaluate(&procedure.core(), query, interrupt_at)
}

/// Replay an original scalar query under the projected settings.
/// (´def:pnprep:procedure´)
/// # Errors
/// Returns the retained backend refusal.
pub(crate) fn replay(
    procedure: &Procedure,
    query: &Query,
    attachment: &Attachment,
    interrupt_at: Option<u64>,
) -> Result<PrimitiveEvidence, Error> {
    backend::replay(&procedure.core(), query, attachment, interrupt_at)
}

/// Validate the exact retained schema inventory at preparation's replay boundary.
/// (´def:pnprep:procedure´)
/// # Errors
/// Returns the retained schema refusal.
pub(crate) fn schemas(input: &[crate::evidence::primitive::Schema]) -> Result<(), Error> {
    backend::schemas(input)
}

/// Continue a scalar request in a caller-owned budget without replacing its Work.
/// (´def:pnprep:accounting´)
/// # Errors
/// Returns the retained backend refusal.
pub(crate) fn run_budget(
    procedure: &Procedure,
    query: &Query,
    evidence: Option<&Attachment>,
    interrupt_at: Option<u64>,
    budget: &mut nrz_cas::limits::Budget,
) -> Result<PrimitiveEvidence, Error> {
    backend::run_budget(&procedure.core(), query, evidence, interrupt_at, budget)
}
