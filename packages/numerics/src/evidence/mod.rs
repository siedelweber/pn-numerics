//! Private original request and evidence carriers.
//! (´def:pnextract:carriers´)

pub(crate) mod binary64;
pub(crate) mod compact_input;
pub(crate) mod comparison;
pub(crate) mod conserved;
pub(crate) mod controller;
pub(crate) mod floor;
pub(crate) mod legacy_input;
pub(crate) mod preparation_procedure;
pub(crate) mod primitive;
pub(crate) mod procedure;
pub(crate) mod ridge;
pub(crate) mod solve;
pub(crate) mod transport;
pub(crate) mod verification;
pub(crate) mod wall;

pub(crate) use crate::exact::value as numerics;
