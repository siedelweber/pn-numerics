//! Projected source support and frozen preparation controls over exact rows.
//! Source support tables and compact-width fixture at 69badaa8881ecde17785311f64be5332af2611aa.
//! (´tab:pnepoch:controls´) (´tab:pnepoch:additional´)

use super::base;
use crate::{
    evidence::legacy_input::{ActId, BaseScore, HeldCoefficient, PublicReference},
    exact::value::NumericContext,
    preparation::epoch::{
        base::{BaseError, CompiledBase, CompiledBaseEntry},
        compiler::{self, CoefficientEvidence, CompileError, PreparationCauses},
        folding::CellError,
        inputs::{self, CheckedParameters, ParameterCauses},
        ledger::{BoundaryRow, CompiledLedger, Destruction, LedgerCauses, LedgerError, MarkerRow, compile_ledger},
        pricing::CoefficientError,
        recipients::RecipientError,
        support::{self, SupportError},
    },
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::limits::Limits;
use std::collections::{BTreeMap, BTreeSet};

fn context(limits: Limits) -> NumericContext {
    NumericContext::new(limits, ComparisonLimits::new(1000, 1000)).unwrap()
}

pub(super) fn fixture() -> PreparationCauses {
    let (checked, mut acts, mut destinations, anchors) = base::fixture();
    let mut relay = acts[4].clone();
    relay.id = ActId {
        author: "address-3".into(),
        sequence: 9,
        family: "Opinion".into(),
    };
    relay.cell.author = "address-3".into();
    relay.cell.incidence[0].1 = PublicReference::Named {
        namespace: "addr".into(),
        name: "address-3".into(),
    };
    relay.cell.incidence[0].2 = PublicReference::Named {
        namespace: "prof".into(),
        name: "address-4".into(),
    };
    relay.coordinates = BTreeMap::from([("polarity".into(), (1, 1)), ("reaction".into(), (1, 1))]);
    destinations.insert(relay.cell.clone(), "address-4".into());
    acts.push(relay);
    let mut setup = context(Limits::default());
    let two = setup.literal("2").unwrap();
    let wall = setup.computed(&two).unwrap();
    let price = setup
        .charged_price(&wall, &checked.input().numeraire, checked.edition().floor)
        .unwrap();
    let destructions = [("address-2", "18"), ("address-3", "4"), ("address-4", "6")]
        .into_iter()
        .enumerate()
        .map(|(index, (address, amount))| {
            let literal = setup.literal(amount).unwrap();
            let amount = setup.burn(&literal, "burn").unwrap();
            (
                format!("r{index}"),
                Destruction {
                    address: address.into(),
                    amount,
                },
            )
        })
        .collect();
    PreparationCauses {
        ledger: LedgerCauses {
            boundaries: vec![BoundaryRow {
                parameters: checked,
                price,
            }],
            markers: vec![
                MarkerRow {
                    boundary: 0,
                    destructions: BTreeMap::new(),
                },
                MarkerRow {
                    boundary: 1,
                    destructions,
                },
            ],
            acts,
        },
        destinations,
        anchors,
    }
}

/// The checked parameters of the fixture, bound again after one change.
fn rebound(checked: &CheckedParameters, change: impl FnOnce(&mut ParameterCauses)) -> CheckedParameters {
    let mut causes = ParameterCauses {
        input: checked.input().clone(),
        edition: checked.edition().clone(),
        profile_domains: super::parameter_causes().profile_domains,
    };
    change(&mut causes);
    inputs::bind(causes, Limits::default()).unwrap()
}

/// Everything that does not depend on the support form is equal in both.
fn assert_forms_agree(ordinary: &compiler::OrdinaryPrepared, compact: &compiler::CompactPrepared) {
    assert_eq!(compact.view.ledger, ordinary.view.ledger);
    assert_eq!(compact.view.cells, ordinary.view.cells);
    assert_eq!(compact.view.coefficients, ordinary.view.coefficients);
    assert_eq!(compact.view.recipients, ordinary.view.recipients);
    assert_eq!(compact.view.base, ordinary.view.base);
    assert_eq!(compact.view.support.boundary, ordinary.view.support.boundary);
    assert_eq!(compact.view.support.sources, ordinary.view.support.sources);
    assert_eq!(compact.view.support.ranges, ordinary.view.support.ranges);
    assert_eq!(compact.view.support.extrema_slots, 9);
    assert_eq!(compact.frozen.last_inputs, ordinary.frozen.last_inputs);
    assert_eq!(compact.frozen.last_wall, ordinary.frozen.last_wall);
    let (compact_view, ordinary_view) = (compact.frozen.view(), ordinary.frozen.view());
    assert_eq!(compact_view.ledger, ordinary_view.ledger);
    assert_eq!(compact_view.base, ordinary_view.base);
    assert_eq!(compact_view.support.sources, ordinary_view.support.sources);
    assert_eq!(compact_view.support.ranges, ordinary_view.support.ranges);
    assert_eq!(compact.last_price, ordinary.last_price);
    assert_eq!(compact.floor, ordinary.floor);
}

/// Both forms over the same causes, each at the exact count of the fixture's rows.
fn both_forms(causes: &PreparationCauses) -> (compiler::OrdinaryPrepared, compiler::CompactPrepared) {
    let mut numeric = context(Limits::default());
    let ordinary = compiler::compile_ordinary(causes, &mut numeric, Limits::default(), 13).unwrap();
    let mut numeric = context(Limits::default());
    let compact = compiler::compile_compact(causes, &mut numeric, Limits::default(), 10).unwrap();
    assert_eq!(ordinary.view.support.products, 13);
    assert_eq!(compact.view.support.support_visits, 10);
    assert_forms_agree(&ordinary, &compact);
    (ordinary, compact)
}

/// The reduced rate of each Actor and the minimum, maximum and width of its contributing range.
fn assert_rates_and_ranges(support: &support::StandingSupport, expected: [(&str, [&str; 4]); 3]) {
    for (actor, [rate, minimum, maximum, width]) in expected {
        let range = &support.ranges[actor];
        assert_eq!(support.sources[actor].reduced_rate, rate);
        assert_eq!(
            (range.minimum.as_str(), range.maximum.as_str(), range.width.as_str()),
            (minimum, maximum, width)
        );
    }
}

fn targets(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| (*value).into()).collect()
}

