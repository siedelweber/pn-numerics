// SPDX-License-Identifier: AGPL-3.0-only
//! One private preparation over original checked causes, with either support form.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/compiler.rs, blob 6fa571922c9ab9df773271570c75dc20599aa738, lines 164–187.
//! Source packages/epoch/src/compiler/compact.rs, blob afca20972085ec8f0d7c0dc509853ba4b11a571d, lines 114–137.
//! (´proposal:pnepoch:preparation´) (´proposal:pnepoch:prepared-result´)

use std::collections::{BTreeMap, BTreeSet};

use nrz_cas::limits::Limits;

use crate::evidence::{
    compact_input::{CompactState, CompactSupport, CompactView},
    legacy_input::{
        BaseAllocation, BaseEntry, CellIdentity, FinalLedger, FrozenInputs, FrozenParameters, FrozenState, FrozenView,
        StandingSupport as FrozenSupport,
    },
    numerics::{NumericContext, units::ChargedPrice},
};

use super::{
    base::{BaseError, CompiledBase, compile_base},
    folding::StandingCell,
    inputs::CheckedParameters,
    ledger::{CompiledLedger, LedgerCauses, LedgerError, compile_ledger},
    pricing::{CoefficientError, coefficient},
    recipients::{RecipientError, ResolvedCell, resolve_recipients},
    support::{self, SupportError},
};

/// Complete numerical causes after the consumer's prefix, formation and title checks.
/// The consumer assumes stable verifier answers when it moves title ahead of this call.
/// (´arg:pnepoch:semantic-joins´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PreparationCauses {
    pub(crate) ledger: LedgerCauses,
    pub(crate) destinations: BTreeMap<CellIdentity, String>,
    pub(crate) anchors: BTreeSet<String>,
}

/// Exact cell magnitude or its retained irrational radicand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CoefficientEvidence {
    Exact(String),
    Irrational { radicand: String },
}

/// Every numerical section compared by the receiving publication, before consumer title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CompiledView<S> {
    pub(crate) ledger: CompiledLedger,
    pub(crate) cells: Vec<StandingCell>,
    pub(crate) coefficients: BTreeMap<CellIdentity, CoefficientEvidence>,
    pub(crate) recipients: Vec<ResolvedCell>,
    pub(crate) base: CompiledBase,
    pub(crate) support: S,
}

/// Owned result and the frozen input read by the later numerical stages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Prepared<S, F> {
    pub(crate) view: CompiledView<S>,
    pub(crate) frozen: F,
    pub(crate) last_price: ChargedPrice,
    pub(crate) floor: crate::evidence::floor::Floor,
}

pub(crate) type OrdinaryPrepared = Prepared<support::StandingSupport, FrozenState>;
pub(crate) type CompactPrepared = Prepared<support::compact::StandingSupport, CompactState>;

