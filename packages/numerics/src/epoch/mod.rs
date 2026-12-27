//! The ground for the empty epoch: values, an account and separate exact arithmetic for each call.

pub(crate) mod account;
pub(crate) mod arithmetic;
pub(crate) mod values;

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<account::Reply<values::Evaluation>>() + size_of::<values::Finding>() <= 65_536);
    assert!(size_of::<account::Reply<values::Judgment>>() + size_of::<values::Finding>() <= 65_536);
};

#[cfg(test)]
pub(crate) mod fixtures;
#[cfg(test)]
mod tests;
