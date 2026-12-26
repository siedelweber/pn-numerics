//! Selected items from `packages/host/src/publication.rs` at 69badaa8 (blob c90221cca9dd5c85046e74b77462dbbb944bda6d).
//! Source licence: AGPL-3.0-only. (´tab:pnmap:fragments´) (´dec:pnmap:fragments´)
mod backend_budget;
mod backend_enclosure_derivative;
mod backend_enclosure_exp;
mod backend_enclosure_log;
mod backend_enclosure_mod;
mod backend_enclosure_model;
mod backend_enclosure_power;
mod backend_error;
pub(crate) mod scalars;
pub(crate) mod wire;

use pn_cbor_serde::Value;
use wire::{Context, Wire};

#[derive(Debug)]
pub(crate) enum Error {
    /// Missing, extra or wrongly typed field or unknown variant.
    Shape,
    /// A declared integer range was exceeded.
    Range,
    /// A numeric spelling or reduced pair is not canonical.
    CanonicalNumber,
    /// A set or map repeats a semantic value or is not structurally ordered.
    Order,
    /// The caller's explicit exact-arithmetic context refused reconstruction.
    Arithmetic(nrz_cas::Fault),
    /// A public dimensioned value cannot be reconstructed.
    Numeric(crate::exact::value::NumericError),
}

// With one registered dispatcher, tracing-core 0.1.36 caches the first thread's
// interest at each new call site (callsite.rs:544–568). Keep the silent receiver
// registered alongside any reporting subscriber so that a silent first visit
// cannot switch off later reports on another thread.
/// Registered alongside the consumer to preserve call-site interest at the existing level.
/// (´cav:pnmap:interest´)
struct Silent;

impl tracing::Subscriber for Silent {
    fn register_callsite(&self, _: &'static tracing::Metadata<'static>) -> tracing::subscriber::Interest {
        tracing::subscriber::Interest::never()
    }
    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(tracing::level_filters::LevelFilter::OFF)
    }
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        false
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, _: &tracing::Event<'_>) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

static SILENT: std::sync::LazyLock<tracing::Dispatch> = std::sync::LazyLock::new(|| tracing::Dispatch::new(Silent));

impl Error {
    /// Retain the observation categories without exposing the fault text.
    /// (´verif:pnmap:fragment-observation´)
    pub(crate) fn cause(&self) -> &'static str {
        use crate::backend::{FaultClass, fault_class};
        use crate::exact::value::NumericError;
        match self {
            Self::Shape => "shape",
            Self::Range => "range",
            Self::CanonicalNumber => "canonical-number",
            Self::Order => "order",
            Self::Arithmetic(fault) => match fault_class(fault.kind) {
                FaultClass::InvalidPair | FaultClass::Invalid => "arithmetic-invalid",
                FaultClass::Exhausted => "arithmetic-exhausted",
            },
            Self::Numeric(error) => match error {
                NumericError::Backend(_) => "numeric-backend",
                NumericError::RetainedFault(_)
                | NumericError::RidgeDefinition
                | NumericError::RidgeEvidence
                | NumericError::Scalar(_)
                | NumericError::Sign
                | NumericError::Empty
                | NumericError::Units
                | NumericError::BelowFloor
                | NumericError::Indecisive
                | NumericError::DisplayBound => "numeric",
            },
        }
    }
}

impl Context<'_> {
    /// Suppress nested disclosures, then report categories and cumulative usage.
    /// (´verif:pnmap:fragment-observation´) (´cond:pnmap:ledgers´)
    fn convert<T>(&mut self, operation: &'static str, convert: impl FnOnce(&mut Self) -> Result<T, Error>) -> Result<T, Error> {
        let result = tracing::dispatcher::with_default(&SILENT, || convert(self));
        let cause = match &result {
            Ok(_) => "none",
            Err(error) => error.cause(),
        };
        tracing::info!(
            operation,
            outcome = if result.is_ok() { "completed" } else { "refused" },
            cause,
            document_steps = self.arithmetic.usage().arithmetic_steps,
            numeric_steps = self.numeric.budget.usage().arithmetic_steps,
            document_work = self.arithmetic.usage().work,
            numeric_work = self.numeric.budget.usage().work,
        );
        result
    }

    /// Convert one retained carrier under the caller's two running allowances.
    /// (´dec:pnmap:fragments´)
    // Justified: Remove when the consumer join writes its first numerical fragment.
    #[allow(dead_code)]
    pub(crate) fn write<T: Wire>(&mut self, item: &T) -> Result<Value, Error> {
        self.convert("fragment.write", |context| item.write(context))
    }

    /// Reconstruct one numerical carrier before consumer verification.
    /// (´dec:pnmap:fragments´)
    // Justified: Remove when the consumer join reads its first numerical fragment.
    #[allow(dead_code)]
    pub(crate) fn read<T: Wire>(&mut self, value: &Value) -> Result<T, Error> {
        self.convert("fragment.read", |context| T::read(value, context))
    }
}
