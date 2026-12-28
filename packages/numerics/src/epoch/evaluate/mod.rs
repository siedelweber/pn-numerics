//! Evaluate through Registrations, in the order of (´tab:pnfirst:priority´).

mod accounts;
mod standing;

use super::values::{Benchmarks, Cell, Hull, Personal, Source, Stamp, Standing, Thresholds};
use std::cmp::Ordering;

use super::values::{Act, Anchor, Completed, Completion, Incidence, Operand, Shown, Within, Witness};

use super::values::Projection::{Causes as Input, Epoch};

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::producer,
    leaves::{self, Field, Leaf, at, place},
    ordering::{self, Index, compare_leg, legs, sorted},
    values::{
        Admission, AfterSolvency, Aids, Assessment, Attempt, Barrier, Causes, Columns, Comparison, Coordinate, Evaluation, Fault,
        FaultKind, Fraction, Frame, Granularity, Image, Key, Ledger, Mass, Metric, Named, NextPolicy, Operation, Place,
        PriceForm, Profile, Quantity, RangeSupport, Record, Relation, Rule, Schedule, Solution, Support, Tested, Value, Verdict,
    },
};

pub(super) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = prepare(&mut account, causes).and_then(|subject| produced(&mut account, subject));
    account.reply(result.unwrap_or_else(|fault| Evaluation::Stopped(fault, Vec::new())))
}

// The four steps in their order. Each finishes before the next.
fn prepare<'a>(account: &mut Account, causes: &'a Causes) -> Result<Subject<'a>, Fault> {
    account.open()?;
    account.import(causes)?;
    account.subject(&causes.frame.interpretation, &causes.standing.identity, &causes.frame.current)?;
    for (field, key, edition) in [
        ("Frame.math", &causes.frame.math, b"FirstMath".as_slice()),
        ("Frame.form", &causes.frame.form, b"FirstRecord".as_slice()),
    ] {
        let known = account.equal(&[key.tag], &[Key::DECLARATION])? && account.equal(&key.bytes, edition)?;
        if !known {
            let fault = account.fault(FaultKind::Unsupported, place(Input, field), "edition");
            let operand = Operand::Key(account.keep(key)?);
            return Err(show(account, fault, None, Shown::One(operand))?);
        }
    }

    let quantities = Quantities {
        amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
        per_act: Quantity::AmountPerAct(account.keep(&causes.frame.unit)?),
    };
    let maps = kinds_and_duplicates(account, causes, &quantities)?;
    forms(account, causes)?;
    let families = declarations(account, causes, maps.families.rows())?;
    act_coordinates(account, causes)?;

    subject_and_spelling(account, causes, &quantities)?;
    act_coverage(account, &maps)?;
    profile_coverage(account, &causes.standing, families, &maps)?;
    let subject = bounds_and_identities(account, causes, maps, quantities)?;
    settings(account, &subject)?;
    Ok(subject)
}

// A Registration has no mandatory coordinate (´tab:pnfirst:names´), and the forms have refused every other family.
fn act_coordinates(account: &mut Account, causes: &Causes) -> Result<(), Fault> {
    for (i, act) in causes.entering.current.iter().enumerate() {
        account.visit()?;
        if let Some(first) = act.mandatory.first() {
            let fault = account.fault(
                FaultKind::InvalidRequest,
                at(place(Input, "Entering.current.mandatory"), i),
                "extra",
            );
            let within = coordinate(account, &act.family, &first.name)?;
            return Err(show(account, fault, Some(within), Shown::Row)?);
        }
    }
    Ok(())
}

fn literal(account: &mut Account, location: Place, text: &'static str) -> Result<producer::Number, Fault> {
    account.text(text.len())?;
    producer::read(location, &Fraction(text.into()), account)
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
    if key.tag > Key::EVIDENCE {
        unknown.get_or_insert(key);
        return Ok(());
    }
    let fault = account.fault(FaultKind::InvalidRequest, location, "kind");
    let actual = Operand::Key(account.keep(key)?);
    Err(show(account, fault, None, Shown::One(actual))?)
}

fn name(account: &mut Account, key: &Key, expected: &[u8], location: Place) -> Result<(), Fault> {
    let known = account.equal(&key.bytes, expected)?;
    if known {
        Ok(())
    } else {
        Err(key_stop(account, location, "name", key)?)
    }
}

fn related(account: &mut Account, actual: &Relation, expected: &Relation, location: Place) -> Result<(), Fault> {
    let supported = account.same(actual, expected)?;
    if !supported {
        let fault = account.fault(FaultKind::Unsupported, location, "relation");
        return Err(show(account, fault, None, Shown::One(Operand::Relation(actual.clone())))?);
    }
    Ok(())
}

enum Expect<'a> {
    // Only listed families fix these tags (´tab:pnfirst:priority´), (´tab:pnfirst:names´).
    Endpoint(&'a Key, u8),
    Key(&'a Key, u8),
    // The missing roles of an incomplete act. Their kinds are tested before the form pass refuses the act.
    Roles(&'a [Key]),
    Magnitude(&'a Value, &'a Quantity, &'a Key, Option<&'static str>),
    // Read elsewhere: editions in `prepare`, relations and granularity in `declarations`, metrics in `expect` itself.
    // The form pass reads unsupported lists. Leg positions are scalars checked in incidence.
    Elsewhere,
}

// What each leaf may hold (´def:pnfirst:subjects´), including the sole admitted settings (´dec:pnfirst:settings´).
fn expect<'a>(leaf: &Leaf<'a>, causes: &'a Causes, quantities: &'a Quantities) -> Expect<'a> {
    use Expect::{Elsewhere, Magnitude};
    use Field as F;
    let per_act = &quantities.per_act;
    let now = &causes.frame.current;
    let next = &causes.frame.successor;
    let limit = |metric: &Metric| match metric {
        Metric::Price => per_act,
        Metric::Wall => &Quantity::Ratio,
    };
    match leaf.field {
        F::AnchorActor(k) | F::CompletedActor(k) | F::ActAuthor(k) => Expect::Key(k, Key::ACTOR),
        F::AnchorProfile(k) | F::ProfileReference(k) => Expect::Key(k, Key::PROFILE),
        F::ActIdentity(k) | F::AnchorRegistration(k) | F::ActReference(k) => Expect::Key(k, Key::ACT),
        F::LegRole(k) => Expect::Key(k, Key::ROLE),
        F::ActCompletion(Completion::Incomplete(roles)) => Expect::Roles(roles),
        F::CompletedAmount(v) => Magnitude(v, &quantities.amount, now, None),
        F::ActSource(k) => Expect::Endpoint(k, Key::ACTOR),
        F::ActTarget(k) | F::LegEndpoint(k) => Expect::Endpoint(k, Key::PROFILE),
        F::ActCompletion(Completion::Complete(k))
        | F::Current(k)
        | F::Successor(k)
        | F::Boundary(k)
        | F::NextBoundary(k)
        | F::RepresentationBoundary(k)
        | F::NextRepresentationBoundary(k) => Expect::Key(k, Key::BOUNDARY),
        F::MandatoryName(k)
        | F::ContextualName(k)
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
        | F::RuleName(k)
        | F::Family(k)
        | F::CoordinateFamily(k)
        | F::CoordinateName(k)
        | F::MassFamily(k)
        | F::ParameterName(k)
        | F::ThresholdName(k) => Expect::Key(k, Key::DECLARATION),
        F::WeightName(k) | F::MassDomain(k) => Expect::Key(k, Key::DOMAIN),
        F::Override(_)
        | F::PriorAmount(_)
        | F::Persistent(_)
        | F::New(_)
        | F::Prior(_)
        | F::LegPosition(_)
        | F::Price(PriceForm::RecoverFromProduct)
        | F::NextPolicy(NextPolicy::Carry)
        | F::Math(_)
        | F::Form(_)
        | F::Granularity(_)
        | F::RepresentationMetric(_)
        | F::NextMetric(_)
        | F::RepresentationEndpoint(_)
        | F::NextEndpoint(_)
        | F::RuleRelation(_)
        | F::ThresholdRelation(_) => Elsewhere,
        F::Numeraire(v) | F::Price(PriceForm::Supplied(v)) => Magnitude(v, per_act, now, None),
        F::MandatoryValue(v) | F::ContextualValue(v) | F::Floor(v) | F::Wall(v) | F::Policy(v) => {
            Magnitude(v, &Quantity::Ratio, now, None)
        }
        F::Capacity(v) => Magnitude(v, &Quantity::Count, now, None),
        F::RepresentationLimit(v) => Magnitude(v, limit(&causes.present.representation.metric), now, None),
        F::NextLimit(v) => Magnitude(v, limit(&causes.controller.next_representation.metric), next, None),
        F::NextNumeraire(v) => Magnitude(v, per_act, next, None),
        F::NextPolicy(NextPolicy::Announced(v)) => Magnitude(v, &Quantity::Ratio, next, None),
        F::Full(v) | F::SelfBase(v) | F::Upper(v) | F::Weight(v) | F::MassValue(v) | F::DepthMass(v) | F::Hop(v) => {
            Magnitude(v, &Quantity::Ratio, now, Some("1"))
        }
        F::Deadband(v) => Magnitude(v, &Quantity::Ratio, now, Some("1/20")),
        F::AbsoluteCap(v) => Magnitude(v, &Quantity::Ratio, now, Some("1/100")),
        F::RelativeCap(v) => Magnitude(v, &Quantity::Ratio, now, Some("1/10")),
        F::Lower(v) => Magnitude(v, &Quantity::Ratio, now, Some("-1")),
        F::Parameter(v) => Magnitude(v, &Quantity::Ratio, now, Some("1/400")),
        F::Depth(v) => Magnitude(v, &Quantity::Count, now, Some("1")),
        // The settings pass checks the grid length before comparing either position.
        F::Rung(v) => Magnitude(
            v,
            &Quantity::Ratio,
            now,
            Some(if leaf.place.row == Some(0) { "1" } else { "0" }),
        ),
        F::Margin(v) => Magnitude(v, &Quantity::Ratio, now, Some("5/4")),
    }
}

