//! Numerical binding of a supplied compact frozen state, without publication authority.
//! (´dec:pnversion:binding´) (´tab:pnversion:source´)
//! Source `e0e2bf3b2863b00433072efc50bd63816a68048f`, `packages/epoch/src/solve/compact.rs`, blob `e336ad9b7bf461a8c12f46ae3ab6c711eb548a93`.

use super::{ProcedureError, check_wall_range};
use crate::{
    evidence::{
        compact_input::CompactState,
        primitive::Range,
        solve::{Procedure, validate_procedure},
    },
    preparation,
};
use nrz_cas::limits::Limits;

/// A numerical view over a consumer-supplied compact state.
#[derive(Debug)]
pub(crate) struct BoundProcedure<'a> {
    state: &'a CompactState,
    procedure: Procedure,
    enclosed_wall: Option<Range>,
}

fn wall_range(state: &CompactState, procedure: &Procedure, limits: Limits) -> Result<(), ProcedureError> {
    if procedure.fence.as_ref().is_none_or(|profile| profile.inverse_wall) {
        return Ok(());
    }
    let wall = state.last_wall.as_deref().ok_or(ProcedureError::Binding)?;
    check_wall_range(wall, procedure, limits)
}

impl<'a> BoundProcedure<'a> {
    /// Validate the complete procedure, then check its frozen wall in source order.
    /// # Errors
    /// Returns the retained procedure-record, wall or arithmetic refusal.
    // Justified: This private constructor awaits the consumer-owned facade; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn new(state: &'a CompactState, procedure: Procedure, limits: Limits) -> Result<Self, ProcedureError> {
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

    pub(crate) fn inputs(&self) -> (&CompactState, &Procedure) {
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
            source_item = "legacy::bound::compact::BoundProcedure::preflight"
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
