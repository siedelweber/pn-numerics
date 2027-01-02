//! First decisive part under competing changes (´alg:pnfirst:priority´).
use super::*;

const ENDPOINT: Expect = expect("present.representation", None, Why::Relation);
const NO_WEIGHT: Expect = verdict::alternatives(&[
    ("standing_rules.masses", Some(0), Why::Uncovered),
    ("standing_rules.masses", Some(1), Why::Uncovered),
]);
const EDITION: Expect = expect("frame.math", None, Why::Edition);
const KIND: Expect = expect("frame.current", None, Why::KnownKind);
const FORM: Expect = expect("record.form", None, Why::Edition);
pub(super) const NAME: Expect = expect("standing_rules.activation", None, Why::Name);
pub(super) const MISSING: Expect = expect("standing_rules.thresholds[door]", None, Why::Missing);
const MARGIN: Expect = expect("standing_rules.margin", None, Why::Range);
const PRICE: Expect = expect("present.price", None, Why::Price);

pub(super) fn combined(level: u8) -> Causes {
    let (mut c, _) = sound::variant("V6");
    if level <= 1 {
        c.frame.math = key(7, "Other");
    }
    if level <= 2 {
        c.frame.current.tag = 1;
    }
    if level <= 3 {
        c.standing_rules.activation = key(7, "Other");
    }
    if level <= 4 {
        c.present.wall.number = fraction("2/2");
    }
    c
}
pub(super) fn missing() -> Causes {
    let mut c = base();
    c.standing_rules.thresholds.remove(2);
    c
}
fn margin(c: &mut Causes) {
    c.standing_rules.margin.number = fraction("1");
}

