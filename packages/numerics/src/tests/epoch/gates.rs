// SPDX-License-Identifier: AGPL-3.0-only
//! Numerical projections of admission/finalize.rs. (´tab:pnepoch:controls´) (´tab:pnepoch:additional´)

use super::{ComparisonLimits, Floor, Limits, NumericContext, numeraire, support};
use crate::{
    evidence::{legacy_input::ActId, solve::Bounds},
    preparation::epoch::{
        compiler::{OrdinaryPrepared, compile_ordinary},
        gates::{Comparison, Effective, FailedGate, GateError, GateOperands, Gates, SolvedRound, Solvency, StampRound},
    },
};
use nrz_cas::{Fault, InvalidCode, Location, limits::BudgetKind};
use std::collections::BTreeMap;

fn subject() -> OrdinaryPrepared {
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let mut prepared = compile_ordinary(&support::fixture(), &mut numeric, Limits::default(), 13).unwrap();
    let half = numeric.literal("1/2").unwrap();
    let wall = numeric.computed(&half).unwrap();
    prepared.last_price = numeric
        .charged_price(&wall, &numeraire("nu"), Floor::RationalThreeThirtySevenths)
        .unwrap();
    let two = numeric.literal("2").unwrap();
    let amount = numeric.burn(&two, "burn").unwrap();
    prepared.view.ledger.balances = BTreeMap::from([("a".into(), amount.clone()), ("b".into(), amount)]);
    prepared
}

fn sequence() -> [ActId; 3] {
    [("a", 1, "Registration"), ("b", 2, "Registration"), ("b", 3, "Opinion")].map(|(author, sequence, family)| ActId {
        author: author.into(),
        sequence,
        family: family.into(),
    })
}

fn begin<'a>(
    prepared: &'a OrdinaryPrepared,
    sequence: Option<&'a [ActId]>,
    arithmetic_steps: u64,
) -> Result<Gates<'a>, GateError> {
    let effective = Effective {
        wall: "2",
        policy_floor: "3",
    };
    Gates::begin(
        &GateOperands {
            prepared,
            sequence,
            effective,
        },
        Limits {
            arithmetic_steps,
            ..Limits::default()
        },
    )
}

fn bounds(lower: &str, upper: &str) -> Bounds {
    Bounds {
        lower: lower.into(),
        upper: upper.into(),
    }
}

fn standing(a: (&str, &str), b: (&str, &str)) -> BTreeMap<String, Bounds> {
    BTreeMap::from([("a".into(), bounds(a.0, a.1)), ("b".into(), bounds(b.0, b.1))])
}

fn rounds(rows: &[BTreeMap<String, Bounds>]) -> Vec<SolvedRound<'_>> {
    rows.iter()
        .zip(10..)
        .map(|(standing, precision)| SolvedRound { precision, standing })
        .collect()
}

fn refinement() -> [BTreeMap<String, Bounds>; 3] {
    [
        standing(("1", "4"), ("4", "4")),
        standing(("2", "4"), ("3", "4")),
        standing(("2", "4"), ("4", "4")),
    ]
}

// Project the consumer's empty branch without constructing any admission.
fn consumer_rounds(gate: Gates<'_>, input: &[SolvedRound<'_>]) -> Result<Vec<StampRound>, GateError> {
    if gate.solvency.is_empty() {
        return Ok(Vec::new());
    }
    gate.finish(input)
}

fn expected(sequence: &[ActId; 3]) -> Vec<StampRound> {
    [
        (10, "1", "4", "3", "0"),
        (11, "2", "3", "8/3", "-1"),
        (12, "2", "4", "10/3", "1"),
    ]
    .into_iter()
    .map(|(precision, a, b, mean, spare)| StampRound {
        precision,
        stamps: BTreeMap::from([
            (sequence[0].clone(), bounds(a, "4")),
            (sequence[1].clone(), bounds(b, "4")),
            (sequence[2].clone(), bounds(b, "4")),
        ]),
        epoch: bounds(mean, "4"),
        headroom: bounds(spare, "3"),
    })
    .collect()
}

