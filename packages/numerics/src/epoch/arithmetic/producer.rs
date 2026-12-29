//! Evaluate's half of Arithmetic: exact numbers first, then questions (´dec:pninside:arithmetic´).
//! No Check operation is used here.

use std::cmp::Ordering;

use super::{lend, lend_question};
use crate::backend::{FaultClass, fault_class};
use crate::epoch::{
    account::Account,
    values::{Cause, Fault, FaultKind, Fraction, Goal, Node, Place, Projection, Quantity, Question, Value},
};
use nrz_cas::{
    Cas, Fault as NrzFault, FaultKind as NrzCause, Handle, Rational, Reference,
    domain::{AmbientDomain, ContextDraft, HeaderDraft, RegionDraft, RegionExpr},
    enclosure::{CoordinateBound, EnclosureGoal, EnclosureRequest, Interval, RefinementPolicy},
    limits::{Budget, BudgetKind},
    syntax::{AtomicSort, Branch, Declaration, Draft, Environment, ExpressionDraft, Field, Operator, Sort},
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

/// No code of nrz blames the caller. An exact call tests grammar and divisor before it asks nrz.
/// A question leaves its divisors to nrz, which checks the whole expression (´tab:pnfirst:round´).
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

const EXPRESSION: Place = Place {
    projection: Projection::Epoch,
    field: "Epoch.expression",
    row: None,
};

/// Why a question ends without an answer: a fault of nrz or a stop of this half's own
/// (´alg:pnfirst:admission-stop´).
#[derive(Debug)]
pub(super) enum Stop {
    Refused(NrzFault),
    Identity,
}

impl From<NrzFault> for Stop {
    fn from(fault: NrzFault) -> Self {
        Self::Refused(fault)
    }
}

impl Stop {
    fn into_fault(self, account: &Account, used: u64) -> Fault {
        match self {
            Self::Refused(fault) => nrz_fault(EXPRESSION, account, fault, used),
            Self::Identity => account.fault(FaultKind::BackendFailure, EXPRESSION, "identity"),
        }
    }
}

fn policy(precision: u32) -> RefinementPolicy {
    RefinementPolicy {
        version: 1,
        precision,
        grid_ceiling: 4096,
        rounds: 1,
        reduction_ceiling: 4,
        term_ceiling: 4096,
        checking_work: 0,
    }
}

/// What is admitted so far. `bounds` has one entry for each pair and `nodes` one for each row, so a link
/// is the index of its handle. An inserted exponent enters neither (´alg:pnfirst:admission´).
struct Builder<'a> {
    store: &'a mut Cas,
    header: Handle,
    budget: &'a mut Budget,
    bounds: Vec<CoordinateBound>,
    nodes: Vec<Handle>,
}

fn real() -> Sort {
    Sort::Value(AtomicSort::Scalar(Field::Real))
}

impl Builder<'_> {
    fn term(&mut self, operator: Operator, inputs: Vec<Handle>) -> Result<Handle, Stop> {
        let draft = Draft::Expression(ExpressionDraft {
            space: None,
            operator,
            sort: real(),
            header: Reference::Existing(self.header.clone()),
            scope: Vec::new(),
            binding: None,
            operands: inputs.into_iter().map(Reference::Existing).collect(),
        });
        self.store.admit(&[draft], self.budget)?.pop().ok_or(Stop::Identity)
    }

    fn literal(&mut self, text: &str) -> Result<Handle, Stop> {
        let value = Rational::parse(text, self.budget)?;
        self.term(Operator::Rational(value), vec![])
    }

    /// In each row the links stand before an inserted exponent, so a wrong one stops the question before
    /// anything is admitted for the row (´alg:pnfirst:admission-stop´).
    fn node(&mut self, node: &Node) -> Result<Handle, Stop> {
        let get = |i: u32| self.nodes.get(i as usize).cloned().ok_or(Stop::Identity);
        let (operator, inputs) = match node {
            Node::Literal(value) => return self.literal(&value.0),
            Node::Variable(i) => {
                return self
                    .bounds
                    .get(*i as usize)
                    .map(|b| b.coordinate.clone())
                    .ok_or(Stop::Identity);
            }
            Node::Add(s) => (Operator::Add, vec![get(s.left)?, get(s.right)?]),
            Node::Subtract(d) => (Operator::Sub, vec![get(d.minuend)?, get(d.subtrahend)?]),
            Node::Multiply(p) => (Operator::Mul, vec![get(p.left)?, get(p.right)?]),
            Node::Divide(q) => (Operator::Div, vec![get(q.dividend)?, get(q.divisor)?]),
            Node::Negate(i) => (Operator::Neg, vec![get(*i)?]),
            Node::Logarithm(i) => (Operator::NaturalLog, vec![get(*i)?]),
            Node::Exponential(i) => (Operator::Exponential, vec![get(*i)?]),
            Node::Sigmoid(i) => (Operator::Sigmoid, vec![get(*i)?]),
            Node::Tanh(i) => (Operator::Tanh, vec![get(*i)?]),
            Node::SquareRoot(i) => (
                Operator::GeneralPower(Branch::StrictReal),
                vec![get(*i)?, self.literal("1/2")?],
            ),
            Node::PositivePower(p) => (Operator::PositivePower, vec![get(p.base)?, self.literal(&p.exponent.0)?]),
        };
        self.term(operator, inputs)
    }
}

