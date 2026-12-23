//! Projection of the source's independently selected ridge replay profile.
//! Source: `packages/epoch/src/publication.rs` at 69badaa8, blob 9f8260890480d10297ce42d0392823a5d9db1922, AGPL-3.0-only.
//! (´dec:pnmap:profile´)

use super::{context, ridge_evidence};
use crate::{
    evidence::numerics::{Floor, NumericError, price_input::PriceInput},
    evidence::primitive::Node,
    preparation::profiled_charge::{self, Error, RidgeProfileError, RidgeReplayProfile},
};
use nrz_cas::{FaultKind, limits::BudgetKind};

fn price() -> (crate::exact::value::NumericContext, PriceInput, RidgeReplayProfile) {
    let mut numeric = context();
    let one = numeric.literal("1").unwrap();
    let unit = numeric.burn_per_action(&one, "burn").unwrap();
    let numeraire = numeric.numeraire("nu", &unit).unwrap();
    let evidence = ridge_evidence();
    let profile = RidgeReplayProfile {
        procedure: evidence.procedure.clone(),
        maximum_depth: evidence.input.maximum_depth,
        maximum_work: evidence.input.maximum_work,
        maximum_replay_work: evidence.input.maximum_replay_work,
    };
    let input = PriceInput {
        wall: "1/2".into(),
        numeraire,
        price: "1/2".into(),
        floor: Floor::RidgeImage,
        ridge: Some(Box::new(evidence)),
    };
    (numeric, input, profile)
}

fn rational_without_ridge(numeric: &mut crate::exact::value::NumericContext, input: &PriceInput, profile: &RidgeReplayProfile) {
    let mut rational = input.clone();
    rational.floor = Floor::RationalThreeThirtySevenths;
    rational.ridge = None;
    for selected in [None, Some(profile.clone())] {
        assert_eq!(
            profiled_charge::restore_price(numeric, &rational, selected)
                .unwrap()
                .price()
                .exact(),
            "1/2"
        );
    }
    rational.floor = Floor::RidgeImage;
    assert_eq!(
        profiled_charge::restore_price(numeric, &rational, None),
        Err(Error::Numeric(NumericError::RidgeEvidence))
    );
}

/// Claim: A caller-supplied profile is checked before replay; absence, each changed limit, changed procedure and changed ridge evidence refuse independently.
/// Selecting the profile from evidence or accepting stopped replay makes this test fail.
/// (´dec:pnmap:profile´)
/// ´claim:pnmap:mapping-profile-replay´
/// ´test:crate:mapping-profile-replay´
#[test]
fn mapping_profile_replay() {
    let (mut numeric, input, profile) = price();
    // Source publication capture: complete addition SHA-256 42ab55bb3a64aa17bcad653bc125551add0f9bc8a52194f44642cd6047952812.
    // The retained preparation fixture names a different procedure; only the selected price/profile fields are compared here.
    assert_eq!((input.wall.as_str(), input.price.as_str()), ("1/2", "1/2"));
    assert_eq!(
        (
            input.numeraire.identity(),
            input.numeraire.amount().exact(),
            input.numeraire.amount().unit()
        ),
        ("nu", "1", "burn")
    );
    assert_eq!(
        (profile.maximum_depth, profile.maximum_work, profile.maximum_replay_work),
        (8, 2_000_000_000, 2_000_000_000)
    );
    assert_eq!(
        (
            profile.procedure.name.as_str(),
            profile.procedure.backend.as_str(),
            profile.procedure.maximum_work
        ),
        ("certified-primitives", "nrz-cas", 20_000_000_000)
    );
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &input, Some(profile.clone()))
            .unwrap()
            .price()
            .exact(),
        "1/2"
    );
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &input, None),
        Err(Error::Profile(RidgeProfileError::Missing))
    );
    rational_without_ridge(&mut numeric, &input, &profile);
    let mut changed = profile.clone();
    changed.procedure.name = "another".into();
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &input, Some(changed)),
        Err(Error::Profile(RidgeProfileError::Procedure))
    );
    for field in 0..3 {
        let mut changed = profile.clone();
        match field {
            0 => changed.maximum_depth += 1,
            1 => changed.maximum_work += 1,
            2 => changed.maximum_replay_work += 1,
            _ => unreachable!(),
        }
        assert_eq!(
            profiled_charge::restore_price(&mut numeric, &input, Some(changed)),
            Err(Error::Profile(RidgeProfileError::Limits)),
            "limit {field}"
        );
    }
    let mut changed = input.clone();
    changed.ridge.as_mut().unwrap().record.input.maximum_depth += 1;
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &changed, Some(profile.clone())),
        Err(Error::Profile(RidgeProfileError::Limits))
    );
    changed = input.clone();
    changed.ridge.as_mut().unwrap().analytic_premises = "other".into();
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &changed, Some(profile.clone())),
        Err(Error::Numeric(NumericError::RidgeDefinition))
    );
    changed = input.clone();
    changed.ridge.as_mut().unwrap().record.queries[0].query.nodes[0] = Node::Rational("999".into());
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &changed, Some(profile.clone())),
        Err(Error::Numeric(NumericError::RidgeEvidence))
    );
    changed = input.clone();
    changed.ridge.as_mut().unwrap().record.cells[0].upper = "1/3".into();
    assert_eq!(
        profiled_charge::restore_price(&mut numeric, &changed, Some(profile)),
        Err(Error::Numeric(NumericError::RidgeEvidence))
    );
    let (mut numeric, mut input, mut profile) = price();
    profile.maximum_replay_work = 1;
    input.ridge.as_mut().unwrap().input.maximum_replay_work = 1;
    input.ridge.as_mut().unwrap().record.input.maximum_replay_work = 1;
    let stopped = profiled_charge::restore_price(&mut numeric, &input, Some(profile)).unwrap_err();
    assert!(matches!(stopped, Error::Numeric(NumericError::Backend(fault))
        if matches!(fault.kind, FaultKind::Exhausted { budget: BudgetKind::Work, .. })));
}
