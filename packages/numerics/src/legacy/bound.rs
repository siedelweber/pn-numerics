//! Numerical view of a supplied frozen state and complete procedure.
//! (´dec:pnlegacy:bound´) (´tab:pnlegacy:source´)
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/epoch/src/solve.rs`, blob `4c2541db96a2a3ec37115053903bb76b4daf1b89`: numerical middle of `bind_procedure`, `wall_range`, view accessors and rebinding.
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/epoch/src/lib.rs`, blob `a982f5add4e184f07875aa7bbf48c82771cab789`: first matching literal lookup and its reachable errors.

pub(crate) mod compact;

use crate::{
    evidence::{
        legacy_input::{FrozenState, LiteralDefinition},
        primitive::Range,
        solve::{Procedure, RecordError, validate_procedure},
    },
    preparation,
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

/// A numerical view over a consumer-supplied state; this does not verify its provenance.
#[derive(Debug)]
pub(crate) struct BoundProcedure<'a> {
    state: &'a FrozenState,
    procedure: Procedure,
    enclosed_wall: Option<Range>,
}

/// Numerical binding refusals, without a publication verdict.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ProcedureError {
    #[error("procedure boundary, edition or name differs from frozen package")]
    Binding,
    #[error("frozen wall is outside the declared reduction range")]
    WallRange,
    #[error("exact binding arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("procedure records: {0}")]
    Record(#[from] RecordError),
    #[error("nonlinear backend is not admitted")]
    Unsupported,
    #[error("numerical preflight: {0}")]
    Numeric(#[from] preparation::Error),
    /// Also returned when replay is asked for an exact entry, which has no evidence to replay.
    #[error("base entry is absent from the frozen compiler output")]
    BaseEntry,
}

/// Reachable literal lookup refusals retain the source's distinct causes.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum InputError {
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("missing or unsupported literal constant")]
    Constant,
}

/// Select the first matching literal and parse its original spelling on the caller's Budget.
/// (´def:pnlegacy:input´)
/// # Errors
/// Returns `Constant` for a missing name or the exact parsing fault.
pub(crate) fn constant(edition: &[LiteralDefinition], name: &str, budget: &mut Budget) -> Result<Rational, InputError> {
    let value = edition
        .iter()
        .find_map(|definition| (definition.name == name).then_some(&definition.value))
        .ok_or(InputError::Constant)?;
    Ok(Rational::parse(value, budget)?)
}

fn wall_range(state: &FrozenState, procedure: &Procedure, limits: Limits) -> Result<(), ProcedureError> {
    if procedure.fence.as_ref().is_none_or(|profile| profile.inverse_wall) {
        return Ok(());
    }
    let wall = state.last_wall.as_deref().ok_or(ProcedureError::Binding)?;
    check_wall_range(wall, procedure, limits)
}

fn check_wall_range(wall: &str, procedure: &Procedure, limits: Limits) -> Result<(), ProcedureError> {
    match preparation::epoch::wall::check_wall_range(wall, procedure.enclosure.as_ref(), limits) {
        Ok(()) => Ok(()),
        Err(preparation::epoch::Error::WallRange) => Err(ProcedureError::WallRange),
        Err(preparation::epoch::Error::Arithmetic(error)) => Err(ProcedureError::Arithmetic(error)),
    }
}

impl<'a> BoundProcedure<'a> {
    /// Validate the complete supplied procedure, then check its charged wall in source order.
    /// This does not compare the consumer's identity fields or check publication.
    /// (´dec:pnlegacy:bound´)
    /// # Errors
    /// Returns the retained procedure-record, wall or arithmetic refusal.
    // Justified: This private numerical constructor awaits the consumer-owned high-level facade; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn new(state: &'a FrozenState, procedure: Procedure, limits: Limits) -> Result<Self, ProcedureError> {
        validate_procedure(&procedure, limits.clone())?;
        wall_range(state, &procedure, limits)?;
        Ok(Self {
            state,
            procedure,
            enclosed_wall: None,
        })
    }

    pub(crate) fn enclosed_wall(&self) -> Option<&Range> {
        self.enclosed_wall.as_ref()
    }

    pub(crate) fn with_enclosed_wall(&self, wall: Range) -> Result<Self, ProcedureError> {
        let limits = self
            .procedure
            .enclosure
            .as_ref()
            .ok_or(ProcedureError::Unsupported)?
            .operation
            .clone();
        let mut b = Budget::new(limits.clone())?;
        if Rational::parse(&wall.lower, &mut b)?
            .compare(&Rational::parse(&wall.upper, &mut b)?, &mut b)?
            .is_gt()
        {
            return Err(ProcedureError::WallRange);
        }
        check_wall_range(&wall.lower, &self.procedure, limits)?;
        Ok(Self {
            state: self.state,
            procedure: self.procedure.clone(),
            enclosed_wall: Some(wall),
        })
    }

    /// Borrow the complete retained numerical operands without mutation.
    #[must_use]
    pub(crate) fn inputs(&self) -> (&FrozenState, &Procedure) {
        (self.state, &self.procedure)
    }

    /// Admit only the declared scalar inventory and absolute-width policy.
    /// # Errors
    /// Returns the retained unsupported or numerical preflight refusal.
    #[tracing::instrument(
        name = "sig:design:epoch",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:epoch",
            source_item = "legacy::bound::BoundProcedure::preflight"
        ),
        ret
    )]
    pub(crate) fn preflight(&self) -> Result<(), ProcedureError> {
        if self.procedure.enclosure.is_none() {
            return Err(ProcedureError::Unsupported);
        }
        preparation::preflight(&self.procedure)?;
        Ok(())
    }
}
