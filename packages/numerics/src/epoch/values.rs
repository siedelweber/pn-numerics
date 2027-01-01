//! Passive values shared by Evaluate and Check (´sec:pnfirst:types´).
//! Rows keep supplied duplicates and spellings; neither route trusts them here.
//!

use super::account::{Measure, Phase, Usage, Walk};
use super::grid::Direction;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Key {
    pub tag: u8,
    pub bytes: Vec<u8>,
}

impl Key {
    pub const BOUNDARY: u8 = 0;
    pub const ACTOR: u8 = 1;
    pub const PROFILE: u8 = 2;
    pub const ACT: u8 = 3;
    pub const ITEM: u8 = 4;
    pub const DOMAIN: u8 = 5;
    pub const ROLE: u8 = 6;
    pub const DECLARATION: u8 = 7;
    pub const EVIDENCE: u8 = 8;
    pub const CHAT: u8 = 10;
    pub const TYPE: u8 = 11;
    pub const COMMENT: u8 = 12;
    pub const MESSAGE: u8 = 13;
    pub const OFFER: u8 = 14;
    pub const CONTENT: u8 = 15;

    /// Whether the tag has a meaning (´def:pnfirst:fields´). 9 and everything above 15 have none (´conv:pnacts:node´).
    pub(crate) fn known(&self) -> bool {
        matches!(self.tag, Self::BOUNDARY..=Self::EVIDENCE | Self::CHAT..=Self::CONTENT)
    }
}

/// Supplied text of a reduced fraction or, for a count, of a natural number.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Fraction(pub String);

/// Optional opaque aids are never a premise of Check and are not walked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Aids(pub Option<Vec<Vec<u8>>>);

impl Measure for Key {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.field()?;
        walk.text(self.bytes.len())
    }

    fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
        account
            .equal(&self.bytes, &other.bytes)
            .map(|same| same && self.tag == other.tag)
    }
}

impl Measure for Fraction {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.field()?;
        walk.text(self.0.len())
    }

    fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
        account.equal(self.0.as_bytes(), other.0.as_bytes())
    }
}

impl Measure for Aids {
    fn walk(&self, _: &mut Walk<'_>) -> Result<(), Fault> {
        Ok(())
    }

    fn equal_paid(&self, _: &Self, _: &mut super::account::Account) -> Result<bool, Fault> {
        Ok(true)
    }
}

// Alternatives and their tariff walk come from the same list. A tag is one field.
macro_rules! choices {
    ($($(#[$note:meta])* $name:ident { $($variant:ident $(($value:ident, $other:ident: $kind:ty))?),+ $(,)? })+) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub(crate) enum $name { $($variant $(($kind))?),+ }

        impl Measure for $name {
            fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
                walk.field()?;
                match self { $(Self::$variant $(($value))? => { $($value.walk(walk)?;)? })+ }
                Ok(())
            }

            fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
                account.debit(0, 0, 1)?;
                #[allow(unreachable_patterns, reason = "single-valued alternatives use the shared declaration")]
                match (self, other) {
                    $((Self::$variant $(($value))?, Self::$variant $(($other))?) => {
                        Ok(true $(&& account.same($value, $other)?)?)
                    })+
                    _ => Ok(false),
                }
            }
        }
    )+};
}

// A row and its tariff walk come from the same field list.
macro_rules! rows {
    ($($(#[$note:meta])* $name:ident { $($field:ident: $kind:ty),+ $(,)? })+) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub(crate) struct $name { $(pub $field: $kind),+ }

        impl Measure for $name {
            fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
                $(self.$field.walk(walk)?;)+
                Ok(())
            }

            fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
                let mut equal = true;
                $(equal &= account.same(&self.$field, &other.$field)?;)+
                Ok(equal)
            }
        }
    )+};
}
#[cfg(test)]
pub(crate) use rows;

