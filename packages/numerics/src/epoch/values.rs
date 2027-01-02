//! The facts, the record and the answers of Evaluate and Check (´sec:pnfirst:types´).
//! Every type keeps what was written, doubles and spellings included. Each call tests it by itself.
//!

use super::account::{Measure, Phase, Usage, Walk};
use super::grid::Direction;
use crate::epoch::reason::Reason;

/// Names one object. Two keys are equal when both tag and bytes are.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Key {
    /// The kind of object, which is one of the constants below. 9 and everything above 15 name no kind.
    pub tag: u8,
    /// The name within this kind, compared byte for byte. You choose it where the field asks for no fixed one.
    pub bytes: Vec<u8>,
}

impl Key {
    /// A boundary of an epoch, such as `Frame::current`.
    pub const BOUNDARY: u8 = 0;
    /// A person.
    pub const ACTOR: u8 = 1;
    /// The profile of a person.
    pub const PROFILE: u8 = 2;
    /// An act.
    pub const ACT: u8 = 3;
    /// Something that is for sale.
    pub const ITEM: u8 = 4;
    /// A domain that masses and weights name.
    pub const DOMAIN: u8 = 5;
    /// The role of a leg: `Binary`, `A` or `T`.
    pub const ROLE: u8 = 6;
    /// A declared name, such as a unit, an edition, a family, a coordinate, a rule or a parameter.
    pub const DECLARATION: u8 = 7;
    /// A piece of evidence. No field of this release asks for one.
    pub const EVIDENCE: u8 = 8;
    /// A chat.
    pub const CHAT: u8 = 10;
    /// A type that something can be tagged with.
    pub const TYPE: u8 = 11;
    /// A comment.
    pub const COMMENT: u8 = 12;
    /// A message.
    pub const MESSAGE: u8 = 13;
    /// An offer for an item.
    pub const OFFER: u8 = 14;
    /// Any other content.
    pub const CONTENT: u8 = 15;

    /// Whether the tag has a meaning (´def:pnfirst:fields´). 9 and everything above 15 have none (´conv:pnacts:node´).
    pub(crate) fn known(&self) -> bool {
        matches!(self.tag, Self::BOUNDARY..=Self::EVIDENCE | Self::CHAT..=Self::CONTENT)
    }
}

/// A number as text in lowest terms with plain digits, such as `3/37`, `-1/2` or, for a count, `12`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fraction(#[doc = "The text, kept as it was written."] pub String);

