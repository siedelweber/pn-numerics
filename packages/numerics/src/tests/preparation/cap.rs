//! Relocated cap endpoint control from packages/graph/src/numeric/activation/cap.rs at 62a35947.
//! (´tab:pnprep:test-source´)

use crate::preparation::activation::cap::{Decision, decide};
use nrz_cas::{
    Rational,
    enclosure::Interval,
    limits::{Budget, Limits},
};

/// Claim: Checked interval endpoints determine cap admission, separated excess and withheld admission.
/// ´claim:pnprep:cap-interval-decision´
/// Source provenance: `packages/graph/src/numeric/activation/cap.rs` at 62a35947, ´´test:unit:cap-interval-decision´´.
/// ´test:crate:cap-interval-decision´
#[test]
fn cap_interval_decision() {
    let mut budget = Budget::new(Limits::default()).unwrap();
    let half = Rational::parse("1/2", &mut budget).unwrap();
    for (lower, upper, expected) in [
        ("49/100", "1/2", Decision::Within),
        ("51/100", "52/100", Decision::Outside),
        ("49/100", "51/100", Decision::Unestablished),
    ] {
        let bounds = Interval::new(
            Rational::parse(lower, &mut budget).unwrap(),
            Rational::parse(upper, &mut budget).unwrap(),
            &mut budget,
        )
        .unwrap();
        assert_eq!(decide(&bounds, &half, &mut budget).unwrap(), expected);
    }
}
