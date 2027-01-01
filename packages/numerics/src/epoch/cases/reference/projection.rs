//! The question of both calls in the carriers of the closed calculation (´verif:pnfirst:reference´).
//! The selected rows have no earlier acts, textual keys and one byte for each act.
use super::*;
use crate::evidence::legacy_input::{ActId, CellIdentity, PublicReference, Role};
use crate::exact::value::units::Numeraire;
use old::{
    compiler::PreparationCauses,
    inputs as parameters,
    ledger::{ActRow, BoundaryRow, Destruction, LedgerCauses, MarkerRow},
};

pub(super) fn text(key: &Key) -> &str {
    std::str::from_utf8(&key.bytes).unwrap()
}

/// The closed calculation numbers acts from one. Adding one to the byte keeps their order.
pub(super) fn sequence(act: &Key) -> u64 {
    let [byte] = act.bytes.as_slice() else {
        panic!("not one byte: {act:?}")
    };
    u64::from(*byte) + 1
}

/// The number and the unit that this value itself carries.
pub(super) fn cash(value: &Value) -> (&str, &str) {
    let (Quantity::Amount(unit) | Quantity::AmountPerAct(unit)) = &value.quantity else {
        panic!("no amount: {value:?}")
    };
    (&value.number.0, text(unit))
}

pub(super) fn numeraire(value: &Value, numeric: &mut NumericContext) -> Numeraire {
    let (number, unit) = cash(value);
    let scale = numeric.literal(number).unwrap();
    let amount = numeric.burn_per_action(&scale, unit).unwrap();
    numeric.numeraire(unit, &amount).unwrap()
}

fn named(namespace: &str, key: &Key) -> PublicReference {
    PublicReference::Named {
        namespace: namespace.into(),
        name: text(key).into(),
    }
}

// The closed carrier has two signed integers for a coordinate. A wider one has no projection.
fn pair(number: &str) -> Option<(i64, i64)> {
    let (numerator, denominator) = number.split_once('/').unwrap_or((number, "1"));
    numerator.parse().ok().zip(denominator.parse().ok())
}

fn row(act: &Act) -> ActRow {
    let id = ActId {
        author: text(&act.author).into(),
        sequence: sequence(&act.identity),
        family: text(&act.family).into(),
    };
    let cell = CellIdentity {
        author: id.author.clone(),
        family: id.family.clone(),
        incidence: vec![(Role::Binary, named("addr", &act.source), named("prof", &act.target))],
        singleton: (id.family == "Registration").then(|| id.clone()),
    };
    let coordinates = act
        .mandatory
        .iter()
        .filter_map(|coordinate| {
            let value = pair(&coordinate.value.number.0)?;
            Some((text(&coordinate.name).to_owned(), value))
        })
        .collect();
    ActRow {
        id,
        boundary: 1,
        cell,
        coordinates,
    }
}

