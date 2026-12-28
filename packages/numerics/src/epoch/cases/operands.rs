//! Row-level operands distinct from the deciding outer position (´tab:pnfirst:places´).
use super::*;
use Operand::{Key as K, Number, Value as V};
use Shown::{Both, One, Positions};
use inputs::{act, actor, s, t};

fn named_leg(n: u8, role: &str, p: &str) -> Within {
    Within::Leg(Incidence {
        role: key(n, role),
        endpoint: key(2, p),
        position: 0,
    })
}

fn leg(p: &str, position: u32) -> Incidence {
    Incidence {
        role: key(6, "Binary"),
        endpoint: key(2, p),
        position,
    }
}
fn reference(i: u32, n: &str) -> Within {
    Within::Reference {
        offset: i,
        key: if n.starts_with('P') { key(2, n) } else { act(n) },
    }
}
fn coordinate(n: &str) -> Within {
    Within::Coordinate {
        family: key(7, "Registration"),
        name: key(7, n),
    }
}

pub(super) fn inside(id: &str) -> Option<Within> {
    Some(match id {
        "D01" | "J18" => Within::Leg(leg("PB", 0)),
        "D45" | "J12" | "D20" => Within::Leg(leg("PA", 0)),
        "D07" => named_leg(6, "Other", "PA"),
        "D08" | "U10" => Within::Leg(Incidence {
            role: key(6, "Binary"),
            endpoint: actor(if id == "U10" { "A" } else { "B" }),
            position: 0,
        }),
        "D09" => named_leg(7, "Binary", "PA"),
        "D10" => named_leg(9, "Binary", "PB"),
        "J13" => named_leg(9, "Binary", "PA"),
        "D19" => Within::Leg(leg("PA", 1)),
        "C9" | "C10" | "D06" => Within::Leg(leg("PB", 1)),
        "D24" | "J9" | "J10" | "X10" => reference(0, "z"),
        "X22" => reference(1, "z"),
        "W3" => reference(2, "z"),
        "J4" => reference(0, "a"),
        "A6" => reference(2, "a"),
        "A11" => reference(2, "PA"),
        "X11" => reference(0, "PB"),
        "J11" => reference(2, "b"),
        "D13" | "X16" | "A14" | "X29" => coordinate("polarity"),
        "D14" => coordinate("Other"),
        "X27" | "A7" | "A12" | "A13" | "X15" | "J6" => coordinate("note"),
        _ => return None,
    })
}

fn both(left: Operand, right: Operand) -> Shown {
    Both {
        expected: Some(left),
        actual: Some(right),
    }
}
fn gross(n: &str) -> Operand {
    V(base::value(Quantity::Amount(key(7, "U")), n, &t(), &t()))
}

fn keys(id: &str, i: u32) -> Option<Shown> {
    let pair = |a, b| if i == 0 { both(K(a), K(b)) } else { both(K(b), K(a)) };
    Some(match id {
        "D02" | "D03" | "D21" | "D22" | "D26" | "D27" => One(K(act(
            if matches!(id, "D02") || (id == "D21" && i == 0) || (id == "D22" && i == 1) {
                "b"
            } else {
                "a"
            },
        ))),
        "D07" | "D06" | "D13" | "D14" | "C9" | "C10" => Shown::Row,
        "P8" => both(K(key(2, "PA")), K(key(2, "PB"))),
        "U13" => One(K(key(9, "Registration"))),
        "C12" => One(K(key(7, "zz"))),
        "C13" => One(Operand::Relation(Relation::Less)),
        "U11" => One(K(key(1, "Binary"))),
        "D09" => One(K(key(7, "Binary"))),
        "U12" | "D10" | "J13" => One(K(key(9, "Binary"))),
        "D04" => both(K(actor("B")), K(actor("A"))),

        "D01" => One(K(key(2, "PA"))),
        "D45" => One(K(key(2, "PB"))),
        "D12" => One(Operand::Completion(Completion::Incomplete(vec![key(6, "Binary")]))),
        "D11" | "D40" | "D41" | "C3" | "C4" => both(K(t()), K(s())),
        "D39" | "D44" => both(K(key(7, "V")), K(key(7, "U"))),
        "D15" | "U3" => One(K(key(7, "Other"))),
        "C14" | "U9" | "D28" | "D16" | "D08" => One(K(actor("B"))),
        "D17" => One(K(actor("a"))),
        "D18" | "C1" => One(K(key(2, "B"))),
        "D23" | "U4" => One(K(act("z"))),
        "D30" => One(K(key(2, "a"))),
        "D31" => One(K(key(3, "PB"))),
        "D47" | "D33" => One(K(act("b"))),
        "D05" | "U10" | "D34" | "U5" | "A4" => One(K(actor("A"))),
        "C15" | "C16" | "D35" | "A1" | "A2" => One(K(actor("C"))),
        "A5" => One(K(act("a"))),
        "U6" | "U7" => One(K(key(4, "i"))),
        "U8" => One(K(key(7, "w"))),
        "X2" => pair(act("a"), act("b")),
        "X3" | "X6" => pair(key(2, "PA"), key(2, "PB")),
        "X4" | "X5" | "X25" | "J1" => pair(actor("A"), actor("B")),
        "J3" => both(K(key(7, "Registration")), K(key(7, "Opinion"))),
        _ => return None,
    })
}

