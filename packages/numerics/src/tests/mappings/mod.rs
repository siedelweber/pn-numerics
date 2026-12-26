//! Carried unit and vintage controls from packages/records/tests/public/numerics.rs at 69badaa8 (blob 10f5b79cb00bc2377d1b53b07c17604c9160cac5).
//! Ridge projection from `packages/epoch/tests/solve/admission/ridge_charge/envelope.rs` at 69badaa8 (blob be0e85bd2c6fab0837b77aab97d28a9100061e4d); AGPL-3.0-only.
//! (´tab:pnmap:tests´)

mod binary64;
mod binary64_corpus;
mod comparison;
mod controller;
mod corpus;
mod faults;
mod fragments;
mod profile;

use crate::evidence::ridge::{ChargeEvidence, ChargeVerifier};
use crate::exact::value::{Floor, NumericContext, NumericError, price_input::PriceInput, units::ActionCount};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::limits::Limits as ExactLimits;

fn context() -> NumericContext {
    NumericContext::new(ExactLimits::default(), ComparisonLimits::new(100, 100)).unwrap()
}

/// Claim: Recoinage multiplies burn and numeraire together and preserves the reduced coordinate, while repricing the same unit divides burn by the market factor at fixed purchasing power and changes the reduced coordinate when the numeraire stays fixed.
/// ´claim:pnmap:unit-laws´
/// ´test:crate:unit-laws´
#[test]
fn unit_laws() {
    let mut c = context();
    let twelve = c.literal("12").unwrap();
    let two = c.literal("2").unwrap();
    let four = c.literal("4").unwrap();
    let amount = c.burn(&twelve, "old-unit").unwrap();
    let nu_amount = c.burn_per_action(&two, "old-unit").unwrap();
    let nu = c.numeraire("declared-nu", &nu_amount).unwrap();
    let full = c.standing(&twelve, "old-unit").unwrap();
    let original = c.reduce(&full, &nu).unwrap();
    assert_eq!(original.exact(), "6");
    let (coined, co_nu) = c.recoin(&amount, &nu, &four, "new-unit").unwrap();
    assert_eq!((coined.exact(), co_nu.amount().exact()), ("48", "8"));
    let (coined_full, standing_nu) = c.recoin_standing(&full, &nu, &four, "new-unit").unwrap();
    assert_eq!(standing_nu, co_nu);
    assert_eq!(c.reduce_burn(&coined, &co_nu).unwrap().exact(), "6");
    assert_eq!(c.reduce(&coined_full, &co_nu).unwrap().exact(), original.exact());
    assert_eq!(co_nu.identity(), nu.identity());
    let repriced = c.reprice(&amount, &four).unwrap();
    assert_eq!((repriced.exact(), repriced.unit()), ("3", "old-unit"));
    let repriced_full = c.reprice_standing(&full, &four).unwrap();
    assert_eq!(c.reduce_burn(&repriced, &nu).unwrap().exact(), "3/2");
    let reduced = c.reduce(&repriced_full, &nu).unwrap();
    assert_eq!(reduced.exact(), "3/2");
    assert_ne!(reduced.exact(), original.exact());
    assert_eq!(reduced.numeraire(), &nu);
}

/// Claim: A positive sub-unit external cost multiplies only burn quantities, including an action count times the per-action sum theta plus numeraire times a reduced coordinate; recording-event charges retain their own evidence and mismatched burn units refuse.
/// ´claim:pnmap:unit-costs´
/// ´test:crate:unit-costs´
#[test]
fn unit_costs() {
    let mut c = context();
    let quarter = c.literal("1/4").unwrap();
    let two = c.literal("2").unwrap();
    let twelve = c.literal("12").unwrap();
    let cost = c.unit_cost(&quarter, "USD", "burn", "market-window").unwrap();
    let three = c.literal("3").unwrap();
    let five = c.literal("5").unwrap();
    let theta = c.burn_per_action(&three, "burn").unwrap();
    let nu_amount = c.burn_per_action(&two, "burn").unwrap();
    let nu = c.numeraire("nu", &nu_amount).unwrap();
    let rho = c.computed(&five).unwrap();
    let additional = c.per_action(&rho, &nu).unwrap();
    assert_eq!(additional.exact(), "10");
    let door = c.door_amount(ActionCount(5), &theta, &rho, &nu).unwrap();
    assert_eq!(door.exact(), "65");
    assert_eq!(c.apply_cost(&cost, &door).unwrap().exact(), "65/4");
    assert_eq!(c.door_amount(ActionCount(0), &theta, &rho, &nu).unwrap().exact(), "0");
    assert_eq!(c.recording_cost(&twelve, "USD", "receipt-7").unwrap().exact(), "12");
    let other = c.burn(&two, "other").unwrap();
    assert_eq!(c.apply_cost(&cost, &other), Err(NumericError::Units));
}