/// Anything that you want to keep with a record. Neither call reads it, charges for it or concludes anything from it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Aids(#[doc = "Any bytes, or nothing."] pub Option<Vec<Vec<u8>>>);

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
    ($($(#[$note:meta])* $vis:vis $name:ident {
        $($(#[$variant_doc:meta])* $variant:ident $(($value:ident, $other:ident: $kind:ty))?),+ $(,)?
    })+) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Eq, PartialEq)]
        $vis enum $name { $($(#[$variant_doc])* $variant $(($kind))?),+ }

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
    ($($(#[$note:meta])* $vis:vis $name:ident { $( $(#[$field_doc:meta])* $field:ident: $kind:ty),+ $(,)? })+) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Eq, PartialEq)]
        $vis struct $name { $( $(#[$field_doc])* pub $field: $kind),+ }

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
    // (´def:pnfirst:subjects´)
    /// What a number counts or measures, with the unit for amounts. A count has no unit.
    #[non_exhaustive]
    pub Quantity {
        /// A whole number of acts, steps or the like.
        Count,
        /// A number without a unit, such as a wall, a strength or a coordinate.
        Ratio,
        /// An amount in this unit.
        Amount(unit, other_unit: Key),
        /// What one act costs in this unit, such as a price or a numeraire.
        AmountPerAct(unit, other_unit: Key)
    }
    /// How the left side of a comparison has to stand to the right one.
    #[non_exhaustive]
    pub Relation {
        /// Strictly below.
        Less,
        /// At most.
        LessEqual,
        /// At least.
        GreaterEqual,
        /// Strictly above.
        Greater,
    }
    /// What the error of a represented price is measured in.
    #[non_exhaustive]
    pub Metric {
        /// As an amount per act, like a price.
        Price,
        /// As a ratio, like a wall.
        Wall
    }
    /// How finely an amount can be divided. This release calculates with exact fractions only.
    #[non_exhaustive]
    pub Granularity {
        /// Any rational number.
        Rational,
    }
    // (´alg:pnwidth:declare´)
    /// Whether a price is stated exactly or rounded to a grid.
    #[non_exhaustive]
    pub Delivery {
        /// As a fraction without any error. Where the rule gives no fraction there is no next price.
        Exact,
        /// As the nearest allowed point of this grid.
        Grid(grid, other_grid: Box<Grid>)
    }
    /// Names the alternative of a [`Delivery`] where a witness shows it without the grid.
    #[non_exhaustive]
    pub DeliveryTag {
        /// Stated as a fraction without any error.
        Exact,
        /// Rounded to a grid.
        Grid,
    }
    /// The wall that the rule for the next price asks for, before it is stated as a price.
    #[non_exhaustive]
    pub Ideal {
        /// A fraction.
        Rational(value, other_value: Value),
        /// The wall that solves an equation, which need not be a fraction.
        Inverse(inverse, other_inverse: Box<InverseIdeal>)
    }
    /// Whether an act is complete.
    #[non_exhaustive]
    pub Completion {
        /// Complete since this boundary.
        Complete(boundary, other_boundary: Key),
        /// Not complete, because these roles are open.
        Incomplete(roles, other_roles: Vec<Key>)
    }
    /// Whether you state the present price or leave it to be calculated. Either way it is `numeraire` times `wall`.
    #[non_exhaustive]
    pub PriceForm {
        /// This price, which is then compared with the product.
        Supplied(price, other_price: Value),
        /// The product, without a price to compare it with.
        RecoverFromProduct
    }
    /// Whether the next epoch keeps the present policy or gets another one.
    #[non_exhaustive]
    pub NextPolicy {
        /// The present one goes on.
        Carry,
        /// This one applies from the next boundary.
        Announced(policy, other_policy: Value)
    }
    // (´def:pnwidth:trial-rows´)
    /// The evidence for the standings at the selected strength.
    #[non_exhaustive]
    pub Image {
        /// Nothing is needed, because both ends of every hull are equal and the standings follow from them.
        Unique,
        /// A proposed standing for each person with what the rules make of it, in the order of the keys.
        Trial(rows, other_rows: Vec<TrialRow>),
        /// What the rules make of zero, for each person in the order of the keys. This suffices at the strength zero.
        ZeroAnchor(anchors, other_anchors: Vec<ZeroRow>)
    }
    /// Names the alternative of an [`Image`] where a witness shows it without the rows.
    #[non_exhaustive]
    pub ImageTag {
        /// No rows, because the facts alone settle the standings.
        Unique,
        /// Proposed standings with what the rules make of them.
        Trial,
        /// What the rules make of zero.
        ZeroAnchor,
    }
    /// What is known about a number: the number itself, or two bounds that contain it.
    #[non_exhaustive]
    pub Support {
        /// The number itself.
        Exact(value, other_value: Box<Value>),
        /// Two bounds that contain it.
        Range(range, other_range: Box<RangeSupport>)
    }
    /// What is judged once everybody can pay for their acts. If somebody cannot, nothing of it is.
    #[non_exhaustive]
    pub AfterSolvency {
        /// Everybody can pay, and the other tests have these results.
        Judged(answer, other_answer: Box<Admission>),
        /// Somebody cannot pay. `Assessment::solvency` shows who.
        Insolvent
    }
    /// What the two sides show about the comparison.
    #[non_exhaustive]
    pub Verdict {
        /// It holds.
        Pass,
        /// It does not hold.
        Fail,
        /// The bounds are too wide to say. A test that stays open admits nothing.
        Indecisive
    }
    /// One comparison with both sides and what came of it.
    #[non_exhaustive]
    pub Comparison {
        /// Two numbers, or bounds on them.
        Tested(test, other_test: Tested),
        /// Nothing to compare, for this reason. The test counts as passed.
        Empty(reason, other_reason: Reason),
        /// The gain at a wall and a number.
        Gain(gain, other_gain: Box<GainComparison>)
    }
    /// A variable names a pair. Every other link names an earlier node, and an exponent is no link.
    pub(crate) Node {
        Literal(value, other_value: Fraction), Variable(pair, other_pair: u32),
        Add(sum, other_sum: Sum), Subtract(difference, other_difference: Difference),
        Multiply(product, other_product: Product), Divide(quotient, other_quotient: Quotient),
        Negate(operand, other_operand: u32), Logarithm(argument, other_argument: u32),
        Exponential(argument, other_argument: u32), Sigmoid(argument, other_argument: u32),
        Tanh(argument, other_argument: u32), SquareRoot(radicand, other_radicand: u32),
        PositivePower(power, other_power: Power)
    }
    /// The property the arithmetic must establish about the last node.
    pub(crate) Goal { Width, LessThan(threshold, other_threshold: Fraction) }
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

/// The facts that a record claims to follow from. Check compares them with your own, so take yours from your own sources.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claimed(#[doc = "The facts as the writer of the record had them."] pub Causes);

impl Measure for Claimed {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        self.0.walk(walk)
    }

    fn equal_paid(&self, other: &Self, account: &mut super::account::Account) -> Result<bool, Fault> {
        self.0.equal_paid(&other.0, account)
    }
}

rows! {
    /// The proposed standing of one person, and bounds on what the rules make of all proposed standings for this person.
    pub TrialRow {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The proposed standing per unit of numeraire.
        point: Value,
        /// The bounds on the result, per unit of numeraire.
        range: RangeSupport,
    }
    // (´def:pnwidth:constant´)
    /// Bounds on what the rules make of a standing of zero for everybody, for one person.
    pub ZeroRow {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The bounds on the result, per unit of numeraire.
        range: RangeSupport,
    }
    /// A number together with what it measures, the boundary where it applies and the one where it was fixed.
    pub Value {
        /// What the number measures, and for an amount its unit.
        quantity: Quantity,
        /// The boundary where the value applies, as a `BOUNDARY` key.
        boundary: Key,
        /// The boundary where the number was fixed, as a `BOUNDARY` key. In the facts it equals `boundary`, except for the
        /// coordinates of an earlier act, which keep the one they were written with.
        vintage: Key,
        /// The number itself.
        number: Fraction,
    }
    /// Two bounds that contain a number. Both belong to the range.
    pub RangeSupport {
        /// What the number measures.
        quantity: Quantity,
        /// The boundary where the value applies, as a `BOUNDARY` key.
        boundary: Key,
        /// The boundary where the value was fixed, as a `BOUNDARY` key.
        vintage: Key,
        /// The number is at least this.
        lower: Fraction,
        /// The number is at most this.
        upper: Fraction,
    }
    /// What the other facts refer to: editions, boundaries, the unit, and who has which profile.
    pub Frame {
        /// The edition of the calculation, the `DECLARATION` key `FirstMath`.
        math: Key,
        /// The edition of the record, the `DECLARATION` key `FirstRecord`.
        form: Key,
        /// The boundary of this epoch, as a `BOUNDARY` key. Its acts, its terms and the amounts so far refer to it.
        current: Key,
        /// The boundary of the next epoch, as a `BOUNDARY` key other than `current`.
        successor: Key,
        /// Your own `DECLARATION` key for what all the other keys mean. The receipt repeats it.
        interpretation: Key,
        /// The unit of every amount and price, as a `DECLARATION` key of your own.
        unit: Key,
        /// How finely an amount in this unit can be divided.
        granularity: Granularity,
        /// Exceptions from the declared settings. This release has none, so the list stays empty.
        overrides: Vec<Named>,
        /// One row for each person with an act, earlier or current.
        anchors: Vec<Anchor>,
    }
    /// The points that a price may have, evenly spaced. Origin and quantum are stated in the `metric` of the representation.
    pub Grid {
        /// Any one point of the grid.
        origin: Value,
        /// The distance between neighbouring points, greater than zero.
        quantum: Value,
        /// Which point is taken, the `DECLARATION` key `nearest`.
        selection: Key,
        /// Which of two equally near points is taken, the `DECLARATION` key `wall-then-lower`.
        tie: Key,
    }
    // (´alg:pnwidth:schedule´)
    /// A wall without a fraction of its own. It is the one at which the gain equals the target.
    #[non_exhaustive]
    pub InverseIdeal {
        /// What the number measures.
        quantity: Quantity,
        /// The boundary where the value applies, as a `BOUNDARY` key.
        boundary: Key,
        /// The boundary where the value was fixed, as a `BOUNDARY` key.
        vintage: Key,
        /// The gain that is inverted, by the name that `StandingRules` gives it.
        gain: Key,
        /// The parameter `e` of the standing rules.
        bleed: Fraction,
        /// The gain that the wall has to give.
        target: Fraction,
    }
    /// How a price is stated, and how far it may lie from the one that the rules ask for.
    pub Representation {
        /// Exactly or on a grid.
        delivery: Delivery,
        /// The boundary where the price applies, as a `BOUNDARY` key.
        boundary: Key,
        /// The unit of the price, the same as `Frame::unit`.
        unit: Key,
        /// Whether the grid and the limit are stated as prices or as walls.
        metric: Metric,
        /// The greatest error allowed. It is zero for an exact price and at least the quantum for a grid.
        limit: Value,
        /// How the error has to stand to the limit. This release supports `LessEqual`.
        relation: Relation,
    }
    /// The terms of this epoch, which were fixed before it began.
    pub Present {
        /// The boundary where these terms apply, the same as `Frame::current`.
        boundary: Key,
        /// The price of an act if the wall were one, greater than zero.
        numeraire: Value,
        /// The ratio that sets the price and that the standing of everybody with a current act has to reach.
        wall: Value,
        /// The greatest wall allowed. The mean standing over the current acts has to reach it or the wall, whichever is greater.
        policy: Value,
        /// The greatest number of current acts.
        capacity: Value,
        /// What one current act costs, stated or left to be calculated.
        price: PriceForm,
        /// How this price was stated when it was set.
        representation: Representation,
    }
    /// Which comparison applies for one named test.
    pub Rule {
        /// The name of the test, as a `DECLARATION` key from the list that holds this row.
        name: Key,
        /// How the tested number has to stand to its bound. Each name has one supported relation.
        relation: Relation,
    }
    /// The declared rule that sets the next price, and the terms of the next epoch that are not calculated.
    pub Controller {
        /// The rule itself, the `DECLARATION` key `InterimWall`.
        law: Key,
        /// The least wall, which is 3/37 in this release.
        floor: Value,
        /// The strength for which the next wall is calculated, whatever strength is selected. 1 in this release.
        full_strength: Value,
        /// How far the wall asked for may lie from the present one, relative to it, without a change. From 0 to below 1.
        deadband: Value,
        /// How far the wall may move in one epoch, as a ratio like the wall itself and not as a price. Above 0. The smaller of
        /// the two caps decides.
        absolute_cap: Value,
        /// How far the wall may move in one epoch, relative to the present one. Above 0 and below 1.
        relative_cap: Value,
        /// `deadband`, `absolute-cap`, `relative-cap` and `policy` with `LessEqual`, and `floor` with `GreaterEqual`.
        rules: Vec<Rule>,
        /// The boundary where the new terms apply, the same as `Frame::successor`.
        next_boundary: Key,
        /// The numeraire of the next epoch, greater than zero.
        next_numeraire: Value,
        /// How the next price is to be stated.
        next_representation: Representation,
        /// The policy of the next epoch.
        next_policy: NextPolicy,
    }
    /// The interval in which one named coordinate of a family lies.
    pub Coordinate {
        /// The family, as a `DECLARATION` key such as `Opinion`.
        family: Key,
        /// The coordinate, as a `DECLARATION` key such as `reaction`.
        name: Key,
        /// The least value, which is -1 in this release.
        lower: Value,
        /// The greatest value, which is 1 in this release.
        upper: Value,
    }
    /// One number under a name.
    pub Named {
        /// The name, a `DOMAIN` key among the weights and a `DECLARATION` key everywhere else.
        name: Key,
        /// The number under this name.
        value: Value,
    }
    /// The share of one family that belongs to one domain. Each pair of family and domain has one row at most.
    pub Mass {
        /// The family, as a `DECLARATION` key.
        family: Key,
        /// The domain, as a `DOMAIN` key.
        domain: Key,
        /// The share, 0 or more. All shares of the family together are exactly 1.
        value: Value,
    }
    /// The declared settings by which acts turn into standing. The weights, the shares, `self_base`, `margin` and the strengths
    /// between 1 and 0 are those of your network, within the bounds named here. For the others this release supports one value.
    pub StandingRules {
        /// Your own name for these settings, as a `DECLARATION` key. The receipt repeats it.
        identity: Key,
        /// The families that may occur, as `DECLARATION` keys: `Registration` and `Opinion` alone or all nineteen.
        families: Vec<Key>,
        /// One row for each coordinate of each family listed.
        coordinates: Vec<Coordinate>,
        /// One row for each domain, with its weight, 0 or more. Every domain that `masses` names needs a row, even for a share of
        /// 0. A domain that no share names may have one.
        weights: Vec<Named>,
        /// How each family listed spreads over domains, one row for each share. The shares of a family total exactly 1, even if
        /// nobody writes such an act. Whether a domain belongs to a family is not tested, so that is for you to know.
        masses: Vec<Mass>,
        /// What everybody counts for themselves before any act, above 0.
        self_base: Value,
        /// How a sum of coordinates becomes an influence, the `DECLARATION` key `ClampedModel`.
        activation: Key,
        /// The numbers that the activation needs. This release has one, `e` with the value 1/400.
        parameters: Vec<Named>,
        /// The formula for the gain, which bounds how strongly influence reacts to a change of standing. It is the `DECLARATION`
        /// key `WallGain`.
        gain: Key,
        /// The statement by which the gain at the wall bounds the one at every higher standing, the `DECLARATION` key
        /// `ReferenceCap`.
        cap_lemma: Key,
        /// How many steps from person to person count, 4 in this release.
        depth: Value,
        /// The share of each step, 1/2, 1/4, 1/8 and 1/8 in this release.
        depth_masses: Vec<Value>,
        /// How much is passed on at each step, 1, 1/2, 1/4 and 1/8 in this release.
        hop_shape: Vec<Value>,
        /// The strengths to try one after the other, from 1 strictly down to 0. The first that can be proved is selected. In
        /// lowest terms the ones in between have a numerator up to 4096, or up to 23 over a power of two, and a denominator up to
        /// 64 bits.
        rungs: Vec<Value>,
        /// A factor on the bound for a strength. With it the bound must not exceed one. This release takes every margin from 5/4
        /// on. Between 1 and 5/4 the network allows it, but this release has no proof for it. At 1 or below it contradicts the
        /// rules.
        margin: Value,
        /// `fence` with `LessEqual`, and `safety` and `door` with `GreaterEqual`.
        thresholds: Vec<Rule>,
    }
    /// The facts that determine an epoch. Give Check your own and never those of the record.
    pub Causes {
        /// What the keys, boundaries and units of all the other facts refer to.
        frame: Frame,
        /// The acts, the sales and what everybody has received.
        entering: Entering,
        /// The terms of this epoch.
        present: Present,
        /// How the terms of the next epoch are set.
        controller: Controller,
        /// How acts turn into standing.
        standing_rules: StandingRules,
    }
    /// Ties a person to their profile by the Registration that created the tie.
    pub Anchor {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The profile of this person and of nobody else, as a `PROFILE` key.
        profile: Key,
        /// The act by which this person registered the profile, as an `ACT` key.
        registration: Key,
    }
    /// What a person had received and paid before this epoch.
    pub PriorAmounts {
        /// A person with an earlier act, as an `ACTOR` key.
        actor: Key,
        /// What the person had received before this epoch, at least `debit`.
        gross: Value,
        /// What the earlier acts of the person cost, greater than zero.
        debit: Value,
    }
    /// What a person has received in all, this epoch included.
    pub Gross {
        /// A person with an act, earlier or current, as an `ACTOR` key.
        actor: Key,
        /// What the person has received so far. What their acts cost is not taken off.
        amount: Value,
    }
    /// A completed sale, with the two acts that completed it.
    pub Settlement {
        /// The Accept of the seller, as an `ACT` key.
        accept: Key,
        /// The first Ratify of the buyer that completed the sale, as an `ACT` key.
        ratify: Key,
        /// What was sold, as an `ITEM` key.
        item: Key,
        /// Who wrote the Accept, as an `ACTOR` key.
        seller: Key,
        /// Who wrote the Bid and the Ratify, as an `ACTOR` key.
        buyer: Key,
        /// The boundary of the epoch in which the Ratify was completed, as a `BOUNDARY` key.
        boundary: Key,
    }
    /// One leg of an act. Every act has a leg to its target. Some families have another to what the act is about, such as a
    /// chat or an item.
    pub Incidence {
        /// What the leg is for, as a `ROLE` key: `Binary` for a single leg, and of two legs `A` for what the act is about and
        /// `T` for its target.
        role: Key,
        /// What the leg ends at, of the kind that the family requires. For `Binary` and `T` it is the target of the act.
        endpoint: Key,
        /// 0 for `Binary` and `A`, and 1 for `T`.
        position: u32,
    }
    /// One act as its author made it.
    pub Act {
        /// The name of this act, as an `ACT` key that no other act has.
        identity: Key,
        /// Who made the act and pays for it, as an `ACTOR` key.
        author: Key,
        // (´tab:pnacts:families´)
        /// What kind of act it is, as a `DECLARATION` key from `StandingRules::families`. The family decides which legs,
        /// coordinates and references the act has. The [first page](crate) links to the list of all families.
        family: Key,
        /// Where the act starts, which is always its author.
        source: Key,
        /// What the act is directed at, of the kind that the family requires. For a Registration it is the author’s own profile.
        target: Key,
        /// The legs, one or two depending on the family.
        incidence: Vec<Incidence>,
        /// One value from -1 to 1 for each coordinate that the family has.
        mandatory: Vec<Named>,
        /// Further numbers under names of your own. No calculation reads them.
        contextual: Vec<Named>,
        /// The acts that this one answers, as `ACT` keys. An Accept and a Ratify refer to a Bid here.
        act_references: Vec<Key>,
        /// The profiles that this act mentions, as `PROFILE` keys.
        profile_references: Vec<Key>,
        /// Whether the act is complete, and since which boundary. This release calculates with complete acts only.
        completion: Completion,
    }
    /// The acts, sales and amounts that the epoch is calculated from.
    pub Entering {
        /// The acts of all earlier epochs.
        prior: Vec<Act>,
        /// The acts of this epoch, each of which costs the present price.
        current: Vec<Act>,
        /// One row for each author of an earlier act.
        prior_amounts: Vec<PriorAmounts>,
        /// One row for each author of an act, earlier or current.
        gross: Vec<Gross>,
        /// The sales that were completed in earlier epochs.
        persistent_settlements: Vec<Settlement>,
        /// The sales that were completed in this epoch.
        new_settlements: Vec<Settlement>,
    }
    /// One strength that was tried, with what it gave.
    pub Attempt {
        /// The strength, from `StandingRules::rungs`.
        rung: Value,
        /// What the bound for this strength came to. The strength is proved if this does not exceed one.
        support: Support,
    }
    /// The claim about one epoch that somebody else can check.
    pub Record {
        /// The edition of the record, the same as `Frame::form`.
        form: Key,
        /// The edition of the calculation, the same as `Frame::math`.
        math: Key,
        /// The facts as the writer of the record had them.
        causes: Claimed,
        /// The strengths that were tried, in the order of `StandingRules::rungs` and without gaps. Zero needs no proof and has no
        /// row.
        attempts: Vec<Attempt>,
        /// What proves the standings at the selected strength.
        image: Image,
        /// Anything else that the writer added.
        aids: Aids,
    }
    // (´alg:pnfirst:books´)
    /// The eleven numbers in the books of one person or, in the total, of everybody.
    #[non_exhaustive]
    pub Columns {
        /// What was received before this epoch.
        prior_gross: Value,
        /// What the earlier acts cost.
        prior_debit: Value,
        /// The number of earlier acts.
        prior_count: Value,
        /// `prior_gross` less `prior_debit`, what was left when this epoch began.
        residual: Value,
        /// `gross` less `prior_gross`, what was received in this epoch.
        increment: Value,
        /// The number of current acts.
        new_count: Value,
        /// What the current acts cost, `new_count` times the price.
        charge: Value,
        /// What was received in all, this epoch included.
        gross: Value,
        /// What all acts cost, `prior_debit` and `charge` together.
        debit: Value,
        /// `gross` less `debit`, what is left after this epoch. Below zero the person cannot pay.
        balance: Value,
        /// The number of all acts, `prior_count` and `new_count` together.
        count: Value,
    }
    /// What one current act costs.
    #[non_exhaustive]
    pub Charge {
        /// The act, as an `ACT` key.
        act: Key,
        /// Who pays for it, as an `ACTOR` key.
        author: Key,
        /// What it costs, which is the same for every current act.
        price: Value,
    }
    /// The books of one person.
    #[non_exhaustive]
    pub AuthorColumns {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// What this person received, paid and wrote.
        columns: Columns,
    }
    // (´tab:pnfirst:output´)
    /// The books of the epoch. Both lists stand in the order of their keys, and the total is there even without people.
    #[non_exhaustive]
    pub Ledger {
        /// One row for each current act.
        acts: Vec<Charge>,
        /// One row for each author of an act, earlier or current.
        authors: Vec<AuthorColumns>,
        /// The sum of these rows, column by column.
        total: Columns,
    }
    // (´dec:pnfirst:weights´), (´tab:pnacts:families´)
    /// The acts that one person directed at another, taken together. Who registers a profile directs the act at themselves. Some
    /// families have no coordinates.
    #[non_exhaustive]
    pub Cell {
        /// Who wrote these acts, as an `ACTOR` key.
        author: Key,
        /// The acts, in the order of their keys.
        acts: Vec<Key>,
        /// Whom they were directed at, as an `ACTOR` key.
        recipient: Key,
        /// For each coordinate the sum over these acts, held between -1 and 1.
        coordinates: Vec<Named>,
    }
    /// What one person passes on to others.
    #[non_exhaustive]
    pub Source {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The balance for each act ever written, per unit of numeraire.
        rate: Value,
        /// The part of the influence that goes to others, from 0 to 1.
        emission: Value,
    }
    /// The range in which the standing of a person lies whatever the strength, in the quantity of a rate.
    #[non_exhaustive]
    pub Hull {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The least rate among those who contribute to this person.
        lower: Value,
        /// The greatest rate among those who contribute to this person.
        upper: Value,
    }
    /// The standing of one person. It is exact where one number is known, and otherwise has two bounds.
    #[non_exhaustive]
    pub Standing {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The standing per unit of numeraire, which is the number to compare with a wall.
        reduced: Support,
        /// The same standing as an amount, `reduced` times the numeraire.
        full: Support,
    }
    /// The standing that one act carries, which is the one of its author.
    #[non_exhaustive]
    pub Stamp {
        /// A current act, as an `ACT` key.
        act: Key,
        /// Who wrote it, as an `ACTOR` key.
        author: Key,
        /// The standing of the author per unit of numeraire.
        reduced: Support,
    }
    /// One comparison for one person.
    #[non_exhaustive]
    pub Personal {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The comparison for this person.
        comparison: Comparison,
    }
    /// How one person stands to the wall and to the door. It is shown for everybody and binds only who wrote an act.
    #[non_exhaustive]
    pub Thresholds {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// Whether the standing reaches the present wall.
        wall: Comparison,
        /// Whether the standing reaches the greater of the present wall and the policy.
        door: Comparison,
    }
    /// Three amounts that a person can compare with their gross.
    #[non_exhaustive]
    pub Benchmarks {
        /// The person, as an `ACTOR` key.
        actor: Key,
        /// The gross that just pays for all acts of this person, which is their debit.
        payment: Value,
        /// The gross at which the rate of this person reaches the present wall.
        wall: Value,
        /// The gross at which the rate of this person reaches the greater of the present wall and the policy.
        door: Value,
    }
    /// The standings, and everything they were calculated from.
    #[non_exhaustive]
    pub Solution {
        /// The acts by author and recipient.
        cells: Vec<Cell>,
        /// What each person passes on.
        sources: Vec<Source>,
        /// The range for each person.
        hulls: Vec<Hull>,
        /// The standing of each person, in the order of their keys.
        standing: Vec<Standing>,
        /// The greatest distance between the two ends of a hull.
        width: Support,
        /// The strengths that were tried, in their order.
        attempts: Vec<Attempt>,
        /// The strength that was selected, the first in the list that could be proved.
        rung: Value,
        /// What proves the standings at this strength. Evaluate puts the same into the record.
        image: Image,
    }
    /// The terms of the next epoch, which you enter there as `Present`.
    #[non_exhaustive]
    pub Schedule {
        /// The boundary where these terms apply, as a `BOUNDARY` key.
        boundary: Key,
        /// The numeraire that the controller declared for the next epoch.
        numeraire: Value,
        /// The next wall, which is the next price divided by the next numeraire.
        wall: Value,
        /// What an act will cost in the next epoch.
        price: Value,
        /// The least wall allowed.
        floor: Value,
        /// The policy of the next epoch, carried over or announced.
        policy: Value,
        /// Which part of the rule set the next wall, as a `DECLARATION` key: `hold`, `cap`, `floor` or `inverse`.
        branch: Key,
        /// The wall that the rule asked for, which differs from `wall` by what the grid rounds.
        ideal: Ideal,
    }
    /// A comparison of two numbers or of their bounds.
    #[non_exhaustive]
    pub Tested {
        /// The person whom the comparison is about, if it is about one.
        subject: Option<Key>,
        /// The number that is tested.
        left: Support,
        /// How the left side has to stand to the right one.
        relation: Relation,
        /// The number that it is tested against.
        right: Support,
        /// Whether this was shown, refuted or left open.
        verdict: Verdict,
    }
    // (´alg:pnwidth:show´)
    /// A comparison of the gain at one wall with a fixed number. The gain bounds how strongly influence reacts to a change of
    /// standing.
    #[non_exhaustive]
    pub GainComparison {
        /// The wall at which the gain is taken.
        wall: Value,
        /// Bounds on the gain at this wall.
        left: RangeSupport,
        /// How the gain has to stand to the right side.
        relation: Relation,
        /// The number that the gain is compared with.
        right: Value,
        /// Whether this was shown, refuted or left open.
        verdict: Verdict,
    }
    /// The standings and the tests that need them.
    #[non_exhaustive]
    pub Admission {
        /// The standings with what they follow from.
        solution: Solution,
        /// Whether the bound for the selected strength does not exceed one.
        certificate: Comparison,
        /// One row for each current act.
        stamps: Vec<Stamp>,
        /// The sum of the standings in `stamps`.
        stamp_sum: Support,
        /// This sum divided by the number of current acts, or nothing if there are none.
        mean: Option<Support>,
        /// How far this sum lies above what the door asks of all current acts together, negative below it.
        headroom: Support,
        /// Whether each author of a current act reaches the present wall.
        safety: Vec<Personal>,
        /// Whether the mean reaches the greater of the present wall and the policy.
        door: Comparison,
        /// The same two questions for every single person.
        thresholds: Vec<Thresholds>,
    }
    /// Everything that Evaluate found out about the epoch before it set the next price.
    #[non_exhaustive]
    pub Assessment {
        /// The books of this epoch.
        ledger: Ledger,
        /// Whether each person has received at least what their acts cost.
        solvency: Vec<Personal>,
        /// Whether there are no more current acts than the capacity allows.
        capacity: Comparison,
        /// How many more acts the capacity would allow, negative if there are too many.
        slack: Value,
        /// Whether the present wall is no greater than the policy.
        policy: Comparison,
        /// Whether each person could pay for one more act. This decides nothing.
        balances: Vec<Personal>,
        /// What each person would need for the thresholds. This decides nothing.
        benchmarks: Vec<Benchmarks>,
        /// The tests that need the standings, if everybody can pay.
        admission: AfterSolvency,
    }
    /// Which question a receipt belongs to.
    #[non_exhaustive]
    pub Subject {
        /// The same as `Frame::interpretation`.
        interpretation: Key,
        /// The same as `StandingRules::identity`.
        standing_rules: Key,
        /// The same as `Frame::current`.
        current: Key,
    }
    /// What a route asks nrz. Pairs and nodes count from zero, and the last node is the target.
    /// A wrong link can be written here, because each half tests its own (´alg:pnfirst:admission-stop´).
    pub(crate) Question {
        /// The ranges assigned to variables in order.
        pairs: Vec<Pair>,
        /// Arithmetic operations in evaluation order.
        nodes: Vec<Node>,
        /// What the last node must establish.
        goal: Goal,
    }
    /// The interval assigned to one variable.
    pub(crate) Pair {
        /// The inclusive lower bound.
        lower: Fraction,
        /// The inclusive upper bound.
        upper: Fraction,
    }
    /// A request to add the results at two earlier positions.
    pub(crate) Sum {
        /// The index of the left operand in the list of nodes.
        left: u32,
        /// The index of the right operand in the list of nodes.
        right: u32,
    }
    /// A request to subtract one earlier result from another.
    pub(crate) Difference {
        /// The index of the number being reduced.
        minuend: u32,
        /// The index of the number to subtract.
        subtrahend: u32,
    }
    /// A request to multiply two earlier results.
    pub(crate) Product {
        /// The index of the left operand in the list of nodes.
        left: u32,
        /// The index of the right operand in the list of nodes.
        right: u32,
    }
    /// A request to divide two earlier results.
    pub(crate) Quotient {
        /// The index of the number to divide.
        dividend: u32,
        /// The index of the number to divide by.
        divisor: u32,
    }
    /// A request to raise an earlier result to an exact exponent.
    pub(crate) Power {
        /// The index of the value being raised to a power.
        base: u32,
        /// The exact power to which the base is raised.
        exponent: Fraction,
    }
}

/// What a refusal shows beside its place, so that you can see the mistake without calculating.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Witness {
    /// The part of the act that the place names, if the mistake lies in one.
    pub within: Option<ActField>,
    /// The two things that do not agree, or the calculation that stopped.
    pub shown: Shown,
}

/// A part of an act. The place names the act and the list, and this names the entry.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ActField {
    /// An entry of `incidence`, as it was written or as it should have been.
    Leg(Incidence),
    /// An entry of `mandatory` or `contextual`.
    #[non_exhaustive]
    Coordinate {
        /// The family of the act.
        family: Key,
        /// The name of the coordinate.
        name: Key,
    },
    /// An entry of `act_references` or `profile_references`.
    #[non_exhaustive]
    Reference {
        /// Its position in this list, counted from zero.
        offset: u32,
        /// The act or profile that it names.
        key: Key,
    },
}

/// What a witness shows.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Shown {
    /// Nothing more than the place, because the whole entry is meant.
    Row,
    /// The one thing that is wrong or missing.
    One(Operand),
    /// What was wanted and what was found.
    #[non_exhaustive]
    Both {
        /// What should stand here, or nothing if the entry should not be there.
        expected: Option<Operand>,
        /// What stands here, or nothing if the entry is missing.
        actual: Option<Operand>,
    },
    /// The two positions of the same key, counted from zero.
    Positions(u32, u32),
    /// The comparisons that failed or stayed open.
    Compared(Vec<Comparison>),
    /// The calculation that stopped, mostly because its result was too long.
    #[non_exhaustive]
    Calculation {
        /// `add`, `subtract`, `multiply` or `divide`.
        step: &'static str,
        /// The field that the result was for, mostly one of `Columns`. There is none where the shares of a family are added or
        /// multiplied by their weights.
        column: Option<&'static str>,
        // (´tab:pnfirst:stops´), (´conv:pnset:cost´)
        /// Whose term it was where a sum stopped: the person in a sum over everybody, and the domain among weights and shares.
        term: Option<Key>,
    },
}

/// One thing that a witness shows, of the same kind as the field that it comes from.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Operand {
    /// The name and kind of an object.
    Key(Key),
    /// A number with what it measures and its two boundaries.
    Value(Value),
    /// A number alone, as it was written or calculated.
    Number(Fraction),
    /// The position of a leg.
    Position(u32),
    /// The number of entries in a list.
    Length(usize),
    /// Whether an act is complete, and since when.
    Completion(Completion),
    /// How a number has to stand to its bound.
    Relation(Relation),
    /// What the error of a price is measured in.
    Metric(Metric),
    /// How finely an amount can be divided.
    Granularity(Granularity),
    /// Whether a price is stated exactly or on a grid.
    Delivery(DeliveryTag),
    /// Which evidence for the standings a record holds or needs.
    Image(ImageTag),
    /// The wall that the rule for the next price asks for.
    Ideal(Ideal),
    /// Whether the present price is stated or left to be calculated.
    PriceForm(PriceForm),
    /// Whether the policy goes on or a new one is announced.
    NextPolicy(NextPolicy),
    /// What the number measures.
    Quantity(Quantity),
}

// (´tab:pnfirst:findings´)
/// The numbers behind a finding. Each alternative belongs to one part.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Detail {
    /// For the part Ledger: the books of one person.
    #[non_exhaustive]
    Ledger {
        /// What this person received, paid and wrote.
        account: Box<AuthorColumns>,
        /// The current acts of this person, as `ACT` keys.
        acts: Vec<Key>,
    },
    /// For the part Ledger: the books of everybody together.
    Totals(Box<Columns>),
    /// For the part Allocation: what one person passes on and receives.
    #[non_exhaustive]
    Allocation {
        /// The acts that count for this person.
        cells: Vec<Cell>,
        /// What this person passes on to others.
        source: Box<Source>,
        /// The range in which the standing of this person lies.
        hull: Box<Hull>,
    },
    /// For the part Allocation: the greatest distance between the two ends of a hull.
    Width(Support),
    // (´alg:pnwidth:prefix´)
    /// For the part Attempts: the strength selected. It stands with the attempt that decides. If no attempt could be proved it is
    /// zero.
    Selected(Value),
    /// For the part Equilibrium: the standing of one person.
    Equilibrium(Standing),
    /// For the part Safety: the standings that the current acts of one person carry.
    Safety(Vec<Stamp>),
    /// For the part that refused: what was wrong.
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

/// The answer of Evaluate.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Evaluation {
    /// The facts were refused or the call could not finish, so there is no answer about the epoch.
    #[non_exhaustive]
    Stopped {
        /// Why it stopped and who can do something.
        fault: Fault,
        /// What was found out before it stopped.
        findings: Vec<Finding>,
    },
    /// These acts cannot be written.
    #[non_exhaustive]
    Rejected {
        /// What was found out about the epoch, with the tests that failed.
        assessment: Box<Assessment>,
    },
    /// The acts can be written, but there is no next price.
    #[non_exhaustive]
    Undelivered {
        /// What was found out about the epoch.
        assessment: Box<Assessment>,
        /// Why there is no next price.
        barrier: Barrier,
    },
    /// The acts can be written, and the next price is known.
    #[non_exhaustive]
    Delivered {
        /// What was found out about the epoch.
        assessment: Box<Assessment>,
        /// The terms of the next epoch.
        schedule: Box<Schedule>,
        /// The claim to hand on. Somebody with the same facts can check it.
        record: Box<Record>,
    },
}

// (´tab:pninside:check´)
/// The opening of Check and then its parts, in the order in which it goes through them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Part {
    /// The limits cover the beginning of the call.
    Opening,
    /// The record is well formed and was made from the facts given to Check.
    Association,
    /// The settings and the present terms are supported and fit together.
    Declarations,
    /// The books are calculated, and everybody can pay.
    Ledger,
    /// It is settled who passes on how much to whom.
    Allocation,
    /// The strengths in the record were tried in order, and one is selected.
    Attempts,
    /// The standings are proved.
    Equilibrium,
    /// There are no more current acts than allowed.
    Capacity,
    /// The present wall is no greater than the policy.
    Policy,
    /// The bound for the selected strength does not exceed one.
    Certificate,
    /// Everybody with a current act reaches the wall.
    Safety,
    /// The mean standing over the current acts suffices.
    Door,
    /// The next terms are proved.
    Delivery,
}

/// What Check found out about one part.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FindingState {
    /// It holds.
    Established,
    /// It does not hold.
    Contradicted,
    /// The facts or the record are malformed here, so it cannot be judged.
    Defective,
    /// It stayed open, because a limit ended the call or this release cannot decide it.
    Unresolved,
    /// There is nothing to judge, and `reason` says why.
    Inapplicable,
}

/// One step of Check and what came of it.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Finding {
    /// The part that this step belongs to.
    pub part: Part,
    /// The fact, the entry of the record or the calculation that this step is about.
    pub place: Place,
    /// The person whom this step is about, if it is about one.
    pub subject: Option<Key>,
    /// What came of it.
    pub state: FindingState,
    /// Why it does not hold, stayed open or had nothing to judge. There is none for what holds.
    pub reason: Option<Reason>,
    /// The comparisons that were made.
    pub evidence: Vec<Comparison>,
    /// The numbers behind it, or what was refused.
    pub detail: Option<Detail>,
}