/// Claim: Repeated authors pay for every position and each contributes independently to all retained ranges.
/// Recharging, merging, taking a straddle as certain or losing the first refinement changes the source record.
/// (´arg:pnepoch:final-gates´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:final-gates-count-each-act-once-and-pass-only-when-certain´
/// ´test:crate:final-gates-count-each-act-once-and-pass-only-when-certain´
#[test]
fn final_gates_count_each_act_once_and_pass_only_when_certain() {
    let mut prepared = subject();
    let acts = sequence();
    let start = || begin(&prepared, Some(&acts), Limits::default().arithmetic_steps).unwrap();
    let gate = start();
    let debits = [(0, "5/2", "2"), (1, "3", "5/2"), (2, "5/2", "2")].map(|(i, before, after)| Solvency {
        act: acts[i].clone(),
        before: before.into(),
        debit: "1/2".into(),
        after: after.into(),
    });
    assert_eq!(gate.solvency, debits);
    let [first, second, pass] = refinement();
    let missing = BTreeMap::new();
    let calls = [first, second, pass, missing];
    let input = rounds(&calls);
    assert_eq!(consumer_rounds(gate, &input), Ok(expected(&acts)));
    for (count, comparison) in [
        (0, Comparison::IndividualSafety),
        (1, Comparison::IndividualSafety),
        (2, Comparison::EpochPolicy),
    ] {
        assert_eq!(start().finish(&input[..count]), Err(GateError::Indecisive(comparison)));
    }

    let individual = FailedGate::IndividualSafety;
    let policy = FailedGate::EpochPolicy;
    for (a, b, failure) in [
        (("1", "1"), ("5", "5"), individual),
        (("1", "1"), ("1", "1"), individual),
        (("1", "2"), ("1", "1"), individual),
        (("1", "2"), ("2", "2"), policy),
        (("2", "2"), ("3", "3"), policy),
    ] {
        assert_eq!(start().finish(&rounds(&[standing(a, b)])), Err(GateError::Failed(failure)));
    }
    let equality = standing(("2", "2"), ("7/2", "7/2"));
    let passed = start().finish(&rounds(&[equality])).unwrap();
    assert_eq!(passed[0].epoch, bounds("3", "3"));
    assert_eq!(passed[0].headroom, bounds("0", "0"));
    let both = standing(("1", "2"), ("2", "4"));
    assert_eq!(
        start().finish(&rounds(&[both])),
        Err(GateError::Indecisive(Comparison::IndividualSafety))
    );
    let below = standing(("2", "2"), ("3", "7/2"));
    assert_eq!(
        start().finish(&rounds(&[below])),
        Err(GateError::Indecisive(Comparison::EpochPolicy))
    );
    let late = standing(("5", "5"), ("0", "1"));
    assert_eq!(start().finish(&rounds(&[late])), Err(GateError::Failed(individual)));
    let mut renamed = acts.clone();
    renamed[1].family = "Other".into();
    let remapped = begin(&prepared, Some(&renamed), 2000).unwrap();
    assert_eq!(remapped.solvency[1].act, renamed[1]);
    let replacement = remapped.finish(&input).unwrap();
    assert_eq!(replacement, expected(&renamed));
    assert_ne!(replacement, expected(&acts));
    let strict = Gates::begin(
        &GateOperands {
            prepared: &prepared,
            sequence: Some(&acts),
            effective: Effective {
                wall: "5",
                policy_floor: "3",
            },
        },
        Limits::default(),
    )
    .unwrap();
    assert_eq!(strict.finish(&input), Err(GateError::Failed(FailedGate::IndividualSafety)));
    let mut absent = calls[0].clone();
    absent.remove("b");
    assert_eq!(start().finish(&rounds(&[absent])), Err(GateError::Evidence));
    assert!(matches!(begin(&prepared, Some(&acts), 1), Err(GateError::Arithmetic(_))));
    assert_eq!(begin(&prepared, None, 1000).unwrap_err(), GateError::Evidence);
    let empty = begin(&prepared, Some(&[]), 1000).unwrap();
    assert_eq!(empty.solvency, Vec::new());
    assert_eq!(consumer_rounds(empty, &input), Ok(Vec::new()));
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let zero = numeric.literal("0").unwrap();
    prepared
        .view
        .ledger
        .balances
        .insert("a".into(), numeric.burn(&zero, "burn").unwrap());
    let exact = begin(&prepared, Some(&acts), 1000).unwrap();
    assert_eq!(exact.solvency[0].before, "1/2");
    assert_eq!(exact.solvency[0].after, "0");
    prepared.view.ledger.balances.remove("b");
    assert_eq!(begin(&prepared, Some(&acts), 1000).unwrap_err(), GateError::Evidence);
}

