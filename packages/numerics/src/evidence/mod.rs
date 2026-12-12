//! Private original request and evidence carriers.
//! (´def:pnextract:carriers´)

pub(crate) mod controller;
pub(crate) mod floor;
pub(crate) mod preparation_procedure;
pub(crate) mod primitive;
pub(crate) mod procedure;
pub(crate) mod ridge;
pub(crate) mod transport;
pub(crate) mod verification;
pub(crate) mod wall;

pub(crate) use crate::exact::value as numerics;
pub(crate) use preparation_procedure as solve;
pub(crate) use verification as conserved;
