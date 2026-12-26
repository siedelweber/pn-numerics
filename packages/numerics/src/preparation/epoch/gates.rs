// SPDX-License-Identifier: AGPL-3.0-only
//! Solvency and the final gates of one candidate epoch, as numerical evidence under one allowance.
//! The consumer selects the schedule, binds the procedure and alone admits an epoch (´inv:meaning:caller-authority´).
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/admission/finalize.rs, blob 5f901e4dcd7239f4ddfb89eef5c3cdfd0406afc4, lines 30–48, 104–197 and 256–268.
//! The source's only observation span there stands on `admit`, which stays with the consumer; the gates carry none.
//! (´arg:pnepoch:final-gates´) (´def:pnepoch:stage-errors´)

use super::compiler::OrdinaryPrepared;
use crate::evidence::{legacy_input::ActId, solve::Bounds};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::collections::BTreeMap;

/// Own balance immediately before and after one complete act's single debit.
/// (´[PEERNETWORK-alg:design:admission]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Solvency {
    pub(crate) act: ActId,
    pub(crate) before: String,
    pub(crate) debit: String,
    pub(crate) after: String,
}

/// Boundary-frozen action stamps, act-weighted mean and output-only headroom.
/// (´[PEERNETWORK-alg:design:admission]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StampRound {
    pub(crate) precision: u32,
    pub(crate) stamps: BTreeMap<ActId, Bounds>,
    pub(crate) epoch: Bounds,
    pub(crate) headroom: Bounds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailedGate {
    OwnSolvency,
    IndividualSafety,
    EpochPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Comparison {
    IndividualSafety,
    EpochPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum GateError {
    #[error("incomplete gate evidence")]
    Evidence,
    #[error("failed comparison: {0:?}")]
    Failed(FailedGate),
    #[error("indecisive comparison: {0:?}")]
    Indecisive(Comparison),
    #[error("exact gate arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
}

/// The two values that the gates read from the effective schedule.
/// The consumer has selected that schedule and compared its wall, charge, numeraire and floor with the last binding.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Effective<'a> {
    pub(crate) wall: &'a str,
    pub(crate) policy_floor: &'a str,
}

/// The causes of one candidate. The consumer establishes that they belong together, because nothing here can.
/// `sequence` holds each act of the last binding once, in position order, and is `None` only without a binding.
/// The gates find an author without a balance or a range. An omitted or repeated act, a foreign schedule and a foreign solve pass unnoticed, and an omitted act takes its author's deficit out of the mean.
/// (´def:pnepoch:stage-causes´) (´inv:meaning:caller-authority´)
#[derive(Debug)]
pub(crate) struct GateOperands<'a> {
    pub(crate) prepared: &'a OrdinaryPrepared,
    pub(crate) sequence: Option<&'a [ActId]>,
    pub(crate) effective: Effective<'a>,
}

/// The two fields of one solved round that reach the stamps; the admitted procedures have several round types.
/// The consumer takes both from the same round of the procedure that it bound to this candidate, and supplies the rounds in solved order.
/// Each range has its lower end first. The gates do not compare the two ends, so a range with exchanged ends could pass.
pub(crate) struct SolvedRound<'a> {
    pub(crate) precision: u32,
    pub(crate) standing: &'a BTreeMap<String, Bounds>,
}

/// One allowance from the first debit to the last comparison.
/// (´def:pnepoch:allowances´)
#[derive(Debug)]
pub(crate) struct Gates<'a> {
    sequence: &'a [ActId],
    effective: Effective<'a>,
    budget: Budget,
    // Justified: The debits await the facade, which reads them before the branch for an empty epoch; remove when that reader arrives.
    #[allow(dead_code)]
    pub(crate) solvency: Vec<Solvency>,
}

impl<'a> Gates<'a> {
    /// Reconstruct and check each debit before the consumer handles an empty sequence.
    /// An author who cannot pay is refused earlier, by the ledger of the preparation, and the consumer translates that refusal.
    /// The source repeats the comparison here; no nonnegative balance fails it.
    /// (´arg:pnepoch:final-gates´)
    /// # Errors
    /// Refuses missing evidence, own insolvency or a bounded arithmetic fault.
    // Justified: This private root awaits the facade, which calls it after preparation; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn begin(causes: &GateOperands<'a>, limits: Limits) -> Result<Self, GateError> {
        let mut budget = Budget::new(limits)?;
        let sequence = causes.sequence.ok_or(GateError::Evidence)?;
        let solvency = solvency(causes.prepared, sequence, &mut budget)?;
        Ok(Self {
            sequence,
            effective: causes.effective,
            budget,
            solvency,
        })
    }

    /// Retain the supplied prefix through the first certain pass.
    /// The result is evidence about the supplied operands and admits nothing. The consumer keeps the whole solved evidence beside it.
    /// An epoch without acts has no mean and cannot pass here; the consumer branches before this call.
    /// (´arg:pnepoch:final-gates´) (´inv:meaning:caller-authority´)
    /// # Errors
    /// Refuses incomplete evidence, a failed gate, the last undecided comparison or arithmetic failure.
    // Justified: This private root awaits the facade, which calls it after binding the procedure; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn finish(mut self, rounds: &[SolvedRound<'_>]) -> Result<Vec<StampRound>, GateError> {
        let mut retained = Vec::new();
        let mut unresolved = Comparison::IndividualSafety;
        for round in rounds {
            let stamps = stamps(self.sequence, round, &self.effective, &mut self.budget)?;
            let result = verdict(&stamps, &self.effective, &mut self.budget)?;
            retained.push(stamps);
            if let Some(comparison) = result {
                unresolved = comparison;
            } else {
                return Ok(retained);
            }
        }
        Err(GateError::Indecisive(unresolved))
    }
}

