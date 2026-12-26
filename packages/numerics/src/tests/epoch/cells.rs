//! Projected cell, coefficient, sign and base controls with literal exact expectations.
//! (´tab:pnepoch:controls´) (´verif:pnepoch:additional´)

use super::parameter_causes;
use crate::{
    evidence::legacy_input::{ActId, BaseScore, CellIdentity, HeldCoefficient, LiteralDefinition, PublicReference, Role},
    preparation::epoch::{
        base,
        folding::{self, CellError, StandingCell},
        inputs,
        ledger::ActRow,
        pricing::{self, CoefficientError},
        recipients,
    },
};
use nrz_cas::limits::Limits;
use std::collections::{BTreeMap, BTreeSet};

fn cell(family: &str, values: &[(&str, &str)]) -> StandingCell {
    StandingCell {
        identity: CellIdentity {
            author: "author".into(),
            family: family.into(),
            incidence: vec![],
            singleton: None,
        },
        members: BTreeSet::new(),
        coordinates: values.iter().map(|(name, value)| ((*name).into(), (*value).into())).collect(),
    }
}

fn assert_mandatory_census() {
    let expected: BTreeMap<_, Vec<_>> = [
        ("Opinion", vec!["polarity", "reaction"]),
        ("Reference", vec!["effort", "enthusiasm"]),
        ("Invitation", vec!["formality", "urgency"]),
        ("Accept", vec!["comfort", "equity"]),
        ("Ratify", vec!["comfort", "equity"]),
        ("Publish", vec!["attachment"]),
        ("Owner", vec!["attachment"]),
        ("Affinity", vec!["association", "attraction"]),
        ("Tag", vec!["confidence", "relevance"]),
        ("Review", vec!["effort", "enthusiasm"]),
        ("Send", vec!["importance"]),
        ("Bid", vec!["generosity", "urgency"]),
        ("Join Request", vec!["formality", "urgency"]),
        ("Participant", vec!["interactivity", "responsibility"]),
        ("Registration", vec![]),
        ("Withdraw", vec![]),
        ("Rescind", vec![]),
        ("Leave", vec![]),
        ("De-invite", vec![]),
    ]
    .into_iter()
    .collect();
    let actual: BTreeMap<_, _> = pricing::MANDATORY_COORDINATES
        .into_iter()
        .map(|(family, names)| {
            let mut names = names.to_vec();
            names.sort_unstable();
            (family, names)
        })
        .collect();
    assert_eq!(actual, expected);
    for (family, names) in &expected {
        let values: Vec<_> = names.iter().map(|name| (*name, "-1/2")).collect();
        assert_eq!(
            pricing::coefficient(&cell(family, &values), Limits::default()).unwrap(),
            if names.is_empty() { "1" } else { "1/2" }
        );
    }
}

fn act(sequence: u64, first: (i64, i64), second: (i64, i64)) -> ActRow {
    let id = ActId {
        author: "author".into(),
        sequence,
        family: "Opinion".into(),
    };
    ActRow {
        id,
        boundary: 1,
        cell: CellIdentity {
            author: "author".into(),
            family: "Opinion".into(),
            incidence: vec![],
            singleton: None,
        },
        coordinates: BTreeMap::from([("polarity".into(), first), ("reaction".into(), second)]),
    }
}

fn source_acts() -> Vec<ActRow> {
    let mut acts = vec![act(1, (3, 4), (1, 2)), act(2, (3, 4), (1, 2)), act(3, (-3, 4), (1, 2))];
    for act in &mut acts {
        act.id.author = "address-2".into();
        act.cell.author = "address-2".into();
        act.cell.incidence = vec![(
            Role::Binary,
            PublicReference::Named {
                namespace: "addr".into(),
                name: "address-2".into(),
            },
            PublicReference::Named {
                namespace: "prof".into(),
                name: "target".into(),
            },
        )];
    }
    acts
}

