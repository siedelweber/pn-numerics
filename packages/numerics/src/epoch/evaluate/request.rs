//! Establish the subject in the first four steps of (´tab:pnfirst:priority´). The functions stand in the order of the steps.

use crate::epoch::reason::Reason;
use std::cmp::Ordering;

use super::super::account::Account;
use super::super::arithmetic::producer;
use super::super::leaves::{self, Field, Leaf, at, place};
use super::super::ordering::{Index, compare, compare_leg, legs, sorted};
use super::super::values::Projection::Causes as Input;
use super::super::values::{
    Act, ActField, Anchor, Causes, Completion, Coordinate, Fault, FaultKind, Fraction, Granularity, Gross, Incidence, Key, Mass,
    Metric, Named, NextPolicy, Operand, Place, PriceForm, PriorAmounts, Quantity, Relation, Representation, Rule, Settlement,
    Shown, StandingRules, Value,
};
use super::refusal::{
    both, compared, context, coordinate, inside, key_stop, leg_stop, position, positions, show, unequal, unit, value_failure,
};
use super::{CURRENT, FUNDS, current_zero, literal};

// One row of (´tab:pnacts:families´). `first` is the kind at the end of Binary or of A, and only a paired row has a T and so
// a `last`. `names` stand in the order in which they are added and looked for. The other three are places of a refusal.
// `shared` says two things, because the same three families form one cell of several acts and can reach the person of a
// Profile. Only Accept and Ratify reach somebody through an event, so `allocation` asks for these two by name and no other
// row carries a column for it (´alg:pntrade:events´).
pub(super) struct Family {
    pub(super) shared: bool,
    pub(super) name: &'static str,
    first: u8,
    last: Option<u8>,
    pub(super) names: &'static [&'static str],
    clip: &'static str,
    mass: &'static str,
    gaps: &'static [&'static str],
}

macro_rules! family {
    ($shared:literal, $name:literal, $first:expr, $last:expr, [$($column:literal),*]) => {
        Family {
            shared: $shared,
            name: $name,
            first: $first,
            last: $last,
            names: &[$($column),*],
            clip: concat!("standing_rules.families[", $name, "]"),
            mass: concat!("standing_rules.masses[", $name, "]"),
            gaps: &[$(concat!("standing_rules.coordinates[", $name, ",", $column, "]")),*],
        }
    };
}

// No Key has this kind. It stands for each of the eight nodes (´conv:pnacts:node´).
const ANY: u8 = u8::MAX;
// Registration and Opinion, which standing rules may declare alone (´dec:pnacts:declared´).
const BASIC: usize = 2;
const TABLE: [Family; 19] = [
    family!(false, "Registration", Key::PROFILE, None, []),
    family!(true, "Opinion", ANY, None, ["polarity", "reaction"]),
    family!(true, "Reference", ANY, Some(ANY), ["enthusiasm", "effort"]),
    family!(true, "Invitation", Key::CHAT, Some(Key::PROFILE), ["urgency", "formality"]),
    family!(false, "Publish", ANY, None, ["attachment"]),
    family!(false, "Owner", ANY, None, ["attachment"]),
    family!(false, "Affinity", ANY, None, ["association", "attraction"]),
    family!(false, "Join Request", ANY, None, ["urgency", "formality"]),
    family!(false, "Tag", ANY, Some(Key::TYPE), ["relevance", "confidence"]),
    family!(false, "Review", ANY, Some(Key::COMMENT), ["enthusiasm", "effort"]),
    family!(false, "Send", Key::CHAT, Some(Key::MESSAGE), ["importance"]),
    family!(false, "Bid", Key::ITEM, Some(Key::OFFER), ["generosity", "urgency"]),
    family!(
        false,
        "Participant",
        Key::CHAT,
        Some(Key::CHAT),
        ["interactivity", "responsibility"]
    ),
    family!(false, "Withdraw", ANY, None, []),
    family!(false, "Rescind", ANY, None, []),
    family!(false, "Leave", ANY, None, []),
    family!(false, "De-invite", Key::CHAT, Some(Key::PROFILE), []),
    family!(false, "Accept", Key::ACTOR, None, ["comfort", "equity"]),
    family!(false, "Ratify", Key::ACTOR, None, ["comfort", "equity"]),
];

impl Family {
    pub(super) fn legs(&self) -> usize {
        1 + usize::from(self.last.is_some())
    }

    fn column(&self, a: &mut Account, name: &Key) -> Result<Option<usize>, Fault> {
        for (i, column) in self.names.iter().enumerate() {
            if a.equal(&name.bytes, column.as_bytes())? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
}

fn lookup(a: &mut Account, key: &Key) -> Result<Option<usize>, Fault> {
    for (i, row) in TABLE.iter().enumerate() {
        if a.equal(&key.bytes, row.name.as_bytes())? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

// No row for a name that the forms refuse. The control of the grouping has one, to vary the family alone
// (´tab:pnfirst:controls´).
pub(super) fn row_for(a: &mut Account, act: &Act) -> Result<Option<&'static Family>, Fault> {
    Ok(lookup(a, &act.family)?.map(|i| &TABLE[i]))
}

// The row of an act that has passed the forms.
pub(super) fn family(a: &mut Account, act: &Act) -> Result<&'static Family, Fault> {
    row_for(a, act)?.ok_or_else(|| a.fault(FaultKind::BackendFailure, place(Input, CURRENT), Reason::IDENTITY))
}

// Which rows the clips name, and whether anything named needs them all. An act, a mass or a coordinate of another family is
// enough for that (´dec:pnacts:declared´).
struct Listed {
    clips: [bool; TABLE.len()],
    all: bool,
}

struct Declaration<'a> {
    rep: &'a Representation,
    root: &'static str,
    selection: &'static str,
    tie: &'static str,
    quantum: &'static str,
    limit: &'static str,
}

// Keep the present before the successor in every pass (´alg:pnwidth:declare´).
fn representations(c: &Causes) -> [Declaration<'_>; 2] {
    [
        Declaration {
            rep: &c.present.representation,
            root: "present.representation",
            selection: "present.representation.delivery.selection",
            tie: "present.representation.delivery.tie",
            quantum: "present.representation.delivery.quantum",
            limit: "present.representation.limit",
        },
        Declaration {
            rep: &c.controller.next_representation,
            root: "controller.next_representation",
            selection: "controller.next_representation.delivery.selection",
            tie: "controller.next_representation.delivery.tie",
            quantum: "controller.next_representation.delivery.quantum",
            limit: "controller.next_representation.limit",
        },
    ]
}

pub(super) const PRIOR: &str = "entering.prior";
const P: &str = "entering.prior_amounts";

macro_rules! act_field {
    ($prior:expr, $suffix:literal) => {
        if $prior {
            concat!("entering.prior.", $suffix)
        } else {
            concat!("entering.current.", $suffix)
        }
    };
}
pub(super) use act_field;

fn catalogue(c: &Causes) -> impl Iterator<Item = (bool, usize, &Act)> {
    c.entering
        .prior
        .iter()
        .enumerate()
        .map(|(i, act)| (true, i, act))
        .chain(c.entering.current.iter().enumerate().map(|(i, act)| (false, i, act)))
}

const ANCHORS: &str = "frame.anchors";

// Siblings read the fields but cannot build a Subject, because only this module checks its premises (´tab:pnfirst:exports´).
pub(super) struct Subject<'a> {
    pub(super) profiles: Index<'a, Anchor>,
    pub(super) maps: Maps<'a>,
    pub(super) quantities: Quantities,
    pub(super) causes: &'a Causes,
    pub(super) u: producer::Number,
    pub(super) price: producer::Number,
    pub(super) wall: producer::Number,
    pub(super) next_u: producer::Number,
    pub(super) steps: super::price::Steps,
    _sealed: (),
}

impl Subject<'_> {
    /// The accepted list of masses answers for reach, fence, image and price alike (´alg:pnwidth:join-four´).
    pub(super) fn depth(&self) -> usize {
        self.causes.standing_rules.depth_masses.len()
    }
}

// Current acts stand by identity in `acts` and by author in `writers`, prior ones in `history` and `earlier`
// (´tab:pnsecond:who´).
pub(super) struct Maps<'a> {
    pub(super) acts: Index<'a, Act>,
    pub(super) writers: Index<'a, Act>,
    pub(super) history: Index<'a, Act>,
    pub(super) earlier: Index<'a, Act>,
    pub(super) amounts: Index<'a, PriorAmounts>,
    anchors: Index<'a, Anchor>,
    pub(super) funding: Index<'a, Gross>,
    pub(super) families: Index<'a, Key>,
    weights: Index<'a, Named>,
    masses: Index<'a, Mass>,
    pub(super) sales: Sales<'a>,
}

pub(super) struct Quantities {
    pub(super) amount: Quantity,
    pub(super) per_act: Quantity,
}

// The depth that the settings admit. Whatever is calculated behind them reads its own from the accepted profile
// (´alg:pnwidth:join-four´).
pub(super) const DEPTH: usize = 4;

// The four steps in their order. Each finishes before the next.
pub(super) fn prepare<'a>(account: &mut Account, causes: &'a Causes) -> Result<Subject<'a>, Fault> {
    account.open()?;
    prepared(account, causes)
}

/// The same steps for a caller that has paid for the opening (´alg:pnwidth:settings´).
pub(in crate::epoch) fn settings(a: &mut Account, causes: &Causes) -> Result<(), Fault> {
    prepared(a, causes).map(drop)
}