// The reduced product 3/(37d) would need 4098 bits. Both representations come first.
fn tiny_u(c: &mut Causes) {
    c.present.numeraire.number = wide_denominator();
}
const LIMIT: Expect = expect("present.representation.limit", None, Why::ZeroLimit);
const DATE: Expect = expect("controller.next_representation.boundary", None, Why::Boundary);
const UNIT: Expect = expect("controller.next_representation.unit", None, Why::Unit);
const EMPTY_SUM: Expect = expect("standing_rules.masses[Opinion]", None, Why::Range);
const WORD: Expect = expect("present.wall", None, Why::Spelling);
const LONG: Expect = expect("present.wall", None, Why::Size);
const TWICE: Expect = alternatives(&[
    ("standing_rules.families", Some(0), Why::Duplicate),
    ("standing_rules.families", Some(2), Why::Duplicate),
]);
type Priority = (&'static str, fn(&mut Causes), fn(&mut Record), Expect, Expect);
#[rustfmt::skip]
const PRIORITY:&[Priority]=&[
("Q6",|c|{*c=combined(2);c.frame.current.tag=9;},|_|{},expect("frame.current",None,Why::UnknownKind),expect("frame.current",None,Why::UnknownKind)),
("Q7",|c|c.frame.math=key(7,"Other"),|r|r.form=key(7,"Other"),EDITION,EDITION),
("Q8",|c|c.frame.current.tag=1,|r|r.form=key(7,"Other"),KIND,FORM),
("Q9",|c|*c=missing(),|r|r.causes.0.controller.rules.push(r.causes.0.controller.rules[4].clone()),MISSING,MISSING),
("Q10",margin,|r|r.form=key(7,"Other"),MARGIN,FORM),
("Q11",|c|drop(c.standing_rules.coordinates.remove(1)),|r|sound::range(r,"1","2"),expect("standing_rules.coordinates[Opinion,reaction]",None,Why::Missing),expect("standing_rules.coordinates[Opinion,reaction]",None,Why::Missing)),
("Q12",|c|supplied(c).number=fraction("4/37"),evidence::repeat,PRICE,PRICE),
("Q14",|c|supplied(c).number=fraction("4/37"),|r|r.causes.0.controller.law=key(7,"Other"),PRICE,expect("record.causes.controller.law",None,Why::Copy)),
("Q15",|c|{margin(c);c.present.policy.number=fraction("1/20");},|_|{},MARGIN,MARGIN),
("Q16",|c|{margin(c);c.standing_rules.hop_shape[0].number=fraction("2/2");},|_|{},expect("standing_rules.hop_shape",Some(0),Why::Spelling),expect("standing_rules.hop_shape",Some(0),Why::Spelling)),
("Q17",|c|{margin(c);c.controller.deadband.vintage=key(0,"1");},|_|{},expect("controller.deadband",None,Why::Vintage),expect("controller.deadband",None,Why::Vintage)),
("Q22",|c|{*c=sound::variant("V15").0;drop(c.standing_rules.masses.pop());},|_|{},EMPTY_SUM,EMPTY_SUM),
("Q23",|c|{drop(c.standing_rules.families.remove(0));c.present.wall.number=fraction("2/2");},|_|{},WORD,WORD),
("Q24",|c|{drop(c.standing_rules.families.remove(0));c.present.wall.number=fraction(&"7".repeat(2471));},|_|{},LONG,LONG),
("Q25",|c|{supplied(c).number=fraction("4/37");c.standing_rules.weights.clear();},|_|{},NO_WEIGHT,NO_WEIGHT),
("Q26",|c|{margin(c);supplied(c).number=fraction("4/37");},|_|{},PRICE,PRICE),
("Q28",|c|{drop(c.standing_rules.masses.remove(0));c.standing_rules.weights.clear();},|_|{},expect("standing_rules.masses",Some(0),Why::Uncovered),expect("standing_rules.masses",Some(0),Why::Uncovered)),
("Q29",|c|{tiny_u(c);c.present.representation.limit.number=fraction("1/100");},|_|{},LIMIT,LIMIT),
("Q30",|c|{tiny_u(c);c.controller.next_representation.boundary=key(0,"0");},|_|{},DATE,DATE),
("Q31",|c|{tiny_u(c);c.controller.next_representation.unit=key(7,"V");},|_|{},UNIT,UNIT),
("Q27",|c|{c.standing_rules.families.push(c.standing_rules.families[0].clone());c.standing_rules.activation=key(7,"Other");},|_|{},TWICE,TWICE),
("Q21",|c|{c.controller.deadband.number=fraction("1/10");c.standing_rules.weights.clear();},|_|{},NO_WEIGHT,NO_WEIGHT),
("Q20",|c|{c.frame.math=key(7,"Other");c.frame.form.tag=1;},|_|{},EDITION,EDITION),
("Q19",|c|{c.present.representation.relation=Relation::Less;c.present.wall.number=fraction("2/2");},|_|{},ENDPOINT,ENDPOINT),
("Q18",|c|{*c=missing();c.standing_rules.activation=key(7,"Other");},|_|{},NAME,NAME),
];

/// Claim: The first decisive error wins.
/// Evidence: Restoring one prerequisite at a time separates the opening, headers, shape and settings. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-priority´
/// ´test:unit:cases-priority´
#[test]
fn cases_priority() {
    let mut runs = Runs::default();
    for (id, level, want) in [
        ("Q1", 1, EDITION),
        ("Q2", 2, KIND),
        ("Q3", 3, NAME),
        ("Q4", 4, expect("present.wall", None, Why::Spelling)),
        ("Q5", 5, delivered()),
    ] {
        matched(&mut runs, id, &combined(level), want);
    }
    for &(id, change, copy, first, second) in PRIORITY {
        let mut c = base();
        change(&mut c);
        let mut r = record(&c);
        copy(&mut r);
        pair(&mut runs, id, &c, &r, first, second);
    }
    runs.finish();
}

pub(super) const BARRIER: Expect = expect("controller.next_policy", None, Why::NextPolicy);
const REJECT: Expect = expect("present.policy", None, Why::Gate);
const EXTRA: Expect = expect("record.attempts", Some(1), Why::Repeated);

pub(super) fn announcement() -> Causes {
    let mut c = base();
    declarations::announce(&mut c, "1/20", Quantity::Ratio);
    c
}

/// Claim: A failed current gate takes priority over delivery.
/// Evidence: Independent policy and hold edges interact with duplicate evidence. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-gates´
/// ´test:unit:cases-gates´
#[test]
fn cases_gates() {
    let mut runs = Runs::default();
    for (id, wall, policy, announce, duplicate, first, second) in [
        ("G1", "3/37", "1/2", true, false, BARRIER, BARRIER),
        ("G2", "1/10", "1/2", false, false, delivered(), delivered()),
        ("G3", "3/37", "1/20", false, false, REJECT, REJECT),
        ("G4", "1/10", "3/37", false, false, REJECT, REJECT),
        ("G5", "1/10", "1/2", false, true, delivered(), EXTRA),
        ("G6", "1/10", "3/37", false, true, REJECT, EXTRA),
        ("G7", "3/37", "1/20", true, false, REJECT, REJECT),
        ("G8", "61/703", "1/2", false, false, delivered(), delivered()),
    ] {
        let mut c = if announce { announcement() } else { base() };
        sound::set_price(&mut c, wall);
        c.present.policy.number = fraction(policy);
        let mut r = record(&c);
        if duplicate {
            evidence::repeat(&mut r);
        }
        pair(&mut runs, id, &c, &r, first, second);
    }
    let (mut c, mut r) = sound::variant("V21");
    c.present.policy.number = fraction("1/20");
    r.causes.0.present.policy.number = fraction("1/20");
    pair(&mut runs, "V26", &c, &r, REJECT, REJECT);
    runs.finish();
}
