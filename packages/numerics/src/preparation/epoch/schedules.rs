// SPDX-License-Identifier: AGPL-3.0-only
//! Checked schedule declaration and the numerical steps of a schedule, without admission or publication authority.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/admission.rs, blob b86a615172b8b62b0bc58fad52405a6ff375bc16, lines 34–276.
//! Source packages/epoch/src/schedules.rs, blob 6fd5bbc1004f6a3c6c1e5873e762eb3eb676ea1d, lines 38–47, 76–88, 106–127 and the numerical part of 147–206.
//! The source's observation spans there stand on the whole `evaluate` and `replay` of a record, which stay with the consumer; the steps here carry none.
//! (´def:pnepoch:checked-inputs´) (´tab:pnepoch:functions´) (´proposal:pnepoch:schedules´)

use super::{
    controller,
    values::{effective, positive},
};
use crate::{
    evidence::{
        floor::Floor,
        numerics::FloorComparison,
        ridge::{Inputs as RidgeInputs, Record as RidgeRecord, Wall as RidgeWall},
        solve::Procedure,
    },
    exact::value::units::Numeraire,
    legacy::bound::BoundProcedure,
    preparation::ridge::{self, CheckedRidge},
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ControllerParameters {
    pub(crate) absolute_cap: String,
    pub(crate) relative_cap: String,
    pub(crate) deadband: String,
    pub(crate) margin: String,
}

/// Initialization after the consumer checks missing fields and the lead; absence cannot be expressed here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InitializationInput {
    pub(crate) floor: Floor,
    pub(crate) wall: String,
    pub(crate) parameters: ControllerParameters,
    pub(crate) policy_floor: String,
    pub(crate) effective_boundary: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Delivery {
    // Justified: This variant awaits the consumer's projection through the facade; remove when that constructor arrives.
    #[allow(dead_code)]
    ExactRational,
    // Justified: This variant awaits the consumer's projection through the facade; remove when that constructor arrives.
    #[allow(dead_code)]
    Grid { quantum: String, maximum_error: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refinement {
    pub(crate) precision_bits: Vec<u32>,
    pub(crate) maximum_work: u64,
    pub(crate) maximum_replay_work: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScheduleInput {
    /// Checked by the consumer and kept as text, because a later stage compares the whole declaration.
    pub(crate) controller: String,
    pub(crate) announced_at: u64,
    pub(crate) initialization: InitializationInput,
    pub(crate) numeraire: Numeraire,
    pub(crate) delivery: Delivery,
    pub(crate) refinement: Refinement,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclarationCauses {
    pub(crate) input: ScheduleInput,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CheckedDeclaration {
    input: ScheduleInput,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum DeclarationError {
    #[error("invalid controller parameters")]
    Parameters,
    #[error("invalid initial wall or policy floor")]
    InitialWall,
    #[error("invalid rational delivery declaration")]
    Delivery,
    #[error("invalid finite refinement declaration")]
    Refinement,
    #[error("bounded exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

/// Check the declaration after the consumer's controller, missing-field and lead checks.
/// (´def:pnepoch:checked-inputs´)
/// # Errors
/// Returns the first numerical declaration refusal without constructing an admitted schedule.
// Justified: This private constructor awaits the facade, which calls it before the schedule stage; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn declare(causes: DeclarationCauses, limits: Limits) -> Result<CheckedDeclaration, DeclarationError> {
    let input = causes.input;
    let init = &input.initialization;
    let floor = init.floor;
    let wall = &init.wall;
    let parameters = &init.parameters;
    let policy = &init.policy_floor;
    let mut budget = Budget::new(limits)?;
    let one = Rational::parse("1", &mut budget)?;
    let wall = positive(wall, &mut budget, DeclarationError::InitialWall)?;
    let policy = positive(policy, &mut budget, DeclarationError::InitialWall)?;
    if policy.compare(&wall, &mut budget)? == Ordering::Less {
        return Err(DeclarationError::InitialWall);
    }
    if floor == Floor::RationalThreeThirtySevenths
        && wall.compare(&Rational::parse("3/37", &mut budget)?, &mut budget)? == Ordering::Less
    {
        return Err(DeclarationError::InitialWall);
    }
    positive(&parameters.absolute_cap, &mut budget, DeclarationError::Parameters)?;
    let relative = positive(&parameters.relative_cap, &mut budget, DeclarationError::Parameters)?;
    let deadband = Rational::parse(&parameters.deadband, &mut budget)?;
    let margin = positive(&parameters.margin, &mut budget, DeclarationError::Parameters)?;
    if relative.compare(&one, &mut budget)? != Ordering::Less
        || deadband.is_negative()
        || deadband.compare(&one, &mut budget)? != Ordering::Less
        || margin.compare(&one, &mut budget)? != Ordering::Greater
    {
        return Err(DeclarationError::Parameters);
    }
    if let Delivery::Grid { quantum, maximum_error } = &input.delivery {
        let quantum = positive(quantum, &mut budget, DeclarationError::Delivery)?;
        let maximum_error = positive(maximum_error, &mut budget, DeclarationError::Delivery)?;
        if maximum_error.compare(&quantum, &mut budget)?.is_lt() {
            return Err(DeclarationError::Delivery);
        }
        if !wall.div(&quantum, &mut budget)?.is_integer() {
            return Err(DeclarationError::Delivery);
        }
    }
    let refinement = &input.refinement;
    if refinement.precision_bits.is_empty()
        || refinement.precision_bits.contains(&0)
        || refinement.precision_bits.windows(2).any(|pair| pair[0] >= pair[1])
        || refinement.maximum_work == 0
        || refinement.maximum_replay_work == 0
    {
        return Err(DeclarationError::Refinement);
    }
    Ok(CheckedDeclaration { input })
}

impl CheckedDeclaration {
    pub(crate) fn input(&self) -> &ScheduleInput {
        &self.input
    }
}

/// One value of the effective schedule in numbers: no publication, and no permission to write at it.
/// (´proposal:pnepoch:schedules´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Effective {
    pub(crate) boundary: u64,
    pub(crate) wall: String,
    pub(crate) charge: String,
    pub(crate) numeraire: Numeraire,
    pub(crate) policy_floor: String,
}

/// Ridge evidence that has been replayed here.
/// The consumer supplies the evidence and hands this result back; it can neither read nor build the checked ridge inside.
/// (´proposal:pnepoch:schedules´)
#[derive(Debug)]
pub(crate) struct RidgeStep {
    checked: CheckedRidge,
}

/// Replay the ridge evidence in a step of its own, before the schedule begins.
/// A refused replay thus stays apart from a floor comparison that the replayed ridge leaves undecided.
/// (´proposal:pnepoch:schedules´) (´tab:pnepoch:confirmations´)
/// # Errors
/// Returns the refusal of the ridge replay unchanged.
// Justified: This private root awaits the facade, which calls it before a schedule with a ridge floor; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn replay_ridge(procedure: &Procedure, input: &RidgeInputs, record: &RidgeRecord) -> Result<RidgeStep, ridge::Error> {
    Ok(RidgeStep {
        checked: ridge::replay(procedure, input, record)?,
    })
}

/// Schedule refusals keep the source's distinctions; its shared admission refusal is split into the three that arise here.
/// (´def:pnepoch:stage-errors´)
#[derive(Debug, thiserror::Error)]
pub(crate) enum ScheduleError {
    #[error("original schedule evidence differs")]
    Evidence,
    #[error("invalid effective wall or policy")]
    ScheduleValidity,
    #[error("floor comparison remains undecided")]
    FloorUndecided,
    #[error("controller: {0}")]
    Controller(#[from] controller::ControllerError),
    #[error("ridge: {0}")]
    Ridge(#[from] ridge::Error),
    #[error("bounded exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

fn initial(
    declaration: &CheckedDeclaration,
    ridge: Option<&CheckedRidge>,
    budget: &mut Budget,
) -> Result<Effective, ScheduleError> {
    let input = declaration.input();
    let init = &input.initialization;
    if init.floor == Floor::RidgeImage {
        let checked = ridge.ok_or(ScheduleError::FloorUndecided)?;
        let comparison = ridge::compare(checked, &RidgeWall::Rational(init.wall.clone()), init.floor)?;
        match comparison.verdict {
            FloorComparison::Above | FloorComparison::Equal => {}
            FloorComparison::Below => return Err(ScheduleError::ScheduleValidity),
            FloorComparison::Indecisive => return Err(ScheduleError::FloorUndecided),
        }
    }
    effective(
        init.effective_boundary,
        &init.wall,
        &init.policy_floor,
        &input.numeraire,
        budget,
    )
}

/// One step: a completed epoch, the boundary at which its result takes effect, and an optional policy floor.
/// The consumer establishes what nothing here can see. Before each step it compares, as the source does (schedules.rs:129–145):
/// - the last marker of the epoch's prefix, and the announcing boundary, with the boundary of the current value;
/// - `effective_at` with the boundary after that one;
/// - the prefix's last price with wall, charge and numeraire of the current value;
/// - the beginning of the prefix with the whole prefix of the step before.
///
/// Of these the controller notices only a foreign numeraire. A skipped boundary, a last price with another wall and a foreign prefix pass unnoticed.
/// (´def:pnepoch:stage-causes´) (´inv:meaning:caller-authority´)
#[derive(Debug)]
pub(crate) struct ScheduleStep<'a> {
    pub(crate) prepared: &'a super::compiler::OrdinaryPrepared,
    pub(crate) bound: &'a BoundProcedure<'a>,
    pub(crate) search: &'a controller::InverseSearch,
    /// False for a candidate, which the controller refuses.
    pub(crate) completed: bool,
    /// The consumer's record of this step when it replays a schedule. It is replayed like a derived one.
    pub(crate) proposal: Option<&'a controller::Evidence>,
    pub(crate) effective_at: u64,
    /// Absence keeps the policy floor of the current value.
    pub(crate) policy_floor: Option<&'a str>,
}

/// What one step adds to the schedule.
/// The consumer makes the publication from it, with marker and announcement. When it replays, it compares the whole publication before it asks for the next step (schedules.rs:191–203).
/// (´proposal:pnepoch:schedules´)
#[derive(Debug)]
pub(crate) struct StepResult {
    // Justified: This value awaits the facade, which reads it for the publication; remove when that reader arrives.
    #[allow(dead_code)]
    pub(crate) effective: Effective,
    // Justified: This record awaits the facade, which reads it for the publication; remove when that reader arrives.
    #[allow(dead_code)]
    pub(crate) proposal: controller::Evidence,
}

/// The calculation of one schedule under one allowance, from the initial value through every step.
/// A step takes the stage and returns it only on success, so a refused stage can neither go on nor get its allowance back.
/// (´proposal:pnepoch:schedules´) (´def:pnepoch:allowances´)
#[derive(Debug)]
pub(crate) struct ScheduleStage<'a> {
    declaration: &'a CheckedDeclaration,
    ridge: Option<&'a RidgeStep>,
    budget: Budget,
    current: Effective,
}

impl<'a> ScheduleStage<'a> {
    /// Calculate the initial value, before the consumer compares anything of its record.
    /// `limits` is the allowance of the whole schedule. The controller of each step spends that of its own procedure instead.
    /// (´proposal:pnepoch:schedules´) (´tab:pnepoch:allowances´)
    /// # Errors
    /// Refuses a missing ridge, a wall below the floor or undecided against it, an invalid pair of wall and policy floor, or a spent allowance.
    // Justified: This private root awaits the facade, which calls it with the checked declaration; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn new(
        declaration: &'a CheckedDeclaration,
        ridge: Option<&'a RidgeStep>,
        limits: Limits,
    ) -> Result<Self, ScheduleError> {
        let mut budget = Budget::new(limits)?;
        let current = initial(declaration, ridge.map(|step| &step.checked), &mut budget)?;
        Ok(Self {
            declaration,
            ridge,
            budget,
            current,
        })
    }

    /// The initial value, or that of the last step.
    /// The consumer compares the initial one with its record, together with the declaration and the number of publications, before the first step (schedules.rs:156–158).
    /// Before every step it compares boundary, last price and prefix of the epoch with this value; `ScheduleStep` names each comparison.
    // Justified: This private reader awaits the facade, which compares the value before each step; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn current(&self) -> &Effective {
        &self.current
    }

    /// Replay the controller of one completed epoch, derived here or supplied, and derive the value that takes effect after it.
    /// (´proposal:pnepoch:schedules´)
    /// # Errors
    /// Refuses with the controller's refusal, a wall above its policy floor, a charge other than the burn image, or a spent allowance; no stage is returned.
    // Justified: This private root awaits the facade, which calls it between its comparisons; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn advance(mut self, step: &ScheduleStep<'a>) -> Result<(Self, StepResult), ScheduleError> {
        let question = controller::ControllerQuestion {
            prepared: step.prepared,
            bound: step.bound,
            declaration: self.declaration,
            search: step.search,
            ridge: self.ridge.map(|step| &step.checked),
            completed: step.completed,
        };
        let proposal = if let Some(record) = step.proposal {
            record.clone()
        } else {
            controller::evaluate(&question)?
        };
        let checked = controller::replay(&question, &proposal)?;
        let wall = checked
            .evidence()
            .controller
            .attempts
            .last()
            .and_then(|attempt| attempt.delivered.as_deref())
            .ok_or(ScheduleError::Evidence)?;
        let next = effective(
            step.effective_at,
            wall,
            step.policy_floor.unwrap_or(&self.current.policy_floor),
            &self.current.numeraire,
            &mut self.budget,
        )?;
        if checked.evidence().burn_image.as_deref() != Some(next.charge.as_str()) {
            return Err(ScheduleError::Evidence);
        }
        self.current = next.clone();
        Ok((
            self,
            StepResult {
                effective: next,
                proposal,
            },
        ))
    }
}