fn prepared<'a>(account: &mut Account, causes: &'a Causes) -> Result<Subject<'a>, Fault> {
    account.import(causes)?;
    account.subject(
        &causes.frame.interpretation,
        &causes.standing_rules.identity,
        &causes.frame.current,
    )?;
    for (field, key, edition) in [
        ("frame.math", &causes.frame.math, b"FirstMath".as_slice()),
        ("frame.form", &causes.frame.form, b"FirstRecord".as_slice()),
    ] {
        let known = account.equal(&[key.tag], &[Key::DECLARATION])? && account.equal(&key.bytes, edition)?;
        if !known {
            let fault = account.fault(FaultKind::Unsupported, place(Input, field), Reason::EDITION);
            let operand = Operand::Key(account.keep(key)?);
            return Err(show(account, fault, None, Shown::One(operand))?);
        }
    }

    let quantities = Quantities {
        amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
        per_act: Quantity::AmountPerAct(account.keep(&causes.frame.unit)?),
    };
    let maps = kinds_and_duplicates(account, causes, &quantities)?;
    let all = forms(account, causes)?;
    let families = declarations(account, causes, maps.families.rows(), all)?;
    act_coordinates(account, causes)?;

    subject_and_spelling(account, causes, &quantities)?;
    act_coverage(account, &maps)?;
    profile_coverage(account, &causes.standing_rules, &families, &maps)?;
    let subject = bounds_and_identities(account, causes, maps, quantities)?;
    normalization(account, &subject)?;
    supported(account, &subject)?;
    Ok(subject)
}

enum Expect<'a> {
    // Only a listed family fixes the kind of an end (´tab:pnfirst:priority´), (´tab:pnfirst:names´). An Actor is always
    // the source. Profile stands for any other end, whose kind `endpoint_kind` finds (´conv:pnacts:node´).
    Endpoint(&'a Key, u8),
    Key(&'a Key, u8),
    // The missing roles of an incomplete act. Their kinds are tested before the form pass refuses the act.
    Roles(&'a [Key]),
    Magnitude(&'a Value, &'a Quantity, &'a Key, Option<&'static str>),
    // Read elsewhere: editions in `prepare`, relations and forms in `declarations`, metrics in `expect` itself.
    // The form pass reads the overrides. Leg positions are scalars checked in incidence.
    Elsewhere,
}

// Only the two ends have one supported number (´alg:pnwidth:fixed´).
fn fixed_rung(leaf: &Leaf<'_>, causes: &Causes) -> Option<&'static str> {
    match leaf.place.row {
        Some(0) => Some("1"),
        Some(i) if i as usize + 1 == causes.standing_rules.rungs.len() => Some("0"),
        _ => None,
    }
}

fn grid_value<'a>(v: &'a Value, metric: &Metric, price: &'a Quantity, boundary: &'a Key) -> Expect<'a> {
    let quantity = match metric {
        Metric::Price => price,
        Metric::Wall => &Quantity::Ratio,
    };
    Expect::Magnitude(v, quantity, boundary, None)
}

// What each leaf may hold (´def:pnfirst:subjects´), including the sole admitted settings (´dec:pnfirst:settings´).
fn expect<'a>(leaf: &Leaf<'a>, causes: &'a Causes, quantities: &'a Quantities) -> Expect<'a> {
    use Expect::{Elsewhere, Magnitude, Roles};
    use Field as F;
    let per_act = &quantities.per_act;
    let (now, next) = (&causes.frame.current, &causes.frame.successor);
    match leaf.field {
        F::PriorActor(k) | F::PriorAuthor(k) | F::AnchorActor(k) | F::GrossActor(k) | F::ActAuthor(k) => {
            Expect::Key(k, Key::ACTOR)
        }
        F::AnchorProfile(k) | F::ProfileReference(k) => Expect::Key(k, Key::PROFILE),
        F::PriorIdentity(k)
        | F::ActIdentity(k)
        | F::AnchorRegistration(k)
        | F::ActReference(k)
        | F::PersistentAccept(k)
        | F::PersistentRatify(k)
        | F::NewAccept(k)
        | F::NewRatify(k) => Expect::Key(k, Key::ACT),
        F::LegRole(k) => Expect::Key(k, Key::ROLE),
        F::PriorCompletion(Completion::Incomplete(roles)) | F::ActCompletion(Completion::Incomplete(roles)) => Roles(roles),
        F::PriorGross(v) | F::PriorDebit(v) | F::GrossAmount(v) => Magnitude(v, &quantities.amount, now, None),
        F::PriorSource(k) | F::ActSource(k) => Expect::Endpoint(k, Key::ACTOR),
        F::PriorTarget(k) | F::ActTarget(k) | F::LegEndpoint(k) => Expect::Endpoint(k, Key::PROFILE),
        F::PriorCompletion(Completion::Complete(k))
        | F::ActCompletion(Completion::Complete(k))
        | F::Current(k)
        | F::Successor(k)
        | F::Boundary(k)
        | F::NextBoundary(k)
        | F::RepresentationBoundary(k)
        | F::PersistentBoundary(k)
        | F::NewBoundary(k)
        | F::NextRepresentationBoundary(k) => Expect::Key(k, Key::BOUNDARY),
        F::MandatoryName(k)
        | F::ContextualName(k)
        | F::PriorFamily(k)
        | F::ActFamily(k)
        | F::Interpretation(k)
        | F::Unit(k)
        | F::Identity(k)
        | F::Law(k)
        | F::Activation(k)
        | F::Gain(k)
        | F::Lemma(k)
        | F::RepresentationUnit(k)
        | F::NextRepresentationUnit(k)
        | F::RepresentationSelection(k)
        | F::NextSelection(k)
        | F::RepresentationTie(k)
        | F::NextTie(k)
        | F::RuleName(k)
        | F::Family(k)
        | F::CoordinateFamily(k)
        | F::CoordinateName(k)
        | F::MassFamily(k)
        | F::ParameterName(k)
        | F::ThresholdName(k) => Expect::Key(k, Key::DECLARATION),
        F::WeightName(k) | F::MassDomain(k) => Expect::Key(k, Key::DOMAIN),
        F::PersistentItem(k) | F::NewItem(k) => Expect::Key(k, Key::ITEM),
        F::PersistentSeller(k) | F::PersistentBuyer(k) | F::NewSeller(k) | F::NewBuyer(k) => Expect::Key(k, Key::ACTOR),
        F::Override(_)
        | F::LegPosition(_)
        | F::Price(PriceForm::RecoverFromProduct)
        | F::NextPolicy(NextPolicy::Carry)
        | F::Math(_)
        | F::Form(_)
        | F::Granularity(_)
        | F::RepresentationDelivery(_)
        | F::NextDelivery(_)
        | F::RepresentationMetric(_)
        | F::NextMetric(_)
        | F::RepresentationRelation(_)
        | F::NextRelation(_)
        | F::RuleRelation(_)
        | F::ThresholdRelation(_) => Elsewhere,
        F::Numeraire(v) | F::Price(PriceForm::Supplied(v)) => Magnitude(v, per_act, now, None),
        F::MandatoryValue(v) | F::ContextualValue(v) | F::Floor(v) | F::Wall(v) | F::Policy(v) => {
            Magnitude(v, &Quantity::Ratio, now, None)
        }
        F::Capacity(v) => Magnitude(v, &Quantity::Count, now, None),
        F::RepresentationLimit(v) | F::RepresentationOrigin(v) | F::RepresentationQuantum(v) => {
            grid_value(v, &causes.present.representation.metric, per_act, now)
        }
        F::NextLimit(v) | F::NextOrigin(v) | F::NextQuantum(v) => {
            grid_value(v, &causes.controller.next_representation.metric, per_act, next)
        }
        F::NextNumeraire(v) => Magnitude(v, per_act, next, None),
        F::NextPolicy(NextPolicy::Announced(v)) => Magnitude(v, &Quantity::Ratio, next, None),
        F::Full(v) | F::Upper(v) | F::DepthMass(v) | F::Hop(v) => Magnitude(v, &Quantity::Ratio, now, Some("1")),
        F::Deadband(v)
        | F::AbsoluteCap(v)
        | F::RelativeCap(v)
        | F::SelfBase(v)
        | F::Weight(v)
        | F::MassValue(v)
        | F::Margin(v) => Magnitude(v, &Quantity::Ratio, now, None),
        F::Lower(v) => Magnitude(v, &Quantity::Ratio, now, Some("-1")),
        F::Parameter(v) => Magnitude(v, &Quantity::Ratio, now, Some("1/400")),
        F::Depth(v) => Magnitude(v, &Quantity::Count, now, Some("4")),
        F::Rung(v) => Magnitude(v, &Quantity::Ratio, now, fixed_rung(leaf, causes)),
    }
}

