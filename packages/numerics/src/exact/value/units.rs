//! Selected exact unit and charge operations from packages/records/src/numerics.rs at 69badaa8 (blob 4ccf5cb80ddf85a2ddebcb1cc433bb32c6de1296).
//! Source licence: AGPL-3.0-only; retained statement reading is (´dec:pnmap:values´).
//! (´dec:pnmap:values´)
//! One item block per source method keeps this extraction directly comparable; joining them can follow admission.

use super::{Computed, Exact, Floor, FloorComparison, Literal, NumericContext, NumericError};
use nrz_cas::Rational;

/// Count in actions, not in burn units; no multiplication by a unit cost exists.
/// (´dec:pnmap:values´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Justified: This private A1 carrier waits for D; remove this allowance when D first constructs an action count.
#[allow(dead_code)]
pub struct ActionCount(pub u64);

/// A positive burn-per-action numeraire; action and action-credit are the same unit.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Numeraire {
    identity: String,
    amount: BurnPerAction,
}

/// Full standing divided by the retained, explicitly named numeraire.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReducedStanding {
    exact: Exact,
    numeraire: Numeraire,
}

/// Positive external denomination per burn unit, with applicable public terms.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitCost {
    exact: Exact,
    denomination: String,
    burn_unit: String,
    terms: String,
}

/// External cost of a burn quantity under the retained terms.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalCost {
    exact: Exact,
    denomination: String,
    terms: String,
}

/// Separate recording-event audit evidence, never the destruction price projection.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingEventCost {
    exact: Exact,
    denomination: String,
    terms: String,
}

impl UnitCost {
    /// Borrow the exact amount, denomination, burn unit and terms for durable public evidence.
    /// (´dec:pnmap:values´)
    /// Justified: Immutable field access inherits the enclosing encoding operation.
    #[must_use]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls UnitCost::disclosure.
    #[allow(dead_code)]
    pub fn disclosure(&self) -> (&str, &str, &str, &str) {
        (&self.exact.canonical, &self.denomination, &self.burn_unit, &self.terms)
    }
}

impl RecordingEventCost {
    /// Borrow the separate exact event cost, denomination and terms.
    /// (´dec:pnmap:values´)
    /// Justified: Immutable field access inherits the enclosing encoding operation.
    #[must_use]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls RecordingEventCost::disclosure.
    #[allow(dead_code)]
    pub fn disclosure(&self) -> (&str, &str, &str) {
        (&self.exact.canonical, &self.denomination, &self.terms)
    }
}

/// One coupled wall and numeraire; its burn-per-action image cannot be set separately.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChargedPrice {
    pub(super) wall: Computed,
    pub(super) numeraire: Numeraire,
    pub(super) price: BurnPerAction,
    pub(super) floor: Floor,
    pub(super) ridge: Option<Box<crate::evidence::ridge::ChargeEvidence>>,
}

/// Immutable consummated charge with its own price, action count and boundary.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChargedVintage {
    price: ChargedPrice,
    actions: ActionCount,
    charged: BurnAmount,
    boundary: u64,
}

fn nonempty(text: &str) -> Result<(), NumericError> {
    if text.is_empty() { Err(NumericError::Empty) } else { Ok(()) }
}
fn sign(value: &Exact, positive: bool) -> Result<(), NumericError> {
    if value.value.is_negative() || (positive && value.value.is_zero()) {
        Err(NumericError::Sign)
    } else {
        Ok(())
    }
}
fn units(left: &str, right: &str) -> Result<(), NumericError> {
    if left == right { Ok(()) } else { Err(NumericError::Units) }
}

/// A nonnegative amount in the named burn unit.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BurnAmount {
    exact: Exact,
    unit: String,
}

/// A nonnegative burn-unit quantity per action, distinct from amounts and counts.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BurnPerAction {
    exact: Exact,
    unit: String,
}

/// Nonnegative full standing in the named burn unit.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FullStanding {
    exact: Exact,
    unit: String,
}

