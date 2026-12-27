//! The empty-epoch producer, in the order of (´tab:pnfirst:priority´).

use std::cmp::Ordering;

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::producer,
    values::{
        Aids, Assessment, Attempt, Barrier, Causes, Comparison, Evaluation, Fault, FaultKind, Fraction, Frame, Granularity,
        Image, Key, Ledger, Metric, NextPolicy, Operation, Place, PriceForm, Profile, Projection, Quantity, RangeSupport, Record,
        Relation, Rule, Schedule, Solution, Support, Tested, Value, Verdict,
    },
};

fn place(field: &'static str) -> Place {
    Place {
        projection: Projection::Causes,
        field,
        row: None,
    }
}

fn derived(field: &'static str) -> Place {
    Place {
        projection: Projection::Epoch,
        field,
        row: None,
    }
}

fn listed(account: &Account, field: &'static str, index: usize) -> Result<Place, Fault> {
    let row = u32::try_from(index).map_err(|_| refuse(account, FaultKind::Unsupported, field, "size"))?;
    Ok(Place {
        projection: Projection::Causes,
        field,
        row: Some(row),
    })
}

fn row_at(field: &'static str, index: usize) -> Place {
    Place {
        projection: Projection::Causes,
        field,
        row: u32::try_from(index).ok(),
    }
}

