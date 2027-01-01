//! Check's exact numbers and its questions to nrz. No Evaluate operation is used here.
//! The trial asks for a root at each weight that is not plain and for one activation at each clamped coordinate
//! (´alg:pnwidth:bases´), (´alg:pnwidth:tilt´).

use crate::epoch::reason::Reason;
use std::cmp::Ordering;

use super::{FaultClass, fault_class};
use super::{Permit, lend, lend_question, lend_wide};
use crate::epoch::{
    account::Account,
    leaves::place,
    values::{Fault, FaultKind, Fraction, Goal, Node, Origin, Pair, Place, Projection, Quantity, Question, Value},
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
    /// A paid copy of a text that Check has proved or writes itself. `read` would open a loan to test it once more
    /// (´tab:pnfirst:charges´).
    pub fn paid(text: &str, account: &mut Account) -> Result<Self, Fault> {
        account.text(text.len())?;
        Ok(Self(text.into()))
    }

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

/// The same scratch serves every wide call in sequence (´tab:pnwidth:wide´).
pub(crate) fn reserve_wide(account: &mut Account) -> Result<Permit, Fault> {
    Permit::reserve(account, 1_048_576)
}

/// Both operands and the spare capacity of the printed answer belong to the loan (´alg:pnwidth:wide´). So the text is
/// cut to its length there, and only this length is paid afterwards (´dec:pnfirst:charges´).
fn wide_number(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
    operation: fn(&Rational, &Rational, &mut Budget) -> Result<Rational, NrzFault>,
) -> Result<Number, Fault> {
    let loan = lend_wide(permit, account, |budget| {
        let left = Rational::parse(a.text(), budget)?;
        let right = Rational::parse(b.text(), budget)?;
        let text = operation(&left, &right, budget)?.exact_string(budget)?;
        Ok(text.into_boxed_str())
    })?;
    let text = loan.answer.map_err(|fault| failure(place, account, fault, loan.used))?;
    account.text(text.len())?;
    Ok(Number(text.into_string()))
}

pub(crate) fn wide_sum(place: Place, a: &Number, b: &Number, permit: &Permit, account: &mut Account) -> Result<Number, Fault> {
    wide_number(place, a, b, permit, account, Rational::add)
}

pub(crate) fn wide_difference(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    wide_number(place, a, b, permit, account, Rational::sub)
}

pub(crate) fn wide_product(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    wide_number(place, a, b, permit, account, Rational::mul)
}

/// A zero divisor stops before the loan, as in the ordinary quotient, and is no refusal by nrz (´tab:pnfirst:stops´).
pub(crate) fn wide_quotient(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    if b.text() == "0" {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::NONZERO_DIVISOR));
    }
    wide_number(place, a, b, permit, account, Rational::div)
}

