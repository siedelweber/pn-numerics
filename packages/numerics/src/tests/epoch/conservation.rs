//! Six source acts through the joined preparation and the unwrapped procedure.
//! The exact totals come from the burns, counts and price, independently of transport.
//! (´inv:standing:conservation´) (´verif:pnepoch:standing´)

use super::{base, parameter_causes};
use crate::{
    evidence::legacy_input::{BaseScore, FrozenState, LiteralDefinition, Role},
    evidence::transport::TransportInput,
    exact::value::NumericContext,
    legacy::{bound::BoundProcedure, conserved, fence},
    preparation::epoch::{
        compiler::{self, PreparationCauses},
        inputs,
        ledger::{BoundaryRow, Destruction, LedgerCauses, MarkerRow},
    },
    tests::legacy::{
        fixtures,
        oracle::{Fraction, dense_operator},
    },
};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::{
    Rational,
    enclosure::Interval,
    limits::{Budget, Limits},
};
use std::collections::{BTreeMap, BTreeSet};

fn limits() -> Limits {
    Limits {
        work: 100_000_000_000,
        arithmetic_steps: 100_000_000,
        output_bytes: 134_217_728,
        proof_nodes: 100_000,
        literal_bytes: 4096,
        ..Limits::default()
    }
}

fn numeric() -> NumericContext {
    NumericContext::new(limits(), ComparisonLimits::new(1_000_000, 1_000_000)).unwrap()
}

fn source_parameters(setup: &mut NumericContext) -> inputs::CheckedParameters {
    let tenth = setup.literal("1/10").unwrap();
    let amount = setup.burn_per_action(&tenth, "burn").unwrap();
    let nu = setup.numeraire("nu", &amount).unwrap();
    let mut causes = parameter_causes();
    causes.input.numeraire = nu.clone();
    causes.edition.numeraire = nu;
    for value in causes.input.domain_weights.values_mut() {
        *value = "one".into();
    }
    for (name, value) in [
        ("partition-shape-first", "1"),
        ("partition-shape-second", "1/2"),
        ("partition-shape-third", "1/4"),
        ("partition-shape-fourth", "1/8"),
        ("partition-mass-first", "1/2"),
        ("partition-mass-second", "1/4"),
        ("partition-mass-third", "1/8"),
        ("partition-mass-fourth", "1/8"),
    ] {
        causes.edition.constants.push(LiteralDefinition {
            name: name.into(),
            value: value.into(),
        });
    }
    causes.input.depth_mass = [
        "partition-mass-first",
        "partition-mass-second",
        "partition-mass-third",
        "partition-mass-fourth",
    ]
    .map(str::to_owned)
    .to_vec();
    inputs::bind(causes, limits()).unwrap()
}

fn source_six_acts() -> compiler::OrdinaryPrepared {
    let mut setup = numeric();
    let checked = source_parameters(&mut setup);
    let wall_literal = setup.literal("3/37").unwrap();
    let wall = setup.computed(&wall_literal).unwrap();
    let price = setup
        .charged_price(&wall, &checked.input().numeraire, checked.edition().floor)
        .unwrap();
    let mut acts = Vec::new();
    let mut destinations = BTreeMap::new();
    for (index, (author, target)) in [("a", "b"), ("b", "c"), ("c", "a")].into_iter().enumerate() {
        let sequence = u64::try_from(index * 2 + 1).unwrap();
        let registration = base::row(
            sequence,
            author,
            "Registration",
            vec![(Role::Binary, base::named("addr", author), base::named("prof", author))],
            &[],
        );
        destinations.insert(registration.cell.clone(), author.into());
        acts.push(registration);
        let opinion = base::row(
            sequence + 1,
            author,
            "Opinion",
            vec![(Role::Binary, base::named("addr", author), base::named("prof", target))],
            &[("polarity", 1, 1), ("reaction", 1, 1)],
        );
        destinations.insert(opinion.cell.clone(), target.into());
        acts.push(opinion);
    }
    acts.reverse();
    let destructions = [("c", "3/185"), ("b", "9/370"), ("a", "77/185")]
        .into_iter()
        .enumerate()
        .map(|(index, (address, value))| {
            let literal = setup.literal(value).unwrap();
            (
                format!("r{index}"),
                Destruction {
                    address: address.into(),
                    amount: setup.burn(&literal, "burn").unwrap(),
                },
            )
        })
        .collect();
    compiler::compile_ordinary(
        &PreparationCauses {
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
            anchors: BTreeSet::from(["a".into(), "b".into(), "c".into()]),
        },
        &mut numeric(),
        limits(),
        1_000_000,
    )
    .unwrap()
}