struct Maps<'a> {
    acts: Index<'a, Act>,
    writers: Index<'a, Act>,
    anchors: Index<'a, Anchor>,
    funding: Index<'a, Completed>,
    families: Index<'a, Key>,
    weights: Index<'a, Named>,
    masses: Index<'a, Mass>,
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
            return Err(positions(account, location, "duplicate", i, j)?);
        }
    }
    Ok(index)
}

fn position(index: usize) -> u32 {
    u32::try_from(index).expect("import accepts only offsets that fit in a place")
}

fn positions(a: &mut Account, loc: Place, reason: &'static str, i: usize, j: usize) -> Result<Fault, Fault> {
    let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
    show(a, fault, None, Shown::Positions(position(i.min(j)), position(i.max(j))))
}

fn inside(a: &Account, mut fault: Fault, within: Within) -> Fault {
    if let Some(w) = &mut fault.witness {
        w.within = Some(within);
    }
    a.at_stop(fault)
}

fn key_stop(a: &mut Account, loc: Place, reason: &'static str, key: &Key) -> Result<Fault, Fault> {
    let kind = match reason {
        "form" | "name" => FaultKind::Unsupported,
        _ => FaultKind::InvalidRequest,
    };
    let fault = a.fault(kind, loc, reason);
    let key = a.keep(key)?;
    show(a, fault, None, Shown::One(Operand::Key(key)))
}