// Step 2. Unknown kinds wait until the repeated keys are known.
fn kinds_and_duplicates<'a>(account: &mut Account, causes: &'a Causes, quantities: &Quantities) -> Result<Maps<'a>, Fault> {
    let mut waiting = None;
    leaves::walk(account, causes, |account, leaf| {
        let mut unknown = None;
        let result = match expect(&leaf, causes, quantities) {
            Expect::Key(key, tag) => key_kind(account, key, tag, leaf.place, &mut unknown),
            Expect::Roles(roles) => role_kinds(account, leaf.place, roles, &mut unknown),
            Expect::Magnitude(value, ..) => shape_value(account, leaf.place, value, &mut unknown),
            Expect::Endpoint(key, tag) => {
                let Some(kind) = endpoint_kind(account, causes, &leaf, tag, key)? else {
                    return Ok(());
                };
                key_kind(account, key, kind, leaf.place, &mut unknown)
            }
            Expect::Elsewhere => Ok(()),
        };
        if let Err(fault) = result {
            return Err(context(account, causes, &leaf, fault)?);
        }
        if let Some(key) = unknown
            && waiting.is_none()
        {
            waiting = Some((leaf, key));
        }
        Ok(())
    })?;
    // The compiler does not notice a missing call. Every list that is a map needs one (´dec:pnfirst:order´).
    let p = &causes.standing_rules;
    let families = unique(account, "standing_rules.families", &p.families, |k| (k, None))?;
    unique(account, "controller.rules", &causes.controller.rules, |r| (&r.name, None))?;
    unique(account, "standing_rules.thresholds", &p.thresholds, |r| (&r.name, None))?;
    unique(account, "standing_rules.parameters", &p.parameters, |r| (&r.name, None))?;
    let weights = unique(account, "standing_rules.weights", &p.weights, |r| (&r.name, None))?;
    let masses = unique(account, "standing_rules.masses", &p.masses, |r| (&r.family, Some(&r.domain)))?;
    unique(account, "standing_rules.coordinates", &p.coordinates, |r| {
        (&r.family, Some(&r.name))
    })?;
    let entering = &causes.entering;
    let history = unique(account, PRIOR, &entering.prior, |r| (&r.identity, None))?;
    let amounts = unique(account, P, &entering.prior_amounts, |r| (&r.actor, None))?;
    let acts = unique(account, CURRENT, &entering.current, |r| (&r.identity, None))?;
    let earlier = sorted(account, &entering.prior, |r| (&r.author, None))?;
    // Several acts may have the same author. This index serves only membership and whole runs.
    let writers = sorted(account, &entering.current, |r| (&r.author, None))?;
    let anchors = unique(account, ANCHORS, &causes.frame.anchors, |r| (&r.actor, None))?;
    let funding = unique(account, FUNDS, &entering.gross, |r| (&r.actor, None))?;
    for (prior, i, act) in catalogue(causes) {
        account.visit()?;
        inner_maps(account, prior, i, act)?;
    }
    // The positions belong to different lists (´conv:pnsecond:defects´).
    if !history.rows().is_empty() {
        for &(j, act) in acts.rows() {
            account.visit()?;
            if let Some((i, _)) = history.find(account, (&act.identity, None))? {
                let fault = account.fault(FaultKind::InvalidRequest, at(place(Input, CURRENT), j), Reason::DUPLICATE);
                return Err(show(account, fault, None, Shown::Positions(position(i), position(j)))?);
            }
        }
    }
    let sales = event_keys(account, causes)?;
    if let Some((leaf, key)) = waiting {
        let fault = account.fault(FaultKind::Unsupported, leaf.place, Reason::KIND);
        let operand = Operand::Key(account.keep(key)?);
        let fault = show(account, fault, None, Shown::One(operand))?;
        return Err(context(account, causes, &leaf, fault)?);
    }
    Ok(Maps {
        acts,
        writers,
        history,
        earlier,
        amounts,
        anchors,
        funding,
        families,
        weights,
        masses,
        sales,
    })
}

// Only unknown kinds and oversized supplied numbers wait (´rule:pnfirst:competing´).
// Borrow the operand until the end of its pass. A superseded refusal never builds a witness.
fn key_kind<'a>(
    account: &mut Account,
    key: &'a Key,
    tag: u8,
    location: Place,
    unknown: &mut Option<&'a Key>,
) -> Result<(), Fault> {
    if account.equal(&[key.tag], &[tag])? {
        return Ok(());
    }
    if !key.known() {
        unknown.get_or_insert(key);
        return Ok(());
    }
    let fault = account.fault(FaultKind::InvalidRequest, location, Reason::KIND);
    let actual = Operand::Key(account.keep(key)?);
    Err(show(account, fault, None, Shown::One(actual))?)
}

fn role_kinds<'a>(account: &mut Account, location: Place, roles: &'a [Key], unknown: &mut Option<&'a Key>) -> Result<(), Fault> {
    for role in roles {
        account.visit()?;
        key_kind(account, role, Key::ROLE, location, unknown)?;
    }
    Ok(())
}

fn shape_value<'a>(account: &mut Account, location: Place, value: &'a Value, unknown: &mut Option<&'a Key>) -> Result<(), Fault> {
    key_kind(account, &value.boundary, Key::BOUNDARY, location, unknown)?;
    key_kind(account, &value.vintage, Key::BOUNDARY, location, unknown)?;
    if let Some(key) = unit(&value.quantity) {
        key_kind(account, key, Key::DECLARATION, location, unknown)?;
    }
    Ok(())
}

// The kind that an end must have, or nothing where its family is not listed. Each of the eight nodes is right for itself
// where any will do, so that it pays the same comparison as a Profile (´conv:pnacts:node´).
fn endpoint_kind(a: &mut Account, c: &Causes, leaf: &Leaf<'_>, tag: u8, key: &Key) -> Result<Option<u8>, Fault> {
    let loc = leaf.place;
    let Some(index) = loc.row else {
        return Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
    };
    a.visit()?;
    let list = if leaf.prior_child() || matches!(leaf.field, Field::PriorSource(_) | Field::PriorTarget(_)) {
        &c.entering.prior
    } else {
        &c.entering.current
    };
    let act = &list[index as usize];
    if !a.equal(&[act.family.tag], &[Key::DECLARATION])? {
        return Ok(None);
    }
    let Some(row) = row_for(a, act)? else {
        return Ok(None);
    };
    let kind = if tag == Key::ACTOR {
        tag
    } else if let Some(last) = row.last {
        if let Field::LegEndpoint(_) = leaf.field {
            a.visit()?;
            let offset = leaf
                .inner
                .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))? as usize;
            let role = &act.incidence[offset].role;
            // No column says what stands at the end of an unlisted role (´tab:pnacts:tests´).
            if !a.equal(&[role.tag], &[Key::ROLE])? {
                return Ok(None);
            }
            if a.equal(&role.bytes, b"A")? {
                row.first
            } else if a.equal(&role.bytes, b"T")? {
                last
            } else {
                return Ok(None);
            }
        } else {
            last
        }
    } else {
        row.first
    };
    Ok(Some(match kind {
        ANY if matches!(key.tag, Key::ITEM | Key::CHAT..=Key::CONTENT) => key.tag,
        ANY => Key::PROFILE,
        _ => kind,
    }))
}

// The list of the event gives the place, whichever list its acts stand in (´tab:pntrade:tests´).
macro_rules! event_field {
    ($old:expr, $field:literal) => {
        if $old {
            concat!("entering.persistent_settlements.", $field)
        } else {
            concat!("entering.new_settlements.", $field)
        }
    };
}

// The events by either key, the persistent list first.
pub(super) struct Sales<'a> {
    pub(super) accepts: [Index<'a, Settlement>; 2],
    pub(super) ratifies: [Index<'a, Settlement>; 2],
}

// Both keys within each list and only then across the two, the persistent list first and the Accept before the Ratify
// (´tab:pntrade:tests´).
pub(super) fn event_keys<'a>(a: &mut Account, c: &'a Causes) -> Result<Sales<'a>, Fault> {
    let old = &c.entering.persistent_settlements;
    let new = &c.entering.new_settlements;
    let accepts = [
        unique(a, event_field!(true, "accept"), old, |r| (&r.accept, None))?,
        unique(a, event_field!(false, "accept"), new, |r| (&r.accept, None))?,
    ];
    let ratifies = [
        unique(a, event_field!(true, "ratify"), old, |r| (&r.ratify, None))?,
        unique(a, event_field!(false, "ratify"), new, |r| (&r.ratify, None))?,
    ];
    for ([before, after], field) in [
        (&accepts, event_field!(false, "accept")),
        (&ratifies, event_field!(false, "ratify")),
    ] {
        if before.rows().is_empty() {
            continue;
        }
        for &(j, row) in after.rows() {
            a.visit()?;
            if let Some((i, _)) = before.find(a, after.key(row))? {
                let fault = a.fault(FaultKind::InvalidRequest, at(place(Input, field), j), Reason::DUPLICATE);
                return Err(show(a, fault, None, Shown::Positions(position(i), position(j)))?);
            }
        }
    }
    Ok(Sales { accepts, ratifies })
}

fn unique<'a, T>(
    account: &mut Account,
    field: &'static str,
    rows: &'a [T],
    keys: fn(&T) -> (&Key, Option<&Key>),
) -> Result<Index<'a, T>, Fault> {
    let index = sorted(account, rows, keys)?;
    for pair in index.rows().windows(2) {
        account.visit()?;
        let (i, left) = pair[0];
        let (j, right) = pair[1];
        let (first, second) = keys(left);
        let (other, tail) = keys(right);
        if account.same(first, other)?
            && match (second, tail) {
                (Some(a), Some(b)) => account.same(a, b)?,
                (None, None) => true,
                _ => false,
            }
        {
            let location = at(place(Input, field), j);
            return Err(positions(account, location, Reason::DUPLICATE, i, j)?);
        }
    }
    Ok(index)
}

fn inner_maps(a: &mut Account, prior: bool, i: usize, act: &Act) -> Result<(), Fault> {
    let index = legs(a, &act.incidence, |leg| (&leg.role, &leg.endpoint, leg.position))?;
    for pair in index.rows().windows(2) {
        a.visit()?;
        let (x, left) = pair[0];
        let (y, right) = pair[1];
        if compare_leg(a, index.key(left), index.key(right))?.is_eq() {
            let fault = positions(
                a,
                at(place(Input, act_field!(prior, "incidence")), i),
                Reason::DUPLICATE,
                x,
                y,
            )?;
            return Err({
                let leg = a.keep(right)?;
                inside(a, fault, ActField::Leg(leg))
            });
        }
    }
    for (field, rows) in [
        (act_field!(prior, "mandatory"), &act.mandatory),
        (act_field!(prior, "contextual"), &act.contextual),
    ] {
        let index = sorted(a, rows, |r| (&r.name, None))?;
        for pair in index.rows().windows(2) {
            a.visit()?;
            let (x, left) = pair[0];
            let (y, right) = pair[1];
            if a.same(&left.name, &right.name)? {
                let fault = positions(a, at(place(Input, field), i), Reason::DUPLICATE, x, y)?;
                let within = ActField::Coordinate {
                    family: a.keep(&act.family)?,
                    name: a.keep(&right.name)?,
                };
                return Err(inside(a, fault, within));
            }
        }
    }
    for (field, rows) in [
        (act_field!(prior, "act_references"), &act.act_references),
        (act_field!(prior, "profile_references"), &act.profile_references),
    ] {
        let index = sorted(a, rows, |r| (r, None))?;
        for pair in index.rows().windows(2) {
            a.visit()?;
            let (x, left) = pair[0];
            let (y, right) = pair[1];
            if a.same(left, right)? {
                let fault = positions(a, at(place(Input, field), i), Reason::DUPLICATE, x, y)?;
                let within = ActField::Reference {
                    offset: position(y),
                    key: a.keep(right)?,
                };
                return Err(inside(a, fault, within));
            }
        }
    }
    Ok(())
}

