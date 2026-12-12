//! Held-score identity control for the exact anchor.
//! (´tab:pnlegacy:projected-tests´)

use super::{
    fixtures,
    oracle::{Fraction, dense_operator},
};
use crate::{
    evidence::legacy_input::{ActId, BaseScore, PublicReference, Role},
    legacy::anchor::{self, AnchorOutcome},
};
use nrz_cas::limits::Limits;

fn assert_held(state: &crate::evidence::legacy_input::FrozenState) {
    let AnchorOutcome::Held { entries } = anchor::exact_anchor(state, Limits::default(), 10_000).unwrap() else {
        panic!("held fixture must retain an uncomputed term");
    };
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[&("seller".into(), "buyer".into())],
        state.view().base.rows["seller"]["buyer"].score
    );
}

/// Claim: Exact-anchor Held output retains the complete ordered cause identity.
/// ´claim:pnlegacy:held-provenance´
/// ´test:crate:legacy-held-provenance´
#[test]
#[expect(clippy::too_many_lines, reason = "each retained cause mutation is explicit")]
fn legacy_held_provenance() {
    let state = fixtures::case("anchor-held");
    assert_held(&state);
    let original = state.view().base.rows["seller"]["buyer"].score.clone();
    for case in 0..7 {
        let mut changed = state.clone();
        let BaseScore::Held { terms, .. } = &mut changed
            .view
            .base
            .rows
            .get_mut("seller")
            .unwrap()
            .get_mut("buyer")
            .unwrap()
            .score
        else {
            panic!("source held entry changed kind");
        };
        let cell = &mut terms[0].cell;
        match case {
            0 => cell.author.push_str("-other"),
            1 => cell.family.push_str("-other"),
            2 => {
                cell.singleton = Some(ActId {
                    author: "seller".into(),
                    sequence: 7,
                    family: "Opinion".into(),
                });
            }
            3 => cell.incidence[0].0 = Role::A,
            4 => {
                cell.incidence[0].1 = PublicReference::Act(ActId {
                    author: "seller".into(),
                    sequence: 2,
                    family: "Opinion".into(),
                });
            }
            5 => {
                cell.incidence.push((
                    Role::T,
                    PublicReference::Named {
                        namespace: "addr".into(),
                        name: "buyer".into(),
                    },
                    PublicReference::Named {
                        namespace: "prof".into(),
                        name: "seller".into(),
                    },
                ));
                cell.incidence.swap(0, 1);
            }
            _ => {
                cell.incidence[0].1 = PublicReference::Act(ActId {
                    author: "seller".into(),
                    sequence: 3,
                    family: "Opinion".into(),
                });
            }
        }
        assert_ne!(changed.view().base.rows["seller"]["buyer"].score, original);
        assert_held(&changed);
    }
    let mut act_reference = state.clone();
    let score = &mut act_reference
        .view
        .base
        .rows
        .get_mut("seller")
        .unwrap()
        .get_mut("buyer")
        .unwrap()
        .score;
    let BaseScore::Held { terms, .. } = score else {
        panic!("source held entry changed kind")
    };
    terms[0].cell.incidence[0].1 = PublicReference::Act(ActId {
        author: "seller".into(),
        sequence: 2,
        family: "Opinion".into(),
    });
    assert_held(&act_reference);
    let mut changed_sequence = act_reference.clone();
    let score = &mut changed_sequence
        .view
        .base
        .rows
        .get_mut("seller")
        .unwrap()
        .get_mut("buyer")
        .unwrap()
        .score;
    let BaseScore::Held { terms, .. } = score else {
        panic!("source held entry changed kind")
    };
    let PublicReference::Act(ref mut id) = terms[0].cell.incidence[0].1 else {
        unreachable!()
    };
    id.sequence += 1;
    assert_ne!(
        changed_sequence.view.base.rows["seller"]["buyer"].score,
        act_reference.view.base.rows["seller"]["buyer"].score
    );
    assert_held(&changed_sequence);
}