/// Each sign, empty-name and foreign-unit refusal retains source order and its valid neighbour.
/// A failure disproves the selected refusal or its precedence over another invalid field.
/// (´dec:pnmap:values´) (´rule:practice:focused-floor´)
/// ´test:crate:wrong-sign-name-or-unit-refuses-in-source-order´
#[test]
fn wrong_sign_name_or_unit_refuses_in_source_order() {
    let mut c = context();
    let negative = c.literal("-1").unwrap();
    let zero = c.literal("0").unwrap();
    let one = c.literal("1").unwrap();
    let tiny = c.literal("1/1000000000000").unwrap();
    for bad in [&negative, &zero] {
        for result in [
            c.burn(bad, "").map(|_| ()),
            c.burn_per_action(bad, "").map(|_| ()),
            c.standing(bad, "").map(|_| ()),
        ] {
            assert_eq!(result, Err(NumericError::Empty));
        }
    }
    for result in [
        c.burn(&negative, "burn").map(|_| ()),
        c.burn_per_action(&negative, "burn").map(|_| ()),
        c.standing(&negative, "burn").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Sign));
    }
    assert_eq!(c.burn(&zero, "burn").unwrap().exact(), "0");
    assert_eq!(c.standing(&zero, "burn").unwrap().exact(), "0");
    let zero_action = c.burn_per_action(&zero, "burn").unwrap();
    assert_eq!(zero_action.exact(), "0");
    assert_eq!(c.numeraire("nu", &zero_action), Err(NumericError::Sign));
    assert_eq!(c.numeraire("", &zero_action), Err(NumericError::Empty));
    let one_action = c.burn_per_action(&one, "burn").unwrap();
    assert_eq!(c.numeraire("", &one_action), Err(NumericError::Empty));
    let nu = c.numeraire("nu", &one_action).unwrap();
    assert_eq!(nu.identity(), "nu");
    for (denomination, burn_unit, terms) in [("", "burn", "terms"), ("USD", "", "terms"), ("USD", "burn", "")] {
        assert_eq!(c.unit_cost(&one, denomination, burn_unit, terms), Err(NumericError::Empty));
    }
    assert_eq!(c.unit_cost(&zero, "", "burn", "terms"), Err(NumericError::Sign));
    assert_eq!(c.unit_cost(&zero, "USD", "burn", "terms"), Err(NumericError::Sign));
    assert_eq!(c.unit_cost(&tiny, "USD", "burn", "terms").unwrap().exact(), "1/1000000000000");
    assert_eq!(c.recording_cost(&negative, "USD", "receipt"), Err(NumericError::Sign));
    assert_eq!(c.recording_cost(&negative, "", "receipt"), Err(NumericError::Sign));
    assert_eq!(c.recording_cost(&one, "", "receipt"), Err(NumericError::Empty));
    assert_eq!(c.recording_cost(&one, "USD", ""), Err(NumericError::Empty));
    assert_eq!(c.recording_cost(&zero, "USD", "receipt").unwrap().exact(), "0");
    let amount = c.burn(&one, "burn").unwrap();
    let standing = c.standing(&one, "burn").unwrap();
    let foreign_action = c.burn_per_action(&one, "other").unwrap();
    let foreign_nu = c.numeraire("foreign", &foreign_action).unwrap();
    for result in [
        c.recoin(&amount, &nu, &zero, "burn").map(|_| ()),
        c.recoin_standing(&standing, &nu, &zero, "burn").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Sign));
    }
    for result in [
        c.recoin(&amount, &nu, &one, "").map(|_| ()),
        c.recoin_standing(&standing, &nu, &one, "").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Empty));
    }
    for result in [
        c.recoin(&amount, &foreign_nu, &one, "burn").map(|_| ()),
        c.recoin_standing(&standing, &foreign_nu, &one, "burn").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Units));
    }
    for result in [
        c.recoin(&amount, &nu, &zero, "").map(|_| ()),
        c.recoin_standing(&standing, &nu, &zero, "").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Sign));
    }
    for result in [
        c.recoin(&amount, &foreign_nu, &one, "").map(|_| ()),
        c.recoin_standing(&standing, &foreign_nu, &one, "").map(|_| ()),
    ] {
        assert_eq!(result, Err(NumericError::Empty));
    }
    assert_eq!(c.reprice(&amount, &zero), Err(NumericError::Sign));
    assert_eq!(c.reprice_standing(&standing, &zero), Err(NumericError::Sign));
    let negative_rho = c.computed(&negative).unwrap();
    let zero_rho = c.computed(&zero).unwrap();
    assert_eq!(c.per_action(&negative_rho, &nu), Err(NumericError::Sign));
    assert_eq!(c.per_action(&zero_rho, &nu).unwrap().exact(), "0");
    assert_eq!(c.reduce(&standing, &foreign_nu), Err(NumericError::Units));
    assert_eq!(c.reduce_burn(&amount, &foreign_nu), Err(NumericError::Units));
    assert_eq!(
        c.door_amount(ActionCount(1), &foreign_action, &zero_rho, &nu),
        Err(NumericError::Units)
    );
    assert_eq!(
        c.door_amount(ActionCount(1), &foreign_action, &negative_rho, &nu),
        Err(NumericError::Sign)
    );
}

