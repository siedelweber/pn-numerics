//! Enclose a supplied frozen base entry without replacing its exact terms.
//! Source: `packages/epoch/src/real_base.rs` at 69badaa8, blob 3e56fb0b1d277e1a703bc573f73769179708fbc2, AGPL-3.0-only.
//! (´tab:pnmap:held-source´)

use crate::{
    evidence::{
        legacy_input::{BaseEntry, BaseScore},
        primitive::{Attachment, Goal, Node, PrimitiveRecord, Query},
    },
    legacy::bound::{BoundProcedure, ProcedureError},
};

/// Exact entries stay exact; held entries retain their original association and checked evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Evaluation {
    pub original: BaseEntry,
    pub primitive: Option<PrimitiveRecord>,
}

/// Resolve one frozen base entry through the scalar adapter.
/// (´[PEERNETWORK-alg:design:base]´)
/// # Errors
/// Refuses an absent entry, unavailable declaration or failed scalar request.
// Justified: This private B entry waits for the mixed-epoch caller; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::real_base::evaluate"
    ),
    ret
)]
pub(crate) fn evaluate(
    bound: &BoundProcedure<'_>,
    source: &str,
    target: &str,
    interrupt_at: Option<u64>,
) -> Result<Evaluation, ProcedureError> {
    run(bound, source, target, None, interrupt_at)
}

/// Rebuild the query from the frozen entry before checking supplied evidence.
/// (´tab:pnmap:held-source´)
/// # Errors
/// Refuses an absent or exact entry, changed scope and invalid scalar evidence.
// Justified: This private B entry waits for the mixed-epoch caller; remove when that caller arrives.
#[allow(dead_code)]
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::real_base::replay"
    ),
    ret
)]
pub(crate) fn replay(
    bound: &BoundProcedure<'_>,
    source: &str,
    target: &str,
    attachment: &Attachment,
    interrupt_at: Option<u64>,
) -> Result<Evaluation, ProcedureError> {
    run(bound, source, target, Some(attachment), interrupt_at)
}

fn run(
    bound: &BoundProcedure<'_>,
    source: &str,
    target: &str,
    attachment: Option<&Attachment>,
    interrupt_at: Option<u64>,
) -> Result<Evaluation, ProcedureError> {
    bound.preflight()?;
    let (state, procedure) = bound.inputs();
    let original = state
        .view()
        .base
        .rows
        .get(source)
        .and_then(|row| row.get(target))
        .ok_or(ProcedureError::BaseEntry)?
        .clone();
    let BaseScore::Held { exact_part, terms } = &original.score else {
        if attachment.is_some() {
            return Err(ProcedureError::BaseEntry);
        }
        return Ok(Evaluation {
            original,
            primitive: None,
        });
    };
    let mut nodes = vec![Node::Rational(exact_part.clone())];
    let mut sum = 0;
    for term in terms {
        let radicand = nodes.len();
        nodes.push(Node::Rational(term.radicand.clone()));
        nodes.push(Node::SquareRoot(radicand));
        nodes.push(Node::Rational(term.domain_factor.clone()));
        nodes.push(Node::Multiply(radicand + 1, radicand + 2));
        nodes.push(Node::Add(sum, radicand + 3));
        sum = radicand + 4;
    }
    let query = Query {
        coordinates: Vec::new(),
        nodes,
        target: sum,
        goal: Goal::Width,
    };
    let evidence = if let Some(attachment) = attachment {
        super::replay(procedure, &query, attachment, interrupt_at)?
    } else {
        super::evaluate(procedure, &query, interrupt_at)?
    };
    let precision = procedure
        .enclosure
        .as_ref()
        .ok_or(ProcedureError::Unsupported)?
        .refinement
        .precision;
    Ok(Evaluation {
        original,
        primitive: Some(PrimitiveRecord {
            query,
            precision,
            evidence,
        }),
    })
}