fn refuse(account: &Account, kind: FaultKind, field: &'static str, reason: &'static str) -> Fault {
    account.fault(kind, place(field), reason)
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

fn name(account: &mut Account, key: &Key, expected: &[u8], location: Place) -> Result<(), Fault> {
    if account.equal(&key.bytes, expected)? {
        return Ok(());
    }
    Err(account.fault(FaultKind::Unsupported, location, "name"))
}

fn related(account: &mut Account, actual: &Relation, expected: &Relation, location: Place) -> Result<(), Fault> {
    if account.same(actual, expected)? {
        return Ok(());
    }
    Err(account.fault(FaultKind::Unsupported, location, "relation"))
}

fn association(
    account: &mut Account,
    actual: &Key,
    expected: &Key,
    field: &'static str,
    reason: &'static str,
) -> Result<(), Fault> {
    if account.same(actual, expected)? {
        return Ok(());
    }
    Err(refuse(account, FaultKind::InvalidRequest, field, reason))
}

fn unique<T>(
    account: &mut Account,
    rows: &[T],
    tags: [u8; 2],
    pair: bool,
    field: &'static str,
    keys: impl Fn(&T) -> [&Key; 2],
) -> Result<Vec<usize>, Fault> {
    account.row::<Vec<usize>>()?;
    for (index, row) in rows.iter().enumerate() {
        account.visit()?;
        let location = listed(account, field, index)?;
        let [first, second] = keys(row);
        key_kind(account, first, tags[0], location)?;
        if pair {
            key_kind(account, second, tags[1], location)?;
        }
        account.row::<usize>()?;
    }
    let mut indices: Vec<_> = (0..rows.len()).collect();
    let longest = rows
        .iter()
        .map(|row| {
            let [first, second] = keys(row);
            if pair {
                first.bytes.len().saturating_add(second.bytes.len())
            } else {
                first.bytes.len()
            }
        })
        .max()
        .unwrap_or(0);
    account.order(rows.len(), longest)?;
    indices.sort_unstable_by(|a, b| {
        let [left, left_next] = keys(&rows[*a]);
        let [right, right_next] = keys(&rows[*b]);
        if pair {
            (left, left_next).cmp(&(right, right_next))
        } else {
            left.cmp(right)
        }
    });
    for neighbours in indices.windows(2) {
        account.visit()?;
        let [left, left_next] = keys(&rows[neighbours[0]]);
        let [right, right_next] = keys(&rows[neighbours[1]]);
        if account.same(left, right)? && (!pair || account.same(left_next, right_next)?) {
            let location = listed(account, field, neighbours[0].max(neighbours[1]))?;
            return Err(account.fault(FaultKind::InvalidRequest, location, "duplicate"));
        }
    }
    Ok(indices)
}

fn profile_names(account: &mut Account, profile: &Profile, opinion_listed: bool) -> Result<Option<(Place, &'static str)>, Fault> {
    for (index, parameter) in profile.parameters.iter().enumerate() {
        account.visit()?;
        let location = listed(account, "Profile.parameters", index)?;
        name(account, &parameter.name, b"e", location)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        if !account.equal(&mass.family.bytes, b"Registration")? && !account.equal(&mass.family.bytes, b"Opinion")? {
            let location = listed(account, "Profile.masses", index)?;
            return Err(account.fault(FaultKind::Unsupported, location, "name"));
        }
    }
    let mut polarity = false;
    let mut reaction = false;
    let mut extra_coordinate = None;
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        account.visit()?;
        let location = listed(account, "Profile.clips.coordinates", index)?;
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
        Some((place("Profile.clips[Opinion].coordinates[polarity]"), "missing"))
    } else if opinion_listed && !reaction {
        Some((place("Profile.clips[Opinion].coordinates[reaction]"), "missing"))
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
        let location = listed(account, field, row)?;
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

fn shape(account: &mut Account, causes: &Causes) -> Result<Vec<usize>, Fault> {
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let profile = &causes.standing;
    for (field, key) in [
        ("Frame.current", &frame.current),
        ("Frame.successor", &frame.successor),
        ("Present.boundary", &present.boundary),
        ("Controller.next-boundary", &controller.next_boundary),
        ("Present.representation.boundary", &present.representation.boundary),
        (
            "Controller.next-representation.boundary",
            &controller.next_representation.boundary,
        ),
    ] {
        key_kind(account, key, Key::BOUNDARY, place(field))?;
    }
    for (field, key) in [
        ("Frame.interpretation", &frame.interpretation),
        ("Frame.unit", &frame.unit),
        ("Profile.name", &profile.identity),
        ("Controller.law", &controller.law),
        ("Profile.activation", &profile.activation),
        ("Profile.gain", &profile.gain),
        ("Profile.lemma", &profile.cap_lemma),
        ("Present.representation.unit", &present.representation.unit),
        ("Controller.next-representation.unit", &controller.next_representation.unit),
    ] {
        key_kind(account, key, Key::DECLARATION, place(field))?;
    }
    let family_order = unique(
        account,
        &profile.families,
        [Key::DECLARATION; 2],
        false,
        "Profile.clips",
        |key| [key, key],
    )?;
    unique(
        account,
        &controller.rules,
        [Key::DECLARATION; 2],
        false,
        "Controller.rules",
        |row| [&row.name, &row.name],
    )?;
    unique(
        account,
        &profile.thresholds,
        [Key::DECLARATION; 2],
        false,
        "Profile.thresholds",
        |row| [&row.name, &row.name],
    )?;
    unique(
        account,
        &profile.parameters,
        [Key::DECLARATION; 2],
        false,
        "Profile.parameters",
        |row| [&row.name, &row.name],
    )?;
    unique(account, &profile.weights, [Key::DOMAIN; 2], false, "Profile.weights", |row| {
        [&row.name, &row.name]
    })?;
    unique(
        account,
        &profile.masses,
        [Key::DECLARATION, Key::DOMAIN],
        true,
        "Profile.masses",
        |row| [&row.family, &row.domain],
    )?;
    unique(
        account,
        &profile.coordinates,
        [Key::DECLARATION; 2],
        true,
        "Profile.clips.coordinates",
        |row| [&row.family, &row.name],
    )?;
    let per_act = Quantity::AmountPerAct(account.keep(&frame.unit)?);
    each_value(causes, &per_act, |location, value, _, _| {
        account.visit()?;
        shape_value(account, location, value)
    })?;
    Ok(family_order)
}

/// A producer sees names independently of Check and before it reads any magnitude.
fn declarations(account: &mut Account, causes: &Causes, family_order: &[usize]) -> Result<[bool; 2], Fault> {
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
    name(account, &controller.law, b"InterimWall", place("Controller.law"))?;
    name(account, &profile.activation, b"ClampedModel", place("Profile.activation"))?;
    name(account, &profile.gain, b"WallGain", place("Profile.gain"))?;
    name(account, &profile.cap_lemma, b"ReferenceCap", place("Profile.lemma"))?;
    if !account.same(&frame.granularity, &Granularity::Rational)? {
        return Err(refuse(account, FaultKind::Unsupported, "Frame.granularity", "form"));
    }
    let mut families = [false; 2];
    for index in family_order {
        account.visit()?;
        let key = &profile.families[*index];
        if account.equal(&key.bytes, b"Opinion")? {
            families[0] = true;
        } else if account.equal(&key.bytes, b"Registration")? {
            families[1] = true;
        } else {
            let location = listed(account, "Profile.clips", *index)?;
            return Err(account.fault(FaultKind::Unsupported, location, "name"));
        }
    }
    let coordinate_gap = profile_names(account, profile, families[0])?;
    related(
        account,
        &causes.present.representation.endpoint,
        &Relation::LessEqual,
        place("Present.representation"),
    )?;
    related(
        account,
        &controller.next_representation.endpoint,
        &Relation::LessEqual,
        place("Controller.next-representation"),
    )?;
    let controller_gap = ruled(account, "Controller.rules", &controller.rules, &RULES)?;
    let threshold_gap = ruled(account, "Profile.thresholds", &profile.thresholds, &THRESHOLDS)?;
    if let Some((location, reason)) = coordinate_gap {
        return Err(account.fault(FaultKind::InvalidRequest, location, reason));
    }
    if let Some(field) = controller_gap {
        return Err(refuse(account, FaultKind::InvalidRequest, field, "missing"));
    }
    if let Some(field) = threshold_gap {
        return Err(refuse(account, FaultKind::InvalidRequest, field, "missing"));
    }
    Ok(families)
}

fn exact_setting(account: &mut Account, value: &Value, text: &str, location: Place) -> Result<(), Fault> {
    // The complete value pass has already checked the spelling and subject.
    if account.equal(value.number.0.as_bytes(), text.as_bytes())? {
        Ok(())
    } else {
        Err(account.fault(FaultKind::Unsupported, location, "setting"))
    }
}

fn exact_setting_list(account: &mut Account, value: &Value, text: &str, field: &'static str, index: usize) -> Result<(), Fault> {
    let location = listed(account, field, index)?;
    exact_setting(account, value, text, location)
}

fn exact_limit(account: &mut Account, value: &Value, field: &'static str) -> Result<(), Fault> {
    if account.equal(value.number.0.as_bytes(), b"0")? {
        Ok(())
    } else {
        Err(refuse(account, FaultKind::InvalidRequest, field, "zero limit"))
    }
}

fn check_value(
    account: &mut Account,
    location: Place,
    value: &Value,
    quantity: &Quantity,
    date: &Key,
) -> Result<producer::Number, Fault> {
    if !account.same(&value.quantity, quantity)? {
        let reason = match (&value.quantity, quantity) {
            (Quantity::Amount(_), Quantity::Amount(_)) | (Quantity::AmountPerAct(_), Quantity::AmountPerAct(_)) => "unit",
            _ => "quantity",
        };
        return Err(account.fault(FaultKind::InvalidRequest, location, reason));
    }
    if !account.same(&value.boundary, date)? {
        return Err(account.fault(FaultKind::InvalidRequest, location, "use"));
    }
    if !account.same(&value.vintage, date)? {
        return Err(account.fault(FaultKind::InvalidRequest, location, "vintage"));
    }
    if matches!(quantity, Quantity::Count) {
        producer::natural(location, value, account)?;
    }
    producer::read(location, &value.number, account)
}

fn shape_value(account: &mut Account, location: Place, value: &Value) -> Result<(), Fault> {
    key_kind(account, &value.boundary, Key::BOUNDARY, location)?;
    key_kind(account, &value.vintage, Key::BOUNDARY, location)?;
    if let Quantity::Amount(unit) | Quantity::AmountPerAct(unit) = &value.quantity {
        key_kind(account, unit, Key::DECLARATION, location)?;
    }
    Ok(())
}

// One traversal supplies the kind pass and the later value pass with the same fields.
fn each_value(
    causes: &Causes,
    per_act: &Quantity,
    mut visit: impl FnMut(Place, &Value, &Quantity, &Key) -> Result<(), Fault>,
) -> Result<(), Fault> {
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let now = &frame.current;
    let next = &frame.successor;
    let ratio = Quantity::Ratio;
    let count = Quantity::Count;
    let present_error = match &present.representation.metric {
        Metric::Price => per_act,
        Metric::Wall => &ratio,
    };
    let next_error = match &controller.next_representation.metric {
        Metric::Price => per_act,
        Metric::Wall => &ratio,
    };
    visit(place("Present.u"), &present.numeraire, per_act, now)?;
    visit(place("Present.w"), &present.wall, &ratio, now)?;
    visit(place("Present.d"), &present.policy, &ratio, now)?;
    visit(place("Present.K"), &present.capacity, &count, now)?;
    if let PriceForm::Supplied(price) = &present.price {
        visit(place("Present.price"), price, per_act, now)?;
    }
    visit(
        place("Present.representation.limit"),
        &present.representation.limit,
        present_error,
        now,
    )?;
    for (field, value, quantity, date) in [
        ("Controller.floor", &controller.floor, &ratio, now),
        ("Controller.full", &controller.full_strength, &ratio, now),
        ("Controller.deadband", &controller.deadband, &ratio, now),
        ("Controller.absolute-cap", &controller.absolute_cap, &ratio, now),
        ("Controller.relative-cap", &controller.relative_cap, &ratio, now),
        ("Controller.next-u", &controller.next_numeraire, per_act, next),
        (
            "Controller.next-representation.limit",
            &controller.next_representation.limit,
            next_error,
            next,
        ),
    ] {
        visit(place(field), value, quantity, date)?;
    }
    if let NextPolicy::Announced(policy) = &controller.next_policy {
        visit(place("Controller.policy"), policy, &ratio, next)?;
    }
    each_profile_value(&causes.standing, now, &mut visit)
}

fn each_profile_value(
    profile: &Profile,
    now: &Key,
    visit: &mut impl FnMut(Place, &Value, &Quantity, &Key) -> Result<(), Fault>,
) -> Result<(), Fault> {
    let ratio = Quantity::Ratio;
    let count = Quantity::Count;
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        visit(row_at("Profile.clips.coordinates.low", index), &coordinate.lower, &ratio, now)?;
        visit(
            row_at("Profile.clips.coordinates.high", index),
            &coordinate.upper,
            &ratio,
            now,
        )?;
    }
    for (index, weight) in profile.weights.iter().enumerate() {
        visit(row_at("Profile.weights", index), &weight.value, &ratio, now)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        visit(row_at("Profile.masses", index), &mass.value, &ratio, now)?;
    }
    visit(place("Profile.self-base"), &profile.self_base, &ratio, now)?;
    for (index, parameter) in profile.parameters.iter().enumerate() {
        visit(row_at("Profile.parameters", index), &parameter.value, &ratio, now)?;
    }
    visit(place("Profile.depth"), &profile.depth, &count, now)?;
    for (index, mass) in profile.depth_masses.iter().enumerate() {
        visit(row_at("Profile.depth-masses", index), mass, &ratio, now)?;
    }
    for (index, hop) in profile.hop_shape.iter().enumerate() {
        visit(row_at("Profile.shape", index), hop, &ratio, now)?;
    }
    for (index, rung) in profile.rungs.iter().enumerate() {
        visit(row_at("Profile.rungs", index), rung, &ratio, now)?;
    }
    visit(place("Profile.margin"), &profile.margin, &ratio, now)?;
    Ok(())
}

#[derive(Default)]
struct ReadNumbers {
    u: Option<producer::Number>,
    wall: Option<producer::Number>,
    policy: Option<producer::Number>,
    next_u: Option<producer::Number>,
    floor: Option<producer::Number>,
    deadband: Option<producer::Number>,
    price: Option<producer::Number>,
    capacity: Option<producer::Number>,
}

struct Subject<'a> {
    causes: &'a Causes,
    u: producer::Number,
    wall: producer::Number,
    policy: producer::Number,
    next_u: producer::Number,
    floor: producer::Number,
    deadband: producer::Number,
    price: Option<producer::Number>,
    capacity: producer::Number,
}

