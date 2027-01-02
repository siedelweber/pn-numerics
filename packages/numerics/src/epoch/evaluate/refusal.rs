//! Refusals with their evidence (´conv:pnfirst:witness´), and the comparisons that a passing test shows as well
//! (´conv:pnfirst:comparisons´).

use crate::epoch::reason::Reason;
use std::cmp::Ordering;

use super::super::account::Account;
use super::super::arithmetic::producer;
use super::super::leaves::{Field, Leaf, at, place};
use super::super::values::Projection::Causes as Input;
use super::super::values::{
    ActField, Causes, Comparison, Fault, FaultKind, Incidence, Key, Operand, Place, Quantity, Relation, Shown, Support, Tested,
    Value, Verdict, Witness,
};
use super::request::act_field;

pub(super) fn position(index: usize) -> u32 {
    u32::try_from(index).expect("import accepts only offsets that fit in a place")
}

pub(super) fn positions(a: &mut Account, loc: Place, reason: Reason, i: usize, j: usize) -> Result<Fault, Fault> {
    let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
    show(a, fault, None, Shown::Positions(position(i.min(j)), position(i.max(j))))
}

pub(super) fn inside(a: &Account, mut fault: Fault, within: ActField) -> Fault {
    if let Some(w) = &mut fault.witness {
        w.within = Some(within);
    }
    a.at_stop(fault)
}

pub(super) fn key_stop(a: &mut Account, loc: Place, reason: Reason, key: &Key) -> Result<Fault, Fault> {
    let kind = match reason {
        Reason::FORM | Reason::NAME => FaultKind::Unsupported,
        _ => FaultKind::InvalidRequest,
    };
    let fault = a.fault(kind, loc, reason);
    let key = a.keep(key)?;
    show(a, fault, None, Shown::One(Operand::Key(key)))
}

pub(super) fn both(a: &mut Account, fault: Fault, expected: Operand, actual: Operand) -> Result<Fault, Fault> {
    show(
        a,
        fault,
        None,
        Shown::Both {
            expected: Some(expected),
            actual: Some(actual),
        },
    )
}

pub(super) fn compared(
    a: &mut Account,
    fault: Fault,
    actor: Option<&Key>,
    left: &Value,
    relation: Relation,
    right: &Value,
) -> Result<Fault, Fault> {
    a.row::<Comparison>()?;
    let test = tell(a, actor, left, relation, right, Verdict::Fail)?;
    show(a, fault, None, Shown::Compared(vec![test]))
}

pub(super) fn unequal(a: &mut Account, loc: Place, reason: Reason, actual: &Value, expected: &Value) -> Result<(), Fault> {
    let x = producer::read(loc, &actual.number, a)?;
    let y = producer::read(loc, &expected.number, a)?;
    let failed = match producer::order(loc, &x, &y, a)? {
        Ordering::Less => Relation::GreaterEqual,
        Ordering::Greater => Relation::LessEqual,
        Ordering::Equal => return Ok(()),
    };
    let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
    Err(compared(a, fault, None, actual, failed, expected)?)
}

pub(super) fn leg_stop(
    a: &mut Account,
    prior: bool,
    i: usize,
    leg: &Incidence,
    reason: Reason,
    target: Option<&Key>,
) -> Result<Fault, Fault> {
    let field = match reason {
        Reason::POSITION => act_field!(prior, "incidence.position"),
        Reason::NAME => act_field!(prior, "incidence.role"),
        Reason::ENDPOINT => act_field!(prior, "incidence.endpoint"),
        _ => act_field!(prior, "incidence"),
    };
    let kind = if reason == Reason::NAME {
        FaultKind::Unsupported
    } else {
        FaultKind::InvalidRequest
    };
    let fault = a.fault(kind, at(place(Input, field), i), reason);
    let leg = ActField::Leg(a.keep(leg)?);
    let shown = if let Some(key) = target {
        Shown::One(Operand::Key(a.keep(key)?))
    } else {
        Shown::Row
    };
    show(a, fault, Some(leg), shown)
}

pub(super) fn calculate<T>(
    a: &mut Account,
    operation: &'static str,
    column: &'static str,
    actor: Option<&Key>,
    calculate: impl FnOnce(&mut Account) -> Result<T, Fault>,
) -> Result<T, Fault> {
    calculate(a).or_else(|fault| Err(stopped(a, fault, operation, Some(column), actor)?))
}

/// The same for the sum of the shares and for a factor. Neither fills a field of the answer, so the step and the domain stand
/// alone (´conv:pnset:cost´).
pub(super) fn weigh<T>(
    a: &mut Account,
    operation: &'static str,
    domain: &Key,
    calculate: impl FnOnce(&mut Account) -> Result<T, Fault>,
) -> Result<T, Fault> {
    calculate(a).or_else(|fault| Err(stopped(a, fault, operation, None, Some(domain))?))
}