// No override, then family, completion and roles of each act (´tab:pnfirst:priority´), step 3.
// The answer says whether an act needs every family declared (´dec:pnacts:declared´).
fn forms(a: &mut Account, c: &Causes) -> Result<bool, Fault> {
    if let Some(row) = c.frame.overrides.first() {
        a.visit()?;
        return Err(key_stop(a, at(place(Input, "frame.overrides"), 0), Reason::FORM, &row.name)?);
    }
    let mut all = false;
    for (prior, i, act) in catalogue(c) {
        a.visit()?;
        let loc = at(place(Input, act_field!(prior, "family")), i);
        let index = declared(a, &act.family, loc)?;
        all |= index >= BASIC;
        if let Completion::Incomplete(_) = &act.completion {
            let fault = a.fault(
                FaultKind::Unsupported,
                at(place(Input, act_field!(prior, "completion")), i),
                Reason::FORM,
            );
            let operand = Operand::Completion(a.keep(&act.completion)?);
            return Err(show(a, fault, None, Shown::One(operand))?);
        }
        for leg in &act.incidence {
            a.visit()?;
            let valid = if TABLE[index].last.is_some() {
                a.equal(&leg.role.bytes, b"A")? || a.equal(&leg.role.bytes, b"T")?
            } else {
                a.equal(&leg.role.bytes, b"Binary")?
            };
            if !valid {
                return Err(leg_stop(a, prior, i, leg, Reason::NAME, None)?);
            }
        }
    }
    Ok(all)
}

/// Resolve every name and relation before reporting the first gap.
fn declarations(account: &mut Account, causes: &Causes, family_order: &[(usize, &Key)], all: bool) -> Result<Listed, Fault> {
    const RULES: [(&[u8], Relation, &str); 5] = [
        (b"deadband", Relation::LessEqual, "controller.rules[deadband]"),
        (b"absolute-cap", Relation::LessEqual, "controller.rules[absolute-cap]"),
        (b"relative-cap", Relation::LessEqual, "controller.rules[relative-cap]"),
        (b"floor", Relation::GreaterEqual, "controller.rules[floor]"),
        (b"policy", Relation::LessEqual, "controller.rules[policy]"),
    ];
    const THRESHOLDS: [(&[u8], Relation, &str); 3] = [
        (b"fence", Relation::LessEqual, "standing_rules.thresholds[fence]"),
        (b"safety", Relation::GreaterEqual, "standing_rules.thresholds[safety]"),
        (b"door", Relation::GreaterEqual, "standing_rules.thresholds[door]"),
    ];
    let frame = &causes.frame;
    let controller = &causes.controller;
    let profile = &causes.standing_rules;
    name(account, &controller.law, b"InterimWall", place(Input, "controller.law"))?;
    name(
        account,
        &profile.activation,
        b"ClampedModel",
        place(Input, "standing_rules.activation"),
    )?;
    name(account, &profile.gain, b"WallGain", place(Input, "standing_rules.gain"))?;
    name(
        account,
        &profile.cap_lemma,
        b"ReferenceCap",
        place(Input, "standing_rules.cap_lemma"),
    )?;
    if !account.same(&frame.granularity, &Granularity::Rational)? {
        let fault = account.fault(FaultKind::Unsupported, place(Input, "frame.granularity"), Reason::FORM);
        let operand = Operand::Granularity(account.keep(&frame.granularity)?);
        return Err(show(account, fault, None, Shown::One(operand))?);
    }
    let mut families = Listed {
        clips: [false; TABLE.len()],
        all,
    };
    for &(index, key) in family_order {
        account.visit()?;
        let location = at(place(Input, "standing_rules.families"), index);
        let row = declared(account, key, location)?;
        families.clips[row] = true;
        families.all |= row >= BASIC;
    }
    let coordinate_gap = profile_names(account, profile, &mut families)?;
    for Declaration {
        rep,
        root,
        selection,
        tie,
        ..
    } in representations(causes)
    {
        related(account, &rep.relation, &Relation::LessEqual, place(Input, root))?;
        if let Some(grid) = rep.delivery.grid() {
            name(account, &grid.selection, b"nearest", place(Input, selection))?;
            name(account, &grid.tie, b"wall-then-lower", place(Input, tie))?;
        }
    }
    let controller_gap = ruled(account, "controller.rules", &controller.rules, &RULES)?;
    let threshold_gap = ruled(account, "standing_rules.thresholds", &profile.thresholds, &THRESHOLDS)?;
    if let Some((location, surplus)) = coordinate_gap {
        let Some(row) = surplus else {
            return Err(account.fault(FaultKind::InvalidRequest, location, Reason::MISSING));
        };
        let within = coordinate(account, &row.family, &row.name)?;
        let fault = account.fault(FaultKind::InvalidRequest, location, Reason::EXTRA);
        return Err(show(account, fault, Some(within), Shown::Row)?);
    }
    if let Some(field) = controller_gap.or(threshold_gap) {
        return Err(account.fault(FaultKind::InvalidRequest, place(Input, field), Reason::MISSING));
    }
    Ok(families)
}

fn name(account: &mut Account, key: &Key, expected: &[u8], location: Place) -> Result<(), Fault> {
    let known = account.equal(&key.bytes, expected)?;
    if known {
        Ok(())
    } else {
        Err(key_stop(account, location, Reason::NAME, key)?)
    }
}

fn related(account: &mut Account, actual: &Relation, expected: &Relation, location: Place) -> Result<(), Fault> {
    let supported = account.same(actual, expected)?;
    if !supported {
        let fault = account.fault(FaultKind::Unsupported, location, Reason::RELATION);
        return Err(show(account, fault, None, Shown::One(Operand::Relation(actual.clone())))?);
    }
    Ok(())
}

// A declared coordinate too many, or without a row the place of a missing one.
type Gap<'a> = (Place, Option<&'a Coordinate>);

fn profile_names<'a>(account: &mut Account, profile: &'a StandingRules, listed: &mut Listed) -> Result<Option<Gap<'a>>, Fault> {
    for (index, parameter) in profile.parameters.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "standing_rules.parameters"), index);
        name(account, &parameter.name, b"e", location)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "standing_rules.masses"), index);
        listed.all |= declared(account, &mass.family, location)? >= BASIC;
    }
    let mut seen = [[false; 2]; TABLE.len()];
    let mut extra = None;
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "standing_rules.coordinates"), index);
        let i = declared(account, &coordinate.family, location)?;
        listed.all |= i >= BASIC;
        if let Some(column) = TABLE[i].column(account, &coordinate.name)? {
            seen[i][column] = true;
        } else {
            extra.get_or_insert((location, coordinate));
        }
    }
    if let Some((location, row)) = extra {
        return Ok(Some((location, Some(row))));
    }
    for (i, row) in TABLE.iter().enumerate() {
        if listed.clips[i] {
            for (&field, present) in row.gaps.iter().zip(seen[i]) {
                if !present {
                    return Ok(Some((place(Input, field), None)));
                }
            }
        }
    }
    Ok(None)
}

// The row of a family, or the refusal of its name.
fn declared(a: &mut Account, key: &Key, location: Place) -> Result<usize, Fault> {
    match lookup(a, key)? {
        Some(i) => Ok(i),
        None => Err(key_stop(a, location, Reason::NAME, key)?),
    }
}

fn ruled<const N: usize>(
    account: &mut Account,
    field: &'static str,
    rows: &[Rule],
    table: &[(&[u8], Relation, &'static str); N],
) -> Result<Option<&'static str>, Fault> {
    let mut found = [false; N];
    for (row, entry) in rows.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, field), row);
        let mut known = false;
        for (index, (bytes, relation, _)) in table.iter().enumerate() {
            if account.equal(&entry.name.bytes, bytes)? {
                related(account, &entry.relation, relation, location)?;
                found[index] = true;
                known = true;
                break;
            }
        }
        if !known {
            return Err(key_stop(account, location, Reason::NAME, &entry.name)?);
        }
    }
    Ok(table
        .iter()
        .zip(found)
        .find_map(|((_, _, field), present)| (!present).then_some(*field)))
}

// The duplicate pass has already made each name unique (´tab:pnfirst:places´).
fn act_coordinates(a: &mut Account, causes: &Causes) -> Result<(), Fault> {
    for (prior, i, act) in catalogue(causes) {
        a.visit()?;
        let family_row = family(a, act)?;
        let mut found = [false; 2];
        let loc = at(place(Input, act_field!(prior, "mandatory")), i);
        for row in &act.mandatory {
            a.visit()?;
            if let Some(column) = family_row.column(a, &row.name)? {
                found[column] = true;
            } else {
                let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::EXTRA);
                let within = coordinate(a, &act.family, &row.name)?;
                return Err(show(a, fault, Some(within), Shown::Row)?);
            }
        }
        for (&name, present) in family_row.names.iter().zip(found) {
            if !present {
                let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::MISSING);
                a.text(name.len())?;
                let key = Key {
                    tag: Key::DECLARATION,
                    bytes: name.as_bytes().to_vec(),
                };
                let within = ActField::Coordinate {
                    family: a.keep(&act.family)?,
                    name: key,
                };
                return Err(show(a, fault, Some(within), Shown::Row)?);
            }
        }
    }
    Ok(())
}

