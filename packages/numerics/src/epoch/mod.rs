//! Evaluate and Check through four hops. They share the values, the account, the list of leaves and the paid ordering.
//! Each has its own exact arithmetic.
//!
//! Each offers its choice at a positive width alone, so that one case can ask both (´alg:pnwidth:probe´):
//! `evaluate::price::decide` and `check::Check::choose`. They take the depth, W, the current wall with its dates and the
//! checked caps, deadband and margin (´alg:pnset:price´), Evaluate also which side the fence has settled.
//! The fence has reserved the scratch before (´alg:pnwidth:reserve´).
//! Every stop is an error. A proved inverse is an answer like the others, and each call says what it means for the
//! declared representation. Check keeps the visited comparisons in its state, in order and the deciding one last
//! (´alg:pnwidth:show´).
//!
//! `evaluate::recover` and `check::recover::recover` turn a checked image into the range of each standing
//! (´alg:pnwidth:radii´). Both take the account, q, the margin and for each person hull, point and image. They give c, r
//! and R with the reduced ranges.
//! `evaluate::digits` and `check::digits` keep the numbers on the way short (´def:pnwidth:digits´).
//! Both offer `enclose`, `sum`, `product` and `quotient` on their own `Digits`, with one table of `Powers` for a pass. On
//! these `bases` and `tilt` in either `scores` say how strongly each person passes on influence to whom
//! (´alg:pnwidth:bases´), (´alg:pnwidth:tilt´). In either `hop` `start`, `advance` and `finish` carry it from step to step
//! (´alg:pnwidth:rolling´). From these `evaluate::propose` makes a Trial, or without a point a constant image
//! (´alg:pnwidth:goal´), (´alg:pnwidth:constant-out´). `check::image` proves what either of them claims
//! (´alg:pnwidth:read´), (´alg:pnwidth:constant-in´). A case reaches Check through `check::probe`.
//!
//! `settings` accepts the profile of four hops and no other (´alg:pnwidth:join-four´). `reach` gives the hulls over them, and
//! `factor` and `target` scale fence and price by the depth and the margin (´alg:pnset:margin´). Only cases ask for one
//! hop, and for `pass`, which is one step alone (´conv:pnwidth:earlier´).
//!
//! `evaluate::fence::fence` goes down the strengths to the first that passes, and `check::probe::attempts` follows the
//! attempts of a record (´sec:pnwidth:prefix´). They, `settings` and both entries take any number of strengths
//! (´alg:pnwidth:rungs´). `tilt` raises the activation to the selected one (´alg:pnwidth:first-power´). On 64-bit x86 and
//! ARM `evaluate::hint` searches for the first point of a Trial (´alg:pnwidth:point´).

pub(crate) mod account;
pub(crate) mod arithmetic;
mod cases;
pub(crate) mod check;
pub(crate) mod evaluate;
pub(crate) mod grid;
mod leaves;
mod ordering;
pub(crate) mod reason;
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