fn assert_literal_support(ordinary: &compiler::OrdinaryPrepared) {
    let ledger = &ordinary.view.ledger;
    for (actor, count, balance) in [("address-2", 6, "6"), ("address-3", 2, "0"), ("address-4", 1, "4")] {
        assert_eq!(ledger.counts[actor].0, count);
        assert_eq!(ledger.balances[actor].exact(), balance);
    }
    let support = &ordinary.view.support;
    assert_eq!(support.sources.len(), 3);
    assert_eq!(support.ranges.len(), 3);
    for (actor, rate, emission, retained, minimum, maximum, width) in [
        ("address-2", "1", "1/2", "1/2", "1", "1", "0"),
        ("address-3", "0", "0", "1", "0", "1", "1"),
        ("address-4", "4", "1", "0", "1", "4", "3"),
    ] {
        let source = &support.sources[actor];
        assert_eq!(
            (
                source.reduced_rate.as_str(),
                source.emission.as_str(),
                source.retained.as_str()
            ),
            (rate, emission, retained)
        );
        let range = &support.ranges[actor];
        assert_eq!(
            (range.minimum.as_str(), range.maximum.as_str(), range.width.as_str()),
            (minimum, maximum, width)
        );
    }
    assert_eq!(support.products, 13);
    assert_eq!(
        support.by_depth,
        BTreeMap::from([
            (
                1,
                BTreeMap::from([
                    ("address-2".into(), targets(&["address-2", "address-3"])),
                    ("address-3".into(), targets(&["address-3", "address-4"])),
                    ("address-4".into(), targets(&["address-4"])),
                ])
            ),
            (
                2,
                BTreeMap::from([
                    ("address-2".into(), targets(&["address-2", "address-3", "address-4"])),
                    ("address-3".into(), targets(&["address-3", "address-4"])),
                    ("address-4".into(), targets(&["address-4"])),
                ])
            ),
        ])
    );
    assert_eq!(
        support.emitted,
        BTreeMap::from([
            ("address-2".into(), targets(&["address-2", "address-3", "address-4"])),
            ("address-3".into(), targets(&["address-3"])),
            ("address-4".into(), targets(&["address-4"])),
        ])
    );
    assert_eq!(
        support.contributors,
        BTreeMap::from([
            ("address-2".into(), targets(&["address-2"])),
            ("address-3".into(), targets(&["address-2", "address-3"])),
            ("address-4".into(), targets(&["address-2", "address-4"])),
        ])
    );
    assert_eq!(
        ordinary.view.base.rows["address-3"]["address-4"].score,
        crate::evidence::legacy_input::BaseScore::Exact("3".into())
    );
    assert_eq!(ordinary.view.cells.len(), 8);
}

fn assert_support_budget(causes: &PreparationCauses, ordinary: &compiler::OrdinaryPrepared, compact: bool) {
    let parameters = &causes.ledger.boundaries[0].parameters;
    let price = &causes.ledger.boundaries[0].price;
    let ledger = &ordinary.view.ledger;
    let base = &ordinary.view.base;
    let complete = if compact { 526 } else { 496 };
    let limits = Limits {
        arithmetic_steps: complete,
        ..Limits::default()
    };
    let mut numeric = context(Limits::default());
    if compact {
        let value = support::compact::compile_support(parameters, price, ledger, base, &mut numeric, limits, 10).unwrap();
        assert_eq!(value.sources, ordinary.view.support.sources);
        assert_eq!(value.ranges, ordinary.view.support.ranges);
        assert_eq!(value.support_visits, 10);
    } else {
        let value = support::compile_support(parameters, price, ledger, base, &mut numeric, limits, 13).unwrap();
        assert_eq!(value, ordinary.view.support);
    }
    let mut numeric = context(Limits::default());
    let limits = Limits {
        arithmetic_steps: complete - 1,
        ..Limits::default()
    };
    let error = if compact {
        support::compact::compile_support(parameters, price, ledger, base, &mut numeric, limits, 10)
            .err()
            .unwrap()
    } else {
        support::compile_support(parameters, price, ledger, base, &mut numeric, limits, 13)
            .err()
            .unwrap()
    };
    assert_eq!(
        error,
        SupportError::Arithmetic(nrz_cas::Fault::exhausted(
            nrz_cas::limits::BudgetKind::ArithmeticSteps,
            complete - 1,
            complete,
            nrz_cas::Location::new("rational formatting")
        ))
    );
}