/// Unit disclosures retain their fields, and one-below arithmetic work refuses.
/// Failure disproves a disclosed field, or the refusal one arithmetic step below the need.
/// (´dec:pnmap:values´)
/// ´test:crate:unit-disclosures-and-work-limit-keep-their-outcomes´
#[test]
fn unit_disclosures_and_work_limit_keep_their_outcomes() {
    let mut c = context();
    let one = c.literal("1").unwrap();
    let cost = c.unit_cost(&one, "USD", "burn", "terms").unwrap();
    assert_eq!(cost.disclosure(), ("1", "USD", "burn", "terms"));
    let recording = c.recording_cost(&one, "USD", "receipt").unwrap();
    assert_eq!(recording.disclosure(), ("1", "USD", "receipt"));
    assert_eq!(cost.burn_unit(), "burn");
    let mut measured = context();
    let one = measured.literal("1").unwrap();
    let theta = measured.burn_per_action(&one, "burn").unwrap();
    let nu = measured.numeraire("nu", &theta).unwrap();
    let rho = measured.computed(&one).unwrap();
    let before = measured.budget.usage().arithmetic_steps;
    measured.door_amount(ActionCount(2), &theta, &rho, &nu).unwrap();
    let after = measured.budget.usage().arithmetic_steps;
    assert!(after > before);
    let mut limited = NumericContext::new(
        ExactLimits {
            arithmetic_steps: after - 1,
            ..ExactLimits::default()
        },
        ComparisonLimits::new(100, 100),
    )
    .unwrap();
    let one = limited.literal("1").unwrap();
    let theta = limited.burn_per_action(&one, "burn").unwrap();
    let nu = limited.numeraire("nu", &theta).unwrap();
    let rho = limited.computed(&one).unwrap();
    assert!(matches!(
        limited.door_amount(ActionCount(2), &theta, &rho, &nu),
        Err(NumericError::Backend(_))
    ));
}

/// Claim: A charged price is derived from one exact wall-numeraire pair, and a consummated vintage retains that pair and total when a later price changes; no independently supplied price can disagree with its wall.
/// ´claim:pnmap:charged-vintages´
/// ´test:crate:charged-vintages´
#[test]
fn charged_vintages() {
    let mut c = context();
    let two = c.literal("2").unwrap();
    let three = c.literal("3").unwrap();
    let four = c.literal("4").unwrap();
    let amount = c.burn_per_action(&three, "burn").unwrap();
    let nu = c.numeraire("nu", &amount).unwrap();
    let wall = c.computed(&two).unwrap();
    let price = c.charged_price(&wall, &nu, Floor::RationalThreeThirtySevenths).unwrap();
    assert_eq!(price.price().exact(), "6");
    let vintage = c.consummate(&price, ActionCount(5), 10).unwrap();
    let later_wall = c.computed(&four).unwrap();
    let later = c.charged_price(&later_wall, &nu, Floor::RationalThreeThirtySevenths).unwrap();
    assert_eq!(later.price().exact(), "12");
    assert_eq!(c.consummate(&later, ActionCount(5), 11).unwrap().charged().exact(), "60");
    assert_eq!(vintage.charged().exact(), "30");
    assert_eq!(vintage.price(), &price);
    assert_eq!(vintage.boundary(), 10);
}