pub(crate) fn wide_order(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Ordering, Fault> {
    let loan = lend_wide(permit, account, |budget| {
        let left = Rational::parse(a.text(), budget)?;
        let right = Rational::parse(b.text(), budget)?;
        left.compare(&right, budget)
    })?;
    loan.answer.map_err(|fault| failure(place, account, fault, loan.used))
}

// Decimal expansion of 2⁴⁰⁹⁶. A canonical component has no leading zeros (´alg:pnwidth:fits´).
const BOUND: &str = concat!(
    "10443888814131525066917527107166243825799642490473837803842334832839539079715574568488268119349975583408",
    "90106714439262837987573438185793607263236087851365277945956976543709998340361590134383718314428070011855",
    "94622637631883939771274567233468434458661749680790870580370407128404874011860911446797778359802900668693",
    "89768817877859469056301902609405995794534328234693030266964430590250159723998677142155416938355598852914",
    "86318237914434496734087811872639496475100189041349008417061675093668333850551032972088269550769983616369",
    "41193301521379682583718809183365675122131849284636812555022599830041234478486259567449219461702380650591",
    "32456108257318353800876086221028342701976982023131690176780066751954850799216364193702853751247840149071",
    "59135459982790513399611551794271106831134090584272884279791554849782954323534517065223269061394905987693",
    "00212296339568778287894844061600741294567491982305057164237715481632138063104590291613692670834285644073",
    "04478999719017814657634732238502672530598997959960907994692017746248177184498674556592501783290704731194",
    "33165550807568221846571746373296884912819520317457002440926616910874148385078411929804522981857338977648",
    "103126085903001302413467189726673216491511131602920781738033436090243804708340403154190336",
);

fn below_bound(digits: &str, account: &mut Account) -> Result<bool, Fault> {
    account.order(1, digits.len().max(BOUND.len()))?;
    Ok((digits.len(), digits) < (BOUND.len(), BOUND))
}

/// Both comparisons are due even when the first one rules the number out (´alg:pnwidth:fits´).
pub(crate) fn fits(number: &Number, account: &mut Account) -> Result<bool, Fault> {
    let text = number.text();
    account.order(1, text.len())?;
    let magnitude = text.strip_prefix('-').unwrap_or(text);
    let (top, bottom) = magnitude.split_once('/').unwrap_or((magnitude, "1"));
    let numerator = below_bound(top, account)?;
    let denominator = below_bound(bottom, account)?;
    Ok(numerator && denominator)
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
        } => account.fault(FaultKind::Unsupported, place, Reason::SIZE),
        NrzCause::Invalid(_) | NrzCause::Exhausted { .. } => match fault_class(fault.kind) {
            FaultClass::InvalidPair | FaultClass::Invalid | FaultClass::Exhausted => {
                account.fault(FaultKind::BackendFailure, place, Reason::BACKEND_REFUSAL)
            }
        },
    };
    result.origin = Origin::Backend;
    result
}

fn print(
    place: Place,
    account: &mut Account,
    call: impl FnOnce(&mut Budget) -> Result<Rational, NrzFault>,
) -> Result<Number, Fault> {
    let loan = lend(account, |budget| call(budget)?.exact_string(budget))?;
    let text = loan.answer.map_err(|fault| failure(place, account, fault, loan.used))?;
    let bytes = u64::try_from(text.len()).map_err(|_| account.fault(FaultKind::Unsupported, place, Reason::TEXT_LENGTH))?;
    account.debit(0, bytes, 0)?;
    Ok(Number(text))
}

pub(crate) fn read(place: Place, text: &Fraction, account: &mut Account) -> Result<Number, Fault> {
    if !well_formed(&text.0) {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::SPELLING));
    }
    if text.0.len() > 2470 {
        return Err(account.fault(FaultKind::Unsupported, place, Reason::SIZE));
    }
    let canonical = print(place, account, |budget| Rational::parse(&text.0, budget))?;
    if canonical.0 != text.0 {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::SPELLING));
    }
    Ok(canonical)
}

pub(crate) fn natural(place: Place, value: &Value, account: &Account) -> Result<u64, Fault> {
    if value.quantity != Quantity::Count {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::QUANTITY));
    }
    if !decimal(value.number.0.as_bytes()) {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::SPELLING));
    }
    value
        .number
        .0
        .parse()
        .map_err(|_| account.fault(FaultKind::Unsupported, place, Reason::SIZE))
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
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::NONZERO_DIVISOR));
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
    account.fault(FaultKind::BackendFailure, EXPRESSION, Reason::IDENTITY)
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
        Stop::Interrupted => account.fault(FaultKind::Interrupted, EXPRESSION, Reason::BACKEND_REFUSAL),
        Stop::Unsupported => Fault {
            origin: Origin::Backend,
            ..account.fault(FaultKind::Unsupported, EXPRESSION, Reason::BACKEND_REFUSAL)
        },
        Stop::Precision => account.fault(FaultKind::PrecisionExhausted(64), EXPRESSION, Reason::PRECISION),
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

/// Both entry points reject a wrong precision before even the first debit (´alg:pnwidth:once´).
fn check_precision(precision: u32, account: &Account) -> Result<(), Fault> {
    match precision {
        48 | 64 | 96 | 160 => Ok(()),
        _ => Err(identity(account)),
    }
}

