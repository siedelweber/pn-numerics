//! Private unwrapped numerical calculation over a supplied frozen state.
//! (´dec:pnlegacy:modules´) (´tab:pnlegacy:source´)

pub(crate) mod anchor;
pub(crate) mod bound;
pub(crate) mod conserved;
pub(crate) mod fence;
pub(crate) mod wall;

pub(crate) use bound::{InputError, constant};