/// A wrong link is found only at its row, so every earlier refusal comes first (´alg:pnfirst:admission-stop´).
fn request(question: &Question, store: &mut Cas, budget: &mut Budget) -> Result<EnclosureRequest, Stop> {
    let mut environment = Environment::default();
    for index in 0..question.pairs.len() {
        let key = format!("x{index}");
        environment.declarations.push(Declaration {
            display_name: key.clone(),
            key,
            sort: real(),
        });
    }
    let drafts = [
        Draft::Header(HeaderDraft::Core(environment)),
        Draft::Region(RegionDraft {
            header: Reference::Local(0),
            scope: Vec::new(),
            ambient: AmbientDomain::Assignments,
            expression: RegionExpr::Ambient,
        }),
        Draft::Context(ContextDraft::Root {
            header: Reference::Local(0),
            admissible: Reference::Local(1),
            assumptions: Vec::new(),
        }),
    ];
    let [header, _, context]: [Handle; 3] = store.admit(&drafts, budget)?.try_into().map_err(|_| Stop::Identity)?;
    let mut builder = Builder {
        store,
        header,
        budget,
        bounds: Vec::with_capacity(question.pairs.len()),
        nodes: Vec::with_capacity(question.nodes.len()),
    };
    for (index, pair) in question.pairs.iter().enumerate() {
        let coordinate = builder.term(Operator::Free(format!("x{index}")), vec![])?;
        let lower = Rational::parse(&pair.lower.0, builder.budget)?;
        let upper = Rational::parse(&pair.upper.0, builder.budget)?;
        let interval = Interval::new(lower, upper, builder.budget)?;
        builder.bounds.push(CoordinateBound { coordinate, interval });
    }
    for node in &question.nodes {
        let handle = builder.node(node)?;
        builder.nodes.push(handle);
    }
    let target = builder.nodes.pop().ok_or(Stop::Identity)?;
    let goal = match &question.goal {
        Goal::Width => EnclosureGoal::Width,
        Goal::LessThan(t) => EnclosureGoal::LessThan(Rational::parse(&t.0, builder.budget)?),
    };
    Ok(EnclosureRequest {
        target,
        context,
        coordinates: builder.bounds,
        goal,
    })
}

/// Admit once and keep the loan open for the three policies (´alg:pnfirst:admission´).
pub(super) fn admit<T>(
    question: &Question,
    account: &mut Account,
    inside: impl FnOnce(&mut Cas, &EnclosureRequest, &[RefinementPolicy; 3], &mut Budget) -> Result<T, Stop>,
) -> Result<T, Fault> {
    if question.nodes.is_empty() {
        return Err(Stop::Identity.into_fault(account, 0));
    }
    let visits = question.pairs.len().saturating_add(question.nodes.len());
    account.debit(0, 0, u64::try_from(visits).unwrap_or(u64::MAX))?;
    let loan = lend_question(account, |store, budget| {
        let request = request(question, store, budget)?;
        inside(store, &request, &[16, 32, 64].map(policy), budget)
    })?;
    loan.answer.map_err(|stop| stop.into_fault(account, loan.used))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{
        account::Usage,
        values::{Operation, Power},
    };

    fn ample(storage: u64) -> Account {
        let limits = Usage {
            work: 100_000_000,
            storage,
            ..Usage::default()
        };
        Account::new(Operation::Evaluate, limits)
    }

    /// Claim: A missing base stops before either exponent is parsed.
    /// Evidence: The admitted prefix alone fixes the spend. An eager half or explicit exponent
    /// spends more, and a scan of all links before admission spends less.
    /// (´alg:pnfirst:admission-stop´) ´claim:pnfirst:producer-links´
    /// ´test:unit:missing-base-precedes-exponent´
    #[test]
    fn missing_base_precedes_exponent() {
        let mut question = Question {
            pairs: vec![],
            nodes: vec![Node::Literal(Fraction("9".into()))],
            goal: Goal::Width,
        };
        let mut prefix = ample(0);
        admit(&question, &mut prefix, |_, _, _, _| Ok(())).unwrap();
        for node in [
            Node::SquareRoot(1),
            Node::PositivePower(Power {
                base: 1,
                exponent: Fraction("3/4".into()),
            }),
        ] {
            question.nodes.truncate(1);
            question.nodes.push(node);
            let mut account = ample(0);
            let fault = admit(&question, &mut account, |_, _, _, _| Ok(())).unwrap_err();
            assert_eq!(fault.predicate, "identity");
            assert_eq!(fault.spent.work, prefix.usage().work + 1);
        }
    }
}
