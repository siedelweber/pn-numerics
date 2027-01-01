//! A remembered inability loses to a proved defect in its pass (´rule:pnfirst:competing´).
use super::*;
use Shown::{Both, One, Positions};
use Why::*;

const UNKNOWN: Expect = expect("frame.current", None, UnknownKind);
const WALL: Expect = expect("present.wall", None, Size);
const MARGIN: Expect = expect("standing_rules.margin", None, Vintage);
const DATE: Expect = expect("present.wall", None, Vintage);
const SHAPE: Expect = expect("standing_rules.hop_shape", Some(0), Spelling);
const RUNG: Expect = expect("record.attempts.rung", Some(0), AttemptRung);
const LOW: Expect = expect("record.attempts.support.lower", Some(0), AttemptSize);

fn unknown(c: &mut Causes) {
    c.frame.current.tag = 9;
}

fn huge(c: &mut Causes) {
    c.present.wall.number = fraction(&"1".repeat(2471));
}

fn capacity(c: &mut Causes) {
    c.present.capacity.number = fraction("18446744073709551616");
}

fn interval(r: &mut Record, high: &str) {
    sound::range(r, &format!("-1{}", "0".repeat(2470)), high);
}

type Edit = (&'static str, fn(&mut Causes), Expect);

#[rustfmt::skip]
const BOTH: &[Edit] = &[
    ("E1", |c| { unknown(c); c.frame.successor.tag = 1; }, expect("frame.successor", None, KnownKind)),
    ("J15", unknown, UNKNOWN),
    ("E2", |c| { huge(c); c.standing_rules.margin.vintage = key(0, "1"); }, MARGIN),
    ("J16", huge, WALL),
    ("E3", |c| { unknown(c); c.controller.rules.push(c.controller.rules[4].clone()); },
        alternatives(&[("controller.rules", Some(4), Duplicate), ("controller.rules", Some(5), Duplicate)])),
    ("E4", |c| { c.present.wall.boundary.tag = 9; c.present.wall.vintage.tag = 1; }, expect("present.wall", None, KnownKind)),
    ("E5", |c| c.present.wall.boundary.tag = 9, expect("present.wall", None, UnknownKind)),
    ("E6", |c| { huge(c); c.present.wall.vintage = key(0, "1"); }, DATE),
    ("E7", |c| { huge(c); c.standing_rules.hop_shape[0].number = fraction("2/2"); }, SHAPE),
    ("E8", |c| { c.present.wall.number = fraction(&"1".repeat(1300)); c.present.wall.vintage = key(0, "1"); }, DATE),
    ("E9", |c| { c.present.wall.number = fraction(&"1".repeat(1300)); c.standing_rules.hop_shape[0].number = fraction("2/2"); }, SHAPE),
    ("E10", |c| c.present.wall.number = fraction(&"1".repeat(1300)), WALL),
    ("E11", |c| { capacity(c); c.standing_rules.margin.vintage = key(0, "1"); }, MARGIN),
    ("E12", capacity, expect("present.capacity", None, Size)),
    ("E15", |c| c.present.wall.number = fraction(&format!("0{}", "1".repeat(2470))), expect("present.wall", None, Spelling)),
    ("E18", |c| c.present.wall.number = fraction(&format!("{}/4", "2".repeat(1300))), WALL),
];

type Replay = (&'static str, fn(&mut Record), Expect);

#[rustfmt::skip]
const COPY: &[Replay] = &[
    ("E14", |r| { r.attempts[0].rung.boundary.tag = 9; r.causes.0.controller.law = key(7, "Other"); },
        expect("record.attempts.rung", Some(0), UnknownKind)),
    ("E16", |r| interval(r, "2/2"), expect("record.attempts.support.upper", Some(0), AttemptSpelling)),
    ("E17", |r| interval(r, "0"), LOW),
    ("E19", |r| { r.attempts[0].rung.number = fraction("2"); interval(r, "0"); }, RUNG),
    // The pending size of the first row precedes the surplus (´alg:pnwidth:prefix´).
    ("E20", |r| { evidence::repeat(r); interval(r, "0"); }, LOW),
    ("E21", |r| interval(r, "-1"), LOW),
    ("N24-rung", |r| r.attempts[0].rung.number = oversized(), RUNG),
];

// The attempt keeps the dates of B, also where the caller's boundary has another kind.
fn hand(c: &Causes) -> Record {
    Record {
        causes: crate::epoch::values::Claimed(c.clone()),
        ..record(&base())
    }
}

// What the refusal shows. E19 and N24-rung are compared with the attempt itself, G1 has its barrier.
fn shown(id: &str) -> Option<Shown> {
    let one = |tag, name| One(Operand::Key(key(tag, name)));
    let number = |text: String| One(Operand::Number(Fraction(text)));
    let (t, s) = (key(0, "0"), key(0, "1"));
    Some(match id {
        "E1" => one(1, "1"),
        "J15" | "E5" | "E14" => one(9, "0"),
        "E4" | "E13" => one(1, "0"),
        "E3" => Positions(4, 5),
        "E2" | "E6" | "E8" | "E11" => Both {
            expected: Some(Operand::Key(t)),
            actual: Some(Operand::Key(s)),
        },
        "J16" => number("1".repeat(2471)),
        "E10" => number("1".repeat(1300)),
        "E12" => number("18446744073709551616".into()),
        "E15" => number(format!("0{}", "1".repeat(2470))),
        "E18" => number(format!("{}/4", "2".repeat(1300))),
        "E7" | "E9" | "E16" => number("2/2".into()),
        "E17" | "E20" | "E21" => number(format!("-1{}", "0".repeat(2470))),
        _ => return None,
    })
}

fn case(runs: &mut Runs, id: &str, c: &Causes, r: &Record, eval: Expect, check: Expect) {
    pair(runs, id, c, r, eval, check);
    // Evaluate answers E13 like J15.
    let caller = if id == "E13" { "J15" } else { id };
    let witness = |id: &str| shown(id).map(|shown| Witness { within: None, shown });
    runs.row(&format!("{id} evidence"), || {
        if let Evaluation::Stopped { fault, .. } = evaluate::run(c, AMPLE).result {
            assert_eq!(fault.witness.map(|w| *w), witness(caller));
        }
        if let Some(w) = witness(id) {
            let found = check::run(c, r, AMPLE).result.findings.pop().expect("deciding finding");
            assert_eq!(found.detail, Some(Detail::Refusal(Box::new(w))));
        }
    });
}

/// Claim: The competing rule applies to the empty input and its independent copy.
/// Evidence: Change one contestant at a time (´rule:pnfirst:competing´).
/// ´test:unit:empty-competition´
#[test]
fn empty_competition() {
    let mut runs = Runs::default();
    for &(id, edit, want) in BOTH {
        let mut c = base();
        edit(&mut c);
        case(&mut runs, id, &c, &hand(&c), want, want);
    }
    let mut c = base();
    unknown(&mut c);
    let mut r = hand(&c);
    r.attempts[0].rung.boundary.tag = 1;
    let known = expect("record.attempts.rung", Some(0), KnownKind);
    case(&mut runs, "E13", &c, &r, UNKNOWN, known);
    for &(id, edit, want) in COPY {
        let c = base();
        let mut r = record(&c);
        edit(&mut r);
        case(&mut runs, id, &c, &r, delivered(), want);
    }
    matched(&mut runs, "G1", &priority::announcement(), priority::BARRIER);
    runs.finish();
}