// Step 4, values.
fn subject_and_spelling(account: &mut Account, causes: &Causes, quantities: &Quantities) -> Result<(), Fault> {
    let mut oversized = None;
    leaves::walk(account, causes, |account, leaf| {
        if let Expect::Magnitude(value, quantity, date, _) = expect(&leaf, causes, quantities)
            && let Err(fault) = check_value(account, &leaf, value, quantity, date, causes)
        {
            if fault.kind == FaultKind::Unsupported && fault.reason == Reason::SIZE {
                oversized.get_or_insert((fault, leaf, value));
            } else {
                let fault = if leaf.prior_child() && fault.reason == Reason::VINTAGE {
                    let operand = Operand::Key(account.keep(&value.vintage)?);
                    show(account, fault, None, Shown::One(operand))?
                } else {
                    value_failure(account, fault, value, quantity, date)?
                };
                return Err(context(account, causes, &leaf, fault)?);
            }
        }
        Ok(())
    })?;
    if let Some((fault, leaf, value)) = oversized {
        let operand = Operand::Number(account.keep(&value.number)?);
        let fault = show(account, fault, None, Shown::One(operand))?;
        return Err(context(account, causes, &leaf, fault)?);
    }
    Ok(())
}

// The number comes last. When it is too large and waits, all other tests of its value are done.
fn check_value(
    account: &mut Account,
    leaf: &Leaf<'_>,
    value: &Value,
    quantity: &Quantity,
    date: &Key,
    c: &Causes,
) -> Result<(), Fault> {
    let location = leaf.place;
    if !account.same(&value.quantity, quantity)? {
        let reason = match (&value.quantity, quantity) {
            (Quantity::Amount(_), Quantity::Amount(_)) | (Quantity::AmountPerAct(_), Quantity::AmountPerAct(_)) => Reason::UNIT,
            _ => Reason::QUANTITY,
        };
        return Err(account.fault(FaultKind::InvalidRequest, location, reason));
    }
    if !account.same(&value.boundary, date)? {
        return Err(account.fault(FaultKind::InvalidRequest, location, Reason::USE));
    }
    let here = account.same(&value.vintage, date)?;
    let wrong = if leaf.prior_child() {
        here || account.same(&value.vintage, &c.frame.successor)?
    } else {
        !here
    };
    if wrong {
        return Err(account.fault(FaultKind::InvalidRequest, location, Reason::VINTAGE));
    }
    if matches!(quantity, Quantity::Count) {
        producer::natural(location, value, account)?;
    }
    producer::read(location, &value.number, account).map(drop)
}

// Step 4, coverage.
// Anchored acts first, then the persons with an anchor, then those with F, then the references (´alg:pnfirst:coverage´).
fn act_coverage(a: &mut Account, m: &Maps<'_>) -> Result<(), Fault> {
    for &(i, row) in m.anchors.rows() {
        a.visit()?;
        if m.lookup(a, &row.registration)?.is_none() {
            return Err(key_stop(a, at(place(Input, ANCHORS), i), Reason::MISSING, &row.registration)?);
        }
    }
    exactly_authors(a, &[&m.earlier], &m.amounts, P)?;
    exactly_authors(a, &[&m.earlier, &m.writers], &m.anchors, ANCHORS)?;
    exactly_authors(a, &[&m.earlier, &m.writers], &m.funding, FUNDS)?;
    for (prior, index) in [(true, &m.history), (false, &m.acts)] {
        for &(i, act) in index.rows() {
            a.visit()?;
            for (j, key) in act.act_references.iter().enumerate() {
                a.visit()?;
                if m.lookup(a, key)?.is_none() {
                    let fault = a.fault(
                        FaultKind::InvalidRequest,
                        at(place(Input, act_field!(prior, "act_references")), i),
                        Reason::MISSING,
                    );
                    let within = ActField::Reference {
                        offset: position(j),
                        key: a.keep(key)?,
                    };
                    return Err(show(a, fault, Some(within), Shown::Row)?);
                }
            }
        }
    }
    Ok(())
}

impl<'a> Maps<'a> {
    // With the list and the row of the act, as in `catalogue`.
    pub(super) fn lookup(&self, a: &mut Account, key: &Key) -> Result<Option<(bool, usize, &'a Act)>, Fault> {
        if let Some((i, act)) = self.history.find(a, (key, None))? {
            return Ok(Some((true, i, act)));
        }
        Ok(self.acts.find(a, (key, None))?.map(|(i, act)| (false, i, act)))
    }
}

// Of all missing authors the one with the least Key, and before any surplus (´conv:pnsecond:defects´).
fn exactly_authors<T>(
    a: &mut Account,
    authors: &[&Index<'_, Act>],
    persons: &Index<'_, T>,
    field: &'static str,
) -> Result<(), Fault> {
    let mut missing: Option<&Key> = None;
    for index in authors {
        for (_, act) in index.rows() {
            a.visit()?;
            if persons.find(a, (&act.author, None))?.is_some() {
                continue;
            }
            let least = match missing {
                Some(other) => compare(a, (&act.author, None), (other, None))?.is_lt(),
                None => true,
            };
            if least {
                missing = Some(&act.author);
            }
            // The rows stand by author, so this index has no lesser one.
            break;
        }
    }
    if let Some(key) = missing {
        return Err(key_stop(a, place(Input, field), Reason::MISSING, key)?);
    }
    for &(i, row) in persons.rows() {
        a.visit()?;
        let (actor, _) = persons.key(row);
        let mut known = false;
        for index in authors {
            known = known || index.find(a, (actor, None))?.is_some();
        }
        if !known {
            return Err(key_stop(a, at(place(Input, field), i), Reason::EXTRA, actor)?);
        }
    }
    Ok(())
}

fn profile_coverage(account: &mut Account, profile: &StandingRules, families: &Listed, maps: &Maps<'_>) -> Result<(), Fault> {
    let count = if families.all { TABLE.len() } else { BASIC };
    for (row, present) in TABLE.iter().zip(families.clips).take(count) {
        if !present {
            return Err(account.fault(FaultKind::InvalidRequest, place(Input, row.clip), Reason::MISSING));
        }
    }
    if profile.parameters.is_empty() {
        return Err(account.fault(
            FaultKind::InvalidRequest,
            place(Input, "standing_rules.parameters[e]"),
            Reason::MISSING,
        ));
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        let found = maps.weights.find(account, (&mass.domain, None))?.is_some();
        if !found {
            return Err(key_stop(
                account,
                at(place(Input, "standing_rules.masses"), index),
                Reason::MISSING,
                &mass.domain,
            )?);
        }
    }
    Ok(())
}

fn distinct_boundaries(account: &mut Account, frame: &super::super::values::Frame) -> Result<(), Fault> {
    if account.same(&frame.current, &frame.successor)? {
        let fault = account.fault(FaultKind::InvalidRequest, place(Input, "frame.successor"), Reason::SUCCESSOR);
        let left = Operand::Key(account.keep(&frame.current)?);
        let right = Operand::Key(account.keep(&frame.successor)?);
        return Err(both(account, fault, left, right)?);
    }
    Ok(())
}

// Step 4, identities.
fn bounds_and_identities<'a>(
    account: &mut Account,
    causes: &'a Causes,
    maps: Maps<'a>,
    quantities: Quantities,
) -> Result<Subject<'a>, Fault> {
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let here = &present.representation;
    let next = &controller.next_representation;
    for (field, actual, expected, reason) in [
        ("present.boundary", &present.boundary, &frame.current, Reason::BOUNDARY),
        (
            "controller.next_boundary",
            &controller.next_boundary,
            &frame.successor,
            Reason::BOUNDARY,
        ),
        (
            "present.representation.boundary",
            &here.boundary,
            &frame.current,
            Reason::BOUNDARY,
        ),
        (
            "controller.next_representation.boundary",
            &next.boundary,
            &frame.successor,
            Reason::BOUNDARY,
        ),
        ("present.representation.unit", &here.unit, &frame.unit, Reason::UNIT),
        ("controller.next_representation.unit", &next.unit, &frame.unit, Reason::UNIT),
    ] {
        binding(account, place(Input, field), expected, actual, reason)?;
    }
    check_limits(account, causes)?;
    distinct_boundaries(account, frame)?;

    let u = producer::read(place(Input, "present.numeraire"), &present.numeraire.number, account)?;
    let w = producer::read(place(Input, "present.wall"), &present.wall.number, account)?;
    let next_u = producer::read(
        place(Input, "controller.next_numeraire"),
        &controller.next_numeraire.number,
        account,
    )?;
    for (field, number, value) in [
        ("present.numeraire", &u, &present.numeraire),
        ("controller.next_numeraire", &next_u, &controller.next_numeraire),
    ] {
        let loc = place(Input, field);
        let nil = literal(account, loc, "0")?;
        if producer::order(loc, number, &nil, account)? != Ordering::Greater {
            let expected = current_zero(account, value)?;
            let fault = account.fault(FaultKind::InvalidRequest, loc, Reason::POSITIVE);
            return Err(compared(account, fault, None, value, Relation::Greater, &expected)?);
        }
    }
    let loc = place(Input, "controller.floor");
    let fixed = literal(account, loc, "3/37")?;
    let floor = account.value(&Quantity::Ratio, &frame.current, &frame.current, fixed.into_fraction())?;
    unequal(account, loc, Reason::FLOOR, &controller.floor, &floor)?;
    let floor = producer::read(loc, &controller.floor.number, account)?;
    let loc = place(Input, "present.wall");
    if producer::order(loc, &floor, &w, account)? == Ordering::Greater {
        let fault = account.fault(FaultKind::InvalidRequest, loc, Reason::BELOW_FLOOR);
        return Err(compared(
            account,
            fault,
            None,
            &controller.floor,
            Relation::LessEqual,
            &present.wall,
        )?);
    }
    entering_bounds(account, &maps)?;
    funds_not_negative(account, &maps)?;
    ranges(account, causes)?;
    let profiles = bindings(account, causes, &maps)?;
    events(account, causes, &maps)?;
    // The product comes last, so that a size that cannot be calculated hides no proved defect (´tab:pnfirst:priority´).
    let expected = producer::product(place(Input, "present.price"), &u, &w, account)?;

    if let PriceForm::Supplied(value) = &present.price {
        let loc = place(Input, "present.price");
        account.text(expected.text().len())?;
        let amount = account.value(
            &quantities.per_act,
            &frame.current,
            &frame.current,
            Fraction(expected.text().to_owned()),
        )?;
        unequal(account, loc, Reason::PRICE, value, &amount)?;
    }
    membership(account, here, &expected, &w)?;
    interior(account, &causes.standing_rules.rungs)?;
    Ok(Subject {
        profiles,
        causes,
        maps,
        quantities,
        wall: w,
        next_u,
        u,
        price: expected,
        steps: bounds(account, causes)?,
        _sealed: (),
    })
}