impl UnitCost {
    /// Borrow the burn denomination of this dimensioned external cost.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls UnitCost::burn_unit.
    #[allow(dead_code)]
    pub fn burn_unit(&self) -> &str {
        &self.burn_unit
    }
}

impl NumericContext {
    /// Admit a nonnegative quantity with an explicit nonempty burn-unit name.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-burn",
            source_item = "exact::value::units::NumericContext::burn"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls NumericContext::burn.
    #[allow(dead_code)]
    pub fn burn(&mut self, literal: &Literal, unit: &str) -> Result<BurnAmount, NumericError> {
        let result = (|| {
            nonempty(unit)?;
            sign(&literal.exact, false)?;
            Ok(BurnAmount {
                exact: literal.exact.clone(),
                unit: unit.into(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Admit a nonnegative quantity with an explicit nonempty burn-unit name.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-burn-per-action",
            source_item = "exact::value::units::NumericContext::burn_per_action"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls NumericContext::burn_per_action.
    #[allow(dead_code)]
    pub fn burn_per_action(&mut self, literal: &Literal, unit: &str) -> Result<BurnPerAction, NumericError> {
        let result = (|| {
            nonempty(unit)?;
            sign(&literal.exact, false)?;
            Ok(BurnPerAction {
                exact: literal.exact.clone(),
                unit: unit.into(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Admit a nonnegative quantity with an explicit nonempty burn-unit name.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-standing",
            source_item = "exact::value::units::NumericContext::standing"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::standing.
    #[allow(dead_code)]
    pub fn standing(&mut self, literal: &Literal, unit: &str) -> Result<FullStanding, NumericError> {
        let result = (|| {
            nonempty(unit)?;
            sign(&literal.exact, false)?;
            Ok(FullStanding {
                exact: literal.exact.clone(),
                unit: unit.into(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Declare a strictly positive named numeraire, without an external market price.
    ///
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-numeraire",
            source_item = "exact::value::units::NumericContext::numeraire"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls NumericContext::numeraire.
    #[allow(dead_code)]
    pub fn numeraire(&mut self, identity: &str, amount: &BurnPerAction) -> Result<Numeraire, NumericError> {
        let result = (|| {
            nonempty(identity)?;
            sign(&amount.exact, true)?;
            Ok(Numeraire {
                identity: identity.into(),
                amount: amount.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Divide full standing by the explicitly retained numeraire in the same burn unit.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-reduce",
            source_item = "exact::value::units::NumericContext::reduce"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::reduce.
    #[allow(dead_code)]
    pub fn reduce(&mut self, standing: &FullStanding, numeraire: &Numeraire) -> Result<ReducedStanding, NumericError> {
        let result = (|| {
            units(&standing.unit, &numeraire.amount.unit)?;
            let value = standing.exact.value.div(&numeraire.amount.exact.value, &mut self.budget)?;
            Ok(ReducedStanding {
                exact: Exact::new(value, &mut self.budget)?,
                numeraire: numeraire.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Declare a positive external denomination per burn unit; no universal lower bound is imposed.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-unit-cost",
            source_item = "exact::value::units::NumericContext::unit_cost"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls NumericContext::unit_cost.
    #[allow(dead_code)]
    pub fn unit_cost(
        &mut self,
        literal: &Literal,
        denomination: &str,
        burn_unit: &str,
        terms: &str,
    ) -> Result<UnitCost, NumericError> {
        let result = (|| {
            sign(&literal.exact, true)?;
            nonempty(denomination)?;
            nonempty(burn_unit)?;
            nonempty(terms)?;
            Ok(UnitCost {
                exact: literal.exact.clone(),
                denomination: denomination.into(),
                burn_unit: burn_unit.into(),
                terms: terms.into(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Multiply a cost only by a burn amount; action counts cannot inhabit this argument.
    /// (´dec:pnmap:values´)
    ///
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-apply-cost",
            source_item = "exact::value::units::NumericContext::apply_cost"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::apply_cost.
    #[allow(dead_code)]
    pub fn apply_cost(&mut self, cost: &UnitCost, amount: &BurnAmount) -> Result<ExternalCost, NumericError> {
        let result = (|| {
            units(&cost.burn_unit, &amount.unit)?;
            let value = cost.exact.value.mul(&amount.exact.value, &mut self.budget)?;
            Ok(ExternalCost {
                exact: Exact::new(value, &mut self.budget)?,
                denomination: cost.denomination.clone(),
                terms: cost.terms.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Retain recording-event cost as separate audit evidence, with no unit-cost conversion.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-recording-cost",
            source_item = "exact::value::units::NumericContext::recording_cost"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls NumericContext::recording_cost.
    #[allow(dead_code)]
    pub fn recording_cost(
        &mut self,
        literal: &Literal,
        denomination: &str,
        terms: &str,
    ) -> Result<RecordingEventCost, NumericError> {
        let result = (|| {
            sign(&literal.exact, false)?;
            nonempty(denomination)?;
            nonempty(terms)?;
            Ok(RecordingEventCost {
                exact: literal.exact.clone(),
                denomination: denomination.into(),
                terms: terms.into(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Co-scale amount and numeraire into the new unit; reduced coordinates then agree.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-recoin",
            source_item = "exact::value::units::NumericContext::recoin"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::recoin.
    #[allow(dead_code)]
    pub fn recoin(
        &mut self,
        amount: &BurnAmount,
        numeraire: &Numeraire,
        factor: &Literal,
        new_unit: &str,
    ) -> Result<(BurnAmount, Numeraire), NumericError> {
        let result = (|| {
            sign(&factor.exact, true)?;
            nonempty(new_unit)?;
            units(&amount.unit, &numeraire.amount.unit)?;
            let a = amount.exact.value.mul(&factor.exact.value, &mut self.budget)?;
            let n = numeraire.amount.exact.value.mul(&factor.exact.value, &mut self.budget)?;
            Ok((
                BurnAmount {
                    exact: Exact::new(a, &mut self.budget)?,
                    unit: new_unit.into(),
                },
                Numeraire {
                    identity: numeraire.identity.clone(),
                    amount: BurnPerAction {
                        exact: Exact::new(n, &mut self.budget)?,
                        unit: new_unit.into(),
                    },
                },
            ))
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// At fixed purchasing power divide the numeric amount by the market factor; the unit and numeraire do not change.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-reprice",
            source_item = "exact::value::units::NumericContext::reprice"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::reprice.
    #[allow(dead_code)]
    pub fn reprice(&mut self, amount: &BurnAmount, market_factor: &Literal) -> Result<BurnAmount, NumericError> {
        let result = (|| {
            sign(&market_factor.exact, true)?;
            let value = amount.exact.value.div(&market_factor.exact.value, &mut self.budget)?;
            Ok(BurnAmount {
                exact: Exact::new(value, &mut self.budget)?,
                unit: amount.unit.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Certify the rational wall and derive its sole charged price as wall times numeraire.
    /// (´dec:pnmap:values´)
    ///
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-charged-price",
            source_item = "exact::value::units::NumericContext::charged_price"
        ),
        ret
    )]
    pub fn charged_price(&mut self, wall: &Computed, numeraire: &Numeraire, floor: Floor) -> Result<ChargedPrice, NumericError> {
        let result = (|| {
            match self.compare_floor(wall, floor)? {
                FloorComparison::Below => return Err(NumericError::BelowFloor),
                FloorComparison::Indecisive => return Err(NumericError::Indecisive),
                FloorComparison::Equal | FloorComparison::Above => {}
            }
            let price = self.per_action(wall, numeraire)?;
            Ok(ChargedPrice {
                wall: wall.clone(),
                numeraire: numeraire.clone(),
                floor,
                price,
                ridge: None,
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Retain this consummated action count and charged pair independently of later prices.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-consummate",
            source_item = "exact::value::units::NumericContext::consummate"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls NumericContext::consummate.
    #[allow(dead_code)]
    pub fn consummate(
        &mut self,
        price: &ChargedPrice,
        actions: ActionCount,
        boundary: u64,
    ) -> Result<ChargedVintage, NumericError> {
        let result = (|| {
            let count = Rational::parse(&actions.0.to_string(), &mut self.budget)?;
            let value = price.price.exact.value.mul(&count, &mut self.budget)?;
            Ok(ChargedVintage {
                price: price.clone(),
                actions,
                boundary,
                charged: BurnAmount {
                    exact: Exact::new(value, &mut self.budget)?,
                    unit: price.price.unit.clone(),
                },
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl BurnAmount {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls BurnAmount::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl BurnPerAction {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl FullStanding {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls FullStanding::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl ReducedStanding {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls ReducedStanding::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl UnitCost {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls UnitCost::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl ExternalCost {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls ExternalCost::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl RecordingEventCost {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls RecordingEventCost::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl BurnAmount {
    /// Borrow the explicit burn-unit name.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls BurnAmount::unit.
    #[allow(dead_code)]
    pub fn unit(&self) -> &str {
        &self.unit
    }
}

impl BurnPerAction {
    /// Borrow the explicit burn-unit name.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls BurnPerAction::unit.
    #[allow(dead_code)]
    pub fn unit(&self) -> &str {
        &self.unit
    }
}

impl FullStanding {
    /// Borrow the explicit burn-unit name.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls FullStanding::unit.
    #[allow(dead_code)]
    pub fn unit(&self) -> &str {
        &self.unit
    }
}

impl Numeraire {
    /// Borrow the coordinate-system identity.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for C; remove this allowance when C first calls Numeraire::identity.
    #[allow(dead_code)]
    pub fn identity(&self) -> &str {
        &self.identity
    }
}

impl Numeraire {
    /// Borrow the positive burn-per-action coordinate defining this numeraire.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls Numeraire::amount.
    #[allow(dead_code)]
    pub fn amount(&self) -> &BurnPerAction {
        &self.amount
    }
}

impl ReducedStanding {
    /// Borrow the coordinate system retained by this reduction.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls ReducedStanding::numeraire.
    #[allow(dead_code)]
    pub fn numeraire(&self) -> &Numeraire {
        &self.numeraire
    }
}

impl ChargedPrice {
    /// Borrow the derived price, which cannot be independently set.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    pub fn price(&self) -> &BurnPerAction {
        &self.price
    }
}

impl ChargedPrice {
    /// Borrow the exact wall used for this charge.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    pub fn wall(&self) -> &Computed {
        &self.wall
    }
}

impl ChargedPrice {
    /// Borrow this price coordinate system.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    pub fn numeraire(&self) -> &Numeraire {
        &self.numeraire
    }
}

impl ChargedVintage {
    /// Borrow the retained historical charge.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls ChargedVintage::charged.
    #[allow(dead_code)]
    pub fn charged(&self) -> &BurnAmount {
        &self.charged
    }
}

impl ChargedVintage {
    /// Borrow the consummated price, not a current-price lookup.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls ChargedVintage::price.
    #[allow(dead_code)]
    pub fn price(&self) -> &ChargedPrice {
        &self.price
    }
}

impl ChargedVintage {
    /// Read the consummation boundary.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls ChargedVintage::boundary.
    #[allow(dead_code)]
    pub fn boundary(&self) -> u64 {
        self.boundary
    }
}

/// Burn divided by its named numeraire, in action credits; distinct from full burn and standing.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReducedBurn {
    exact: Exact,
    numeraire: Numeraire,
}

impl NumericContext {
    /// Form a nonnegative reduced per-action coordinate times nu exactly once, in burn per action.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses mismatched units, invalid signs or exhausted explicit arithmetic limits.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-per-action",
            source_item = "exact::value::units::NumericContext::per_action"
        ),
        ret
    )]
    pub fn per_action(&mut self, rho: &Computed, numeraire: &Numeraire) -> Result<BurnPerAction, NumericError> {
        let result = (|| {
            sign(&rho.exact, false)?;
            let value = rho.exact.value.mul(&numeraire.amount.exact.value, &mut self.budget)?;
            Ok(BurnPerAction {
                exact: Exact::new(value, &mut self.budget)?,
                unit: numeraire.amount.unit.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Form m times the per-action sum theta plus nu times rho, before any external cost projection.
    ///
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses mismatched units, invalid signs or exhausted explicit arithmetic limits.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-door-amount",
            source_item = "exact::value::units::NumericContext::door_amount"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::door_amount.
    #[allow(dead_code)]
    pub fn door_amount(
        &mut self,
        actions: ActionCount,
        theta: &BurnPerAction,
        rho: &Computed,
        numeraire: &Numeraire,
    ) -> Result<BurnAmount, NumericError> {
        let result = (|| {
            let additional = self.per_action(rho, numeraire)?;
            units(&theta.unit, &additional.unit)?;
            let sum = theta.exact.value.add(&additional.exact.value, &mut self.budget)?;
            let count = Rational::parse(&actions.0.to_string(), &mut self.budget)?;
            let value = sum.mul(&count, &mut self.budget)?;
            Ok(BurnAmount {
                exact: Exact::new(value, &mut self.budget)?,
                unit: theta.unit.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Divide a burn amount by the explicitly retained per-action numeraire, yielding action credits.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses mismatched units, invalid signs or exhausted explicit arithmetic limits.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-reduce-burn",
            source_item = "exact::value::units::NumericContext::reduce_burn"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::reduce_burn.
    #[allow(dead_code)]
    pub fn reduce_burn(&mut self, amount: &BurnAmount, numeraire: &Numeraire) -> Result<ReducedBurn, NumericError> {
        let result = (|| {
            units(&amount.unit, &numeraire.amount.unit)?;
            let value = amount.exact.value.div(&numeraire.amount.exact.value, &mut self.budget)?;
            Ok(ReducedBurn {
                exact: Exact::new(value, &mut self.budget)?,
                numeraire: numeraire.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Co-scale full standing and numeraire into the new unit; reduced coordinates then agree.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-recoin-standing",
            source_item = "exact::value::units::NumericContext::recoin_standing"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::recoin_standing.
    #[allow(dead_code)]
    pub fn recoin_standing(
        &mut self,
        amount: &FullStanding,
        numeraire: &Numeraire,
        factor: &Literal,
        new_unit: &str,
    ) -> Result<(FullStanding, Numeraire), NumericError> {
        let result = (|| {
            sign(&factor.exact, true)?;
            nonempty(new_unit)?;
            units(&amount.unit, &numeraire.amount.unit)?;
            let a = amount.exact.value.mul(&factor.exact.value, &mut self.budget)?;
            let n = numeraire.amount.exact.value.mul(&factor.exact.value, &mut self.budget)?;
            Ok((
                FullStanding {
                    exact: Exact::new(a, &mut self.budget)?,
                    unit: new_unit.into(),
                },
                Numeraire {
                    identity: numeraire.identity.clone(),
                    amount: BurnPerAction {
                        exact: Exact::new(n, &mut self.budget)?,
                        unit: new_unit.into(),
                    },
                },
            ))
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// At fixed purchasing power divide the numeric standing by the market factor; the unit and numeraire do not change.
    /// (´dec:pnmap:values´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-reprice-standing",
            source_item = "exact::value::units::NumericContext::reprice_standing"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls NumericContext::reprice_standing.
    #[allow(dead_code)]
    pub fn reprice_standing(&mut self, amount: &FullStanding, market_factor: &Literal) -> Result<FullStanding, NumericError> {
        let result = (|| {
            sign(&market_factor.exact, true)?;
            let value = amount.exact.value.div(&market_factor.exact.value, &mut self.budget)?;
            Ok(FullStanding {
                exact: Exact::new(value, &mut self.budget)?,
                unit: amount.unit.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl ReducedBurn {
    /// Borrow the exact reduced rational spelling.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls ReducedBurn::exact.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl ReducedBurn {
    /// Borrow the named per-action coordinate system.
    /// (´dec:pnmap:values´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This private A1 entry waits for facade; remove this allowance when facade first calls ReducedBurn::numeraire.
    #[allow(dead_code)]
    pub fn numeraire(&self) -> &Numeraire {
        &self.numeraire
    }
}