fn difference(id: &str, i: u32, w: &Witness) {
    let a = leg("PA", 0);
    let b = leg("PB", 0);
    let reference_row = |offset, n: &str| (Some(reference(offset, n)), K(key(2, n)));
    let incidence = |l: Incidence| {
        let position = Operand::Position(l.position);
        (Some(Within::Leg(l)), position)
    };
    let ((missing, left), (surplus, right)) = match id {
        "J2" => ((None, K(act("a"))), (None, K(act("z")))),
        "J5" => (reference_row(0, "PA"), reference_row(1, "PZ")),
        "W2" => (reference_row(2, "PC"), reference_row(2, "PD")),
        "X7" if i == 0 => (incidence(a), incidence(b)),
        "X7" => (incidence(b), incidence(a)),
        "X18" => (incidence(leg("PA", 0)), incidence(leg("PB", 0))),
        "X8" => (
            incidence(a),
            incidence(Incidence {
                role: key(6, "Other"),
                ..leg("PA", 0)
            }),
        ),
        "X9" | "W7" => (incidence(b), incidence(leg("PB", 1))),
        _ => unreachable!(),
    };
    let absent = Both {
        expected: Some(left),
        actual: None,
    };
    let extra = Both {
        expected: None,
        actual: Some(right),
    };
    assert!(
        (w.within == missing && w.shown == absent) || (w.within == surplus && w.shown == extra),
        "{id} {w:?}"
    );
}

pub(super) fn surplus_leg(w: &Witness) {
    let second = Within::Leg(leg("PA", 1));
    let first = Within::Leg(leg("PB", 0));
    assert!(w.within == Some(first) || w.within == Some(second), "D46 {w:?}");
    assert_eq!(w.shown, Shown::Row);
}

pub(super) fn compare(id: &str, place: Place, w: &Witness) -> bool {
    let i = place.row.unwrap_or(0);
    if matches!(id, "J2" | "J5" | "W2" | "X7" | "X8" | "X9" | "X18" | "W7") {
        difference(id, i, w);
        return true;
    }
    if let Some(expected) = keys(id, i) {
        assert_eq!(w.shown, expected, "{id} operands");
        return true;
    }
    let shown = match id {
        "J14" | "C5" => One(Number(oversized())),
        "X26" => Both {
            expected: None,
            actual: Some(K(act("z"))),
        },
        "X21" => {
            let (left, right) = if i == 0 { ("PA", "PB") } else { ("PB", "PA") };
            both(K(key(2, left)), K(key(2, right)))
        }
        "D20" | "A3" | "A14" => Positions(0, 1),
        "D19" | "J12" | "J18" | "D24" | "J9" | "J10" | "X22" | "W3" => Shown::Row,
        "X15" | "X16" | "X29" => Both {
            expected: None,
            actual: Some(V(ratio(if id == "X16" { "0" } else { "1" }, &t()))),
        },
        "J11" | "X10" | "X11" => Both {
            expected: None,
            actual: Some(K(match id {
                "J11" => act("b"),
                "X10" => act("z"),
                _ => key(2, "PB"),
            })),
        },
        "X14" | "P9" | "J4" => Both {
            expected: Some(K(match id {
                "X14" => actor("B"),
                "P9" => act("c"),
                _ => act("a"),
            })),
            actual: None,
        },
        "X27" | "J6" | "A12" => both(V(ratio("2", &t())), V(ratio("1", &t()))),
        "X13" => Both {
            expected: None,
            actual: Some(K(act("a"))),
        },
        "X20" => both(V(base::value(Quantity::Amount(key(7, "V")), "40", &t(), &t())), gross("40")),
        "D36" | "C2" => Positions(1, 2),
        "D29" | "D32" | "A6" | "A7" | "A11" | "X19" | "W5" => Positions(0, 2),
        "D38" => One(Number(fraction("160/74"))),
        "A13" => One(Number(fraction("02"))),
        "X1" | "X17" => {
            if (id == "X1") == (i == 0) {
                both(gross("80/37"), gross("40/37"))
            } else {
                both(gross("40/37"), gross("80/37"))
            }
        }
        "W8" => both(gross("40/37"), gross("1")),
        "X12" => both(
            Operand::Completion(Completion::Complete(t())),
            Operand::Completion(Completion::Complete(s())),
        ),
        "X23" => One(V(ratio("1", &t()))),
        "D42" => both(
            Operand::Quantity(Quantity::Amount(key(7, "U"))),
            Operand::Quantity(Quantity::Ratio),
        ),
        "D37" => Shown::Compared(vec![assessment::test(
            Some(actor("B")),
            base::value(Quantity::Amount(key(7, "U")), "-1/37", &t(), &t()),
            Relation::GreaterEqual,
            base::value(Quantity::Amount(key(7, "U")), "0", &t(), &t()),
            false,
        )]),
        "D43" => Shown::Compared(vec![assessment::test(
            None,
            base::value(Quantity::AmountPerAct(key(7, "V")), "3/37", &t(), &t()),
            Relation::GreaterEqual,
            base::value(Quantity::AmountPerAct(key(7, "V")), "3", &t(), &t()),
            false,
        )]),
        _ => return false,
    };
    assert_eq!(w.shown, shown, "{id} operands");
    true
}