fn both(a: &mut Account, fault: Fault, expected: Operand, actual: Operand) -> Result<Fault, Fault> {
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

fn compared(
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

fn unequal(a: &mut Account, loc: Place, reason: &'static str, actual: &Value, expected: &Value) -> Result<(), Fault> {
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

fn current_zero(a: &mut Account, v: &Value) -> Result<Value, Fault> {
    zero(a, &v.quantity, &v.boundary, &v.vintage)
}

fn binding(a: &mut Account, loc: Place, left: &Key, right: &Key, reason: &'static str) -> Result<(), Fault> {
    if !a.same(left, right)? {
        let fault = a.fault(FaultKind::InvalidRequest, loc, reason);
        let expected = Operand::Key(a.keep(left)?);
        let actual = Operand::Key(a.keep(right)?);
        return Err(both(a, fault, expected, actual)?);
    }
    Ok(())
}

fn leg_stop(a: &mut Account, i: usize, leg: &Incidence, reason: &'static str, target: Option<&Key>) -> Result<Fault, Fault> {
    let field = match reason {
        "position" => "Entering.current.incidence.position",
        "name" => "Entering.current.incidence.role",
        "endpoint" => "Entering.current.incidence.endpoint",
        _ => "Entering.current.incidence",
    };
    let kind = if reason == "name" {
        FaultKind::Unsupported
    } else {
        FaultKind::InvalidRequest
    };
    let fault = a.fault(kind, at(place(Input, field), i), reason);
    let leg = Within::Leg(a.keep(leg)?);
    let shown = if let Some(key) = target {
        Shown::One(Operand::Key(a.keep(key)?))
    } else {
        Shown::Row
    };
    show(a, fault, Some(leg), shown)
}

const CURRENT: &str = "Entering.current";
const FUNDS: &str = "Entering.F";
const ANCHORS: &str = "Frame.anchors";

fn integer(a: &mut Account, loc: Place, count: usize) -> Result<producer::Number, Fault> {
    let n = u64::try_from(count).map_err(|_| a.fault(FaultKind::Unsupported, loc, "u64 overflow"))?;
    a.text(n.checked_ilog10().map_or(1, |x| x as usize + 1))?;
    producer::read(loc, &Fraction(n.to_string()), a)
}

fn count_value(a: &mut Account, frame: &Frame, count: usize) -> Result<Value, Fault> {
    let number = integer(a, place(Input, CURRENT), count)?;
    a.value(&Quantity::Count, &frame.current, &frame.current, number.into_fraction())
}

fn current(a: &mut Account, subject: &Subject<'_>, q: &Quantity, n: &producer::Number) -> Result<Value, Fault> {
    let date = &subject.causes.frame.current;
    a.text(n.text().len())?;
    a.value(q, date, date, Fraction(n.text().to_owned()))
}

fn calculate<T>(
    a: &mut Account,
    operation: &'static str,
    column: &'static str,
    actor: Option<&Key>,
    calculate: impl FnOnce(&mut Account) -> Result<T, Fault>,
) -> Result<T, Fault> {
    calculate(a).or_else(|fault| {
        if !matches!(fault.predicate, "size" | "text length" | "nonzero divisor") {
            return Err(fault);
        }
        let column = (fault.predicate == "size").then_some(column);
        let term = actor.filter(|_| column.is_some()).map(|k| a.keep(k)).transpose()?;
        Err(show(a, fault, None, Shown::Calculation { operation, column, term })?)
    })
}

fn show(a: &mut Account, mut fault: Fault, within: Option<Within>, shown: Shown) -> Result<Fault, Fault> {
    a.row::<Witness>()?;
    fault.witness = Some(Box::new(Witness { within, shown }));
    Ok(a.at_stop(fault))
}

fn minimum(a: &mut Account, location: Place, actor: &Key, left: &Value, right: &Value) -> Result<(bool, Comparison), Fault> {
    let x = producer::read(location, &left.number, a)?;
    let y = producer::read(location, &right.number, a)?;
    let pass = producer::order(location, &x, &y, a)? != Ordering::Less;
    let verdict = if pass { Verdict::Pass } else { Verdict::Fail };
    Ok((pass, tell(a, Some(actor), left, Relation::GreaterEqual, right, verdict)?))
}

fn unit(q: &Quantity) -> Option<&Key> {
    match q {
        Quantity::Amount(k) | Quantity::AmountPerAct(k) => Some(k),
        _ => None,
    }
}

fn value_failure(a: &mut Account, fault: Fault, value: &Value, quantity: &Quantity, date: &Key) -> Result<Fault, Fault> {
    let shown = match fault.predicate {
        "spelling" => Shown::One(Operand::Number(a.keep(&value.number)?)),
        "quantity" => {
            let left = Operand::Quantity(a.keep(quantity)?);
            let right = Operand::Quantity(a.keep(&value.quantity)?);
            return both(a, fault, left, right);
        }
        "unit" => {
            if let (Some(left), Some(right)) = (unit(quantity), unit(&value.quantity)) {
                let expected = Operand::Key(a.keep(left)?);
                let actual = Operand::Key(a.keep(right)?);
                return both(a, fault, expected, actual);
            }
            return Ok(fault);
        }
        "use" | "vintage" => {
            let key = if fault.predicate == "use" {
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

fn coordinate(a: &mut Account, family: &Key, name: &Key) -> Result<Within, Fault> {
    Ok(Within::Coordinate {
        family: a.keep(family)?,
        name: a.keep(name)?,
    })
}

fn context(a: &mut Account, c: &Causes, leaf: &Leaf<'_>, fault: Fault) -> Result<Fault, Fault> {
    let Some(offset) = leaf.inner else { return Ok(fault) };
    if fault.witness.is_none() {
        return Ok(fault);
    }
    let Some(index) = leaf.place.row else { return Ok(fault) };
    let i = index as usize;
    a.visit()?;
    let act = &c.entering.current[i];
    let j = offset as usize;
    let within = match leaf.field {
        Field::LegRole(_) | Field::LegEndpoint(_) | Field::LegPosition(_) => Within::Leg(a.keep(&act.incidence[j])?),
        Field::MandatoryName(_) | Field::MandatoryValue(_) => coordinate(a, &act.family, &act.mandatory[j].name)?,
        Field::ContextualName(_) | Field::ContextualValue(_) => coordinate(a, &act.family, &act.contextual[j].name)?,
        Field::ActReference(key) | Field::ProfileReference(key) => Within::Reference {
            offset,
            key: a.keep(key)?,
        },
        _ => return Ok(fault),
    };
    Ok(inside(a, fault, within))
}

fn listed_family(a: &mut Account, c: &Causes, loc: Place) -> Result<bool, Fault> {
    let Some(index) = loc.row else {
        return Err(a.fault(FaultKind::BackendFailure, loc, "identity"));
    };
    a.visit()?;
    let act = &c.entering.current[index as usize];
    Ok(a.equal(&[act.family.tag], &[Key::DECLARATION])?
        && (a.equal(&act.family.bytes, b"Registration")? || a.equal(&act.family.bytes, b"Opinion")?))
}

fn inner_maps(a: &mut Account, i: usize, act: &Act) -> Result<(), Fault> {
    let index = legs(a, &act.incidence, |leg| (&leg.role, &leg.endpoint, leg.position))?;
    for pair in index.rows().windows(2) {
        a.visit()?;
        let (x, left) = pair[0];
        let (y, right) = pair[1];
        if compare_leg(a, index.key(left), index.key(right))?.is_eq() {
            let fault = positions(a, at(place(Input, "Entering.current.incidence"), i), "duplicate", x, y)?;
            return Err({
                let leg = a.keep(right)?;
                inside(a, fault, Within::Leg(leg))
            });
        }
    }
    for (field, rows) in [
        ("Entering.current.mandatory", &act.mandatory),
        ("Entering.current.contextual", &act.contextual),
    ] {
        let index = sorted(a, rows, |r| (&r.name, None))?;
        for pair in index.rows().windows(2) {
            a.visit()?;
            let (x, left) = pair[0];
            let (y, right) = pair[1];
            if a.same(&left.name, &right.name)? {
                let fault = positions(a, at(place(Input, field), i), "duplicate", x, y)?;
                let within = Within::Coordinate {
                    family: a.keep(&act.family)?,
                    name: a.keep(&right.name)?,
                };
                return Err(inside(a, fault, within));
            }
        }
    }
    for (field, rows) in [
        ("Entering.current.act-references", &act.act_references),
        ("Entering.current.profile-references", &act.profile_references),
    ] {
        let index = sorted(a, rows, |r| (r, None))?;
        for pair in index.rows().windows(2) {
            a.visit()?;
            let (x, left) = pair[0];
            let (y, right) = pair[1];
            if a.same(left, right)? {
                let fault = positions(a, at(place(Input, field), i), "duplicate", x, y)?;
                let within = Within::Reference {
                    offset: position(y),
                    key: a.keep(right)?,
                };
                return Err(inside(a, fault, within));
            }
        }
    }
    Ok(())
}

// Lists that have to be empty, then family, completion and roles of each act (´tab:pnfirst:priority´), step 3.
fn forms(a: &mut Account, c: &Causes) -> Result<(), Fault> {
    let e = &c.entering;
    for (field, key) in [
        ("Frame.overrides", c.frame.overrides.first().map(|r| &r.name)),
        ("Entering.prior", e.prior.first().map(|r| &r.identity)),
        ("Entering.prior-amounts", e.prior_amounts.first().map(|r| &r.actor)),
        (
            "Entering.persistent-settlements",
            e.persistent_settlements.first().map(|r| &r.item),
        ),
        ("Entering.new-settlements", e.new_settlements.first().map(|r| &r.item)),
    ] {
        if let Some(key) = key {
            a.visit()?;
            return Err(key_stop(a, at(place(Input, field), 0), "form", key)?);
        }
    }
    for (i, act) in e.current.iter().enumerate() {
        a.visit()?;
        let loc = at(place(Input, "Entering.current.family"), i);
        if !a.equal(&act.family.bytes, b"Registration")? {
            let why = if a.equal(&act.family.bytes, b"Opinion")? {
                "form"
            } else {
                "name"
            };
            return Err(key_stop(a, loc, why, &act.family)?);
        }
        if let Completion::Incomplete(_) = &act.completion {
            let fault = a.fault(
                FaultKind::Unsupported,
                at(place(Input, "Entering.current.completion"), i),
                "form",
            );
            let operand = Operand::Completion(a.keep(&act.completion)?);
            return Err(show(a, fault, None, Shown::One(operand))?);
        }
        for leg in &act.incidence {
            a.visit()?;
            if !a.equal(&leg.role.bytes, b"Binary")? {
                return Err(leg_stop(a, i, leg, "name", None)?);
            }
        }
    }
    Ok(())
}

// Anchored acts first, then the persons with an anchor, then those with F, then the references (´alg:pnfirst:coverage´).
fn act_coverage(a: &mut Account, m: &Maps<'_>) -> Result<(), Fault> {
    for &(i, row) in m.anchors.rows() {
        a.visit()?;
        if m.acts.find(a, (&row.registration, None))?.is_none() {
            return Err(key_stop(a, at(place(Input, ANCHORS), i), "missing", &row.registration)?);
        }
    }
    exactly_authors(a, m, &m.anchors, ANCHORS)?;
    exactly_authors(a, m, &m.funding, FUNDS)?;
    for &(i, act) in m.acts.rows() {
        a.visit()?;
        for (j, key) in act.act_references.iter().enumerate() {
            a.visit()?;
            if m.acts.find(a, (key, None))?.is_none() {
                let fault = a.fault(
                    FaultKind::InvalidRequest,
                    at(place(Input, "Entering.current.act-references"), i),
                    "missing",
                );
                let within = Within::Reference {
                    offset: position(j),
                    key: a.keep(key)?,
                };
                return Err(show(a, fault, Some(within), Shown::Row)?);
            }
        }
    }
    Ok(())
}

// The authors of the current acts are exactly the persons of this list, first none missing, then none too many.
fn exactly_authors<T>(a: &mut Account, m: &Maps<'_>, persons: &Index<'_, T>, field: &'static str) -> Result<(), Fault> {
    for (_, act) in m.acts.rows() {
        a.visit()?;
        if persons.find(a, (&act.author, None))?.is_none() {
            return Err(key_stop(a, place(Input, field), "missing", &act.author)?);
        }
    }
    for &(i, row) in persons.rows() {
        a.visit()?;
        let (actor, _) = persons.key(row);
        if m.writers.find(a, (actor, None))?.is_none() {
            return Err(key_stop(a, at(place(Input, field), i), "extra", actor)?);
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
                a.fault(FaultKind::InvalidRequest, loc, "nonnegative"),
                Some(&row.actor),
                &row.amount,
                Relation::GreaterEqual,
                &expected,
            )?);
        }
    }
    Ok(())
}

// Every anchor against its act, then no Profile twice, then the acts (´alg:pnfirst:legs´).
// The forms admit no other family yet, so the family of an anchored act and that of a target need no test here.
fn bindings(a: &mut Account, c: &Causes, m: &Maps<'_>) -> Result<(), Fault> {
    for &(i, row) in m.anchors.rows() {
        a.visit()?;
        let loc = at(place(Input, ANCHORS), i);
        let (_, act) = m
            .acts
            .find(a, (&row.registration, None))?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))?;
        if !a.same(&row.actor, &act.author)? || !a.same(&row.profile, &act.target)? {
            return Err(key_stop(a, loc, "anchor", &row.registration)?);
        }
    }
    let by_profile = sorted(a, &c.frame.anchors, |r| (&r.profile, None))?;
    for pair in by_profile.rows().windows(2) {
        a.visit()?;
        if a.same(&pair[0].1.profile, &pair[1].1.profile)? {
            return Err(positions(
                a,
                at(place(Input, ANCHORS), pair[1].0),
                "anchor",
                pair[0].0,
                pair[1].0,
            )?);
        }
    }
    for (i, act) in c.entering.current.iter().enumerate() {
        a.visit()?;
        let here = |field| at(place(Input, field), i);
        if let Completion::Complete(date) = &act.completion {
            binding(a, here("Entering.current.completion"), &c.frame.current, date, "boundary")?;
        }
        binding(a, here("Entering.current.source"), &act.author, &act.source, "source")?;
        let loc = here("Entering.current.target");
        let (_, anchor) = m
            .anchors
            .find(a, (&act.author, None))?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))?;
        binding(a, loc, &anchor.profile, &act.target, "target")?;
        incidence(a, i, act)?;
    }
    Ok(())
}

// The single leg of (´tab:pnfirst:names´). Its role is already known from the forms.
fn incidence(a: &mut Account, i: usize, act: &Act) -> Result<(), Fault> {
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
        return Err(leg_stop(a, i, &leg, "missing", None)?);
    }
    for leg in &act.incidence {
        a.visit()?;
        let matches = a.same(&leg.endpoint, &act.target)?;
        let first = a.same(&leg.position, &0)?;
        if act.incidence.len() > 1 {
            if !matches || !first {
                return Err(leg_stop(a, i, leg, "extra", None)?);
            }
        } else if !matches {
            return Err(leg_stop(a, i, leg, "endpoint", Some(&act.target))?);
        } else if !first {
            return Err(leg_stop(a, i, leg, "position", None)?);
        }
    }
    Ok(())
}

