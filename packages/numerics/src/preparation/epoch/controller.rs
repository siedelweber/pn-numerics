// SPDX-License-Identifier: AGPL-3.0-only
//! Controller of one completed epoch: fence, inverse, delivered wall and burn image as evidence that can be replayed.
//! The consumer selects the subject, binds the procedure and knows which epoch is completed (´inv:meaning:caller-authority´).
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/controller.rs, blob ffff0acee1127f69dc8d1a159e2fda061cf2ad00, lines 14–220.
//! (´tab:pnepoch:functions´) (´def:pnepoch:stage-causes´)

use super::{
    compiler::OrdinaryPrepared,
    schedules::{CheckedDeclaration, Delivery, ScheduleInput},
};
use crate::{
    evidence::{
        controller::{self, Inputs, Record, Stage, Verdict},
        primitive::Range,
        solve::{Precision, Procedure},
    },
    legacy::{bound::BoundProcedure, fence},
    preparation::{self, ridge::CheckedRidge},
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

/// Finite inverse search supplied with the checked declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InverseSearch {
    pub(crate) bracket: Range,
    pub(crate) stopping_width: String,
    pub(crate) maximum_steps: u64,
}

/// The causes of one controller proposal.
/// This stage compares the frozen input behind `bound` with that of `prepared`, numeraire and floor of the declaration with `prepared`, and its margin with `bound`.
/// It cannot see whether declaration and search are those of the schedule, whether `prepared` is the epoch that precedes the next wall, or whether that epoch is completed. The consumer establishes this.
/// (´def:pnepoch:stage-causes´) (´inv:meaning:caller-authority´)
#[derive(Debug)]
pub(crate) struct ControllerQuestion<'a> {
    pub(crate) prepared: &'a OrdinaryPrepared,
    pub(crate) bound: &'a BoundProcedure<'a>,
    pub(crate) declaration: &'a CheckedDeclaration,
    pub(crate) search: &'a InverseSearch,
    /// Needed only where the declared floor is the ridge image.
    pub(crate) ridge: Option<&'a CheckedRidge>,
    /// False for a candidate, which refuses once its fence has been prepared.
    pub(crate) completed: bool,
}

/// The declaration and search of the question, and what follows from them; replay compares every field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Evidence {
    pub(crate) declaration: ScheduleInput,
    pub(crate) search: InverseSearch,
    pub(crate) fence: fence::Search,
    pub(crate) controller: Record,
    pub(crate) burn_image: Option<String>,
}

/// Only independent replay constructs this checked numerical proposal.
#[derive(Debug)]
pub(crate) struct CheckedProposal {
    evidence: Evidence,
}

impl CheckedProposal {
    pub(crate) fn evidence(&self) -> &Evidence {
        &self.evidence
    }
}