/// No partial numerical section leaves a refused preparation.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum CompileError {
    #[error("ledger: {0}")]
    Ledger(#[from] LedgerError),
    #[error("recipients: {0}")]
    Recipients(#[from] RecipientError),
    #[error("coefficient: {0}")]
    Coefficient(#[from] CoefficientError),
    #[error("base: {0}")]
    Base(#[from] BaseError),
    #[error("support: {0}")]
    Support(#[from] SupportError),
}

struct CoreSections {
    ledger: CompiledLedger,
    cells: Vec<StandingCell>,
    coefficients: BTreeMap<CellIdentity, CoefficientEvidence>,
    recipients: Vec<ResolvedCell>,
    base: CompiledBase,
}

fn frozen_inputs(parameters: &CheckedParameters) -> FrozenInputs {
    FrozenInputs {
        parameters: FrozenParameters {
            boundary: parameters.input().boundary,
            edition: parameters.input().edition.clone(),
            hop_limit: parameters.input().hop_limit.clone(),
            depth_mass: parameters.input().depth_mass.clone(),
        },
        constants: parameters.edition().constants.clone(),
    }
}

fn frozen_ledger(ledger: &CompiledLedger) -> FinalLedger {
    FinalLedger {
        counts: ledger.counts.iter().map(|(actor, count)| (actor.clone(), count.0)).collect(),
    }
}

fn frozen_base(base: &CompiledBase) -> BaseAllocation {
    BaseAllocation {
        boundary: base.boundary,
        edition: base.edition.clone(),
        rows: base
            .rows
            .iter()
            .map(|(actor, row)| {
                (
                    actor.clone(),
                    row.iter()
                        .map(|(target, entry)| {
                            (
                                target.clone(),
                                BaseEntry {
                                    score: entry.score.clone(),
                                },
                            )
                        })
                        .collect(),
                )
            })
            .collect(),
    }
}

fn common(causes: &PreparationCauses, numeric: &mut NumericContext, limits: Limits) -> Result<CoreSections, CompileError> {
    let ledger = compile_ledger(&causes.ledger, numeric, limits.clone())?;
    let last = causes.ledger.boundaries.last().ok_or(LedgerError::Boundary)?;
    let recipients = resolve_recipients(
        &causes.ledger.acts,
        last.parameters.input().boundary,
        &causes.destinations,
        &causes.anchors,
        limits.clone(),
    )?;
    let cells: Vec<_> = recipients.iter().map(|row| row.cell.clone()).collect();
    let mut coefficients = BTreeMap::new();
    for cell in &cells {
        let evidence = match coefficient(cell, limits.clone()) {
            Ok(value) => CoefficientEvidence::Exact(value),
            Err(CoefficientError::Irrational { radicand }) => CoefficientEvidence::Irrational { radicand },
            Err(error) => return Err(error.into()),
        };
        coefficients.insert(cell.identity.clone(), evidence);
    }
    let base = compile_base(
        &last.parameters,
        &causes.ledger.acts,
        &causes.destinations,
        &causes.anchors,
        limits,
    )?;
    Ok(CoreSections {
        ledger,
        cells,
        coefficients,
        recipients,
        base,
    })
}

/// Run the source's ordinary sequence under one borrowed preparation context.
/// The later facade creates that context once for this call and does not expose it.
/// # Errors
/// Refuses the first ledger, recipient, coefficient, base or support failure.
// Justified: This private root awaits the facade, which checks its causes and lends it the context; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::compiler::compile_ordinary"
    ),
    ret
)]
pub(crate) fn compile_ordinary(
    causes: &PreparationCauses,
    numeric: &mut NumericContext,
    limits: Limits,
    maximum_products: u64,
) -> Result<OrdinaryPrepared, CompileError> {
    let CoreSections {
        ledger,
        cells,
        coefficients,
        recipients,
        base,
    } = common(causes, numeric, limits.clone())?;
    let last = causes.ledger.boundaries.last().ok_or(LedgerError::Boundary)?;
    let support = support::compile_support(
        &last.parameters,
        &last.price,
        &ledger,
        &base,
        numeric,
        limits,
        maximum_products,
    )?;
    let frozen = FrozenState::new(
        Some(frozen_inputs(&last.parameters)),
        Some(last.price.wall().exact().into()),
        FrozenView {
            ledger: frozen_ledger(&ledger),
            base: frozen_base(&base),
            support: FrozenSupport {
                sources: support.sources.clone(),
                by_depth: support.by_depth.keys().copied().collect(),
                ranges: support.ranges.clone(),
            },
        },
    );
    Ok(Prepared {
        view: CompiledView {
            ledger,
            cells,
            coefficients,
            recipients,
            base,
            support,
        },
        frozen,
        last_price: last.price.clone(),
        floor: last.parameters.edition().floor,
    })
}

/// Run the source's compact sequence; visits, not composed pairs, exhaust its product limit.
/// # Errors
/// Refuses the first ledger, recipient, coefficient, base or support failure.
// Justified: This private root awaits the facade, which checks its causes and lends it the context; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::compiler::compile_compact"
    ),
    ret
)]
pub(crate) fn compile_compact(
    causes: &PreparationCauses,
    numeric: &mut NumericContext,
    limits: Limits,
    maximum_products: u64,
) -> Result<CompactPrepared, CompileError> {
    let CoreSections {
        ledger,
        cells,
        coefficients,
        recipients,
        base,
    } = common(causes, numeric, limits.clone())?;
    let last = causes.ledger.boundaries.last().ok_or(LedgerError::Boundary)?;
    let support = support::compact::compile_support(
        &last.parameters,
        &last.price,
        &ledger,
        &base,
        numeric,
        limits,
        maximum_products,
    )?;
    let frozen = CompactState::new(
        Some(frozen_inputs(&last.parameters)),
        Some(last.price.wall().exact().into()),
        CompactView {
            ledger: frozen_ledger(&ledger),
            base: frozen_base(&base),
            support: CompactSupport {
                sources: support.sources.clone(),
                ranges: support.ranges.clone(),
                depth: support.depth,
            },
        },
    );
    Ok(Prepared {
        view: CompiledView {
            ledger,
            cells,
            coefficients,
            recipients,
            base,
            support,
        },
        frozen,
        last_price: last.price.clone(),
        floor: last.parameters.edition().floor,
    })
}