/// One round leaves the decision to refine with the route (´alg:pnwidth:answer´).
pub(crate) fn ask_width(question: &Question, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    check_precision(precision, account)?;
    if !matches!(question.goal, Goal::Width) {
        return Err(identity(account));
    }
    let answer = admit(question, account, |cas, request, policies, budget| {
        let policy = RefinementPolicy {
            precision,
            ..policies[0]
        };
        let result = cas.enclose(request, policy, budget, &mut |_| false);
        Ok(read_report(question, request, &policy, result, budget)?.map(|(ends, _)| ends))
    })?;
    if let Some(ends) = &answer {
        account.text(ends.lower.0.len() + ends.upper.0.len())?;
    }
    Ok(answer)
}

/// The numbers at the wall come first, so one that is too large stops before the question is paid (´alg:pnwidth:gain´).
pub(crate) fn gain(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    const WALL: Place = Place {
        projection: Projection::Causes,
        field: "present.wall",
        row: None,
    };
    check_precision(precision, account)?;
    account.text("1".len())?;
    let one = Number("1".into());
    let d = sum(WALL, &one, s, account)?;
    let p = quotient(WALL, s, &d, account)?;
    let square = product(WALL, &d, &d, account)?;
    let slope = quotient(WALL, &one, &square, account)?;
    let question = gain_term(one, p, slope, account)?;
    ask_width(&question, precision, account)
}

/// Pay for one node and return its number. Doubling the list would request rows that nobody has paid
/// (´dec:pnfirst:charges´).
fn push_node(nodes: &mut Vec<Node>, node: Node, account: &mut Account) -> Result<u32, Fault> {
    account.row::<Node>()?;
    let index = u32::try_from(nodes.len()).map_err(|_| identity(account))?;
    nodes.reserve_exact(1);
    nodes.push(node);
    Ok(index)
}

/// The fourth root of Q(t)/Q(1) with Q(x)=√(h(1−h/400))·sigmoid(2 ln(2)x) and h=tanh(x). One question holds every root
/// and the division, so nrz checks them together (´alg:pnwidth:one-activation´).
pub(super) fn activation_term(one: Number, t: Number, account: &mut Account) -> Result<Question, Fault> {
    use crate::epoch::values::{Difference, Power, Product, Quotient};
    use Node::{Divide, Literal, Logarithm, Multiply, PositivePower, Sigmoid, SquareRoot, Subtract, Tanh};

    account.row::<Question>()?;
    account.text("2".len() + "1/400".len() + "1/4".len())?;
    let mut nodes = Vec::new();
    let mut push = |node| push_node(&mut nodes, node, account);
    let times = |left, right| Multiply(Product { left, right });
    let one = push(Literal(one.into_fraction()))?;
    let t = push(Literal(t.into_fraction()))?;
    let two = push(Literal(Fraction("2".into())))?;
    let bleed = push(Literal(Fraction("1/400".into())))?;
    let log = push(Logarithm(two))?;
    let beta = push(times(two, log))?;
    let mut influence = |x| -> Result<u32, Fault> {
        let argument = push(times(beta, x))?;
        let z = push(Sigmoid(argument))?;
        let h = push(Tanh(x))?;
        let loss = push(times(h, bleed))?;
        let remaining = push(Subtract(Difference {
            minuend: one,
            subtrahend: loss,
        }))?;
        let base = push(times(h, remaining))?;
        let root = push(SquareRoot(base))?;
        push(times(root, z))
    };
    let dividend = influence(t)?;
    let divisor = influence(one)?;
    let base = push(Divide(Quotient { dividend, divisor }))?;
    push(PositivePower(Power {
        base,
        exponent: Fraction("1/4".into()),
    }))?;
    Ok(Question {
        pairs: vec![],
        nodes,
        goal: Goal::Width,
    })
}

/// The argument t=s/(1+s) comes first, so a standing that is too large stops before the question is paid
/// (´conv:pnwidth:activation´).
pub(crate) fn activation(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    check_precision(precision, account)?;
    let trial = place(Projection::Epoch, "Epoch.trial");
    let one = Number::paid("1", account)?;
    let denominator = sum(trial, &one, s, account)?;
    let t = quotient(trial, s, &denominator, account)?;
    let question = activation_term(one, t, account)?;
    ask_width(&question, precision, account)
}

