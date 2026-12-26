//! Source base-table projection with independent exact row expectations.
//! (´tab:pnepoch:controls´) (´verif:pnepoch:fields´)

use super::parameter_causes;
use crate::{
    evidence::legacy_input::{ActId, BaseScore, CellIdentity, HeldCoefficient, LiteralDefinition, PublicReference, Role},
    preparation::epoch::{base, inputs, ledger::ActRow},
};
use nrz_cas::limits::Limits;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn named(namespace: &str, name: &str) -> PublicReference {
    PublicReference::Named {
        namespace: namespace.into(),
        name: name.into(),
    }
}

pub(super) fn row(
    sequence: u64,
    author: &str,
    family: &str,
    incidence: Vec<(Role, PublicReference, PublicReference)>,
    coordinates: &[(&str, i64, i64)],
) -> ActRow {
    let id = ActId {
        author: author.into(),
        sequence,
        family: family.into(),
    };
    ActRow {
        id: id.clone(),
        boundary: 1,
        cell: CellIdentity {
            author: author.into(),
            family: family.into(),
            incidence,
            singleton: (!matches!(family, "Opinion" | "Reference" | "Invitation")).then_some(id),
        },
        coordinates: coordinates.iter().map(|(name, n, d)| ((*name).into(), (*n, *d))).collect(),
    }
}

pub(super) fn fixture() -> (
    inputs::CheckedParameters,
    Vec<ActRow>,
    BTreeMap<CellIdentity, String>,
    BTreeSet<String>,
) {
    let mut causes = parameter_causes();
    causes.input.domain_weights.insert("Epistemic".into(), "two".into());
    causes.input.domain_weights.insert("Tribal".into(), "three".into());
    causes.input.domain_weights.insert("Economic".into(), "four".into());
    causes.edition.constants.extend(
        [("two", "2"), ("three", "3"), ("four", "4")].map(|(name, value)| LiteralDefinition {
            name: name.into(),
            value: value.into(),
        }),
    );
    let reference = causes.input.profiles.iter_mut().find(|p| p.family == "Reference").unwrap();
    reference.weights = BTreeMap::from([("Epistemic".into(), "third".into()), ("Tribal".into(), "rest".into())]);
    let checked = inputs::bind(causes, Limits::default()).unwrap();
    let anchors = BTreeSet::from(["address-2".into(), "address-3".into(), "address-4".into()]);
    let mut acts = Vec::new();
    for (sequence, author) in [(1, "address-2"), (2, "address-3"), (3, "address-4")] {
        acts.push(row(
            sequence,
            author,
            "Registration",
            vec![(Role::Binary, named("addr", author), named("prof", author))],
            &[],
        ));
    }
    let middle = named("name", "citing-artifact");
    acts.push(row(
        4,
        "address-2",
        "Reference",
        vec![
            (Role::A, named("addr", "address-2"), middle.clone()),
            (Role::T, middle, named("prof", "address-3")),
        ],
        &[("effort", 1, 2), ("enthusiasm", 1, 2)],
    ));
    for (sequence, polarity_denominator, reaction_denominator) in [(5, 2, 8), (6, 8, 2)] {
        acts.push(row(
            sequence,
            "address-2",
            "Opinion",
            vec![(Role::Binary, named("addr", "address-2"), named("prof", "address-3"))],
            &[("polarity", 1, polarity_denominator), ("reaction", 1, reaction_denominator)],
        ));
    }
    acts.push(row(
        7,
        "address-2",
        "Publish",
        vec![(
            Role::Binary,
            named("addr", "address-2"),
            PublicReference::Minted(ActId {
                author: "content-author".into(),
                sequence: 99,
                family: "Publish".into(),
            }),
        )],
        &[("attachment", 1, 2)],
    ));
    acts.push(row(
        8,
        "address-2",
        "Opinion",
        vec![(Role::Binary, named("addr", "address-2"), named("name", "artifact"))],
        &[("polarity", 1, 2), ("reaction", 1, 2)],
    ));
    let destinations = acts
        .iter()
        .map(|act| {
            let target = if matches!(act.id.sequence, 4..=6) {
                "address-3"
            } else {
                &act.id.author
            };
            (act.cell.clone(), target.into())
        })
        .collect();
    (checked, acts, destinations, anchors)
}

pub(super) fn exchanged_cell_author_refuses() {
    let (checked, mut acts, destinations, anchors) = fixture();
    acts[0].cell.author = "outside".into();
    assert_eq!(
        base::compile_base(&checked, &acts, &destinations, &anchors, Limits::default()),
        Err(base::BaseError::ActorIndex)
    );
}

fn assert_first_completion(
    checked: &inputs::CheckedParameters,
    order: &[ActRow],
    destinations: &BTreeMap<CellIdentity, String>,
    anchors: &BTreeSet<String>,
    expected: &base::CompiledBase,
) {
    let below = base::compile_base(
        checked,
        order,
        destinations,
        anchors,
        Limits {
            arithmetic_steps: 914,
            ..Limits::default()
        },
    );
    assert_eq!(
        below,
        Err(base::BaseError::Coefficient(
            crate::preparation::epoch::pricing::CoefficientError::Arithmetic(nrz_cas::Fault::exhausted(
                nrz_cas::limits::BudgetKind::ArithmeticSteps,
                914,
                915,
                nrz_cas::Location::new("rational formatting")
            ))
        ))
    );
    assert_eq!(
        base::compile_base(
            checked,
            order,
            destinations,
            anchors,
            Limits {
                arithmetic_steps: 915,
                ..Limits::default()
            }
        )
        .unwrap(),
        *expected
    );
}