pub(super) fn project(causes: &Causes, numeric: &mut NumericContext) -> PreparationCauses {
    // This reference covers the first boundary only (´tab:pnsecond:ask´).
    assert!(causes.entering.prior.is_empty() && causes.entering.prior_amounts.is_empty());
    let nu = numeraire(&causes.present.numeraire, numeric);
    // The closed declaration requires all nineteen families. Registration and Opinion, the two that occur here,
    // have one domain each, with weight and mass one as in the profile of both calls.
    let mut declaration = crate::tests::epoch::parameter_causes();
    declaration.input.numeraire = nu.clone();
    declaration.edition.numeraire = nu.clone();
    let mut profile = causes.standing.clone();
    super::super::depth::charter(&mut profile);
    assert_eq!(profile, causes.standing);
    let mut names = vec![];
    for (name, value) in [("half", "1/2"), ("quarter", "1/4"), ("eighth", "1/8")] {
        declaration
            .edition
            .constants
            .push(crate::evidence::legacy_input::LiteralDefinition {
                name: name.into(),
                value: value.into(),
            });
        names.push(name.to_owned());
    }
    names.push("eighth".into());
    declaration.input.depth_mass = names;
    let parameters = parameters::bind(declaration, bounds()).unwrap();
    let literal = numeric.literal(&causes.present.wall.number.0).unwrap();
    let wall = numeric.computed(&literal).unwrap();
    let price = numeric.charged_price(&wall, &nu, parameters.edition().floor).unwrap();
    let destructions = causes
        .entering
        .completed
        .iter()
        .map(|completed| {
            let address = text(&completed.actor).to_owned();
            let (number, unit) = cash(&completed.amount);
            let literal = numeric.literal(number).unwrap();
            let amount = numeric.burn(&literal, unit).unwrap();
            (address.clone(), Destruction { address, amount })
        })
        .collect();
    // An unanchored target has no destination. That such a cell stays with its author is left to the reference.
    let anchors = &causes.frame.anchors;
    let destinations = causes
        .entering
        .current
        .iter()
        .filter_map(|act| {
            let anchor = anchors.iter().find(|anchor| anchor.profile == act.target)?;
            Some((row(act).cell, text(&anchor.actor).to_owned()))
        })
        .collect();
    PreparationCauses {
        ledger: LedgerCauses {
            boundaries: vec![BoundaryRow { parameters, price }],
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
            acts: causes.entering.current.iter().map(row).collect(),
        },
        anchors: anchors.iter().map(|anchor| text(&anchor.actor).into()).collect(),
        destinations,
    }
}

/// Claim: Each field of the projected question comes from its own place among the causes (´verif:pnfirst:reference´).
/// Evidence: In Q31 with a rewritten act c, A writes to the profile of B under exchanged profile names. All amounts, both
/// coordinates and the three acts differ, so an exchange of two of them breaks a literal. H6 has a target without an anchor.
/// ´test:unit:reference-projection´
#[test]
fn reference_projection() {
    let (mut causes, _) = inputs::input("Q31");
    let opinion = opinion_inputs::member(&mut causes, "c");
    opinion.mandatory = vec![inputs::note("reaction", "2/7"), inputs::note("polarity", "-3/5")];
    let projection = project(&causes, &mut context());
    let boundary = &projection.ledger.boundaries[0];
    let price = &boundary.price;
    assert_eq!(price.numeraire().amount().exact(), "2");
    assert_eq!(price.wall().exact(), "3/37");
    assert_eq!((price.price().exact(), price.price().unit()), ("6/37", "U"));
    assert_eq!(
        boundary.parameters.input().depth_mass,
        ["half", "quarter", "eighth", "eighth"]
    );
    let [before, now] = projection.ledger.markers.as_slice() else {
        panic!("two markers")
    };
    assert_eq!((before.boundary, before.destructions.len()), (0, 0));
    assert_eq!((now.boundary, now.destructions.len()), (1, 2));
    assert_eq!(now.destructions["A"].amount.exact(), "160/37");
    assert_eq!(now.destructions["B"].amount.exact(), "80/37");
    let [first, row, last] = projection.ledger.acts.as_slice() else {
        panic!("three acts")
    };
    assert_eq!([first, row, last].map(|act| act.id.sequence), [99, 100, 98]);
    assert_eq!(first.cell.singleton.as_ref(), Some(&first.id));
    assert_eq!(row.cell.singleton, None);
    assert_eq!(row.boundary, 1);
    assert_eq!((row.id.author.as_str(), row.id.family.as_str()), ("A", "Opinion"));
    assert_eq!(row.coordinates["reaction"], (2, 7));
    assert_eq!(row.coordinates["polarity"], (-3, 5));
    let ends = (named("addr", &inputs::actor("A")), named("prof", &inputs::profile("PA")));
    assert_eq!(row.cell.incidence, [(Role::Binary, ends.0, ends.1)]);
    assert_eq!(projection.destinations[&row.cell], "B");
    assert_eq!(projection.anchors, BTreeSet::from(["A".into(), "B".into()]));

    let unanchored = project(&inputs::input("H6").0, &mut context());
    let opinion = unanchored.ledger.acts.iter().find(|act| act.id.sequence == 100).unwrap();
    assert_eq!(unanchored.destinations.get(&opinion.cell), None);
}
