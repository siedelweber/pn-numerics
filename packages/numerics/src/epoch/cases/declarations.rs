//! One cause mutation in both projections (´tab:pnfirst:priority´).

use super::*;

fn other() -> Key {
    key(7, "Other")
}
fn unknown_rule() -> Rule {
    Rule {
        name: other(),
        relation: Relation::LessEqual,
    }
}
fn rename(p: &mut Profile) {
    p.families[1] = other();
    for row in &mut p.coordinates {
        row.family = other();
    }
}
fn extra(p: &mut Profile, family: &str, name: &str) {
    let mut row = p.coordinates[0].clone();
    row.family = key(7, family);
    row.name = key(7, name);
    p.coordinates.push(row);
}
fn weight(p: &mut Profile) {
    p.weights.push(Named {
        name: key(5, "Y"),
        value: ratio("1", &key(0, "0")),
    });
}
fn split(p: &mut Profile, index: usize, normalized: bool) {
    let mut second = p.masses[index].clone();
    second.domain = key(5, "Y");
    if normalized {
        p.masses[index].value.number = fraction("1/2");
        second.value.number = fraction("1/2");
        p.masses.insert(index + 1, second);
    } else {
        p.masses.push(second);
    }
    weight(p);
}

fn collapse(c: &mut Causes) {
    let t = key(0, "0");
    c.frame.successor = t.clone();
    let k = &mut c.controller;
    k.next_boundary = t.clone();
    k.next_representation.boundary = t.clone();
    for v in [&mut k.next_numeraire, &mut k.next_representation.limit] {
        v.boundary = t.clone();
        v.vintage = t.clone();
    }
}
pub(super) fn announce(c: &mut Causes, n: &str, quantity: Quantity) {
    let s = &c.frame.successor;
    c.controller.next_policy = NextPolicy::Announced(base::value(quantity, n, s, s));
}

fn present(c: &mut Causes) -> &mut Grid {
    base::with_grid(&mut c.present.representation)
}
fn successor(c: &mut Causes) -> &mut Grid {
    base::with_grid(&mut c.controller.next_representation)
}

