//! Numerical ridge replay against a caller-selected execution profile.
//! Source: `packages/epoch/src/publication.rs` at 69badaa8, blob 9f8260890480d10297ce42d0392823a5d9db1922, AGPL-3.0-only.
//! (´dec:pnmap:profile´)

use crate::evidence::{
    numerics::{NumericContext, NumericError, price_input::PriceInput, units::ChargedPrice},
    ridge::{ChargeEvidence, ChargeVerifier},
};

/// A separate execution declaration, supplied by the caller before evidence is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RidgeReplayProfile {
    pub procedure: crate::evidence::solve::Procedure,
    pub maximum_depth: u32,
    pub maximum_work: u64,
    pub maximum_replay_work: u64,
}

/// A disclosed ridge execution declaration differs before replay begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RidgeProfileError {
    Missing,
    Procedure,
    Limits,
}

/// Profile refusal remains separate from numerical restoration refusal.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Error {
    #[error("ridge profile differs: {0:?}")]
    Profile(RidgeProfileError),
    #[error("numerical charge restoration: {0}")]
    Numeric(#[from] NumericError),
}

/// Check the independently selected profile before interpreting any ridge evidence.
/// (´dec:pnmap:profile´)
/// # Errors
/// Refuses a missing or changed ridge profile without treating the evidence as a selector.
pub(crate) fn charge_profile(price: &PriceInput, selected: Option<&RidgeReplayProfile>) -> Result<(), RidgeProfileError> {
    let Some(evidence) = price.ridge.as_deref() else {
        return Ok(());
    };
    let profile = selected.ok_or(RidgeProfileError::Missing)?;
    if evidence.procedure != profile.procedure {
        return Err(RidgeProfileError::Procedure);
    }
    for input in [&evidence.input, &evidence.record.input] {
        if input.maximum_depth != profile.maximum_depth
            || input.maximum_work != profile.maximum_work
            || input.maximum_replay_work != profile.maximum_replay_work
        {
            return Err(RidgeProfileError::Limits);
        }
    }
    Ok(())
}

#[derive(Debug)]
struct ProfiledChargeReplay(Option<RidgeReplayProfile>);

impl ChargeVerifier for ProfiledChargeReplay {
    #[tracing::instrument(
        name = "sig:design:epoch",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:epoch",
            source_item = "preparation::profiled_charge::ProfiledChargeReplay::replay"
        ),
        ret
    )]
    fn replay(&self, evidence: &ChargeEvidence) -> Result<(), NumericError> {
        let profile = self.0.as_ref().ok_or(NumericError::RidgeEvidence)?;
        if evidence.analytic_premises != "clean-ridge-analytic-v1" {
            return Err(NumericError::RidgeDefinition);
        }
        let mut input = evidence.input.clone();
        input.maximum_depth = profile.maximum_depth;
        input.maximum_work = profile.maximum_work;
        input.maximum_replay_work = profile.maximum_replay_work;
        super::ridge::replay(&profile.procedure, &input, &evidence.record)
            .map(|_| ())
            .map_err(super::ridge::ridge_replay_error)
    }
}

/// Restore a disclosed price only with the caller's separate ridge profile.
/// (´dec:pnmap:profile´)
/// # Errors
/// Refuses a profile mismatch or any numerical restoration failure.
// Justified: This private B entry waits for the consumer-owned profile selection; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn restore_price(
    numeric: &mut NumericContext,
    price: &PriceInput,
    selected: Option<RidgeReplayProfile>,
) -> Result<ChargedPrice, Error> {
    charge_profile(price, selected.as_ref()).map_err(Error::Profile)?;
    Ok(numeric.restore_charged_price(price, &ProfiledChargeReplay(selected))?)
}