fn values<'a>(account: &mut Account, causes: &'a Causes) -> Result<Subject<'a>, Fault> {
    let per_act = Quantity::AmountPerAct(account.keep(&causes.frame.unit)?);
    let mut read = ReadNumbers::default();
    each_value(causes, &per_act, |location, value, quantity, date| {
        account.visit()?;
        let number = check_value(account, location, value, quantity, date)?;
        match location.field {
            "Present.u" => read.u = Some(number),
            "Present.w" => read.wall = Some(number),
            "Present.d" => read.policy = Some(number),
            "Controller.next-u" => read.next_u = Some(number),
            "Controller.floor" => read.floor = Some(number),
            "Controller.deadband" => read.deadband = Some(number),
            "Present.price" => read.price = Some(number),
            "Present.K" => read.capacity = Some(number),
            _ => {}
        }
        Ok(())
    })?;
    let missing = |field| account.fault(FaultKind::BackendFailure, place(field), "walk");
    Ok(Subject {
        causes,
        u: read.u.ok_or_else(|| missing("Present.u"))?,
        wall: read.wall.ok_or_else(|| missing("Present.w"))?,
        policy: read.policy.ok_or_else(|| missing("Present.d"))?,
        next_u: read.next_u.ok_or_else(|| missing("Controller.next-u"))?,
        floor: read.floor.ok_or_else(|| missing("Controller.floor"))?,
        deadband: read.deadband.ok_or_else(|| missing("Controller.deadband"))?,
        price: read.price,
        capacity: read.capacity.ok_or_else(|| missing("Present.K"))?,
    })
}