// A declared coordinate too many, or without a row the place of a missing one.
type Gap<'a> = (Place, Option<&'a Coordinate>);

fn profile_names<'a>(account: &mut Account, profile: &'a Profile, opinion_listed: bool) -> Result<Option<Gap<'a>>, Fault> {
    for (index, parameter) in profile.parameters.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "Profile.parameters"), index);
        name(account, &parameter.name, b"e", location)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        if !account.equal(&mass.family.bytes, b"Registration")? && !account.equal(&mass.family.bytes, b"Opinion")? {
            let location = at(place(Input, "Profile.masses"), index);
            return Err(key_stop(account, location, "name", &mass.family)?);
        }
    }
    let mut polarity = false;
    let mut reaction = false;
    let mut extra_coordinate = None;
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "Profile.clips.coordinates"), index);
        if account.equal(&coordinate.family.bytes, b"Registration")? {
            extra_coordinate.get_or_insert((location, coordinate));
            continue;
        }
        name(account, &coordinate.family, b"Opinion", location)?;
        if account.equal(&coordinate.name.bytes, b"polarity")? {
            polarity = true;
        } else if account.equal(&coordinate.name.bytes, b"reaction")? {
            reaction = true;
        } else {
            extra_coordinate.get_or_insert((location, coordinate));
        }
    }
    Ok(if let Some((location, row)) = extra_coordinate {
        Some((location, Some(row)))
    } else if opinion_listed && !polarity {
        Some((place(Input, "Profile.clips[Opinion].coordinates[polarity]"), None))
    } else if opinion_listed && !reaction {
        Some((place(Input, "Profile.clips[Opinion].coordinates[reaction]"), None))
    } else {
        None
    })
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
            return Err(key_stop(account, location, "name", &entry.name)?);
        }
    }
    Ok(table
        .iter()
        .zip(found)
        .find_map(|((_, _, field), present)| (!present).then_some(*field)))
}