/// Claim: Rational floor decisions use the exact wall and a restored charge must bind its product and floor evidence.
/// A wrong floor-side refusal or trusted supplied product fails this control.
/// (´dec:pnmap:values´)
/// ´claim:pnmap:mapping-price-decisions´
/// ´test:crate:mapping-price-decisions´
#[test]
fn mapping_price_decisions() {
    let mut c = context();
    let one = c.literal("1").unwrap();
    let amount = c.burn_per_action(&one, "burn").unwrap();
    let nu = c.numeraire("nu", &amount).unwrap();
    for (wall, below) in [
        ("2999999999999999999/37000000000000000000", true),
        ("3/37", false),
        ("1/10", false),
    ] {
        let literal = c.literal(wall).unwrap();
        let computed = c.computed(&literal).unwrap();
        if below {
            assert_eq!(
                c.charged_price(&computed, &nu, Floor::RationalThreeThirtySevenths),
                Err(NumericError::BelowFloor)
            );
        } else {
            let price = c.charged_price(&computed, &nu, Floor::RationalThreeThirtySevenths).unwrap();
            assert_eq!(price.price().exact(), wall);
            let input = price.disclosure();
            assert_eq!(c.restore_charged_price(&input, &Permissive).unwrap(), price);
            let mut changed = input.clone();
            changed.price = "0".into();
            assert_eq!(
                c.restore_charged_price(&changed, &Permissive),
                Err(NumericError::RidgeEvidence)
            );
            changed = input;
            changed.ridge = Some(Box::new(ridge_evidence()));
            assert_eq!(
                c.restore_charged_price(&changed, &Permissive),
                Err(NumericError::RidgeEvidence)
            );
        }
        assert_eq!(
            c.charged_price(&computed, &nu, Floor::RidgeImage),
            Err(NumericError::Indecisive)
        );
    }
    let mut exhausted = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(0, 0)).unwrap();
    let wall = exhausted.literal("1/10").unwrap();
    let wall = exhausted.computed(&wall).unwrap();
    assert_eq!(
        exhausted.charged_price(&wall, &nu, Floor::RationalThreeThirtySevenths),
        Err(NumericError::Indecisive)
    );
}

#[derive(Debug)]
struct Permissive;

impl ChargeVerifier for Permissive {
    fn replay(&self, _: &ChargeEvidence) -> Result<(), NumericError> {
        Ok(())
    }
}

#[derive(Debug)]
struct Rejecting;

impl ChargeVerifier for Rejecting {
    fn replay(&self, _: &ChargeEvidence) -> Result<(), NumericError> {
        Err(NumericError::RidgeEvidence)
    }
}

/// One certificate, computed and replayed once per test process; each caller changes only its own copy.
fn ridge_evidence() -> ChargeEvidence {
    static EVIDENCE: std::sync::OnceLock<ChargeEvidence> = std::sync::OnceLock::new();
    EVIDENCE.get_or_init(super::preparation::mapping_ridge_evidence).clone()
}