pub(super) fn source_cells_keep_fields_and_refusal() {
    let mut acts = source_acts();
    for (limit, needed) in [(188, 189), (187, 188)] {
        let error = folding::fold_cells(
            &acts,
            1,
            Limits {
                arithmetic_steps: limit,
                ..Limits::default()
            },
        )
        .err()
        .unwrap();
        assert_eq!(
            error,
            CellError::Arithmetic(nrz_cas::Fault::exhausted(
                nrz_cas::limits::BudgetKind::ArithmeticSteps,
                limit,
                needed,
                nrz_cas::Location::new("rational addition"),
            ))
        );
        let result = folding::fold_cells(
            &acts,
            1,
            Limits {
                arithmetic_steps: needed,
                ..Limits::default()
            },
        )
        .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].identity, acts[0].cell);
        assert_eq!(result[0].members, acts.iter().map(|act| act.id.clone()).collect());
        assert_eq!(
            result[0].coordinates,
            BTreeMap::from([("polarity".into(), "3/4".into()), ("reaction".into(), "1".into())])
        );
        acts.reverse();
    }
}

/// Claim: Complete members sum in their key's supplied order and are clipped once; the coefficient is per cell.
/// Clipping a member before the sum, multiplying by member count or dropping the identity breaks these literals.
/// (´arg:pnepoch:base-cells´)
/// ´claim:pnepoch:cell-members-sum-then-clip-and-weigh-once´
/// ´test:crate:cell-members-sum-then-clip-and-weigh-once´
#[test]
fn cell_members_sum_then_clip_and_weigh_once() {
    let acts = [act(1, (3, 4), (1, 2)), act(2, (3, 4), (1, 2))];
    let folded = folding::fold_cells(&acts, 1, Limits::default()).unwrap();
    assert_eq!(folded.len(), 1);
    assert_eq!(folded[0].identity, acts[0].cell);
    assert_eq!(folded[0].members, acts.iter().map(|act| act.id.clone()).collect());
    assert_eq!(folded[0].coordinates["polarity"], "1");
    assert_eq!(folded[0].coordinates["reaction"], "1");
    assert_eq!(pricing::coefficient(&folded[0], Limits::default()).unwrap(), "1");
    let mut other_cell = acts[1].clone();
    other_cell.cell.incidence = vec![(
        Role::Binary,
        PublicReference::Named {
            namespace: "addr".into(),
            name: "author".into(),
        },
        PublicReference::Named {
            namespace: "prof".into(),
            name: "elsewhere".into(),
        },
    )];
    let split = folding::fold_cells(&[acts[0].clone(), other_cell.clone()], 1, Limits::default()).unwrap();
    assert_eq!(split.len(), 2);
    assert_eq!(split[0].members.len() + split[1].members.len(), 2);
    assert!(
        split
            .iter()
            .any(|cell| cell.identity == other_cell.cell && cell.members == BTreeSet::from([other_cell.id.clone()]))
    );
    let checked = inputs::bind(parameter_causes(), Limits::default()).unwrap();
    let destinations = BTreeMap::from([(folded[0].identity.clone(), "target".into())]);
    let anchors = BTreeSet::from(["author".into(), "target".into()]);
    let compiled = base::compile_base(&checked, &acts, &destinations, &anchors, Limits::default()).unwrap();
    assert_eq!(compiled.rows["author"]["target"].score, BaseScore::Exact("1".into()));
    assert_eq!(
        compiled.rows["author"]["target"].cells,
        BTreeSet::from([acts[0].cell.clone()])
    );
    let cancellation = [act(1, (3, 4), (1, 2)), act(2, (3, 4), (1, 2)), act(3, (-3, 4), (1, 2))];
    let cancelled = folding::fold_cells(&cancellation, 1, Limits::default()).unwrap();
    assert_eq!(cancelled[0].coordinates["polarity"], "3/4");
    assert_eq!(cancelled[0].coordinates["reaction"], "1");
    for (first, second, expected) in [((-4, 4), (-4, 4), "-1"), ((1, 4), (1, 4), "1/2")] {
        let pair = [act(1, first, (1, 2)), act(2, second, (1, 2))];
        let folded = folding::fold_cells(&pair, 1, Limits::default()).unwrap();
        assert_eq!(folded[0].coordinates["polarity"], expected);
        assert_eq!(folded[0].coordinates["reaction"], "1");
    }
    let reversed: Vec<_> = cancellation.into_iter().rev().collect();
    assert_eq!(folding::fold_cells(&reversed, 1, Limits::default()).unwrap(), cancelled);
    let mut invalid = act(3, (5, 4), (1, 1));
    invalid.cell = acts[0].cell.clone();
    assert_eq!(
        folding::fold_cells(&[invalid], 1, Limits::default()),
        Err(CellError::Representation)
    );
    for pair in [(1, 0), (1, -1), (-5, 4), (i64::MIN, 1)] {
        assert_eq!(
            folding::fold_cells(&[act(3, pair, (1, 1))], 1, Limits::default()),
            Err(CellError::Representation)
        );
    }
    let mut missing = act(3, (1, 1), (1, 1));
    missing.coordinates.remove("reaction");
    assert_eq!(
        folding::fold_cells(&[missing], 1, Limits::default()),
        Err(CellError::Representation)
    );
    let mut extra = act(3, (1, 1), (1, 1));
    extra.coordinates.insert("other".into(), (1, 1));
    assert_eq!(
        folding::fold_cells(&[extra], 1, Limits::default()),
        Err(CellError::Representation)
    );
    only_acts_up_to_the_boundary_are_folded();
}