fn kinds_and_duplicates<'a>(account: &mut Account, causes: &'a Causes, quantities: &Quantities) -> Result<Maps<'a>, Fault> {
    let mut waiting = None;
    leaves::walk(account, causes, |account, leaf| {
        let mut unknown = None;
        let result = match expect(&leaf, causes, quantities) {
            Expect::Key(key, tag) => key_kind(account, key, tag, leaf.place, &mut unknown),
            Expect::Roles(roles) => role_kinds(account, leaf.place, roles, &mut unknown),
            Expect::Magnitude(value, ..) => shape_value(account, leaf.place, value, &mut unknown),
            Expect::Endpoint(key, tag) if listed_family(account, causes, leaf.place)? => {
                key_kind(account, key, tag, leaf.place, &mut unknown)
            }
            Expect::Endpoint(..) | Expect::Elsewhere => Ok(()),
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
    let p = &causes.standing;
    let families = unique(account, "Profile.clips", &p.families, |k| (k, None))?;
    unique(account, "Controller.rules", &causes.controller.rules, |r| (&r.name, None))?;
    unique(account, "Profile.thresholds", &p.thresholds, |r| (&r.name, None))?;
    unique(account, "Profile.parameters", &p.parameters, |r| (&r.name, None))?;
    let weights = unique(account, "Profile.weights", &p.weights, |r| (&r.name, None))?;
    let masses = unique(account, "Profile.masses", &p.masses, |r| (&r.family, Some(&r.domain)))?;
    unique(account, "Profile.clips.coordinates", &p.coordinates, |r| {
        (&r.family, Some(&r.name))
    })?;
    let entering = &causes.entering;
    let acts = unique(account, CURRENT, &entering.current, |r| (&r.identity, None))?;
    // Several acts may have the same author. This index serves only membership and whole runs.
    let writers = sorted(account, &entering.current, |r| (&r.author, None))?;
    let anchors = unique(account, ANCHORS, &causes.frame.anchors, |r| (&r.actor, None))?;
    let funding = unique(account, FUNDS, &entering.completed, |r| (&r.actor, None))?;
    for (i, act) in entering.current.iter().enumerate() {
        account.visit()?;
        inner_maps(account, i, act)?;
    }
    if let Some((leaf, key)) = waiting {
        let fault = account.fault(FaultKind::Unsupported, leaf.place, "kind");
        let operand = Operand::Key(account.keep(key)?);
        let fault = show(account, fault, None, Shown::One(operand))?;
        return Err(context(account, causes, &leaf, fault)?);
    }
    Ok(Maps {
        acts,
        writers,
        anchors,
        funding,
        families,
        weights,
        masses,
    })
}

/// Resolve every name and relation before reporting the first gap.
fn declarations(account: &mut Account, causes: &Causes, family_order: &[(usize, &Key)]) -> Result<[bool; 2], Fault> {
    const RULES: [(&[u8], Relation, &str); 5] = [
        (b"deadband", Relation::LessEqual, "Controller.rules[deadband]"),
        (b"absolute-cap", Relation::LessEqual, "Controller.rules[absolute-cap]"),
        (b"relative-cap", Relation::LessEqual, "Controller.rules[relative-cap]"),
        (b"floor", Relation::GreaterEqual, "Controller.rules[floor]"),
        (b"policy", Relation::LessEqual, "Controller.rules[policy]"),
    ];
    const THRESHOLDS: [(&[u8], Relation, &str); 3] = [
        (b"fence", Relation::LessEqual, "Profile.thresholds[fence]"),
        (b"safety", Relation::GreaterEqual, "Profile.thresholds[safety]"),
        (b"door", Relation::GreaterEqual, "Profile.thresholds[door]"),
    ];
    let frame = &causes.frame;
    let controller = &causes.controller;
    let profile = &causes.standing;
    name(account, &controller.law, b"InterimWall", place(Input, "Controller.law"))?;
    name(
        account,
        &profile.activation,
        b"ClampedModel",
        place(Input, "Profile.activation"),
    )?;
    name(account, &profile.gain, b"WallGain", place(Input, "Profile.gain"))?;
    name(account, &profile.cap_lemma, b"ReferenceCap", place(Input, "Profile.lemma"))?;
    if !account.same(&frame.granularity, &Granularity::Rational)? {
        let fault = account.fault(FaultKind::Unsupported, place(Input, "Frame.granularity"), "form");
        let operand = Operand::Granularity(account.keep(&frame.granularity)?);
        return Err(show(account, fault, None, Shown::One(operand))?);
    }
    let mut families = [false; 2];
    for &(index, key) in family_order {
        account.visit()?;
        if account.equal(&key.bytes, b"Opinion")? {
            families[0] = true;
        } else if account.equal(&key.bytes, b"Registration")? {
            families[1] = true;
        } else {
            let location = at(place(Input, "Profile.clips"), index);
            return Err(key_stop(account, location, "name", key)?);
        }
    }
    let coordinate_gap = profile_names(account, profile, families[0])?;
    related(
        account,
        &causes.present.representation.endpoint,
        &Relation::LessEqual,
        place(Input, "Present.representation"),
    )?;
    related(
        account,
        &controller.next_representation.endpoint,
        &Relation::LessEqual,
        place(Input, "Controller.next-representation"),
    )?;
    let controller_gap = ruled(account, "Controller.rules", &controller.rules, &RULES)?;
    let threshold_gap = ruled(account, "Profile.thresholds", &profile.thresholds, &THRESHOLDS)?;
    if let Some((location, surplus)) = coordinate_gap {
        let Some(row) = surplus else {
            return Err(account.fault(FaultKind::InvalidRequest, location, "missing"));
        };
        let within = coordinate(account, &row.family, &row.name)?;
        let fault = account.fault(FaultKind::InvalidRequest, location, "extra");
        return Err(show(account, fault, Some(within), Shown::Row)?);
    }
    if let Some(field) = controller_gap.or(threshold_gap) {
        return Err(account.fault(FaultKind::InvalidRequest, place(Input, field), "missing"));
    }
    Ok(families)
}

// The number comes last. When it is too large and waits, all other tests of its value are done.
fn check_value(account: &mut Account, location: Place, value: &Value, quantity: &Quantity, date: &Key) -> Result<(), Fault> {
    if !account.same(&value.quantity, quantity)? {
        let reason = match (&value.quantity, quantity) {
            (Quantity::Amount(_), Quantity::Amount(_)) | (Quantity::AmountPerAct(_), Quantity::AmountPerAct(_)) => "unit",
            _ => "quantity",
        };
        return Err(account.fault(FaultKind::InvalidRequest, location, reason));
    }
    for (field, reason) in [(&value.boundary, "use"), (&value.vintage, "vintage")] {
        if !account.same(field, date)? {
            return Err(account.fault(FaultKind::InvalidRequest, location, reason));
        }
    }
    if matches!(quantity, Quantity::Count) {
        producer::natural(location, value, account)?;
    }
    producer::read(location, &value.number, account).map(drop)
}

fn shape_value<'a>(account: &mut Account, location: Place, value: &'a Value, unknown: &mut Option<&'a Key>) -> Result<(), Fault> {
    key_kind(account, &value.boundary, Key::BOUNDARY, location, unknown)?;
    key_kind(account, &value.vintage, Key::BOUNDARY, location, unknown)?;
    if let Some(key) = unit(&value.quantity) {
        key_kind(account, key, Key::DECLARATION, location, unknown)?;
    }
    Ok(())
}

fn role_kinds<'a>(account: &mut Account, location: Place, roles: &'a [Key], unknown: &mut Option<&'a Key>) -> Result<(), Fault> {
    for role in roles {
        account.visit()?;
        key_kind(account, role, Key::ROLE, location, unknown)?;
    }
    Ok(())
}

