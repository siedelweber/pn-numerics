//! Copy faults and independent containment (´dec:pnfirst:order´).
use super::*;

fn other() -> Key {
    key(7, "Other")
}
fn rename(c: &mut Causes) {
    for mass in &mut c.standing_rules.masses {
        mass.domain = key(5, "x");
    }
    c.standing_rules.weights[0].name = key(5, "x");
}
fn rung(r: &mut Record) -> &mut Value {
    &mut r.attempts[0].rung
}
fn support(r: &mut Record) -> &mut RangeSupport {
    let Support::Range(support) = &mut r.attempts[0].support else {
        panic!("one shared subject")
    };
    support
}
pub(super) fn repeat(r: &mut Record) {
    r.attempts.push(r.attempts[0].clone());
}
fn extra(r: &mut Record) {
    let mut second = r.attempts[0].clone();
    second.rung.number = fraction("0");
    sound::change_record(r, "V21");
    r.attempts.push(second);
}
type Evidence = (&'static str, fn(&mut Causes, &mut Record), Expect);
#[rustfmt::skip]
const SUITE:&[Evidence]=&[
    ("R01a", |_,r|r.math=other(), expect("record.math",None,Why::Edition)),
    ("R01b", |_,r|r.form=other(), expect("record.form",None,Why::Edition)),
    ("R01c", |_,r|r.causes.0.frame.math=other(), expect("record.causes.frame.math",None,Why::Copy)),
    ("R01d", |_,r|r.causes.0.frame.form=other(), expect("record.causes.frame.form",None,Why::Copy)),
    ("R02a", |_,r|r.causes.0.frame.interpretation=key(7,"i"), expect("record.causes.frame.interpretation",None,Why::Copy)),
    ("R02b", |_,r|r.causes.0.standing_rules.identity=key(7,"p"), expect("record.causes.standing_rules.identity",None,Why::Copy)),
    ("R02c", |_,r|fields::unit(&mut r.causes.0,"V"), alternatives(&[("record.causes.frame.unit",None,Why::Copy),("record.causes.present.numeraire",None,Why::Copy),("record.causes.present.price",None,Why::Copy),("record.causes.present.representation.unit",None,Why::Copy),("record.causes.present.representation.limit",None,Why::Copy),("record.causes.controller.next_numeraire",None,Why::Copy),("record.causes.controller.next_representation.unit",None,Why::Copy),("record.causes.controller.next_representation.limit",None,Why::Copy)])),
    ("R03", |_,r|r.causes.0.present.wall.vintage=key(0,"1"), expect("record.causes.present.wall",None,Why::Copy)),
    ("R04", |_,r|r.causes.0.present.wall.number=fraction("1/10"), expect("record.causes.present.wall",None,Why::Copy)),
    ("R05a", |_,r|sound::change(&mut r.causes.0,"V15"), alternatives(&[("record.causes.standing_rules.masses",Some(1),Why::Copy),("record.causes.standing_rules.weights",Some(1),Why::Copy)])),
    ("R05b", |_,r|sound::change(&mut r.causes.0,"V6"), expect("record.causes.present.price",None,Why::Copy)),
    ("R05c", |_,r|sound::change(&mut r.causes.0,"V3"), expect("record.causes.controller.next_policy",None,Why::Copy)),
    ("R06", |_,r|r.attempts.clear(), expect("record.attempts",Some(0),Why::Absent)),
    ("R07", |_,r|repeat(r), expect("record.attempts",Some(1),Why::Repeated)),
    ("R08a", |_,r|r.attempts[0].rung.number=fraction("0"), expect("record.attempts.rung",Some(0),Why::AttemptRung)),
    ("R08b", |_,r|r.attempts[0].rung.number=fraction("1/2"), expect("record.attempts.rung",Some(0),Why::AttemptRung)),
    ("R08c", |_,r|r.attempts[0].rung.number=fraction("2"), expect("record.attempts.rung",Some(0),Why::AttemptRung)),
    ("R09", |_,r|sound::range(r,"2","1"), expect("record.attempts.support",Some(0),Why::AttemptOrder)),
    ("R10a", |_,r|sound::range(r,"1","2"), expect("record.attempts.support",Some(0),Why::Support)),
    ("R10b", |_,r|sound::range(r,"-2","-1"), expect("record.attempts.support",Some(0),Why::Support)),
    ("R10c", |_,r|r.attempts[0].support=exact(ratio("1",&key(0,"0"))), expect("record.attempts.support",Some(0),Why::Support)),
    ("R13 rung quantity", |_,r|rung(r).quantity=Quantity::Count, expect("record.attempts.rung",Some(0),Why::AttemptQuantity)),
    ("R13 rung use", |_,r|rung(r).boundary=key(0,"1"), expect("record.attempts.rung",Some(0),Why::AttemptUse)),
    ("R14 rung use 1", |_,r|rung(r).boundary.tag=1, expect("record.attempts.rung",Some(0),Why::KnownKind)),
    ("R14 rung use 9", |_,r|rung(r).boundary.tag=9, expect("record.attempts.rung",Some(0),Why::UnknownKind)),
    ("R13 rung vintage", |_,r|rung(r).vintage=key(0,"1"), expect("record.attempts.rung",Some(0),Why::AttemptVintage)),
    ("R14 rung vintage 1", |_,r|rung(r).vintage.tag=1, expect("record.attempts.rung",Some(0),Why::KnownKind)),
    ("R14 rung vintage 9", |_,r|rung(r).vintage.tag=9, expect("record.attempts.rung",Some(0),Why::UnknownKind)),
    ("R13 support quantity", |_,r|support(r).quantity=Quantity::Count, expect("record.attempts.support",Some(0),Why::AttemptQuantity)),
    ("R13 support use", |_,r|support(r).boundary=key(0,"1"), expect("record.attempts.support",Some(0),Why::AttemptUse)),
    ("R14 support use 1", |_,r|support(r).boundary.tag=1, expect("record.attempts.support",Some(0),Why::KnownKind)),
    ("R14 support use 9", |_,r|support(r).boundary.tag=9, expect("record.attempts.support",Some(0),Why::UnknownKind)),
    ("R13 support vintage", |_,r|support(r).vintage=key(0,"1"), expect("record.attempts.support",Some(0),Why::AttemptVintage)),
    ("R14 support vintage 1", |_,r|support(r).vintage.tag=1, expect("record.attempts.support",Some(0),Why::KnownKind)),
    ("R14 support vintage 9", |_,r|support(r).vintage.tag=9, expect("record.attempts.support",Some(0),Why::UnknownKind)),
    ("R15", |_,r|extra(r), expect("record.attempts",Some(1),Why::Repeated)),
    ("R16", |_,r|r.causes.0.standing_rules.rungs.reverse(), alternatives(&[("record.causes.standing_rules.rungs",Some(0),Why::Copy),("record.causes.standing_rules.rungs",Some(1),Why::Copy)])),
    ("R17 math 1", |_,r|r.math.tag=1, expect("record.math",None,Why::Edition)),
    ("R17 math 9", |_,r|r.math.tag=9, expect("record.math",None,Why::Edition)),
    ("R17 form 1", |_,r|r.form.tag=1, expect("record.form",None,Why::Edition)),
    ("R17 form 9", |_,r|r.form.tag=9, expect("record.form",None,Why::Edition)),
    ("R18", |_,r|r.causes.0.frame.interpretation.bytes.push(0), expect("record.causes.frame.interpretation",None,Why::Copy)),
    ("R19", |_,r|policy(&mut r.causes.0).vintage=key(0,"0"), expect("record.causes.controller.next_policy",None,Why::Copy)),
    ("L13 vintage", |_,r|{sound::change_record(r,"V18");r.causes.0.standing_rules.masses[1].value.vintage=key(0,"1");}, expect("record.causes.standing_rules.masses",Some(1),Why::Copy)),
    ("Z08a", |_,r|sound::change(&mut r.causes.0,"V10"), alternatives(&[("record.causes.present.price",None,Why::Copy),("record.causes.present.representation",None,Why::Copy),("record.causes.present.representation.limit",None,Why::Copy),("record.causes.controller.next_representation",None,Why::Copy),("record.causes.controller.next_representation.limit",None,Why::Copy)])),
    ("Z08b", |_,r|sound::change(&mut r.causes.0,"V7"), alternatives(&[("record.causes.present.representation",None,Why::Copy),("record.causes.present.representation.limit",None,Why::Copy)])),
    ("Z08c", |_,r|sound::change(&mut r.causes.0,"V8"), alternatives(&[("record.causes.controller.next_representation",None,Why::Copy),("record.causes.controller.next_representation.limit",None,Why::Copy)])),
    ("Z08d", |_,r|sound::change(&mut r.causes.0,"V9"), alternatives(&[("record.causes.present.representation",None,Why::Copy),("record.causes.present.representation.limit",None,Why::Copy),("record.causes.controller.next_representation",None,Why::Copy),("record.causes.controller.next_representation.limit",None,Why::Copy)])),
    ("Z09", |_,r|rename(&mut r.causes.0), alternatives(&[("record.causes.standing_rules.masses",Some(0),Why::Copy),("record.causes.standing_rules.masses",Some(1),Why::Copy),("record.causes.standing_rules.weights",Some(0),Why::Copy)])),
    ("R20a", |_,r|r.causes.0.standing_rules.margin.number=fraction("3/2"), expect("record.causes.standing_rules.margin",None,Why::Copy)),
    ("R20b", |c,_|c.standing_rules.margin.number=fraction("3/2"), expect("record.causes.standing_rules.margin",None,Why::Copy)),
    ("R21", |_,r|r.causes.0.controller.law=other(), expect("record.causes.controller.law",None,Why::Copy)),
    ("R22", |_,r|r.causes.0.controller.rules.push(r.causes.0.controller.rules[4].clone()), expect("record.causes.controller.rules",Some(5),Why::Copy)),
    ("R23", |_,r|r.causes.0.frame.current.tag=9, expect("record.causes.frame.current",None,Why::Copy)),
    ("R24a", |_,r|r.causes.0.controller.rules[0].relation=Relation::Less, expect("record.causes.controller.rules",Some(0),Why::Copy)),
    ("R24b", |_,r|r.causes.0.controller.rules[1].relation=Relation::Less, expect("record.causes.controller.rules",Some(1),Why::Copy)),
    ("R24c", |_,r|r.causes.0.controller.rules[2].relation=Relation::Less, expect("record.causes.controller.rules",Some(2),Why::Copy)),
    ("R24d", |_,r|r.causes.0.controller.rules[4].relation=Relation::Less, expect("record.causes.controller.rules",Some(4),Why::Copy)),
    ("R24e", |_,r|r.causes.0.controller.rules[3].relation=Relation::Greater, expect("record.causes.controller.rules",Some(3),Why::Copy)),
    ("R24f", |_,r|r.causes.0.standing_rules.thresholds[0].relation=Relation::Less, expect("record.causes.standing_rules.thresholds",Some(0),Why::Copy)),
    ("R24g", |_,r|r.causes.0.standing_rules.thresholds[1].relation=Relation::Greater, expect("record.causes.standing_rules.thresholds",Some(1),Why::Copy)),
    ("R24h", |_,r|r.causes.0.standing_rules.thresholds[2].relation=Relation::Greater, expect("record.causes.standing_rules.thresholds",Some(2),Why::Copy)),
    ("R25a", |_,r|r.causes.0.present.representation.metric=Metric::Wall, expect("record.causes.present.representation",None,Why::Copy)),
    ("R25b", |_,r|r.causes.0.controller.next_representation.metric=Metric::Wall, expect("record.causes.controller.next_representation",None,Why::Copy)),
    ("R26", |_,r|drop(r.causes.0.controller.rules.remove(2)), expect("record.causes.controller.rules",Some(2),Why::Copy)),
    ("R27", |_,r|{drop(r.causes.0.controller.rules.remove(2));r.causes.0.standing_rules.thresholds.push(Rule{name:key(7,"zz"),relation:Relation::LessEqual});}, alternatives(&[("record.causes.controller.rules",Some(2),Why::Copy),("record.causes.standing_rules.thresholds",Some(3),Why::Copy)])),
];

/// Claim: Attempt shape, exclusion and association are separate decisions.
/// Evidence: One projection changes while the producer still receives its caller (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-record´
/// ´test:unit:cases-record´
#[test]
fn cases_record() {
    let mut runs = Runs::default();
    for &(id, change, want) in SUITE {
        let (mut c, mut r) = sound::variant(if id == "R19" { "V3" } else { "B" });
        change(&mut c, &mut r);
        let producer = if id == "R20b" {
            expect("standing_rules.margin", None, Why::Setting)
        } else {
            delivered()
        };
        pair(&mut runs, id, &c, &r, producer, want);
    }
    runs.finish();
}

fn literal(runs: &mut Runs, id: &str, text: &str, large: bool) {
    let (mut c, _) = sound::variant("V6");
    c.present.wall.number = fraction(text);
    matched(
        runs,
        &format!("{id} wall"),
        &c,
        expect("present.wall", None, if large { Why::Size } else { Why::Spelling }),
    );
    let c = base();
    for field in [
        "record.attempts.rung",
        "record.attempts.support",
        "record.attempts.support.lower",
        "record.attempts.support.upper",
    ] {
        if large && field.ends_with("rung") {
            continue;
        }
        let mut r = record(&c);
        match field {
            "record.attempts.rung" => rung(&mut r).number = fraction(text),
            "record.attempts.support" => r.attempts[0].support = exact(ratio(text, &key(0, "0"))),
            "record.attempts.support.lower" if large => sound::range(&mut r, &format!("-{}", &text[..2470]), "0"),
            "record.attempts.support.lower" => sound::range(&mut r, text, "3"),
            _ => sound::range(&mut r, if large { "0" } else { "-3" }, text),
        }
        pair(
            runs,
            &format!("{id} {field}"),
            &c,
            &r,
            delivered(),
            expect(field, Some(0), if large { Why::AttemptSize } else { Why::AttemptSpelling }),
        );
    }
}

/// Claim: Malformed evidence differs from a malformed request.
/// Evidence: Each literal is offered at independent positions with canonically typed neighbours (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-public-numbers´
/// ´test:unit:cases-public-numbers´
#[test]
fn cases_public_numbers() {
    let mut runs = Runs::default();
    for (id, text) in [
        ("N13", "2/2"),
        ("N14", "01"),
        ("N15", "+1"),
        ("N16", "-0"),
        ("N17", "1/0"),
        ("N18", "1e200"),
        ("N19", "١"),
        ("N20", "1/1"),
        ("N21", "1/-2"),
        ("N22", "0/2"),
        ("N23", "1/02"),
    ] {
        literal(&mut runs, id, text, false);
    }
    literal(&mut runs, "N24", &format!("1{}", "0".repeat(2470)), true);
    runs.finish();
}
