//! Selected items from `packages/host/src/publication/backend_enclosure_exp.rs` at 69badaa8 (blob 975c594a9caf8a94f84bc97be342aeee1dd55961).
//! Source licence: AGPL-3.0-only. (´tab:pnmap:fragments´) (´dec:pnmap:fragments´)
use super::wire::{Context, Error, Value, Wire, array, array_fields, finish, structure, take};
use nrz_cas as d;

structure!(d::enclosure::ExpSeries {
    degree,
    sum,
    omitted,
    tail
});
structure!(d::enclosure::ExpEndpoint {
    squarings,
    argument,
    series
});
structure!(d::enclosure::ExpEvidence { record, lower, upper });