// Each line supplies both refusal classes, the reached part, place, row and predicate.
// Alternative positions are paired in verdict. Tags are checked before spelling.
type Declaration = (&'static str, fn(&mut Causes), Expect);
#[rustfmt::skip]
const DECLARATIONS:&[Declaration]=&[
    ("D01a", |c| c.frame.math=other(), expect("Frame.math",None,Why::Edition)),
    ("D01b", |c| c.frame.form=other(), expect("Frame.form",None,Why::Edition)),
    ("D02", |c| c.frame.current.tag=1, expect("Frame.current",None,Why::KnownKind)),
    ("D03", |c| c.frame.current.tag=9, expect("Frame.current",None,Why::UnknownKind)),
    ("D04", |c| c.controller.rules.push(c.controller.rules[4].clone()), alternatives(&[("Controller.rules",Some(4),Why::Duplicate),("Controller.rules",Some(5),Why::Duplicate)])),
    ("D05a", |c| c.standing.thresholds.push(c.standing.thresholds[1].clone()), alternatives(&[("Profile.thresholds",Some(1),Why::Duplicate),("Profile.thresholds",Some(3),Why::Duplicate)])),
    ("D05b", |c| c.standing.coordinates.push(c.standing.coordinates[1].clone()), alternatives(&[("Profile.clips.coordinates",Some(1),Why::Duplicate),("Profile.clips.coordinates",Some(2),Why::Duplicate)])),
    ("D05c", |c| c.standing.masses.push(c.standing.masses[0].clone()), alternatives(&[("Profile.masses",Some(0),Why::Duplicate),("Profile.masses",Some(2),Why::Duplicate)])),
    ("D05d", |c| c.standing.weights.push(c.standing.weights[0].clone()), alternatives(&[("Profile.weights",Some(0),Why::Duplicate),("Profile.weights",Some(1),Why::Duplicate)])),
    ("D05e", |c| c.standing.parameters.push(c.standing.parameters[0].clone()), alternatives(&[("Profile.parameters",Some(0),Why::Duplicate),("Profile.parameters",Some(1),Why::Duplicate)])),
    ("D05f", |c| c.standing.families.push(c.standing.families[0].clone()), alternatives(&[("Profile.clips",Some(0),Why::Duplicate),("Profile.clips",Some(2),Why::Duplicate)])),
    ("D06a", |c| c.controller.law=other(), expect("Controller.law",None,Why::Name)),
    ("D06b", |c| c.standing.activation=other(), expect("Profile.activation",None,Why::Name)),
    ("D06c", |c| c.standing.gain=other(), expect("Profile.gain",None,Why::Name)),
    ("D06d", |c| c.standing.cap_lemma=other(), expect("Profile.lemma",None,Why::Name)),
    ("D06e", |c| {c.standing.families[0]=other();c.standing.masses[0].family=other();}, alternatives(&[("Profile.clips",Some(0),Why::Name),("Profile.masses",Some(0),Why::Name)])),
    ("D06f", |c| {rename(&mut c.standing);c.standing.masses[1].family=other();}, alternatives(&[("Profile.clips",Some(1),Why::Name),("Profile.clips.coordinates",Some(0),Why::Name),("Profile.clips.coordinates",Some(1),Why::Name),("Profile.masses",Some(1),Why::Name)])),
    ("D06g", |c| c.standing.parameters[0].name=other(), expect("Profile.parameters",Some(0),Why::Name)),
    ("D06h", |c| c.controller.rules[4].name=other(), expect("Controller.rules",Some(4),Why::Name)),
    ("D06i", |c| c.standing.thresholds[2].name=other(), expect("Profile.thresholds",Some(2),Why::Name)),
    ("D07a", |c| drop(c.controller.rules.remove(0)), expect("Controller.rules[deadband]",None,Why::Missing)),
    ("D07b", |c| drop(c.controller.rules.remove(1)), expect("Controller.rules[absolute-cap]",None,Why::Missing)),
    ("D07c", |c| drop(c.controller.rules.remove(2)), expect("Controller.rules[relative-cap]",None,Why::Missing)),
    ("D07d", |c| drop(c.controller.rules.remove(3)), expect("Controller.rules[floor]",None,Why::Missing)),
    ("D07e", |c| drop(c.controller.rules.remove(4)), expect("Controller.rules[policy]",None,Why::Missing)),
    ("D08a", |c| drop(c.standing.thresholds.remove(0)), expect("Profile.thresholds[fence]",None,Why::Missing)),
    ("D08b", |c| drop(c.standing.thresholds.remove(1)), expect("Profile.thresholds[safety]",None,Why::Missing)),
    ("D08c", |c| drop(c.standing.thresholds.remove(2)), expect("Profile.thresholds[door]",None,Why::Missing)),
    ("D09a", |c| drop(c.standing.coordinates.remove(0)), expect("Profile.clips[Opinion].coordinates[polarity]",None,Why::Missing)),
    ("D09b", |c| drop(c.standing.coordinates.remove(1)), expect("Profile.clips[Opinion].coordinates[reaction]",None,Why::Missing)),
    ("D09c", |c| extra(&mut c.standing,"Opinion","Other"), expect("Profile.clips.coordinates",Some(2),Why::Extra)),
    ("D09d", |c| extra(&mut c.standing,"Registration","reaction"), expect("Profile.clips.coordinates",Some(2),Why::Extra)),
    ("D10a", |c| c.controller.rules[0].relation=Relation::GreaterEqual, expect("Controller.rules",Some(0),Why::Relation)),
    ("D10b", |c| c.controller.rules[1].relation=Relation::GreaterEqual, expect("Controller.rules",Some(1),Why::Relation)),
    ("D10c", |c| c.controller.rules[2].relation=Relation::GreaterEqual, expect("Controller.rules",Some(2),Why::Relation)),
    ("D10d", |c| c.controller.rules[3].relation=Relation::LessEqual, expect("Controller.rules",Some(3),Why::Relation)),
    ("D10e", |c| c.controller.rules[4].relation=Relation::GreaterEqual, expect("Controller.rules",Some(4),Why::Relation)),
    ("D10f", |c| c.standing.thresholds[0].relation=Relation::GreaterEqual, expect("Profile.thresholds",Some(0),Why::Relation)),
    ("D10g", |c| c.standing.thresholds[1].relation=Relation::LessEqual, expect("Profile.thresholds",Some(1),Why::Relation)),
    ("D10h", |c| c.standing.thresholds[2].relation=Relation::LessEqual, expect("Profile.thresholds",Some(2),Why::Relation)),
    ("D10i", |c| c.present.representation.endpoint=Relation::GreaterEqual, expect("Present.representation",None,Why::Relation)),
    ("D10j", |c| c.controller.next_representation.endpoint=Relation::GreaterEqual, expect("Controller.next-representation",None,Why::Relation)),
    ("D11a", |c| c.controller.rules[0].relation=Relation::Less, expect("Controller.rules",Some(0),Why::Relation)),
    ("D11b", |c| c.controller.rules[1].relation=Relation::Less, expect("Controller.rules",Some(1),Why::Relation)),
    ("D11c", |c| c.controller.rules[2].relation=Relation::Less, expect("Controller.rules",Some(2),Why::Relation)),
    ("D11d", |c| c.controller.rules[3].relation=Relation::Greater, expect("Controller.rules",Some(3),Why::Relation)),
    ("D11e", |c| c.controller.rules[4].relation=Relation::Less, expect("Controller.rules",Some(4),Why::Relation)),
    ("D11f", |c| c.standing.thresholds[0].relation=Relation::Less, expect("Profile.thresholds",Some(0),Why::Relation)),
    ("D11g", |c| c.standing.thresholds[1].relation=Relation::Greater, expect("Profile.thresholds",Some(1),Why::Relation)),
    ("D11h", |c| c.standing.thresholds[2].relation=Relation::Greater, expect("Profile.thresholds",Some(2),Why::Relation)),
    ("D11i", |c| c.present.representation.endpoint=Relation::Less, expect("Present.representation",None,Why::Relation)),
    ("D11j", |c| c.controller.next_representation.endpoint=Relation::Less, expect("Controller.next-representation",None,Why::Relation)),
    ("D15a", |c| {c.present.price=PriceForm::RecoverFromProduct;c.present.numeraire.number=fraction("0");}, expect("Present.u",None,Why::Positive)),
    ("D15b", |c| {c.present.price=PriceForm::RecoverFromProduct;c.present.numeraire.number=fraction("-1");}, expect("Present.u",None,Why::Positive)),
    ("D16a", |c| c.controller.next_numeraire.number=fraction("0"), expect("Controller.next-u",None,Why::Positive)),
    ("D16b", |c| c.controller.next_numeraire.number=fraction("-1"), expect("Controller.next-u",None,Why::Positive)),
    ("D17", |c| supplied(c).number=fraction("4/37"), expect("Present.price",None,Why::Price)),
    ("D18", |c| {c.present.price=PriceForm::RecoverFromProduct;c.present.wall.number=fraction("2/37");}, expect("Present.w",None,Why::BelowFloor)),
    ("D19", |c| c.controller.floor.number=fraction("2/37"), expect("Controller.floor",None,Why::Floor)),
    ("D20", |c| collapse(c), expect("Frame.successor",None,Why::Successor)),
    ("D21a", |c| c.present.boundary=key(0,"1"), expect("Present.boundary",None,Why::Boundary)),
    ("D21b", |c| c.controller.next_boundary=key(0,"0"), expect("Controller.next-boundary",None,Why::Boundary)),
    ("D21c", |c| c.present.representation.boundary=key(0,"1"), expect("Present.representation.boundary",None,Why::Boundary)),
    ("D21d", |c| c.controller.next_representation.boundary=key(0,"0"), expect("Controller.next-representation.boundary",None,Why::Boundary)),
    ("D22a", |c| c.present.representation.limit.number=fraction("1/100"), expect("Present.representation.limit",None,Why::ZeroLimit)),
    ("D22b", |c| c.present.representation.limit.number=fraction("-1/100"), expect("Present.representation.limit",None,Why::ZeroLimit)),
    ("D22c", |c| c.controller.next_representation.limit.number=fraction("1/100"), expect("Controller.next-representation.limit",None,Why::ZeroLimit)),
    ("D22d", |c| c.controller.next_representation.limit.number=fraction("-1/100"), expect("Controller.next-representation.limit",None,Why::ZeroLimit)),
    ("D24a", |c| c.controller.deadband.number=fraction("1/10"), expect("Controller.deadband",None,Why::Setting)),
    ("D24b", |c| c.standing.margin.number=fraction("3/2"), expect("Profile.margin",None,Why::Setting)),
    ("D24c", |c| c.standing.rungs=vec![ratio("1",&key(0,"0")),ratio("1/2",&key(0,"0")),ratio("0",&key(0,"0"))], expect("Profile.rungs",None,Why::Setting)),
    ("D25a", |c| c.standing.rungs=vec![ratio("1",&key(0,"0"))], expect("Profile.rungs",None,Why::Setting)),
    ("D25b", |c| c.standing.rungs=vec![ratio("1",&key(0,"0")),ratio("1",&key(0,"0")),ratio("0",&key(0,"0"))], expect("Profile.rungs",None,Why::Setting)),
    ("D25c", |c| c.standing.rungs=vec![ratio("1",&key(0,"0")),ratio("0",&key(0,"0")),ratio("1/2",&key(0,"0")),ratio("0",&key(0,"0"))], expect("Profile.rungs",None,Why::Setting)),
    ("D25d", |c| c.standing.rungs=vec![ratio("1",&key(0,"0")),ratio("-1",&key(0,"0")),ratio("0",&key(0,"0"))], expect("Profile.rungs",None,Why::Setting)),
    ("D26", |c| c.controller.full_strength.number=fraction("2"), expect("Controller.full",None,Why::Setting)),
    ("D27a", |c| c.controller.absolute_cap.number=fraction("1/50"), expect("Controller.absolute-cap",None,Why::Setting)),
    ("D27b", |c| c.controller.relative_cap.number=fraction("1/5"), expect("Controller.relative-cap",None,Why::Setting)),
    ("D28a", |c| c.standing.margin.number=fraction("1"), expect("Profile.margin",None,Why::Setting)),
    ("D28b", |c| c.standing.margin.number=fraction("0"), expect("Profile.margin",None,Why::Setting)),
    ("D29a", |c| c.standing.masses[0].value.number=fraction("1/2"), expect("Profile.masses",Some(0),Why::Setting)),
    ("D29b", |c| c.standing.masses[1].value.number=fraction("-1"), expect("Profile.masses",Some(1),Why::Setting)),
    ("D30a", |c| drop(c.standing.families.remove(0)), expect("Profile.clips[Registration]",None,Why::Uncovered)),
    ("D30b", |c| {c.standing.families.pop();c.standing.coordinates.clear();}, expect("Profile.clips[Opinion]",None,Why::Uncovered)),
    ("D30c", |c| drop(c.standing.masses.remove(0)), expect("Profile.masses[Registration]",None,Why::Setting)),
    ("D30d", |c| drop(c.standing.masses.remove(1)), expect("Profile.masses[Opinion]",None,Why::Setting)),
    ("D30e", |c| c.standing.weights.clear(), alternatives(&[("Profile.masses",Some(0),Why::Uncovered),("Profile.masses",Some(1),Why::Uncovered)])),
    ("D30f", |c| c.standing.parameters.clear(), expect("Profile.parameters[e]",None,Why::Uncovered)),
    ("D30g", |c| drop(c.standing.families.pop()), expect("Profile.clips[Opinion]",None,Why::Uncovered)),
    ("D31a", |c| weight(&mut c.standing), expect("Profile.weights",Some(1),Why::Surplus)),
    ("D31b", |c| c.standing.masses[1].domain=key(5,"Y"), expect("Profile.masses",Some(1),Why::Uncovered)),
    ("D32a", |c| c.standing.weights[0].value.number=fraction("-1"), expect("Profile.weights",Some(0),Why::Setting)),
    ("D32b", |c| c.standing.self_base.number=fraction("0"), expect("Profile.self-base",None,Why::Setting)),
    ("D32c", |c| c.standing.depth.number=fraction("0"), expect("Profile.depth",None,Why::Setting)),
    // A changed member keeps its supplied position (´alg:pnfirst:priority´).
    ("D32d", |c| c.standing.depth_masses[0].number=fraction("0"), expect("Profile.depth-masses",Some(0),Why::Setting)),
    ("D32e", |c| c.standing.hop_shape[0].number=fraction("-1"), expect("Profile.shape",Some(0),Why::Setting)),
    ("D33a", |c| c.standing.weights[0].value.number=fraction("2"), expect("Profile.weights",Some(0),Why::Setting)),
    ("D33b", |c| c.standing.self_base.number=fraction("2"), expect("Profile.self-base",None,Why::Setting)),
    ("D33c", |c| c.standing.parameters[0].value.number=fraction("1/200"), expect("Profile.parameters",Some(0),Why::Setting)),
    ("D33d", |c| c.standing.hop_shape[0].number=fraction("1/2"), expect("Profile.shape",Some(0),Why::Setting)),
    ("D33e", |c| c.standing.depth_masses=vec![ratio("1/2",&key(0,"0")),ratio("1/2",&key(0,"0"))], expect("Profile.depth-masses",None,Why::Setting)),
    ("D33f", |c| c.standing.depth.number=fraction("2"), expect("Profile.depth",None,Why::Setting)),
    ("D34a", |c| c.standing.depth_masses.clear(), expect("Profile.depth-masses",None,Why::Setting)),
    ("D34b", |c| c.standing.hop_shape.clear(), expect("Profile.shape",None,Why::Setting)),
    ("D34c", |c| c.standing.depth_masses=vec![ratio("1",&key(0,"0")),ratio("0",&key(0,"0"))], expect("Profile.depth-masses",None,Why::Setting)),
    ("D34d", |c| c.standing.hop_shape=vec![ratio("1",&key(0,"0")),ratio("1",&key(0,"0"))], expect("Profile.shape",None,Why::Setting)),
    ("D35a", |c| c.standing.coordinates[0].lower.number=fraction("2"), expect("Profile.clips.coordinates.low",Some(0),Why::Setting)),
    ("D35b", |c| c.standing.coordinates[0].lower.number=fraction("-2"), expect("Profile.clips.coordinates.low",Some(0),Why::Setting)),
    ("D35c", |c| c.standing.coordinates[0].upper.number=fraction("2"), expect("Profile.clips.coordinates.high",Some(0),Why::Setting)),
    ("D35d", |c| c.standing.coordinates[1].upper.number=fraction("-2"), expect("Profile.clips.coordinates.high",Some(1),Why::Setting)),
    ("D35e", |c| c.standing.coordinates[1].lower.number=fraction("-2"), expect("Profile.clips.coordinates.low",Some(1),Why::Setting)),
    ("D35f", |c| c.standing.coordinates[1].upper.number=fraction("2"), expect("Profile.clips.coordinates.high",Some(1),Why::Setting)),
    ("D38", |c| c.standing.rungs=vec![ratio("1",&key(0,"0")),ratio("1/2",&key(0,"0"))], expect("Profile.rungs",Some(1),Why::Setting)),
    ("D39a", |c| c.controller.absolute_cap.number=fraction("-1"), expect("Controller.absolute-cap",None,Why::Setting)),
    ("D39b", |c| c.controller.relative_cap.number=fraction("-1"), expect("Controller.relative-cap",None,Why::Setting)),
    ("D39c", |c| c.controller.deadband.number=fraction("-1"), expect("Controller.deadband",None,Why::Setting)),
    ("D40a", |c| c.present.representation.limit.number=fraction("-0"), expect("Present.representation.limit",None,Why::Spelling)),
    ("D40b", |c| {sound::change(c,"V7");c.present.representation.limit.number=fraction("-0");}, expect("Present.representation.limit",None,Why::Spelling)),
    ("D40c", |c| c.controller.next_representation.limit.number=fraction("-0"), expect("Controller.next-representation.limit",None,Why::Spelling)),
    ("D40d", |c| {sound::change(c,"V8");c.controller.next_representation.limit.number=fraction("-0");}, expect("Controller.next-representation.limit",None,Why::Spelling)),
    ("D41a", |c| announce(c,"3/37",Quantity::AmountPerAct(key(7,"U"))), expect("Controller.policy",None,Why::Quantity)),
    ("D41b", |c| announce(c,"03/37",Quantity::Ratio), expect("Controller.policy",None,Why::Spelling)),
    ("D42", |c| {c.present.numeraire.number=fraction("0");supplied(c).number=fraction("0");}, expect("Present.u",None,Why::Positive)),
    ("D43a", |c| {c.standing.families.push(other());c.standing.masses.push(Mass{family:other(),domain:key(5,"X"),value:ratio("1",&key(0,"0"))});}, alternatives(&[("Profile.clips",Some(2),Why::Name),("Profile.masses",Some(2),Why::Name)])),
    ("D43b", |c| c.controller.rules.push(unknown_rule()), expect("Controller.rules",Some(5),Why::Name)),
    ("D43c", |c| c.standing.thresholds.push(unknown_rule()), expect("Profile.thresholds",Some(3),Why::Name)),
    ("D43d", |c| c.standing.parameters.push(Named{name:other(),value:ratio("1",&key(0,"0"))}), expect("Profile.parameters",Some(1),Why::Name)),
    ("D44a", |c| split(&mut c.standing,1,true), alternatives(&[("Profile.masses",Some(1),Why::Setting),("Profile.masses",Some(2),Why::Setting),("Profile.masses[Opinion]",None,Why::Setting)])),
    ("D44b", |c| split(&mut c.standing,0,true), alternatives(&[("Profile.masses",Some(0),Why::Setting),("Profile.masses",Some(1),Why::Setting),("Profile.masses[Registration]",None,Why::Setting)])),
    ("D44c", |c| split(&mut c.standing,1,false), alternatives(&[("Profile.masses",Some(1),Why::Setting),("Profile.masses",Some(2),Why::Setting),("Profile.masses[Opinion]",None,Why::Setting)])),
    ("D44d", |c| split(&mut c.standing,0,false), alternatives(&[("Profile.masses",Some(0),Why::Setting),("Profile.masses",Some(2),Why::Setting),("Profile.masses[Registration]",None,Why::Setting)])),
    ("D46",|c|supplied(c).number=wide_denominator(),expect("Present.price",None,Why::Price)),
    ("D47a", |c| {present(c);}, expect("Present.representation",None,Why::Form)),
    ("D47b", |c| {successor(c);}, expect("Controller.next-representation",None,Why::Form)),
    // A misplaced kind inside a grid is found before the grid is refused (´tab:pnfirst:priority´).
    ("D48a", |c| present(c).origin.boundary.tag=1, expect("Present.representation.origin",None,Why::KnownKind)),
    ("D48b", |c| present(c).quantum.vintage.tag=1, expect("Present.representation.quantum",None,Why::KnownKind)),
    ("D48c", |c| present(c).selection.tag=1, expect("Present.representation.selection",None,Why::KnownKind)),
    ("D48d", |c| present(c).tie.tag=1, expect("Present.representation.tie",None,Why::KnownKind)),
    ("D48e", |c| successor(c).origin.boundary.tag=1, expect("Controller.next-representation.origin",None,Why::KnownKind)),
    ("D48f", |c| successor(c).quantum.vintage.tag=1, expect("Controller.next-representation.quantum",None,Why::KnownKind)),
    ("D48g", |c| successor(c).selection.tag=1, expect("Controller.next-representation.selection",None,Why::KnownKind)),
    ("D48h", |c| successor(c).tie.tag=1, expect("Controller.next-representation.tie",None,Why::KnownKind)),
    ("D45", |c| {*c=sound::variant("V15").0;c.standing.weights[1].value.number=fraction("2");}, expect("Profile.weights",Some(1),Why::Setting)),
    ("Z01a", |c| c.controller.rules[0].name=other(), expect("Controller.rules",Some(0),Why::Name)),
    ("Z01b", |c| c.controller.rules[1].name=other(), expect("Controller.rules",Some(1),Why::Name)),
    ("Z01c", |c| c.controller.rules[2].name=other(), expect("Controller.rules",Some(2),Why::Name)),
    ("Z01d", |c| c.controller.rules[3].name=other(), expect("Controller.rules",Some(3),Why::Name)),
    // Locate the named key in supplied order (´dec:pnfirst:order´), before sorting.
    ("Z01e", |c| c.standing.thresholds[0].name=other(), expect("Profile.thresholds",Some(0),Why::Name)),
    ("Z01f", |c| c.standing.thresholds[1].name=other(), expect("Profile.thresholds",Some(1),Why::Name)),
    ("Z02a", |c| c.standing.families[0]=other(), expect("Profile.clips",Some(0),Why::Name)),
    ("Z02b", |c| rename(&mut c.standing), alternatives(&[("Profile.clips",Some(1),Why::Name),("Profile.clips.coordinates",Some(0),Why::Name),("Profile.clips.coordinates",Some(1),Why::Name)])),
    ("Z02c", |c| c.standing.masses[0].family=other(), expect("Profile.masses",Some(0),Why::Name)),
    ("Z02d", |c| c.standing.masses[1].family=other(), expect("Profile.masses",Some(1),Why::Name)),
    ("Z03a", |c| c.standing.coordinates[0].name=other(), alternatives(&[("Profile.clips[Opinion].coordinates[polarity]",None,Why::Missing),("Profile.clips.coordinates",Some(0),Why::Extra)])),
    ("Z03b", |c| c.standing.coordinates[1].name=other(), alternatives(&[("Profile.clips[Opinion].coordinates[reaction]",None,Why::Missing),("Profile.clips.coordinates",Some(1),Why::Extra)])),
    ("Z04a", |c| c.controller.rules.push(c.controller.rules[0].clone()), alternatives(&[("Controller.rules",Some(0),Why::Duplicate),("Controller.rules",Some(5),Why::Duplicate)])),
    ("Z04b", |c| c.controller.rules.push(c.controller.rules[1].clone()), alternatives(&[("Controller.rules",Some(1),Why::Duplicate),("Controller.rules",Some(5),Why::Duplicate)])),
    ("Z04c", |c| c.controller.rules.push(c.controller.rules[2].clone()), alternatives(&[("Controller.rules",Some(2),Why::Duplicate),("Controller.rules",Some(5),Why::Duplicate)])),
    ("Z04d", |c| c.controller.rules.push(c.controller.rules[3].clone()), alternatives(&[("Controller.rules",Some(3),Why::Duplicate),("Controller.rules",Some(5),Why::Duplicate)])),
    ("Z04e", |c| c.standing.thresholds.push(c.standing.thresholds[0].clone()), alternatives(&[("Profile.thresholds",Some(0),Why::Duplicate),("Profile.thresholds",Some(3),Why::Duplicate)])),
    ("Z04f", |c| c.standing.thresholds.push(c.standing.thresholds[2].clone()), alternatives(&[("Profile.thresholds",Some(2),Why::Duplicate),("Profile.thresholds",Some(3),Why::Duplicate)])),
    ("Z04g", |c| c.standing.families.push(c.standing.families[1].clone()), alternatives(&[("Profile.clips",Some(1),Why::Duplicate),("Profile.clips",Some(2),Why::Duplicate)])),
    ("Z04h", |c| c.standing.coordinates.push(c.standing.coordinates[0].clone()), alternatives(&[("Profile.clips.coordinates",Some(0),Why::Duplicate),("Profile.clips.coordinates",Some(2),Why::Duplicate)])),
    ("Z04i", |c| c.standing.masses.push(c.standing.masses[1].clone()), alternatives(&[("Profile.masses",Some(1),Why::Duplicate),("Profile.masses",Some(2),Why::Duplicate)])),
    ("Z06a", |c| {sound::change(c,"V7");c.present.representation.limit.number=fraction("1/100");}, expect("Present.representation.limit",None,Why::ZeroLimit)),
    ("Z06b", |c| {sound::change(c,"V8");c.controller.next_representation.limit.number=fraction("1/100");}, expect("Controller.next-representation.limit",None,Why::ZeroLimit)),
    ("Z12a", |c| {sound::change(c,"V7");c.present.representation.unit=key(7,"V");}, expect("Present.representation.unit",None,Why::Unit)),
    ("Z12b", |c| {sound::change(c,"V8");c.controller.next_representation.unit=key(7,"V");}, expect("Controller.next-representation.unit",None,Why::Unit)),
    ("Z07a", |c| {announce(c,"3/37",Quantity::Ratio);policy(c).boundary=key(0,"0");}, expect("Controller.policy",None,Why::Use)),
    ("Z07b", |c| {announce(c,"3/37",Quantity::Ratio);policy(c).vintage=key(0,"0");}, expect("Controller.policy",None,Why::Vintage)),
    ("Z10", |c| c.standing.parameters[0].value.number=fraction("0"), expect("Profile.parameters",Some(0),Why::Setting)),
    ("Z13a", |c| c.standing.coordinates[0].family=other(), expect("Profile.clips.coordinates",Some(0),Why::Name)),
    ("Z13b", |c| c.standing.coordinates[1].family=other(), expect("Profile.clips.coordinates",Some(1),Why::Name)),
];

/// Claim: An unsupported setting and a contradiction have different results.
/// Evidence: Each change spoils one offered declaration while the copy follows (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-declarations´
/// ´test:unit:cases-declarations´
#[test]
fn cases_declarations() {
    let mut runs = Runs::default();
    for &(id, change, want) in DECLARATIONS {
        let mut c = None;
        runs.row(&format!("{id} input"), || {
            let mut caller = base();
            change(&mut caller);
            c = Some(caller);
        });
        if let Some(caller) = c {
            matched(&mut runs, id, &caller, want);
        }
    }
    runs.finish();
}
