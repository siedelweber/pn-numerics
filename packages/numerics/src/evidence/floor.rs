//! Private exact floor choices and comparison results from the selected consumer source.
//! (´def:pnprep:exact´) (´tab:pnprep:records-source´)

/// Explicit floor alternatives; neither implements Default.
/// (´def:pnprep:exact´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Floor {
    RationalThreeThirtySevenths,
    RidgeImage,
}

/// Exact wall-minus-floor evidence, or an honest lack of a decision.
/// (´def:pnprep:exact´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FloorComparison {
    Below,
    Equal,
    Above,
    Indecisive,
}
