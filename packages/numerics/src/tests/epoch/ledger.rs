//! Ledger and disclosed-frame controls over independent exact totals and source captures.
//! (´verif:pnepoch:ledger´) (´tab:pnepoch:additional´)

use super::{numeraire, parameter_causes};
use crate::{
    evidence::{
        floor::Floor,
        legacy_input::{ActId, CellIdentity},
    },
    exact::value::{
        NumericContext,
        price_input::PriceInput,
        units::{BurnAmount, ChargedPrice},
    },
    preparation::epoch::{
        inputs,
        ledger::{self, ActRow, BoundaryRow, Destruction, LedgerCauses, MarkerRow},
        restoration::{DebitAssertion, PriceFrame, RestorationError},
    },
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::limits::Limits;
use std::collections::BTreeMap;

fn context() -> NumericContext {
    NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap()
}

fn price(numeric: &mut NumericContext, wall: &str) -> ChargedPrice {
    let literal = numeric.literal(wall).unwrap();
    let wall = numeric.computed(&literal).unwrap();
    numeric
        .charged_price(&wall, &numeraire("nu"), Floor::RationalThreeThirtySevenths)
        .unwrap()
}

pub(super) fn exchanged_price_with_equal_result_refuses() {
    let mut numeric = context();
    let mut changed = causes(&mut numeric);
    let literal = numeric.literal("1").unwrap();
    let wall = numeric.computed(&literal).unwrap();
    changed.boundaries[0].price = numeric
        .charged_price(&wall, &numeraire("other"), Floor::RationalThreeThirtySevenths)
        .unwrap();
    assert_eq!(changed.boundaries[0].price.price().exact(), "1");
    assert_eq!(
        ledger::compile_ledger(&changed, &mut numeric, Limits::default()),
        Err(ledger::LedgerError::Price)
    );
}

fn causes(numeric: &mut NumericContext) -> LedgerCauses {
    let first = parameter_causes();
    let mut second = first.clone();
    second.input.boundary = 2;
    let first = inputs::bind(first, Limits::default()).unwrap();
    let second = inputs::bind(second, Limits::default()).unwrap();
    let literal = numeric.literal("10").unwrap();
    let amount = numeric.burn(&literal, "burn").unwrap();
    let r0 = Destruction {
        address: "address-2".into(),
        amount: amount.clone(),
    };
    let r1 = Destruction {
        address: "address-2".into(),
        amount,
    };
    LedgerCauses {
        boundaries: vec![
            BoundaryRow {
                parameters: first,
                price: price(numeric, "1"),
            },
            BoundaryRow {
                parameters: second,
                price: price(numeric, "2"),
            },
        ],
        markers: vec![
            MarkerRow {
                boundary: 0,
                destructions: BTreeMap::new(),
            },
            MarkerRow {
                boundary: 1,
                destructions: BTreeMap::from([("r0".into(), r0.clone())]),
            },
            MarkerRow {
                boundary: 2,
                destructions: BTreeMap::from([("r0".into(), r0), ("r1".into(), r1)]),
            },
        ],
        acts: [1, 2]
            .into_iter()
            .map(|boundary| {
                let id = ActId {
                    author: "address-2".into(),
                    sequence: boundary,
                    family: "Registration".into(),
                };
                ActRow {
                    id: id.clone(),
                    boundary,
                    cell: CellIdentity {
                        author: "address-2".into(),
                        family: "Registration".into(),
                        incidence: vec![],
                        singleton: Some(id),
                    },
                    coordinates: BTreeMap::new(),
                }
            })
            .collect(),
    }
}

fn source_frame_completion_boundary(disclosed: &PriceInput, valid: &DebitAssertion) {
    let almost = Limits {
        arithmetic_steps: 106,
        ..Limits::default()
    };
    let (frame, _) = PriceFrame::new(almost, ComparisonLimits::new(1000, 1000))
        .unwrap()
        .price(disclosed, None)
        .unwrap();
    let error = frame.into_debits().debit(valid, None).err().unwrap();
    assert_eq!(
        format!("{error:?}"),
        "Numeric(Backend(Fault { kind: Exhausted { reason: Limit, budget: ArithmeticSteps, limit: 106, needed: 107 }, location: Location { operation: \"rational formatting\", logical_id: None } }))"
    );
    let enough = Limits {
        arithmetic_steps: 107,
        ..Limits::default()
    };
    let (frame, _) = PriceFrame::new(enough, ComparisonLimits::new(1000, 1000))
        .unwrap()
        .price(disclosed, None)
        .unwrap();
    let (_, complete) = frame.into_debits().debit(valid, None).unwrap();
    assert_eq!(complete.charged().exact(), "1");
}

fn changed_price_refuses(disclosed: &PriceInput) {
    let mut changed_price = disclosed.clone();
    changed_price.price = "0".into();
    let changed_frame = PriceFrame::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    assert!(matches!(
        changed_frame.price(&changed_price, None),
        Err(RestorationError::Price(crate::preparation::profiled_charge::Error::Numeric(
            crate::exact::value::NumericError::RidgeEvidence
        )))
    ));
}

/// Claim: A repeated accepted key credits once, each complete act debits at its own boundary price, and counts are acts.
/// Removing first-seen filtering or repricing the earlier act breaks the literal balance and vintage assertions.
/// (´verif:pnepoch:ledger´)
/// ´claim:pnepoch:alias-credits-once-and-each-act-debits-its-own-price´
/// ´test:crate:alias-credits-once-and-each-act-debits-its-own-price´
#[test]
fn alias_credits_once_and_each_act_debits_its_own_price() {
    let mut numeric = context();
    let causes = causes(&mut numeric);
    let result = ledger::compile_ledger(&causes, &mut numeric, Limits::default()).unwrap();
    let address = "address-2";
    assert_eq!(result.snapshots[0].gross[address].exact(), "10");
    assert_eq!(result.snapshots[1].gross[address].exact(), "20");
    assert_eq!(result.snapshots[1].increment[address].exact(), "10");
    assert_eq!(result.snapshots[0].boundary, 1);
    assert_eq!(result.snapshots[1].boundary, 2);
    assert_eq!(result.balances[address].exact(), "17");
    assert_eq!(result.counts[address].0, 2);
    assert_eq!(result.debits[&causes.acts[0].id].charged().exact(), "1");
    assert_eq!(result.debits[&causes.acts[1].id].charged().exact(), "2");
    assert_eq!(result.debits[&causes.acts[0].id].boundary(), 1);
    assert_eq!(result.debits[&causes.acts[1].id].boundary(), 2);
    let mut duplicate = causes.clone();
    duplicate.markers[2].destructions.remove("r1");
    let deduplicated = ledger::compile_ledger(&duplicate, &mut numeric, Limits::default()).unwrap();
    assert_eq!(deduplicated.snapshots[1].increment.len(), 0);
    assert_eq!(deduplicated.balances[address].exact(), "7");
    let mut same_boundary = causes.clone();
    same_boundary.boundaries.truncate(1);
    same_boundary.acts[1].boundary = 1;
    let forward = ledger::compile_ledger(&same_boundary, &mut numeric, Limits::default()).unwrap();
    same_boundary.acts.reverse();
    let reversed = ledger::compile_ledger(&same_boundary, &mut numeric, Limits::default()).unwrap();
    assert_eq!(forward, reversed);
    assert_eq!(forward.balances[address].exact(), "8");
    assert_eq!(forward.counts[address].0, 2);
    assert_eq!(forward.debits[&same_boundary.acts[0].id].boundary(), 1);
    assert_eq!(forward.debits[&same_boundary.acts[1].id].boundary(), 1);
    let mut fractional = self::causes(&mut numeric);
    fractional.boundaries.truncate(1);
    fractional.boundaries[0].price = price(&mut numeric, "3/2");
    fractional.acts[1].boundary = 1;
    fractional.acts[1].id.author = "address-3".into();
    let first = numeric.literal("5/2").unwrap();
    let second = numeric.literal("9/2").unwrap();
    fractional.markers[1].destructions = BTreeMap::from([
        (
            "r0".into(),
            Destruction {
                address: "address-2".into(),
                amount: numeric.burn(&first, "burn").unwrap(),
            },
        ),
        (
            "r1".into(),
            Destruction {
                address: "address-3".into(),
                amount: numeric.burn(&second, "burn").unwrap(),
            },
        ),
    ]);
    let fractional = ledger::compile_ledger(&fractional, &mut numeric, Limits::default()).unwrap();
    assert_eq!(fractional.balances["address-2"].exact(), "1");
    assert_eq!(fractional.balances["address-3"].exact(), "3");
    assert_eq!(fractional.counts["address-2"].0, 1);
    assert_eq!(fractional.counts["address-3"].0, 1);

    // A credit equal to a single own-price debit is solvent at zero.
    let mut exact = self::causes(&mut numeric);
    exact.boundaries.truncate(1);
    exact.acts.truncate(1);
    let zero = ledger::compile_ledger(&exact, &mut numeric, Limits::default()).unwrap();
    assert_eq!(zero.balances[address].exact(), "9");
    exact.markers[1].destructions.get_mut("r0").unwrap().amount = {
        let one = numeric.literal("1").unwrap();
        numeric.burn(&one, "burn").unwrap()
    };
    let zero = ledger::compile_ledger(&exact, &mut numeric, Limits::default()).unwrap();
    assert_eq!(zero.balances[address].exact(), "0");
    exact.acts.clear();
    let no_act = ledger::compile_ledger(&exact, &mut numeric, Limits::default()).unwrap();
    assert_eq!(no_act.counts[address].0, 0);
}

/// Claim: A frame spends one context through ordered binding prices and debits, and refuses a changed charge.
/// Returning the recomputed debit without comparison fails the changed-charge assertion.
/// Renewing the context before debits makes the exact-limit exhaustion disappear.
/// A price step cannot restore a debit because it receives no debit assertion.
/// (´proposal:pnepoch:restoration-order´)
/// ´claim:pnepoch:changed-charge-refuses-within-one-frame-allowance´
/// ´test:crate:changed-charge-refuses-within-one-frame-allowance´
#[test]
fn changed_charge_refuses_within_one_frame_allowance() {
    let mut numeric = context();
    let binding = price(&mut numeric, "1");
    let disclosed = binding.disclosure();
    let charged = numeric
        .consummate(&binding, crate::exact::value::units::ActionCount(1), 1)
        .unwrap();
    let valid = DebitAssertion {
        price: disclosed.clone(),
        boundary: 1,
        charged: charged.charged().clone(),
    };
    let other = numeric.literal("2").unwrap();
    let wrong = DebitAssertion {
        charged: numeric.burn(&other, "burn").unwrap(),
        ..valid.clone()
    };
    let frame = PriceFrame::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let (frame, restored) = frame.price(&disclosed, None).unwrap();
    assert_eq!(restored, binding);
    assert!(matches!(
        frame.into_debits().debit(&wrong, None),
        Err(RestorationError::Debit)
    ));
    let frame = PriceFrame::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let (frame, _) = frame.price(&disclosed, None).unwrap();
    let (_, restored) = frame.into_debits().debit(&valid, None).unwrap();
    assert_eq!(restored.charged().exact(), "1");
    changed_price_refuses(&disclosed);
    // The source frame capture has wall=1, price=1 and charge=1 at both limits.
    // Binding succeeds and debit-price restoration returns Indecisive at 64 and 65 steps.
    // Source 69badaa8881ecde17785311f64be5332af2611aa; addition SHA-256
    // cb03a425bfbd46e60dbfdfb918e9057e158ec54414ceb17d20e8247f28b0734d.
    assert_eq!(disclosed.wall, "1");
    assert_eq!(disclosed.price, "1");
    assert_eq!(disclosed.numeraire.identity(), "nu");
    assert_eq!(disclosed.numeraire.amount().exact(), "1");
    assert_eq!(disclosed.numeraire.amount().unit(), "burn");
    assert_eq!(disclosed.floor, Floor::RationalThreeThirtySevenths);
    assert!(disclosed.ridge.is_none());
    assert_eq!(valid.boundary, 1);
    assert_eq!(valid.charged.exact(), "1");
    for steps in [64, 65] {
        let limits = Limits {
            arithmetic_steps: steps,
            ..Limits::default()
        };
        let frame = PriceFrame::new(limits, ComparisonLimits::new(1000, 1000)).unwrap();
        let (frame, restored) = frame.price(&disclosed, None).unwrap();
        assert_eq!(restored, binding);
        assert!(matches!(
            frame.into_debits().debit(&valid, None),
            Err(RestorationError::Price(crate::preparation::profiled_charge::Error::Numeric(
                crate::exact::value::NumericError::Indecisive
            )))
        ));
    }
    let limits = Limits {
        arithmetic_steps: 65,
        ..Limits::default()
    };
    let renewed = PriceFrame::new(limits, ComparisonLimits::new(1000, 1000)).unwrap();
    let (_, restored) = renewed.into_debits().debit(&valid, None).unwrap();
    assert_eq!(restored.charged().exact(), "1");
    source_frame_completion_boundary(&disclosed, &valid);

    let second_price = price(&mut numeric, "2");
    let second_disclosed = second_price.disclosure();
    let second_debit = numeric
        .consummate(&second_price, crate::exact::value::units::ActionCount(1), 2)
        .unwrap();
    let second = DebitAssertion {
        price: second_disclosed.clone(),
        boundary: 2,
        charged: second_debit.charged().clone(),
    };
    let frame = PriceFrame::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let (frame, first_price) = frame.price(&disclosed, None).unwrap();
    let (frame, next_price) = frame.price(&second_disclosed, None).unwrap();
    assert_eq!(first_price, binding);
    assert_eq!(next_price, second_price);
    let (frame, first_debit) = frame.into_debits().debit(&valid, None).unwrap();
    let (_, next_debit) = frame.debit(&second, None).unwrap();
    assert_eq!(first_debit.charged().exact(), "1");
    assert_eq!(first_debit.boundary(), 1);
    assert_eq!(next_debit.charged().exact(), "2");
    assert_eq!(next_debit.boundary(), 2);

    // One price fits this frame's allowance; renewing it would admit the next price.
    let limits = Limits {
        arithmetic_steps: 64,
        ..Limits::default()
    };
    let frame = PriceFrame::new(limits, ComparisonLimits::new(1000, 1000)).unwrap();
    let (frame, _) = frame.price(&disclosed, None).unwrap();
    assert!(matches!(
        frame.price(&second_disclosed, None),
        Err(RestorationError::Price(crate::preparation::profiled_charge::Error::Numeric(
            crate::exact::value::NumericError::Indecisive
        )))
    ));
}

/// Claim: A malformed ledger refuses at its first boundary, unit, price, replay, arithmetic or solvency condition.
/// Removing a check, or exchanging it with its neighbour, changes the refusal of a named case.
/// (´arg:pnepoch:hard-cuts´)
/// ´claim:pnepoch:malformed-ledger-refuses-at-first-condition´
/// ´test:crate:malformed-ledger-refuses-at-first-condition´
#[test]
fn malformed_ledger_refuses_at_first_condition() {
    let mut numeric = context();
    let good = causes(&mut numeric);
    let one = numeric.literal("1").unwrap();
    let foreign_burn = numeric.burn(&one, "other").unwrap();
    let mut cases = Vec::new();
    let mut push = |name, changed: LedgerCauses, expected| cases.push((name, changed, expected));

    let mut beyond = good.clone();
    beyond.acts[1].boundary = 3;
    push("act beyond last", beyond, ledger::LedgerError::Boundary);
    let mut missing_marker = good.clone();
    missing_marker.markers.pop();
    push("missing last marker", missing_marker, ledger::LedgerError::Boundary);
    let mut first_index = good.clone();
    first_index.markers[0].boundary = 1;
    push("first marker index", first_index, ledger::LedgerError::Boundary);
    let mut first_nonempty = good.clone();
    first_nonempty.markers[0].destructions = good.markers[1].destructions.clone();
    push("first marker contents", first_nonempty, ledger::LedgerError::Boundary);
    let mut no_boundaries = good.clone();
    no_boundaries.boundaries.clear();
    push("no boundaries", no_boundaries, ledger::LedgerError::Boundary);
    let mut prefix_gap = good.clone();
    prefix_gap.boundaries[1].parameters = {
        let mut input = parameter_causes();
        input.input.boundary = 3;
        inputs::bind(input, Limits::default()).unwrap()
    };
    // The first price is foreign too: without the length check the first row would refuse Price.
    prefix_gap.boundaries[0].price = {
        let wall = numeric.computed(&one).unwrap();
        numeric
            .charged_price(&wall, &numeraire("other"), Floor::RationalThreeThirtySevenths)
            .unwrap()
    };
    push("prefix gap", prefix_gap, ledger::LedgerError::Boundary);
    let mut row_boundary = good.clone();
    row_boundary.boundaries[0].parameters = {
        let mut input = parameter_causes();
        input.input.boundary = 2;
        inputs::bind(input, Limits::default()).unwrap()
    };
    push("row boundary", row_boundary, ledger::LedgerError::Boundary);

    let mut wrong = good.clone();
    wrong.markers[1].boundary = 3;
    wrong.markers[1].destructions.get_mut("r0").unwrap().amount = foreign_burn.clone();
    push("boundary before destruction unit", wrong, ledger::LedgerError::Boundary);
    let mut wrong = good.clone();
    wrong.markers[1].destructions.get_mut("r0").unwrap().amount = foreign_burn.clone();
    push("destruction unit", wrong, ledger::LedgerError::Units);

    let mut foreign_price = good.clone();
    foreign_price.boundaries[0].price = {
        let wall = numeric.computed(&one).unwrap();
        numeric
            .charged_price(&wall, &numeraire("other"), Floor::RationalThreeThirtySevenths)
            .unwrap()
    };
    push("foreign price", foreign_price.clone(), ledger::LedgerError::Price);
    foreign_price.markers[1].destructions.get_mut("r0").unwrap().amount = foreign_burn.clone();
    push("price before destruction unit", foreign_price, ledger::LedgerError::Price);

    let mut foreign_unit = good.clone();
    let other_amount = numeric.burn_per_action(&one, "other").unwrap();
    let other_unit = numeric.numeraire("other", &other_amount).unwrap();
    foreign_unit.boundaries[1].parameters = {
        let mut input = parameter_causes();
        input.input.boundary = 2;
        input.input.numeraire = other_unit;
        input.edition.numeraire = input.input.numeraire.clone();
        inputs::bind(input, Limits::default()).unwrap()
    };
    foreign_unit.boundaries[1].price = good.boundaries[0].price.clone();
    push(
        "second numeraire before price",
        foreign_unit.clone(),
        ledger::LedgerError::Units,
    );
    foreign_unit.markers[2].boundary = 3;
    push("marker before second numeraire", foreign_unit, ledger::LedgerError::Boundary);

    for (name, changed, expected) in cases {
        assert_eq!(
            ledger::compile_ledger(&changed, &mut numeric, Limits::default()),
            Err(expected),
            "{name}"
        );
    }

    ledger_replay_and_solvency_refusals(good, &mut numeric, foreign_burn);
}

fn ledger_replay_and_solvency_refusals(good: LedgerCauses, numeric: &mut NumericContext, foreign_burn: BurnAmount) {
    let mut no_comparisons = NumericContext::new(Limits::default(), ComparisonLimits::new(0, 0)).unwrap();
    assert_eq!(
        ledger::compile_ledger(&good, &mut no_comparisons, Limits::default()),
        Err(ledger::LedgerError::Numeric(crate::exact::value::NumericError::Indecisive))
    );
    let mut later = good.clone();
    later.markers[1].destructions.insert(
        "r2".into(),
        Destruction {
            address: "address-2".into(),
            amount: foreign_burn,
        },
    );
    let early_limit = Limits {
        arithmetic_steps: 1,
        ..Limits::default()
    };
    assert!(matches!(
        ledger::compile_ledger(&later, numeric, early_limit),
        Err(ledger::LedgerError::Arithmetic(_))
    ));
    let mut insolvent = good;
    insolvent.markers[1].destructions.clear();
    insolvent.markers[2].destructions.clear();
    insolvent.acts[1].boundary = 1;
    insolvent.acts[1].id.author = "address-3".into();
    insolvent.acts.reverse();
    assert_eq!(
        ledger::compile_ledger(&insolvent, numeric, Limits::default()),
        Err(ledger::LedgerError::InsufficientBalance {
            address: "address-2".into(),
            boundary: 1
        })
    );
}

/// The ledger part of `captured_source_case_keeps_fields_and_refusal`: acts spend the shared allowance in supplied order.
/// Sorting the acts changes the first exhausted operation in the second source record.
/// (´verif:pnepoch:captures´) (´fact:pnepoch:measured-d2´)
pub(super) fn captured_source_ledger_order_keeps_fault() {
    // Source 69badaa8881ecde17785311f64be5332af2611aa; addition SHA-256
    // cb03a425bfbd46e60dbfdfb918e9057e158ec54414ceb17d20e8247f28b0734d.
    let mut setup = context();
    let mut fixture = causes(&mut setup);
    fixture.boundaries.truncate(1);
    fixture.boundaries[0].price = price(&mut setup, "3/2");
    fixture.acts[1].boundary = 1;
    fixture.acts[1].id.author = "address-3".into();
    fixture.markers.truncate(2);
    let first = setup.literal("5/2").unwrap();
    let second = setup.literal("123456789/7").unwrap();
    fixture.markers[1].destructions = BTreeMap::from([
        (
            "r0".into(),
            Destruction {
                address: "address-2".into(),
                amount: setup.burn(&first, "burn").unwrap(),
            },
        ),
        (
            "r1".into(),
            Destruction {
                address: "address-3".into(),
                amount: setup.burn(&second, "burn").unwrap(),
            },
        ),
    ]);
    let source_faults = [
        "Arithmetic(Fault { kind: Exhausted { reason: Limit, budget: ArithmeticSteps, limit: 258, needed: 259 }, location: Location { operation: \"decimal digits\", logical_id: None } })",
        "Arithmetic(Fault { kind: Exhausted { reason: Limit, budget: ArithmeticSteps, limit: 258, needed: 259 }, location: Location { operation: \"rational addition\", logical_id: None } })",
    ];
    for (index, expected) in source_faults.into_iter().enumerate() {
        let limits = Limits {
            arithmetic_steps: 258,
            ..Limits::default()
        };
        let error = ledger::compile_ledger(&fixture, &mut context(), limits).err().unwrap();
        assert_eq!(format!("{error:?}"), expected, "source order {index}");
        fixture.acts.reverse();
    }
}