pub(super) fn calculation(id: &str, shown: &Shown) {
    if id == "S2" {
        let Shown::Calculation { operation, column, term } = shown else {
            panic!("{id} {shown:?}")
        };
        assert_eq!(*operation, "add");
        assert!(matches!(column, Some("gross" | "increment" | "balance")), "{column:?}");
        assert_eq!(*term, Some(actor("B")));
        return;
    }
    let (operation, column, who) = match id {
        "S1" | "S7" | "S11" => ("subtract", "balance", None),
        "S3" => ("subtract", "headroom", None),
        "door" | "S4" => ("multiply", "door", None),
        "S5" | "S14" | "S17" => ("divide", "rate", None),
        "S16" => ("divide", "emission", None),
        "S15" => ("multiply", "full", None),
        "S6" => ("add", "stamp-sum", Some("B")),
        "S9" => ("add", "stamp-sum", Some("A")),
        "S10" => ("add", "door", None),
        "headroom" => ("multiply", "headroom", None),
        _ => unreachable!(),
    };
    assert_eq!(
        *shown,
        Shown::Calculation {
            operation,
            column: Some(column),
            term: who.map(actor)
        },
        "{id}"
    );
}

pub(super) fn field(id: &str, mode: &str, w: &Witness) {
    let mut loc = None;
    let (kind, n) = match id {
        "I1" | "I4" | "I9" | "I11" => (1, "B"),
        "I2" | "I12" | "I14" => (2, "PB"),
        "I3" | "I8" => (3, "b"),
        "I5" => (7, "U"),
        "I10" => (7, "Registration"),
        "I13" => (6, "Binary"),
        "I16" => (3, "c"),
        "I17" => (2, "PC"),
        "I18" if mode == "copy" => {
            renamed_coordinate(w);
            return;
        }
        "I18" => (7, "note"),
        "I21" => (7, "polarity"),
        "I22" | "I23" | "I32" => {
            coordinate_value(id, mode, w);
            return;
        }
        "I24" | "I25" | "I26" | "I27" | "I28" => {
            form(id, mode, w);
            return;
        }
        _ => (0, "0"),
    };
    let correct = key(kind, n);
    if mode == "copy" && matches!(id, "I1" | "I4" | "I8") {
        assert_eq!(w.within, None);
        let absent = Both {
            expected: Some(K(correct)),
            actual: None,
        };
        let surplus = Both {
            expected: None,
            actual: Some(K(key(kind, "x"))),
        };
        assert!(w.shown == absent || w.shown == surplus, "{id} {w:?}");
        return;
    }
    let supplied = match mode {
        "copy" => key(kind, "x"),
        "unknown" => key(9, n),
        _ => key(8, n),
    };
    let mut shown = if mode == "copy" {
        both(K(correct.clone()), K(supplied.clone()))
    } else {
        One(K(supplied.clone()))
    };
    match id {
        "I5" | "I6" | "I7" | "I19" | "I20" | "I15" if mode == "copy" => {
            copy_leaf(id, w);
            return;
        }
        "I13" | "I14" => {
            let mut incidence = leg("PB", 0);
            if id == "I13" {
                incidence.role = supplied;
            } else {
                incidence.endpoint = supplied;
            }
            if mode == "copy" {
                assert!(
                    matches!((&w.within,&w.shown),
                    (Some(Within::Leg(l)),Both{expected:Some(Operand::Position(0)),actual:None}) if l==&leg("PB",0))
                        || matches!((&w.within,&w.shown),
                    (Some(Within::Leg(l)),Both{expected:None,actual:Some(Operand::Position(0))}) if l==&incidence)
                );
                return;
            }
            loc = Some(Within::Leg(incidence));
        }
        "I16" | "I17" => {
            let selected = if mode == "copy" { correct } else { supplied };
            loc = Some(Within::Reference {
                offset: 2,
                key: selected.clone(),
            });
            if mode == "copy" {
                shown = Both {
                    expected: Some(K(selected)),
                    actual: None,
                };
            }
        }
        "I18" | "I19" | "I20" | "I21" => {
            loc = Some(coordinate(if id == "I21" { "polarity" } else { "note" }));
            if id == "I18" || (id == "I21" && mode != "copy") {
                loc = Some(Within::Coordinate {
                    family: key(7, "Registration"),
                    name: supplied,
                });
            }
        }
        _ => {}
    }
    assert_eq!(w.within, loc, "{id} {mode}");
    assert_eq!(w.shown, shown, "{id} {mode}");
}
fn renamed_coordinate(w: &Witness) {
    let value = V(ratio("2", &t()));
    let missing = Both {
        expected: Some(value.clone()),
        actual: None,
    };
    let surplus = Both {
        expected: None,
        actual: Some(value),
    };
    assert!(
        (w.within == Some(coordinate("note")) && w.shown == missing) || (w.within == Some(coordinate("x")) && w.shown == surplus),
        "I18 copy {w:?}"
    );
}