// Alternatives that no route of this portion reads or produces join with the portion that does.
choices! {
    /// Counts have no unit (´def:pnfirst:subjects´).
    Quantity { Count, Ratio, Amount(unit, other_unit: Key), AmountPerAct(unit, other_unit: Key) }
    Relation { Less, LessEqual, GreaterEqual, Greater }
    Metric { Price, Wall }
    Granularity { Rational }
    /// Only the active fields are charged (´alg:pnwidth:declare´).
    Delivery { Exact, Grid(grid, other_grid: Box<Grid>) }
    /// The alternative alone, for a refusal and for the pair of a copy (´alg:pnwidth:declare´).
    DeliveryTag { Exact, Grid }
    /// Boxed so a rational ideal and every operand keep their row charge (´tab:pnfirst:charges´).
    Ideal { Rational(value, other_value: Value), Inverse(inverse, other_inverse: Box<InverseIdeal>) }
    Completion { Complete(boundary, other_boundary: Key), Incomplete(roles, other_roles: Vec<Key>) }
    PriceForm { Supplied(price, other_price: Value), RecoverFromProduct }
    NextPolicy { Carry, Announced(policy, other_policy: Value) }
    /// Keep both ends even for a singleton image (´def:pnwidth:trial-rows´).
    Image { Unique, Trial(rows, other_rows: Vec<TrialRow>), ZeroAnchor(anchors, other_anchors: Vec<ZeroRow>) }
    ImageTag { Unique, Trial, ZeroAnchor }
    Support { Exact(value, other_value: Box<Value>), Range(range, other_range: Box<RangeSupport>) }
    /// Insolvency blocks all dependent sections at once. Insolvent always means `solvency` (´alg:pnfirst:books´).
    AfterSolvency { Judged(answer, other_answer: Box<Admission>), Insolvent }
    Verdict { Pass, Fail, Indecisive }
    /// A pass over an empty set names its reason in place of operands.
    Comparison {
        Tested(test, other_test: Tested), Empty(reason, other_reason: &'static str),
        Gain(gain, other_gain: Box<GainComparison>)
    }
    /// A variable names a pair. Every other link names an earlier node, and an exponent is no link.
    Node {
        Literal(value, other_value: Fraction), Variable(pair, other_pair: u32),
        Add(sum, other_sum: Sum), Subtract(difference, other_difference: Difference),
        Multiply(product, other_product: Product), Divide(quotient, other_quotient: Quotient),
        Negate(operand, other_operand: u32), Logarithm(argument, other_argument: u32),
        Exponential(argument, other_argument: u32), Sigmoid(argument, other_argument: u32),
        Tanh(argument, other_argument: u32), SquareRoot(radicand, other_radicand: u32),
        PositivePower(power, other_power: Power)
    }
    Goal { Width, LessThan(threshold, other_threshold: Fraction) }
}

impl Delivery {
    pub(crate) const fn tag(&self) -> &'static DeliveryTag {
        match self {
            Self::Exact => &DeliveryTag::Exact,
            Self::Grid(_) => &DeliveryTag::Grid,
        }
    }

    pub(crate) fn grid(&self) -> Option<&Grid> {
        match self {
            Self::Exact => None,
            Self::Grid(grid) => Some(grid),
        }
    }
}

/// The facts claimed by the record, which the caller must compare against independent input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Claimed(pub Causes);

impl Measure for Claimed {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        self.0.walk(walk)
    }

    fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
        self.0.equal_paid(&other.0, account)
    }
}

