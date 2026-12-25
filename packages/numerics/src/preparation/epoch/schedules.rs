// SPDX-License-Identifier: AGPL-3.0-only
//! Private checked schedule declaration without admission or publication authority.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/admission.rs, blob b86a615172b8b62b0bc58fad52405a6ff375bc16, lines 34–276.
//! (´def:pnepoch:checked-inputs´) (´tab:pnepoch:functions´)

use super::values::positive;
use crate::{evidence::floor::Floor, exact::value::units::Numeraire};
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
    // Justified: This private reader awaits D5's controller and schedule stages; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn input(&self) -> &ScheduleInput {
        &self.input
    }
}