fn coverage(account: &mut Account, profile: &Profile, families: [bool; 2]) -> Result<(), Fault> {
    if !families[0] {
        return Err(refuse(
            account,
            FaultKind::InvalidRequest,
            "Profile.clips[Opinion]",
            "missing",
        ));
    }
    if !families[1] {
        return Err(refuse(
            account,
            FaultKind::InvalidRequest,
            "Profile.clips[Registration]",
            "missing",
        ));
    }
    if profile.parameters.is_empty() {
        return Err(refuse(account, FaultKind::InvalidRequest, "Profile.parameters[e]", "missing"));
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        let mut found = false;
        for weight in &profile.weights {
            account.visit()?;
            found |= account.same(&mass.domain, &weight.name)?;
        }
        if !found {
            let location = listed(account, "Profile.masses", index)?;
            return Err(account.fault(FaultKind::InvalidRequest, location, "missing"));
        }
    }
    for (index, weight) in profile.weights.iter().enumerate() {
        account.visit()?;
        let mut found = false;
        for mass in &profile.masses {
            account.visit()?;
            found |= account.same(&weight.name, &mass.domain)?;
        }
        if !found {
            let location = listed(account, "Profile.weights", index)?;
            return Err(account.fault(FaultKind::InvalidRequest, location, "extra"));
        }
    }
    Ok(())
}