rows! {
    TrialRow { actor: Key, point: Value, range: RangeSupport }
    /// The constant image needs only its two ends (´def:pnwidth:constant´).
    ZeroRow { actor: Key, range: RangeSupport }
    /// A number and its subject (´def:pnfirst:subjects´).
    Value { quantity: Quantity, boundary: Key, vintage: Key, number: Fraction }
    RangeSupport {
        quantity: Quantity, boundary: Key, vintage: Key,
        lower: Fraction, upper: Fraction
    }
    Frame {
        math: Key, form: Key, current: Key, successor: Key,
        interpretation: Key, unit: Key, granularity: Granularity,
        overrides: Vec<Named>, anchors: Vec<Anchor>
    }
    /// Origin and quantum count in the metric of the representation, like its limit (´alg:pnwidth:declare´).
    Grid { origin: Value, quantum: Value, selection: Key, tie: Key }
    /// The wall at which the named gain, with its bleed e, equals the target (´alg:pnwidth:schedule´).
    InverseIdeal { quantity: Quantity, boundary: Key, vintage: Key, gain: Key, bleed: Fraction, target: Fraction }
    Representation { delivery: Delivery, boundary: Key, unit: Key, metric: Metric, limit: Value, relation: Relation }
    Present {
        boundary: Key, numeraire: Value, wall: Value, policy: Value,
        capacity: Value, price: PriceForm, representation: Representation
    }
    Rule { name: Key, relation: Relation }
    Controller {
        law: Key, floor: Value, full_strength: Value, deadband: Value,
        absolute_cap: Value, relative_cap: Value, rules: Vec<Rule>,
        next_boundary: Key, next_numeraire: Value,
        next_representation: Representation, next_policy: NextPolicy
    }
    Coordinate { family: Key, name: Key, lower: Value, upper: Value }
    Named { name: Key, value: Value }
    Mass { family: Key, domain: Key, value: Value }
    StandingRules {
        identity: Key, families: Vec<Key>, coordinates: Vec<Coordinate>,
        weights: Vec<Named>, masses: Vec<Mass>, self_base: Value,
        activation: Key, parameters: Vec<Named>, gain: Key, cap_lemma: Key,
        depth: Value, depth_masses: Vec<Value>, hop_shape: Vec<Value>,
        rungs: Vec<Value>, margin: Value, thresholds: Vec<Rule>
    }
    Causes {
        frame: Frame, entering: Entering, present: Present,
        controller: Controller, standing: StandingRules
    }
    Anchor { actor: Key, profile: Key, registration: Key }
    PriorAmounts { actor: Key, gross: Value, debit: Value }
    Gross { actor: Key, amount: Value }
    Settlement { accept: Key, ratify: Key, item: Key, seller: Key, buyer: Key, boundary: Key }
    Incidence { role: Key, endpoint: Key, position: u32 }
    #[expect(clippy::struct_field_names, reason = "act_references pairs with profile_references at the supplied place")]
    Act {
        identity: Key, author: Key, family: Key, source: Key, target: Key,
        incidence: Vec<Incidence>, mandatory: Vec<Named>, contextual: Vec<Named>,
        act_references: Vec<Key>, profile_references: Vec<Key>, completion: Completion
    }
    Entering {
        prior: Vec<Act>, current: Vec<Act>, prior_amounts: Vec<PriorAmounts>, gross: Vec<Gross>,
        persistent_settlements: Vec<Settlement>, new_settlements: Vec<Settlement>
    }
    Attempt { rung: Value, support: Support }
    Record {
        form: Key, math: Key, causes: Claimed,
        attempts: Vec<Attempt>, image: Image, aids: Aids
    }
    /// One author or the sum over authors (´alg:pnfirst:books´).
    Columns {
        prior_gross: Value, prior_debit: Value, prior_count: Value,
        residual: Value, increment: Value, new_count: Value, charge: Value,
        gross: Value, debit: Value, balance: Value, count: Value
    }
    /// Price carries its own vintage (´def:pnfirst:subjects´).
    Charge { act: Key, author: Key, price: Value }
    AuthorColumns { actor: Key, columns: Columns }
    /// Both lists in key order. All eleven totals are present even without authors (´tab:pnfirst:output´).
    Ledger { acts: Vec<Charge>, authors: Vec<AuthorColumns>, total: Columns }
    /// The recipient is the receiving Actor, hence the author for a Registration whose target is a Profile.
    /// Acts stand in key order. Coordinates are folded and clipped, in the order of (´tab:pnacts:families´). Some families
    /// have none (´dec:pnfirst:weights´).
    Cell { author: Key, acts: Vec<Key>, recipient: Key, coordinates: Vec<Named> }
    Source { actor: Key, rate: Value, emission: Value }
    Hull { actor: Key, least: Value, greatest: Value }
    /// A known point always takes the exact alternative, including at zero width (´alg:pnfirst:image´).
    Standing { actor: Key, reduced: Support, full: Support }
    Stamp { act: Key, author: Key, reduced: Support }
    Personal { actor: Key, comparison: Comparison }
    Thresholds { actor: Key, wall: Comparison, door: Comparison }
    Benchmarks { actor: Key, payment: Value, wall: Value, door: Value }
    Solution {
        cells: Vec<Cell>, sources: Vec<Source>, hulls: Vec<Hull>, standing: Vec<Standing>,
        width: Support, attempts: Vec<Attempt>, rung: Value, image: Image
    }
    Schedule {
        boundary: Key, numeraire: Value, wall: Value, price: Value,
        floor: Value, policy: Value, branch: Key, ideal: Ideal
    }
    /// The subject is the person whom the comparison is about, wherever it stands. Otherwise there is none.
    Tested { subject: Option<Key>, left: Support, relation: Relation, right: Support, verdict: Verdict }
    /// G(wall) against exact T, all current ratios (´alg:pnwidth:show´).
    /// Boxed so existing comparisons keep their row charge (´tab:pnfirst:charges´).
    GainComparison { wall: Value, left: RangeSupport, relation: Relation, right: Value, verdict: Verdict }
    Admission {
        solution: Solution, certificate: Comparison, stamps: Vec<Stamp>, stamp_sum: Support,
        mean: Option<Support>, headroom: Support, safety: Vec<Personal>, door: Comparison,
        thresholds: Vec<Thresholds>
    }
    /// Slack is the signed count K minus k, negative above capacity (´alg:pnfirst:views´).
    Assessment {
        ledger: Ledger, solvency: Vec<Personal>, capacity: Comparison, slack: Value, policy: Comparison,
        balances: Vec<Personal>, benchmarks: Vec<Benchmarks>, admission: AfterSolvency
    }
    Subject { interpretation: Key, standing_rules: Key, current: Key }
    /// What a route asks nrz. Pairs and nodes count from zero, and the last node is the target.
    /// A wrong link can be written here, because each half tests its own (´alg:pnfirst:admission-stop´).
    Question { pairs: Vec<Pair>, nodes: Vec<Node>, goal: Goal }
    Pair { lower: Fraction, upper: Fraction }
    Sum { left: u32, right: u32 }
    Difference { minuend: u32, subtrahend: u32 }
    Product { left: u32, right: u32 }
    Quotient { dividend: u32, divisor: u32 }
    Power { base: u32, exponent: Fraction }
}

