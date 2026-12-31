//! Places of Opinion differences, failures and arithmetic stops (´conv:pnfirst:evidence´).
use super::*;
use Operand::{Key as K, Number, Value as V};
use Shown::{Both, One, Row};
use inputs::{act, actor, leg, name, profile, s, t};

pub(super) fn coordinate(n: &str) -> Within {
    Within::Coordinate {
        family: name("Opinion"),
        name: name(n),
    }
}

fn polarity(shown: Shown) -> Witness {
    Witness {
        within: Some(coordinate("polarity")),
        shown,
    }
}

fn reaction(shown: Shown) -> Witness {
    Witness {
        within: Some(coordinate("reaction")),
        shown,
    }
}

// The name itself has the wrong kind, so it stands on both sides.
fn misnamed(tag: u8, n: &str) -> Witness {
    Witness {
        within: Some(Within::Coordinate {
            family: name("Opinion"),
            name: key(tag, n),
        }),
        shown: One(K(key(tag, n))),
    }
}

fn keys(expected: Key, actual: Key) -> Shown {
    Both {
        expected: Some(K(expected)),
        actual: Some(K(actual)),
    }
}

// The value of the caller beside that of the copy. One of them can be absent.
fn values(own: Option<&str>, copy: Option<&str>) -> Shown {
    let value = |n: &str| V(ratio(n, &t()));
    Both {
        expected: own.map(value),
        actual: copy.map(value),
    }
}

// The comparison left ≤ right, which failed.
fn range(left: &str, right: &str) -> Shown {
    let failed = assessment::test(None, assessment::q(left), Relation::LessEqual, assessment::q(right), false);
    Shown::Compared(vec![failed])
}

fn calculation(operation: &'static str, column: &'static str) -> Shown {
    Shown::Calculation {
        operation,
        column: Some(column),
        term: None,
    }
}