fn profile_settings(account: &mut Account, profile: &Profile) -> Result<(), Fault> {
    let mut registration = 0;
    let mut opinion = 0;
    for mass in &profile.masses {
        account.visit()?;
        if account.equal(&mass.family.bytes, b"Registration")? {
            registration += 1;
        } else if account.equal(&mass.family.bytes, b"Opinion")? {
            opinion += 1;
        }
    }
    if registration != 1 {
        return Err(refuse(
            account,
            FaultKind::Unsupported,
            "Profile.masses[Registration]",
            "setting",
        ));
    }
    if opinion != 1 {
        return Err(refuse(account, FaultKind::Unsupported, "Profile.masses[Opinion]", "setting"));
    }
    for (field, value, only) in [
        ("Profile.self-base", &profile.self_base, "1"),
        ("Profile.depth", &profile.depth, "1"),
        ("Profile.margin", &profile.margin, "5/4"),
    ] {
        exact_setting(account, value, only, place(field))?;
    }
    for (field, actual, expected) in [
        ("Profile.depth-masses", profile.depth_masses.len(), 1),
        ("Profile.shape", profile.hop_shape.len(), 1),
        ("Profile.rungs", profile.rungs.len(), 2),
    ] {
        if actual != expected {
            return Err(refuse(account, FaultKind::Unsupported, field, "setting"));
        }
    }
    for (field, values, only) in [
        ("Profile.depth-masses", profile.depth_masses.as_slice(), &["1"][..]),
        ("Profile.shape", profile.hop_shape.as_slice(), &["1"][..]),
        ("Profile.rungs", profile.rungs.as_slice(), &["1", "0"][..]),
    ] {
        for (index, (value, text)) in values.iter().zip(only).enumerate() {
            account.visit()?;
            exact_setting_list(account, value, text, field, index)?;
        }
    }
    account.visit()?;
    exact_setting_list(account, &profile.parameters[0].value, "1/400", "Profile.parameters", 0)?;
    for (index, weight) in profile.weights.iter().enumerate() {
        account.visit()?;
        exact_setting_list(account, &weight.value, "1", "Profile.weights", index)?;
    }
    for (index, mass) in profile.masses.iter().enumerate() {
        account.visit()?;
        exact_setting_list(account, &mass.value, "1", "Profile.masses", index)?;
    }
    for (index, coordinate) in profile.coordinates.iter().enumerate() {
        account.visit()?;
        exact_setting_list(account, &coordinate.lower, "-1", "Profile.clips.coordinates.low", index)?;
        exact_setting_list(account, &coordinate.upper, "1", "Profile.clips.coordinates.high", index)?;
    }
    Ok(())
}

fn representation(account: &mut Account, causes: &Causes) -> Result<(), Fault> {
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    exact_limit(account, &present.representation.limit, "Present.representation.limit")?;
    exact_limit(
        account,
        &controller.next_representation.limit,
        "Controller.next-representation.limit",
    )?;
    association(
        account,
        &present.representation.boundary,
        &frame.current,
        "Present.representation.boundary",
        "boundary",
    )?;
    association(
        account,
        &controller.next_representation.boundary,
        &frame.successor,
        "Controller.next-representation.boundary",
        "boundary",
    )?;
    association(
        account,
        &present.representation.unit,
        &frame.unit,
        "Present.representation.unit",
        "unit",
    )?;
    association(
        account,
        &controller.next_representation.unit,
        &frame.unit,
        "Controller.next-representation.unit",
        "unit",
    )?;
    Ok(())
}

