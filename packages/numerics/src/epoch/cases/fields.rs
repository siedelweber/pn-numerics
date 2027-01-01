//! Exhaustive subject, kind and binding positions (´def:pnfirst:subjects´).

use super::*;

type Slot<T> = (&'static str, Option<u32>, fn(&mut Causes) -> &mut T);
#[rustfmt::skip]
const MAGNITUDES:&[Slot<Value>]=&[
("Present.u",None, |c| &mut c.present.numeraire),
("Present.w",None, |c| &mut c.present.wall),
("Present.d",None, |c| &mut c.present.policy),
("Present.K",None, |c| &mut c.present.capacity),
("Present.price",None, |c| supplied(c)),
("Present.representation.limit",None, |c| &mut c.present.representation.limit),
("Controller.floor",None, |c| &mut c.controller.floor),
("Controller.full",None, |c| &mut c.controller.full_strength),
("Controller.deadband",None, |c| &mut c.controller.deadband),
("Controller.absolute-cap",None, |c| &mut c.controller.absolute_cap),
("Controller.relative-cap",None, |c| &mut c.controller.relative_cap),
("Controller.next-u",None, |c| &mut c.controller.next_numeraire),
("Controller.next-representation.limit",None, |c| &mut c.controller.next_representation.limit),
("Profile.clips.coordinates.low",Some(0), |c| &mut c.standing.coordinates[0].lower),
("Profile.clips.coordinates.high",Some(0), |c| &mut c.standing.coordinates[0].upper),
("Profile.clips.coordinates.low",Some(1), |c| &mut c.standing.coordinates[1].lower),
("Profile.clips.coordinates.high",Some(1), |c| &mut c.standing.coordinates[1].upper),
("Profile.masses",Some(0), |c| &mut c.standing.masses[0].value),
("Profile.masses",Some(1), |c| &mut c.standing.masses[1].value),
("Profile.weights",Some(0), |c| &mut c.standing.weights[0].value),
("Profile.self-base",None, |c| &mut c.standing.self_base),
("Profile.parameters",Some(0), |c| &mut c.standing.parameters[0].value),
("Profile.depth",None, |c| &mut c.standing.depth),
("Profile.depth-masses",Some(0), |c| &mut c.standing.depth_masses[0]),
("Profile.shape",Some(0), |c| &mut c.standing.hop_shape[0]),
("Profile.rungs",Some(0), |c| &mut c.standing.rungs[0]),
("Profile.rungs",Some(1), |c| &mut c.standing.rungs[1]),
("Profile.margin",None, |c| &mut c.standing.margin),
("Controller.policy",None, |c| policy(c)),
];
#[rustfmt::skip]
const KEYS:&[Slot<Key>]=&[
("Frame.math",None, |c| &mut c.frame.math),
("Frame.form",None, |c| &mut c.frame.form),
("Frame.current",None, |c| &mut c.frame.current),
("Present.boundary",None, |c| &mut c.present.boundary),
("Present.representation.boundary",None, |c| &mut c.present.representation.boundary),
("Frame.successor",None, |c| &mut c.frame.successor),
("Controller.next-boundary",None, |c| &mut c.controller.next_boundary),
("Controller.next-representation.boundary",None, |c| &mut c.controller.next_representation.boundary),
("Frame.interpretation",None, |c| &mut c.frame.interpretation),
("Frame.unit",None, |c| &mut c.frame.unit),
("Present.representation.unit",None, |c| &mut c.present.representation.unit),
("Controller.next-representation.unit",None, |c| &mut c.controller.next_representation.unit),
("Controller.law",None, |c| &mut c.controller.law),
("Controller.rules",Some(0), |c| &mut c.controller.rules[0].name),
("Controller.rules",Some(1), |c| &mut c.controller.rules[1].name),
("Controller.rules",Some(2), |c| &mut c.controller.rules[2].name),
("Controller.rules",Some(3), |c| &mut c.controller.rules[3].name),
("Controller.rules",Some(4), |c| &mut c.controller.rules[4].name),
("Profile.name",None, |c| &mut c.standing.identity),
("Profile.clips",Some(0), |c| &mut c.standing.families[0]),
("Profile.masses:family",Some(0), |c| &mut c.standing.masses[0].family),
("Profile.clips",Some(1), |c| &mut c.standing.families[1]),
("Profile.masses:family",Some(1), |c| &mut c.standing.masses[1].family),
("Profile.clips.coordinates:family",Some(0), |c| &mut c.standing.coordinates[0].family),
("Profile.clips.coordinates:family",Some(1), |c| &mut c.standing.coordinates[1].family),
("Profile.clips.coordinates:name",Some(0), |c| &mut c.standing.coordinates[0].name),
("Profile.clips.coordinates:name",Some(1), |c| &mut c.standing.coordinates[1].name),
("Profile.masses:domain",Some(0), |c| &mut c.standing.masses[0].domain),
("Profile.masses:domain",Some(1), |c| &mut c.standing.masses[1].domain),
("Profile.weights",Some(0), |c| &mut c.standing.weights[0].name),
("Profile.activation",None, |c| &mut c.standing.activation),
("Profile.parameters",Some(0), |c| &mut c.standing.parameters[0].name),
("Profile.gain",None, |c| &mut c.standing.gain),
("Profile.lemma",None, |c| &mut c.standing.cap_lemma),
("Profile.thresholds",Some(0), |c| &mut c.standing.thresholds[0].name),
("Profile.thresholds",Some(1), |c| &mut c.standing.thresholds[1].name),
("Profile.thresholds",Some(2), |c| &mut c.standing.thresholds[2].name),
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
    for value in &mut c.standing.depth_masses[1..] {
        exchange(value);
    }
    for value in &mut c.standing.hop_shape[1..] {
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
        ("F6a", "Present.representation.unit"),
        ("F6b", "Controller.next-representation.unit"),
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
        ("V7", "Present.representation.limit", "Present.representation"),
        ("V8", "Controller.next-representation.limit", "Controller.next-representation"),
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
                if matches!(field, "Frame.math" | "Frame.form") {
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
        matched(&mut runs, id, &c, expect("Present.K", None, reason));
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
        ("V1", "Record.causes.Controller.next-u"),
        ("V2", "Record.causes.Present.K"),
        ("V5", "Record.causes.Present.d"),
        ("V11", "Record.causes.Present.u"),
        ("V12", "Record.causes.Present.w"),
        ("V13", "Record.causes.Frame.interpretation"),
        ("V14", "Record.causes.Profile.name"),
    ] {
        let (changed, copy) = sound::variant(id);
        let original = base();
        let want = match id {
            "V11" => alternatives(&[
                ("Record.causes.Present.u", None, Why::Copy),
                ("Record.causes.Present.price", None, Why::Copy),
            ]),
            "V12" => alternatives(&[
                ("Record.causes.Present.w", None, Why::Copy),
                ("Record.causes.Present.price", None, Why::Copy),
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
