//! Evaluate and Check through one hop. They share the values, the account, the list of leaves and the paid ordering.
//! Each has its own exact arithmetic.
//!
//! Each offers its choice at a positive width alone, so that one case can ask both (´alg:pnwidth:probe´):
//! `evaluate::choose(account: &mut Account, width: &Fraction, wall: &Value) -> Result<Choice, Fault>` and
//! `check::Check::choose(&mut self, width: &Fraction, wall: &Value) -> Checked<Choice>`.
//! They take W and the current wall with its dates. The fence has reserved the scratch before (´alg:pnwidth:reserve´).
//! Every stop is an error. A proved inverse is an answer like the others, and each call says what it means for the
//! declared representation. Check keeps the visited comparisons in its state, in order and the deciding one last
//! (´alg:pnwidth:show´).
//!
//! `evaluate::recover` and `check::recover::recover` turn a checked image into the range of each standing
//! (´alg:pnwidth:radii´). Both take the account, q and for each person hull, point and image. They give c, r and R with
//! the reduced ranges. `evaluate::digits` and `check::digits` keep the numbers on the way short (´def:pnwidth:digits´).
//! Both offer `enclose`, `sum`, `product` and `quotient` on their own `Digits`, with one table of `Powers` for a pass. On
//! these `bases` and `tilt` in either `scores` say how strongly each person passes on influence to whom, and `pass` in
//! either `hop` what everybody has after one step (´alg:pnwidth:bases´), (´alg:pnwidth:tilt´), (´alg:pnwidth:pass´).
//! From these `evaluate::propose` makes a Trial (´alg:pnwidth:goal´), and `check::image` proves what one claims
//! (´alg:pnwidth:read´). A case reaches Check through `check::probe`.
//!
//! The parts of four hops stand beside the calls until they are joined (´conv:pnwidth:four´). `reach` gives the hulls over
//! any number of hops, `settings` accepts the profile, and `factor` and `target` scale fence and price by the depth. `tilt`
//! keeps its `Roots` from hop to hop, and `start`, `advance` and `finish` are the pass in three calls. One hop already uses
//! `reach`, `factor`, `target`, `tilt` and `pass`.

pub(crate) mod account;
pub(crate) mod arithmetic;
mod cases;
pub(crate) mod check;
pub(crate) mod evaluate;
pub(crate) mod grid;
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