/// A stopped or changed controller retains its own cause, before schedule interpretation.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ControllerError {
    #[error("controller evidence or original subject differs")]
    Evidence,
    #[error("no accepted fence rung")]
    NoAcceptedRung,
    #[error("rational delivery is not certified")]
    Delivery,
    #[error("undecided controller comparison: {0:?}")]
    Undecided(Stage),
    #[error("frozen fence: {0}")]
    Fence(#[from] fence::Error),
    #[error("controller kernel: {0}")]
    Kernel(#[from] preparation::controller::Error),
    #[error("bounded exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

fn inputs(question: &ControllerQuestion<'_>, fence: &fence::Search) -> Result<(Procedure, Inputs), ControllerError> {
    // Source order: a defective fence refuses before a candidate or a foreign subject does.
    let (prepared_fence, hull) = fence::prepare(question.bound)?;
    if question.prepared.frozen != *question.bound.inputs().0 || !question.completed {
        return Err(ControllerError::Evidence);
    }
    let declaration = question.declaration.input();
    let init = &declaration.initialization;
    let parameters = &init.parameters;
    let floor = init.floor;
    let procedure = question.bound.inputs().1;
    let mut budget = Budget::new(
        procedure
            .enclosure
            .as_ref()
            .ok_or(ControllerError::Evidence)?
            .operation
            .clone(),
    )?;
    let price = &question.prepared.last_price;
    if price.numeraire() != &declaration.numeraire
        || Rational::parse(&procedure.margin, &mut budget)? != Rational::parse(&parameters.margin, &mut budget)?
        || question.prepared.floor != floor
    {
        return Err(ControllerError::Evidence);
    }
    let accepted = fence.selected.as_ref().ok_or(ControllerError::NoAcceptedRung)?;
    let charter = procedure.grid.first().ok_or(ControllerError::Evidence)?;
    let cumulative = Rational::parse(&prepared_fence.input.cumulative_tilt, &mut budget)?
        .mul(&Rational::parse(charter, &mut budget)?, &mut budget)?
        .exact_string(&mut budget)?;
    let mut policy = procedure.clone();
    policy.precision = Precision::AbsoluteWidthBits(declaration.refinement.precision_bits.clone());
    policy
        .enclosure
        .as_mut()
        .ok_or(ControllerError::Evidence)?
        .refinement
        .precision = *declaration
        .refinement
        .precision_bits
        .first()
        .ok_or(ControllerError::Evidence)?;
    let input = Inputs {
        width: prepared_fence.input.width,
        empty_live_domain: hull.is_empty(),
        accepted_rung: accepted.clone(),
        cumulative_tilt: cumulative,
        bleed_squared: prepared_fence.input.bleed_squared,
        previous: price.wall().exact().into(),
        floor,
        absolute_cap: parameters.absolute_cap.clone(),
        relative_cap: parameters.relative_cap.clone(),
        deadband: parameters.deadband.clone(),
        bracket: question.search.bracket.clone(),
        stopping_width: question.search.stopping_width.clone(),
        maximum_steps: question.search.maximum_steps,
        maximum_work: declaration.refinement.maximum_work,
        maximum_replay_work: declaration.refinement.maximum_replay_work,
        delivery: match &declaration.delivery {
            Delivery::ExactRational => controller::Delivery::ExactRational,
            Delivery::Grid { quantum, maximum_error } => controller::Delivery::Grid {
                quantum: quantum.clone(),
                maximum_error: maximum_error.clone(),
            },
        },
    };
    Ok((policy, input))
}

/// Without a delivered wall there is no burn image, whatever the enclosure; a delivered wall without an enclosure refuses.
/// (´tab:pnepoch:additional´)
pub(crate) fn image(
    operation: Option<&Limits>,
    declaration: &CheckedDeclaration,
    delivered: Option<&str>,
) -> Result<Option<String>, ControllerError> {
    let Some(wall) = delivered else {
        return Ok(None);
    };
    let mut budget = Budget::new(operation.ok_or(ControllerError::Evidence)?.clone())?;
    Ok(Some(
        Rational::parse(wall, &mut budget)?
            .mul(
                &Rational::parse(declaration.input().numeraire.amount().exact(), &mut budget)?,
                &mut budget,
            )?
            .exact_string(&mut budget)?,
    ))
}

/// Derive a controller proposal from a completed prepared epoch.
/// (´proposal:pnepoch:schedules´)
/// An undecided comparison is no error here: the record names its stage and has no burn image.
/// # Errors
/// Refuses a defective fence, a candidate, a foreign subject or declaration, a fence without an accepted rung, or a failure of the kernel.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::controller::evaluate"
    ),
    ret
)]
pub(crate) fn evaluate(question: &ControllerQuestion<'_>) -> Result<Evidence, ControllerError> {
    let fence = fence::search(question.bound, None)?;
    let (policy, input) = inputs(question, &fence)?;
    let controller = preparation::controller::evaluate(&policy, &input, question.ridge)?;
    let burn_image = image(
        policy.enclosure.as_ref().map(|enclosure| &enclosure.operation),
        question.declaration,
        controller
            .record
            .attempts
            .last()
            .and_then(|attempt| attempt.delivered.as_deref()),
    )?;
    Ok(Evidence {
        declaration: question.declaration.input().clone(),
        search: question.search.clone(),
        fence,
        controller: controller.record,
        burn_image,
    })
}

/// Independently check the frozen question, inverse and delivered wall.
/// (´proposal:pnepoch:schedules´)
/// # Errors
/// Refuses as `evaluate` does, and also altered evidence, an undecided comparison by the stage of its last attempt, and an uncertified delivery.
#[tracing::instrument(
    name = "sig:design:epoch",
    fields(
        execution_owner = "PNNUMERICS",
        claim_owner = "PEERNETWORK",
        claim_label = "sig:design:epoch",
        source_item = "preparation::epoch::controller::replay"
    ),
    ret
)]
pub(crate) fn replay(question: &ControllerQuestion<'_>, evidence: &Evidence) -> Result<CheckedProposal, ControllerError> {
    if evidence.declaration != *question.declaration.input()
        || evidence.search != *question.search
        || evidence.fence != fence::search(question.bound, None)?
    {
        return Err(ControllerError::Evidence);
    }
    let (policy, input) = inputs(question, &evidence.fence)?;
    let checked = preparation::controller::replay(&policy, &input, question.ridge, &evidence.controller)?;
    if image(
        policy.enclosure.as_ref().map(|enclosure| &enclosure.operation),
        question.declaration,
        checked
            .record
            .attempts
            .last()
            .and_then(|attempt| attempt.delivered.as_deref()),
    )? != evidence.burn_image
    {
        return Err(ControllerError::Evidence);
    }
    match checked.record.verdict {
        Verdict::Delivered => Ok(CheckedProposal {
            evidence: evidence.clone(),
        }),
        Verdict::Indecisive => Err(ControllerError::Undecided(
            checked
                .record
                .attempts
                .last()
                .and_then(|attempt| attempt.stopped_at)
                .unwrap_or(Stage::Delivery),
        )),
        Verdict::DeliveryRefused => Err(ControllerError::Delivery),
    }
}
