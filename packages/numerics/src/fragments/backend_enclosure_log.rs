//! Selected items from `packages/host/src/publication/backend_enclosure_log.rs` at 69badaa8 (blob f3db2e62eac7f26d6a6cf86336a867460b39d545).
//! Source licence: AGPL-3.0-only. (´tab:pnmap:fragments´) (´dec:pnmap:fragments´)
use super::wire::{Context, Error, Value, Wire, array, array_fields, finish, structure, take};
use nrz_cas as d;

structure!(d::enclosure::LogSeries { terms, sum, power, tail });
structure!(d::enclosure::LogEndpoint {
    exponent,
    mantissa,
    argument,
    reduced,
    two
});
structure!(d::enclosure::LogEvidence { record, lower, upper });