/// The answer of Check.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Judgment {
    /// How far Check came. The parts after this one were not looked at.
    pub reached: Part,
    /// The steps in their order. Unless the record is valid, the last one shows what decided. There is none if the limits do
    /// not even cover the opening.
    pub findings: Vec<Finding>,
    /// What follows for the record.
    pub conclusion: Conclusion,
}

/// What follows for the record. Only `Valid` gives you numbers to go on with.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Conclusion {
    /// The record follows from your facts. Take the numbers from here and not from the record.
    #[non_exhaustive]
    Valid {
        /// The books of this epoch.
        ledger: Box<Ledger>,
        /// The standing of each person, in the order of their keys.
        standing: Vec<Standing>,
        /// The terms of the next epoch.
        schedule: Box<Schedule>,
    },
    /// The record is wrong, the facts are malformed or contradict each other, or the epoch cannot be written. The last
    /// finding shows which.
    Invalid,
    /// The epoch holds, but there is no next price.
    #[non_exhaustive]
    Undelivered {
        /// Why there is no next price.
        barrier: Barrier,
    },
    /// The call could not finish. This says nothing against the record.
    #[non_exhaustive]
    NotEstablished {
        /// Why it stopped and who can do something. Its witness, if there is one, stands in the last finding.
        fault: Fault,
    },
}