/// Claim: Source fractions retain self-support and exact reach in both support forms.
/// Dropping self-retention, propagating zero emission or counting pairs as compact visits breaks these literals.
/// (´verif:pnepoch:standing´)
/// ´claim:pnepoch:support-matches-literal-reach-at-its-exact-limit´
/// ´test:crate:support-matches-literal-reach-at-its-exact-limit´
#[test]
pub(super) fn support_matches_literal_reach_at_its_exact_limit() {
    let causes = fixture();
    let mut numeric = context(Limits::default());
    let ordinary = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    assert_literal_support(&ordinary);
    assert_support_budget(&causes, &ordinary, false);
    assert_support_budget(&causes, &ordinary, true);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 12),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
    let mut numeric = context(Limits::default());
    let compact = compiler::compile_compact(&causes, &mut numeric, Limits::default(), 10).unwrap();
    assert_eq!(compact.view.support.sources, ordinary.view.support.sources);
    assert_eq!(compact.view.support.ranges, ordinary.view.support.ranges);
    assert_eq!(compact.view.support.support_visits, 10);
    assert_eq!(compact.view.support.depth, 2);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_compact(&causes, &mut numeric, Limits::default(), 9),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
    let mut reversed = causes;
    reversed.ledger.acts.reverse();
    let mut numeric = context(Limits::default());
    let ordinary = compiler::compile_ordinary(&reversed, &mut numeric, Limits::default(), 13).unwrap();
    assert_literal_support(&ordinary);
    assert_support_budget(&reversed, &ordinary, false);
    assert_support_budget(&reversed, &ordinary, true);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_ordinary(&reversed, &mut numeric, Limits::default(), 12),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
    let mut numeric = context(Limits::default());
    let compact = compiler::compile_compact(&reversed, &mut numeric, Limits::default(), 10).unwrap();
    assert_eq!(compact.view.support.sources, ordinary.view.support.sources);
    assert_eq!(compact.view.support.ranges, ordinary.view.support.ranges);
    assert_eq!(compact.view.support.support_visits, 10);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_compact(&reversed, &mut numeric, Limits::default(), 9),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
}

/// The sections before support, as literals of the fixture, and the ledger as its own call returns it.
fn assert_earlier_sections(causes: &PreparationCauses, ordinary: &compiler::OrdinaryPrepared) {
    let mut numeric = context(Limits::default());
    let alone = compile_ledger(&causes.ledger, &mut numeric, Limits::default()).unwrap();
    assert_eq!(ordinary.view.ledger, alone);
    let view = &ordinary.view;
    assert_eq!(view.coefficients.len(), 8);
    assert!(view.recipients.iter().map(|row| &row.cell).eq(&view.cells));
    for (act, coefficient, recipient) in [
        (3, "1/2", "address-3"),
        (4, "5/8", "address-3"),
        (6, "1/2", "address-2"),
        (8, "1", "address-4"),
    ] {
        let cell = &causes.ledger.acts[act].cell;
        let evidence = CoefficientEvidence::Exact(coefficient.into());
        assert_eq!(view.coefficients[cell], evidence);
        let row = view.recipients.iter().find(|row| row.cell.identity == *cell).unwrap();
        assert_eq!(row.recipient, recipient);
    }
    let last = &causes.ledger.boundaries[0];
    assert_eq!(ordinary.last_price, last.price);
    assert_eq!(ordinary.floor, last.parameters.edition().floor);
}

/// Claim: Frozen ordinary and compact inputs preserve every field their numerical readers use, and the call returns the ledger and each earlier section unchanged.
/// A changed count, score, source rate or compact depth in the projection breaks field equality.
/// (´proposal:pnepoch:whole-carriers´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:compiled-result-gives-an-equal-frozen-input´
/// ´test:crate:compiled-result-gives-an-equal-frozen-input´
#[test]
fn compiled_result_gives_an_equal_frozen_input() {
    let causes = fixture();
    let mut numeric = context(Limits::default());
    let ordinary = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    let frozen = ordinary.frozen.view();
    let last = &causes.ledger.boundaries[0].parameters;
    let frozen_inputs = ordinary.frozen.last_inputs.as_ref().unwrap();
    assert_eq!(frozen_inputs.parameters.boundary, last.input().boundary);
    assert_eq!(frozen_inputs.parameters.edition, last.input().edition);
    assert_eq!(frozen_inputs.parameters.hop_limit, last.input().hop_limit);
    assert_eq!(frozen_inputs.parameters.depth_mass, last.input().depth_mass);
    assert_eq!(frozen_inputs.constants, last.edition().constants);
    assert_eq!(ordinary.frozen.last_wall.as_deref(), Some("2"));
    assert_eq!(frozen.base.boundary, ordinary.view.base.boundary);
    assert_eq!(frozen.base.edition, ordinary.view.base.edition);
    assert_eq!(
        frozen.base.rows.keys().collect::<Vec<_>>(),
        ordinary.view.base.rows.keys().collect::<Vec<_>>()
    );
    for (actor, count) in &ordinary.view.ledger.counts {
        assert_eq!(frozen.ledger.counts[actor], count.0);
    }
    for (author, row) in &ordinary.view.base.rows {
        for (target, entry) in row {
            assert_eq!(frozen.base.rows[author][target].score, entry.score);
        }
    }
    assert_eq!(frozen.support.sources, ordinary.view.support.sources);
    assert_eq!(frozen.support.ranges, ordinary.view.support.ranges);
    assert_eq!(
        frozen.support.by_depth,
        ordinary.view.support.by_depth.keys().copied().collect()
    );
    assert_eq!(frozen.support.sources["address-2"].reduced_rate, "1");
    assert_eq!(frozen.support.sources["address-2"].emission, "1/2");
    assert_eq!(frozen.ledger.counts["address-2"], 6);
    assert_eq!(
        frozen.base.rows["address-3"]["address-4"].score,
        crate::evidence::legacy_input::BaseScore::Exact("3".into())
    );
    let mut numeric = context(Limits::default());
    let compact = compiler::compile_compact(&causes, &mut numeric, Limits::default(), 10).unwrap();
    let frozen = compact.frozen.view();
    assert_eq!(compact.frozen.last_wall.as_deref(), Some("2"));
    assert_eq!(compact.frozen.last_inputs.as_ref(), ordinary.frozen.last_inputs.as_ref());
    assert_eq!(frozen.ledger, ordinary.frozen.view().ledger);
    assert_eq!(frozen.base, ordinary.frozen.view().base);
    assert_eq!(frozen.support.sources, compact.view.support.sources);
    assert_eq!(frozen.support.ranges, compact.view.support.ranges);
    assert_eq!(frozen.support.depth, compact.view.support.depth);
    assert_eq!(frozen.support.depth, 2);
    assert_eq!(frozen.ledger.counts["address-3"], 2);
    assert_forms_agree(&ordinary, &compact);
    assert_earlier_sections(&causes, &ordinary);
}

