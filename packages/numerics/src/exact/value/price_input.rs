//! Untrusted exact charge disclosure, separate from a checked writing vintage.
//! Source: `packages/records/src/numerics/price_input.rs` at 69badaa8, blob a242e60c9400b885152a76d9d05fcd96a76f9565, AGPL-3.0-only.
//! (´dec:pnmap:values´)

use super::{
    Floor, NumericContext, NumericError,
    units::{ChargedPrice, Numeraire},
};

/// Complete rational charge assertion and defining evidence; no stored trust bit.
/// (´dec:pnmap:values´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceInput {
    pub wall: String,
    pub numeraire: Numeraire,
    pub price: String,
    pub floor: Floor,
    pub ridge: Option<Box<crate::evidence::ridge::ChargeEvidence>>,
}

impl ChargedPrice {
    /// Disclose the exact wall and its full proof rather than an enclosure endpoint.
    /// (´dec:pnmap:values´)
    /// Justified: Immutable disclosure carries no new charge authority.
    #[must_use]
    // Justified: This private A1 entry waits for D; remove this allowance when D first calls ChargedPrice::disclosure.
    #[allow(dead_code)]
    pub fn disclosure(&self) -> PriceInput {
        PriceInput {
            wall: self.wall().exact().into(),
            numeraire: self.numeraire().clone(),
            price: self.price().exact().into(),
            floor: self.floor,
            ridge: self.ridge.clone(),
        }
    }
}

impl NumericContext {
    /// Rebuild charge authority from an untrusted semantic disclosure.
    /// The consuming layer selects its admitted verifier; parsing grants no authority.
    /// (´dec:pnmap:values´)
    /// # Errors
    /// Refuses a changed defining proof, unresolved comparison, extraneous ridge proof,
    /// wrong rational product or bounded arithmetic failure.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-replay-charged-price",
            source_item = "exact::value::price_input::NumericContext::restore_charged_price"
        ),
        ret
    )]
    // Justified: This private A1 entry waits for B; remove this allowance when B first calls NumericContext::restore_charged_price.
    #[allow(dead_code)]
    pub fn restore_charged_price(
        &mut self,
        input: &PriceInput,
        verifier: &impl crate::evidence::ridge::ChargeVerifier,
    ) -> Result<ChargedPrice, NumericError> {
        let literal = self.literal(&input.wall)?;
        let wall = self.computed(&literal)?;
        let price = match (input.floor, input.ridge.as_deref()) {
            (Floor::RidgeImage, Some(evidence)) => self.charged_price_with_ridge(&wall, &input.numeraire, evidence, verifier)?,
            (Floor::RationalThreeThirtySevenths, None) => self.charged_price(&wall, &input.numeraire, input.floor)?,
            _ => return Err(NumericError::RidgeEvidence),
        };
        if price.price().exact() != input.price {
            // This retained refusal also names a wrong rational product; a distinct fault awaits closure.
            return Err(NumericError::RidgeEvidence);
        }
        Ok(price)
    }
}
