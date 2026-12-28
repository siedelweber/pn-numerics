//! The empty-epoch producer, in the order of (´tab:pnfirst:priority´).

use std::cmp::Ordering;

use super::values::Projection::{Causes as Input, Epoch};

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::producer,
    leaves::{self, Field, Leaf, at, place},
    ordering::{Index, sorted},
    values::{
        Admission, AfterSolvency, Aids, Assessment, Attempt, Barrier, Causes, Columns, Comparison, Evaluation, Fault, FaultKind,
        Fraction, Frame, Granularity, Image, Key, Ledger, Mass, Metric, Named, NextPolicy, Operation, Place, PriceForm, Profile,
        Quantity, RangeSupport, Record, Relation, Rule, Schedule, Solution, Support, Tested, Value, Verdict,
    },
};

pub(super) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = prepare(&mut account, causes).and_then(|subject| produced(&mut account, subject));
    account.reply(result.unwrap_or_else(|fault| Evaluation::Stopped(fault, Vec::new())))
}

fn prepare<'a>(account: &mut Account, causes: &'a Causes) -> Result<Subject<'a>, Fault> {
    account.open()?;
    account.import(causes)?;
    account.subject(&causes.frame.interpretation, &causes.standing.identity, &causes.frame.current)?;
    for (field, key, edition) in [
        ("Frame.math", &causes.frame.math, b"FirstMath".as_slice()),
        ("Frame.form", &causes.frame.form, b"FirstRecord".as_slice()),
    ] {
        let known = account.equal(&[key.tag], &[Key::DECLARATION])? && account.equal(&key.bytes, edition)?;
        admit(account, known, place(Input, field), "edition")?;
    }

    let quantities = Quantities {
        amount: Quantity::Amount(account.keep(&causes.frame.unit)?),
        per_act: Quantity::AmountPerAct(account.keep(&causes.frame.unit)?),
    };
    let maps = kinds_and_duplicates(account, causes, &quantities)?;
    let families = declarations(account, causes, maps.families.rows())?;

    subject_and_spelling(account, causes, &quantities)?;
    coverage(account, &causes.standing, families, &maps)?;
    let subject = bounds_and_identities(account, causes, maps, quantities)?;
    settings(account, &subject)?;
    Ok(subject)
}

fn literal(account: &mut Account, location: Place, text: &'static str) -> Result<producer::Number, Fault> {
    account.text(text.len())?;
    producer::read(location, &Fraction(text.into()), account)
}

fn key_kind(account: &mut Account, key: &Key, tag: u8, location: Place) -> Result<(), Fault> {
    if account.equal(&[key.tag], &[tag])? {
        return Ok(());
    }
    let kind = if key.tag > Key::EVIDENCE {
        FaultKind::Unsupported
    } else {
        FaultKind::InvalidRequest
    };
    Err(account.fault(kind, location, "kind"))
}

// An unknown kind and a supplied number that is too large wait until their pass ends, so that they hide no proved
// defect (´rule:pnfirst:competing´). Their reasons tell them (´tab:pnfirst:reasons´). Every other refusal stops at once.
fn wait(waiting: &mut Option<Fault>, result: Result<(), Fault>) -> Result<(), Fault> {
    match result {
        Err(fault) if fault.kind == FaultKind::Unsupported && matches!(fault.predicate, "kind" | "size") => {
            waiting.get_or_insert(fault);
            Ok(())
        }
        other => other,
    }
}

// The first refusal that waited, with its own cause and all that is spent by now.
fn release(account: &Account, waiting: Option<Fault>) -> Result<(), Fault> {
    match waiting {
        Some(first) => Err(account.at_stop(first)),
        None => Ok(()),
    }
}

fn name(account: &mut Account, key: &Key, expected: &[u8], location: Place) -> Result<(), Fault> {
    let known = account.equal(&key.bytes, expected)?;
    admit(account, known, location, "name")
}

fn related(account: &mut Account, actual: &Relation, expected: &Relation, location: Place) -> Result<(), Fault> {
    let supported = account.same(actual, expected)?;
    admit(account, supported, location, "relation")
}

fn require(account: &Account, holds: bool, location: Place, reason: &'static str) -> Result<(), Fault> {
    if holds {
        Ok(())
    } else {
        Err(account.fault(FaultKind::InvalidRequest, location, reason))
    }
}

fn admit(account: &Account, supported: bool, location: Place, reason: &'static str) -> Result<(), Fault> {
    if supported {
        Ok(())
    } else {
        Err(account.fault(FaultKind::Unsupported, location, reason))
    }
}

