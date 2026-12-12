//! Exact endpoint compositions and deterministic rational rounding.
//! (´tab:pnlegacy:source´) (´tab:pnlegacy:functions´)
//! Source `1f79788f82acef7754cd392f3a639f4555567ea5`, `packages/epoch/src/conserved/arithmetic.rs`, blob `07bfebead54cfbe5db054a4c0825a5216799b36e`; selected functions in (´tab:pnlegacy:functions´).
//! (´[PEERNETWORK-alg:design:transport]´)
use super::Error;
use nrz_cas::{Rational, enclosure::Interval, limits::Budget};

pub(super) fn singleton(value: &str, b: &mut Budget) -> Result<Interval, Error> {
    Ok(Interval::singleton(&Rational::parse(value, b)?, b)?)
}
pub(super) fn multiply(a: &Interval, c: &Interval, b: &mut Budget) -> Result<Interval, Error> {
    if a.lower().is_negative() || c.lower().is_negative() {
        return Err(Error::Map);
    }
    Ok(Interval::new(a.lower().mul(c.lower(), b)?, a.upper().mul(c.upper(), b)?, b)?)
}