fn check_limits(account: &mut Account, causes: &Causes) -> Result<(), Fault> {
    for Declaration {
        rep,
        quantum: field,
        limit,
        ..
    } in representations(causes)
    {
        if let Some(grid) = rep.delivery.grid() {
            let at = place(Input, field);
            let q = producer::read(at, &grid.quantum.number, account)?;
            if producer::order(at, &q, &literal(account, at, "0")?, account)?.is_le() {
                let zero = current_zero(account, &grid.quantum)?;
                let fault = account.fault(FaultKind::InvalidRequest, at, Reason::POSITIVE);
                return Err(compared(account, fault, None, &grid.quantum, Relation::Greater, &zero)?);
            }
        } else {
            let nil = current_zero(account, &rep.limit)?;
            unequal(account, place(Input, limit), Reason::ZERO_LIMIT, &rep.limit, &nil)?;
        }
    }
    Ok(())
}

// Every signed index is eligible at entry (´alg:pnwidth:declarations´).
fn membership(
    account: &mut Account,
    here: &Representation,
    price: &producer::Number,
    wall: &producer::Number,
) -> Result<(), Fault> {
    if let Some(grid) = here.delivery.grid() {
        let loc = place(Input, "present.representation");
        let value = match here.metric {
            Metric::Price => price,
            Metric::Wall => wall,
        };
        let origin = producer::read(loc, &grid.origin.number, account)?;
        let quantum = producer::read(loc, &grid.quantum.number, account)?;
        let offset = producer::difference(loc, value, &origin, account)?;
        let index = producer::quotient(loc, &offset, &quantum, account)?;
        account.visit()?;
        if index.text().contains('/') {
            let fault = account.fault(FaultKind::InvalidRequest, loc, Reason::GRID);
            let index = Operand::Number(index.into_fraction());
            return Err(show(account, fault, None, Shown::One(index))?);
        }
    }
    Ok(())
}

fn binding(a: &mut Account, loc: Place, left: &Key, right: &Key, reason: Reason) -> Result<(), Fault> {
    if !a.same(left, right)? {
        let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
        let expected = Operand::Key(a.keep(left)?);
        let actual = Operand::Key(a.keep(right)?);
        return Err(both(a, fault, expected, actual)?);
    }
    Ok(())
}

// The carried comparisons precede the present gross, in Actor order (´tab:pnsecond:order´).
fn entering_bounds(account: &mut Account, maps: &Maps<'_>) -> Result<(), Fault> {
    for &(i, row) in maps.amounts.rows() {
        account.visit()?;
        let loc = at(place(Input, "entering.prior_amounts.debit"), i);
        let debit = producer::read(loc, &row.debit.number, account)?;
        let nil = literal(account, loc, "0")?;
        if !producer::order(loc, &debit, &nil, account)?.is_gt() {
            let zero = current_zero(account, &row.debit)?;
            let fault = account.fault(FaultKind::InvalidRequest, loc, Reason::POSITIVE);
            return Err(compared(
                account,
                fault,
                Some(&row.actor),
                &row.debit,
                Relation::Greater,
                &zero,
            )?);
        }
        let loc = at(place(Input, "entering.prior_amounts.gross"), i);
        let gross = producer::read(loc, &row.gross.number, account)?;
        if producer::order(loc, &gross, &debit, account)?.is_lt() {
            let fault = account.fault(FaultKind::InvalidRequest, loc, Reason::ORDER);
            return Err(compared(
                account,
                fault,
                Some(&row.actor),
                &row.gross,
                Relation::GreaterEqual,
                &row.debit,
            )?);
        }
    }
    Ok(())
}

// F is not negative for any actor (´alg:pnfirst:subject´).
fn funds_not_negative(a: &mut Account, m: &Maps<'_>) -> Result<(), Fault> {
    let zero = literal(a, place(Input, FUNDS), "0")?;
    for &(i, row) in m.funding.rows() {
        a.visit()?;
        let loc = at(place(Input, FUNDS), i);
        let gross = producer::read(loc, &row.amount.number, a)?;
        if producer::order(loc, &gross, &zero, a)? == Ordering::Less {
            let expected = current_zero(a, &row.amount)?;
            return Err(compared(
                a,
                a.fault(FaultKind::InvalidRequest, loc, Reason::NONNEGATIVE),
                Some(&row.actor),
                &row.amount,
                Relation::GreaterEqual,
                &expected,
            )?);
        }
    }
    Ok(())
}

// Every value by itself, even if another act would cancel it. Only the failed bound is shown, with the dates of the value
// beside it (´alg:pnfirst:subject´).
fn ranges(a: &mut Account, c: &Causes) -> Result<(), Fault> {
    for (prior, i, act) in catalogue(c) {
        a.visit()?;
        let loc = at(place(Input, act_field!(prior, "mandatory")), i);
        for row in &act.mandatory {
            a.visit()?;
            let value = &row.value;
            let number = producer::read(loc, &value.number, a)?;
            for (text, failure) in [("-1", Ordering::Less), ("1", Ordering::Greater)] {
                let limit = literal(a, loc, text)?;
                if producer::order(loc, &number, &limit, a)? == failure {
                    let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::RANGE);
                    let bound = a.value(&Quantity::Ratio, &value.boundary, &value.vintage, limit.into_fraction())?;
                    let (left, right) = if failure.is_lt() { (&bound, value) } else { (value, &bound) };
                    let fault = compared(a, fault, None, left, Relation::LessEqual, right)?;
                    let within = coordinate(a, &act.family, &row.name)?;
                    return Err(inside(a, fault, within));
                }
            }
        }
    }
    Ok(())
}

// Every anchor against its act, then no Profile twice, then the acts (´alg:pnfirst:legs´).
fn bindings<'a>(a: &mut Account, c: &'a Causes, m: &Maps<'_>) -> Result<Index<'a, Anchor>, Fault> {
    for &(i, row) in m.anchors.rows() {
        a.visit()?;
        let loc = at(place(Input, ANCHORS), i);
        let (_, _, act) = m
            .lookup(a, &row.registration)?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))?;
        if !a.equal(&act.family.bytes, b"Registration")?
            || !a.same(&row.actor, &act.author)?
            || !a.same(&row.profile, &act.target)?
        {
            return Err(key_stop(a, loc, Reason::ANCHOR, &row.registration)?);
        }
    }
    let by_profile = sorted(a, &c.frame.anchors, |r| (&r.profile, None))?;
    for pair in by_profile.rows().windows(2) {
        a.visit()?;
        if a.same(&pair[0].1.profile, &pair[1].1.profile)? {
            return Err(positions(
                a,
                at(place(Input, ANCHORS), pair[1].0),
                Reason::ANCHOR,
                pair[0].0,
                pair[1].0,
            )?);
        }
    }
    for (prior, i, act) in catalogue(c) {
        a.visit()?;
        let here = |field| at(place(Input, field), i);
        if let Completion::Complete(date) = &act.completion {
            let loc = here(act_field!(prior, "completion"));
            if prior {
                if a.same(date, &c.frame.successor)? {
                    return Err(key_stop(a, loc, Reason::BOUNDARY, date)?);
                }
            } else {
                binding(a, loc, &c.frame.current, date, Reason::BOUNDARY)?;
            }
        }
        binding(a, here(act_field!(prior, "source")), &act.author, &act.source, Reason::SOURCE)?;
        if a.equal(&act.family.bytes, b"Registration")? {
            let loc = here(act_field!(prior, "target"));
            let (_, anchor) = m
                .anchors
                .find(a, (&act.author, None))?
                .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))?;
            binding(a, loc, &anchor.profile, &act.target, Reason::TARGET)?;
        }
        incidence(a, prior, i, act)?;
    }
    Ok(by_profile)
}

// The act that an event names, of the family that has to stand there.
fn event_act<'a>(a: &mut Account, m: &Maps<'a>, loc: Place, id: &Key, name: &[u8]) -> Result<(bool, usize, &'a Act), Fault> {
    let Some((prior, i, act)) = m.lookup(a, id)? else {
        return Err(key_stop(a, loc, Reason::MISSING, id)?);
    };
    if !a.equal(&act.family.bytes, name)? {
        a.text(name.len())?;
        let expected = Key {
            tag: Key::DECLARATION,
            bytes: name.to_vec(),
        };
        let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::FAMILY);
        let actual = a.keep(&act.family)?;
        return Err(both(a, fault, Operand::Key(expected), Operand::Key(actual))?);
    }
    Ok((prior, i, act))
}