enum Expect<'a> {
    /// Remove this alternative when admitting acts to expose every unfinished arm.
    Later,
    Key(&'a Key, u8),
    Magnitude(&'a Value, &'a Quantity, &'a Key, Option<&'static str>),
    // Read elsewhere: editions in `prepare`, relations and granularity in `declarations`, metrics in `expect` itself.
    // A price to recover and a carried policy supply no value.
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
        F::Override(_)
        | F::AnchorActor(_)
        | F::AnchorProfile(_)
        | F::AnchorRegistration(_)
        | F::PriorAmount(_)
        | F::CompletedActor(_)
        | F::CompletedAmount(_)
        | F::Persistent(_)
        | F::New(_)
        | F::Prior(_)
        | F::ActIdentity(_)
        | F::ActAuthor(_)
        | F::ActFamily(_)
        | F::ActSource(_)
        | F::ActTarget(_)
        | F::ActCompletion(_)
        | F::LegRole(_)
        | F::LegEndpoint(_)
        | F::LegPosition(_)
        | F::MandatoryName(_)
        | F::MandatoryValue(_)
        | F::ContextualName(_)
        | F::ContextualValue(_)
        | F::ActReference(_)
        | F::ProfileReference(_) => Expect::Later,

        F::Current(k)
        | F::Successor(k)
        | F::Boundary(k)
        | F::NextBoundary(k)
        | F::RepresentationBoundary(k)
        | F::NextRepresentationBoundary(k) => Expect::Key(k, Key::BOUNDARY),
        F::Interpretation(k)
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
        F::Price(PriceForm::RecoverFromProduct)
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
        F::Floor(v) | F::Wall(v) | F::Policy(v) => Magnitude(v, &Quantity::Ratio, now, None),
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
        let (_, left) = pair[0];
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
            return Err(account.fault(FaultKind::InvalidRequest, location, "duplicate"));
        }
    }
    Ok(index)
}

fn profile_names(account: &mut Account, profile: &Profile, opinion_listed: bool) -> Result<Option<(Place, &'static str)>, Fault> {
    for (index, parameter) in profile.parameters.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "Profile.parameters"), index);
        name(account, &parameter.name, b"e", location)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        if !account.equal(&mass.family.bytes, b"Registration")? && !account.equal(&mass.family.bytes, b"Opinion")? {
            let location = at(place(Input, "Profile.masses"), index);
            return Err(account.fault(FaultKind::Unsupported, location, "name"));
        }
    }
    let mut polarity = false;
    let mut reaction = false;
    let mut extra_coordinate = None;
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        account.visit()?;
        let location = at(place(Input, "Profile.clips.coordinates"), index);
        if account.equal(&coordinate.family.bytes, b"Registration")? {
            extra_coordinate.get_or_insert(location);
            continue;
        }
        name(account, &coordinate.family, b"Opinion", location)?;
        if account.equal(&coordinate.name.bytes, b"polarity")? {
            polarity = true;
        } else if account.equal(&coordinate.name.bytes, b"reaction")? {
            reaction = true;
        } else {
            extra_coordinate.get_or_insert(location);
        }
    }
    Ok(if let Some(location) = extra_coordinate {
        Some((location, "extra"))
    } else if opinion_listed && !polarity {
        Some((place(Input, "Profile.clips[Opinion].coordinates[polarity]"), "missing"))
    } else if opinion_listed && !reaction {
        Some((place(Input, "Profile.clips[Opinion].coordinates[reaction]"), "missing"))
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
            return Err(account.fault(FaultKind::Unsupported, location, "name"));
        }
    }
    Ok(table
        .iter()
        .zip(found)
        .find_map(|((_, _, field), present)| (!present).then_some(*field)))
}