fn form(id: &str, mode: &str, w: &Witness) {
    let (tag, name) = match id {
        "I24" => (7, "w"),
        "I25" => (3, "z"),
        "I26" => (1, "A"),
        _ => (4, "i"),
    };
    let shown = if mode == "copy" {
        Both {
            expected: None,
            actual: Some(K(key(tag, name))),
        }
    } else {
        One(K(key(
            match mode {
                "wrong" => 8,
                "unknown" => 9,
                _ => tag,
            },
            name,
        )))
    };
    assert_eq!(w.within, None, "{id} {mode}");
    assert_eq!(w.shown, shown, "{id} {mode}");
}

fn coordinate_value(id: &str, mode: &str, w: &Witness) {
    let books = id == "I22";
    let original = match id {
        "I22" => "40/37",
        "I32" => "-1/2",
        _ => "2",
    };
    let expected = if books { gross(original) } else { V(ratio(original, &t())) };
    let Operand::Value(mut supplied) = expected.clone() else {
        unreachable!()
    };
    match mode {
        "quantity" | "copy quantity" => supplied.quantity = Quantity::Count,
        "use" | "copy use" => supplied.boundary = s(),
        "vintage" | "copy vintage" => supplied.vintage = s(),
        "copy number" => supplied.number = fraction("1"),
        "spelling" => supplied.number = fraction("2/2"),
        "size" => supplied.number = oversized(),
        _ => unreachable!(),
    }
    let shown = match mode {
        "quantity" => both(
            Operand::Quantity(if books {
                Quantity::Amount(key(7, "U"))
            } else {
                Quantity::Ratio
            }),
            Operand::Quantity(Quantity::Count),
        ),
        "use" | "vintage" => both(K(t()), K(s())),
        "size" | "spelling" => One(Number(supplied.number)),
        _ => both(expected, V(supplied)),
    };
    assert_eq!(
        w.within,
        match id {
            "I22" => None,
            "I32" => Some(super::opinion_evidence::coordinate("reaction")),
            _ => Some(coordinate("note")),
        }
    );
    assert_eq!(w.shown, shown, "{id} {mode}");
}

fn copy_leaf(id: &str, w: &Witness) {
    let mut loc = None;
    let shown = match id {
        "I5" | "I6" | "I7" | "I19" | "I20" => {
            let first = if matches!(id, "I5" | "I6" | "I7") {
                base::value(Quantity::Amount(key(7, "U")), "40/37", &t(), &t())
            } else {
                loc = Some(coordinate("note"));
                ratio("2", &t())
            };
            let mut other = first.clone();
            match id {
                "I5" => other.quantity = Quantity::Amount(key(7, "x")),
                "I6" | "I19" => other.boundary = key(0, "x"),
                _ => other.vintage = key(0, "x"),
            }
            both(V(first), V(other))
        }
        "I15" => both(
            Operand::Completion(Completion::Complete(t())),
            Operand::Completion(Completion::Complete(key(0, "x"))),
        ),
        _ => unreachable!(),
    };
    assert_eq!(w.within, loc, "{id}");
    assert_eq!(w.shown, shown, "{id}");
}