fn subject_and_spelling(account: &mut Account, causes: &Causes, quantities: &Quantities) -> Result<(), Fault> {
    let mut oversized = None;
    leaves::walk(account, causes, |account, leaf| {
        if let Expect::Magnitude(value, quantity, date, _) = expect(&leaf, causes, quantities)
            && let Err(fault) = check_value(account, leaf.place, value, quantity, date)
        {
            if fault.kind == FaultKind::Unsupported && fault.predicate == "size" {
                oversized.get_or_insert((fault, leaf, value));
            } else {
                let fault = value_failure(account, fault, value, quantity, date)?;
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

fn settings(account: &mut Account, subject: &Subject<'_>) -> Result<(), Fault> {
    let causes = subject.causes;
    let quantities = &subject.quantities;
    supporting_domains(account, &subject.maps.masses)?;
    list_lengths(account, &causes.standing)?;
    // The subject and spelling pass has already established canonical fractions.
    leaves::walk(account, causes, |account, leaf| {
        if let Expect::Magnitude(value, _, _, Some(text)) = expect(&leaf, causes, quantities) {
            let supported = account.equal(value.number.0.as_bytes(), text.as_bytes())?;
            if !supported {
                let fault = account.fault(FaultKind::Unsupported, leaf.place, "setting");
                let number = Operand::Number(account.keep(&value.number)?);
                return Err(show(account, fault, None, Shown::One(number))?);
            }
        }
        Ok(())
    })
}

struct Quantities {
    amount: Quantity,
    per_act: Quantity,
}

struct Subject<'a> {
    maps: Maps<'a>,
    quantities: Quantities,
    causes: &'a Causes,
    u: producer::Number,
    price: producer::Number,
    wall: producer::Number,
    next_u: producer::Number,
}

fn profile_coverage(account: &mut Account, profile: &Profile, families: [bool; 2], maps: &Maps<'_>) -> Result<(), Fault> {
    for (present, field) in [
        (families[0], "Profile.clips[Opinion]"),
        (families[1], "Profile.clips[Registration]"),
        (!profile.parameters.is_empty(), "Profile.parameters[e]"),
    ] {
        if !present {
            return Err(account.fault(FaultKind::InvalidRequest, place(Input, field), "missing"));
        }
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        let found = maps.weights.find(account, (&mass.domain, None))?.is_some();
        if !found {
            return Err(key_stop(
                account,
                at(place(Input, "Profile.masses"), index),
                "missing",
                &mass.domain,
            )?);
        }
    }
    for (index, weight) in profile.weights.iter().enumerate() {
        account.visit()?;
        let mut found = false;
        for (_, family) in maps.families.rows() {
            account.visit()?;
            if maps.masses.find(account, (family, Some(&weight.name)))?.is_some() {
                found = true;
                break;
            }
        }
        if !found {
            return Err(key_stop(
                account,
                at(place(Input, "Profile.weights"), index),
                "extra",
                &weight.name,
            )?);
        }
    }
    Ok(())
}

fn supporting_domains(account: &mut Account, masses: &Index<'_, Mass>) -> Result<(), Fault> {
    for (family, field) in [
        (b"Registration".as_slice(), "Profile.masses[Registration]"),
        (b"Opinion".as_slice(), "Profile.masses[Opinion]"),
    ] {
        let mut count = 0_usize;
        for (_, mass) in masses.rows() {
            account.visit()?;
            if account.equal(&mass.family.bytes, family)? {
                count += 1;
            }
        }
        if count != 1 {
            return Err(account.fault(FaultKind::Unsupported, place(Input, field), "setting"));
        }
    }
    Ok(())
}

fn list_lengths(account: &mut Account, profile: &Profile) -> Result<(), Fault> {
    for (field, actual, expected) in [
        ("Profile.depth-masses", profile.depth_masses.len(), 1),
        ("Profile.shape", profile.hop_shape.len(), 1),
        ("Profile.rungs", profile.rungs.len(), 2),
    ] {
        if actual != expected {
            let fault = account.fault(FaultKind::Unsupported, place(Input, field), "setting");
            return Err(show(account, fault, None, Shown::One(Operand::Length(actual)))?);
        }
    }
    Ok(())
}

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
        ("Present.boundary", &present.boundary, &frame.current, "boundary"),
        (
            "Controller.next-boundary",
            &controller.next_boundary,
            &frame.successor,
            "boundary",
        ),
        ("Present.representation.boundary", &here.boundary, &frame.current, "boundary"),
        (
            "Controller.next-representation.boundary",
            &next.boundary,
            &frame.successor,
            "boundary",
        ),
        ("Present.representation.unit", &here.unit, &frame.unit, "unit"),
        ("Controller.next-representation.unit", &next.unit, &frame.unit, "unit"),
    ] {
        binding(account, place(Input, field), expected, actual, reason)?;
    }
    for (field, limit) in [
        ("Present.representation.limit", &here.limit),
        ("Controller.next-representation.limit", &next.limit),
    ] {
        let nil = current_zero(account, limit)?;
        unequal(account, place(Input, field), "zero limit", limit, &nil)?;
    }
    let repeated = account.same(&frame.current, &frame.successor)?;
    if repeated {
        let fault = account.fault(FaultKind::InvalidRequest, place(Input, "Frame.successor"), "successor");
        let left = Operand::Key(account.keep(&frame.current)?);
        let right = Operand::Key(account.keep(&frame.successor)?);
        return Err(both(account, fault, left, right)?);
    }

    let u = producer::read(place(Input, "Present.u"), &present.numeraire.number, account)?;
    let w = producer::read(place(Input, "Present.w"), &present.wall.number, account)?;
    let next_u = producer::read(place(Input, "Controller.next-u"), &controller.next_numeraire.number, account)?;
    for (field, number, value) in [
        ("Present.u", &u, &present.numeraire),
        ("Controller.next-u", &next_u, &controller.next_numeraire),
    ] {
        let loc = place(Input, field);
        let nil = literal(account, loc, "0")?;
        if producer::order(loc, number, &nil, account)? != Ordering::Greater {
            let expected = current_zero(account, value)?;
            let fault = account.fault(FaultKind::InvalidRequest, loc, "positive");
            return Err(compared(account, fault, None, value, Relation::Greater, &expected)?);
        }
    }
    let loc = place(Input, "Controller.floor");
    let fixed = literal(account, loc, "3/37")?;
    let floor = account.value(&Quantity::Ratio, &frame.current, &frame.current, fixed.into_fraction())?;
    unequal(account, loc, "floor", &controller.floor, &floor)?;
    let floor = producer::read(loc, &controller.floor.number, account)?;
    let loc = place(Input, "Present.w");
    if producer::order(loc, &floor, &w, account)? == Ordering::Greater {
        let fault = account.fault(FaultKind::InvalidRequest, loc, "below floor");
        return Err(compared(
            account,
            fault,
            None,
            &controller.floor,
            Relation::LessEqual,
            &present.wall,
        )?);
    }
    funds_not_negative(account, &maps)?;
    bindings(account, causes, &maps)?;
    // The product comes last, so that a size that cannot be calculated hides no proved defect (´tab:pnfirst:priority´).
    let expected = producer::product(place(Input, "Present.price"), &u, &w, account)?;

    if let PriceForm::Supplied(value) = &present.price {
        let loc = place(Input, "Present.price");
        account.text(expected.text().len())?;
        let amount = account.value(
            &quantities.per_act,
            &frame.current,
            &frame.current,
            Fraction(expected.text().to_owned()),
        )?;
        unequal(account, loc, "price", value, &amount)?;
    }
    Ok(Subject {
        causes,
        maps,
        quantities,
        wall: w,
        next_u,
        u,
        price: expected,
    })
}

fn zero(account: &mut Account, quantity: &Quantity, boundary: &Key, vintage: &Key) -> Result<Value, Fault> {
    let number = literal(account, place(Epoch, "Epoch.zero"), "0")?.into_fraction();
    account.value(quantity, boundary, vintage, number)
}

// Read each operand once for the gate and any later use, such as capacity slack.
fn at_most(
    account: &mut Account,
    location: Place,
    (left, a): (&Value, &producer::Number),
    (right, b): (&Value, &producer::Number),
) -> Result<(bool, Comparison), Fault> {
    let passes = producer::order(location, a, b, account)? != Ordering::Greater;
    let verdict = if passes { Verdict::Pass } else { Verdict::Fail };
    Ok((passes, evidence(account, left, right, verdict)?))
}

fn evidence(account: &mut Account, left: &Value, right: &Value, verdict: Verdict) -> Result<Comparison, Fault> {
    tell(account, None, left, Relation::LessEqual, right, verdict)
}

fn tell(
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

fn certify_hold(account: &mut Account, causes: &Causes, schedule: &Schedule) -> Result<bool, Fault> {
    let frame = &causes.frame;
    if !account.same(&schedule.boundary, &frame.successor)? {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "hold");
        let expected = Operand::Key(account.keep(&frame.successor)?);
        let actual = Operand::Key(account.keep(&schedule.boundary)?);
        return Err(both(account, fault, expected, actual)?);
    }
    if !account.same(&schedule.wall.number, &causes.present.wall.number)? {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "hold");
        let expected = Operand::Value(account.keep(&causes.present.wall)?);
        let actual = Operand::Value(account.keep(&schedule.wall)?);
        return Err(both(account, fault, expected, actual)?);
    }
    let wall = producer::read(place(Epoch, "Epoch.schedule.wall"), &schedule.wall.number, account)?;
    let floor = producer::read(place(Epoch, "Epoch.schedule.floor"), &schedule.floor.number, account)?;
    if producer::order(place(Epoch, "Epoch.schedule.floor"), &floor, &wall, account)? == Ordering::Greater {
        let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.floor"), "floor");
        return Err(compared(
            account,
            fault,
            None,
            &schedule.floor,
            Relation::LessEqual,
            &schedule.wall,
        )?);
    }
    let numeraire = producer::read(place(Epoch, "Epoch.schedule.u"), &schedule.numeraire.number, account)?;
    let loc = place(Epoch, "Epoch.schedule.price");
    let expected = producer::product(loc, &numeraire, &wall, account)?;
    let value = account.value(
        &schedule.price.quantity,
        &schedule.boundary,
        &schedule.boundary,
        expected.into_fraction(),
    )?;
    if let Err(fault) = unequal(account, loc, "identity", &schedule.price, &value) {
        if fault.predicate != "identity" {
            return Err(fault);
        }
        // Only a mistake of this call fails here, so neither the kind nor the cause is that of an input.
        let own = account.fault(FaultKind::BackendFailure, loc, "identity");
        return Err(Fault {
            witness: fault.witness,
            ..own
        });
    }
    // A hold changes nothing, so the step is zero and neither cap can refuse it yet. The relative cap counts in walls.
    let zero = literal(account, place(Epoch, "Epoch.schedule.wall"), "0")?;
    let one = literal(account, place(Epoch, "Epoch.schedule.wall"), "1")?;
    for (field, cap, scale) in [
        ("Controller.absolute-cap", &causes.controller.absolute_cap, &one),
        ("Controller.relative-cap", &causes.controller.relative_cap, &wall),
    ] {
        let loc = place(Input, field);
        let share = producer::read(loc, &cap.number, account)?;
        let limit = producer::product(loc, &share, scale, account)?;
        if producer::order(loc, &zero, &limit, account)? == Ordering::Greater {
            let step = current_zero(account, cap)?;
            let bound = account.value(&cap.quantity, &cap.boundary, &cap.vintage, limit.into_fraction())?;
            let fault = account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.wall"), "cap");
            return Err(compared(account, fault, None, &step, Relation::LessEqual, &bound)?);
        }
    }
    let policy = producer::read(place(Epoch, "Epoch.schedule.policy"), &schedule.policy.number, account)?;
    Ok(producer::order(place(Epoch, "Epoch.schedule.policy"), &wall, &policy, account)? != Ordering::Greater)
}

fn rows<T>(a: &mut Account, count: usize) -> Result<Vec<T>, Fault> {
    for _ in 0..count {
        a.row::<T>()?;
    }
    Ok(Vec::with_capacity(count))
}

// Capacity, policy and displays stand also without solvency (´alg:pnfirst:books´).
fn assess(a: &mut Account, s: &Subject<'_>) -> Result<(Assessment, bool), Fault> {
    let frame = &s.causes.frame;
    let present = &s.causes.present;
    a.row::<Assessment>()?;
    let accounts::Books {
        ledger,
        solvency,
        frozen,
    } = accounts::account(a, s)?;
    let k = &ledger.total.added;
    let loc = place(Input, "Present.K");
    let count = producer::read(loc, &k.number, a)?;
    let capacity_number = producer::read(loc, &present.capacity.number, a)?;
    let (room, capacity) = at_most(a, loc, (k, &count), (&present.capacity, &capacity_number))?;
    let slack = producer::difference(loc, &capacity_number, &count, a)?;
    let policy = producer::read(place(Input, "Present.d"), &present.policy.number, a)?;
    let (allowed, policy_test) = at_most(
        a,
        place(Input, "Present.d"),
        (&present.wall, &s.wall),
        (&present.policy, &policy),
    )?;
    // f = max(w,d), and the gate has just decided w ≤ d.
    let threshold = if allowed { &present.policy } else { &present.wall };
    let (balances, benchmarks) = displays(a, s, &ledger, threshold)?;
    let (after, pass) = if let Some(rows) = frozen {
        let solution = standing::solve(a, s, rows)?;
        a.row::<Admission>()?;
        let (answer, pass) = gates(a, s, solution, threshold, &count, &ledger)?;
        (AfterSolvency::Judged(Box::new(answer)), pass)
    } else {
        (AfterSolvency::Inapplicable, false)
    };
    let assessment = Assessment {
        ledger,
        solvency,
        capacity,
        slack: a.value(&Quantity::Count, &frame.current, &frame.current, slack.into_fraction())?,
        policy: policy_test,
        balances,
        benchmarks,
        after,
    };
    Ok((assessment, room && allowed && pass))
}

// Balances against the price and the three benchmarks (´alg:pnfirst:views´).
fn displays(
    a: &mut Account,
    s: &Subject<'_>,
    ledger: &Ledger,
    threshold: &Value,
) -> Result<(Vec<Personal>, Vec<Benchmarks>), Fault> {
    let mut balances = rows::<Personal>(a, ledger.authors.len())?;
    let mut benchmarks = rows::<Benchmarks>(a, ledger.authors.len())?;
    let price = current(a, s, &s.quantities.per_act, &s.price)?;
    for (author, (i, _)) in ledger.authors.iter().zip(s.maps.funding.rows()) {
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let actor = &author.actor;
        let columns = &author.columns;
        let (_, comparison) = minimum(a, loc, actor, &columns.balance, &price)?;
        balances.push(Personal {
            actor: a.keep(actor)?,
            comparison,
        });
        let h = producer::read(loc, &columns.count.number, a)?;
        let debit = producer::read(loc, &columns.debit.number, a)?;
        let level = |a: &mut Account, limit: &Value, column| {
            let x = producer::read(loc, &limit.number, a)?;
            let units = calculate(a, "multiply", column, None, |a| producer::product(loc, &s.u, &h, a))?;
            let addition = calculate(a, "multiply", column, None, |a| producer::product(loc, &units, &x, a))?;
            let amount = calculate(a, "add", column, None, |a| producer::sum(loc, &debit, &addition, a))?;
            current(a, s, &s.quantities.amount, &amount)
        };
        benchmarks.push(Benchmarks {
            actor: a.keep(actor)?,
            payment: a.keep(&columns.debit)?,
            wall: level(a, &s.causes.present.wall, "wall")?,
            door: level(a, threshold, "door")?,
        });
    }
    Ok((balances, benchmarks))
}

fn point(support: &Support) -> &Value {
    let Support::Exact(value) = support else {
        unreachable!("Registration has a single home rate")
    };
    value
}

struct Term<'a> {
    actor: &'a Key,
    product: producer::Number,
}

