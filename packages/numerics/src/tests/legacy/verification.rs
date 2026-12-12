//! Full-emission two-map box control over a frozen four-Actor input.
//! (´tab:pnlegacy:tests´)

use super::fixtures;
use crate::{
    evidence::{primitive::Range, solve::Precision},
    legacy::{bound::BoundProcedure, conserved},
    preparation::verification,
};
use nrz_cas::limits::Limits;

/// Claim: The frozen full-emission declaration replays both maps and image-first residual.
/// ´claim:pnlegacy:legacy-two-map-box´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `two_map_box`; exact trial values from `packages/documents/src/pins_epoch.toml` at the selected blob.
/// ´test:crate:legacy-two-map-box´
#[test]
fn legacy_two_map_box() {
    let state = fixtures::case("conserved");
    let mut p = fixtures::fence_procedure(&state);
    p.precision = Precision::AbsoluteWidthBits(vec![16]);
    p.grid = vec!["1/4".into(), "0".into()];
    p.maximum_iterations = 2;
    p.maximum_work = 20_000_000_000;
    p.maximum_solve_work = p.maximum_work;
    p.maximum_replay_work = p.maximum_work;
    let policy = p.enclosure.as_mut().unwrap();
    policy.refinement.precision = 16;
    policy.refinement.reduction_ceiling = 2;
    policy.operation.work = p.maximum_work;
    policy.operation.arithmetic_steps = 1_000_000_000;
    policy.operation.literal_bytes = 4096;
    policy.store = policy.operation.clone();
    let bound = BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
    let input = conserved::verification::verification_declaration(&bound, "1/4", 32).unwrap();
    let candidate = vec![
        Range {
            lower: "43".into(),
            upper: "43".into()
        };
        4
    ];
    let result = verification::two_map(&p, &input, &candidate).unwrap();
    let checked = verification::replay_two_map(&p, &input, &candidate, &result).unwrap();
    assert_eq!(result.enclosure, checked.enclosure);
    assert_eq!(
        (
            result.first.work,
            result.second.work,
            result.one_map_radius.as_str(),
            result.radius.as_str()
        ),
        (394_358_227, 411_904_756, "115395727595/4302372864", "12934495/4302372864")
    );
    for cap in [411_904_755, 411_904_756] {
        let mut limited = p.clone();
        limited.maximum_work = cap;
        limited.enclosure.as_mut().unwrap().operation.work = cap;
        assert_eq!(
            verification::evaluate_box(&limited, &input, &result.first.image).is_ok(),
            cap == 411_904_756
        );
    }
}
