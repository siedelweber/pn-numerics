//! Private exact values and cumulative comparison context from the selected consumer source.
//! (´def:pnprep:exact´) (´tab:pnprep:records-source´)
pub(crate) use crate::evidence::floor::{Floor, FloorComparison};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::cmp::Ordering;

/// A typed refusal; the unpublished surface is exhaustive.
/// (´def:pnprep:exact´)
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
// Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
#[allow(dead_code)]
pub enum NumericError {
    /// The ridge defining object or analytic-premise edition is not admitted.
    #[error("unsupported ridge charge definition")]
    RidgeDefinition,
    /// Defining evidence failed its structural or independent replay checks.
    #[error("ridge charge evidence refused")]
    RidgeEvidence,
    /// Backend syntax or finite resource refusal.
    #[error("exact backend: {0}")]
    Backend(#[from] nrz_cas::Fault),
    /// An operational refusal projected from retained numerical evidence.
    #[error("retained exact backend: {0:?}")]
    RetainedFault(crate::evidence::primitive::FaultAssertion),
    /// Scalar spelling or display refusal; never an approximate binding answer.
    #[error("literal or display: {0}")]
    Scalar(#[from] nrz_scalar::ArithmeticFailure),
    /// Quantities cannot be negative; costs, factors and numeraires must be positive.
    #[error("invalid quantity sign")]
    Sign,
    /// A required public identifier or terms string is empty.
    #[error("empty unit, identity or terms")]
    Empty,
    /// Only matching unit names and named numeraires compose.
    #[error("unit or numeraire mismatch")]
    Units,
    /// An exact comparison proves the wall below the floor.
    #[error("wall below declared floor")]
    BelowFloor,
    /// Unsupported or exhausted comparison cannot authorize publication.
    #[error("indecisive comparison")]
    Indecisive,
    /// A display request exceeds its representation bound.
    #[error("display exceeds eighteen fractional digits")]
    DisplayBound,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Exact {
    canonical: String,
    pub(crate) value: Rational,
}
impl Exact {
    fn new(value: Rational, budget: &mut Budget) -> Result<Self, NumericError> {
        let canonical = value.exact_string(budget)?;
        Ok(Self { canonical, value })
    }
}

/// Original exact literal and its reduced rational value, never a rounded display.
/// (´def:pnprep:exact´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Literal {
    source: String,
    exact: Exact,
}

/// An exact computed rational, with no implicit conversion from display text.
/// (´def:pnprep:exact´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computed {
    pub(crate) exact: Exact,
}

/// Nonbinding rounded text and the explicit arithmetic revision used to obtain it.
/// (´def:pnprep:exact´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundedDisplay {
    text: String,
    fractional_digits: u8,
    arithmetic_revision: u32,
}

/// Caller-supplied exact arithmetic limits and cumulative comparison attempts.
/// (´def:pnprep:exact´)
#[derive(Debug)]
pub struct NumericContext {
    pub(crate) budget: Budget,
    comparisons: nrz_accuracy::WorkBudget,
}

