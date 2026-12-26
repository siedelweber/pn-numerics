//! Selected items from `packages/host/src/publication/wire.rs` at 69badaa8 (blob ccb4653f3e04fc9cce5ea418e9c94c858334efd4).
//! Source licence: AGPL-3.0-only. (´tab:pnmap:fragments´) (´dec:pnmap:fragments´)
pub(super) use super::Error;
use crate::exact::value::NumericContext;
use nrz_cas as d;
pub(super) use pn_cbor_serde::{Array, Value};

pub(crate) struct Context<'a> {
    pub(crate) numeric: &'a mut NumericContext,
    pub(crate) arithmetic: d::limits::Budget,
}
pub(crate) trait Wire: Sized {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, context: &mut Context<'_>) -> Result<Value, Error>;
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(value: &Value, context: &mut Context<'_>) -> Result<Self, Error>;
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write_sequence(values: &[Self], c: &mut Context<'_>) -> Result<Value, Error> {
        values.iter().map(|v| v.write(c)).collect::<Result<Vec<_>, _>>().map(array)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read_sequence(value: &Value, c: &mut Context<'_>) -> Result<Vec<Self>, Error> {
        array_fields(value)?.map(|v| Self::read(v, c)).collect()
    }
}
pub(super) fn array(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(Array::new(values))
}
pub(super) fn array_fields(value: &Value) -> Result<std::slice::Iter<'_, Value>, Error> {
    match value {
        Value::Array(v) => Ok(v.as_slice().iter()),
        _ => Err(Error::Shape),
    }
}
pub(super) fn take<T: Wire>(fields: &mut std::slice::Iter<'_, Value>, context: &mut Context<'_>) -> Result<T, Error> {
    T::read(fields.next().ok_or(Error::Shape)?, context)
}
pub(super) fn finish(mut fields: std::slice::Iter<'_, Value>) -> Result<(), Error> {
    if fields.next().is_some() { Err(Error::Shape) } else { Ok(()) }
}
macro_rules! field_write {
    ($value:expr, $c:expr) => {
        $value.write($c)
    };
}
macro_rules! field_read {
    ($fields:expr, $c:expr) => {
        take($fields, $c)
    };
}
pub(super) use {field_read, field_write};
macro_rules! structure {
    ($t:path { $($field:ident),* }) => {
        impl Wire for $t {
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
                let Self { $($field),* } = self;
                Ok(array([$($crate::fragments::wire::field_write!($field, c)?),*]))
            }
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
                let mut fields = array_fields(v)?;
                let result = Self { $($field: $crate::fragments::wire::field_read!(&mut fields, c)?),* };
                finish(fields)?;
                Ok(result)
            }
        }
    };
}
pub(super) use structure;
// Justified: Remove when the consumer join wraps its first record.
#[allow(unused_macros)]
macro_rules! newtype {
    ($t:path) => {
        impl Wire for $t {
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
                self.0.write(c)
            }
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
                Ok(Self(Wire::read(v, c)?))
            }
        }
    };
}

impl Wire for String {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, _: &mut Context<'_>) -> Result<Value, Error> {
        Ok(Value::Text(self.clone().into()))
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, _: &mut Context<'_>) -> Result<Self, Error> {
        match v {
            Value::Text(t) => Ok(t.as_str().into()),
            _ => Err(Error::Shape),
        }
    }
}
macro_rules! integer {
    ($($t:ty),*) => {$(
        impl Wire for $t {
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> { self.to_string().write(c) }
            /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
            fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
                let text = String::read(v,c)?;
                let value: Self = text.parse().map_err(|_| Error::Range)?;
                if value.to_string() != text { return Err(Error::CanonicalNumber); }
                Ok(value)
            }
        }
    )*};
}
integer!(u32, u64, u128, i64);
impl Wire for u8 {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        self.to_string().write(c)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        Self::try_from(u64::read(v, c)?).map_err(|_| Error::Range)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write_sequence(values: &[Self], _: &mut Context<'_>) -> Result<Value, Error> {
        Ok(Value::Bytes(values.to_vec().into()))
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read_sequence(v: &Value, _: &mut Context<'_>) -> Result<Vec<Self>, Error> {
        match v {
            Value::Bytes(b) => Ok(b.as_slice().to_vec()),
            _ => Err(Error::Shape),
        }
    }
}
impl Wire for usize {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        u64::try_from(*self).map_err(|_| Error::Range)?.write(c)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        Self::try_from(u64::read(v, c)?).map_err(|_| Error::Range)
    }
}
impl<T: Wire> Wire for Option<T> {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        self.as_ref().map_or(Ok(Value::Null), |x| x.write(c))
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        if matches!(v, Value::Null) {
            Ok(None)
        } else {
            T::read(v, c).map(Some)
        }
    }
}
impl<T: Wire> Wire for Vec<T> {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        T::write_sequence(self, c)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        T::read_sequence(v, c)
    }
}
impl<T: Wire, const N: usize> Wire for [T; N] {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        T::write_sequence(self, c)
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        Vec::<T>::read(v, c)?.try_into().map_err(|_| Error::Shape)
    }
}
impl<A: Wire, B: Wire> Wire for (A, B) {
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        Ok(array([self.0.write(c)?, self.1.write(c)?]))
    }
    /// Justified: The fragment boundary reports the operation once under (´dec:pniface:observations´).
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        let mut f = array_fields(v)?;
        let r = (take(&mut f, c)?, take(&mut f, c)?);
        finish(f)?;
        Ok(r)
    }
}
