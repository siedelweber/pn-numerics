//! Exhaustive subject, kind and binding positions (´def:pnfirst:subjects´).

use super::*;

type Slot<T> = (&'static str, Option<u32>, fn(&mut Causes) -> &mut T);
#[rustfmt::skip]
const MAGNITUDES:&[Slot<Value>]=&[
("present.numeraire",None, |c| &mut c.present.numeraire),
("present.wall",None, |c| &mut c.present.wall),
("present.policy",None, |c| &mut c.present.policy),
("present.capacity",None, |c| &mut c.present.capacity),
("present.price",None, |c| supplied(c)),
("present.representation.limit",None, |c| &mut c.present.representation.limit),
("controller.floor",None, |c| &mut c.controller.floor),
("controller.full_strength",None, |c| &mut c.controller.full_strength),
("controller.deadband",None, |c| &mut c.controller.deadband),
("controller.absolute_cap",None, |c| &mut c.controller.absolute_cap),
("controller.relative_cap",None, |c| &mut c.controller.relative_cap),
("controller.next_numeraire",None, |c| &mut c.controller.next_numeraire),
("controller.next_representation.limit",None, |c| &mut c.controller.next_representation.limit),
("standing_rules.coordinates.lower",Some(0), |c| &mut c.standing_rules.coordinates[0].lower),
("standing_rules.coordinates.upper",Some(0), |c| &mut c.standing_rules.coordinates[0].upper),
("standing_rules.coordinates.lower",Some(1), |c| &mut c.standing_rules.coordinates[1].lower),
("standing_rules.coordinates.upper",Some(1), |c| &mut c.standing_rules.coordinates[1].upper),
("standing_rules.masses",Some(0), |c| &mut c.standing_rules.masses[0].value),
("standing_rules.masses",Some(1), |c| &mut c.standing_rules.masses[1].value),
("standing_rules.weights",Some(0), |c| &mut c.standing_rules.weights[0].value),
("standing_rules.self_base",None, |c| &mut c.standing_rules.self_base),
("standing_rules.parameters",Some(0), |c| &mut c.standing_rules.parameters[0].value),
("standing_rules.depth",None, |c| &mut c.standing_rules.depth),
("standing_rules.depth_masses",Some(0), |c| &mut c.standing_rules.depth_masses[0]),
("standing_rules.hop_shape",Some(0), |c| &mut c.standing_rules.hop_shape[0]),
("standing_rules.rungs",Some(0), |c| &mut c.standing_rules.rungs[0]),
("standing_rules.rungs",Some(1), |c| &mut c.standing_rules.rungs[1]),
("standing_rules.margin",None, |c| &mut c.standing_rules.margin),
("controller.next_policy",None, |c| policy(c)),
];
#[rustfmt::skip]
const KEYS:&[Slot<Key>]=&[
("frame.math",None, |c| &mut c.frame.math),
("frame.form",None, |c| &mut c.frame.form),
("frame.current",None, |c| &mut c.frame.current),
("present.boundary",None, |c| &mut c.present.boundary),
("present.representation.boundary",None, |c| &mut c.present.representation.boundary),
("frame.successor",None, |c| &mut c.frame.successor),
("controller.next_boundary",None, |c| &mut c.controller.next_boundary),
("controller.next_representation.boundary",None, |c| &mut c.controller.next_representation.boundary),
("frame.interpretation",None, |c| &mut c.frame.interpretation),
("frame.unit",None, |c| &mut c.frame.unit),
("present.representation.unit",None, |c| &mut c.present.representation.unit),
("controller.next_representation.unit",None, |c| &mut c.controller.next_representation.unit),
("controller.law",None, |c| &mut c.controller.law),
("controller.rules",Some(0), |c| &mut c.controller.rules[0].name),
("controller.rules",Some(1), |c| &mut c.controller.rules[1].name),
("controller.rules",Some(2), |c| &mut c.controller.rules[2].name),
("controller.rules",Some(3), |c| &mut c.controller.rules[3].name),
("controller.rules",Some(4), |c| &mut c.controller.rules[4].name),
("standing_rules.identity",None, |c| &mut c.standing_rules.identity),
("standing_rules.families",Some(0), |c| &mut c.standing_rules.families[0]),
("standing_rules.masses:family",Some(0), |c| &mut c.standing_rules.masses[0].family),
("standing_rules.families",Some(1), |c| &mut c.standing_rules.families[1]),
("standing_rules.masses:family",Some(1), |c| &mut c.standing_rules.masses[1].family),
("standing_rules.coordinates:family",Some(0), |c| &mut c.standing_rules.coordinates[0].family),
("standing_rules.coordinates:family",Some(1), |c| &mut c.standing_rules.coordinates[1].family),
("standing_rules.coordinates:name",Some(0), |c| &mut c.standing_rules.coordinates[0].name),
("standing_rules.coordinates:name",Some(1), |c| &mut c.standing_rules.coordinates[1].name),
("standing_rules.masses:domain",Some(0), |c| &mut c.standing_rules.masses[0].domain),
("standing_rules.masses:domain",Some(1), |c| &mut c.standing_rules.masses[1].domain),
("standing_rules.weights",Some(0), |c| &mut c.standing_rules.weights[0].name),
("standing_rules.activation",None, |c| &mut c.standing_rules.activation),
("standing_rules.parameters",Some(0), |c| &mut c.standing_rules.parameters[0].name),
("standing_rules.gain",None, |c| &mut c.standing_rules.gain),
("standing_rules.cap_lemma",None, |c| &mut c.standing_rules.cap_lemma),
("standing_rules.thresholds",Some(0), |c| &mut c.standing_rules.thresholds[0].name),
("standing_rules.thresholds",Some(1), |c| &mut c.standing_rules.thresholds[1].name),
("standing_rules.thresholds",Some(2), |c| &mut c.standing_rules.thresholds[2].name),
];

fn flip(k: &mut Key) {
    *k = if k.bytes == b"0" { key(0, "1") } else { key(0, "0") };
}
fn exchange(v: &mut Value) {
    flip(&mut v.boundary);
    flip(&mut v.vintage);
}
pub(super) fn exchange_dates(c: &mut Causes) {
    for &(_, _, get) in &MAGNITUDES[..28] {
        exchange(get(c));
    }
    for value in &mut c.standing_rules.depth_masses[1..] {
        exchange(value);
    }
    for value in &mut c.standing_rules.hop_shape[1..] {
        exchange(value);
    }
    for &(_, _, get) in KEYS {
        let k = get(c);
        if k.tag == 0 {
            flip(k);
        }
    }
}
pub(super) fn unit(c: &mut Causes, name: &str) {
    c.frame.unit = key(7, name);
    c.present.representation.unit = key(7, name);
    c.controller.next_representation.unit = key(7, name);
    for i in [0, 4, 5, 11, 12] {
        MAGNITUDES[i].2(c).quantity = Quantity::AmountPerAct(key(7, name));
    }
}

fn subject(i: usize) -> Causes {
    let mut c = base();
    if i == 28 {
        declarations::announce(&mut c, "1/2", Quantity::Ratio);
    }
    c
}

fn subject_flip(runs: &mut Runs, i: usize, use_date: bool) {
    let (field, row, get) = MAGNITUDES[i];
    let original = subject(i);
    let mut edited = original.clone();
    let v = get(&mut edited);
    let reason = if use_date {
        flip(&mut v.boundary);
        "use"
    } else {
        flip(&mut v.vintage);
        "vintage"
    };
    let wrong = expect(field, row, if use_date { Why::Use } else { Why::Vintage });
    let different = expect(field, row, Why::Copy);
    let id = format!("{field} {row:?} {reason}");
    matched(runs, &format!("F3 {id}"), &edited, wrong);
    pair(
        runs,
        &format!("F10 {id} caller"),
        &edited,
        &record(&original),
        wrong,
        different,
    );
    pair(
        runs,
        &format!("F10 {id} copy"),
        &original,
        &record(&edited),
        delivered(),
        different,
    );
}
fn wrong_kind(runs: &mut Runs, id: &str, c: &Causes, field: &'static str, row: Option<u32>, tag: u8) {
    let e = if id == "F4b" {
        // Edition keys are read whole before kinds (´dec:pniface:judgment´).
        expect(field, row, Why::Edition)
    } else {
        expect(field, row, if tag == 1 { Why::KnownKind } else { Why::UnknownKind })
    };
    matched(runs, &format!("{id} {field} {row:?} {tag}"), c, e);
}
fn value_trials(runs: &mut Runs, i: usize) {
    let (field, row, get) = MAGNITUDES[i];
    let id = format!("{field} {row:?}");
    let mut c = subject(i);
    let v = get(&mut c);
    v.quantity = if v.quantity == Quantity::Ratio {
        Quantity::Amount(key(7, "U"))
    } else {
        Quantity::Ratio
    };
    matched(runs, &format!("F1 {id}"), &c, expect(field, row, Why::Quantity));
    let mut c = subject(i);
    let n = &mut get(&mut c).number.0;
    n.insert(usize::from(n.starts_with('-')), '0');
    matched(runs, &format!("F7 {id}"), &c, expect(field, row, Why::Spelling));
    for use_date in [false, true] {
        subject_flip(runs, i, use_date);
    }
    for tag in [1, 9] {
        for use_date in [true, false] {
            let mut c = subject(i);
            let v = get(&mut c);
            if use_date {
                v.boundary.tag = tag;
            } else {
                v.vintage.tag = tag;
            }
            wrong_kind(runs, if use_date { "F5 use" } else { "F5 vintage" }, &c, field, row, tag);
        }
    }
}

fn price_trials(runs: &mut Runs, i: usize) {
    let (field, row, get) = MAGNITUDES[i];
    for tag in [7, 1, 9] {
        let mut c = base();
        get(&mut c).quantity = Quantity::AmountPerAct(key(tag, "V"));
        if tag == 7 {
            matched(runs, &format!("F2 {field}"), &c, expect(field, row, Why::Unit));
        } else {
            wrong_kind(runs, "F5 unit", &c, field, row, tag);
        }
    }
}

fn representation<'a>(c: &'a mut Causes, side: &str) -> &'a mut Representation {
    if side == "V7" {
        &mut c.present.representation
    } else {
        &mut c.controller.next_representation
    }
}