fn settings(account: &mut Account, causes: &Causes) -> Result<(), Fault> {
    let controller = &causes.controller;
    for (field, value, only) in [
        ("Controller.full", &controller.full_strength, "1"),
        ("Controller.deadband", &controller.deadband, "1/20"),
        ("Controller.absolute-cap", &controller.absolute_cap, "1/100"),
        ("Controller.relative-cap", &controller.relative_cap, "1/10"),
    ] {
        exact_setting(account, value, only, place(field))?;
    }
    profile_settings(account, &causes.standing)
}

fn prepared<'a>(account: &mut Account, subject: Subject<'a>) -> Result<Subject<'a>, Fault> {
    let causes = subject.causes;
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    association(account, &present.boundary, &frame.current, "Present.boundary", "boundary")?;
    association(
        account,
        &controller.next_boundary,
        &frame.successor,
        "Controller.next-boundary",
        "boundary",
    )?;
    if account.same(&frame.current, &frame.successor)? {
        return Err(refuse(account, FaultKind::InvalidRequest, "Frame.successor", "successor"));
    }
    let u = &subject.u;
    let w = &subject.wall;
    let next_u = &subject.next_u;
    let zero = literal(account, place("Present.u"), "0")?;
    if producer::order(place("Present.u"), u, &zero, account)? != Ordering::Greater {
        return Err(refuse(account, FaultKind::InvalidRequest, "Present.u", "positive"));
    }
    if producer::order(place("Controller.next-u"), next_u, &zero, account)? != Ordering::Greater {
        return Err(refuse(account, FaultKind::InvalidRequest, "Controller.next-u", "positive"));
    }
    let floor = &subject.floor;
    let fixed = literal(account, place("Controller.floor"), "3/37")?;
    if producer::order(place("Controller.floor"), floor, &fixed, account)? != Ordering::Equal {
        return Err(refuse(account, FaultKind::InvalidRequest, "Controller.floor", "floor"));
    }
    if producer::order(place("Present.w"), floor, w, account)? == Ordering::Greater {
        return Err(refuse(account, FaultKind::InvalidRequest, "Present.w", "below floor"));
    }
    representation(account, causes)?;
    let expected = producer::product(place("Present.price"), u, w, account)?;
    if let PriceForm::Supplied(_) = &present.price {
        let price = subject
            .price
            .as_ref()
            .ok_or_else(|| account.fault(FaultKind::BackendFailure, place("Present.price"), "walk"))?;
        if producer::order(place("Present.price"), price, &expected, account)? != Ordering::Equal {
            return Err(refuse(account, FaultKind::InvalidRequest, "Present.price", "price"));
        }
    }
    Ok(subject)
}

fn zero(account: &mut Account, quantity: &Quantity, boundary: &Key, vintage: &Key) -> Result<Value, Fault> {
    let number = literal(account, derived("Epoch.zero"), "0")?.into_fraction();
    account.value(quantity, boundary, vintage, number)
}

fn compare(
    account: &mut Account,
    left: &Value,
    relation: Relation,
    right: &Value,
    verdict: Verdict,
) -> Result<Comparison, Fault> {
    let left = account.copy(left)?;
    let right = account.copy(right)?;
    Ok(Comparison::Tested(Tested {
        subject: None,
        left: Support::Exact(Box::new(left)),
        relation,
        right: Support::Exact(Box::new(right)),
        verdict,
    }))
}