/// A completed choice. Each call spells the branch by itself, and only the Schedule dates the ideal, because its vintage
/// depends on the branch (´alg:pnwidth:schedule´). The search on a grid needs the proved direction of an inverse
/// (´cond:pnwidth:halve´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Choice {
    Chosen {
        /// The part of the rule that applies, by its name in `Schedule::branch`.
        branch: Key,
        /// The wall that this branch asks for.
        ideal: Fraction,
    },
    Inverse {
        /// The part of the rule that applies, by its name in `Schedule::branch`.
        branch: Key,
        /// The direction in which the inverse is monotone.
        direction: Direction,
        /// The gain that the wall has to give.
        target: Fraction,
    },
    Undecided(Comparison),
}

// (´tab:pnwidth:price´)
/// Why an epoch ends without a next price. With `grid` and `next policy` there cannot be one under these declarations, and with
/// `branch`, `selection` and `no exact price` none could be proved.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Barrier {
    /// Why there is none, as a code to match and a sentence to read.
    pub reason: Reason,
    /// The comparison that failed or stayed open.
    pub evidence: Comparison,
}

/// What a place belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Projection {
    /// The facts that you passed.
    Causes,
    /// The record. The copy of the facts in it begins with `record.causes.`.
    Record,
    /// A calculation, which has no field of its own. Its name begins with `Epoch.` or is `account`.
    Epoch,
}