/// The act stays in the place. Its child and the operands are independent (´tab:pnfirst:places´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Witness {
    pub within: Option<ActField>,
    pub shown: Shown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ActField {
    Leg(Incidence),
    Coordinate { family: Key, name: Key },
    Reference { offset: u32, key: Key },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Shown {
    Row,
    One(Operand),
    Both {
        expected: Option<Operand>,
        actual: Option<Operand>,
    },
    Positions(u32, u32),
    Compared(Vec<Comparison>),
    Calculation {
        operation: &'static str,
        column: Option<&'static str>,
        /// The Actor at whose term a sum over persons stopped (´tab:pnfirst:stops´).
        term: Option<Key>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Operand {
    Key(Key),
    Value(Value),
    Number(Fraction),
    Position(u32),
    Length(usize),
    Completion(Completion),
    Relation(Relation),
    Metric(Metric),
    Granularity(Granularity),
    Delivery(DeliveryTag),
    Image(ImageTag),
    Ideal(Ideal),
    PriceForm(PriceForm),
    NextPolicy(NextPolicy),
    Quantity(Quantity),
}

/// Ledger and totals belong to Ledger, allocation and width to Allocation,
/// Selected to Attempts, Equilibrium to Equilibrium and Safety to Safety.
/// Selected stands with the attempt that decides, as its rung if its support ends at or below one, and otherwise as zero
/// behind the last positive rung (´alg:pnwidth:prefix´).
/// Refusal belongs to the deciding part (´tab:pnfirst:findings´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Detail {
    Ledger {
        account: Box<AuthorColumns>,
        acts: Vec<Key>,
    },
    Totals(Box<Columns>),
    Allocation {
        cells: Vec<Cell>,
        source: Box<Source>,
        hull: Box<Hull>,
    },
    Width(Support),
    Selected(Value),
    Equilibrium(Standing),
    Safety(Vec<Stamp>),
    Refusal(Box<Witness>),
}

impl Measure for u32 {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.field()
    }

    fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
        account.order(1, size_of::<Self>())?;
        Ok(self == other)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Evaluation {
    Stopped {
        fault: Fault,
        findings: Vec<Finding>,
    },
    Rejected(Box<Assessment>),
    Undelivered {
        assessment: Box<Assessment>,
        barrier: Barrier,
    },
    Delivered {
        assessment: Box<Assessment>,
        schedule: Box<Schedule>,
        record: Box<Record>,
    },
}

/// The opening and then the parts of (´tab:pninside:check´) in their order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Part {
    Opening,
    Association,
    Declarations,
    Ledger,
    Allocation,
    Attempts,
    Equilibrium,
    Capacity,
    Policy,
    Certificate,
    Safety,
    Door,
    Delivery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FindingState {
    Established,
    Contradicted,
    Defective,
    Unresolved,
    Inapplicable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Finding {
    pub part: Part,
    pub place: Place,
    pub subject: Option<Key>,
    pub state: FindingState,
    pub reason: Option<&'static str>,
    pub evidence: Vec<Comparison>,
    pub detail: Option<Detail>,
}

/// Every part after `reached` is unvisited. When invalid, the last finding decided it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Judgment {
    pub reached: Part,
    pub findings: Vec<Finding>,
    pub conclusion: Conclusion,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Conclusion {
    Valid {
        ledger: Box<Ledger>,
        standing: Vec<Standing>,
        schedule: Box<Schedule>,
    },
    Invalid,
    Undelivered {
        barrier: Barrier,
    },
    NotEstablished(Fault),
}

/// A completed choice. Each call spells the branch by itself, and only the Schedule dates the ideal, because its vintage
/// depends on the branch (´alg:pnwidth:schedule´). The search on a grid needs the proved direction of an inverse
/// (´cond:pnwidth:halve´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Choice {
    Chosen {
        branch: Key,
        ideal: Fraction,
    },
    Inverse {
        branch: Key,
        direction: Direction,
        target: Fraction,
    },
    Undecided(Comparison),
}

/// Undecided for `branch`, `selection` or `target`, impossible for `grid` or `next policy` (´tab:pnwidth:price´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Barrier {
    pub predicate: &'static str,
    pub evidence: Comparison,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Projection {
    Causes,
    Record,
    Epoch,
}

/// The field follows the shared place names without brackets; a present row has its supplied
/// position separately. A copied cause begins `Record.causes.`. A missing named row has no
/// position. Its text keeps every key, as in `Controller.rules[deadband]`,
/// `Profile.clips[Opinion].coordinates[reaction]` or, without a domain, `Profile.masses[Opinion]`.
/// A row that the copy lacks stands at its position in the caller's list.
/// A missing weight stands at the mass row that requires it; a missing attempt stands at its own position in
/// `Record.attempts` (´conv:pnwidth:attempt´). Support ends are `Record.attempts.support.low` and `.high`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Place {
    pub projection: Projection,
    pub field: &'static str,
    pub row: Option<u32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Category {
    Read,
    Storage,
    Work,
}

/// What was already spent stands once, in the fault.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Exhausted {
    pub category: Category,
    pub limit: u64,
    pub requested: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FaultKind {
    InvalidRequest,
    Unsupported,
    PremiseNotEstablished,
    ResourceExhausted(Exhausted),
    /// Also of the class `ResourceExhausted`, with category `precision` and this last precision as limit.
    /// No debit was refused (´alg:pnwidth:scalar´).
    PrecisionExhausted(u32),
    Interrupted,
    BackendFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Operation {
    Evaluate,
    Check,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Origin {
    Input,
    Limit,
    Backend,
}

/// A refusal names the call, the place, the failed predicate and the known spend. Only the account makes one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Fault {
    pub witness: Option<Box<Witness>>,
    pub kind: FaultKind,
    pub operation: Operation,
    pub place: Place,
    pub predicate: &'static str,
    pub phase: Phase,
    pub origin: Origin,
    pub spent: Usage,
    pub child_work: u64,
}
