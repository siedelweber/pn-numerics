//! (´tab:pnversion:source´)
//! Source `e0e2bf3b2863b00433072efc50bd63816a68048f`, `packages/epoch/src/conserved/memoized.rs`, blob `7643b8491740d1c048b8143a73dbe7a1c3c2bf8c`.
//! Bounded activation revision four, retaining independent original-scope replay.
//! (´[PEERNETWORK-rule:design:evaluation-schedule]´)
mod driver;
mod fence;
mod map;
#[cfg(test)]
pub(crate) use map::versioned_memoized_key_scope_body;
pub mod records;
mod residual;
use crate::evidence::solve::Bounds;
use crate::legacy::bound::compact::BoundProcedure;

// Justified: These private entry roots await the consumer-owned facade; remove when that caller arrives.
#[allow(unused_imports)]
pub(crate) use driver::{Accounting, Record, domain_replay, domain_solve, replay, solve};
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Plan {
    pub working_precision: u32,
}

#[derive(Clone, Copy, Debug)]
enum Revision {
    Legacy,
    Domain,
}
impl Revision {
    fn name(self) -> &'static str {
        match self {
            Self::Legacy => "memoized-dyadic-v4",
            Self::Domain => "domain-dyadic-v5",
        }
    }
}