// (´conv:pnwidth:attempt´)
/// Where something was refused or tested. Follow the names of the fields from `Causes` or `Record`.
/// A bracket holds the key of an entry that is missing, as in `controller.rules[deadband]` or
/// `standing_rules.coordinates[Opinion,reaction]`. In `standing_rules.masses[Opinion]` it names the family whose shares are
/// meant together, mostly because they do not total 1.
/// What the copy in a record lacks stands at its position in your own list. A missing weight stands at the row of `masses` that
/// needs it, and a missing attempt at the position where it should stand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Place {
    /// Whether the path starts at your facts, at the record or at a calculation.
    pub projection: Projection,
    /// The path, such as `entering.gross` or `record.attempts.support.lower`.
    pub field: &'static str,
    /// The position in the list that the path names, counted from zero. There is none for a missing entry.
    pub row: Option<u32>,
}

/// Which of the three limits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Category {
    /// Bytes read from your facts and the record.
    Read,
    /// Bytes set aside for copies and results.
    Storage,
    /// Steps of calculation.
    Work,
}

/// The limit that ended a call. What was spent until then stands in the fault.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Exhausted {
    /// Which limit to raise.
    pub category: Category,
    /// What you had set for the whole call.
    pub limit: u64,
    /// What the next step alone would have cost. The rest of the call needs more.
    pub requested: u64,
}