/// The weight √x·√y from the two magnitudes of a cell. The product of the roots keeps a small weight, which the root of
/// the product would lose on the grid (´alg:pnwidth:bases´).
pub(crate) fn root(x: &Number, y: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    use crate::epoch::values::Product;
    use Node::{Literal, Multiply, SquareRoot};

    check_precision(precision, account)?;
    account.row::<Question>()?;
    let mut nodes = Vec::new();
    let mut radical = |number: &Number| {
        let value = Number::paid(number.text(), account)?;
        let index = push_node(&mut nodes, Literal(value.into_fraction()), account)?;
        push_node(&mut nodes, SquareRoot(index), account)
    };
    let left = radical(x)?;
    let right = radical(y)?;
    push_node(&mut nodes, Multiply(Product { left, right }), account)?;
    let question = Question {
        pairs: vec![],
        nodes,
        goal: Goal::Width,
    };
    ask_width(&question, precision, account)
}

/// The two occurrences of 1−t² share a link. The last product scales all three terms (´alg:pnwidth:term´).
pub(super) fn gain_term(one: Number, p: Number, slope: Number, account: &mut Account) -> Result<Question, Fault> {
    use crate::epoch::values::{Difference, Product, Quotient, Sum};
    use Node::{Add, Divide, Literal, Logarithm, Multiply, Sigmoid, Subtract, Tanh};

    let times = |left, right| Multiply(Product { left, right });
    let over = |dividend, divisor| Divide(Quotient { dividend, divisor });
    let minus = |minuend, subtrahend| Subtract(Difference { minuend, subtrahend });
    account.row::<Question>()?;
    // The three numbers moved in are paid, so only 2, 4, 8 and 1/400 are new texts (´tab:pnfirst:charges´).
    account.text("248".len() + "1/400".len())?;
    let mut nodes = Vec::new();
    let mut push = |node| push_node(&mut nodes, node, account);
    let one = push(Literal(one.into_fraction()))?;
    let p = push(Literal(p.into_fraction()))?;
    let slope = push(Literal(slope.into_fraction()))?;
    let two = push(Literal(Fraction("2".into())))?;
    let four = push(Literal(Fraction("4".into())))?;
    let eight = push(Literal(Fraction("8".into())))?;
    let bleed = push(Literal(Fraction("1/400".into())))?;
    let log = push(Logarithm(two))?;
    let beta = push(times(two, log))?;
    let argument = push(times(beta, p))?;
    let z = push(Sigmoid(argument))?;
    let t = push(Tanh(p))?;
    let square = push(times(t, t))?;
    let remaining = push(minus(one, z))?;
    let derivative = push(minus(one, square))?;
    let first_top = push(times(beta, remaining))?;
    let first = push(over(first_top, four))?;
    let second_bottom = push(times(eight, t))?;
    let second = push(over(derivative, second_bottom))?;
    let bleed_t = push(times(bleed, t))?;
    let kept = push(minus(one, bleed_t))?;
    let last_top = push(times(bleed, derivative))?;
    let last_bottom = push(times(eight, kept))?;
    let last = push(over(last_top, last_bottom))?;
    let total = push(Add(Sum {
        left: first,
        right: second,
    }))?;
    let net = push(minus(total, last))?;
    push(times(slope, net))?;
    Ok(Question {
        pairs: vec![],
        nodes,
        goal: Goal::Width,
    })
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
    // The finest denominator is 2^160, beyond a u128 (´req:pnwidth:width´).
    let tolerance = match policy.precision {
        160 => Rational::parse("1/1461501637330902918203684832716283019655932542976", budget)?,
        bits => Rational::parse(&format!("1/{}", 1_u128 << bits), budget)?,
    };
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
        account::Limits,
        values::{Operation, Power},
    };

    /// Claim: Only the paid bytes of a wide result leave the loan (´dec:pnfirst:charges´).
    /// Evidence: A sum that carries and one that cancels both have to give up every spare byte of the printer.
    /// Keeping a growing string directly can preserve its value and charge while exceeding that storage.
    /// ´claim:pnwidth:check-wide-capacity´
    /// ´test:unit:check-wide-capacity´
    #[test]
    fn check_wide_capacity() {
        let mut account = Account::new(
            Operation::Check,
            Limits {
                storage: 1_048_581,
                work: 1_000_000,
                read: 0,
            },
        );
        let permit = reserve_wide(&mut account).unwrap();
        let nine = Number("999".into());
        for (addend, expected) in [("1", "1000"), ("-999", "0")] {
            let result = wide_sum(EXPRESSION, &nine, &Number(addend.into()), &permit, &mut account).unwrap();
            assert_eq!(result.text(), expected);
            assert_eq!(result.0.capacity(), expected.len());
        }
    }

    /// Claim: Only the new literals 2 and 1/400 and the exponent cost text beside the exact argument and the two ends
    /// (´conv:pnwidth:activation´).
    /// Evidence: Count six shared or input nodes, eight per Q and two for the ratio and power. Charging either
    /// moved literal twice changes the total. Charging the question before addition changes the first refusal.
    /// ´claim:pnwidth:check-activation-storage´
    /// ´test:unit:check-activation-storage´
    #[test]
    fn check_activation_storage() {
        for (s, precision, texts) in [("1", 64, "121/2"), ("1/3", 48, "14/31/4")] {
            let limits = Limits {
                storage: 1 << 20,
                work: 1 << 40,
                read: 0,
            };
            let mut account = Account::new(Operation::Check, limits);
            let input = Number(s.into());
            let ends = activation(&input, precision, &mut account).unwrap().unwrap();
            let receipt = account.reply(()).receipt;
            let bytes = texts.len() + "21/4001/4".len() + ends.lower.0.len() + ends.upper.0.len();
            assert_eq!(
                receipt.usage.storage,
                (size_of::<Question>() + 24 * size_of::<Node>() + bytes) as u64
            );
            assert_eq!(receipt.usage.work - receipt.child_work, 49);
            let mut short = Account::new(Operation::Check, Limits { storage: 1, ..limits });
            let stop = activation(&input, precision, &mut short).unwrap_err();
            assert_eq!(stop.reason.code(), "limit");
            assert_eq!(short.usage().storage, 1);
            assert!(short.usage().work > 0);
        }
    }

    /// Claim: A gain pays once for each row and text that it makes, and a number that moves on costs nothing more
    /// (´alg:pnwidth:term´).
    /// Evidence: The five numbers at each wall are written out by hand, and their lengths differ between the walls.
    /// Four more literals and both ends complete the texts. Beside the work of nrz there is one unit for the question
    /// and two for each of the 27 nodes, once when it is built and once before it is admitted.
    /// ´claim:pnwidth:check-gain-moves-paid-text´
    /// ´test:unit:check-gain-moves-paid-text´
    #[test]
    fn check_gain_moves_paid_text() {
        for (s, numbers) in [
            ("3/37", ["1", "40/37", "3/40", "1600/1369", "1369/1600"]),
            ("41/500", ["1", "541/500", "41/541", "292681/250000", "250000/292681"]),
        ] {
            let limits = Limits {
                storage: 1 << 20,
                work: 1 << 40,
                read: 0,
            };
            let mut account = Account::new(Operation::Check, limits);
            let ends = gain(&Number(s.into()), 48, &mut account).unwrap().unwrap();
            let texts = numbers.concat() + "2481/400" + &ends.lower.0 + &ends.upper.0;
            let receipt = account.reply(()).receipt;
            assert_eq!(
                receipt.usage.storage,
                (size_of::<Question>() + 27 * size_of::<Node>() + texts.len()) as u64
            );
            assert_eq!(receipt.usage.work - receipt.child_work, 55);
        }
    }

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
                Limits {
                    work: 1_000_000,
                    ..Limits::default()
                },
            );
            let question = Question {
                pairs: vec![],
                nodes: vec![node],
                goal: Goal::Width,
            };
            let fault = admit(&question, &mut account, |_, _, _, _| Ok(())).unwrap_err();
            assert_eq!(fault.reason.code(), "identity");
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
            Limits {
                work: 10_000_000,
                storage: 2,
                ..Limits::default()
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