fn term_order(a: &mut Account, left: &Term<'_>, right: &Term<'_>, loc: Place) -> Result<Ordering, Fault> {
    match producer::order(loc, &left.product, &right.product, a)? {
        Ordering::Equal => ordering::compare(a, (left.actor, None), (right.actor, None)),
        order => Ok(order),
    }
}

// Exact comparisons can stop the call. Keep a max heap so each comparison can return its own fault. Inserting each
// term into an ordered list would be shorter, but moves a number of rows that grows with the square and is not paid.
fn sift(a: &mut Account, terms: &mut [Term<'_>], mut root: usize, loc: Place) -> Result<(), Fault> {
    while root < terms.len() / 2 {
        a.visit()?;
        let mut child = 2 * root + 1;
        if child + 1 < terms.len() && term_order(a, &terms[child], &terms[child + 1], loc)? == Ordering::Less {
            child += 1;
        }
        if term_order(a, &terms[root], &terms[child], loc)? != Ordering::Less {
            break;
        }
        terms.swap(root, child);
        root = child;
    }
    Ok(())
}

// Weight first, then add by product and break ties by Actor key (´alg:pninside:stamp-size´).
fn stamp_sum(a: &mut Account, terms: &mut [Term<'_>], loc: Place) -> Result<producer::Number, Fault> {
    let mut longest = 0;
    for term in terms.iter() {
        a.visit()?;
        longest = longest.max(term.product.text().len());
    }
    a.order(terms.len(), longest)?;
    for root in (0..terms.len() / 2).rev() {
        sift(a, terms, root, loc)?;
    }
    for end in (1..terms.len()).rev() {
        terms.swap(0, end);
        sift(a, &mut terms[..end], 0, loc)?;
    }
    let mut sum = literal(a, loc, "0")?;
    for term in terms {
        a.visit()?;
        sum = calculate(a, "add", "stamp-sum", Some(term.actor), |a| {
            producer::sum(loc, &sum, &term.product, a)
        })?;
    }
    Ok(sum)
}

// Everything that needs the standing: certificate, stamps, safety, mean and door (´alg:pnfirst:gates´).
fn gates(
    a: &mut Account,
    s: &Subject<'_>,
    solution: Solution,
    threshold: &Value,
    count: &producer::Number,
    ledger: &Ledger,
) -> Result<(Admission, bool), Fault> {
    let loc = place(Input, CURRENT);
    let frame = &s.causes.frame;
    let now = &frame.current;
    let mut stamps = rows::<Stamp>(a, s.maps.acts.rows().len())?;
    let mut thresholds = rows::<Thresholds>(a, ledger.authors.len())?;
    let mut safety = rows::<Personal>(a, ledger.authors.len())?;
    let mut passes = true;
    let ordered = sorted(a, &solution.standing, |r| (&r.actor, None))?;
    let mut terms = rows::<Term<'_>>(a, ledger.authors.len())?;
    let one = literal(a, loc, "1")?;
    let unit = current(a, s, &Quantity::Ratio, &one)?;
    let certificate = if s.maps.acts.rows().is_empty() {
        Comparison::Empty("no acts")
    } else {
        let left = zero(a, &Quantity::Ratio, now, now)?;
        evidence(a, &left, &unit, Verdict::Pass)?
    };
    for (_, act) in s.maps.acts.rows() {
        a.visit()?;
        let (_, person) = ordered
            .find(a, (&act.author, None))?
            .ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))?;
        stamps.push(Stamp {
            act: a.keep(&act.identity)?,
            author: a.keep(&act.author)?,
            reduced: a.keep(&person.reduced)?,
        });
    }
    for (person, (i, _)) in solution.standing.iter().zip(s.maps.funding.rows()) {
        a.visit()?;
        let actor = &person.actor;
        let rate = point(&person.reduced);
        let field = at(place(Input, FUNDS), *i);
        let (safe, wall) = minimum(a, field, actor, rate, &s.causes.present.wall)?;
        passes &= safe;
        let (_, door) = minimum(a, field, actor, rate, threshold)?;
        safety.push(Personal {
            actor: a.keep(actor)?,
            comparison: a.keep(&wall)?,
        });
        thresholds.push(Thresholds {
            actor: a.keep(actor)?,
            wall,
            door,
        });
    }
    // Every author table is built in funding key order. Stamps instead follow acts.
    for (author, person) in ledger.authors.iter().zip(&solution.standing) {
        a.visit()?;
        let actor = &author.actor;
        let n = producer::read(loc, &author.columns.added.number, a)?;
        let rate = producer::read(loc, &point(&person.reduced).number, a)?;
        let product = calculate(a, "multiply", "stamp-sum", Some(actor), |a| {
            producer::product(loc, &rate, &n, a)
        })?;
        terms.push(Term { actor, product });
    }
    let sum = stamp_sum(a, &mut terms, loc)?;
    let limit = producer::read(loc, &threshold.number, a)?;
    let product = calculate(a, "multiply", "headroom", None, |a| producer::product(loc, count, &limit, a))?;
    let free = calculate(a, "subtract", "headroom", None, |a| {
        producer::difference(loc, &sum, &product, a)
    })?;
    let (mean, door) = if stamps.is_empty() {
        (None, Comparison::Empty("no acts"))
    } else {
        let average = calculate(a, "divide", "mean", None, |a| producer::quotient(loc, &sum, count, a))?;
        let enough = producer::order(loc, &average, &limit, a)? != Ordering::Less;
        passes &= enough;
        let value = current(a, s, &Quantity::Ratio, &average)?;
        let verdict = if enough { Verdict::Pass } else { Verdict::Fail };
        let test = tell(a, None, &value, Relation::GreaterEqual, threshold, verdict)?;
        (Some(value), test)
    };
    Ok((
        Admission {
            solution,
            certificate,
            stamps,
            stamp_sum: current(a, s, &Quantity::Ratio, &sum)?,
            mean,
            headroom: current(a, s, &Quantity::Ratio, &free)?,
            safety,
            door,
            thresholds,
        },
        passes,
    ))
}