/// Claim: On a subject from the preparation call, the balances before the debits are the burns, each act pays the last price in binding order, and an unsafe author is refused although the mean passes.
/// Reading the wall for the price, sorting the acts, averaging over authors or reading the range of someone without an act fails these literals.
/// (´arg:pnepoch:final-gates´) (´proposal:pnepoch:prepared-result´)
/// ´claim:pnepoch:prepared-epoch-pays-from-its-burns-and-shows-an-unsafe-author´
/// ´test:crate:prepared-epoch-pays-from-its-burns-and-shows-an-unsafe-author´
#[test]
fn prepared_epoch_pays_from_its_burns_and_shows_an_unsafe_author() {
    let causes = support::fixture();
    let mut numeric = NumericContext::new(Limits::default(), ComparisonLimits::new(1000, 1000)).unwrap();
    let mut prepared = compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    // The burns are 18, 4 and 6 and the price is 2; the second act of `address-3` takes the rest of its balance.
    let rows = [
        (8, "4", "2"),
        (0, "18", "16"),
        (3, "16", "14"),
        (1, "2", "0"),
        (2, "6", "4"),
        (4, "14", "12"),
        (5, "12", "10"),
        (6, "10", "8"),
        (7, "8", "6"),
    ];
    let debits = rows.map(|(index, before, after)| Solvency {
        act: causes.ledger.acts[index].id.clone(),
        before: before.into(),
        debit: "2".into(),
        after: after.into(),
    });
    let acts = debits.clone().map(|debit| debit.act);
    let steps = Limits::default().arithmetic_steps;
    let start = || begin(&prepared, Some(&acts), steps).unwrap();
    assert_eq!(start().solvency, debits);
    let ranges = |second: &str| -> BTreeMap<String, Bounds> {
        BTreeMap::from([
            ("address-2".into(), bounds("4", "4")),
            ("address-3".into(), bounds(second, second)),
            ("address-4".into(), bounds("9", "9")),
            ("without-an-act".into(), bounds("x", "x")),
        ])
    };
    // Six acts at 4, two at 1 and one at 9 have the mean 35/9, which is above the policy of 3.
    assert_eq!(
        start().finish(&rounds(&[ranges("1")])),
        Err(GateError::Failed(FailedGate::IndividualSafety))
    );
    let passed = start().finish(&rounds(&[ranges("2")])).unwrap();
    assert_eq!(passed[0].epoch, bounds("37/9", "37/9"));
    assert_eq!(passed[0].headroom, bounds("10", "10"));
    // Wall 1 at a numeraire of 2 charges the same 2.
    let [one, two] = ["1", "2"].map(|value| numeric.literal(value).unwrap());
    let amount = numeric.burn_per_action(&two, "burn").unwrap();
    let doubled = numeric.numeraire("nu", &amount).unwrap();
    let wall = numeric.computed(&one).unwrap();
    prepared.last_price = numeric.charged_price(&wall, &doubled, prepared.floor).unwrap();
    assert_eq!(begin(&prepared, Some(&acts), steps).unwrap().solvency, debits);
}

/// Claim: Each round decides for itself, the first defect in binding order is reported, and an epoch without acts passes no round here.
/// Keeping an earlier comparison, passing over a later failure, looking up every author before reading a range or giving an empty epoch a mean changes these refusals.
/// (´arg:pnepoch:final-gates´) (´def:pnepoch:stage-errors´)
/// ´claim:pnepoch:each-round-decides-alone-and-reports-its-first-defect´
/// ´test:crate:each-round-decides-alone-and-reports-its-first-defect´
#[test]
fn each_round_decides_alone_and_reports_its_first_defect() {
    let prepared = subject();
    let acts = sequence();
    let refusal = |order: &[ActId], policy: &str, rows: &[BTreeMap<String, Bounds>]| {
        let operands = GateOperands {
            prepared: &prepared,
            sequence: Some(order),
            effective: Effective {
                wall: "2",
                policy_floor: policy,
            },
        };
        let gate = Gates::begin(&operands, Limits::default()).unwrap();
        gate.finish(&rounds(rows)).unwrap_err()
    };
    let [first, second, pass] = refinement();
    assert_eq!(
        refusal(&acts, "3", &[second, first.clone()]),
        GateError::Indecisive(Comparison::IndividualSafety)
    );
    let unsafe_act = standing(("1", "1"), ("5", "5"));
    assert_eq!(
        refusal(&acts, "3", &[first.clone(), unsafe_act.clone(), pass.clone()]),
        GateError::Failed(FailedGate::IndividualSafety)
    );
    let low_mean = standing(("2", "2"), ("3", "3"));
    assert_eq!(
        refusal(&acts, "3", &[first, low_mean.clone(), pass.clone()]),
        GateError::Failed(FailedGate::EpochPolicy)
    );
    // The mean of a single act is its stamp; the higher range of `b` does not count.
    assert_eq!(
        refusal(&acts[..1], "3", &[low_mean]),
        GateError::Failed(FailedGate::EpochPolicy)
    );

    let malformed = GateError::Arithmetic(Fault::invalid(InvalidCode::Literal, Location::new("rational parsing")));
    let only = |author: &str| BTreeMap::from([(String::from(author), bounds("x", "4"))]);
    assert_eq!(refusal(&acts, "3", &[only("a")]), malformed);
    assert_eq!(refusal(&acts, "3", &[only("b")]), GateError::Evidence);
    // The policy is read for the headroom, before the unsafe act is compared.
    assert_eq!(refusal(&acts, "x", &[unsafe_act]), malformed);
    assert!(matches!(refusal(&[], "3", &[pass]), GateError::Arithmetic(_)));
    assert_eq!(refusal(&[], "3", &[]), GateError::Indecisive(Comparison::IndividualSafety));
}

// The last comparison spends the debit and both earlier rounds' allowance. (´def:pnepoch:allowances´)
pub(super) fn shared_allowance_exhausts_across_steps() {
    let prepared = subject();
    let original = sequence();
    let mut acts = original.clone();
    let rows = refinement();
    for reverse in [false, true] {
        if reverse {
            acts.reverse();
        }
        let run = |limit| begin(&prepared, Some(&acts), limit)?.finish(&rounds(&rows));
        assert_eq!(run(1128), Ok(expected(&original)));
        assert_eq!(
            run(1127),
            Err(GateError::Arithmetic(Fault::exhausted(
                BudgetKind::ArithmeticSteps,
                1127,
                1128,
                Location::new("rational comparison"),
            )))
        );
    }
}
