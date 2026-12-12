//! Carried fault and mandatory replay Work controls.
//! (´tab:pnlegacy:tests´)

use super::fixtures;
use crate::{
    evidence::primitive::{FaultAssertion, Outcome},
    legacy::{bound::BoundProcedure, conserved, fence},
};
use nrz_cas::limits::Limits;

/// Claim: Invented faults and changed outcomes on attached fence primitives refuse.
/// ´claim:pnlegacy:legacy-fence-faults´
/// Source provenance: `packages/epoch/tests/solve/replay_work.rs` at 1f79788f, `fence_faults`.
/// ´test:crate:legacy-fence-faults´
#[test]
fn legacy_fence_faults() {
    let state = fixtures::case("conserved");
    let p = fixtures::conserved_policy(&state);
    let bound = BoundProcedure::new(&state, p, Limits::default()).unwrap();
    let search = fence::search(&bound, None).unwrap();
    conserved::solve(&bound, &search).unwrap();
    let index = search
        .evidence
        .primitives
        .iter()
        .position(|p| p.evidence.attachment.is_some())
        .unwrap();
    assert!(search.evidence.primitives[index].evidence.resource_fault.is_none());
    for field in 0..3 {
        let mut changed = search.clone();
        changed.evidence.primitives[index].evidence.resource_fault = Some(FaultAssertion {
            kind: nrz_cas::FaultKind::Invalid(if field == 2 {
                nrz_cas::InvalidCode::DecisionOptionMismatch
            } else {
                nrz_cas::InvalidCode::UnsupportedCertificate
            }),
            operation: if field == 0 { "changed" } else { "invented" }.into(),
            logical_id: if field == 1 { Some(1) } else { None },
        });
        assert!(matches!(conserved::solve(&bound, &changed), Err(conserved::Error::Scope)));
    }
    let mut changed = search;
    changed.evidence.primitives[index].evidence.outcome = Outcome::Fail;
    assert!(conserved::solve(&bound, &changed).is_err());
}

/// Claim: Mandatory replay retains its measured Work and refuses one below or a changed report.
/// ´claim:pnlegacy:legacy-solve-replay-work´
/// Source provenance: `packages/epoch/tests/solve/replay_work.rs` at 1f79788f, `solve_replay_work`.
/// ´test:crate:legacy-solve-replay-work´
#[test]
fn legacy_solve_replay_work() {
    let state = fixtures::case("conserved");
    let p = fixtures::conserved_policy(&state);
    let bound = BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
    let fence = fence::search(&bound, None).unwrap();
    let result = conserved::solve(&bound, &fence).unwrap();
    let checked = conserved::replay(&bound, &result).unwrap();
    assert_eq!(result.replay_work, checked.work);
    assert_eq!(checked.replay_work, checked.work);
    for cap in [result.replay_work, result.replay_work - 1] {
        let mut limited = p.clone();
        limited.maximum_replay_work = cap;
        let bound = BoundProcedure::new(&state, limited, Limits::default()).unwrap();
        assert_eq!(conserved::replay(&bound, &result).is_ok(), cap == result.replay_work);
        assert_eq!(conserved::solve(&bound, &fence).is_ok(), cap == result.replay_work);
    }
    let mut changed = result;
    changed.replay_work += 1;
    assert!(matches!(
        conserved::replay(&bound, &changed),
        Err(conserved::Error::ReplayWork)
    ));
}