// One Bid of the buyer for the Item that both acts name is enough. Whatever else they name is no defect, and no number
// depends on which Bid it was (´conv:pntrade:links´).
fn shared_bid(
    a: &mut Account,
    m: &Maps<'_>,
    row: &Settlement,
    accept: &Act,
    named: &Index<'_, Key>,
    loc: Place,
) -> Result<(), Fault> {
    for id in &accept.act_references {
        a.visit()?;
        if named.find(a, (id, None))?.is_none() {
            continue;
        }
        let Some((_, _, bid)) = m.lookup(a, id)? else {
            return Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
        };
        if a.equal(&bid.family.bytes, b"Bid")? && a.same(&bid.author, &row.buyer)? {
            for leg in &bid.incidence {
                a.visit()?;
                if a.equal(&leg.role.bytes, b"A")? && a.same(&leg.endpoint, &row.item)? {
                    return Ok(());
                }
            }
        }
    }
    Err(key_stop(a, loc, Reason::BID, &row.item)?)
}

// Every event against its acts, in the order of (´tab:pntrade:tests´). Acts that look like a sale without an event are no
// defect, so nothing starts from them (´conv:pntrade:complete´).
fn events(a: &mut Account, c: &Causes, m: &Maps<'_>) -> Result<(), Fault> {
    for (old, index) in [true, false].into_iter().zip(&m.sales.accepts) {
        for &(i, row) in index.rows() {
            a.visit()?;
            let here = |field| at(place(Input, field), i);
            let (_, _, accept) = event_act(a, m, here(event_field!(old, "accept")), &row.accept, b"Accept")?;
            let (prior, j, ratify) = event_act(a, m, here(event_field!(old, "ratify")), &row.ratify, b"Ratify")?;
            let seller = here(event_field!(old, "seller"));
            let buyer = here(event_field!(old, "buyer"));
            binding(a, seller, &accept.author, &row.seller, Reason::PARTY)?;
            binding(a, seller, &ratify.target, &row.seller, Reason::PARTY)?;
            binding(a, buyer, &ratify.author, &row.buyer, Reason::PARTY)?;
            binding(a, buyer, &accept.target, &row.buyer, Reason::PARTY)?;

            // A new event is of now and a persistent one neither of now nor of the successor.
            let loc = here(event_field!(old, "boundary"));
            if a.same(&row.boundary, &c.frame.current)? == old || (old && a.same(&row.boundary, &c.frame.successor)?) {
                return Err(key_stop(a, loc, Reason::BOUNDARY, &row.boundary)?);
            }
            let Completion::Complete(date) = &ratify.completion else {
                return Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
            };
            binding(a, loc, date, &row.boundary, Reason::BOUNDARY)?;
            // An Accept that completes now cannot belong to an earlier sale, and the two dates differ by then.
            if old
                && let Completion::Complete(start) = &accept.completion
                && a.same(start, &c.frame.current)?
            {
                binding(a, loc, start, &row.boundary, Reason::BOUNDARY)?;
            }

            // The Ratify of a new event can be a prior act that completes only now (´alg:pnsecond:completion´), so its own
            // list gives the place and not that of the event.
            let named = sorted(a, &ratify.act_references, |k| (k, None))?;
            if named.find(a, (&row.accept, None))?.is_none() {
                let loc = at(place(Input, act_field!(prior, "act_references")), j);
                return Err(key_stop(a, loc, Reason::MISSING, &row.accept)?);
            }
            shared_bid(a, m, row, accept, &named, here(event_field!(old, "item")))?;
        }
    }
    Ok(())
}

// Nothing in the act says where a missing A would end, so both roles show alone (´conv:pnacts:missing´).
fn missing_role(a: &mut Account, prior: bool, i: usize, role: &[u8]) -> Result<Fault, Fault> {
    a.text(role.len())?;
    let key = Key {
        tag: Key::ROLE,
        bytes: role.to_vec(),
    };
    let loc = at(place(Input, act_field!(prior, "incidence")), i);
    let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::MISSING);
    show(a, fault, None, Shown::One(Operand::Key(key)))
}

// The two legs of (´tab:pnacts:tests´). Their order by whole triples puts A before T and shows a second A or T where it
// stands. Only when each role is there once are end and positions tested.
fn paired(a: &mut Account, prior: bool, i: usize, act: &Act) -> Result<(), Fault> {
    let index = legs(a, &act.incidence, |leg| (&leg.role, &leg.endpoint, leg.position))?;
    let mut ordered = index.rows().iter();
    let mut required = |role: &[u8]| {
        let Some((_, leg)) = ordered.next() else {
            return Err(missing_role(a, prior, i, role)?);
        };
        a.visit()?;
        if !a.equal(&leg.role.bytes, role)? {
            return Err(missing_role(a, prior, i, role)?);
        }
        if let Some((_, next)) = ordered.as_slice().first() {
            a.visit()?;
            if a.equal(&next.role.bytes, role)? {
                return Err(leg_stop(a, prior, i, next, Reason::EXTRA, None)?);
            }
        }
        Ok(*leg)
    };
    let first = required(b"A")?;
    let last = required(b"T")?;
    if !a.same(&last.endpoint, &act.target)? {
        return Err(leg_stop(a, prior, i, last, Reason::ENDPOINT, Some(&act.target))?);
    }
    for (leg, position) in [(first, 0), (last, 1)] {
        if !a.same(&leg.position, &position)? {
            return Err(leg_stop(a, prior, i, leg, Reason::POSITION, None)?);
        }
    }
    Ok(())
}

// The single leg of (´tab:pnfirst:names´), unless the family has two. The roles are already known from the forms.
fn incidence(a: &mut Account, prior: bool, i: usize, act: &Act) -> Result<(), Fault> {
    if family(a, act)?.legs() == 2 {
        return paired(a, prior, i, act);
    }
    if act.incidence.is_empty() {
        a.text(6)?;
        let leg = Incidence {
            role: Key {
                tag: Key::ROLE,
                bytes: b"Binary".to_vec(),
            },
            endpoint: a.keep(&act.target)?,
            position: 0,
        };
        return Err(leg_stop(a, prior, i, &leg, Reason::MISSING, None)?);
    }
    for leg in &act.incidence {
        a.visit()?;
        let matches = a.same(&leg.endpoint, &act.target)?;
        let first = a.same(&leg.position, &0)?;
        if act.incidence.len() > 1 {
            if !matches || !first {
                return Err(leg_stop(a, prior, i, leg, Reason::EXTRA, None)?);
            }
        } else if !matches {
            return Err(leg_stop(a, prior, i, leg, Reason::ENDPOINT, Some(&act.target))?);
        } else if !first {
            return Err(leg_stop(a, prior, i, leg, Reason::POSITION, None)?);
        }
    }
    Ok(())
}

// The witness keeps the supplied operand first, at a lower bound too (´tab:pnset:tests´).
fn bound(
    a: &mut Account,
    loc: Place,
    v: &Value,
    relation: Relation,
    limit: &'static str,
    reason: Reason,
) -> Result<producer::Number, Fault> {
    let n = producer::read(loc, &v.number, a)?;
    let end = literal(a, loc, limit)?;
    let cmp = producer::order(loc, &n, &end, a)?;
    let pass = match relation {
        Relation::Greater => cmp.is_gt(),
        Relation::GreaterEqual => cmp.is_ge(),
        Relation::Less => cmp.is_lt(),
        Relation::LessEqual => cmp.is_le(),
    };
    if !pass {
        let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
        let other = a.value(&v.quantity, &v.boundary, &v.vintage, end.into_fraction())?;
        return Err(compared(a, fault, None, v, relation, &other)?);
    }
    Ok(n)
}

/// The scalar declarations, each tested before anything is calculated from it (´tab:pnset:tests´). A margin below 5/4 is
/// lawful and so passes here (´cav:pnset:margin´).
pub(in crate::epoch) fn bounds(a: &mut Account, c: &Causes) -> Result<super::price::Steps, Fault> {
    let p = &c.controller;
    let s = &c.standing_rules;
    let absolute = place(Input, "controller.absolute_cap");
    let absolute = bound(a, absolute, &p.absolute_cap, Relation::Greater, "0", Reason::POSITIVE)?;
    let relative = place(Input, "controller.relative_cap");
    bound(a, relative, &p.relative_cap, Relation::Greater, "0", Reason::POSITIVE)?;
    let relative = bound(a, relative, &p.relative_cap, Relation::Less, "1", Reason::RANGE)?;
    let band = place(Input, "controller.deadband");
    bound(a, band, &p.deadband, Relation::GreaterEqual, "0", Reason::NONNEGATIVE)?;
    let band = bound(a, band, &p.deadband, Relation::Less, "1", Reason::RANGE)?;
    let own = place(Input, "standing_rules.self_base");
    let own = bound(a, own, &s.self_base, Relation::Greater, "0", Reason::POSITIVE)?;
    let margin = place(Input, "standing_rules.margin");
    let margin = bound(a, margin, &s.margin, Relation::Greater, "1", Reason::RANGE)?;
    Ok(super::price::Steps {
        absolute,
        relative,
        band,
        own,
        margin,
    })
}

// Each scan follows the keys, but a refusal names the row as it was supplied (´tab:pnset:tests´). Every family is added
// and tested before the next one (´alg:pnset:factors´).
fn normalization(a: &mut Account, s: &Subject<'_>) -> Result<(), Fault> {
    let weights = place(Input, "standing_rules.weights");
    for &(i, w) in s.maps.weights.rows() {
        a.visit()?;
        bound(a, at(weights, i), &w.value, Relation::GreaterEqual, "0", Reason::NONNEGATIVE)?;
    }
    let masses = place(Input, "standing_rules.masses");
    for &(i, m) in s.maps.masses.rows() {
        a.visit()?;
        bound(a, at(masses, i), &m.value, Relation::GreaterEqual, "0", Reason::NONNEGATIVE)?;
    }
    let now = &s.causes.frame.current;
    let one = literal(a, masses, "1")?.into_fraction();
    let one = a.value(&Quantity::Ratio, now, now, one)?;
    let mut rest = s.maps.masses.rows();
    for &(_, key) in s.maps.families.rows() {
        a.visit()?;
        let rows = family_rows(a, key, &mut rest)?;
        let loc = family_place(a, key)?;
        let mut total = producer::Number::paid("0", a)?;
        for &(_, m) in rows {
            a.visit()?;
            let share = producer::Number::paid(&m.value.number.0, a)?;
            total = super::weigh(a, "add", &m.domain, |a| producer::sum(loc, &total, &share, a))?;
        }
        let total = a.value(&Quantity::Ratio, now, now, total.into_fraction())?;
        unequal(a, loc, Reason::RANGE, &total, &one)?;
    }
    Ok(())
}

