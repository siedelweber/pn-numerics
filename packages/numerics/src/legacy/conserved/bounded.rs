//! (´tab:pnversion:source´)
//! Source `e0e2bf3b2863b00433072efc50bd63816a68048f`, `packages/epoch/src/conserved/bounded.rs`, blob `8e55af99df7f680192f940cfce542563611d1c32`.
//! Bounded activation revision three, retaining independent original-scope replay.
//! (´[PEERNETWORK-rule:design:evaluation-schedule]´)
mod driver;
mod fence;
mod map;
pub mod records;
mod residual;
use crate::evidence::solve::Bounds;
use crate::legacy::bound::compact::BoundProcedure;

// Justified: These private entry roots await the consumer-owned facade; remove when that caller arrives.
#[allow(unused_imports)]
pub(crate) use driver::{Accounting, Record, replay, solve};
use std::collections::BTreeMap;
fn hull(bound: &BoundProcedure<'_>) -> BTreeMap<String, Bounds> {
    bound
        .inputs()
        .0
        .view()
        .support
        .ranges
        .iter()
        .map(|(actor, r)| {
            (
                actor.clone(),
                Bounds {
                    lower: r.minimum.clone(),
                    upper: r.maximum.clone(),
                },
            )
        })
        .collect()
}

/// Required working grid; no implicit deployment precision is selected.
/// The original procedure's grid ceiling and end-to-end width remain binding.
/// (´[PEERNETWORK-rule:design:evaluation-schedule]´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub working_precision: u32,
}
