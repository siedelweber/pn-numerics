// SPDX-License-Identifier: AGPL-3.0-only
//! Exact value helpers for the private epoch stages.
//! Source 69badaa8881ecde17785311f64be5332af2611aa: admission.rs blob b86a615172b8b62b0bc58fad52405a6ff375bc16, lines 261–267; ledger.rs blob f2dd878b0d98057161908a532e5cfa2117a3d0c0, lines 166–191; schedules.rs blob 6fd5bbc1004f6a3c6c1e5873e762eb3eb676ea1d, lines 90–104.
//! (´tab:pnepoch:functions´) (´def:pnepoch:checked-inputs´)

use super::{
    ledger::LedgerError,
    schedules::{DeclarationError, Effective, ScheduleError},
};
use crate::{
    evidence::numerics::{NumericContext, units::BurnAmount},
    exact::value::units::Numeraire,
};
use nrz_cas::{Rational, limits::Budget};
use std::collections::BTreeMap;

/// Source schedules.rs:90–104, blob 6fd5bbc1004f6a3c6c1e5873e762eb3eb676ea1d.
/// The wall and policy are one exact pair; a lower policy refuses before the charge is built.
/// (´tab:pnepoch:functions´) (´proposal:pnepoch:schedules´)
pub(crate) fn effective(
    boundary: u64,
    wall: &str,
    policy: &str,
    numeraire: &Numeraire,
    budget: &mut Budget,
) -> Result<Effective, ScheduleError> {
    let wall = Rational::parse(wall, budget)?;
    let policy = Rational::parse(policy, budget)?;
    if wall.is_negative() || wall.is_zero() || policy.compare(&wall, budget)?.is_lt() {
        return Err(ScheduleError::ScheduleValidity);
    }
    let charge = wall.mul(&Rational::parse(numeraire.amount().exact(), budget)?, budget)?;
    Ok(Effective {
        boundary,
        wall: wall.exact_string(budget)?,
        charge: charge.exact_string(budget)?,
        numeraire: numeraire.clone(),
        policy_floor: policy.exact_string(budget)?,
    })
}

pub(super) fn positive(source: &str, budget: &mut Budget, error: DeclarationError) -> Result<Rational, DeclarationError> {
    let value = Rational::parse(source, budget)?;
    if value.is_zero() || value.is_negative() {
        return Err(error);
    }
    Ok(value)
}

/// Source ledger.rs:166–191, blob f2dd878b0d98057161908a532e5cfa2117a3d0c0.
/// (´tab:pnepoch:functions´)
pub(super) fn add(
    values: &mut BTreeMap<String, Rational>,
    address: &str,
    spelling: &str,
    budget: &mut Budget,
) -> Result<(), LedgerError> {
    let value = Rational::parse(spelling, budget)?;
    let old = values.entry(address.to_owned()).or_insert(Rational::parse("0", budget)?);
    *old = old.add(&value, budget)?;
    Ok(())
}

pub(super) fn amounts(
    values: &BTreeMap<String, Rational>,
    unit: &str,
    numeric: &mut NumericContext,
    budget: &mut Budget,
) -> Result<BTreeMap<String, BurnAmount>, LedgerError> {
    values
        .iter()
        .map(|(address, value)| {
            let literal = numeric.literal(&value.exact_string(budget)?)?;
            Ok((address.clone(), numeric.burn(&literal, unit)?))
        })
        .collect()
}
