//! Declarations of a grid that both calls refuse, and copies that Check refuses (´verif:pnwidth:declarations´).
use super::*;
use declared::{EXACT, GRID, HOLD, declare, epoch, wall};
use inputs::{name, s, t};

fn grid(r: &mut Representation) -> &mut Grid {
    let Delivery::Grid(grid) = &mut r.delivery else {
        panic!("no grid is declared")
    };
    grid
}
fn now(c: &mut Causes) -> &mut Grid {
    grid(&mut c.present.representation)
}
fn next(c: &mut Causes) -> &mut Grid {
    grid(&mut c.controller.next_representation)
}
fn price_in(unit: &str) -> Quantity {
    Quantity::AmountPerAct(name(unit))
}
/// A present amount per act.
fn amount(n: &str) -> Operand {
    Operand::Value(base::value(price_in("U"), n, &t(), &t()))
}
fn witness(shown: Shown) -> Box<Witness> {
    Box::new(Witness { within: None, shown })
}

/// The mistake, its place and reason in both calls, and the operands that they show as text. A comparison needs no text.
type Row = (&'static str, fn(&mut Causes), &'static str, Why, &'static str);

/// Each row has its own mistake and those of all rows below it.
#[rustfmt::skip]
const LADDER: &[Row] = &[
    ("LadderKind", |c| now(c).selection.tag = 1, "present.representation.delivery.selection", Why::KnownKind, "nearest"),
    ("LadderRelation", |c| c.controller.next_representation.relation = Relation::Less, "controller.next_representation", Why::Relation, "<"),
    // Only the copy has this mistake, and Evaluate answers like the next row.
    ("LadderCopy", |_| {}, "present.representation.delivery.origin", Why::Copy, "1/1000 3/1000"),
    ("LadderSpelling", |c| next(c).origin.number = fraction("00"), "controller.next_representation.delivery.origin", Why::Spelling, "00"),
    ("LadderNow", |c| now(c).quantum.number = fraction("0"), "present.representation.delivery.quantum", Why::Positive, ""),
    ("LadderNext", |c| next(c).quantum.number = fraction("-1/500"), "controller.next_representation.delivery.quantum", Why::Positive, ""),
    ("LadderPrice", |c| supplied(c).number = fraction("1/5"), "present.price", Why::Price, ""),
    ("LadderGrid", |c| now(c).origin.number = fraction("1/1000"), "present.representation", Why::Member, "163/2"),
    ("LadderNowLimit", |c| c.present.representation.limit.number = fraction("1/1000"), "present.representation.limit", Why::Setting, ""),
    ("LadderNextLimit", |c| c.controller.next_representation.limit.number = fraction("0"), "controller.next_representation.limit", Why::Setting, ""),
];
#[rustfmt::skip]
const ALONE: &[Row] = &[
    ("NowMinus", |c| now(c).quantum.number = fraction("-1/500"), "present.representation.delivery.quantum", Why::Positive, ""),
    ("NextZero", |c| next(c).quantum.number = fraction("0"), "controller.next_representation.delivery.quantum", Why::Positive, ""),
    ("NextHalf", |c| c.controller.next_representation.limit.number = fraction("1/1000"), "controller.next_representation.limit", Why::Setting, ""),
    ("NowStrict", |c| c.present.representation.relation = Relation::Less, "present.representation", Why::Relation, "<"),
    ("NowSelection", |c| now(c).selection = name("wall-then-lower"), "present.representation.delivery.selection", Why::Name, "wall-then-lower"),
    ("NowTie", |c| now(c).tie = name("nearest"), "present.representation.delivery.tie", Why::Name, "nearest"),
    ("NextSelection", |c| next(c).selection = name("wall-then-lower"), "controller.next_representation.delivery.selection", Why::Name, "wall-then-lower"),
    ("NextTie", |c| next(c).tie = name("nearest"), "controller.next_representation.delivery.tie", Why::Name, "nearest"),
    ("NowTieKind", |c| now(c).tie.tag = 9, "present.representation.delivery.tie", Why::UnknownKind, "wall-then-lower"),
    ("NextSelectionKind", |c| next(c).selection.tag = 9, "controller.next_representation.delivery.selection", Why::UnknownKind, "nearest"),
    ("NextTieKind", |c| next(c).tie.tag = 1, "controller.next_representation.delivery.tie", Why::KnownKind, "wall-then-lower"),
    ("NowBoundary", |c| c.present.representation.boundary = s(), "present.representation.boundary", Why::Boundary, "0 1"),
    ("NextUnit", |c| c.controller.next_representation.unit = name("V"), "controller.next_representation.unit", Why::Unit, "U V"),
    ("NowLimitDate", |c| c.present.representation.limit.vintage = s(), "present.representation.limit", Why::Vintage, "0 1"),
    ("NextLimitUnit", |c| c.controller.next_representation.limit.quantity = price_in("V"), "controller.next_representation.limit", Why::Unit, "U V"),
    ("NowOriginRatio", |c| now(c).origin.quantity = Quantity::Ratio, "present.representation.delivery.origin", Why::Quantity, "amount ratio"),
    ("NowOriginUse", |c| now(c).origin.boundary = s(), "present.representation.delivery.origin", Why::Use, "0 1"),
    ("NextOriginUnit", |c| next(c).origin.quantity = price_in("V"), "controller.next_representation.delivery.origin", Why::Unit, "U V"),
    ("NextOriginDate", |c| next(c).origin.vintage = t(), "controller.next_representation.delivery.origin", Why::Vintage, "1 0"),
    ("NowQuantumUnit", |c| now(c).quantum.quantity = price_in("V"), "present.representation.delivery.quantum", Why::Unit, "U V"),
    ("NowQuantumDate", |c| now(c).quantum.vintage = s(), "present.representation.delivery.quantum", Why::Vintage, "0 1"),
    ("NowQuantumText", |c| now(c).quantum.number = fraction("2/1000"), "present.representation.delivery.quantum", Why::Spelling, "2/1000"),
    ("NextQuantumUse", |c| next(c).quantum.boundary = t(), "controller.next_representation.delivery.quantum", Why::Use, "1 0"),
    ("NextQuantumRatio", |c| {
        *c = epoch(HOLD, [&wall("1/500", "1/100", "1/100"), &wall("1/500", "1/100", "1/100")]);
        next(c).quantum.quantity = price_in("U");
    }, "controller.next_representation.delivery.quantum", Why::Quantity, "ratio amount"),
    ("ExactLimit", |c| c.controller.next_representation.delivery = Delivery::Exact, "controller.next_representation.limit", Why::ZeroLimit, ""),
    ("WallOffGrid", |c| {
        *c = epoch(HOLD, [&wall("0", "1/100", "1/200"), &EXACT]);
        c.present.price = PriceForm::RecoverFromProduct;
    }, "present.representation", Why::Member, "41/5"),
    ("WallOffPrice", |c| {
        *c = epoch(HOLD, [&wall("0", "1/100", "1/200"), &EXACT]);
        supplied(c).number = fraction("1/5");
    }, "present.price", Why::Price, ""),
    ("LongOffset", |c| now(c).origin.number = fraction(&BOUNDARY[0]), "present.representation", Why::Size, ""),
];

/// The operands of a refusal without a comparison (´conv:pnfirst:witness´).
fn operands(why: Why, text: &str) -> Option<Shown> {
    let one = |operand| Some(Shown::One(operand));
    let both = |read: fn(&str) -> Operand| {
        let (expected, actual) = text.split_once(' ').expect("two operands");
        Some(Shown::Both {
            expected: Some(read(expected)),
            actual: Some(read(actual)),
        })
    };
    match why {
        Why::KnownKind => one(Operand::Key(key(1, text))),
        Why::UnknownKind => one(Operand::Key(key(9, text))),
        Why::Name => one(Operand::Key(name(text))),
        Why::Relation => one(Operand::Relation(Relation::Less)),
        Why::Spelling | Why::Member => one(Operand::Number(fraction(text))),
        Why::Boundary | Why::Use | Why::Vintage => both(|n| Operand::Key(key(0, n))),
        Why::Unit => both(|n| Operand::Key(name(n))),
        Why::Quantity => both(|n| Operand::Quantity(if n == "ratio" { Quantity::Ratio } else { price_in("U") })),
        Why::Copy => both(amount),
        _ => None,
    }
}

/// Both answers to the mistakes of all these rows, of which the first one decides.
fn refusal(rows: &[Row]) {
    let hold = epoch(HOLD, [&GRID, &GRID]);
    let mut c = hold.clone();
    for (_, spoil, ..) in rows {
        spoil(&mut c);
    }
    let mut r = record(&c);
    if rows.iter().any(|row| row.0 == "LadderCopy") {
        now(&mut r.causes.0).origin.number = fraction("3/1000");
    }
    let (_, _, field, why, text) = rows[0];
    let origin = if matches!(why, Why::Size) {
        Origin::Backend
    } else {
        Origin::Input
    };

    let (_, _, seen, reason, shown) = if matches!(why, Why::Copy) { rows[1] } else { rows[0] };
    let e = expect(seen, None, reason);
    let reply = evaluate::run(&c, AMPLE);
    verify_eval(&c, e, &reply);
    let Evaluation::Stopped { fault, .. } = reply.result else {
        unreachable!()
    };
    let compared = verdict::rejected_test(&c, e).map(|failed| Shown::Compared(vec![failed]));
    let shown = operands(reason, shown).or(compared).map(witness);
    assert_eq!((fault.origin, fault.witness), (origin, shown));

    let e = expect(field, None, why);
    let reply = check::run(&c, &r, AMPLE);
    verify_check(&c, &r, e, &reply);
    if let Conclusion::NotEstablished { fault } = reply.result.conclusion {
        assert_eq!((fault.origin, fault.witness), (origin, None));
    }
    let last = reply.result.findings.last().expect("the refusal");
    let detail = operands(why, text).map(|shown| Detail::Refusal(witness(shown)));
    assert_eq!((&last.subject, &last.detail), (&None, &detail));
    // What has passed before, in the order of the hold on two grids (´alg:pnwidth:declarations´).
    let before = match (why, field) {
        (Why::Price | Why::Member | Why::Size, _) => 3,
        (Why::Setting, "present.representation.limit") => 4,
        (Why::Setting, _) => 5,
        _ => 0,
    };
    let mut tests = verdict::declaration_evidence(&hold);
    tests.truncate(before);
    tests.extend(verdict::rejected_test(&c, e));
    assert_eq!(last.evidence, tests);
}

/// Claim: Both calls test the declarations of a grid in one order and name the same place, reason and operands
/// (´alg:pnwidth:declarations´).
/// Evidence: Ten mistakes at once, of which each row drops one more from the front, and 28 mistakes alone.
/// ´test:unit:grid-declarations´
#[test]
fn grid_declarations() {
    let mut runs = Runs::default();
    for (i, row) in LADDER.iter().enumerate() {
        runs.row(row.0, || refusal(&LADDER[i..]));
    }
    for row in ALONE {
        runs.row(row.0, || refusal(std::slice::from_ref(row)));
    }
    runs.finish();
}

/// How the copy differs, its place, and the operands of the caller and of the copy.
type Difference = (&'static str, fn(&mut Causes), &'static str, fn() -> [Operand; 2]);

/// In each row the copy also differs in all rows below it.
#[rustfmt::skip]
const FIELDS: &[Difference] = &[
    ("Boundary", |c| c.present.representation.boundary = s(), "present.representation.boundary", || [t(), s()].map(Operand::Key)),
    ("Unit", |c| c.present.representation.unit = name("V"), "present.representation.unit", || ["U", "V"].map(|n| Operand::Key(name(n)))),
    ("Metric", |c| c.present.representation.metric = Metric::Wall, "present.representation", || [Metric::Price, Metric::Wall].map(Operand::Metric)),
    ("Limit", |c| c.present.representation.limit.number = fraction("1/250"), "present.representation.limit", || ["1/500", "1/250"].map(amount)),
    ("Relation", |c| c.present.representation.relation = Relation::Less, "present.representation", || [Relation::LessEqual, Relation::Less].map(Operand::Relation)),
    ("Origin", |c| now(c).origin.number = fraction("1/500"), "present.representation.delivery.origin", || ["0", "1/500"].map(amount)),
    ("Quantum", |c| now(c).quantum.number = fraction("1/1000"), "present.representation.delivery.quantum", || ["1/500", "1/1000"].map(amount)),
    ("Selection", |c| now(c).selection = name("wall-then-lower"), "present.representation.delivery.selection", || ["nearest", "wall-then-lower"].map(|n| Operand::Key(name(n)))),
    ("Tie", |c| now(c).tie = name("nearest"), "present.representation.delivery.tie", || ["wall-then-lower", "nearest"].map(|n| Operand::Key(name(n)))),
];
#[rustfmt::skip]
const SINGLE: &[Difference] = &[
    ("Alternative", |c| c.present.representation = base().present.representation, "present.representation", || [DeliveryTag::Grid, DeliveryTag::Exact].map(Operand::Delivery)),
    ("NextAlternative", |c| declare(&mut c.controller.next_representation, &GRID), "controller.next_representation", || [DeliveryTag::Exact, DeliveryTag::Grid].map(Operand::Delivery)),
    ("NextOrigin", |c| next(c).origin.number = fraction("1/500"), "controller.next_representation.delivery.origin",
        || ["0", "1/500"].map(|n| Operand::Value(base::value(price_in("U"), n, &s(), &s())))),
    ("NextDate", |c| next(c).quantum.vintage = t(), "controller.next_representation.delivery.quantum",
        || [s(), t()].map(|declared| Operand::Value(base::value(price_in("U"), "1/500", &s(), &declared)))),
];

/// Check refuses a copy with all these differences at the first one.
fn binding(rows: &[Difference]) {
    let (id, _, field, operands) = rows[0];
    let later = if id == "NextAlternative" { EXACT } else { GRID };
    let c = epoch(HOLD, [&GRID, &later]);
    let mut r = record(&c);
    for (_, change, ..) in rows {
        change(&mut r.causes.0);
    }
    let reply = check::run(&c, &r, AMPLE);
    verify_check(&c, &r, expect(field, None, Why::Copy), &reply);
    let last = reply.result.findings.last().expect("the refusal");
    let [expected, actual] = operands().map(Some);
    let shown = witness(Shown::Both { expected, actual });
    assert_eq!(last.detail, Some(Detail::Refusal(shown)));
    assert_eq!(last.evidence, Vec::new());
}

/// Claim: The copy has to repeat every field of a Representation. Two grids with the same prices still differ
/// (´alg:pnwidth:declare´).
/// Evidence: The first field of several that differ, and single differences where the next Representation differs too.
/// ´test:unit:grid-copies´
#[test]
fn grid_copies() {
    let mut runs = Runs::default();
    for (i, row) in FIELDS.iter().enumerate() {
        runs.row(row.0, || binding(&FIELDS[i..]));
    }
    for row in SINGLE {
        runs.row(row.0, || binding(std::slice::from_ref(row)));
    }
    runs.finish();
}