fn solvency(prepared: &OrdinaryPrepared, sequence: &[ActId], b: &mut Budget) -> Result<Vec<Solvency>, GateError> {
    let ledger = &prepared.view.ledger;
    let charge = Rational::parse(prepared.last_price.price().exact(), b)?;
    let mut balances = BTreeMap::new();
    for (address, amount) in &ledger.balances {
        balances.insert(address.clone(), Rational::parse(amount.exact(), b)?);
    }
    // The compiled ledger is already post-debit. Undo exactly the current sequence's
    // debits to reconstruct the live pre-write check, never charge the result again.
    for act in sequence {
        let balance = balances.get_mut(&act.author).ok_or(GateError::Evidence)?;
        *balance = balance.add(&charge, b)?;
    }
    let mut result = Vec::new();
    for act in sequence {
        let balance = balances.get_mut(&act.author).ok_or(GateError::Evidence)?;
        if balance.compare(&charge, b)?.is_lt() {
            return Err(GateError::Failed(FailedGate::OwnSolvency));
        }
        let before = balance.exact_string(b)?;
        *balance = balance.sub(&charge, b)?;
        result.push(Solvency {
            act: act.clone(),
            before,
            debit: charge.exact_string(b)?,
            after: balance.exact_string(b)?,
        });
    }
    Ok(result)
}

fn bounds(lower: &Rational, upper: &Rational, b: &mut Budget) -> Result<Bounds, GateError> {
    Ok(Bounds {
        lower: lower.exact_string(b)?,
        upper: upper.exact_string(b)?,
    })
}

fn comparison(range: &Bounds, threshold: &str, b: &mut Budget) -> Result<Option<bool>, GateError> {
    let threshold = Rational::parse(threshold, b)?;
    let lower = Rational::parse(&range.lower, b)?;
    let upper = Rational::parse(&range.upper, b)?;
    if lower.compare(&threshold, b)?.is_ge() {
        Ok(Some(true))
    } else if upper.compare(&threshold, b)?.is_lt() {
        Ok(Some(false))
    } else {
        Ok(None)
    }
}

fn stamps(
    sequence: &[ActId],
    round: &SolvedRound<'_>,
    effective: &Effective<'_>,
    b: &mut Budget,
) -> Result<StampRound, GateError> {
    let mut stamps = BTreeMap::new();
    let mut lower = Rational::parse("0", b)?;
    let mut upper = lower.clone();
    for act in sequence {
        let range = round.standing.get(&act.author).ok_or(GateError::Evidence)?;
        lower = lower.add(&Rational::parse(&range.lower, b)?, b)?;
        upper = upper.add(&Rational::parse(&range.upper, b)?, b)?;
        stamps.insert(act.clone(), range.clone());
    }
    let count = Rational::parse(&sequence.len().to_string(), b)?;
    let policy = Rational::parse(effective.policy_floor, b)?.mul(&count, b)?;
    Ok(StampRound {
        precision: round.precision,
        stamps,
        epoch: bounds(&lower.div(&count, b)?, &upper.div(&count, b)?, b)?,
        headroom: bounds(&lower.sub(&policy, b)?, &upper.sub(&policy, b)?, b)?,
    })
}

fn verdict(round: &StampRound, effective: &Effective<'_>, b: &mut Budget) -> Result<Option<Comparison>, GateError> {
    let mut unresolved = None;
    for range in round.stamps.values() {
        match comparison(range, effective.wall, b)? {
            Some(false) => return Err(GateError::Failed(FailedGate::IndividualSafety)),
            None => unresolved = Some(Comparison::IndividualSafety),
            Some(true) => {}
        }
    }
    match comparison(&round.epoch, effective.policy_floor, b)? {
        Some(false) => return Err(GateError::Failed(FailedGate::EpochPolicy)),
        None if unresolved.is_none() => unresolved = Some(Comparison::EpochPolicy),
        _ => {}
    }
    Ok(unresolved)
}