/// Claim: The limits given to a joined preparation reach the budget of every stage. In both forms and both supplied orders, each stage in turn is the first to refuse one below its need, with its whole fault, and at that need the call completes.
/// A stage that took the default limits would let the call complete below that need, or leave the refusal to a later stage.
/// Each history makes its stage need more than the stages before it and no less than those after it. The calls that base repeats stay unseen: the same calls have just succeeded under the same limits.
/// (´def:pnepoch:allowances´) (´tab:pnepoch:allowances´) (´tab:pnepoch:joined-limits´)
/// ´claim:pnepoch:joined-arithmetic-limits-reach-their-stages´
/// ´test:crate:joined-arithmetic-limits-reach-their-stages´
#[test]
fn joined_arithmetic_limits_reach_their_stages() {
    // Coefficient: the last opinion of the fixture has both coordinates 1, and the root of 1 takes nine trials.
    let full = fixture();
    // Support: a registration has no coordinates, so cells and coefficients cost next to nothing.
    let mut registrations = full.clone();
    registrations.ledger.acts.truncate(3);

    // Ledger: the burns of 40, 4 and 6 stand there five times, each time under new identities.
    let mut burns = registrations.clone();
    let records = &mut burns.ledger.markers[1].destructions;
    let mut setup = context(Limits::default());
    let forty = setup.literal("40").unwrap();
    let amount = setup.burn(&forty, "burn").unwrap();
    records.get_mut("r0").unwrap().amount = amount;
    let original = records.clone();
    for index in 3..15 {
        records.insert(format!("r{index}"), original[&format!("r{}", index % 3)].clone());
    }

    // Opinions of one author on one target share a cell; both coordinates are one over the denominator.
    let opinions = |denominators: &[i64]| {
        let mut causes = registrations.clone();
        for (sequence, denominator) in (4..).zip(denominators) {
            let mut member = full.ledger.acts[4].clone();
            member.id.sequence = sequence;
            for pair in member.coordinates.values_mut() {
                *pair = (1, *denominator);
            }
            causes.ledger.acts.push(member);
        }
        causes
    };
    // Cells: exact sums over long odd denominators cost the most, and their cost depends on the order. The sum is clipped to 1.
    let mut folded = opinions(&[
        1,
        8_999_999_999_999_999_999,
        8_999_999_999_999_999_997,
        8_999_999_999_999_999_995,
        8_999_999_999_999_999_993,
        8_999_999_999_999_999_991,
        8_999_999_999_999_999_989,
    ]);
    folded.ledger.markers[1].destructions.get_mut("r0").unwrap().amount =
        burns.ledger.markers[1].destructions["r0"].amount.clone();
    // Recipients: they read back what the cells wrote, in fewer steps than the cells spent, so steps cannot single them out.
    // Bytes can: 1/7 and 1/8 fit in three, and their sum 15/56 needs five.
    let spelling = opinions(&[7, 8]);

    // Base: the one coordinate of a publication needs no root, and one Actor leaves little to support.
    let mut article = registrations.clone();
    let mut publication = full.ledger.acts[6].clone();
    article.ledger.acts.truncate(1);
    article.anchors.retain(|name| name == &publication.id.author);
    article.ledger.markers[1].destructions.retain(|name, _| name == "r0");
    publication.id.sequence = 2;
    publication.cell.singleton = Some(publication.id.clone());
    article.ledger.acts.push(publication);

    for reversed in [false, true] {
        for compact in [false, true] {
            let needs_steps = |causes: &PreparationCauses, complete: u64, expected| {
                let steps = |arithmetic_steps| Limits {
                    arithmetic_steps,
                    ..Limits::default()
                };
                assert_joined_boundary(causes, reversed, compact, steps(complete - 1), steps(complete), expected);
            };
            needs_steps(
                &burns,
                1302,
                CompileError::Ledger(LedgerError::Arithmetic(step_fault(1302, "rational formatting"))),
            );
            let complete = if reversed { 1224 } else { 1142 };
            let cells = CellError::Arithmetic(step_fault(complete, "rational addition"));
            needs_steps(&folded, complete, CompileError::Recipients(RecipientError::Cells(cells)));
            let bytes = |literal_bytes| Limits {
                literal_bytes,
                ..Limits::default()
            };
            let fault = nrz_cas::Fault::exhausted(
                nrz_cas::limits::BudgetKind::LiteralBytes,
                4,
                5,
                nrz_cas::Location::new("rational parsing"),
            );
            let parse = CompileError::Recipients(RecipientError::Arithmetic(fault));
            assert_joined_boundary(&spelling, reversed, compact, bytes(4), bytes(5), parse);
            needs_steps(
                &full,
                946,
                CompileError::Coefficient(CoefficientError::Arithmetic(step_fault(946, "rational formatting"))),
            );
            needs_steps(
                &article,
                189,
                CompileError::Base(BaseError::Arithmetic(step_fault(189, "rational formatting"))),
            );
            let complete = if compact { 458 } else { 452 };
            let source = SupportError::Arithmetic(step_fault(complete, "rational formatting"));
            needs_steps(&registrations, complete, CompileError::Support(source));
        }
    }
}

