//! Exact epoch helpers, checked inputs, the ledger and disclosed-frame restoration, awaiting their joins.
//! (´def:pnprep:epoch-helpers´) (´tab:pnprep:epoch-source´) (´def:pnepoch:checked-inputs´)

pub(crate) mod cells;
pub(crate) mod coefficients;
pub(crate) mod inputs;
pub(crate) mod ledger;
pub(crate) mod restoration;
pub(crate) mod schedules;
pub(crate) mod values;
pub(crate) mod wall;

/// Numerical helper refusal, preserving the source's arithmetic and wall-range distinction.
/// (´def:pnprep:epoch-helpers´)
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Error {
    #[error("frozen wall is outside the declared reduction range")]
    WallRange,
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}
