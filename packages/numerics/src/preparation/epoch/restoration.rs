// SPDX-License-Identifier: AGPL-3.0-only
//! Stateful numerical restoration within one disclosed frame.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/publication/disclosures.rs, blob 28e5728a10349459d7458e02e6ef4189551fb75e, lines 390–422; publication.rs, blob 9f8260890480d10297ce42d0392823a5d9db1922, lines 113–121.
//! (´proposal:pnepoch:restoration-order´)

use nrz_cas::limits::Limits;

use crate::{
    evidence::numerics::{
        NumericContext, NumericError,
        price_input::PriceInput,
        units::{ActionCount, BurnAmount, ChargedPrice, ChargedVintage},
    },
    preparation::profiled_charge::{self, RidgeReplayProfile},
};

/// A disclosed debit is still an assertion until recomputation compares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DebitAssertion {
    pub(crate) price: PriceInput,
    pub(crate) boundary: u64,
    pub(crate) charged: BurnAmount,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RestorationError {
    #[error("numeric restoration: {0}")]
    Numeric(#[from] NumericError),
    #[error("price restoration: {0}")]
    Price(#[from] profiled_charge::Error),
    #[error("disclosed debit differs from independent recomputation")]
    Debit,
}

/// A single frame's private allowance during its binding-price steps.
/// The consumer checks every disclosed charge profile before any frame restoration, as in the source preflight.
pub(crate) struct PriceFrame {
    context: NumericContext,
}

/// The same frame's allowance after every binding price and the intervening consumer checks.
pub(crate) struct DebitFrame {
    context: NumericContext,
}

impl PriceFrame {
    /// Begin one frame before its binding prices.
    /// # Errors
    /// Refuses invalid arithmetic or comparison limits.
    // Justified: The consumer's disclosed-frame adapter removes this allowance when it creates a frame.
    #[allow(dead_code)]
    pub(crate) fn new(limits: Limits, comparisons: nrz_accuracy::Limits) -> Result<Self, RestorationError> {
        Ok(Self {
            context: NumericContext::new(limits, comparisons)?,
        })
    }

    /// Restore the next binding price after its consumer-owned checks have passed, retaining the frame only on success.
    /// # Errors
    /// Refuses a changed profile or numerical price.
    // Justified: The consumer's disclosed-frame adapter removes this allowance when it restores binding prices.
    #[allow(dead_code)]
    pub(crate) fn price(
        mut self,
        input: &PriceInput,
        selected: Option<RidgeReplayProfile>,
    ) -> Result<(Self, ChargedPrice), RestorationError> {
        let price = profiled_charge::restore_price(&mut self.context, input, selected)?;
        Ok((self, price))
    }

    /// End binding-price restoration after the consumer's title checks have passed.
    // Justified: The consumer's disclosed-frame adapter removes this allowance when it performs this transition.
    #[allow(dead_code)]
    pub(crate) fn into_debits(self) -> DebitFrame {
        DebitFrame { context: self.context }
    }
}

impl DebitFrame {
    /// Restore and compare one debit after all binding prices and intervening consumer checks.
    /// The consumer visits original `ActId` keys in the disclosed map's key order.
    /// # Errors
    /// Refuses changed prices or charges, or exhausted shared limits.
    // Justified: The consumer's disclosed-frame adapter removes this allowance when it restores debits.
    #[allow(dead_code)]
    pub(crate) fn debit(
        mut self,
        input: &DebitAssertion,
        selected: Option<RidgeReplayProfile>,
    ) -> Result<(Self, ChargedVintage), RestorationError> {
        let price = profiled_charge::restore_price(&mut self.context, &input.price, selected)?;
        let restored = self.context.consummate(&price, ActionCount(1), input.boundary)?;
        if restored.charged() != &input.charged {
            return Err(RestorationError::Debit);
        }
        Ok((self, restored))
    }
}
