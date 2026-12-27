//! Private numerical request, checking and exact interval core.
//! (´dec:pnextract:selection´)

mod backend;
#[expect(dead_code, reason = "Evaluate and Check are internal until the public facade exposes them")]
mod epoch;
mod evidence;
mod exact;
mod fragments;
mod legacy;
mod preparation;

#[cfg(test)]
mod tests;