/// Claim: one exact sum of this history is written with 268 bytes, so the joined call refuses under the default limit of 256 and completes with 512.
/// If the calls that base repeats took the default, they would refuse the same valid history.
/// (´def:pnepoch:allowances´) (´tab:pnepoch:joined-limits´)
/// ´claim:pnepoch:joined-limit-above-default-reaches-inner-calls´
/// ´test:crate:joined-limit-above-default-reaches-inner-calls´
#[test]
fn joined_limit_above_default_reaches_inner_calls() {
    let full = fixture();
    let mut causes = full.clone();
    causes.ledger.acts.truncate(3);
    let mut setup = context(Limits::default());
    let credit = setup.literal("100").unwrap();
    causes.ledger.markers[1].destructions.get_mut("r0").unwrap().amount = setup.burn(&credit, "burn").unwrap();
    // Eight small fractions share one cell; their exact sum has a long denominator even though every supplied coordinate fits in i64.
    for index in 0..8 {
        let mut member = full.ledger.acts[4].clone();
        member.id.sequence = u64::try_from(index + 4).unwrap();
        let denominator = 899_999_999_999_999_999_i64 - 2 * index;
        for (name, pair) in &mut member.coordinates {
            *pair = if name == "polarity" { (1, denominator) } else { (0, 1) };
        }
        causes.ledger.acts.push(member);
    }
    let raised = Limits {
        literal_bytes: 512,
        ..Limits::default()
    };
    for compact in [false, true] {
        let fault = nrz_cas::Fault::exhausted(
            nrz_cas::limits::BudgetKind::LiteralBytes,
            256,
            268,
            nrz_cas::Location::new("rational parsing"),
        );
        let refusal = CompileError::Recipients(RecipientError::Arithmetic(fault));
        assert_joined_boundary(&causes, false, compact, Limits::default(), raised.clone(), refusal);
    }
}

fn step_fault(complete: u64, operation: &'static str) -> nrz_cas::Fault {
    nrz_cas::Fault::exhausted(
        nrz_cas::limits::BudgetKind::ArithmeticSteps,
        complete - 1,
        complete,
        nrz_cas::Location::new(operation),
    )
}

/// The call refuses below with the given stage and fault, and completes with the exact limits. Its numeric context has the default limits throughout.
fn assert_joined_boundary(
    causes: &PreparationCauses,
    reversed: bool,
    compact: bool,
    below: Limits,
    exact: Limits,
    refusal: CompileError,
) {
    let mut ordered = causes.clone();
    if reversed {
        ordered.ledger.acts.reverse();
    }
    let prepare = |limits| {
        let mut numeric = context(Limits::default());
        if compact {
            compiler::compile_compact(&ordered, &mut numeric, limits, 1000).map(|_| ())
        } else {
            compiler::compile_ordinary(&ordered, &mut numeric, limits, 1000).map(|_| ())
        }
    };
    assert_eq!(prepare(below), Err(refusal));
    assert_eq!(prepare(exact), Ok(()));
}

/// Claim: Ledger and support spend one exact allowance, with the source's first completion at 358 steps, solvency and every round of the gates another, at 1128, and the initial value of a schedule and its steps a third, at 179.
/// Renewing the context after the ledger makes the 357-step refusal disappear, renewing the gates' allowance after the debits or between rounds the one at 1127, and renewing that of a schedule between its steps the one at 178.
/// (´def:pnepoch:allowances´) (´tab:pnepoch:allowances´)
/// ´claim:pnepoch:shared-allowance-exhausts-across-steps´
/// ´test:crate:shared-allowance-exhausts-across-steps´
#[test]
pub(super) fn shared_allowance_exhausts_across_steps() {
    let causes = fixture();
    for reverse in [false, true] {
        let mut current = causes.clone();
        if reverse {
            current.ledger.acts.reverse();
        }
        for compact in [false, true] {
            let limits = Limits {
                arithmetic_steps: 357,
                ..Limits::default()
            };
            let mut numeric = context(limits.clone());
            let error = if compact {
                compiler::compile_compact(&current, &mut numeric, Limits::default(), 1000)
                    .err()
                    .unwrap()
            } else {
                compiler::compile_ordinary(&current, &mut numeric, Limits::default(), 1000)
                    .err()
                    .unwrap()
            };
            assert_eq!(
                error,
                compiler::CompileError::Support(SupportError::Numeric(crate::exact::value::NumericError::Backend(
                    nrz_cas::Fault::exhausted(
                        nrz_cas::limits::BudgetKind::ArithmeticSteps,
                        357,
                        358,
                        nrz_cas::Location::new("rational formatting")
                    )
                )))
            );
            let limits = Limits {
                arithmetic_steps: 358,
                ..Limits::default()
            };
            let mut numeric = context(limits);
            if compact {
                let result = compiler::compile_compact(&current, &mut numeric, Limits::default(), 1000).unwrap();
                assert_eq!(result.view.support.support_visits, 10);
                assert_eq!(result.view.support.sources["address-2"].emission, "1/2");
            } else {
                let result = compiler::compile_ordinary(&current, &mut numeric, Limits::default(), 1000).unwrap();
                assert_eq!(result.view.support.products, 13);
                assert_eq!(result.view.support.sources["address-2"].emission, "1/2");
            }
        }
    }
    super::gates::shared_allowance_exhausts_across_steps();
    super::schedule::shared_allowance_exhausts_across_steps();
}

