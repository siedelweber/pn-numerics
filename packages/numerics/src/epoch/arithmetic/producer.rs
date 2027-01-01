//! Evaluate's half of Arithmetic: exact numbers first, then questions (´dec:pninside:arithmetic´).
//! No Check operation is used here.
//! The trial asks for each weight (´alg:pnwidth:bases´) and, after clamping each standing, for its activation
//! (´alg:pnwidth:one-activation´) at the selected strength (´alg:pnwidth:first-power´).

use crate::epoch::reason::Reason;
use std::borrow::Cow;
use std::cmp::Ordering;

use super::{Permit, lend, lend_question, lend_wide};
use crate::backend::{FaultClass, fault_class};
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
pub(crate) struct Number(Cow<'static, str>);

impl Number {
    // The two fixed strengths borrow their digit, so a trial at one and a constant image pay for no strength
    // (´alg:pnwidth:selected´). A paid copy would need neither these two nor the `Cow`, for one byte in each such call.
    pub(in crate::epoch) const ONE: Self = Self(Cow::Borrowed("1"));
    pub(in crate::epoch) const ZERO: Self = Self(Cow::Borrowed("0"));

    /// A paid copy of digits that this route has read or calculated before, such as a standing or a count. `read` would
    /// send them through an ordinary loan again (´alg:pnwidth:door-cost´). Nothing is tested here, so supplied text still
    /// goes through `read`.
    pub(in crate::epoch) fn paid(text: &str, account: &mut Account) -> Result<Self, Fault> {
        account.text(text.len())?;
        Ok(Self(Cow::Owned(text.into())))
    }

    pub fn text(&self) -> &str {
        &self.0
    }

    pub fn into_fraction(self) -> Fraction {
        Fraction(self.0.into_owned())
    }
}

fn malformed(place: Place, account: &Account) -> Fault {
    account.fault(FaultKind::InvalidRequest, place, Reason::SPELLING)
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
        } => account.fault(FaultKind::Unsupported, place, Reason::SIZE),
        NrzCause::Invalid(_) | NrzCause::Exhausted { .. } => match fault_class(fault.kind) {
            FaultClass::InvalidPair | FaultClass::Invalid | FaultClass::Exhausted => {
                account.fault(FaultKind::BackendFailure, place, Reason::NRZ_REFUSAL)
            }
        },
    };
    result.origin = Origin::Backend;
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
        u64::try_from(text.len()).map_err(|_| account.fault(FaultKind::Unsupported, place, Reason::TEXT_LENGTH))?,
        0,
    )?;
    Ok(Number(text.into()))
}

pub(crate) fn read(place: Place, text: &Fraction, account: &mut Account) -> Result<Number, Fault> {
    if !grammar(&text.0) {
        return Err(malformed(place, account));
    }
    if text.0.len() > 2470 {
        return Err(account.fault(FaultKind::Unsupported, place, Reason::SIZE));
    }
    let number = exact(place, account, |budget| Rational::parse(&text.0, budget))?;
    if number.0 != text.0 {
        return Err(malformed(place, account));
    }
    Ok(number)
}

pub(crate) fn natural(place: Place, value: &Value, account: &Account) -> Result<u64, Fault> {
    if value.quantity != Quantity::Count {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::QUANTITY));
    }
    if !digits(&value.number.0) {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::SPELLING));
    }
    value
        .number
        .0
        .parse()
        .map_err(|_| account.fault(FaultKind::Unsupported, place, Reason::SIZE))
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
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::NONZERO_DIVISOR));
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

/// Keep the scratch across successive loans, including the grid search (´tab:pnwidth:wide´).
pub(crate) fn reserve_wide(account: &mut Account) -> Result<Permit, Fault> {
    Permit::reserve(account, 1_048_576)
}

// The growing print buffer belongs to scratch. Only the reduced digits may outlive that charge
// (´alg:pnwidth:wide´), (´tab:pnwidth:wide´). Keep the ordinary loan and its payments separate.
fn wide_exact(
    place: Place,
    permit: &Permit,
    account: &mut Account,
    call: impl FnOnce(&mut Budget) -> Result<Rational, NrzFault>,
) -> Result<Number, Fault> {
    let loan = lend_wide(permit, account, |budget| {
        let text = call(budget)?.exact_string(budget)?;
        Ok(text.into_boxed_str())
    })?;
    let text = loan.answer.map_err(|fault| nrz_fault(place, account, fault, loan.used))?;
    account.text(text.len())?;
    Ok(Number(text.into_string().into()))
}