fn only_acts_up_to_the_boundary_are_folded() {
    let mut later = act(2, (1, 2), (1, 2));
    later.boundary = 2;
    let history = [act(1, (1, 4), (1, 2)), later];
    for (boundary, members, polarity) in [(1, 1, "1/4"), (2, 2, "3/4")] {
        let folded = folding::fold_cells(&history, boundary, Limits::default()).unwrap();
        assert_eq!(folded[0].members.len(), members);
        assert_eq!(folded[0].coordinates["polarity"], polarity);
    }
}

/// Claim: Nonsquare products hold their exact radicand, whereas excessive magnitude refuses.
/// Approximating the root or omitting the range check fails these expectations.
/// (´inv:refusal:no-invented-result´)
/// ´claim:pnepoch:nonsquare-product-is-held-and-excess-magnitude-refuses´
/// ´test:crate:nonsquare-product-is-held-and-excess-magnitude-refuses´
#[test]
fn nonsquare_product_is_held_and_excess_magnitude_refuses() {
    assert_mandatory_census();
    for (left, right, expected) in [
        ("1/4", "1", "1/2"),
        ("-1/4", "1", "1/2"),
        ("-1/4", "-1", "1/2"),
        ("0", "-1/3", "0"),
        ("4/9", "1/4", "1/3"),
        ("1", "1", "1"),
    ] {
        assert_eq!(
            pricing::coefficient(
                &cell("Opinion", &[("polarity", left), ("reaction", right)]),
                Limits::default()
            )
            .unwrap(),
            expected
        );
    }
    let squares: BTreeMap<u64, &str> = [(0, "0"), (1, "1/4"), (4, "1/2"), (9, "3/4"), (16, "1")]
        .into_iter()
        .collect();
    for numerator in 0..=16 {
        let value = format!("{numerator}/16");
        let result = pricing::coefficient(
            &cell("Opinion", &[("polarity", &value), ("reaction", "1")]),
            Limits::default(),
        );
        if let Some(expected) = squares.get(&numerator) {
            assert_eq!(result.unwrap(), *expected);
        } else {
            assert!(matches!(result, Err(CoefficientError::Irrational { .. })));
        }
    }
    // The integer squares put sqrt(1/2) strictly between 70/100 and 71/100.
    assert!(70_u64.pow(2) * 2 < 100_u64.pow(2));
    assert!(71_u64.pow(2) * 2 > 100_u64.pow(2));
    assert_eq!(
        pricing::coefficient(&cell("Opinion", &[("polarity", "1/2"), ("reaction", "1")]), Limits::default()),
        Err(CoefficientError::Irrational { radicand: "1/2".into() })
    );
    assert_eq!(
        pricing::coefficient(&cell("Opinion", &[("polarity", "1/4"), ("reaction", "1")]), Limits::default()).unwrap(),
        "1/2"
    );
    let large_square = "10000000000000000000200000000000000000001/1000000000000000000000000000000000000000000";
    assert_eq!(
        pricing::coefficient(
            &cell("Opinion", &[("polarity", large_square), ("reaction", "1")]),
            Limits::default()
        )
        .unwrap(),
        "100000000000000000001/1000000000000000000000"
    );
    assert_eq!(
        pricing::coefficient(&cell("Send", &[("importance", "2")]), Limits::default()),
        Err(CoefficientError::Representation)
    );
    for malformed in [
        cell("unknown", &[]),
        cell("Opinion", &[("polarity", "1")]),
        cell("Registration", &[("extra", "0")]),
        cell("Send", &[("importance", "-2")]),
        cell("Send", &[("attachment", "1")]),
        // The product 1/2 is within range and no square, so only the magnitude of each factor refuses.
        cell("Opinion", &[("polarity", "2"), ("reaction", "1/4")]),
    ] {
        assert_eq!(
            pricing::coefficient(&malformed, Limits::default()),
            Err(CoefficientError::Representation)
        );
    }
    assert!(matches!(
        pricing::coefficient(&cell("Send", &[("importance", "1/0")]), Limits::default()),
        Err(CoefficientError::Arithmetic(_))
    ));
}