/// Claim: An unrelated current preparation or a refusal cannot supply the next standing's values.
/// Reusing a prior compiled result would violate the exact current literals pinned here.
/// (´inv:standing:memorylessness´) (´verif:pnepoch:standing´)
/// ´claim:pnepoch:current-support-ignores-unrelated-and-refused-calls´
/// ´test:crate:current-support-ignores-unrelated-and-refused-calls´
#[test]
fn current_support_ignores_unrelated_and_refused_calls() {
    let causes = fixture();
    let mut numeric = context(Limits::default());
    let baseline = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    let mut unrelated = causes.clone();
    let moved = unrelated.ledger.acts[4].cell.clone();
    unrelated.destinations.insert(moved, "address-2".into());
    let mut numeric = context(Limits::default());
    let other = compiler::compile_ordinary(&unrelated, &mut numeric, Limits::default(), 13).unwrap();
    assert_ne!(other.view.base, baseline.view.base);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 0),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
    let mut numeric = context(Limits::default());
    let repeated = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    assert_eq!(repeated.view, baseline.view);
    assert_eq!(repeated.frozen, baseline.frozen);
    assert_literal_support(&repeated);
    let mut numeric = context(Limits::default());
    let baseline = compiler::compile_compact(&causes, &mut numeric, Limits::default(), 10).unwrap();
    let mut numeric = context(Limits::default());
    let other = compiler::compile_compact(&unrelated, &mut numeric, Limits::default(), 10).unwrap();
    assert_ne!(other.view.base, baseline.view.base);
    let mut numeric = context(Limits::default());
    assert_eq!(
        compiler::compile_compact(&causes, &mut numeric, Limits::default(), 0),
        Err(compiler::CompileError::Support(SupportError::Products))
    );
    let mut numeric = context(Limits::default());
    let repeated = compiler::compile_compact(&causes, &mut numeric, Limits::default(), 10).unwrap();
    assert_eq!(repeated, baseline);
}

fn refusal(
    parameters: &CheckedParameters,
    price: &crate::exact::value::units::ChargedPrice,
    ledger: &CompiledLedger,
    base: &CompiledBase,
    compact: bool,
) -> Option<SupportError> {
    let mut numeric = context(Limits::default());
    if compact {
        support::compact::compile_support(parameters, price, ledger, base, &mut numeric, Limits::default(), 13).err()
    } else {
        support::compile_support(parameters, price, ledger, base, &mut numeric, Limits::default(), 13).err()
    }
}

pub(super) fn exchanged_join_price_refuses() {
    let mut causes = fixture();
    let mut numeric = context(Limits::default());
    let two = numeric.literal("2").unwrap();
    let wall = numeric.computed(&two).unwrap();
    let other = super::numeraire("other");
    let price = numeric
        .charged_price(&wall, &other, causes.ledger.boundaries[0].parameters.edition().floor)
        .unwrap();
    assert_eq!(price.price().exact(), "2");
    causes.ledger.boundaries[0].price = price;
    assert_eq!(
        compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13),
        Err(compiler::CompileError::Ledger(
            crate::preparation::epoch::ledger::LedgerError::Price
        ))
    );
}

/// Each carrier differs from the accepted one in a single place, so only the check of that place refuses it.
fn malformed_carriers_refuse(causes: &PreparationCauses, prepared: &compiler::OrdinaryPrepared, compact: bool) {
    let BoundaryRow { parameters, price } = &causes.ledger.boundaries[0];
    let ledger = &prepared.view.ledger;
    let base = &prepared.view.base;
    let refuse = |ledger: &CompiledLedger, base: &CompiledBase| refusal(parameters, price, ledger, base, compact);
    let mut wrong = base.clone();
    wrong.edition.2 += 1;
    assert_eq!(refuse(ledger, &wrong), Some(SupportError::Boundary));
    let mut wrong = ledger.clone();
    wrong.snapshots[0].boundary += 1;
    assert_eq!(refuse(&wrong, base), Some(SupportError::Boundary));
    let mut wrong = ledger.clone();
    wrong.counts.remove("address-2");
    assert_eq!(refuse(&wrong, base), Some(SupportError::Ledger));
    let mut numeric = context(Limits::default());
    let six = numeric.literal("6").unwrap();
    let foreign = numeric.burn(&six, "other").unwrap();
    let mut wrong = ledger.clone();
    wrong.balances.insert("address-2".into(), foreign);
    assert_eq!(refuse(&wrong, base), Some(SupportError::Ledger));
    let term = |radicand: &str, domain_factor: &str| HeldCoefficient {
        cell: causes.ledger.acts[3].cell.clone(),
        radicand: radicand.into(),
        domain_factor: domain_factor.into(),
    };
    let held = |exact_part: &str, terms: Vec<HeldCoefficient>| BaseScore::Held {
        exact_part: exact_part.into(),
        terms,
    };
    let entered = |target: &str, score: BaseScore| {
        let mut wrong = base.clone();
        let entry = CompiledBaseEntry {
            score,
            cells: BTreeSet::new(),
        };
        wrong.rows.get_mut("address-2").unwrap().insert(target.into(), entry);
        refuse(ledger, &wrong)
    };
    for (name, target, score) in [
        // The absent index is read first; its malformed score would be an arithmetic refusal.
        ("absent index", "outside", BaseScore::Exact("x".into())),
        ("zero diagonal", "address-2", BaseScore::Exact("0".into())),
        ("hold without a term", "address-3", held("1", vec![])),
        ("negative exact part", "address-3", held("-1", vec![term("1/2", "1")])),
        ("zero radicand", "address-3", held("1", vec![term("0", "1")])),
        ("negative factor", "address-3", held("1", vec![term("1/2", "-1")])),
    ] {
        assert_eq!(entered(target, score), Some(SupportError::Base), "{name}");
    }
    let malformed = held("1", vec![term("x", "1")]);
    assert!(matches!(entered("address-3", malformed), Some(SupportError::Arithmetic(_))));
}

