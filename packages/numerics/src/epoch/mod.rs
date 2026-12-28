//! Evaluate and Check for the empty epoch. They share the values, the account, the list of leaves and the paid ordering.
//! Each has its own exact arithmetic.

pub(crate) mod account;
pub(crate) mod arithmetic;
mod cases;
pub(crate) mod check;
pub(crate) mod evaluate;
mod leaves;
mod ordering;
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