fn sum<'a>(values: impl Iterator<Item = &'a Interval>, budget: &mut Budget) -> Interval {
    let zero = Rational::parse("0", budget).unwrap();
    values.fold(Interval::singleton(&zero, budget).unwrap(), |total, value| {
        Interval::new(
            total.lower().add(value.lower(), budget).unwrap(),
            total.upper().add(value.upper(), budget).unwrap(),
            budget,
        )
        .unwrap()
    })
}

fn contains(value: &Interval, exact: &Rational, budget: &mut Budget) {
    assert!(!value.lower().compare(exact, budget).unwrap().is_gt());
    assert!(!value.upper().compare(exact, budget).unwrap().is_lt());
}

fn assert_width(value: &Interval, expected: &str, budget: &mut Budget) {
    let width = value.upper().sub(value.lower(), budget).unwrap();
    assert_eq!(width, Rational::parse(expected, budget).unwrap());
}

fn zero_products(state: &FrozenState) -> Vec<Vec<Fraction>> {
    let names = ["a", "b", "c"];
    let zero = Fraction(0, 1);
    let base: Vec<Vec<_>> = names
        .iter()
        .map(|source| {
            names
                .iter()
                .map(|target| match state.view.base.rows[*source].get(*target) {
                    Some(entry) => match &entry.score {
                        BaseScore::Exact(value) => Fraction::parse(value),
                        BaseScore::Held { .. } => panic!("the declared source cycle has exact base scores"),
                    },
                    None => zero,
                })
                .collect()
        })
        .collect();
    let mass = [Fraction(1, 2), Fraction(1, 4), Fraction(1, 8), Fraction(1, 8)];
    let emission = names.map(|name| Fraction::parse(&state.view.support.sources[name].emission));
    dense_operator(&vec![base; mass.len()], &mass, &emission)
}

fn assert_zero_products(row: &BTreeMap<usize, Interval>, expected: &[Fraction], budget: &mut Budget) {
    let zero = Rational::parse("0", budget).unwrap();
    for (target, fraction) in expected.iter().enumerate() {
        let exact = Rational::parse(&format!("{}/{}", fraction.0, fraction.1), budget).unwrap();
        let actual = row.get(&target);
        assert_eq!(actual.map(Interval::lower), actual.map(Interval::upper));
        assert_eq!(actual.map_or(&zero, Interval::lower), &exact);
    }
}

fn assert_source_self_scores(state: &FrozenState) {
    for name in ["a", "b", "c"] {
        let Some(BaseScore::Exact(score)) = state.view.base.rows[name].get(name).map(|entry| &entry.score) else {
            panic!("the declared source cycle has a self base score for {name}");
        };
        assert_eq!(score, "2");
    }
}

fn assert_source_inputs(input: &TransportInput<Interval>, budget: &mut Budget) {
    let two = Rational::parse("2", budget).unwrap();
    for (index, (rate, emission)) in [("2", "1"), ("3/74", "1/2"), ("0", "0")].into_iter().enumerate() {
        contains(&input.counts[index], &two, budget);
        contains(&input.rates[index], &Rational::parse(rate, budget).unwrap(), budget);
        let expected = Rational::parse(emission, budget).unwrap();
        assert_eq!(input.emission[index].lower(), &expected);
        assert_eq!(input.emission[index].upper(), &expected);
    }
}

fn assert_zero_standing(value: &Interval, expected: &str, budget: &mut Budget) {
    let exact = Rational::parse(expected, budget).unwrap();
    assert_eq!(value.lower(), &exact);
    assert_eq!(value.upper(), &exact);
}

