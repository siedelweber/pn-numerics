//! Evaluate's exact numbers. No Check operation is used here.

use std::cmp::Ordering;

use super::lend;
use crate::backend::{FaultClass, fault_class};
use crate::epoch::{
    account::Account,
    values::{Cause, Fault, FaultKind, Fraction, Place, Quantity, Value},
};
use nrz_cas::{Fault as NrzFault, FaultKind as NrzCause, Rational, limits::BudgetKind};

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

fn malformed(place: Place, account: &Account) -> Fault {
    account.fault(FaultKind::InvalidRequest, place, "spelling")
}

fn digits(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit) && (bytes.len() == 1 || bytes[0] != b'0')
}

fn grammar(text: &str) -> bool {
    let mut parts = text.split('/');
    let Some(signed) = parts.next() else {
        return false;
    };
    let Some(numerator) = signed.strip_prefix('-') else {
        return grammar_unsigned(signed, parts);
    };
    numerator != "0" && grammar_unsigned(numerator, parts)
}

fn grammar_unsigned<'a>(numerator: &str, mut parts: impl Iterator<Item = &'a str>) -> bool {
    if !digits(numerator) {
        return false;
    }
    match (parts.next(), parts.next()) {
        (None, None) => true,
        (Some(denominator), None) => digits(denominator) && denominator != "0" && denominator != "1",
        _ => false,
    }
}

/// Grammar and divisor are tested before nrz is asked, so no code of nrz blames the caller.
/// `fault_class` names each code and changes no answer here (´arg:pnextract:remainder´).
pub(crate) fn nrz_fault(place: Place, account: &Account, fault: NrzFault, used: u64) -> Fault {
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

fn exact(
    place: Place,
    account: &mut Account,
    call: impl FnOnce(&mut nrz_cas::limits::Budget) -> Result<Rational, NrzFault>,
) -> Result<Number, Fault> {
    let loan = lend(account, |budget| call(budget)?.exact_string(budget))?;
    let text = loan.answer.map_err(|fault| nrz_fault(place, account, fault, loan.used))?;
    account.debit(
        0,
        u64::try_from(text.len()).map_err(|_| account.fault(FaultKind::Unsupported, place, "text length"))?,
        0,
    )?;
    Ok(Number(text))
}

pub(crate) fn read(place: Place, text: &Fraction, account: &mut Account) -> Result<Number, Fault> {
    if !grammar(&text.0) {
        return Err(malformed(place, account));
    }
    if text.0.len() > 2470 {
        return Err(account.fault(FaultKind::Unsupported, place, "size"));
    }
    let number = exact(place, account, |budget| Rational::parse(&text.0, budget))?;
    if number.0 != text.0 {
        return Err(malformed(place, account));
    }
    Ok(number)
}

pub(crate) fn natural(place: Place, value: &Value, account: &Account) -> Result<u64, Fault> {
    if value.quantity != Quantity::Count {
        return Err(account.fault(FaultKind::InvalidRequest, place, "quantity"));
    }
    if !digits(&value.number.0) {
        return Err(account.fault(FaultKind::InvalidRequest, place, "spelling"));
    }
    value
        .number
        .0
        .parse()
        .map_err(|_| account.fault(FaultKind::Unsupported, place, "size"))
}

pub(crate) fn sum(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    exact(place, account, |budget| {
        Rational::parse(&a.0, budget)?.add(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn difference(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    exact(place, account, |budget| {
        Rational::parse(&a.0, budget)?.sub(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn product(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    exact(place, account, |budget| {
        Rational::parse(&a.0, budget)?.mul(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn quotient(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Number, Fault> {
    if b.0 == "0" {
        return Err(account.fault(FaultKind::InvalidRequest, place, "nonzero divisor"));
    }
    exact(place, account, |budget| {
        Rational::parse(&a.0, budget)?.div(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn negate(place: Place, a: &Number, account: &mut Account) -> Result<Number, Fault> {
    exact(place, account, |budget| Rational::parse(&a.0, budget)?.negated(budget))
}

pub(crate) fn order(place: Place, a: &Number, b: &Number, account: &mut Account) -> Result<Ordering, Fault> {
    let loan = lend(account, |budget| {
        Rational::parse(&a.0, budget)?.compare(&Rational::parse(&b.0, budget)?, budget)
    })?;
    loan.answer.map_err(|fault| nrz_fault(place, account, fault, loan.used))
}