/// Claim: Ridge price formation refuses changed premises, record input, definition, bracket, cover and image before it grants a checked charge.
/// A missing evidence check admits its changed case and disproves the defining ridge contract.
/// (´[PEERNETWORK-rule:design:ridge-charge-contract]´)
/// ´claim:pnmap:mapping-ridge-envelope´
/// ´test:crate:mapping-ridge-envelope´
#[test]
fn mapping_ridge_envelope() {
    let mut c = context();
    let one = c.literal("1").unwrap();
    let unit = c.burn_per_action(&one, "burn").unwrap();
    let nu = c.numeraire("nu", &unit).unwrap();
    // Source price fields: wall=1/2, numeraire=(nu,1,burn), price=1/2, floor=RidgeImage.
    // Capture: packages/epoch/tests/solve/admission/ridge_charge.rs at 69badaa8,
    // addition SHA-256 acda23c6e4b31e070e214583266634d7cc6ab6671c00a9ca28d29055a32c98f0.
    let wall = c.literal("1/2").unwrap();
    let wall = c.computed(&wall).unwrap();
    let evidence = ridge_evidence();
    assert_eq!(
        (evidence.input.bracket.lower.as_str(), evidence.input.bracket.upper.as_str()),
        ("679/10000", "17/250")
    );
    let image = evidence.record.image.as_ref().unwrap();
    assert_eq!((image.lower.as_str(), image.upper.as_str()), ("679/9321", "17/233"));
    let cells: Vec<_> = evidence
        .record
        .cells
        .iter()
        .map(|cell| (cell.lower.as_str(), cell.upper.as_str()))
        .collect();
    assert_eq!(cells, [("0", "1/4"), ("1/4", "3/8"), ("3/8", "1/2")]);
    let price = c.charged_price_with_ridge(&wall, &nu, &evidence, &Permissive).unwrap();
    assert_eq!(price.price().exact(), "1/2");
    assert_eq!(nu.identity(), "nu");
    assert_eq!((nu.amount().exact(), nu.amount().unit()), ("1", "burn"));
    assert_eq!(price.disclosure().floor, Floor::RidgeImage);
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &evidence, &Rejecting),
        Err(NumericError::RidgeEvidence)
    );
    assert_eq!(
        c.replay_charged_price(&price, &nu, Floor::RidgeImage, &Permissive).unwrap(),
        price
    );
    let input: PriceInput = price.disclosure();
    assert_eq!(c.restore_charged_price(&input, &Permissive).unwrap(), price);
    let mut changed = evidence.clone();
    changed.analytic_premises = "other".into();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeDefinition)
    );
    changed = evidence.clone();
    changed.record.input.definition.schema = "other".into();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
    changed = evidence.clone();
    changed.input.definition.schema = "other".into();
    changed.record.input = changed.input.clone();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeDefinition)
    );
    changed = evidence.clone();
    changed.input.bracket.lower = "0".into();
    changed.record.input = changed.input.clone();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
    changed = evidence.clone();
    changed.record.cells[0].upper = "1/3".into();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
    changed = evidence;
    changed.record.image.as_mut().unwrap().lower = "0".into();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
}

/// Changed ridge definition, bracket, cover and image refuse a price.
/// Failure disproves the named evidence boundary, not the chosen wall side.
/// (´[PEERNETWORK-rule:design:ridge-charge-contract]´) (´rule:practice:focused-floor´)
/// ´test:crate:changed-ridge-evidence-refuses-price´
#[test]
fn changed_ridge_evidence_refuses_price() {
    let mut c = context();
    let one = c.literal("1").unwrap();
    let unit = c.burn_per_action(&one, "burn").unwrap();
    let nu = c.numeraire("nu", &unit).unwrap();
    let evidence = ridge_evidence();
    let wall_literal = c.literal("1/2").unwrap();
    let wall = c.computed(&wall_literal).unwrap();
    for (field, value) in [("inverse_temperature", "1"), ("bleed_squared", "1/400"), ("core_power", "2")] {
        let mut changed = evidence.clone();
        match field {
            "inverse_temperature" => changed.input.definition.inverse_temperature = value.into(),
            "bleed_squared" => changed.input.definition.bleed_squared = value.into(),
            "core_power" => changed.input.definition.core_power = value.into(),
            _ => unreachable!(),
        }
        changed.record.input = changed.input.clone();
        assert_eq!(
            c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
            Err(NumericError::RidgeDefinition),
            "{field}"
        );
    }
    for case in 0..7 {
        let mut changed = evidence.clone();
        match case {
            0 => {
                changed.input.bracket.lower = "0".into();
                changed.record.image.as_mut().unwrap().lower = "0".into();
            }
            1 => {
                std::mem::swap(&mut changed.input.bracket.lower, &mut changed.input.bracket.upper);
                let image = changed.record.image.as_mut().unwrap();
                std::mem::swap(&mut image.lower, &mut image.upper);
            }
            2 => {
                changed.input.bracket.upper = "3/40".into();
                changed.record.image.as_mut().unwrap().upper = "3/37".into();
            }
            3 => {
                changed.record.cells[0].upper = "0".into();
                changed.record.cells[1].lower = "0".into();
            }
            4 => {
                changed.record.cells.pop();
            }
            5 => changed.record.image.as_mut().unwrap().upper = "1".into(),
            6 => {
                changed.input.bracket.lower = "-1".into();
                changed.record.image.as_mut().unwrap().lower = "-1/2".into();
            }
            _ => unreachable!(),
        }
        changed.record.input = changed.input.clone();
        assert_eq!(
            c.charged_price_with_ridge(&wall, &nu, &changed, &Permissive),
            Err(NumericError::RidgeEvidence),
            "case {case}"
        );
    }
}