/// Claim: Boundary and spelling checks also bind zero and every list element.
/// Evidence: Single-site substitutions use both projections and test each dated binding separately (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-fields´
/// ´test:unit:cases-fields´
#[test]
fn cases_fields() {
    let mut runs = Runs::default();
    for (id, field) in [
        ("F6a", "present.representation.unit"),
        ("F6b", "controller.next_representation.unit"),
    ] {
        let mut c = base();
        if id == "F6a" {
            c.present.representation.unit = key(7, "V");
        } else {
            c.controller.next_representation.unit = key(7, "V");
        }
        matched(&mut runs, id, &c, expect(field, None, Why::Unit));
    }
    for (side, path, unit) in [
        ("V7", "present.representation.limit", "present.representation"),
        ("V8", "controller.next_representation.limit", "controller.next_representation"),
    ] {
        let mut c = base();
        representation(&mut c, side).metric = Metric::Wall;
        matched(&mut runs, &format!("F6 {side}"), &c, expect(path, None, Why::Quantity));
        for reason in ["quantity", "use", "vintage"] {
            let (mut c, _) = sound::variant(side);
            let v = &mut representation(&mut c, side).limit;
            match reason {
                "quantity" => v.quantity = Quantity::AmountPerAct(key(7, "U")),
                "use" => flip(&mut v.boundary),
                _ => flip(&mut v.vintage),
            }
            matched(
                &mut runs,
                &format!("F11 {side} {reason}"),
                &c,
                expect(
                    path,
                    None,
                    match reason {
                        "quantity" => Why::Quantity,
                        "use" => Why::Use,
                        _ => Why::Vintage,
                    },
                ),
            );
        }
        let (mut c, _) = sound::variant("V9");
        representation(&mut c, side).relation = Relation::Less;
        matched(&mut runs, &format!("F12 {side}"), &c, expect(unit, None, Why::Relation));
    }
    for i in 0..MAGNITUDES.len() {
        value_trials(&mut runs, i);
    }
    for i in [0, 4, 5, 11, 12] {
        price_trials(&mut runs, i);
    }
    for &(label, row, get) in KEYS {
        let (field, member) = label.split_once(':').unwrap_or((label, ""));
        for tag in [1, 9] {
            let mut c = base();
            get(&mut c).tag = tag;
            wrong_kind(
                &mut runs,
                if matches!(field, "frame.math" | "frame.form") {
                    "F4b"
                } else if member == "family" {
                    "F4a family"
                } else {
                    "F4a"
                },
                &c,
                field,
                row,
                tag,
            );
        }
    }
    for &(field, row, get) in &[MAGNITUDES[3], MAGNITUDES[22]] {
        for literal in ["01", "-1", "1/2"] {
            let mut c = base();
            get(&mut c).number = fraction(literal);
            matched(
                &mut runs,
                &format!("F8 {field} {literal}"),
                &c,
                expect(field, row, Why::Spelling),
            );
        }
    }
    // Check Natural spelling before invoking the size-limited parser (´alg:pnfirst:arithmetic´).
    let mut largest = base();
    largest.present.capacity.number = fraction("18446744073709551615");
    matched(&mut runs, "F8L", &largest, delivered());
    let negative = format!("-{}", "7".repeat(1300));
    for (id, literal, reason) in [
        ("F8K", "18446744073709551616", Why::Size),
        ("F8N", negative.as_str(), Why::Spelling),
    ] {
        let mut c = base();
        c.present.capacity.number = fraction(literal);
        matched(&mut runs, id, &c, expect("present.capacity", None, reason));
    }
    runs.finish();
}

