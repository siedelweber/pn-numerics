//! Private numerical request, checking and exact interval core.
//! (´dec:pnextract:selection´)

mod backend;
#[expect(dead_code, reason = "Evaluate has no caller yet and Check is not built")]
mod epoch;
mod evidence;
mod exact;
mod fragments;
mod legacy;
mod preparation;

#[cfg(test)]
mod tests;