fn certify_hold(account: &mut Account, causes: &Causes, schedule: &Schedule) -> Result<bool, Fault> {
    let frame = &causes.frame;
    if !account.same(&schedule.boundary, &frame.successor)?
        || !account.same(&schedule.wall.number, &causes.present.wall.number)?
    {
        return Err(account.fault(FaultKind::BackendFailure, derived("Epoch.schedule"), "hold"));
    }
    let wall = producer::read(derived("Epoch.schedule.wall"), &schedule.wall.number, account)?;
    let floor = producer::read(derived("Epoch.schedule.floor"), &schedule.floor.number, account)?;
    if producer::order(derived("Epoch.schedule.floor"), &floor, &wall, account)? == Ordering::Greater {
        return Err(account.fault(FaultKind::BackendFailure, derived("Epoch.schedule.floor"), "floor"));
    }
    let numeraire = producer::read(derived("Epoch.schedule.u"), &schedule.numeraire.number, account)?;
    let price = producer::read(derived("Epoch.schedule.price"), &schedule.price.number, account)?;
    let expected = producer::product(derived("Epoch.schedule.price"), &numeraire, &wall, account)?;
    if producer::order(derived("Epoch.schedule.price"), &price, &expected, account)? != Ordering::Equal {
        return Err(account.fault(FaultKind::BackendFailure, derived("Epoch.schedule.price"), "identity"));
    }
    // A hold changes nothing, so the step is zero and neither cap can refuse it yet.
    let zero = literal(account, derived("Epoch.schedule.wall"), "0")?;
    let absolute = producer::read(
        place("Controller.absolute-cap"),
        &causes.controller.absolute_cap.number,
        account,
    )?;
    let relative = producer::read(
        place("Controller.relative-cap"),
        &causes.controller.relative_cap.number,
        account,
    )?;
    let relative_limit = producer::product(place("Controller.relative-cap"), &relative, &wall, account)?;
    if producer::order(place("Controller.absolute-cap"), &zero, &absolute, account)? == Ordering::Greater
        || producer::order(place("Controller.relative-cap"), &zero, &relative_limit, account)? == Ordering::Greater
    {
        return Err(account.fault(FaultKind::BackendFailure, derived("Epoch.schedule.wall"), "cap"));
    }
    let policy = producer::read(derived("Epoch.schedule.policy"), &schedule.policy.number, account)?;
    Ok(producer::order(derived("Epoch.schedule.policy"), &wall, &policy, account)? != Ordering::Greater)
}

fn ledger(account: &mut Account, frame: &Frame) -> Result<Ledger, Fault> {
    let amount = Quantity::Amount(account.keep(&frame.unit)?);
    Ok(Ledger {
        gross: zero(account, &amount, &frame.current, &frame.current)?,
        debit: zero(account, &amount, &frame.current, &frame.current)?,
        balance: zero(account, &amount, &frame.current, &frame.current)?,
        count: zero(account, &Quantity::Count, &frame.current, &frame.current)?,
    })
}

fn solve(account: &mut Account, frame: &Frame) -> Result<(Solution, Attempt), Fault> {
    // With no authors there is no rate, cell or map to solve; W and mC are exactly zero.
    account.row::<RangeSupport>()?;
    let bound = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: account.keep(&frame.current)?,
        vintage: account.keep(&frame.current)?,
        lower: literal(account, derived("Epoch.width"), "0")?.into_fraction(),
        upper: literal(account, derived("Epoch.width"), "0")?.into_fraction(),
    };
    let one = literal(account, derived("Epoch.rung"), "1")?;
    account.row::<Attempt>()?;
    let attempt_bound = account.copy(&bound)?;
    let attempt = Attempt {
        rung: account.value(&Quantity::Ratio, &frame.current, &frame.current, one.into_fraction())?,
        mc: Support::Range(Box::new(attempt_bound)),
    };
    let solution = Solution {
        width: Support::Range(Box::new(bound)),
        attempts: vec![account.copy(&attempt)?],
        rung: account.keep(&attempt.rung)?,
        image: Image::Unique,
    };
    Ok((solution, attempt))
}

fn empty_assessment(
    account: &mut Account,
    causes: &Causes,
    w: &producer::Number,
    policy: &producer::Number,
    capacity_number: &producer::Number,
) -> Result<(Assessment, Attempt, bool), Fault> {
    let frame = &causes.frame;
    let present = &causes.present;
    let ratio = Quantity::Ratio;
    account.row::<Assessment>()?;
    let ledger = ledger(account, frame)?;
    let (solution, attempt) = solve(account, frame)?;
    let zero_count = zero(account, &Quantity::Count, &frame.current, &frame.current)?;
    let zero_number = literal(account, place("Present.K"), "0")?;
    let capacity_passes = producer::order(place("Present.K"), &zero_number, capacity_number, account)? != Ordering::Greater;
    let capacity = compare(
        account,
        &zero_count,
        Relation::LessEqual,
        &present.capacity,
        if capacity_passes { Verdict::Pass } else { Verdict::Fail },
    )?;
    let policy_passes = producer::order(place("Present.d"), w, policy, account)? != Ordering::Greater;
    let policy_comparison = compare(
        account,
        &present.wall,
        Relation::LessEqual,
        &present.policy,
        if policy_passes { Verdict::Pass } else { Verdict::Fail },
    )?;
    let certificate = Comparison::Empty("no acts");
    let door = Comparison::Empty("no acts");
    let slack_number = producer::difference(place("Present.K"), capacity_number, &zero_number, account)?.into_fraction();
    let assessment = Assessment {
        ledger,
        solution,
        capacity,
        slack: account.value(&Quantity::Count, &frame.current, &frame.current, slack_number)?,
        policy: policy_comparison,
        certificate,
        stamp_sum: zero(account, &ratio, &frame.current, &frame.current)?,
        mean: None,
        headroom: zero(account, &ratio, &frame.current, &frame.current)?,
        door,
    };
    Ok((assessment, attempt, capacity_passes && policy_passes))
}

