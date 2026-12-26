//! Exact epoch helpers, checked inputs, the ledger, disclosed-frame restoration, cells, recipient signs, coefficients, base, support in two forms and the preparation call that joins them, then the controller, the steps of a schedule and the final gates.
//! (´def:pnprep:epoch-helpers´) (´tab:pnprep:epoch-source´) (´def:pnepoch:checked-inputs´)

pub(crate) mod base;
pub(crate) mod cells;
pub(crate) mod coefficients;
pub(crate) mod compiler;
pub(crate) mod controller;
pub(crate) mod folding;
pub(crate) mod gates;
pub(crate) mod inputs;
pub(crate) mod ledger;
pub(crate) mod pricing;
pub(crate) mod recipients;
pub(crate) mod restoration;
pub(crate) mod schedules;
pub(crate) mod support;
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
