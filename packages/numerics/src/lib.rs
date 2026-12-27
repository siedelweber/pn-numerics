//! Private numerical request, checking and exact interval core.
//! (´dec:pnextract:selection´)

mod backend;
#[expect(dead_code, reason = "Evaluate and Check will be built on this ground")]
mod epoch;
mod evidence;
mod exact;
mod fragments;
mod legacy;
mod preparation;

#[cfg(test)]
mod tests;