/// A checked ridge image prices only walls at or above its upper end; an absent image,
/// spent attempt and altered replay cannot manufacture a price.
/// (´[PEERNETWORK-rule:design:ridge-charge-contract]´) (´rule:practice:focused-floor´)
/// ´test:crate:ridge-wall-gets-price-only-at-or-above-image´
#[test]
fn ridge_wall_gets_price_only_at_or_above_image() {
    let mut c = context();
    let one = c.literal("1").unwrap();
    let two = c.literal("2").unwrap();
    let unit = c.burn_per_action(&one, "burn").unwrap();
    let nu = c.numeraire("nu", &unit).unwrap();
    let evidence = ridge_evidence();
    let wall_literal = c.literal("1/2").unwrap();
    let wall = c.computed(&wall_literal).unwrap();
    let mut absent = evidence.clone();
    absent.record.image = None;
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &absent, &Permissive),
        Err(NumericError::Indecisive)
    );
    for (exact, expected) in [
        ("678999999999/9321000000000", Some(NumericError::BelowFloor)),
        ("679/9321", Some(NumericError::Indecisive)),
        ("16999999999/233000000000", Some(NumericError::Indecisive)),
        ("17/233", None),
    ] {
        let literal = c.literal(exact).unwrap();
        let computed = c.computed(&literal).unwrap();
        let result = c.charged_price_with_ridge(&computed, &nu, &evidence, &Permissive);
        match expected {
            Some(error) => assert_eq!(result, Err(error), "wall {exact}"),
            None => assert_eq!(result.unwrap().price().exact(), exact),
        }
    }
    let mut limited = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(1, 1)).unwrap();
    let limited_wall = limited.literal("1/2").unwrap();
    let limited_wall = limited.computed(&limited_wall).unwrap();
    let mut changed = evidence.clone();
    changed.analytic_premises = "other".into();
    assert_eq!(
        limited.charged_price_with_ridge(&limited_wall, &nu, &changed, &Permissive),
        Err(NumericError::RidgeDefinition)
    );
    assert_eq!(
        limited.charged_price_with_ridge(&limited_wall, &nu, &evidence, &Permissive),
        Err(NumericError::Indecisive)
    );
    let rational_wall = c.computed(&one).unwrap();
    let rational_price = c
        .charged_price(&rational_wall, &nu, Floor::RationalThreeThirtySevenths)
        .unwrap();
    assert_eq!(
        c.replay_charged_price(&rational_price, &nu, Floor::RationalThreeThirtySevenths, &Permissive)
            .unwrap(),
        rational_price
    );
    assert_eq!(
        c.replay_charged_price(&rational_price, &nu, Floor::RidgeImage, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
    let mut no_evidence = rational_price.disclosure();
    no_evidence.floor = Floor::RidgeImage;
    assert_eq!(
        c.restore_charged_price(&no_evidence, &Permissive),
        Err(NumericError::RidgeEvidence)
    );
    let doubled_amount = c.burn_per_action(&two, "burn").unwrap();
    let doubled = c.numeraire("nu-two", &doubled_amount).unwrap();
    assert_eq!(
        c.charged_price_with_ridge(&wall, &doubled, &evidence, &Permissive)
            .unwrap()
            .price()
            .exact(),
        "1"
    );
    let verifier = crate::preparation::ridge::ChargeReplay;
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &evidence, &verifier)
            .unwrap()
            .price()
            .exact(),
        "1/2"
    );
    let mut changed = evidence;
    changed.record.queries[0].precision += 1;
    assert_eq!(
        c.charged_price_with_ridge(&wall, &nu, &changed, &verifier),
        Err(NumericError::RidgeEvidence)
    );
}