#[expect(clippy::too_many_lines, reason = "the independent dense oracle keeps its stages visible")]
fn check_anchor(case: &str, burns: &[(&str, i128)]) {
    let state = fixtures::case(case);
    let before = state.view().clone();
    let AnchorOutcome::Exact(actual) = anchor::exact_anchor(&state, Limits::default(), 10_000).unwrap() else {
        panic!("source exact fixture became held: {case}");
    };
    assert_eq!(state.view(), &before);
    let actors: Vec<_> = before.base.rows.keys().collect();
    let zero = Fraction(0, 1);
    let one = Fraction(1, 1);
    // Test-only source burns, price and numeraire; these are not production projection fields.
    let wall = Fraction(2, 1);
    let numeraire = one;
    let counts: Vec<_> = actors
        .iter()
        .map(|actor| Fraction(i128::from(before.ledger.counts[*actor]), 1))
        .collect();
    let balances: Vec<_> = actors
        .iter()
        .zip(&counts)
        .map(|(actor, count)| {
            Fraction(burns.iter().find(|(name, _)| name == &actor.as_str()).unwrap().1, 1).minus(wall.times(*count))
        })
        .collect();
    let rates: Vec<_> = balances
        .iter()
        .zip(&counts)
        .map(|(balance, count)| balance.over(numeraire.times(*count)))
        .collect();
    let emission: Vec<_> = balances
        .iter()
        .zip(&counts)
        .map(|(balance, count)| {
            let value = balance.over(wall.times(*count));
            if value.order(one).is_gt() { one } else { value }
        })
        .collect();
    let base: Vec<Vec<_>> = actors
        .iter()
        .map(|source| {
            actors
                .iter()
                .map(
                    |target| match before.base.rows[*source].get(*target).map(|entry| &entry.score) {
                        None => zero,
                        Some(BaseScore::Exact(value)) => Fraction::parse(value),
                        _ => panic!("held base is not an exact oracle input"),
                    },
                )
                .collect()
        })
        .collect();
    assert_eq!(state.last_inputs.as_ref().unwrap().parameters.depth_mass, vec!["one"]);
    let raw = dense_operator(std::slice::from_ref(&base), &[one], &vec![one; actors.len()]);
    let expected = dense_operator(&[base], &[one], &emission);
    for (source, row) in expected.iter().enumerate() {
        let actor = actors[source];
        let mut exported = zero;
        for (target, value) in row.iter().enumerate() {
            let other = actors[target];
            assert_eq!(
                Fraction::parse(actual.emitted[actor].get(other).map_or("0", String::as_str)),
                *value
            );
            assert_eq!(
                Fraction::parse(actual.raw[actor].get(other).map_or("0", String::as_str)),
                raw[source][target]
            );
            assert_eq!(
                Fraction::parse(actual.normalized[actor].get(other).map_or("0", String::as_str)),
                raw[source][target]
            );
            if source != target {
                exported = exported.plus(value.times(counts[source]));
            }
        }
        assert!(!exported.order(balances[source].over(wall)).is_gt());
    }
    for (target, actor) in actors.iter().enumerate() {
        let denominator = expected
            .iter()
            .zip(&counts)
            .map(|(row, count)| row[target].times(*count))
            .fold(zero, Fraction::plus);
        let numerator = expected
            .iter()
            .zip(&counts)
            .zip(&rates)
            .map(|((row, count), rate)| row[target].times(*count).times(*rate))
            .fold(zero, Fraction::plus);
        let standing = numerator.over(denominator);
        assert_eq!(Fraction::parse(&actual.denominator[*actor]), denominator);
        assert_eq!(Fraction::parse(&actual.numerator[*actor]), numerator);
        assert_eq!(Fraction::parse(&actual.standing[*actor]), standing);
        let mut contributors: Vec<_> = expected
            .iter()
            .zip(&rates)
            .filter(|(row, _)| row[target] != zero)
            .map(|(_, rate)| *rate)
            .collect();
        contributors.sort_by(|a, b| a.order(*b));
        assert_eq!(Fraction::parse(&actual.hull[*actor].lower), *contributors.first().unwrap());
        assert_eq!(Fraction::parse(&actual.hull[*actor].upper), *contributors.last().unwrap());
        assert!(!standing.order(Fraction::parse(&actual.hull[*actor].lower)).is_lt());
        assert!(!standing.order(Fraction::parse(&actual.hull[*actor].upper)).is_gt());
    }
    let expected_count = counts.iter().copied().fold(zero, Fraction::plus);
    let actual_count = actual
        .denominator
        .values()
        .map(|value| Fraction::parse(value))
        .fold(zero, Fraction::plus);
    assert_eq!(expected_count, actual_count);
}

/// Claim: Exact anchor transport, paired mediants and held terms match the independent rational oracle.
/// ´claim:pnlegacy:legacy-anchor-tables´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `anchor_tables`.
/// ´test:crate:legacy-anchor-tables´
#[test]
fn legacy_anchor_tables() {
    check_anchor("anchor-plain", &[("seller", 5), ("buyer", 5), ("third", 5)]);
    check_anchor("anchor-opinion-4", &[("seller", 4), ("buyer", 5), ("third", 5)]);
    check_anchor("anchor-opinion-100", &[("seller", 5), ("buyer", 100), ("third", 5)]);
    check_anchor("anchor-settlement", &[("seller", 100), ("buyer", 100), ("third", 100)]);
    check_anchor("anchor-empty", &[]);
    let held = fixtures::case("anchor-held");
    assert_held(&held);
    let BaseScore::Held { terms, .. } = &held.view().base.rows["seller"]["buyer"].score else {
        panic!("irrational fixture must remain held");
    };
    assert!(terms.iter().all(|term| term.radicand == "1/2"));
}
