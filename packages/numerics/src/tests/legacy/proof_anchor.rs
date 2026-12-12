//! Certificate-free anchor join over frozen numerical inputs.
//! (´tab:pnlegacy:tests´)

use super::fixtures;
use crate::{
    evidence::solve::{Completion, validate_evidence},
    legacy::{bound::BoundProcedure, conserved::driver, fence},
};
use nrz_cas::limits::Limits;

/// Claim: The fence join accepts only the source's certificate-free zero and point-hull conditions.
/// ´claim:pnlegacy:legacy-proof-anchor´
/// Source provenance: `packages/epoch/src/conserved/driver/proof_anchor.rs` at 1f79788f, `proof_anchor`.
/// ´test:crate:legacy-proof-anchor´
#[test]
fn legacy_proof_anchor() {
    let state = fixtures::case("proof-anchor");
    let p = fixtures::proof_procedure(&state);
    let bound = BoundProcedure::new(&state, p, Limits::default()).unwrap();
    let made = fence::search(&bound, None).unwrap();
    assert_eq!(made.evidence.primitives, []);
    assert!(made.evidence.attempts.iter().all(|a| a.primitives.is_empty()));
    assert!(driver::fence(&bound, &made.evidence, "0").unwrap().is_zero());
    assert_eq!(made.evidence.attempts.len(), 1, "single-attempt anchor control");
    let mut upper = made.evidence.clone();
    upper.attempts[0].margined_fence.upper = "1/2".into();
    assert!(
        matches!(
            driver::fence(&bound, &upper, "0"),
            Err(crate::legacy::conserved::Error::Scope)
        ),
        "nonzero anchor upper endpoint"
    );
    let mut hull = made.evidence.clone();
    hull.hull.clear();
    assert!(
        matches!(driver::fence(&bound, &hull, "0"), Err(crate::legacy::conserved::Error::Scope)),
        "changed frozen hull"
    );
    assert!(
        matches!(
            driver::fence(&bound, &made.evidence, "1"),
            Err(crate::legacy::conserved::Error::Scope)
        ),
        "changed accepted rung"
    );

    let mut p = fixtures::proof_procedure(&state);
    p.grid = vec!["1".into(), "0".into()];
    let bound = BoundProcedure::new(&state, p, Limits::default()).unwrap();
    let mut empty = made.evidence;
    assert!(
        empty.hull.values().any(|r| r.lower != r.upper),
        "fixture has nonzero contributing width"
    );
    empty.attempts[0].rung = "1".into();
    assert!(
        matches!(
            driver::fence(&bound, &empty, "1"),
            Err(crate::legacy::conserved::Error::Scope)
        ),
        "empty proof at nonzero width and rung"
    );

    let point_state = fixtures::case("proof-anchor-point");
    let mut p = fixtures::proof_procedure(&point_state);
    p.grid = vec!["1".into(), "0".into()];
    let bound = BoundProcedure::new(&point_state, p, Limits::default()).unwrap();
    let point = fence::search(&bound, None).unwrap();
    assert!(!point.evidence.hull.is_empty());
    assert!(
        point.evidence.hull.values().all(|r| r.lower == r.upper),
        "equal burns produce a point hull"
    );
    assert_eq!(point.evidence.attempts.len(), 1);
    assert_eq!(point.evidence.attempts[0].rung, "1");
    assert_eq!(point.evidence.primitives, []);
    assert!(
        matches!(driver::fence(&bound, &point.evidence, "1"), Ok(value) if value.is_zero()),
        "nonzero-rung point anchor"
    );
    let mut nonpass = point.evidence;
    let mut failed = nonpass.attempts[0].clone();
    failed.completion = Completion::Fail;
    failed.margined_fence.lower = "2".into();
    failed.margined_fence.upper = "2".into();
    nonpass.attempts[0].rung = "0".into();
    nonpass.attempts.insert(0, failed);
    validate_evidence(bound.inputs().1, &nonpass, Limits::default()).unwrap();
    assert!(
        matches!(
            driver::fence(&bound, &nonpass, "0"),
            Err(crate::legacy::conserved::Error::Scope)
        ),
        "non-Pass empty attempt"
    );
}