// (´expl:pnapi:class´)
/// Who can do something about a fault.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FaultKind {
    /// The facts are malformed or contradict each other, so correct them.
    InvalidRequest,
    /// The facts may be right, but this release cannot calculate with them.
    Unsupported,
    /// Something that the calculation rests on is not proved. No call gives this kind yet.
    PremiseNotEstablished,
    /// A limit was too small, so raise it and ask again.
    ResourceExhausted(Exhausted),
    // (´alg:pnwidth:scalar´)
    /// The highest precision, which stands here in bits, left the question open. Larger limits do not help.
    PrecisionExhausted(u32),
    /// The arithmetic was interrupted, so ask again.
    Interrupted,
    /// The library made a mistake, so report it.
    BackendFailure,
}

/// Which of the two calls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Operation {
    /// Calculate an epoch.
    Evaluate,
    /// Check a record.
    Check,
}

/// Where a fault came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Origin {
    /// From the facts or the record.
    Input,
    /// From a limit, or from the highest precision.
    Limit,
    /// From the arithmetic inside the library.
    Backend,
}

/// Why a call stopped.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Fault {
    /// What was wrong, if there is something to show.
    pub witness: Option<Box<Witness>>,
    /// Who can do something about it.
    pub kind: FaultKind,
    /// The call that stopped.
    pub operation: Operation,
    /// The field or the calculation at which it stopped.
    pub place: Place,
    /// Why it stopped there, as a code to match and a sentence to read.
    pub reason: Reason,
    /// How far the call had come.
    pub phase: Phase,
    /// Where the fault came from.
    pub origin: Origin,
    /// What the call had been charged until then.
    pub spent: Usage,
    /// How much of this work was spent in the exact arithmetic.
    pub child_work: u64,
}