pub(crate) fn wide_sum(place: Place, a: &Number, b: &Number, permit: &Permit, account: &mut Account) -> Result<Number, Fault> {
    wide_exact(place, permit, account, |budget| {
        Rational::parse(&a.0, budget)?.add(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn wide_difference(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    wide_exact(place, permit, account, |budget| {
        Rational::parse(&a.0, budget)?.sub(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn wide_product(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    wide_exact(place, permit, account, |budget| {
        Rational::parse(&a.0, budget)?.mul(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn wide_quotient(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Number, Fault> {
    if b.0 == "0" {
        return Err(account.fault(FaultKind::InvalidRequest, place, Reason::NONZERO_DIVISOR));
    }
    wide_exact(place, permit, account, |budget| {
        Rational::parse(&a.0, budget)?.div(&Rational::parse(&b.0, budget)?, budget)
    })
}

pub(crate) fn wide_order(
    place: Place,
    a: &Number,
    b: &Number,
    permit: &Permit,
    account: &mut Account,
) -> Result<Ordering, Fault> {
    let loan = lend_wide(permit, account, |budget| {
        Rational::parse(&a.0, budget)?.compare(&Rational::parse(&b.0, budget)?, budget)
    })?;
    loan.answer.map_err(|fault| nrz_fault(place, account, fault, loan.used))
}

// The first magnitude outside 4,096 bits (´alg:pnwidth:fits´). The chunks are one literal at compile time.
const EXCESS: &str = concat!(
    "1044388881413152506691752710716624382579964249047383780384233483283953907971557456848826811934997558",
    "3408901067144392628379875734381857936072632360878513652779459569765437099983403615901343837183144280",
    "7001185594622637631883939771274567233468434458661749680790870580370407128404874011860911446797778359",
    "8029006686938976881787785946905630190260940599579453432823469303026696443059025015972399867714215541",
    "6938355598852914863182379144344967340878118726394964751001890413490084170616750936683338505510329720",
    "8826955076998361636941193301521379682583718809183365675122131849284636812555022599830041234478486259",
    "5674492194617023806505913245610825731835380087608622102834270197698202313169017678006675195485079921",
    "6364193702853751247840149071591354599827905133996115517942711068311340905842728842797915548497829543",
    "2353451706522326906139490598769300212296339568778287894844061600741294567491982305057164237715481632",
    "1380631045902916136926708342856440730447899971901781465763473223850267253059899795996090799469201774",
    "6248177184498674556592501783290704731194331655508075682218465717463732968849128195203174570024409266",
    "1691087414838507841192980452298185733897764810312608590300130241346718972667321649151113160292078173",
    "8033436090243804708340403154190336",
);

fn below_excess(digits: &str, account: &mut Account) -> Result<bool, Fault> {
    account.order(1, digits.len().max(EXCESS.len()))?;
    Ok((digits.len(), digits) < (EXCESS.len(), EXCESS))
}

/// Only a completed size reading can choose the second pass. Even a numerator already too large
/// leaves the denominator comparison due (´alg:pnwidth:fits´), (´tab:pnwidth:wide´).
pub(crate) fn fits(number: &Number, account: &mut Account) -> Result<bool, Fault> {
    let text = number.text();
    account.order(1, text.len())?;
    let magnitude = text.strip_prefix('-').unwrap_or(text);
    let (numerator, denominator) = magnitude.split_once('/').unwrap_or((magnitude, "1"));
    let top = below_excess(numerator, account)?;
    let bottom = below_excess(denominator, account)?;
    Ok(top && bottom)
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
    Interrupted,
    Unsupported,
    Precision,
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
            Self::Identity => account.fault(FaultKind::BackendFailure, EXPRESSION, Reason::IDENTITY),
            Self::Interrupted => account.fault(FaultKind::Interrupted, EXPRESSION, Reason::NRZ_REFUSAL),
            Self::Unsupported => Fault {
                origin: Origin::Backend,
                ..account.fault(FaultKind::Unsupported, EXPRESSION, Reason::NRZ_REFUSAL)
            },
            Self::Precision => account.fault(FaultKind::PrecisionExhausted(64), EXPRESSION, Reason::PRECISION),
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

/// Each law with the name of its schema, in the order of (´tab:pnextract:law-reach´).
const LAWS: [(EnclosureLaw, &str); 7] = [
    (EnclosureLaw::RationalInclusion, "enclosure.rational-inclusion"),
    (EnclosureLaw::RootGrid, "enclosure.root-grid"),
    (EnclosureLaw::LogAtanh, "enclosure.log-atanh"),
    (EnclosureLaw::ExpTaylor, "enclosure.exp-taylor"),
    (EnclosureLaw::SigmoidCompose, "enclosure.sigmoid-compose"),
    (EnclosureLaw::TanhCompose, "enclosure.tanh-compose"),
    (EnclosureLaw::PositivePower, "enclosure.positive-power"),
];

/// Each node takes the greatest index in `LAWS` among its own and those of its operands. Only the last
/// node is read, so a node that the target does not use cannot change the law (´tab:pnfirst:round´).
/// The loan pays for each node before it is visited (´alg:pnfirst:questions´).
fn target_law(question: &Question, budget: &mut Budget) -> Result<(EnclosureLaw, &'static str), Stop> {
    let mut laws: Vec<usize> = Vec::with_capacity(question.nodes.len());
    for node in &question.nodes {
        budget.work(1, Location::new("expected law"))?;
        let law = |i: u32| laws.get(i as usize).copied().ok_or(Stop::Identity);
        let both = |left, right| Ok::<usize, Stop>(law(left)?.max(law(right)?));
        let greatest = match node {
            Node::Literal(_) | Node::Variable(_) => 0,
            Node::Add(s) => both(s.left, s.right)?,
            Node::Subtract(d) => both(d.minuend, d.subtrahend)?,
            Node::Multiply(p) => both(p.left, p.right)?,
            Node::Divide(q) => both(q.dividend, q.divisor)?,
            Node::Negate(i) => law(*i)?,
            Node::SquareRoot(i) => law(*i)?.max(1),
            Node::Logarithm(i) => law(*i)?.max(2),
            Node::Exponential(i) => law(*i)?.max(3),
            Node::Sigmoid(i) => law(*i)?.max(4),
            Node::Tanh(i) => law(*i)?.max(5),
            Node::PositivePower(p) => law(p.base)?.max(6),
        };
        laws.push(greatest);
    }
    laws.pop().and_then(|last| LAWS.get(last).copied()).ok_or(Stop::Identity)
}

/// nrz has already checked the certificate. This asks whether its law and form belong to this question and
/// this policy. Of the schemas only the first and the last have a fixed name (´tab:pnfirst:round´).
pub(super) fn judge_certificate(
    question: &Question,
    refinement: RefinementPolicy,
    certificate: &EnclosureCertificate,
    schemas: &[LemmaSchema],
    budget: &mut Budget,
) -> Result<bool, Stop> {
    let (law, name) = target_law(question, budget)?;
    Ok(certificate.law == law
        && certificate.version == 1
        && certificate.grid <= refinement.grid_ceiling
        && Some(certificate.presentation) == refinement.precision.checked_add(2)
        && schemas.iter().all(|schema| schema.version == 1)
        && schemas
            .first()
            .is_some_and(|schema| schema.name == "enclosure.rational-inclusion")
        && schemas.last().is_some_and(|schema| schema.name == name))
}

/// Both ends and, for a comparison, whether it holds.
type Answer = (Pair, Option<bool>);

/// Only the interval decides, so a comparison can end while it is still wide (´req:pninside:completion´).
/// `None` calls for the next precision.
fn decide(goal: &EnclosureGoal, interval: &Interval, narrow: bool, budget: &mut Budget) -> Result<Option<Answer>, Stop> {
    let comparison = match goal {
        EnclosureGoal::Width if narrow => None,
        EnclosureGoal::Width => return Ok(None),
        EnclosureGoal::LessThan(threshold) => {
            if interval.upper().compare(threshold, budget)? == Ordering::Less {
                Some(true)
            } else if interval.lower().compare(threshold, budget)? != Ordering::Less {
                Some(false)
            } else {
                return Ok(None);
            }
        }
        EnclosureGoal::AtMost(_) | EnclosureGoal::Equal(_) => return Err(Stop::Identity),
    };
    let pair = Pair {
        lower: Fraction(interval.lower().exact_string(budget)?),
        upper: Fraction(interval.upper().exact_string(budget)?),
    };
    Ok(Some((pair, comparison)))
}

/// Follows (´tab:pnfirst:round´) from top to bottom, so a stop wins even beside a checked interval.
/// `None` calls for the next precision.
pub(super) fn read_report(
    question: &Question,
    submitted: &EnclosureRequest,
    refinement: RefinementPolicy,
    result: Result<EnclosureReport, NrzFault>,
    budget: &mut Budget,
) -> Result<Option<Answer>, Stop> {
    let report = result?;
    if let Some(fault) = report.resource_fault {
        return Err(fault.into());
    }
    match report.outcome {
        EnclosureOutcome::Interrupted => return Err(Stop::Interrupted),
        EnclosureOutcome::Unsupported => return Err(Stop::Unsupported),
        EnclosureOutcome::Exhausted => return Err(Stop::Identity),
        EnclosureOutcome::Proved | EnclosureOutcome::Refuted | EnclosureOutcome::Bound | EnclosureOutcome::Undecided(_) => {}
    }
    let Some(checked) = report.checked else {
        return match report.outcome {
            EnclosureOutcome::Undecided(UndecidedReason::DomainBoundary) => Ok(None),
            _ => Err(Stop::Identity),
        };
    };
    if checked.request() != submitted || report.completed_rounds != 1 {
        return Err(Stop::Identity);
    }
    let interval = checked.interval();
    let width = interval.width(budget)?;
    let tolerance = Rational::from_ratio(1, 2, budget)?.pow(i64::from(refinement.precision), budget)?;
    let narrow = width.compare(&tolerance, budget)? != Ordering::Greater;
    if report.precision_met != narrow {
        return Err(Stop::Identity);
    }
    if !judge_certificate(question, refinement, checked.certificate(), checked.formal_schemas(), budget)? {
        return Err(Stop::Identity);
    }
    decide(&submitted.goal, interval, narrow, budget)
}

/// All precisions share one store and one loan. The two texts are paid once the loan is closed, and only
/// for a sufficient answer (´alg:pnfirst:questions´).
pub(super) fn ask(question: &Question, account: &mut Account) -> Result<Answer, Fault> {
    let answer = admit(question, account, |store, submitted, policies, budget| {
        for &refinement in policies {
            let result = store.enclose(submitted, refinement, budget, &mut |_| false);
            if let Some(answer) = read_report(question, submitted, refinement, result, budget)? {
                return Ok(answer);
            }
        }
        Err(Stop::Precision)
    })?;
    let (ends, _) = &answer;
    account.text(ends.lower.0.len().saturating_add(ends.upper.0.len()))?;
    Ok(answer)
}

/// The precisions of both routes, so that one control runs on either half (´alg:pnwidth:once´).
fn width_precision(precision: u32, account: &Account) -> Result<(), Fault> {
    match precision {
        48 | 64 | 96 | 160 => Ok(()),
        _ => Err(Stop::Identity.into_fault(account, 0)),
    }
}

/// One policy in the loan of the three rounds. `None` says that the range is missing or too wide, and then no
/// text is paid. The route decides whether to ask again (´alg:pnwidth:once´), (´tab:pnwidth:answer´).
pub(crate) fn ask_width(question: &Question, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    if !matches!(question.goal, Goal::Width) {
        return Err(Stop::Identity.into_fault(account, 0));
    }
    width_precision(precision, account)?;
    let refinement = policy(precision);
    let answer = admit(question, account, |store, submitted, _, budget| {
        let result = store.enclose(submitted, refinement, budget, &mut |_| false);
        read_report(question, submitted, refinement, result, budget)
    })?;
    let Some((ends, _)) = answer else {
        return Ok(None);
    };
    account.text(ends.lower.0.len().saturating_add(ends.upper.0.len()))?;
    Ok(Some(ends))
}

/// A new literal of a closed term, paid by its text (´tab:pnfirst:charges´).
fn literal(text: &str, account: &mut Account) -> Result<Node, Fault> {
    Ok(Node::Literal(Number::paid(text, account)?.into_fraction()))
}

/// The two fractions are already paid. Move them into the literals and charge only the five new
/// texts beside the rows (´alg:pnwidth:term´), (´tab:pnfirst:charges´).
pub(super) fn gain_term(p: Number, derivative: Number, account: &mut Account) -> Result<Question, Fault> {
    use crate::epoch::values::{Difference, Product, Quotient, Sum};
    const ROWS: usize = 27;

    account.row::<Question>()?;
    for _ in 0..ROWS {
        account.row::<Node>()?;
    }
    let mul = |left, right| Node::Multiply(Product { left, right });
    let sub = |minuend, subtrahend| Node::Subtract(Difference { minuend, subtrahend });
    let div = |dividend, divisor| Node::Divide(Quotient { dividend, divisor });
    let nodes: [Node; ROWS] = [
        Node::Literal(p.into_fraction()),          // 0: p
        Node::Literal(derivative.into_fraction()), // 1: p′
        literal("1/400", account)?,                // 2: e
        literal("1", account)?,                    // 3
        literal("2", account)?,                    // 4
        literal("4", account)?,                    // 5
        literal("8", account)?,                    // 6
        Node::Logarithm(4),                        // 7: ln 2
        mul(4, 7),                                 // 8: β
        Node::Tanh(0),                             // 9: t
        mul(8, 0),                                 // 10: βp
        Node::Sigmoid(10),                         // 11: z
        sub(3, 11),                                // 12: 1−z
        mul(8, 12),                                // 13: β(1−z)
        div(13, 5),                                // 14: β(1−z)/4
        mul(9, 9),                                 // 15: t²
        sub(3, 15),                                // 16: 1−t²
        mul(6, 9),                                 // 17: 8t
        div(16, 17),                               // 18: (1−t²)/(8t)
        Node::Add(Sum { left: 14, right: 18 }),    // 19: the sum
        mul(2, 9),                                 // 20: et
        sub(3, 20),                                // 21: 1−et
        mul(6, 21),                                // 22: 8(1−et)
        mul(2, 16),                                // 23: e(1−t²)
        div(23, 22),                               // 24: e(1−t²)/(8(1−et))
        sub(19, 24),                               // 25: the difference
        mul(1, 25),                                // 26: p′ times it
    ];
    Ok(Question {
        pairs: vec![],
        nodes: nodes.into(),
        goal: Goal::Width,
    })
}

/// Form p and p′ at the wall before asking for the closed expression (´alg:pnwidth:gain´),
/// (´arg:pnderiv:gain-formula´). The route has found s positive and established e=1/400 before
/// (´fact:pnderiv:reference´), and it alone asks at a second precision (´rule:pnwidth:gain´).
pub(crate) fn gain(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    width_precision(precision, account)?;
    let wall = Place {
        projection: Projection::Causes,
        field: "present.wall",
        row: None,
    };
    account.text(1)?;
    let one = Number("1".into());
    let d = sum(wall, &one, s, account)?;
    let p = quotient(wall, s, &d, account)?;
    let square = product(wall, &d, &d, account)?;
    let derivative = quotient(wall, &one, &square, account)?;
    let question = gain_term(p, derivative, account)?;
    ask_width(&question, precision, account)
}

/// The weight √x·√y of two magnitudes. The roots come before the product, because each is then off by one step of the grid
/// at most, while the root of a small product would stay too wide (´alg:pnwidth:bases´).
pub(crate) fn root(x: &Number, y: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    use crate::epoch::values::Product;
    const ROWS: usize = 5;

    width_precision(precision, account)?;
    account.row::<Question>()?;
    for _ in 0..ROWS {
        account.row::<Node>()?;
    }
    let nodes: [Node; ROWS] = [
        literal(x.text(), account)?,
        literal(y.text(), account)?,
        Node::SquareRoot(0),
        Node::SquareRoot(1),
        Node::Multiply(Product { left: 2, right: 3 }),
    ];
    let question = Question {
        pairs: vec![],
        nodes: nodes.into(),
        goal: Goal::Width,
    };
    ask_width(&question, precision, account)
}

/// The fourth root of Q(t)/Q(1). The argument t and the one are already paid (´alg:pnwidth:one-activation´).
pub(super) fn activation_term(t: Number, one: Number, account: &mut Account) -> Result<Question, Fault> {
    use crate::epoch::values::{Difference, Power, Product, Quotient};
    const ROWS: usize = 24;

    account.row::<Question>()?;
    for _ in 0..ROWS {
        account.row::<Node>()?;
    }
    let mul = |left, right| Node::Multiply(Product { left, right });
    let one_minus = |subtrahend| Node::Subtract(Difference { minuend: 1, subtrahend });
    // Q stands here twice in full. Written once for both arguments it would be shorter, but then the length of the
    // array would no longer prove that every row is paid.
    let nodes: [Node; ROWS] = [
        Node::Literal(t.into_fraction()),   // 0: t
        Node::Literal(one.into_fraction()), // 1
        literal("2", account)?,             // 2
        literal("1/400", account)?,         // 3: e
        Node::Logarithm(2),                 // 4: ln 2
        mul(2, 4),                          // 5: β
        Node::Tanh(0),                      // 6: h
        mul(6, 3),                          // 7: eh
        one_minus(7),                       // 8: 1−eh
        mul(6, 8),                          // 9: h(1−eh)
        Node::SquareRoot(9),                // 10: its root
        mul(5, 0),                          // 11: βt
        Node::Sigmoid(11),                  // 12: z
        mul(10, 12),                        // 13: Q(t)
        Node::Tanh(1),                      // 14: h at one
        mul(14, 3),                         // 15: eh
        one_minus(15),                      // 16: 1−eh
        mul(14, 16),                        // 17: h(1−eh)
        Node::SquareRoot(17),               // 18: its root
        mul(5, 1),                          // 19: β
        Node::Sigmoid(19),                  // 20: z at one
        mul(18, 20),                        // 21: Q(1)
        Node::Divide(Quotient {
            dividend: 13,
            divisor: 21,
        }),
        Node::PositivePower(Power {
            base: 22,
            exponent: Number::paid("1/4", account)?.into_fraction(),
        }),
    ];
    Ok(Question {
        pairs: vec![],
        nodes: nodes.into(),
        goal: Goal::Width,
    })
}

/// Ask once at t=s/(1+s). The caller has clamped s and established the law, and it keeps the original standing
/// (´alg:pnwidth:one-activation´), (´conv:pnwidth:activation´).
pub(crate) fn activation(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault> {
    width_precision(precision, account)?;
    let trial = place(Projection::Epoch, "Epoch.trial");
    let one = Number::paid("1", account)?;
    let denominator = sum(trial, &one, s, account)?;
    let t = quotient(trial, s, &denominator, account)?;
    let question = activation_term(t, one, account)?;
    ask_width(&question, precision, account)
}

/// One activation and, below one, the powers of its unrounded ends (´alg:pnwidth:first-power´).
pub(crate) fn first(a: &mut Account, s: &Number, strength: &Number, g: u32) -> Result<Option<Pair>, Fault> {
    let Some(pair) = activation(s, g, a)? else {
        return Ok(None);
    };
    if strength.text() == "1" {
        return Ok(Some(pair));
    }
    raise(a, &pair, strength, g)
}

/// One end in a question of its own, whose store is gone before the next one opens (´bound:pnwidth:power-memory´).
fn endpoint(a: &mut Account, x: &Fraction, strength: &Number, g: u32) -> Result<Option<Pair>, Fault> {
    use crate::epoch::values::Power;
    const ROWS: usize = 2;

    a.row::<Question>()?;
    for _ in 0..ROWS {
        a.row::<Node>()?;
    }
    let nodes: [Node; ROWS] = [
        literal(&x.0, a)?,
        Node::PositivePower(Power {
            base: 0,
            exponent: Number::paid(strength.text(), a)?.into_fraction(),
        }),
    ];
    let question = Question {
        pairs: vec![],
        nodes: nodes.into(),
        goal: Goal::Width,
    };
    ask_width(&question, g, a)
}

/// The low end of the low power and the high end of the high one, by monotonicity. Equal ends need one question
/// (´alg:pnwidth:first-power´).
pub(crate) fn raise(a: &mut Account, pair: &Pair, strength: &Number, g: u32) -> Result<Option<Pair>, Fault> {
    width_precision(g, a)?;
    // nrz has a fault and no answer for a base of zero. The digits are canonical, so zero and a sign show in the text and need
    // no loan (´conv:pnwidth:first-power´).
    if a.equal(pair.lower.0.as_bytes(), b"0")? || pair.lower.0.starts_with('-') {
        return Ok(None);
    }
    let Some(low) = endpoint(a, &pair.lower, strength, g)? else {
        return Ok(None);
    };
    if a.equal(pair.lower.0.as_bytes(), pair.upper.0.as_bytes())? {
        return Ok(Some(low));
    }
    let Some(high) = endpoint(a, &pair.upper, strength, g)? else {
        return Ok(None);
    };
    join(a, &low, &high, g)
}

/// Each answer met the tolerance separately. Their outer ends must meet it together (´conv:pnwidth:first-power´).
pub(crate) fn join(a: &mut Account, low: &Pair, high: &Pair, g: u32) -> Result<Option<Pair>, Fault> {
    let at = place(Projection::Epoch, "Epoch.trial");
    let step = match g {
        48 => "1/281474976710656",
        64 => "1/18446744073709551616",
        96 => "1/79228162514264337593543950336",
        160 => "1/1461501637330902918203684832716283019655932542976",
        _ => return Err(Stop::Identity.into_fault(a, 0)),
    };
    let lower = Number::paid(&low.lower.0, a)?;
    let upper = Number::paid(&high.upper.0, a)?;
    let width = difference(at, &upper, &lower, a)?;
    if order(at, &width, &Number::paid(step, a)?, a)?.is_gt() {
        return Ok(None);
    }
    Ok(Some(Pair {
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{
        account::Usage,
        values::{Operation, Power},
    };

    /// Claim: A weight pays for both literals, even when equal, and for its whole question before the first visit.
    /// Evidence: Two halves take six bytes. Beside the loan six rows and five visits cost work, so a shared literal or an
    /// extra product changes a sum. With one byte less than the question needs its second literal is refused before any
    /// visit. An unpaid or late row would show in either.
    /// (´alg:pnwidth:bases´) (´tab:pnfirst:charges´) ´claim:pnwidth:producer-root-cost´
    /// ´test:unit:root-exact-storage´
    #[test]
    fn root_exact_storage() {
        let half = Number("1/2".into());
        let bytes = u64::try_from(6 + size_of::<Question>() + 5 * size_of::<Node>()).unwrap();
        let mut account = ample(1 << 20);
        let ends = root(&half, &half, 48, &mut account).unwrap().unwrap();
        let printed = u64::try_from(ends.lower.0.len() + ends.upper.0.len()).unwrap();
        let receipt = account.reply(()).receipt;
        assert_eq!(receipt.usage.storage, bytes + printed);
        assert_eq!(receipt.usage.work - receipt.child_work, 6 + 5);
        let fault = root(&half, &half, 48, &mut ample(bytes - 1)).unwrap_err();
        assert_eq!((fault.spent.storage, fault.spent.work), (bytes - 3, 6));
    }

    fn ample(storage: u64) -> Account {
        let limits = Usage {
            work: 1_000_000_000,
            storage,
            ..Usage::default()
        };
        Account::new(Operation::Evaluate, limits)
    }

    /// Claim: Only the printed digits survive a wide loan.
    /// Evidence: nrz writes a fraction in pieces. The first piece of the long one fills its block, which then doubles for
    /// two more bytes, and the short one stands in the smallest block of eight. An integer of 21 digits would fit exactly
    /// and show nothing. Spare room kept in either answer would lie beside the next loan although only the length is paid.
    /// (´tab:pnwidth:wide´) ´claim:pnwidth:producer-wide-storage´
    /// ´test:unit:wide-text-capacity´
    #[test]
    fn wide_text_capacity() {
        let mut account = ample(1 << 21);
        let permit = reserve_wide(&mut account).unwrap();
        let nine = Number("99999999999999999999".into());
        let third = Number("1/3".into());
        let long = wide_sum(EXPRESSION, &nine, &third, &permit, &mut account).unwrap();
        let short = wide_difference(EXPRESSION, &long, &nine, &permit, &mut account).unwrap();
        assert_eq!(long.text(), "299999999999999999998/3");
        assert_eq!(long.into_fraction().0.capacity(), 23);
        assert_eq!(short.text(), "1/3");
        assert_eq!(short.into_fraction().0.capacity(), 3);
    }

    /// Claim: A gain pays once for each text that it keeps, and for its whole question before the first visit.
    /// Evidence: At s=3/37 the literal 1, d=40/37, p=3/40, d²=1600/1369 and p′=1369/1600 take 28 bytes, and the
    /// five new literals nine. A copy of p or p′, an unpaid row or an unpaid 1 changes the sum. Beside the loans
    /// 28 rows and 27 visits cost work. With one byte less than the question needs its last literal is refused
    /// before any visit.
    /// (´alg:pnwidth:term´) (´tab:pnfirst:charges´) ´claim:pnwidth:producer-gain-cost´
    /// ´test:unit:gain-exact-storage´
    #[test]
    fn gain_exact_storage() {
        let wall = Number("3/37".into());
        let bytes = u64::try_from(28 + size_of::<Question>() + 27 * size_of::<Node>() + 9).unwrap();
        let mut account = ample(1 << 20);
        let ends = gain(&wall, 48, &mut account).unwrap().unwrap();
        let printed = u64::try_from(ends.lower.0.len() + ends.upper.0.len()).unwrap();
        let receipt = account.reply(()).receipt;
        assert_eq!(receipt.usage.storage, bytes + printed);
        assert_eq!(receipt.usage.work - receipt.child_work, 28 + 27);
        let fault = gain(&wall, 48, &mut ample(bytes - 1)).unwrap_err();
        assert_eq!(
            (fault.place.field, fault.predicate, fault.origin),
            ("account", Reason::LIMIT, Origin::Limit)
        );
        assert_eq!((fault.spent.storage, fault.spent.work - fault.child_work), (bytes - 1, 28));
    }

    /// Claim: An activation pays once for each text that it keeps, and for its whole question before the first visit.
    /// Evidence: At one the sum 2 and the argument 1/2 take four bytes and the literals 1, 2, 1/400 and 1/4 ten. A
    /// copy of the argument, literals of its own for the normalizer or an unpaid row change the sum. Beside the loans
    /// 25 rows and 24 visits cost work, so a second question would show. With one byte less than the question needs
    /// its last literal is refused before any visit.
    /// (´conv:pnwidth:activation´) (´tab:pnfirst:charges´) ´claim:pnwidth:producer-activation-cost´
    /// ´test:unit:activation-exact-storage´
    #[test]
    fn activation_exact_storage() {
        let one = Number("1".into());
        let bytes = u64::try_from(14 + size_of::<Question>() + 24 * size_of::<Node>()).unwrap();
        let mut account = ample(1 << 20);
        let ends = activation(&one, 48, &mut account).unwrap().unwrap();
        let printed = u64::try_from(ends.lower.0.len() + ends.upper.0.len()).unwrap();
        let receipt = account.reply(()).receipt;
        assert_eq!(receipt.usage.storage, bytes + printed);
        assert_eq!(receipt.usage.work - receipt.child_work, 25 + 24);
        let fault = activation(&one, 48, &mut ample(bytes - 1)).unwrap_err();
        assert_eq!(
            (fault.place.field, fault.predicate, fault.origin),
            ("account", Reason::LIMIT, Origin::Limit)
        );
        assert_eq!((fault.spent.storage, fault.spent.work - fault.child_work), (bytes - 3, 25));
    }

    /// Claim: Precision precedes the literal, which precedes the addition.
    /// Evidence: With no storage a valid request stops before any loan, an invalid one before even that refusal.
    /// (´alg:pnwidth:one-activation´) ´claim:pnwidth:producer-activation-first´
    /// ´test:unit:activation-first-payment´
    #[test]
    fn activation_first_payment() {
        let one = Number("1".into());
        let mut a = ample(0);
        let fault = activation(&one, 16, &mut a).unwrap_err();
        assert_eq!(fault, a.fault(FaultKind::BackendFailure, EXPRESSION, Reason::IDENTITY));
        let fault = activation(&one, 48, &mut a).unwrap_err();
        assert_eq!(
            (fault.place.field, fault.origin, fault.spent),
            ("account", Origin::Limit, Usage::default())
        );
    }

    /// Claim: An invalid gain precision precedes the first payment at the wall.
    /// Evidence: One byte pays for the literal 1 and not for d=2. A valid neighbour stops there after its first
    /// loan, so a gain that pays or adds before it looks at the precision shows a spend or another fault.
    /// (´alg:pnwidth:gain´) ´claim:pnwidth:producer-first-payment´
    /// ´test:unit:gain-precision-before-wall´
    #[test]
    fn gain_precision_before_wall() {
        let one = Number("1".into());
        let mut account = ample(1);
        let refused = gain(&one, 47, &mut account).unwrap_err();
        assert_eq!(
            refused,
            account.fault(FaultKind::BackendFailure, EXPRESSION, Reason::IDENTITY)
        );
        assert_eq!(account.usage(), Usage::default());
        let paid = gain(&one, 48, &mut account).unwrap_err();
        assert_eq!(
            (paid.place.field, paid.origin, paid.predicate),
            ("account", Origin::Limit, Reason::LIMIT)
        );
        assert!(paid.child_work > 0);
        assert_eq!(paid.spent.work, paid.child_work);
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
            assert_eq!(fault.predicate.code(), "identity");
            assert_eq!(fault.spent.work, prefix.usage().work + 1);
        }
    }

    /// Claim: Only nodes that the target uses select the law, and a wide interval can decide a comparison.
    /// Evidence: The unused hyperbolic tangent stands below the root in the table of laws, and the last
    /// operation alone would give rational inclusion. The lower end equals the threshold, so less is false.
    /// Four bytes pay for `-3` and `-1` and for nothing else.
    /// (´tab:pnfirst:round´) ´claim:pnfirst:producer-reach´
    /// ´test:unit:reachable-root-under-negation´
    #[test]
    fn reachable_root_under_negation() {
        let question = Question {
            pairs: vec![Pair {
                lower: Fraction("1".into()),
                upper: Fraction("9".into()),
            }],
            nodes: vec![Node::Variable(0), Node::Tanh(0), Node::SquareRoot(0), Node::Negate(2)],
            goal: Goal::LessThan(Fraction("-3".into())),
        };
        let mut account = ample(4);
        let (pair, result) = ask(&question, &mut account).unwrap();
        assert_eq!((pair.lower.0.as_str(), pair.upper.0.as_str()), ("-3", "-1"));
        assert_eq!(result, Some(false));
        assert_eq!(account.usage().storage, 4);
    }
}