impl NumericContext {
    /// Start explicit exact-work and comparison-attempt ledgers; zero allowances remain refusing.
    /// (´def:pnprep:exact´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-new",
            source_item = "exact::value::NumericContext::new"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn new(limits: Limits, comparisons: nrz_accuracy::Limits) -> Result<Self, NumericError> {
        let result = (|| {
            Ok(Self {
                budget: Budget::new(limits)?,
                comparisons: comparisons.start(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Embed every bit of a frame's unsigned gross amount as an exact integer.
    /// (´[PEERNETWORK-rule:identity:frame-amount-boundary]´)
    ///
    /// # Errors
    /// Propagates exact numerical resource inability with its backend cause.
    #[tracing::instrument(
        name = "amend:identity:frame-document-design",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "amend:identity:frame-document-design",
            operation = "frame-integer",
            source_item = "exact::value::NumericContext::frame_integer"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn frame_integer(&mut self, amount: &[u8; 32]) -> Result<Computed, NumericError> {
        let result = (|| {
            let radix = Rational::from_ratio(256, 1, &mut self.budget)?;
            let mut value = Rational::zero();
            for byte in amount {
                value = value.mul(&radix, &mut self.budget)?;
                let digit = Rational::from_ratio(i64::from(*byte), 1, &mut self.budget)?;
                value = value.add(&digit, &mut self.budget)?;
            }
            Ok(Computed {
                exact: Exact::new(value, &mut self.budget)?,
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Parse the original exact rational spelling without evaluating a floating candidate.
    /// (´def:pnprep:exact´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-literal",
            source_item = "exact::value::NumericContext::literal"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn literal(&mut self, source: &str) -> Result<Literal, NumericError> {
        let result = (|| {
            let value = Rational::parse(source, &mut self.budget)?;
            Ok(Literal {
                source: source.into(),
                exact: Exact::new(value, &mut self.budget)?,
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Admit an exact literal as a computed rational under the receiving limits.
    /// (´def:pnprep:exact´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-computed",
            source_item = "exact::value::NumericContext::computed"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn computed(&mut self, literal: &Literal) -> Result<Computed, NumericError> {
        let result = (|| {
            literal
                .exact
                .value
                .check(&self.budget, nrz_cas::Location::new("records computed admission"))?;
            Ok(Computed {
                exact: literal.exact.clone(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Compare with the exact rational floor; unresolved ridge or exhausted work remains indecisive.
    /// (´def:pnprep:exact´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-compare-floor",
            source_item = "exact::value::NumericContext::compare_floor"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn compare_floor(&mut self, wall: &Computed, floor: Floor) -> Result<FloorComparison, NumericError> {
        let result = (|| {
            if self.comparisons.reserve_attempt(1).is_err() {
                return Ok(FloorComparison::Indecisive);
            }
            if floor == Floor::RidgeImage {
                return Ok(FloorComparison::Indecisive);
            }
            let compared = (|| {
                let rational = Rational::parse("3/37", &mut self.budget)?;
                wall.exact.value.compare(&rational, &mut self.budget)
            })();
            Ok(match compared {
                Ok(Ordering::Less) => FloorComparison::Below,
                Ok(Ordering::Equal) => FloorComparison::Equal,
                Ok(Ordering::Greater) => FloorComparison::Above,
                Err(_) => FloorComparison::Indecisive,
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl NumericContext {
    /// Create nonbinding rounded candidate text; it is not accepted by a numeric comparison.
    /// (´def:pnprep:exact´)
    ///
    /// # Errors
    /// Refuses invalid signs, units, syntax or exhausted explicit resource limits as applicable.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "numeric-display",
            source_item = "exact::value::NumericContext::display"
        ),
        ret
    )]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn display(&mut self, value: &Computed, fractional_digits: u8) -> Result<RoundedDisplay, NumericError> {
        let result = (|| {
            if fractional_digits > 18 {
                return Err(NumericError::DisplayBound);
            }
            let arithmetic = nrz_scalar::ArithmeticContext::new()?;
            let literal = nrz_scalar::NumericLiteral::new(&value.exact.canonical, nrz_scalar::LiteralLimits::default())?;
            let decoded = literal.decode::<f64>(&arithmetic)?;
            Ok(RoundedDisplay {
                text: format!("{:.*}", usize::from(fractional_digits), decoded.center().get()),
                fractional_digits,
                arithmetic_revision: arithmetic.revision(),
            })
        })();
        // Justified: The consumer retains its RECORDS refusal counter; the returned error is unchanged.
        result
    }
}

impl Literal {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´def:pnprep:exact´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl Computed {
    /// Borrow the exact reduced rational spelling, never display rounding.
    /// (´def:pnprep:exact´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn exact(&self) -> &str {
        &self.exact.canonical
    }
}

impl Literal {
    /// Borrow the original declaration spelling.
    /// (´def:pnprep:exact´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn source(&self) -> &str {
        &self.source
    }
}

impl RoundedDisplay {
    /// Borrow illustrative text; no exact-value conversion is provided.
    /// (´def:pnprep:exact´)
    /// Justified: Pure immutable field access inherits the labelled numeric operation that produced this carrier; it performs no numeric computation.
    #[must_use]
    // Justified: This selected exact-value item awaits the record join; remove when its admitted caller reaches this item.
    #[allow(dead_code)]
    pub fn text(&self) -> &str {
        &self.text
    }
}
