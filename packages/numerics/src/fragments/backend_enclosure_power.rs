//! Selected items from `packages/host/src/publication/backend_enclosure_power.rs` at 69badaa8 (blob 3b9024267ef5232f8bf4d89daf9e314a21edcc39).
//! Source licence: AGPL-3.0-only. (´tab:pnmap:fragments´) (´dec:pnmap:fragments´)
use super::wire::{Context, Error, Value, Wire, array, array_fields, finish, structure, take};
use nrz_cas as d;

impl Wire for d::enclosure::PowerRoute {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, _c: &mut Context<'_>) -> Result<Value, Error> {
        match self {
            Self::Integer => Ok(array([Value::Unsigned(0)])),
            Self::Dyadic => Ok(array([Value::Unsigned(1)])),
            Self::LogExp => Ok(array([Value::Unsigned(2)])),
        }
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, _c: &mut Context<'_>) -> Result<Self, Error> {
        let mut fields = array_fields(v)?;
        let Some(Value::Unsigned(tag)) = fields.next() else {
            return Err(Error::Shape);
        };
        let result = match tag {
            0 => Self::Integer,
            1 => Self::Dyadic,
            2 => Self::LogExp,
            _ => return Err(Error::Shape),
        };
        finish(fields)?;
        Ok(result)
    }
}
structure!(d::enclosure::PowerEvidence {
    record,
    route,
    roots,
    logarithm
});
