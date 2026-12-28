//! Check's exact numbers. No Evaluate operation is used here.

use std::cmp::Ordering;

use super::lend;
use crate::backend::{FaultClass, fault_class};
use crate::epoch::{
    account::Account,
    values::{Cause, Fault, FaultKind, Fraction, Place, Quantity, Value},
};
use nrz_cas::{
    Fault as NrzFault, FaultKind as NrzCause, Rational,
    limits::{Budget, BudgetKind},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Number(String);

impl Number {
    pub fn text(&self) -> &str {
        &self.0
    }

    pub fn into_fraction(self) -> Fraction {
        Fraction(self.0)
    }
}

fn decimal(bytes: &[u8]) -> bool {
    !bytes.is_empty() && (bytes.len() == 1 || bytes[0] != b'0') && bytes.iter().all(u8::is_ascii_digit)
}

fn well_formed(text: &str) -> bool {
    let (signed, denominator) = match text.split_once('/') {
        Some((numerator, denominator)) if !denominator.contains('/') => (numerator, Some(denominator)),
        Some(_) => return false,
        None => (text, None),
    };
    let numerator = match signed.strip_prefix('-') {
        Some(rest) if rest != "0" => rest,
        Some(_) => return false,
        None => signed,
    };
    decimal(numerator.as_bytes()) && denominator.is_none_or(|part| decimal(part.as_bytes()) && part != "0" && part != "1")
}

/// A refusal by nrz proves nothing against the caller, whose text and divisor were tested before.
/// `fault_class` names each code and changes no answer here (´arg:pnextract:remainder´).
pub(crate) fn failure(place: Place, account: &Account, fault: NrzFault, used: u64) -> Fault {
    let mut result = match fault.kind {
        NrzCause::Exhausted {
            budget: BudgetKind::Work,
            needed,
            ..
        } => account.out_of_work(place, needed, used),
        NrzCause::Exhausted {
            budget: BudgetKind::ComponentBits | BudgetKind::IntermediateBits | BudgetKind::LiteralBytes,
            ..
        } => account.fault(FaultKind::Unsupported, place, "size"),
        NrzCause::Invalid(_) | NrzCause::Exhausted { .. } => match fault_class(fault.kind) {
            FaultClass::InvalidPair | FaultClass::Invalid | FaultClass::Exhausted => {
                account.fault(FaultKind::BackendFailure, place, "nrz refusal")
            }
        },
    };
    result.cause = Cause::Nrz;
    result
}

fn print(
    place: Place,
    account: &mut Account,
    call: impl FnOnce(&mut Budget) -> Result<Rational, NrzFault>,
) -> Result<Number, Fault> {
    let loan = lend(account, |budget| call(budget)?.exact_string(budget))?;
    let text = loan.answer.map_err(|fault| failure(place, account, fault, loan.used))?;
    let bytes = u64::try_from(text.len()).map_err(|_| account.fault(FaultKind::Unsupported, place, "text length"))?;
    account.debit(0, bytes, 0)?;
    Ok(Number(text))
}

pub(crate) fn read(place: Place, text: &Fraction, account: &mut Account) -> Result<Number, Fault> {
    if !well_formed(&text.0) {
        return Err(account.fault(FaultKind::InvalidRequest, place, "spelling"));
    }
    if text.0.len() > 2470 {
        return Err(account.fault(FaultKind::Unsupported, place, "size"));
    }
    let canonical = print(place, account, |budget| Rational::parse(&text.0, budget))?;
    if canonical.0 != text.0 {
        return Err(account.fault(FaultKind::InvalidRequest, place, "spelling"));
    }
    Ok(canonical)
}

pub(crate) fn natural(place: Place, value: &Value, account: &Account) -> Result<u64, Fault> {
    if value.quantity != Quantity::Count {
        return Err(account.fault(FaultKind::InvalidRequest, place, "quantity"));
    }
    if !decimal(value.number.0.as_bytes()) {
        return Err(account.fault(FaultKind::InvalidRequest, place, "spelling"));
    }
    value
        .number
        .0
        .parse()
        .map_err(|_| account.fault(FaultKind::Unsupported, place, "size"))
}

pub(crate) fn sum(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    print(place, account, |budget| {
        Rational::parse(&a.0, budget)?.add(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn difference(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    print(place, account, |budget| {
        Rational::parse(&a.0, budget)?.sub(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn product(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    print(place, account, |budget| {
        Rational::parse(&a.0, budget)?.mul(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn quotient(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    if b.0 == "0" {
        return Err(account.fault(FaultKind::InvalidRequest, place, "nonzero divisor"));
    }
    print(place, account, |budget| {
        Rational::parse(&a.0, budget)?.div(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn negate(place: Place, a: &Number, account: &mut Account) -> Result<Number, Fault> {
    print(place, account, |budget| Rational::parse(&a.0, budget)?.negated(budget))
}

pub(crate) fn order(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Ordering, Fault> {
    let loan = lend(account, |budget| {
        Rational::parse(&a.0, budget)?.compare(&Rational::parse(&b.0, budget)?, budget)
    })?;
    loan.answer.map_err(|fault| failure(place, account, fault, loan.used))
}