/// Claim: A zero domain factor retains the cell and exact self score without evaluating an irrational coefficient.
/// Moving coefficient evaluation ahead of the factor fails this complete base result.
/// (´arg:pnepoch:base-cells´)
/// ´claim:pnepoch:zero-factor-keeps-the-cell-without-a-held-term´
/// ´test:crate:zero-factor-keeps-the-cell-without-a-held-term´
#[test]
fn zero_factor_keeps_the_cell_without_a_held_term() {
    let mut causes = parameter_causes();
    causes.input.domain_weights.insert("Tribal".into(), "zero".into());
    let checked = inputs::bind(causes, Limits::default()).unwrap();
    let source = cell("Opinion", &[("polarity", "1/2"), ("reaction", "1")]);
    let target = "target".to_owned();
    let destinations = BTreeMap::from([(source.identity.clone(), target.clone())]);
    let anchors = BTreeSet::from(["author".to_owned(), target.clone()]);
    let source_act = act(1, (1, 2), (1, 1));
    let compiled = base::compile_base(&checked, &[source_act], &destinations, &anchors, Limits::default()).unwrap();
    let entry = &compiled.rows["author"][&target];
    assert_eq!(entry.score, BaseScore::Exact("0".into()));
    assert_eq!(entry.cells, BTreeSet::from([source.identity]));
    let checked = inputs::bind(parameter_causes(), Limits::default()).unwrap();
    let held = base::compile_base(
        &checked,
        &[act(1, (1, 2), (1, 1))],
        &destinations,
        &anchors,
        Limits::default(),
    )
    .unwrap();
    assert_eq!(
        held.rows["author"][&target].score,
        BaseScore::Held {
            exact_part: "0".into(),
            terms: vec![HeldCoefficient {
                cell: cell("Opinion", &[("polarity", "1/2"), ("reaction", "1")]).identity,
                radicand: "1/2".into(),
                domain_factor: "1".into(),
            }],
        }
    );
    zero_weight_reads_no_domain(&destinations, &anchors);
}