/// Claim: Binding sees a difference even between two sound requests.
/// Evidence: Both directions preserve the caller verdict while replay stops at a changed field. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-one-side´
/// ´test:unit:cases-one-side´
#[test]
fn cases_one_side() {
    let mut runs = Runs::default();
    for (id, field) in [
        ("V1", "record.causes.controller.next_numeraire"),
        ("V2", "record.causes.present.capacity"),
        ("V5", "record.causes.present.policy"),
        ("V11", "record.causes.present.numeraire"),
        ("V12", "record.causes.present.wall"),
        ("V13", "record.causes.frame.interpretation"),
        ("V14", "record.causes.standing_rules.identity"),
    ] {
        let (changed, copy) = sound::variant(id);
        let original = base();
        let want = match id {
            "V11" => alternatives(&[
                ("record.causes.present.numeraire", None, Why::Copy),
                ("record.causes.present.price", None, Why::Copy),
            ]),
            "V12" => alternatives(&[
                ("record.causes.present.wall", None, Why::Copy),
                ("record.causes.present.price", None, Why::Copy),
            ]),
            _ => expect(field, None, Why::Copy),
        };
        pair(
            &mut runs,
            &format!("F9 {id} caller"),
            &changed,
            &record(&original),
            delivered(),
            want,
        );
        pair(&mut runs, &format!("F9 {id} copy"), &original, &copy, delivered(), want);
    }
    runs.finish();
}
