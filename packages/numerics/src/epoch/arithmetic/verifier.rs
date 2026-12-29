//! Check's exact numbers and its questions to nrz. No Evaluate operation is used here.

use std::cmp::Ordering;

use super::{lend, lend_question};
use crate::backend::{FaultClass, fault_class};
use crate::epoch::{
    account::Account,
    values::{Cause, Fault, FaultKind, Fraction, Goal, Node, Pair, Place, Projection, Quantity, Question, Value},
};
use nrz_cas::{
    Cas, Fault as NrzFault, FaultKind as NrzCause, Handle, Location, Rational, Reference,
    domain::{AmbientDomain, ContextDraft, HeaderDraft, RegionDraft, RegionExpr},
    enclosure::{
        CoordinateBound, EnclosureCertificate, EnclosureGoal, EnclosureLaw, EnclosureOutcome, EnclosureReport, EnclosureRequest,
        Interval, RefinementPolicy, UndecidedReason,
    },
    limits::{Budget, BudgetKind},
    proof::LemmaSchema,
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

/// Where a question stops, except for its two payments (´alg:pnfirst:admission-stop´).
const EXPRESSION: Place = Place {
    projection: Projection::Epoch,
    field: "Epoch.expression",
    row: None,
};

/// A fault of nrz, a mistake of this half, a stop that nrz names without a fault, or no answer at the last precision.
#[derive(Debug)]
pub(super) enum Stop {
    Nrz(NrzFault),
    Identity,
    Interrupted,
    Unsupported,
    Precision,
}

impl From<NrzFault> for Stop {
    fn from(fault: NrzFault) -> Self {
        Self::Nrz(fault)
    }
}

fn identity(account: &Account) -> Fault {
    account.fault(FaultKind::BackendFailure, EXPRESSION, "identity")
}

/// An empty node list stops before the visits are paid and a wrong link only after them (´alg:pnfirst:admission-stop´).
pub(super) fn admit<T>(
    question: &Question,
    account: &mut Account,
    inside: impl FnOnce(&mut Cas, &EnclosureRequest, &[RefinementPolicy; 3], &mut Budget) -> Result<T, Stop>,
) -> Result<T, Fault> {
    if question.nodes.is_empty() {
        return Err(identity(account));
    }
    let visits = question.pairs.len() + question.nodes.len();
    account.debit(0, 0, u64::try_from(visits).map_err(|_| identity(account))?)?;
    let loan = lend_question(account, |cas, budget| {
        let request = build(cas, question, budget)?;
        let policies = [16, 32, 64].map(|precision| RefinementPolicy {
            version: 1,
            precision,
            grid_ceiling: 4096,
            rounds: 1,
            reduction_ceiling: 4,
            term_ceiling: 4096,
            checking_work: 0,
        });
        inside(cas, &request, &policies, budget)
    })?;
    loan.answer.map_err(|stop| match stop {
        Stop::Nrz(fault) => failure(EXPRESSION, account, fault, loan.used),
        Stop::Identity => identity(account),
        Stop::Interrupted => account.fault(FaultKind::Interrupted, EXPRESSION, "nrz refusal"),
        Stop::Unsupported => Fault {
            cause: Cause::Nrz,
            ..account.fault(FaultKind::Unsupported, EXPRESSION, "nrz refusal")
        },
        Stop::Precision => account.fault(FaultKind::PrecisionExhausted(64), EXPRESSION, "precision"),
    })
}

fn real() -> Sort {
    Sort::Value(AtomicSort::Scalar(Field::Real))
}

/// First the context, then each variable with its pair, then the nodes and last the goal (´alg:pnfirst:admission´).
fn build(cas: &mut Cas, question: &Question, budget: &mut Budget) -> Result<EnclosureRequest, Stop> {
    let mut environment = Environment::default();
    for index in 0..question.pairs.len() {
        let key = format!("x{index}");
        environment.declarations.push(Declaration {
            display_name: key.clone(),
            key,
            sort: real(),
        });
    }
    let scope = [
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
    let [header, _, context]: [Handle; 3] = cas.admit(&scope, budget)?.try_into().map_err(|_| Stop::Identity)?;
    let mut coordinates = Vec::new();
    for (index, pair) in question.pairs.iter().enumerate() {
        let coordinate = term(cas, &header, Operator::Free(format!("x{index}")), Vec::new(), budget)?;
        let lower = Rational::parse(&pair.lower.0, budget)?;
        let upper = Rational::parse(&pair.upper.0, budget)?;
        coordinates.push(CoordinateBound {
            coordinate,
            interval: Interval::new(lower, upper, budget)?,
        });
    }
    let mut earlier = Vec::new();
    for node in &question.nodes {
        let handle = translate(cas, &header, &coordinates, &earlier, node, budget)?;
        earlier.push(handle);
    }
    let target = earlier.pop().ok_or(Stop::Identity)?;
    let goal = match &question.goal {
        Goal::Width => EnclosureGoal::Width,
        Goal::LessThan(value) => EnclosureGoal::LessThan(Rational::parse(&value.0, budget)?),
    };
    Ok(EnclosureRequest {
        target,
        context,
        coordinates,
        goal,
    })
}

fn term(cas: &mut Cas, header: &Handle, operator: Operator, operands: Vec<Handle>, budget: &mut Budget) -> Result<Handle, Stop> {
    let draft = Draft::Expression(ExpressionDraft {
        space: None,
        operator,
        sort: real(),
        header: Reference::Existing(header.clone()),
        scope: Vec::new(),
        binding: None,
        operands: operands.into_iter().map(Reference::Existing).collect(),
    });
    cas.admit(&[draft], budget)?.pop().ok_or(Stop::Identity)
}

fn literal(cas: &mut Cas, header: &Handle, text: &str, budget: &mut Budget) -> Result<Handle, Stop> {
    let value = Rational::parse(text, budget)?;
    term(cas, header, Operator::Rational(value), Vec::new(), budget)
}

/// Operands are read from left to right, so a base is tested before its exponent is inserted
/// (´alg:pnfirst:admission-stop´). An inserted exponent gets no number (´alg:pnfirst:admission´).
fn translate(
    cas: &mut Cas,
    header: &Handle,
    coordinates: &[CoordinateBound],
    earlier: &[Handle],
    node: &Node,
    budget: &mut Budget,
) -> Result<Handle, Stop> {
    let get = |index: u32| earlier.get(index as usize).cloned().ok_or(Stop::Identity);
    let (operator, operands) = match node {
        Node::Literal(value) => return literal(cas, header, &value.0, budget),
        Node::Variable(index) => {
            let bound = coordinates.get(*index as usize).ok_or(Stop::Identity)?;
            return Ok(bound.coordinate.clone());
        }
        Node::Add(row) => (Operator::Add, vec![get(row.left)?, get(row.right)?]),
        Node::Subtract(row) => (Operator::Sub, vec![get(row.minuend)?, get(row.subtrahend)?]),
        Node::Multiply(row) => (Operator::Mul, vec![get(row.left)?, get(row.right)?]),
        Node::Divide(row) => (Operator::Div, vec![get(row.dividend)?, get(row.divisor)?]),
        Node::Negate(x) => (Operator::Neg, vec![get(*x)?]),
        Node::Logarithm(x) => (Operator::NaturalLog, vec![get(*x)?]),
        Node::Exponential(x) => (Operator::Exponential, vec![get(*x)?]),
        Node::Sigmoid(x) => (Operator::Sigmoid, vec![get(*x)?]),
        Node::Tanh(x) => (Operator::Tanh, vec![get(*x)?]),
        Node::SquareRoot(x) => (
            Operator::GeneralPower(Branch::StrictReal),
            vec![get(*x)?, literal(cas, header, "1/2", budget)?],
        ),
        Node::PositivePower(row) => (
            Operator::PositivePower,
            vec![get(row.base)?, literal(cas, header, &row.exponent.0, budget)?],
        ),
    };
    term(cas, header, operator, operands, budget)
}

/// Both ends leave the store together. If their one debit is refused, neither is kept (´alg:pnfirst:questions´).
pub(super) fn ask(question: &Question, account: &mut Account) -> Result<(Pair, Option<bool>), Fault> {
    let (ends, holds) = admit(question, account, |cas, request, policies, budget| {
        for policy in policies {
            let result = cas.enclose(request, *policy, budget, &mut |_| false);
            if let Some(answer) = read_report(question, request, policy, result, budget)? {
                return Ok(answer);
            }
        }
        Err(Stop::Precision)
    })?;
    account.text(ends.lower.0.len() + ends.upper.0.len())?;
    Ok((ends, holds))
}

/// Read the rows of (´tab:pnfirst:round´) from top to bottom. No answer calls for the next precision.
pub(super) fn read_report(
    question: &Question,
    request: &EnclosureRequest,
    policy: &RefinementPolicy,
    result: Result<EnclosureReport, NrzFault>,
    budget: &mut Budget,
) -> Result<Option<(Pair, Option<bool>)>, Stop> {
    use EnclosureOutcome::{Bound, Exhausted, Interrupted, Proved, Refuted, Undecided, Unsupported};
    let report = result?;
    if let Some(fault) = report.resource_fault {
        return Err(Stop::Nrz(fault));
    }
    let checked = match (report.outcome, report.checked) {
        (Interrupted, _) => return Err(Stop::Interrupted),
        (Unsupported, _) => return Err(Stop::Unsupported),
        (Undecided(UndecidedReason::DomainBoundary), None) => return Ok(None),
        (Exhausted, _) | (_, None) => return Err(Stop::Identity),
        (Bound | Proved | Refuted | Undecided(_), Some(checked)) => checked,
    };
    if checked.request() != request || report.completed_rounds != 1 {
        return Err(Stop::Identity);
    }
    let interval = checked.interval();
    let tolerance = Rational::parse(&format!("1/{}", 1_u128 << policy.precision), budget)?;
    let narrow = interval.width(budget)?.compare(&tolerance, budget)?.is_le();
    if report.precision_met != narrow {
        return Err(Stop::Identity);
    }
    if !judge_certificate(question, policy, checked.certificate(), checked.formal_schemas(), budget)? {
        return Err(Stop::Identity);
    }
    let holds = match &request.goal {
        EnclosureGoal::Width if narrow => None,
        EnclosureGoal::Width => return Ok(None),
        EnclosureGoal::LessThan(threshold) => {
            if interval.upper().compare(threshold, budget)?.is_lt() {
                Some(true)
            } else if interval.lower().compare(threshold, budget)?.is_ge() {
                Some(false)
            } else {
                return Ok(None);
            }
        }
        EnclosureGoal::AtMost(_) | EnclosureGoal::Equal(_) => return Err(Stop::Identity),
    };
    let ends = Pair {
        lower: Fraction(interval.lower().exact_string(budget)?),
        upper: Fraction(interval.upper().exact_string(budget)?),
    };
    Ok(Some((ends, holds)))
}

/// The names between the first schema and the last are not compared (´tab:pnfirst:round´).
pub(super) fn judge_certificate(
    question: &Question,
    policy: &RefinementPolicy,
    certificate: &EnclosureCertificate,
    schemas: &[LemmaSchema],
    budget: &mut Budget,
) -> Result<bool, Stop> {
    let (law, name) = target_law(question, budget)?;
    Ok(certificate.grid <= policy.grid_ceiling
        && certificate.presentation == policy.precision + 2
        && certificate.version == 1
        && certificate.law == law
        && schemas.iter().all(|schema| schema.version == 1)
        && schemas.first().is_some_and(|schema| schema.name == LAWS[0].1)
        && schemas.last().is_some_and(|schema| schema.name == name))
}

/// The rows of (´tab:pnextract:law-reach´) that a question can reach, in the same order.
const LAWS: [(EnclosureLaw, &str); 7] = [
    (EnclosureLaw::RationalInclusion, "enclosure.rational-inclusion"),
    (EnclosureLaw::RootGrid, "enclosure.root-grid"),
    (EnclosureLaw::LogAtanh, "enclosure.log-atanh"),
    (EnclosureLaw::ExpTaylor, "enclosure.exp-taylor"),
    (EnclosureLaw::SigmoidCompose, "enclosure.sigmoid-compose"),
    (EnclosureLaw::TanhCompose, "enclosure.tanh-compose"),
    (EnclosureLaw::PositivePower, "enclosure.positive-power"),
];

/// The law follows from the rows as asked. nrz has already compared its certificate with the admitted terms, so
/// those would confirm a wrong translation too. The rank of a node is the lowest row of `LAWS` at or below it.
/// A node that the target does not reach leaves the last rank alone (´tab:pnextract:law-reach´).
fn target_law(question: &Question, budget: &mut Budget) -> Result<(EnclosureLaw, &'static str), Stop> {
    let mut ranks: Vec<usize> = Vec::new();
    for node in &question.nodes {
        budget.work(1, Location::new("law of a question"))?;
        let below = |index: u32| ranks.get(index as usize).copied().ok_or(Stop::Identity);
        let rank = match node {
            Node::Literal(_) | Node::Variable(_) => 0,
            Node::Add(row) => below(row.left)?.max(below(row.right)?),
            Node::Subtract(row) => below(row.minuend)?.max(below(row.subtrahend)?),
            Node::Multiply(row) => below(row.left)?.max(below(row.right)?),
            Node::Divide(row) => below(row.dividend)?.max(below(row.divisor)?),
            Node::Negate(x) => below(*x)?,
            Node::SquareRoot(x) => below(*x)?.max(1),
            Node::Logarithm(x) => below(*x)?.max(2),
            Node::Exponential(x) => below(*x)?.max(3),
            Node::Sigmoid(x) => below(*x)?.max(4),
            Node::Tanh(x) => below(*x)?.max(5),
            Node::PositivePower(row) => below(row.base)?.max(6),
        };
        ranks.push(rank);
    }
    ranks.pop().map(|rank| LAWS[rank]).ok_or(Stop::Identity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{
        account::Usage,
        values::{Operation, Power},
    };

    /// Claim: A missing base stops the question before its exponent spends anything (´alg:pnfirst:admission-stop´).
    /// Evidence: A negation of itself inserts nothing, so it fixes what the context alone costs. A root and a power of
    /// themselves have to spend exactly as much. An exponent that is read or inserted first adds to that.
    /// ´claim:pnfirst:missing-base-spends-only-the-context´
    /// ´test:unit:missing-base-spends-only-the-context´
    #[test]
    fn missing_base_spends_only_the_context() {
        let used = |node| {
            let mut account = Account::new(
                Operation::Check,
                Usage {
                    work: 1_000_000,
                    ..Usage::default()
                },
            );
            let question = Question {
                pairs: vec![],
                nodes: vec![node],
                goal: Goal::Width,
            };
            let fault = admit(&question, &mut account, |_, _, _, _| Ok(())).unwrap_err();
            assert_eq!(fault.predicate, "identity");
            fault.child_work
        };
        let context = used(Node::Negate(0));
        assert!(context > 0);
        assert_eq!(used(Node::SquareRoot(0)), context);
        assert_eq!(
            used(Node::PositivePower(Power {
                base: 0,
                exponent: Fraction("3/2".into()),
            })),
            context
        );
    }

    /// Claim: Only the nodes at or below the target choose the law (´tab:pnextract:law-reach´), and two equal ends are
    /// both paid (´alg:pnfirst:questions´).
    /// Evidence: The target negates ln 1. Its own row alone would ask for rational inclusion, and the unused power for
    /// the law of a power. Either would end the question. The answer is zero at both ends and costs two bytes.
    /// ´claim:pnfirst:reachable-check-law´
    /// ´test:unit:reachable-check-law´
    #[test]
    fn reachable_check_law() {
        let mut account = Account::new(
            Operation::Check,
            Usage {
                work: 10_000_000,
                storage: 2,
                ..Usage::default()
            },
        );
        let question = Question {
            pairs: vec![],
            nodes: vec![
                Node::Literal(Fraction("1".into())),
                Node::PositivePower(Power {
                    base: 0,
                    exponent: Fraction("2".into()),
                }),
                Node::Logarithm(0),
                Node::Negate(2),
            ],
            goal: Goal::Width,
        };
        let (ends, holds) = ask(&question, &mut account).unwrap();
        assert_eq!((ends.lower.0.as_str(), ends.upper.0.as_str(), holds), ("0", "0", None));
        assert_eq!(account.usage().storage, 2);
    }
}
