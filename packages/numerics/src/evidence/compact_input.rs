//! Supplied compact numerical operands; construction does not attest formation or publication.
//! (´def:pnversion:input´) (´tab:pnversion:source´)
//! Source `e0e2bf3b2863b00433072efc50bd63816a68048f`, `packages/epoch/src/compiler/compact.rs`, blob `afca20972085ec8f0d7c0dc509853ba4b11a571d`.
//! Source `packages/epoch/src/support/compact.rs`, blob `529ee4292445cf97368b094461554496f09f31d0`.

use super::legacy_input::{BaseAllocation, ContributingRange, FinalLedger, FrozenInputs, SourceEmission};
use std::collections::BTreeMap;

/// Selected compact support fields, with the original explicit depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompactSupport {
    pub(crate) sources: BTreeMap<String, SourceEmission>,
    pub(crate) ranges: BTreeMap<String, ContributingRange>,
    pub(crate) depth: usize,
}

/// Selected immutable compact compiler view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompactView {
    pub(crate) ledger: FinalLedger,
    pub(crate) base: BaseAllocation,
    pub(crate) support: CompactSupport,
}

/// A caller-supplied projection of one compact frozen state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompactState {
    pub(crate) last_inputs: Option<FrozenInputs>,
    pub(crate) last_wall: Option<String>,
    pub(crate) view: CompactView,
}

impl CompactState {
    // Justified: This constructor awaits the consumer-owned projection; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn new(last_inputs: Option<FrozenInputs>, last_wall: Option<String>, view: CompactView) -> Self {
        Self {
            last_inputs,
            last_wall,
            view,
        }
    }

    pub(crate) fn view(&self) -> &CompactView {
        &self.view
    }
}