/// Claim: Support refuses inconsistent compiled premises before it yields any range.
/// Removing a check of boundary, edition, index, score, held term, diagonal, count, balance or unit accepts its malformed carrier or changes the refusal.
/// (´tab:pnepoch:functions´) (´rule:practice:focused-floor´)
/// ´claim:pnepoch:support-refusals-keep-receiving-premises´
/// ´test:crate:support-refusals-keep-receiving-premises´
#[test]
fn support_refusals_keep_receiving_premises() {
    let causes = fixture();
    let mut numeric = context(Limits::default());
    let prepared = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 13).unwrap();
    let parameters = &causes.ledger.boundaries[0].parameters;
    let price = &causes.ledger.boundaries[0].price;
    let ledger = &prepared.view.ledger;
    let base = &prepared.view.base;
    for compact in [false, true] {
        let mut wrong = base.clone();
        wrong.boundary += 1;
        assert_eq!(
            refusal(parameters, price, ledger, &wrong, compact),
            Some(SupportError::Boundary)
        );
        let mut wrong = base.clone();
        wrong.rows.get_mut("address-2").unwrap().remove("address-2");
        assert_eq!(refusal(parameters, price, ledger, &wrong, compact), Some(SupportError::Base));
        let mut wrong = base.clone();
        wrong.rows.get_mut("address-2").unwrap().get_mut("address-2").unwrap().score =
            crate::evidence::legacy_input::BaseScore::Exact("-1".into());
        assert_eq!(refusal(parameters, price, ledger, &wrong, compact), Some(SupportError::Base));
        let mut missing = ledger.clone();
        missing.counts.get_mut("address-2").unwrap().0 = 0;
        assert_eq!(
            refusal(parameters, price, &missing, base, compact),
            Some(SupportError::Ledger)
        );
        let mut missing = ledger.clone();
        missing.balances.remove("address-2");
        assert_eq!(
            refusal(parameters, price, &missing, base, compact),
            Some(SupportError::Ledger)
        );
        malformed_carriers_refuse(&causes, &prepared, compact);
    }
    let mut numeric = context(Limits::default());
    let four = numeric.literal("4").unwrap();
    let wall = numeric.computed(&four).unwrap();
    let later = numeric
        .charged_price(&wall, &parameters.input().numeraire, parameters.edition().floor)
        .unwrap();
    assert_eq!(
        support::compile_support(parameters, &later, ledger, base, &mut numeric, Limits::default(), 13),
        Err(SupportError::Boundary)
    );
    let mut numeric = context(Limits::default());
    assert_eq!(
        support::compact::compile_support(parameters, &later, ledger, base, &mut numeric, Limits::default(), 13),
        Err(SupportError::Boundary)
    );
}

/// Claim: The last boundary supplies the price and the inputs of the support, an earlier debit keeps its own price, and a rate is taken per numeraire.
/// Reading the first boundary, asking every debit for the last price, or dividing by the count alone fails these literals.
/// (´proposal:pnepoch:preparation´) (´verif:pnepoch:ledger´)
/// ´claim:pnepoch:last-boundary-and-numeraire-decide-the-support´
/// ´test:crate:last-boundary-and-numeraire-decide-the-support´
#[test]
fn last_boundary_and_numeraire_decide_the_support() {
    let mut numeric = context(Limits::default());
    let one = numeric.literal("1").unwrap();
    let wall = numeric.computed(&one).unwrap();
    let mut causes = fixture();
    let mut last = causes.ledger.boundaries[0].clone();
    last.parameters = rebound(&last.parameters, |cause| {
        cause.input.boundary = 2;
    });
    let first = &mut causes.ledger.boundaries[0];
    first.price = numeric
        .charged_price(&wall, &first.parameters.input().numeraire, first.parameters.edition().floor)
        .unwrap();
    causes.ledger.boundaries.push(last);
    // Eight acts pay 1 each and the relay pays 2, so these burns leave the balances of the fixture.
    for (key, amount) in [("r0", "12"), ("r1", "3"), ("r2", "5")] {
        let literal = numeric.literal(amount).unwrap();
        let amount = numeric.burn(&literal, "burn").unwrap();
        causes.ledger.markers[1].destructions.get_mut(key).unwrap().amount = amount;
    }
    let mut marker = causes.ledger.markers[1].clone();
    marker.boundary = 2;
    causes.ledger.markers.push(marker);
    causes.ledger.acts[8].boundary = 2;
    let (ordinary, compact) = both_forms(&causes);
    assert_literal_support(&ordinary);
    assert_eq!(compact.view.support.depth, 2);
    assert_eq!(ordinary.last_price, causes.ledger.boundaries[1].price);
    assert_eq!(ordinary.frozen.last_wall.as_deref(), Some("2"));
    let frozen = ordinary.frozen.last_inputs.as_ref().unwrap();
    assert_eq!(frozen.parameters.boundary, 2);

    // Wall 1 at a numeraire of 2 gives the price of the fixture and half of each of its rates.
    let two = numeric.literal("2").unwrap();
    let amount = numeric.burn_per_action(&two, "burn").unwrap();
    let numeraire = numeric.numeraire("nu", &amount).unwrap();
    let mut causes = fixture();
    let row = &mut causes.ledger.boundaries[0];
    row.parameters = rebound(&row.parameters, |cause| {
        cause.input.numeraire = numeraire.clone();
        cause.edition.numeraire = numeraire.clone();
    });
    let floor = row.parameters.edition().floor;
    row.price = numeric.charged_price(&wall, &numeraire, floor).unwrap();
    assert_eq!(row.price.price().exact(), "2");
    let (ordinary, _) = both_forms(&causes);
    let expected = [
        ("address-2", ["1/2", "1/2", "1/2", "0"]),
        ("address-3", ["0", "0", "1/2", "1/2"]),
        ("address-4", ["2", "1/2", "2", "3/2"]),
    ];
    assert_rates_and_ranges(&ordinary.view.support, expected);
    assert_eq!(ordinary.view.support.sources["address-2"].emission, "1/2");
    assert_eq!(ordinary.view.support.sources["address-4"].emission, "1");
    assert_eq!(ordinary.frozen.last_wall.as_deref(), Some("1"));
}