// Only a number that is too large shows the column and whose term it was (´tab:pnfirst:stops´).
fn stopped(
    a: &mut Account,
    fault: Fault,
    step: &'static str,
    column: Option<&'static str>,
    key: Option<&Key>,
) -> Result<Fault, Fault> {
    if !matches!(fault.reason, Reason::SIZE | Reason::TEXT_LENGTH | Reason::NONZERO_DIVISOR) {
        return Ok(fault);
    }
    let large = fault.reason == Reason::SIZE;
    let column = column.filter(|_| large);
    let term = key.filter(|_| large).map(|k| a.keep(k)).transpose()?;
    show(a, fault, None, Shown::Calculation { step, column, term })
}

pub(super) fn show(a: &mut Account, mut fault: Fault, within: Option<ActField>, shown: Shown) -> Result<Fault, Fault> {
    a.row::<Witness>()?;
    fault.witness = Some(Box::new(Witness { within, shown }));
    Ok(a.at_stop(fault))
}

pub(super) fn unit(q: &Quantity) -> Option<&Key> {
    match q {
        Quantity::Amount(k) | Quantity::AmountPerAct(k) => Some(k),
        _ => None,
    }
}

pub(super) fn value_failure(
    a: &mut Account,
    fault: Fault,
    value: &Value,
    quantity: &Quantity,
    date: &Key,
) -> Result<Fault, Fault> {
    let shown = match fault.reason {
        Reason::SPELLING => Shown::One(Operand::Number(a.keep(&value.number)?)),
        Reason::QUANTITY => {
            let left = Operand::Quantity(a.keep(quantity)?);
            let right = Operand::Quantity(a.keep(&value.quantity)?);
            return both(a, fault, left, right);
        }
        Reason::UNIT => {
            if let (Some(left), Some(right)) = (unit(quantity), unit(&value.quantity)) {
                let expected = Operand::Key(a.keep(left)?);
                let actual = Operand::Key(a.keep(right)?);
                return both(a, fault, expected, actual);
            }
            return Ok(fault);
        }
        Reason::USE | Reason::VINTAGE => {
            let key = if fault.reason == Reason::USE {
                &value.boundary
            } else {
                &value.vintage
            };
            let expected = Operand::Key(a.keep(date)?);
            let actual = Operand::Key(a.keep(key)?);
            return both(a, fault, expected, actual);
        }
        _ => return Ok(fault),
    };
    show(a, fault, None, shown)
}

pub(super) fn coordinate(a: &mut Account, family: &Key, name: &Key) -> Result<ActField, Fault> {
    Ok(ActField::Coordinate {
        family: a.keep(family)?,
        name: a.keep(name)?,
    })
}

pub(super) fn context(a: &mut Account, c: &Causes, leaf: &Leaf<'_>, fault: Fault) -> Result<Fault, Fault> {
    let Some(offset) = leaf.inner else { return Ok(fault) };
    if fault.witness.is_none() {
        return Ok(fault);
    }
    let Some(index) = leaf.place.row else { return Ok(fault) };
    let i = index as usize;
    a.visit()?;
    let acts = if leaf.prior_child() {
        &c.entering.prior
    } else {
        &c.entering.current
    };
    let act = &acts[i];
    let j = offset as usize;
    let within = match leaf.field {
        Field::LegRole(_) | Field::LegEndpoint(_) | Field::LegPosition(_) => ActField::Leg(a.keep(&act.incidence[j])?),
        Field::MandatoryName(_) | Field::MandatoryValue(_) => coordinate(a, &act.family, &act.mandatory[j].name)?,
        Field::ContextualName(_) | Field::ContextualValue(_) => coordinate(a, &act.family, &act.contextual[j].name)?,
        Field::ActReference(key) | Field::ProfileReference(key) => ActField::Reference {
            offset,
            key: a.keep(key)?,
        },
        _ => return Ok(fault),
    };
    Ok(inside(a, fault, within))
}

pub(super) fn evidence(account: &mut Account, left: &Value, right: &Value, verdict: Verdict) -> Result<Comparison, Fault> {
    tell(account, None, left, Relation::LessEqual, right, verdict)
}

pub(super) fn tell(
    account: &mut Account,
    actor: Option<&Key>,
    left: &Value,
    relation: Relation,
    right: &Value,
    verdict: Verdict,
) -> Result<Comparison, Fault> {
    let subject = actor.map(|key| account.keep(key)).transpose()?;
    let left = account.copy(left)?;
    let right = account.copy(right)?;
    Ok(Comparison::Tested(Tested {
        subject,
        left: Support::Exact(Box::new(left)),
        relation,
        right: Support::Exact(Box::new(right)),
        verdict,
    }))
}