fn family_place(a: &mut Account, key: &Key) -> Result<Place, Fault> {
    let loc = place(Input, "standing_rules.families");
    let i = lookup(a, key)?.ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))?;
    Ok(place(Input, TABLE[i].mass))
}

type Shares<'a> = &'a [(usize, &'a Mass)];

// A family without a row gets the empty prefix and the exact sum zero (´alg:pnset:factors´).
fn family_rows<'a>(a: &mut Account, key: &Key, rest: &mut Shares<'a>) -> Result<Shares<'a>, Fault> {
    let mut count = 0;
    for (_, m) in *rest {
        a.visit()?;
        if !a.equal(&m.family.bytes, &key.bytes)? {
            break;
        }
        count += 1;
    }
    let (here, tail) = rest.split_at(count);
    *rest = tail;
    Ok(here)
}

/// The own base and the factors by family, for a case on accepted inputs (´alg:pnset:factors´).
#[cfg(test)]
pub(in crate::epoch) fn factors(a: &mut Account, causes: &Causes) -> Result<(Fraction, Vec<Fraction>), Fault> {
    let s = prepared(a, causes)?;
    a.phase(super::Phase::Production);
    Ok((s.steps.own.into_fraction(), scales(a, &s.maps)?))
}

/// One factor for each family in key order, the sum of weight times share. Preparation has proved that every share has its
/// weight and that the shares add up to one, so a weight common to all of them is the factor itself (´alg:pnset:factors´).
pub(super) fn scales(a: &mut Account, maps: &Maps<'_>) -> Result<Vec<Fraction>, Fault> {
    let mut result = super::rows(a, maps.families.rows().len())?;
    let mut rest = maps.masses.rows();
    for &(_, key) in maps.families.rows() {
        a.visit()?;
        let rows = family_rows(a, key, &mut rest)?;
        let mut terms = super::rows::<(Place, &Mass, &Fraction)>(a, rows.len())?;
        let mut common = true;
        for &(i, m) in rows {
            a.visit()?;
            let loc = at(place(Input, "standing_rules.masses"), i);
            let (_, w) = maps
                .weights
                .find(a, (&m.domain, None))?
                .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY))?;
            if let Some((_, _, first)) = terms.first() {
                a.visit()?;
                common &= a.same(*first, &w.value.number)?;
            }
            terms.push((loc, m, &w.value.number));
        }
        let Some((_, _, first)) = terms.first() else {
            let loc = family_place(a, key)?;
            return Err(a.fault(FaultKind::BackendFailure, loc, Reason::IDENTITY));
        };
        if common {
            a.visit()?;
            result.push(a.keep(*first)?);
            continue;
        }
        let mut total = producer::Number::ZERO;
        for (loc, m, w) in terms {
            a.visit()?;
            let weight = producer::Number::paid(&w.0, a)?;
            let share = producer::Number::paid(&m.value.number.0, a)?;
            let term = super::weigh(a, "multiply", &m.domain, |a| producer::product(loc, &weight, &share, a))?;
            total = super::weigh(a, "add", &m.domain, |a| producer::sum(loc, &total, &term, a))?;
        }
        result.push(total.into_fraction());
    }
    Ok(result)
}

// Step 4, settings.
fn supported(account: &mut Account, subject: &Subject<'_>) -> Result<(), Fault> {
    let causes = subject.causes;
    let quantities = &subject.quantities;
    // A small limit must hide no contradiction (´alg:pnwidth:declarations´).
    for Declaration { rep, limit: field, .. } in representations(causes) {
        if let Some(grid) = rep.delivery.grid() {
            let loc = place(Input, field);
            let quantum = producer::read(loc, &grid.quantum.number, account)?;
            let limit = producer::read(loc, &rep.limit.number, account)?;
            if producer::order(loc, &quantum, &limit, account)?.is_gt() {
                let fault = account.fault(FaultKind::Unsupported, loc, Reason::SETTING);
                return Err(compared(
                    account,
                    fault,
                    None,
                    &grid.quantum,
                    Relation::LessEqual,
                    &rep.limit,
                )?);
            }
        }
    }
    list_lengths(account, &causes.standing_rules)?;
    // The subject and spelling pass has already established canonical fractions.
    leaves::walk(account, causes, |account, leaf| {
        // The lower bound here belongs to the proof. The declaration itself passed earlier (´cav:pnset:margin´).
        if let Field::Margin(value) = &leaf.field {
            let least = literal(account, leaf.place, "5/4")?;
            if producer::order(leaf.place, &subject.steps.margin, &least, account)?.is_lt() {
                let fault = account.fault(FaultKind::Unsupported, leaf.place, Reason::SETTING);
                let actual = Operand::Number(account.keep(&value.number)?);
                return Err(show(account, fault, None, Shown::One(actual))?);
            }
        }
        if let Expect::Magnitude(value, _, _, Some(text)) = expect(&leaf, causes, quantities) {
            // Both lists have their four entries by now, so each position exists (´alg:pnwidth:fixed´).
            let row = leaf.place.row.unwrap_or_default() as usize;
            let text = match &leaf.field {
                Field::DepthMass(_) => ["1/2", "1/4", "1/8", "1/8"][row],
                Field::Hop(_) => ["1", "1/2", "1/4", "1/8"][row],
                _ => text,
            };
            let supported = account.equal(value.number.0.as_bytes(), text.as_bytes())?;
            if !supported {
                let fault = account.fault(FaultKind::Unsupported, leaf.place, Reason::SETTING);
                let number = Operand::Number(account.keep(&value.number)?);
                return Err(show(account, fault, None, Shown::One(number))?);
            }
        }
        Ok(())
    })?;
    for (i, triple) in causes.standing_rules.rungs.windows(3).enumerate() {
        account.visit()?;
        let number = &triple[1].number;
        if !supported_power(account, &number.0)? {
            let loc = at(place(Input, "standing_rules.rungs"), i + 1);
            let fault = account.fault(FaultKind::Unsupported, loc, Reason::SETTING);
            let operand = Operand::Number(account.keep(number)?);
            return Err(show(account, fault, None, Shown::One(operand))?);
        }
    }
    Ok(())
}

// What nrz takes as an exponent. The fixed ends and the strict order leave only fractions between zero and one here, and
// their parts are compared by length and then by digits (´alg:pnwidth:rungs´).
fn supported_power(a: &mut Account, text: &str) -> Result<bool, Fault> {
    let (top, bottom) = text.split_once('/').unwrap_or((text, "1"));
    a.order(1, top.len())?;
    if (top.len(), top) > (4, "4096") {
        return Ok(false);
    }
    a.order(1, bottom.len())?;
    if (bottom.len(), bottom) > (20, "18446744073709551615") {
        return Ok(false);
    }
    a.order(1, bottom.len())?;
    // Over a power of two nrz forms the power exactly, and above 23 it can outgrow the limit (´conv:pnwidth:first-power´).
    if bottom.parse::<u64>().is_ok_and(u64::is_power_of_two) {
        a.order(1, top.len())?;
        return Ok((top.len(), top) <= (2, "23"));
    }
    Ok(true)
}

// Four hops ask for the rungs first. Only the header bounds their number (´alg:pnwidth:settings´), (´alg:pnwidth:rungs´).
fn list_lengths(account: &mut Account, profile: &StandingRules) -> Result<(), Fault> {
    for (field, actual, supported) in [
        ("standing_rules.rungs", profile.rungs.len(), 2..=usize::MAX),
        ("standing_rules.depth_masses", profile.depth_masses.len(), DEPTH..=DEPTH),
        ("standing_rules.hop_shape", profile.hop_shape.len(), DEPTH..=DEPTH),
    ] {
        if !supported.contains(&actual) {
            let fault = account.fault(FaultKind::Unsupported, place(Input, field), Reason::SETTING);
            return Err(show(account, fault, None, Shown::One(Operand::Length(actual)))?);
        }
    }
    Ok(())
}

// Each strength between the two ends, first against zero and then against the one supplied before it. The first may still
// be another number than one here, which only the settings name (´alg:pnwidth:rungs´).
fn interior(a: &mut Account, rungs: &[Value]) -> Result<(), Fault> {
    let mut previous = None;
    for (i, triple) in rungs.windows(3).enumerate() {
        let before = &triple[0];
        let rung = &triple[1];
        a.visit()?;
        let loc = at(place(Input, "standing_rules.rungs"), i + 1);
        let number = producer::read(loc, &rung.number, a)?;
        let zero = literal(a, loc, "0")?;
        if !producer::order(loc, &zero, &number, a)?.is_lt() {
            let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::ORDER);
            let nil = a.value(&Quantity::Ratio, &rung.boundary, &rung.vintage, zero.into_fraction())?;
            return Err(compared(a, fault, None, &nil, Relation::Less, rung)?);
        }
        let upper = match previous {
            Some(value) => value,
            None => producer::read(loc, &before.number, a)?,
        };
        if !producer::order(loc, &number, &upper, a)?.is_lt() {
            let fault = a.fault(FaultKind::InvalidRequest, loc, Reason::ORDER);
            return Err(compared(a, fault, None, rung, Relation::Less, before)?);
        }
        previous = Some(number);
    }
    Ok(())
}
