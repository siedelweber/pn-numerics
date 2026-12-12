//! Projected rational proposals and the frozen conserved map's residual certificate.
//! (´tab:pnlegacy:source´) (´tab:pnlegacy:functions´)
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/epoch/src/conserved.rs`, blob `8e18a407c85588c0c16697b2ae6ca02fe15ce582`; selected functions in (´tab:pnlegacy:functions´).
//! (´[PEERNETWORK-alg:design:residual]´)

mod arithmetic;
pub(crate) mod bounded;
pub(crate) mod compact;
pub(crate) mod driver;
mod map;
pub(crate) mod memoized;
pub(crate) mod prepared;
mod prepared_map;
mod residual;
pub(crate) mod verification;

use crate::evidence::{
    conserved::MapRecord,
    solve::{Bounds, Precision, Procedure},
};
use crate::legacy::bound::BoundProcedure;
use nrz_cas::{Rational, limits::Budget};
use std::collections::BTreeMap;

/// A refusal never constitutes a standing or convergence verdict.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("conserved solve declaration or frozen scope refused")]
    Scope,
    #[error("applied transport: {0}")]
    Applied(#[from] crate::preparation::transport::applied::Error),
    #[error("mandatory replay Work differs from the independently measured count")]
    ReplayWork,
    #[error("map evidence or endpoint composition refused")]
    Map,
    #[error("residual bound refused")]
    Residual,
    #[error("residual radius refused")]
    Radius,
    #[error("procedure: {0}")]
    Procedure(#[from] crate::legacy::bound::ProcedureError),
    #[error("primitive: {0}")]
    Primitive(#[from] crate::preparation::Error),
    #[error("transport: {0}")]
    Transport(#[from] crate::evidence::transport::KernelError),
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("frozen constants: {0}")]
    Input(#[from] crate::legacy::InputError),
    #[error("accepted fence: {0}")]
    Fence(#[from] crate::legacy::fence::Error),
    #[error("records: {0}")]
    Records(#[from] crate::evidence::solve::RecordError),
}

fn policy(procedure: &Procedure, precision: u32, remaining: u64) -> Result<Procedure, Error> {
    let mut next = procedure.clone();
    next.maximum_work = remaining;
    next.precision = Precision::AbsoluteWidthBits(vec![precision]);
    let declared = next.enclosure.as_mut().ok_or(Error::Scope)?;
    declared.refinement.precision = precision;
    declared.operation.work = declared.operation.work.min(remaining);
    Ok(next)
}

fn hull(bound: &BoundProcedure<'_>) -> BTreeMap<String, Bounds> {
    bound
        .inputs()
        .0
        .view()
        .support
        .ranges
        .iter()
        .map(|(actor, range)| {
            (
                actor.clone(),
                Bounds {
                    lower: range.minimum.clone(),
                    upper: range.maximum.clone(),
                },
            )
        })
        .collect()
}

fn image(
    output: &[nrz_cas::enclosure::Interval],
    actors: &[String],
    budget: &mut Budget,
) -> Result<BTreeMap<String, Bounds>, Error> {
    actors
        .iter()
        .zip(output)
        .map(|(actor, range)| {
            Ok((
                actor.clone(),
                Bounds {
                    lower: range.lower().exact_string(budget)?,
                    upper: range.upper().exact_string(budget)?,
                },
            ))
        })
        .collect()
}

fn point_in_hull(point: &BTreeMap<String, String>, bounds: &BTreeMap<String, Bounds>, budget: &mut Budget) -> Result<(), Error> {
    if point.keys().ne(bounds.keys()) {
        return Err(Error::Scope);
    }
    for (actor, value) in point {
        let value = Rational::parse(value, budget)?;
        let range = &bounds[actor];
        if value.compare(&Rational::parse(&range.lower, budget)?, budget)?.is_lt()
            || value.compare(&Rational::parse(&range.upper, budget)?, budget)?.is_gt()
        {
            return Err(Error::Scope);
        }
    }
    Ok(())
}

/// Evaluate the frozen map at one rational point with a new evaluation-local session.
/// A point-map record alone neither selects a rung nor certifies standing.
/// (´[PEERNETWORK-alg:design:solve]´)
/// # Errors
/// Refuses scope, unsupported premises, exhausted limits and incomplete scalar evidence.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "legacy::conserved::evaluate_map"
    ),
    ret
)]
// Justified: The point-map root awaits the consumer-owned high-level facade; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn evaluate_map(
    bound: &BoundProcedure<'_>,
    rung: &str,
    point: &BTreeMap<String, String>,
    precision: u32,
) -> Result<MapRecord, Error> {
    bound.preflight()?;
    map::run(bound, rung, point, precision, bound.inputs().1.maximum_solve_work, None)
}

/// Rebuild every scalar question and transport factor from the original frozen package.
/// (´[PEERNETWORK-alg:design:residual]´)
/// # Errors
/// Refuses changed points, premises, factor joins or endpoint compositions.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "legacy::conserved::replay_map"
    ),
    ret
)]
// Justified: The point-map replay root awaits the consumer-owned high-level facade; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn replay_map(bound: &BoundProcedure<'_>, record: &MapRecord) -> Result<MapRecord, Error> {
    bound.preflight()?;
    map::run(
        bound,
        &record.rung,
        &record.point,
        record.precision,
        bound.inputs().1.maximum_replay_work,
        Some(record),
    )
}

/// Execute every declared precision with deterministic proposals and one residual map.
/// (´[PEERNETWORK-alg:design:solve]´)
/// # Errors
/// Refuses an unproved fence, malformed schedule, exhausted attempt or unavailable map.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "legacy::conserved::solve"
    ),
    ret
)]
// Justified: The solve root awaits the consumer-owned high-level facade; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn solve(
    bound: &BoundProcedure<'_>,
    accepted: &crate::legacy::fence::Search,
) -> Result<crate::evidence::conserved::SolveRecord, Error> {
    let mut result = driver::run(
        bound,
        &accepted.evidence,
        accepted.selected.as_deref().ok_or(Error::Scope)?,
        None,
    )?;
    let checked = driver::run(
        bound,
        &result.fence,
        &result.rounds.first().ok_or(Error::Scope)?.certified.rung,
        Some(&result),
    )?;
    result.replay_work = checked.work;
    Ok(result)
}

/// Replay the frozen map scopes and independently reconstruct each residual and radius.
/// (´[PEERNETWORK-alg:design:residual]´)
/// # Errors
/// Refuses changed candidates, scalar evidence, residuals, radii or recorded intersections.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "legacy::conserved::replay"
    ),
    ret
)]
// Justified: The solve replay root awaits the consumer-owned high-level facade; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn replay(
    bound: &BoundProcedure<'_>,
    supplied: &crate::evidence::conserved::SolveRecord,
) -> Result<crate::evidence::conserved::SolveRecord, Error> {
    let rung = &supplied.rounds.first().ok_or(Error::Scope)?.certified.rung;
    let checked = driver::run(bound, &supplied.fence, rung, Some(supplied))?;
    if checked.work != supplied.replay_work {
        return Err(Error::ReplayWork);
    }
    Ok(checked)
}