fn kinds_and_duplicates<'a>(account: &mut Account, causes: &'a Causes, quantities: &Quantities) -> Result<Maps<'a>, Fault> {
    let mut unknown = None;
    leaves::walk(account, causes, |account, leaf| match expect(&leaf, causes, quantities) {
        Expect::Key(key, tag) => wait(&mut unknown, key_kind(account, key, tag, leaf.place)),
        Expect::Magnitude(value, ..) => shape_value(account, leaf.place, value, &mut unknown),
        Expect::Later => admit(account, false, leaf.place, "form"),
        Expect::Elsewhere => Ok(()),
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
    release(account, unknown)?;
    Ok(Maps {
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
        return Err(account.fault(FaultKind::Unsupported, place(Input, "Frame.granularity"), "form"));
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
            return Err(account.fault(FaultKind::Unsupported, location, "name"));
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
    if let Some((location, reason)) = coordinate_gap {
        return Err(account.fault(FaultKind::InvalidRequest, location, reason));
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
    let used = account.same(&value.boundary, date)?;
    require(account, used, location, "use")?;
    let dated = account.same(&value.vintage, date)?;
    require(account, dated, location, "vintage")?;
    if matches!(quantity, Quantity::Count) {
        producer::natural(location, value, account)?;
    }
    producer::read(location, &value.number, account).map(drop)
}

fn shape_value(account: &mut Account, location: Place, value: &Value, unknown: &mut Option<Fault>) -> Result<(), Fault> {
    wait(unknown, key_kind(account, &value.boundary, Key::BOUNDARY, location))?;
    wait(unknown, key_kind(account, &value.vintage, Key::BOUNDARY, location))?;
    if let Quantity::Amount(unit) | Quantity::AmountPerAct(unit) = &value.quantity {
        wait(unknown, key_kind(account, unit, Key::DECLARATION, location))?;
    }
    Ok(())
}

fn subject_and_spelling(account: &mut Account, causes: &Causes, quantities: &Quantities) -> Result<(), Fault> {
    let mut oversized = None;
    leaves::walk(account, causes, |account, leaf| {
        if let Expect::Magnitude(value, quantity, date, _) = expect(&leaf, causes, quantities) {
            wait(&mut oversized, check_value(account, leaf.place, value, quantity, date))?;
        }
        Ok(())
    })?;
    release(account, oversized)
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
            admit(account, supported, leaf.place, "setting")?;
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
    wall: producer::Number,
    next_u: producer::Number,
}

fn coverage(account: &mut Account, profile: &Profile, families: [bool; 2], maps: &Maps<'_>) -> Result<(), Fault> {
    for (present, field) in [
        (families[0], "Profile.clips[Opinion]"),
        (families[1], "Profile.clips[Registration]"),
        (!profile.parameters.is_empty(), "Profile.parameters[e]"),
    ] {
        require(account, present, place(Input, field), "missing")?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        let found = maps.weights.find(account, (&mass.domain, None))?.is_some();
        require(account, found, at(place(Input, "Profile.masses"), index), "missing")?;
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
        require(account, found, at(place(Input, "Profile.weights"), index), "extra")?;
    }
    Ok(())
}

fn supporting_domains(account: &mut Account, masses: &Index<'_, Mass>) -> Result<(), Fault> {
    for (family, field) in [
        (b"Registration".as_slice(), "Profile.masses[Registration]"),
        (b"Opinion".as_slice(), "Profile.masses[Opinion]"),
    ] {
        let mut count = 0_u64;
        for (_, mass) in masses.rows() {
            account.visit()?;
            if account.equal(&mass.family.bytes, family)? {
                count += 1;
            }
        }
        admit(account, count == 1, place(Input, field), "setting")?;
    }
    Ok(())
}

fn list_lengths(account: &mut Account, profile: &Profile) -> Result<(), Fault> {
    for (field, actual, expected) in [
        ("Profile.depth-masses", profile.depth_masses.len(), 1),
        ("Profile.shape", profile.hop_shape.len(), 1),
        ("Profile.rungs", profile.rungs.len(), 2),
    ] {
        admit(account, actual == expected, place(Input, field), "setting")?;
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
        let matches = account.same(actual, expected)?;
        require(account, matches, place(Input, field), reason)?;
    }
    for (field, limit) in [
        ("Present.representation.limit", &here.limit),
        ("Controller.next-representation.limit", &next.limit),
    ] {
        let zero = account.equal(limit.number.0.as_bytes(), b"0")?;
        require(account, zero, place(Input, field), "zero limit")?;
    }
    let repeated = account.same(&frame.current, &frame.successor)?;
    require(account, !repeated, place(Input, "Frame.successor"), "successor")?;

    let u = producer::read(place(Input, "Present.u"), &present.numeraire.number, account)?;
    let w = producer::read(place(Input, "Present.w"), &present.wall.number, account)?;
    let next_u = producer::read(place(Input, "Controller.next-u"), &controller.next_numeraire.number, account)?;
    let zero = literal(account, place(Input, "Present.u"), "0")?;
    let order = producer::order(place(Input, "Present.u"), &u, &zero, account)?;
    require(account, order == Ordering::Greater, place(Input, "Present.u"), "positive")?;
    let order = producer::order(place(Input, "Controller.next-u"), &next_u, &zero, account)?;
    require(
        account,
        order == Ordering::Greater,
        place(Input, "Controller.next-u"),
        "positive",
    )?;
    let floor = producer::read(place(Input, "Controller.floor"), &controller.floor.number, account)?;
    let fixed = literal(account, place(Input, "Controller.floor"), "3/37")?;
    let order = producer::order(place(Input, "Controller.floor"), &floor, &fixed, account)?;
    require(account, order == Ordering::Equal, place(Input, "Controller.floor"), "floor")?;
    let order = producer::order(place(Input, "Present.w"), &floor, &w, account)?;
    require(account, order != Ordering::Greater, place(Input, "Present.w"), "below floor")?;
    let expected = producer::product(place(Input, "Present.price"), &u, &w, account)?;

    if let PriceForm::Supplied(value) = &present.price {
        let price = producer::read(place(Input, "Present.price"), &value.number, account)?;
        let order = producer::order(place(Input, "Present.price"), &price, &expected, account)?;
        require(account, order == Ordering::Equal, place(Input, "Present.price"), "price")?;
    }
    Ok(Subject {
        causes,
        maps,
        quantities,
        wall: w,
        next_u,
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
    let left = account.copy(left)?;
    let right = account.copy(right)?;
    Ok(Comparison::Tested(Tested {
        subject: None,
        left: Support::Exact(Box::new(left)),
        relation: Relation::LessEqual,
        right: Support::Exact(Box::new(right)),
        verdict,
    }))
}

fn certify_hold(account: &mut Account, causes: &Causes, schedule: &Schedule) -> Result<bool, Fault> {
    let frame = &causes.frame;
    if !account.same(&schedule.boundary, &frame.successor)?
        || !account.same(&schedule.wall.number, &causes.present.wall.number)?
    {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule"), "hold"));
    }
    let wall = producer::read(place(Epoch, "Epoch.schedule.wall"), &schedule.wall.number, account)?;
    let floor = producer::read(place(Epoch, "Epoch.schedule.floor"), &schedule.floor.number, account)?;
    if producer::order(place(Epoch, "Epoch.schedule.floor"), &floor, &wall, account)? == Ordering::Greater {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.floor"), "floor"));
    }
    let numeraire = producer::read(place(Epoch, "Epoch.schedule.u"), &schedule.numeraire.number, account)?;
    let price = producer::read(place(Epoch, "Epoch.schedule.price"), &schedule.price.number, account)?;
    let expected = producer::product(place(Epoch, "Epoch.schedule.price"), &numeraire, &wall, account)?;
    if producer::order(place(Epoch, "Epoch.schedule.price"), &price, &expected, account)? != Ordering::Equal {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.price"), "identity"));
    }
    // A hold changes nothing, so the step is zero and neither cap can refuse it yet.
    let zero = literal(account, place(Epoch, "Epoch.schedule.wall"), "0")?;
    let absolute = producer::read(
        place(Input, "Controller.absolute-cap"),
        &causes.controller.absolute_cap.number,
        account,
    )?;
    let relative = producer::read(
        place(Input, "Controller.relative-cap"),
        &causes.controller.relative_cap.number,
        account,
    )?;
    let relative_limit = producer::product(place(Input, "Controller.relative-cap"), &relative, &wall, account)?;
    if producer::order(place(Input, "Controller.absolute-cap"), &zero, &absolute, account)? == Ordering::Greater
        || producer::order(place(Input, "Controller.relative-cap"), &zero, &relative_limit, account)? == Ordering::Greater
    {
        return Err(account.fault(FaultKind::BackendFailure, place(Epoch, "Epoch.schedule.wall"), "cap"));
    }
    let policy = producer::read(place(Epoch, "Epoch.schedule.policy"), &schedule.policy.number, account)?;
    Ok(producer::order(place(Epoch, "Epoch.schedule.policy"), &wall, &policy, account)? != Ordering::Greater)
}

fn ledger(account: &mut Account, frame: &Frame, amount: &Quantity) -> Result<Ledger, Fault> {
    Ok(Ledger {
        acts: Vec::new(),
        authors: Vec::new(),
        total: Columns {
            prior_gross: zero(account, amount, &frame.current, &frame.current)?,
            prior_debit: zero(account, amount, &frame.current, &frame.current)?,
            prior_count: zero(account, &Quantity::Count, &frame.current, &frame.current)?,
            residual: zero(account, amount, &frame.current, &frame.current)?,
            increment: zero(account, amount, &frame.current, &frame.current)?,
            added: zero(account, &Quantity::Count, &frame.current, &frame.current)?,
            charge: zero(account, amount, &frame.current, &frame.current)?,
            gross: zero(account, amount, &frame.current, &frame.current)?,
            debit: zero(account, amount, &frame.current, &frame.current)?,
            balance: zero(account, amount, &frame.current, &frame.current)?,
            count: zero(account, &Quantity::Count, &frame.current, &frame.current)?,
        },
    })
}

fn solve(account: &mut Account, frame: &Frame) -> Result<(Solution, Attempt), Fault> {
    // With no authors there is no rate, cell or map to solve; W and mC are exactly zero.
    account.row::<RangeSupport>()?;
    let bound = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: account.keep(&frame.current)?,
        vintage: account.keep(&frame.current)?,
        lower: literal(account, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
        upper: literal(account, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
    };
    let one = literal(account, place(Epoch, "Epoch.rung"), "1")?;
    account.row::<Attempt>()?;
    let attempt_bound = account.copy(&bound)?;
    let attempt = Attempt {
        rung: account.value(&Quantity::Ratio, &frame.current, &frame.current, one.into_fraction())?,
        mc: Support::Range(Box::new(attempt_bound)),
    };
    let solution = Solution {
        cells: Vec::new(),
        sources: Vec::new(),
        hulls: Vec::new(),
        standing: Vec::new(),
        width: Support::Range(Box::new(bound)),
        attempts: vec![account.copy(&attempt)?],
        rung: account.keep(&attempt.rung)?,
        image: Image::Unique,
    };
    Ok((solution, attempt))
}

fn empty_assessment(account: &mut Account, subject: &Subject<'_>) -> Result<(Assessment, Attempt, bool), Fault> {
    let frame = &subject.causes.frame;
    let present = &subject.causes.present;
    let ratio = Quantity::Ratio;
    account.row::<Assessment>()?;
    let ledger = ledger(account, frame, &subject.quantities.amount)?;
    let (solution, attempt) = solve(account, frame)?;
    let zero_count = zero(account, &Quantity::Count, &frame.current, &frame.current)?;
    let zero_number = producer::read(place(Input, "Present.K"), &zero_count.number, account)?;
    let capacity_number = producer::read(place(Input, "Present.K"), &present.capacity.number, account)?;
    let (capacity_passes, capacity) = at_most(
        account,
        place(Input, "Present.K"),
        (&zero_count, &zero_number),
        (&present.capacity, &capacity_number),
    )?;
    let policy = producer::read(place(Input, "Present.d"), &present.policy.number, account)?;
    let (policy_passes, policy_comparison) = at_most(
        account,
        place(Input, "Present.d"),
        (&present.wall, &subject.wall),
        (&present.policy, &policy),
    )?;
    let certificate = Comparison::Empty("no acts");
    let door = Comparison::Empty("no acts");
    let slack_number = producer::difference(place(Input, "Present.K"), &capacity_number, &zero_number, account)?.into_fraction();
    account.row::<Admission>()?;
    let admission = Admission {
        stamps: Vec::new(),
        safety: Vec::new(),
        solution,
        certificate,
        stamp_sum: zero(account, &ratio, &frame.current, &frame.current)?,
        mean: None,
        headroom: zero(account, &ratio, &frame.current, &frame.current)?,
        door,
        thresholds: Vec::new(),
    };
    let assessment = Assessment {
        benchmarks: Vec::new(),
        ledger,
        capacity,
        slack: account.value(&Quantity::Count, &frame.current, &frame.current, slack_number)?,
        policy: policy_comparison,
        solvency: Vec::new(),
        balances: Vec::new(),
        after: AfterSolvency::Judged(Box::new(admission)),
    };
    Ok((assessment, attempt, capacity_passes && policy_passes))
}

fn produced(account: &mut Account, subject: Subject<'_>) -> Result<Evaluation, Fault> {
    account.phase(Phase::Production);
    let (assessment, attempt, gates_pass) = empty_assessment(account, &subject)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected(Box::new(assessment)));
    }
    let causes = subject.causes;
    let schedule = schedule(account, subject)?;
    deliver(account, causes, assessment, schedule, &attempt)
}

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
    if producer::order(place(Input, "Controller.deadband"), &target_error, &allowed, account)? == Ordering::Greater
        || producer::order(place(Input, "Controller.deadband"), &target_error, &negative_allowed, account)? == Ordering::Less
    {
        return Err(account.fault(FaultKind::Unsupported, place(Input, "Present.w"), "hold"));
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

fn deliver(
    account: &mut Account,
    causes: &Causes,
    assessment: Assessment,
    schedule: Schedule,
    attempt: &Attempt,
) -> Result<Evaluation, Fault> {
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
    account.row::<Record>()?;
    let record = Record {
        form: account.keep(&frame.form)?,
        math: account.keep(&frame.math)?,
        causes: account.keep(causes)?,
        attempts: vec![account.copy(attempt)?],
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
