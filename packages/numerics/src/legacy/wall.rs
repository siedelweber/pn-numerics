//! Numerical consumption of a separately bound reference definition.
//! (´dec:pnlegacy:reference´) (´tab:pnlegacy:source´)
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/epoch/src/wall.rs`, blob `b5fb5cb29bd10ca7fe6c0d7bada19155f76f06b6`: `BoundReference::consume` only.

use crate::{
    evidence::{
        solve::Procedure,
        wall::{Inputs, Record, Verdict},
    },
    legacy::{
        bound::{BoundProcedure, ProcedureError},
        fence,
    },
    preparation,
};

/// Numerical operands of a reference that the consumer binds separately.
#[derive(Debug)]
pub(crate) struct BoundReference<'a> {
    pub(crate) procedure: &'a Procedure,
    pub(crate) input: Inputs,
}

/// Numerical reference refusal, without a publication status.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("reference wall differs from the frozen composition or has unresolved branches")]
    Scope,
    #[error("reference composition: {0}")]
    Fence(#[from] fence::Error),
    #[error("reference binding arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("bound procedure: {0}")]
    Procedure(#[from] ProcedureError),
    #[error("reference wall: {0}")]
    Wall(#[from] preparation::wall::Error),
}

impl BoundReference<'_> {
    /// Bind the replayed delivered enclosure to the frozen width and cumulative tilt.
    /// (´[PEERNETWORK-rule:design:reference-wall-consumption]´)
    /// # Errors
    /// Refuses changed scopes, incomplete branches, altered evidence and unsupported lower endpoints.
    #[tracing::instrument(
        name = "sig:design:epoch",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:epoch",
            source_item = "legacy::wall::BoundReference::consume"
        ),
        ret
    )]
    // Justified: Numerical reference consumption awaits the consumer-owned high-level facade; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn consume<'b>(&self, bound: &BoundProcedure<'b>, record: &Record) -> Result<BoundProcedure<'b>, Error> {
        use nrz_cas::{Rational, limits::Budget};
        if bound.inputs().1 != self.procedure || self.procedure.fence.as_ref().is_none_or(|p| !p.inverse_wall) {
            return Err(Error::Scope);
        }
        let (prepared, _) = fence::prepare(bound)?;
        let mut b = Budget::new(self.procedure.enclosure.as_ref().ok_or(Error::Scope)?.operation.clone())?;
        if Rational::parse(&prepared.width, &mut b)? != Rational::parse(&self.input.width, &mut b)?
            || Rational::parse(&prepared.cumulative_tilt, &mut b)? != Rational::parse(&self.input.cumulative_tilt, &mut b)?
        {
            return Err(Error::Scope);
        }
        let checked = preparation::wall::replay(self.procedure, &self.input, record)?;
        let branches = checked.branches.as_ref().ok_or(Error::Scope)?;
        if checked.indecisive || branches.above_floor != Verdict::Pass || branches.policy_valid != Verdict::Pass {
            return Err(Error::Scope);
        }
        Ok(bound.with_enclosed_wall(branches.delivered.clone())?)
    }
}