/// Claim: The source's six-act closed cycle keeps each emitted row, all six acts and their
/// exact total balance at a positive rung and zero; zero agrees with a dense exact-fraction
/// operator over the frozen base, its emissions and four declared depth masses,
/// independent of the map; the individual zero-rung standings are exact.
/// (´inv:standing:conservation´) (´verif:pnepoch:standing´)
/// ´claim:pnlegacy:compiled-conservation´
/// ´test:crate:compiled-conservation´
#[test]
fn compiled_conservation() {
    let prepared = source_six_acts();
    for (name, expected_balance) in [("a", "2/5"), ("b", "3/370"), ("c", "0")] {
        assert_eq!(prepared.view.ledger.counts[name].0, 2);
        assert_eq!(prepared.view.ledger.balances[name].exact(), expected_balance);
    }
    let state = prepared.frozen;
    assert_source_self_scores(&state);
    let before = state.view.clone();
    let mut policy = fixtures::fence_procedure(&state);
    policy.grid = vec!["1/64".into(), "0".into()];
    policy.precision = crate::evidence::solve::Precision::AbsoluteWidthBits(vec![9]);
    policy.endpoint_grid = "1/65536".into();
    policy.maximum_iterations = 1;
    policy.maximum_work = limits().work;
    policy.maximum_solve_work = limits().work;
    policy.maximum_replay_work = limits().work;
    policy.fence.as_mut().unwrap().shape = [
        "partition-shape-first",
        "partition-shape-second",
        "partition-shape-third",
        "partition-shape-fourth",
    ]
    .map(str::to_owned)
    .to_vec();
    let enclosure = policy.enclosure.as_mut().unwrap();
    enclosure.store = limits();
    enclosure.operation = limits();
    enclosure.refinement.precision = 9;
    enclosure.refinement.reduction_ceiling = 4;
    let mut budget = Budget::new(limits()).unwrap();
    let one = Rational::parse("1", &mut budget).unwrap();
    let count = Rational::parse("6", &mut budget).unwrap();
    let balance = Rational::parse("151/370", &mut budget).unwrap();
    let zero_products = zero_products(&state);
    for rung in ["1/64", "0"] {
        policy.grid = if rung == "0" {
            vec!["0".into()]
        } else {
            vec![rung.into(), "0".into()]
        };
        let bound = BoundProcedure::new(&state, policy.clone(), limits()).unwrap();
        let selected = fence::search(&bound, None).unwrap();
        assert_eq!(selected.selected.as_deref(), Some(rung));
        let record = conserved::solve(&bound, &selected).unwrap();
        conserved::replay(&bound, &record).unwrap();
        let map = &record.rounds.last().unwrap().certified;
        assert_source_inputs(&map.transport_input, &mut budget);
        for (index, row) in map.transport.emitted.iter().enumerate() {
            let total = sum(row.values(), &mut budget);
            contains(&total, &one, &mut budget);
            let source_width = if rung == "0" {
                "0"
            } else {
                [
                    "196396673160554638361698191757799197/321585625680024469493369038608856514560",
                    "48761059757846647842305738027610853402571/159598952053331309414826296708598502644744192",
                    "0",
                ][index]
            };
            assert_width(&total, source_width, &mut budget);
            if rung == "0" {
                assert_zero_products(row, &zero_products[index], &mut budget);
                assert_zero_standing(
                    &map.transport.standing[index],
                    ["8377/4551", "5111/7326", "6169/41070"][index],
                    &mut budget,
                );
            }
        }
        let count_total = sum(map.transport.denominator.iter(), &mut budget);
        contains(&count_total, &count, &mut budget);
        assert_width(
            &count_total,
            if rung == "0" {
                "0"
            } else {
                "941008430946011456115832099606566084188427848915219/513518642380405460194559359049153783902893812911964160"
            },
            &mut budget,
        );
        let numerator = sum(map.transport.numerator.iter(), &mut budget);
        let nu = Rational::parse("1/10", &mut budget).unwrap();
        let transported = Interval::new(
            numerator.lower().mul(&nu, &mut budget).unwrap(),
            numerator.upper().mul(&nu, &mut budget).unwrap(),
            &mut budget,
        )
        .unwrap();
        contains(&transported, &balance, &mut budget);
        assert_width(
            &transported,
            if rung == "0" {
                "0"
            } else {
                "7814226939942245737322448794792873464799444535294101/31666982946791670045331160474697816674011785129571123200"
            },
            &mut budget,
        );
        assert_eq!(state.view, before);
    }
}