/// Claim: A depth without mass spends its hop and gives no reach.
/// Passing over the hop changes both counts; counting its reach brings `address-2` into the range of `address-4` and moves the frozen depth.
/// (´verif:pnepoch:standing´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:depth-without-mass-spends-its-hop-and-gives-no-reach´
/// ´test:crate:depth-without-mass-spends-its-hop-and-gives-no-reach´
#[test]
fn depth_without_mass_spends_its_hop_and_gives_no_reach() {
    let mut causes = fixture();
    let row = &mut causes.ledger.boundaries[0];
    row.parameters = rebound(&row.parameters, |cause| {
        cause.input.depth_mass = vec!["one".into(), "zero".into()];
    });
    let (ordinary, compact) = both_forms(&causes);
    let support = &ordinary.view.support;
    assert_eq!(support.by_depth.keys().copied().collect::<Vec<_>>(), [1]);
    assert_eq!(support.emitted["address-2"], targets(&["address-2", "address-3"]));
    let expected = [
        ("address-2", ["1", "1", "1", "0"]),
        ("address-3", ["0", "0", "1", "1"]),
        ("address-4", ["4", "4", "4", "0"]),
    ];
    assert_rates_and_ranges(support, expected);
    assert_eq!(compact.view.support.depth, 1);
    assert_eq!(ordinary.frozen.view().support.by_depth, BTreeSet::from([1]));
    assert_eq!(compact.frozen.view().support.depth, 1);
}

/// Claim: An irrational coefficient stays a hold in the joined call and still reaches its target, while a zero score reaches nobody.
/// Refusing the hold, reading only its exact part, or counting a zero score as reach fails these literals.
/// (´proposal:pnepoch:preparation´) (´verif:pnepoch:fields´)
/// ´claim:pnepoch:held-coefficient-reaches-and-zero-score-does-not´
/// ´test:crate:held-coefficient-reaches-and-zero-score-does-not´
#[test]
fn held_coefficient_reaches_and_zero_score_does_not() {
    let mut causes = fixture();
    causes.ledger.acts[3].coordinates.insert("enthusiasm".into(), (1, 1));
    // At polarity 0 the two Opinions stay with their author, so the outward entry has no exact part.
    for act in &mut causes.ledger.acts[4..6] {
        act.coordinates.insert("polarity".into(), (0, 1));
    }
    let (ordinary, _) = both_forms(&causes);
    assert_literal_support(&ordinary);
    let cell = causes.ledger.acts[3].cell.clone();
    let radicand = String::from("1/2");
    let term = HeldCoefficient {
        cell: cell.clone(),
        radicand: radicand.clone(),
        domain_factor: "8/3".into(),
    };
    let held = BaseScore::Held {
        exact_part: "0".into(),
        terms: vec![term],
    };
    let evidence = CoefficientEvidence::Irrational { radicand };
    assert_eq!(ordinary.view.coefficients[&cell], evidence);
    assert_eq!(ordinary.view.base.rows["address-2"]["address-3"].score, held);
    let frozen = &ordinary.frozen.view().base;
    assert_eq!(frozen.rows["address-2"]["address-3"].score, held);

    let BoundaryRow { parameters, price } = &causes.ledger.boundaries[0];
    let ledger = &ordinary.view.ledger;
    let mut base = ordinary.view.base.clone();
    let row = base.rows.get_mut("address-2").unwrap();
    row.get_mut("address-3").unwrap().score = BaseScore::Exact("0".into());
    let mut numeric = context(Limits::default());
    let reach = support::compile_support(parameters, price, ledger, &base, &mut numeric, Limits::default(), 13).unwrap();
    let expected = [
        ("address-2", ["1", "1", "1", "0"]),
        ("address-3", ["0", "0", "0", "0"]),
        ("address-4", ["4", "4", "4", "0"]),
    ];
    assert_rates_and_ranges(&reach, expected);
    let mut numeric = context(Limits::default());
    let limits = Limits::default();
    let compact = support::compact::compile_support(parameters, price, ledger, &base, &mut numeric, limits, 10).unwrap();
    assert_eq!(compact.ranges, reach.ranges);
}

/// Claim: The first failing stage names the refusal of the joined call, in both forms alike.
/// Each case also has the defect of the next stage, so an exchanged order or a lost nesting changes the refusal.
/// (´def:pnepoch:errors´) (´arg:pnepoch:semantic-joins´)
/// ´claim:pnepoch:first-failing-stage-names-the-refusal´
/// ´test:crate:first-failing-stage-names-the-refusal´
#[test]
fn first_failing_stage_names_the_refusal() {
    let refused = |change: fn(&mut PreparationCauses)| {
        let mut causes = fixture();
        change(&mut causes);
        let mut numeric = context(Limits::default());
        let ordinary = compiler::compile_ordinary(&causes, &mut numeric, Limits::default(), 0).err();
        let mut numeric = context(Limits::default());
        let compact = compiler::compile_compact(&causes, &mut numeric, Limits::default(), 0).err();
        assert_eq!(ordinary, compact);
        ordinary.unwrap()
    };
    assert_eq!(
        refused(|causes| {
            causes.ledger.markers[1].destructions.clear();
            causes.ledger.acts[7].coordinates.insert("polarity".into(), (3, 2));
        }),
        CompileError::Ledger(LedgerError::InsufficientBalance {
            address: "address-2".into(),
            boundary: 1
        })
    );
    assert_eq!(
        refused(|causes| {
            causes.ledger.acts[7].coordinates.insert("polarity".into(), (3, 2));
            causes.ledger.acts[7].cell.family = "unknown".into();
        }),
        CompileError::Recipients(RecipientError::Cells(CellError::Representation))
    );
    assert_eq!(
        refused(|causes| {
            causes.ledger.acts[7].cell.family = "unknown".into();
            causes.ledger.acts[7].cell.author = "outside".into();
        }),
        CompileError::Coefficient(CoefficientError::Representation)
    );
    // The product limit of 0 is the defect of the last stage.
    assert_eq!(
        refused(|causes| causes.ledger.acts[7].cell.author = "outside".into()),
        CompileError::Base(BaseError::ActorIndex)
    );
    assert_eq!(refused(|_| {}), CompileError::Support(SupportError::Products));
}