fn zero_weight_reads_no_domain(destinations: &BTreeMap<CellIdentity, String>, anchors: &BTreeSet<String>) {
    let mut causes = parameter_causes();
    causes.edition.constants.push(LiteralDefinition {
        name: "two".into(),
        value: "2".into(),
    });
    causes.input.self_base = "two".into();
    let opinion = causes.input.profiles.iter_mut().find(|p| p.family == "Opinion").unwrap();
    // Binding admits a zero weight on any domain name; the base must not look that domain up.
    opinion.weights.insert("elsewhere".into(), "zero".into());
    let checked = inputs::bind(causes, Limits::default()).unwrap();
    let acts = [act(1, (1, 1), (1, 1))];
    let compiled = base::compile_base(&checked, &acts, destinations, anchors, Limits::default()).unwrap();
    assert_eq!(compiled.rows["author"]["target"].score, BaseScore::Exact("1".into()));
    for actor in ["author", "target"] {
        assert_eq!(compiled.rows[actor][actor].score, BaseScore::Exact("2".into()));
    }
}

/// Claim: Every coordinate must be positive before a supplied anchored target receives a cell.
/// Treating zero as positive or deciding from one coordinate fails the author-retention cases.
/// (´arg:pnepoch:base-cells´)
/// ´claim:pnepoch:cell-without-all-positive-coordinates-stays-with-its-author´
/// ´test:crate:cell-without-all-positive-coordinates-stays-with-its-author´
#[test]
fn cell_without_all_positive_coordinates_stays_with_its_author() {
    let anchors = BTreeSet::from(["author".into(), "target".into()]);
    for (first, second, expected) in [
        (1, 1, "target"),
        (0, 1, "author"),
        (1, 0, "author"),
        (-1, 1, "author"),
        (1, -1, "author"),
    ] {
        let value = act(1, (first, 1), (second, 1));
        let destinations = BTreeMap::from([(value.cell.clone(), "target".into())]);
        let resolved = recipients::resolve_recipients(&[value], 1, &destinations, &anchors, Limits::default()).unwrap();
        assert_eq!(resolved[0].recipient, expected);
    }
    let positive = act(1, (1, 1), (1, 1));
    let destinations = BTreeMap::from([(positive.cell.clone(), "unanchored".into())]);
    assert_eq!(
        recipients::resolve_recipients(&[positive], 1, &destinations, &anchors, Limits::default()).unwrap()[0].recipient,
        "author"
    );
    let positive = act(1, (1, 1), (1, 1));
    assert_eq!(
        recipients::resolve_recipients(&[positive], 1, &BTreeMap::new(), &anchors, Limits::default()).unwrap()[0].recipient,
        "author"
    );
    let malformed = act(1, (0, 1), (5, 4));
    assert_eq!(
        recipients::resolve_recipients(&[malformed], 1, &BTreeMap::new(), &anchors, Limits::default()),
        Err(recipients::RecipientError::Cells(CellError::Representation))
    );
}

/// Claim: The current complete-act cell is derived only from its supplied current acts and allowance.
/// Reusing an unrelated or refused cell breaks the repeated literal coordinates and members.
/// (´verif:pnepoch:standing´) (´inv:standing:memorylessness´)
/// ´claim:pnepoch:current-cells-ignore-unrelated-and-refused-calls´
/// ´test:crate:current-cells-ignore-unrelated-and-refused-calls´
#[test]
fn current_cells_ignore_unrelated_and_refused_calls() {
    let current = source_acts();
    let first = folding::fold_cells(&current, 1, Limits::default()).unwrap();
    assert_eq!(first[0].coordinates["polarity"], "3/4");
    let unrelated = [act(1, (0, 1), (-1, 1))];
    assert_eq!(
        folding::fold_cells(&unrelated, 1, Limits::default()).unwrap()[0].coordinates["polarity"],
        "0"
    );
    assert_eq!(
        folding::fold_cells(&[act(2, (5, 4), (1, 1))], 1, Limits::default()),
        Err(CellError::Representation)
    );
    assert_eq!(folding::fold_cells(&current, 1, Limits::default()).unwrap(), first);
}