fn produced(account: &mut Account, subject: Subject<'_>) -> Result<Evaluation, Fault> {
    account.phase(Phase::Production);
    let (assessment, gates_pass) = assess(account, &subject)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected(Box::new(assessment)));
    }
    let causes = subject.causes;
    let schedule = schedule(account, subject)?;
    deliver(account, causes, assessment, schedule)
}

// Only after passing gates (´alg:pnfirst:hold´).
fn schedule(account: &mut Account, subject: Subject<'_>) -> Result<Schedule, Fault> {
    let causes = subject.causes;
    let w = subject.wall;
    let next_u = subject.next_u;
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let ratio = Quantity::Ratio;
    let fixed = literal(account, place(Input, "Controller.floor"), "3/37")?;
    let target_error = producer::difference(place(Input, "Present.w"), &fixed, &w, account)?;
    let deadband = producer::read(place(Input, "Controller.deadband"), &controller.deadband.number, account)?;
    let allowed = producer::product(place(Input, "Present.w"), &w, &deadband, account)?;
    let negative_allowed = producer::negate(place(Input, "Present.w"), &allowed, account)?;
    let above = producer::order(place(Input, "Present.w"), &target_error, &allowed, account)? == Ordering::Greater;
    if above || producer::order(place(Input, "Present.w"), &target_error, &negative_allowed, account)? == Ordering::Less {
        let fault = account.fault(FaultKind::Unsupported, place(Input, "Present.w"), "hold");
        let now = &frame.current;
        let delta = account.value(&ratio, now, now, target_error.into_fraction())?;
        let upper = account.value(&ratio, now, now, allowed.into_fraction())?;
        let lower = account.value(&ratio, now, now, negative_allowed.into_fraction())?;
        account.row::<Comparison>()?;
        account.row::<Comparison>()?;
        let (lo, hi) = if above {
            (Verdict::Pass, Verdict::Fail)
        } else {
            (Verdict::Fail, Verdict::Pass)
        };
        let tests = vec![evidence(account, &lower, &delta, lo)?, evidence(account, &delta, &upper, hi)?];
        return Err(show(account, fault, None, Shown::Compared(tests))?);
    }
    let next_policy = match &controller.next_policy {
        NextPolicy::Carry => {
            let copied = account.keep(&present.policy.number)?;
            account.value(&ratio, &frame.successor, &frame.current, copied)?
        }
        NextPolicy::Announced(value) => account.keep(value)?,
    };
    let next_price = producer::product(place(Input, "Controller.next-u"), &next_u, &w, account)?;
    let next_wall = account.value(&ratio, &frame.successor, &frame.current, w.into_fraction())?;
    let next_floor = literal(account, place(Input, "Controller.floor"), "3/37")?;
    account.row::<Schedule>()?;
    account.text(4)?;
    Ok(Schedule {
        boundary: account.keep(&frame.successor)?,
        numeraire: account.keep(&controller.next_numeraire)?,
        wall: account.keep(&next_wall)?,
        price: account.value(
            &subject.quantities.per_act,
            &frame.successor,
            &frame.successor,
            next_price.into_fraction(),
        )?,
        floor: account.value(&ratio, &frame.successor, &frame.current, next_floor.into_fraction())?,
        policy: next_policy,
        branch: Key {
            tag: Key::DECLARATION,
            bytes: b"hold".to_vec(),
        },
        ideal: account.keep(&next_wall)?,
    })
}

// The finished schedule is tested again, then the record is copied or the barrier named (´alg:pnfirst:finish´).
fn deliver(account: &mut Account, causes: &Causes, assessment: Assessment, schedule: Schedule) -> Result<Evaluation, Fault> {
    let frame = &causes.frame;
    account.phase(Phase::Verification);
    let deliverable = certify_hold(account, causes, &schedule)?;
    if !deliverable {
        account.row::<Tested>()?;
        return Ok(Evaluation::Undelivered(
            Box::new(assessment),
            Barrier {
                predicate: "next policy",
                evidence: evidence(account, &schedule.wall, &schedule.policy, Verdict::Fail)?,
            },
        ));
    }
    account.phase(Phase::Production);
    let AfterSolvency::Judged(answer) = &assessment.after else {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "identity"));
    };
    account.row::<Record>()?;
    let record = Record {
        form: account.keep(&frame.form)?,
        math: account.keep(&frame.math)?,
        causes: account.keep(causes)?,
        attempts: account.keep(&answer.solution.attempts)?,
        image: Image::Unique,
        aids: Aids(None),
    };
    Ok(Evaluation::Delivered(
        Box::new(assessment),
        Box::new(schedule),
        Box::new(record),
    ))
}

#[cfg(test)]
mod tests;
