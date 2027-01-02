//! Private questions after the branch (´alg:pnwidth:grid´). Both start with checked operands and an open account, for an
//! inverse with the gain scratch reserved (´alg:pnwidth:reserve´). Cases reach Check through `check::probe` as for
//! `choose`.
//!
//! For a proved inverse take the price grid, positive next numeraire, current boundary and nonempty inclusive
//! integer interval (´cond:pnwidth:halve´). A singleton needs no cut (´alg:pnwidth:halve´).
//! `evaluate::halve(a: &mut Account, question: &Halving<'_>) -> Result<Search<Fraction>, Fault>`
//! `check::Check::halve(&mut self, question: &Halving<'_>) -> Checked<Search<(Fraction, Cuts)>>`
//!
//! For the proved branch take the old wall, positive next numeraire and checked successor grid in its own metric
//! (´alg:pnwidth:select´). Both step caps come from the checked declaration and bound an inverse (´alg:pnset:price´). The
//! private answer includes the index (´verif:pnwidth:grid´).
//! `evaluate::select(a: &mut Account, q: &Selection<'_>, caps: &price::Steps) -> Result<Search<Winner>, Fault>`
//! `check::Check::select(&mut self, question: &Selection<'_>, limits: &Limits<'_>) -> Checked<Search<(Winner, Cuts)>>`
//!
//! A fault, including refusal to pay for evidence, ends either search without a result or cuts and leaves earlier
//! branch tests in place (´conv:pnwidth:cuts´).

use super::values::{Comparison, Fraction, Key, Metric, Pair, Value};

/// The move of the ideal from the old wall. Each call derives the relation it tests (´tab:pnwidth:halve´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Direction {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Inverse<'a> {
    pub direction: Direction,
    pub target: &'a Fraction,
}

/// Borrow the fields of a chosen branch (´alg:pnwidth:schedule´). An undecided Choice cannot start a search.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Branch<'a> {
    Rational { ideal: &'a Fraction },
    Inverse(Inverse<'a>),
}

/// Origin and quantum count in the metric. The wall brings the current boundary and the numeraire the successor's.
/// Each field is borrowed alone, since Exact declares a metric too (´alg:pnwidth:declare´).
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Selection<'a> {
    pub metric: &'a Metric,
    pub origin: &'a Fraction,
    pub quantum: &'a Fraction,
    pub numeraire: &'a Value,
    pub wall: &'a Value,
    pub branch: Branch<'a>,
}

/// Origin and quantum have already been converted to price. The ends are signed Fractions without denominators.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Halving<'a> {
    pub origin: &'a Fraction,
    pub quantum: &'a Fraction,
    pub numeraire: &'a Fraction,
    pub boundary: &'a Key,
    pub inverse: Inverse<'a>,
    pub indices: &'a Pair,
}

/// `Ended` holds the failed test of an empty interval or the overlap of an open split, told apart by the verdict
/// (´alg:pnwidth:select´). It is paid already and moves on into the finding or Barrier (´alg:pnwidth:show´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Search<T> {
    Chosen(T),
    Ended(Comparison),
}

/// The signed index stays private (´alg:pnwidth:select´). Price and wall have no dates here, because the vintage of the
/// wall depends on the branch (´alg:pnwidth:schedule´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Winner {
    pub index: Fraction,
    pub price: Fraction,
    pub wall: Fraction,
}

/// The last proof of Check at each end, none where the end never moved (´arg:pnwidth:cuts´). Show the lower first.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Cuts {
    pub lower: Option<Comparison>,
    pub upper: Option<Comparison>,
}