/// Claim: The closed Actor index keeps unnormalized self and outward rows and one coefficient per folded cell.
/// Multiplying by members, normalizing a row or losing a cell identity breaks the source's literal fractions.
/// (´arg:pnepoch:base-cells´)
/// ´claim:pnepoch:base-rows-keep-source-fractions-and-cells´
/// ´test:crate:base-rows-keep-source-fractions-and-cells´
#[test]
pub(super) fn base_rows_keep_source_fractions_and_cells() {
    let (checked, acts, destinations, anchors) = fixture();
    let result = base::compile_base(&checked, &acts, &destinations, &anchors, Limits::default()).unwrap();
    assert_eq!(result.boundary, 1);
    assert_eq!(result.edition, checked.input().edition);
    assert_eq!(result.rows.len(), 3);
    assert_eq!(result.rows["address-2"].len(), 2);
    assert_eq!(result.rows["address-3"].len(), 1);
    assert_eq!(result.rows["address-4"].len(), 1);
    assert_eq!(result.rows["address-2"]["address-2"].score, BaseScore::Exact("11/2".into()));
    assert_eq!(
        result.rows["address-2"]["address-2"].cells,
        BTreeSet::from([acts[0].cell.clone(), acts[6].cell.clone(), acts[7].cell.clone()])
    );
    assert_eq!(result.rows["address-2"]["address-3"].score, BaseScore::Exact("77/24".into()));
    assert_eq!(
        result.rows["address-2"]["address-3"].cells,
        BTreeSet::from([acts[3].cell.clone(), acts[4].cell.clone()])
    );
    for actor in ["address-3", "address-4"] {
        assert_eq!(result.rows[actor][actor].score, BaseScore::Exact("2".into()));
    }
    assert_eq!(
        result.rows["address-3"]["address-3"].cells,
        BTreeSet::from([acts[1].cell.clone()])
    );
    assert_eq!(
        result.rows["address-4"]["address-4"].cells,
        BTreeSet::from([acts[2].cell.clone()])
    );
    let reverse: Vec<_> = acts.iter().rev().cloned().collect();
    assert_eq!(
        base::compile_base(&checked, &reverse, &destinations, &anchors, Limits::default()).unwrap(),
        result
    );
    for order in [&acts[..], &reverse[..]] {
        assert_first_completion(&checked, order, &destinations, &anchors, &result);
    }
    let mut unanchored = reverse[0].clone();
    unanchored.cell.author = "outside".into();
    // Its profile is unknown too, so an exchanged order shows.
    unanchored.cell.family = "unknown".into();
    assert_eq!(
        base::compile_base(&checked, &[unanchored], &BTreeMap::new(), &anchors, Limits::default()),
        Err(base::BaseError::ActorIndex)
    );
    let mut unknown = reverse[0].clone();
    unknown.cell.family = "unknown".into();
    assert_eq!(
        base::compile_base(&checked, &[unknown], &BTreeMap::new(), &anchors, Limits::default()),
        Err(base::BaseError::Input(inputs::InputError::MissingProfile))
    );
    assert!(
        base::compile_base(&checked, &[], &BTreeMap::new(), &BTreeSet::new(), Limits::default())
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        base::compile_base(&checked, &acts, &destinations, &anchors, Limits::default()).unwrap(),
        result
    );
    let mut held_acts = acts.clone();
    held_acts[3].coordinates.insert("enthusiasm".into(), (1, 1));
    let held = base::compile_base(&checked, &held_acts, &destinations, &anchors, Limits::default()).unwrap();
    let BaseScore::Held { exact_part, terms } = &held.rows["address-2"]["address-3"].score else {
        panic!("the nonsquare source coefficient must remain held")
    };
    assert_eq!(exact_part, "15/8");
    assert_eq!(terms.len(), 1);
    assert_eq!(terms[0].radicand, "1/2");
    assert_eq!(terms[0].domain_factor, "8/3");
}

/// Claim: Each irrational cell adds its own term in cell order, and an exact cell after a hold still adds to the exact part.
/// Keeping only the last term, or losing a value that follows a hold, fails these literals.
/// (´arg:pnepoch:base-cells´)
/// ´claim:pnepoch:irrational-terms-add-up-beside-the-exact-part´
/// ´test:crate:irrational-terms-add-up-beside-the-exact-part´
#[test]
fn irrational_terms_add_up_beside_the_exact_part() {
    let checked = inputs::bind(parameter_causes(), Limits::default()).unwrap();
    let anchors = BTreeSet::from(["address-2".into(), "address-3".into()]);
    let act = |sequence, family, coordinates| row(sequence, "address-2", family, vec![], coordinates);
    let acts = [
        act(1, "Invitation", &[("urgency", 1, 2), ("formality", 1, 1)]),
        act(2, "Opinion", &[("polarity", 1, 1), ("reaction", 1, 4)]),
        act(3, "Reference", &[("enthusiasm", 1, 1), ("effort", 1, 3)]),
    ];
    let destinations: BTreeMap<_, _> = acts.iter().map(|act| (act.cell.clone(), "address-3".into())).collect();
    let result = base::compile_base(&checked, &acts, &destinations, &anchors, Limits::default()).unwrap();
    let term = |act: &ActRow, radicand: &str| HeldCoefficient {
        cell: act.cell.clone(),
        radicand: radicand.into(),
        domain_factor: "1".into(),
    };
    assert_eq!(
        result.rows["address-2"]["address-3"].score,
        BaseScore::Held {
            exact_part: "1/2".into(),
            terms: vec![term(&acts[0], "1/2"), term(&acts[2], "1/3")],
        }
    );
}