// Every witness that the table allows for a row. The other tables have none here.
#[rustfmt::skip]
fn allowed(id: &str) -> Vec<Witness> {
    let bare = |shown| Witness { within: None, shown };
    let one = match id {
        // These rows have two faults of the same rank.
        "H-P5" => return vec![polarity(range("2", "1")), reaction(range("-1", "-2"))],
        "H-P6" => return vec![polarity(Row), reaction(Row)],
        "H-P20" => return vec![polarity(One(Number(fraction(opinion_inputs::TOO_WIDE)))), reaction(One(Number(oversized())))],
        "H-P27" => return vec![reaction(Row), Witness { within: Some(coordinate("Other")), shown: Row }],
        "H-X4" => return vec![polarity(values(Some("1"), Some("0"))), reaction(values(Some("0"), Some("1")))],
        // An act or an anchor as a whole.
        "F5" => bare(Shown::Positions(2, 3)),
        "Q24" => bare(Shown::Positions(0, 3)),
        "F18" => bare(One(K(act("c")))),
        "H-P1" => bare(One(K(actor("B")))),
        "H-P8" => bare(keys(actor("A"), actor("B"))),
        "Q37" => bare(keys(actor("B"), actor("A"))),
        "H-P23" => bare(One(K(name("Other")))),
        // The attempt with rung one that is missing.
        "H-P10" | "Q30" | "NoAttempt" | "Twice" => bare(One(V(ratio("1", &t())))),
        // The Image that a positive selection needs and the one supplied.
        "TrialFirst" | "TrialRoot" => bare(operands::both(Operand::Image(ImageTag::Trial), Operand::Image(ImageTag::Unique))),
        // The author of the first weight that has no rational root.
        "Q11" | "RootFirst" => bare(One(K(actor("A")))),
        // A leg or a reference.
        "F16" => Witness { within: Some(Within::Leg(leg("PA", 0))), shown: One(K(profile("PB"))) },
        "H-P2" => Witness { within: Some(Within::Leg(Incidence { role: key(6, "Other"), ..leg("PB", 0) })), shown: Row },
        "H-P26" => Witness { within: Some(Within::Reference { offset: 2, key: act("z") }), shown: Row },
        // A coordinate.
        "F1" | "F21" => polarity(Row),
        "F2" | "F32" | "U2" | "H-P3" | "H-P21" | "Q26" | "Q27" | "Q28" | "Q29" => reaction(Row),
        "F3" => Witness { within: Some(coordinate("Other")), shown: Row },
        "F4" => polarity(Shown::Positions(0, 2)),
        "F6" | "H-P7" | "H-P24" => polarity(range("3/2", "1")),
        "F7" => polarity(range("-1", "-4/3")),
        "F8" => reaction(range("5/4", "1")),
        "F9" => reaction(range("-1", "-7/6")),
        "F10" => polarity(One(Number(fraction("2/2")))),
        "H-P4" => reaction(One(Number(fraction("2/2")))),
        "F11" => reaction(Both { expected: Some(Operand::Quantity(Quantity::Ratio)), actual: Some(Operand::Quantity(Quantity::Count)) }),
        "F12" | "H-P19" => polarity(keys(t(), s())),
        "F13" | "F20" => reaction(keys(t(), s())),
        "F14" => polarity(One(Number(fraction(opinion_inputs::TOO_WIDE)))),
        "F15" => reaction(One(Number(oversized()))),
        "F22" => misnamed(8, "polarity"),
        "F23" => misnamed(9, "reaction"),
        // The caller beside the copy.
        "Q22" => reaction(values(Some("0"), Some("1"))),
        "H-P22" => reaction(values(Some("1"), Some("0"))),
        "H-X1" => reaction(values(Some("0"), Some("-1/2"))),
        "H-X2" => reaction(values(Some("1/3"), None)),
        "H-X3" => polarity(values(Some("1"), Some("3/2"))),
        "H-X5" => reaction(values(Some("-1/2"), Some("1/2"))),
        "H-X6" => reaction(values(None, Some("0"))),
        "H-X7" => reaction(Both { expected: Some(V(ratio("0", &t()))), actual: Some(V(base::value(Quantity::Ratio, "0", &t(), &s()))) }),
        "H-X9" => polarity(values(Some("3/2"), Some("1"))),
        // A calculation that became too large.
        "Q23" | "Q34" | "Q35" | "H-P14" | "H-P16" | "F27" | "F29" | "H-P11" | "H-P12" | "H-P15" => bare(calculation("add", "polarity")),
        "F28" | "H-P13" | "H-P17" => bare(calculation("add", "reaction")),
        "Q36" | "H-P25" => bare(calculation("divide", "rate")),
        "BigFull" => bare(calculation("multiply", "full")),
        _ => return vec![],
    };
    vec![one]
}

/// Compares the whole witness of an Opinion row. Another row gives false.
pub(super) fn matches(id: &str, w: &Witness) -> bool {
    let allowed = allowed(id);
    assert!(
        allowed.is_empty() || allowed.contains(w),
        "{id} allows {allowed:?}, found {w:?}"
    );
    !allowed.is_empty()
}

/// I29 to I31 change the name, the use and the vintage of the reaction −1/2.
pub(super) fn field(id: &str, mode: &str, w: &Witness) {
    let tag = if mode == "wrong" { 8 } else { 9 };
    let allowed = match (id, mode) {
        ("I29", "copy") => {
            let renamed = Witness {
                within: Some(coordinate("x")),
                shown: values(None, Some("-1/2")),
            };
            vec![reaction(values(Some("-1/2"), None)), renamed]
        }
        ("I29", _) => vec![misnamed(tag, "reaction")],
        (_, "copy") => {
            let own = ratio("-1/2", &t());
            let mut copy = own.clone();
            if id == "I30" {
                copy.boundary = key(0, "x");
            } else {
                copy.vintage = key(0, "x");
            }
            vec![reaction(Both {
                expected: Some(V(own)),
                actual: Some(V(copy)),
            })]
        }
        _ => vec![reaction(One(K(key(tag, "0"))))],
    };
    assert!(allowed.contains(w), "{id} {mode} allows {allowed:?}, found {w:?}");
}