fn produced(account: &mut Account, subject: Subject<'_>) -> Result<Evaluation, Fault> {
    let Subject {
        causes,
        wall: w,
        policy,
        capacity,
        next_u,
        deadband,
        ..
    } = subject;
    account.phase(Phase::Production);
    let (assessment, attempt, gates_pass) = empty_assessment(account, causes, &w, &policy, &capacity)?;
    if !gates_pass {
        return Ok(Evaluation::Rejected(Box::new(assessment)));
    }
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    let ratio = Quantity::Ratio;
    let fixed = literal(account, place("Controller.floor"), "3/37")?;
    let target_error = producer::difference(place("Present.w"), &fixed, &w, account)?;
    let allowed = producer::product(place("Present.w"), &w, &deadband, account)?;
    let negative_allowed = producer::negate(place("Present.w"), &allowed, account)?;
    if producer::order(place("Controller.deadband"), &target_error, &allowed, account)? == Ordering::Greater
        || producer::order(place("Controller.deadband"), &target_error, &negative_allowed, account)? == Ordering::Less
    {
        return Err(refuse(account, FaultKind::Unsupported, "Present.w", "hold"));
    }
    let next_policy = match &controller.next_policy {
        NextPolicy::Carry => {
            let copied = account.keep(&present.policy.number)?;
            account.value(&ratio, &frame.successor, &frame.current, copied)?
        }
        NextPolicy::Announced(value) => account.keep(value)?,
    };
    let next_price = producer::product(place("Controller.next-u"), &next_u, &w, account)?;
    let next_wall = account.value(&ratio, &frame.successor, &frame.current, w.into_fraction())?;
    let next_floor = literal(account, place("Controller.floor"), "3/37")?;
    let price_quantity = Quantity::AmountPerAct(account.keep(&frame.unit)?);
    account.row::<Schedule>()?;
    account.text(4)?;
    let schedule = Schedule {
        boundary: account.keep(&frame.successor)?,
        numeraire: account.keep(&controller.next_numeraire)?,
        wall: account.keep(&next_wall)?,
        price: account.value(
            &price_quantity,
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
    };
    account.phase(Phase::Verification);
    let deliverable = certify_hold(account, causes, &schedule)?;
    if !deliverable {
        account.row::<Tested>()?;
        return Ok(Evaluation::Undelivered(
            Box::new(assessment),
            Barrier {
                predicate: "next policy",
                evidence: compare(account, &schedule.wall, Relation::LessEqual, &schedule.policy, Verdict::Fail)?,
            },
        ));
    }
    account.phase(Phase::Production);
    account.row::<Record>()?;
    let record = Record {
        form: account.keep(&frame.form)?,
        math: account.keep(&frame.math)?,
        causes: account.keep(causes)?,
        attempts: vec![account.copy(&attempt)?],
        image: Image::Unique,
        aids: Aids(None),
    };
    Ok(Evaluation::Delivered(
        Box::new(assessment),
        Box::new(schedule),
        Box::new(record),
    ))
}

pub(super) fn run(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    let mut account = Account::new(Operation::Evaluate, limits);
    let result = (|| {
        account.open()?;
        account.import(causes)?;
        account.subject(&causes.frame.interpretation, &causes.standing.identity, &causes.frame.current)?;
        if !account.equal(&[causes.frame.math.tag], &[Key::DECLARATION])?
            || !account.equal(&causes.frame.math.bytes, b"FirstMath")?
        {
            return Err(refuse(&account, FaultKind::Unsupported, "Frame.math", "edition"));
        }
        if !account.equal(&[causes.frame.form.tag], &[Key::DECLARATION])?
            || !account.equal(&causes.frame.form.bytes, b"FirstRecord")?
        {
            return Err(refuse(&account, FaultKind::Unsupported, "Frame.form", "edition"));
        }
        let family_order = shape(&mut account, causes)?;
        let families = declarations(&mut account, causes, &family_order)?;
        let subject = values(&mut account, causes)?;
        coverage(&mut account, &causes.standing, families)?;
        let subject = prepared(&mut account, subject)?;
        settings(&mut account, causes)?;
        produced(&mut account, subject)
    })();
    account.reply(result.unwrap_or_else(|fault| Evaluation::Stopped(fault, Vec::new())))
}

#[cfg(test)]
mod tests;
