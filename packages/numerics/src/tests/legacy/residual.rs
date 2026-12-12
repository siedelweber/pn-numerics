//! Frozen association and residual replay controls.
//! (´tab:pnlegacy:projected-tests´) (´tab:pnlegacy:tests´)

use super::{fixtures, oracle::Fraction};
use crate::evidence::{
    conserved::{MapRecord, ResidualRound, SolveRecord},
    legacy_input::FrozenState,
    primitive::Range,
    solve::{Bounds, Precision, Procedure},
};
use crate::legacy::{
    bound::{BoundProcedure, ProcedureError},
    conserved, fence,
};
use crate::preparation::{
    activation::{Quantity, Request, sharing::Session},
    transport::enclosed,
};
use nrz_cas::limits::Limits;
use std::collections::{BTreeMap, BTreeSet};

fn bind(state: &FrozenState, procedure: Procedure) -> BoundProcedure<'_> {
    BoundProcedure::new(state, procedure, Limits::default()).unwrap()
}

fn conserved_policy(state: &FrozenState, grid: &str) -> Procedure {
    let mut p = fixtures::conserved_policy(state);
    p.endpoint_grid = grid.into();
    p
}

/// Claim: A nonzero-rung solve record cannot be replayed under a changed question or wall.
/// ´claim:pnlegacy:association´
/// ´test:crate:legacy-association´
#[test]
fn legacy_association() {
    let state = fixtures::case("conserved");
    let p = fixtures::conserved_policy(&state);
    let bound = BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
    let selected = fence::search(&bound, None).unwrap();
    assert_eq!(selected.selected.as_deref(), Some("1/4"));
    let result = conserved::solve(&bound, &selected).unwrap();
    conserved::replay(&bound, &result).unwrap();

    let mut changed = p.clone();
    changed.boundary += 1;
    let other = BoundProcedure::new(&state, changed, Limits::default()).unwrap();
    assert!(
        matches!(conserved::replay(&other, &result), Err(conserved::Error::Scope)),
        "boundary"
    );
    let mut changed = p.clone();
    changed.edition.2 += 1;
    let other = BoundProcedure::new(&state, changed, Limits::default()).unwrap();
    assert!(
        matches!(conserved::replay(&other, &result), Err(conserved::Error::Scope)),
        "edition"
    );
    let mut changed = state.clone();
    changed.last_wall = Some("3".into());
    let other = BoundProcedure::new(&changed, p, Limits::default()).unwrap();
    let refused = conserved::replay(&other, &result);
    assert!(
        matches!(refused, Err(conserved::Error::Fence(fence::Error::Profile))),
        "wall: {refused:?}"
    );

    for case in 0..3 {
        let mut changed = result.clone();
        match case {
            0 => {
                let value = changed.rounds[0].certified.point.remove("buyer").unwrap();
                changed.rounds[0].certified.point.insert("buyer-other".into(), value);
            }
            1 => changed.rounds[0].certified.rung = "0".into(),
            _ => changed.rounds[0].certified.precision += 1,
        }
        assert!(
            matches!(conserved::replay(&bound, &changed), Err(conserved::Error::Scope)),
            "record field {case}"
        );
    }
}
/// Claim: Declared proposal and precision sequences retain residual, radius, Work and immutable inputs.
/// ´claim:pnlegacy:legacy-conserved-residual´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `conserved_residual`; selected exact values from `packages/documents/src/pins_epoch.toml` at the named source blob.
/// ´test:crate:legacy-conserved-residual´
#[test]
fn legacy_conserved_residual() {
    check_solve_accuracy();
    check_prefix_pins();
    let state = fixtures::case("conserved");
    let before = state.view().clone();
    let mut p = fixtures::fence_procedure(&state);
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    p.grid = vec!["1/4".into(), "0".into()];
    p.endpoint_grid = "1/16".into();
    p.maximum_iterations = 2;
    // The existing explicit allowance covers candidate and residual work cumulatively.
    let limits = p.enclosure.as_mut().unwrap();
    limits.refinement.precision = 4;
    limits.refinement.reduction_ceiling = 2;
    let bound = bind(&state, p.clone());
    let fence = fence::search(&bound, None).unwrap();
    assert_eq!(fence.selected.as_deref(), Some("1/4"));
    let result = conserved::solve(&bound, &fence).unwrap();
    assert_eq!(result.work, 115_287_737);
    let checked = conserved::replay(&bound, &result).unwrap();
    assert_eq!(
        checked.rounds.last().unwrap().standing,
        result.rounds.last().unwrap().standing
    );
    for case in [1, 0] {
        let mut bad = result.clone();
        if case == 0 {
            bad.rounds[0].residual = "0".into();
        } else {
            bad.rounds[0].radius = "0".into();
        }
        let refused = conserved::replay(&bound, &bad);
        assert!(if case == 0 {
            matches!(refused, Err(conserved::Error::Residual))
        } else {
            matches!(refused, Err(conserved::Error::Radius))
        });
    }
    assert_eq!(state.view(), &before);
    for case in [2, 0, 1] {
        let mut bad = result.clone();
        match case {
            0 => {
                bad.rounds[0].proposals.pop();
            }
            1 => {
                bad.rounds[0].certified.precision = 3;
            }
            _ => {
                bad.rounds.clear();
            }
        }
        assert!(matches!(conserved::replay(&bound, &bad), Err(conserved::Error::Scope)));
    }
    check_solve_work(&state, &p, &fence, &result);
    let mut alternate = p.clone();
    alternate.endpoint_grid = "1/4".into();
    let bound = bind(&state, alternate.clone());
    let comparison = conserved::solve(&bound, &fence).unwrap();
    assert_eq!(comparison.work, 114_618_499);
    for cap in [114_618_499, 114_618_499 - 1] {
        let limited = work_policy(&alternate, cap);
        let bound = bind(&state, limited.clone());
        assert_eq!(conserved::solve(&bound, &fence).is_ok(), cap == 114_618_499);
    }
}

fn work_policy(p: &Procedure, cap: u64) -> Procedure {
    let mut result = p.clone();
    result.maximum_work = cap;
    result.maximum_solve_work = cap;
    let policy = result.enclosure.as_mut().unwrap();
    policy.operation.work = policy.operation.work.min(cap);
    result
}

fn check_solve_work(state: &FrozenState, p: &Procedure, fence: &fence::Search, result: &SolveRecord) {
    for cap in [115_287_737, 115_287_737 - 1] {
        let limited = work_policy(p, cap);
        let bound = bind(state, limited.clone());
        assert_eq!(conserved::solve(&bound, fence).is_ok(), cap == 115_287_737);
    }
    let round = &result.rounds[0];
    assert_eq!(round.candidate_work, 64_097_175);
    assert_eq!(round.proposals.len(), 2);
    let repeated = &round.proposals[0];
    assert_eq!(repeated.point.len(), 4);
    assert!(
        repeated
            .point
            .values()
            .all(|value| value == repeated.point.values().next().unwrap())
    );
    assert!(repeated.primitives[2..6].windows(2).all(|pair| pair[0] == pair[1]));
    let mut replay_policy = p.clone();
    replay_policy.maximum_replay_work = repeated.work;
    let replay_bound = bind(state, replay_policy.clone());
    let checked = conserved::replay_map(&replay_bound, repeated).unwrap();
    assert_eq!(checked.image, repeated.image);
    assert!(checked.work <= repeated.work);
    for (map, expected) in [
        (&round.proposals[1], 43_330_725),
        (&round.certified, 51_033_270),
        (&round.proposals[0], 20_450_944),
    ] {
        assert_eq!(map.work, expected);
        for cap in [expected, expected - 1] {
            let limited = work_policy(p, cap);
            let bound = bind(state, limited.clone());
            let checked = conserved::evaluate_map(&bound, &map.rung, &map.point, map.precision);
            assert_eq!(checked.is_ok(), cap == expected, "cap={cap}");
        }
    }
    check_kernel_work(p, &round.certified);
    check_activation_work(p, &round.certified);
}

fn check_kernel_work(p: &Procedure, map: &MapRecord) {
    for cap in [583_937, 583_937 - 1] {
        let mut limits = p.enclosure.as_ref().unwrap().operation.clone();
        limits.work = cap;
        let mut budget = nrz_cas::limits::Budget::new(limits).unwrap();
        let output = enclosed::evaluate(&map.transport_input, &mut budget, 10000);
        assert_eq!(output.is_ok(), cap == 583_937);
        if let Ok(output) = output {
            assert_eq!(output, map.transport);
            assert_eq!(budget.usage().work, cap);
        }
    }
}

fn check_activation_work(p: &Procedure, map: &MapRecord) {
    let mut session = Session::new(p, "1/400").unwrap();
    let prefix = session.work();
    let value = map.point.values().next().unwrap().clone();
    let request = Request {
        standing: Range {
            lower: value.clone(),
            upper: value.clone(),
        },
        bleed_squared: "1/400".into(),
        wall: Some("2".into()),
        wall_enclosure: None,
        quantity: Quantity::Clamped,
    };
    let index = session.evaluate(&request).unwrap();
    assert_eq!(session.evidence(index).unwrap().primitive.evidence.work, 8_961_551);
    assert_eq!((prefix, session.work()), (4_924_286, 13_888_467));
    for cap in [13_888_467, 13_888_466] {
        let policy = work_policy(p, cap);
        let mut session = Session::new(&policy, "1/400").unwrap();
        assert_eq!(session.evaluate(&request).is_ok(), cap == 13_888_467);
    }
}

fn check_solve_accuracy() {
    let state = fixtures::case("conserved");
    let mut results = Vec::new();
    for (grid, cap) in [("1/16", 2), ("1/4", 1), ("1/16", 1), ("1/4", 2)] {
        results.push((grid, cap, accuracy_case(&state, grid, cap)));
    }
    for cap in [2, 1] {
        let a = &results.iter().find(|(d, c, _)| *d == "1/16" && *c == cap).unwrap().2;
        let z = &results.iter().find(|(d, c, _)| *d == "1/4" && *c == cap).unwrap().2;
        let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
        for (actor, range) in a {
            let other = &z[actor];
            assert!(
                !nrz_cas::Rational::parse(&range.lower, &mut b)
                    .unwrap()
                    .compare(&nrz_cas::Rational::parse(&other.upper, &mut b).unwrap(), &mut b)
                    .unwrap()
                    .is_gt()
            );
            assert!(
                !nrz_cas::Rational::parse(&other.lower, &mut b)
                    .unwrap()
                    .compare(&nrz_cas::Rational::parse(&range.upper, &mut b).unwrap(), &mut b)
                    .unwrap()
                    .is_gt()
            );
        }
    }
}

fn accuracy_case(state: &FrozenState, grid: &str, cap: u64) -> BTreeMap<String, Bounds> {
    let mut p = conserved_policy(state, grid);
    p.maximum_iterations = cap;
    let bound = bind(state, p.clone());
    let accepted = fence::search(&bound, None).unwrap();
    let result = conserved::solve(&bound, &accepted).unwrap();
    let round = &result.rounds[0];
    let expected = match (grid, cap) {
        ("1/16", 2) => 115_287_737,
        ("1/4", 1) => 71_352_757,
        ("1/16", 1) => 71_819_896,
        ("1/4", 2) => 114_618_499,
        _ => unreachable!(),
    };
    assert_eq!(result.work, expected);
    for work in [expected, expected - 1] {
        let mut limited = p.clone();
        limited.maximum_solve_work = work;
        limited.maximum_replay_work = work;
        let bounded = bind(state, limited.clone());
        assert_eq!(conserved::solve(&bounded, &accepted).is_ok(), work == expected);
        if work == expected {
            let replayed = conserved::replay(&bounded, &result).unwrap();
            assert!(
                replayed.work <= result.work,
                "replay {} producer {}",
                replayed.work,
                result.work
            );
            assert_eq!(replayed.rounds[0].standing, round.standing);
        }
    }
    assert_accuracy(round, &accepted.evidence.hull, grid);
    let mut no_solve = p.clone();
    no_solve.maximum_solve_work = 1;
    let limited = bind(state, no_solve.clone());
    assert_eq!(fence::search(&limited, None).unwrap(), accepted);
    assert!(conserved::solve(&limited, &accepted).is_err());
    let mut no_replay = p.clone();
    no_replay.maximum_replay_work = 1;
    let limited = bind(state, no_replay.clone());
    assert!(conserved::replay(&limited, &result).is_err());
    assert!(conserved::solve(&limited, &accepted).is_err());
    let mut altered = result.clone();
    altered.rounds[0].standing.values_mut().next().unwrap().upper = "999".into();
    assert!(matches!(conserved::replay(&bound, &altered), Err(conserved::Error::Residual)));
    round.standing.clone()
}

fn assert_accuracy(round: &ResidualRound, hull: &BTreeMap<String, Bounds>, grid: &str) {
    let (residual, radius, widths) = match grid {
        "1/16" => (
            "883609435249115/350734766844784",
            "4418047176245575/350734766844784",
            [
                "17480737461808201588044445/816865088589551049228292",
                "9789239633016473196927485/408432544294775524614146",
                "9751430014794363498347005/408432544294775524614146",
                "9656833631773836919198205/408432544294775524614146",
            ],
        ),
        "1/4" => (
            "110976068652445/43841845855598",
            "554880343262225/43841845855598",
            [
                "4379964147582925249900990/204216272147387762307073",
                "4914179380769986304243500/204216272147387762307073",
                "4895274571658931454953260/204216272147387762307073",
                "4847976380148668165378860/204216272147387762307073",
            ],
        ),
        _ => unreachable!(),
    };
    assert_eq!(round.residual, residual);
    assert_eq!(round.radius, radius);
    let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    for ((actor, value), width) in round.standing.iter().zip(widths) {
        let h = &hull[actor];
        let lo = nrz_cas::Rational::parse(&value.lower, &mut b).unwrap();
        let hi = nrz_cas::Rational::parse(&value.upper, &mut b).unwrap();
        assert!(
            !lo.compare(&nrz_cas::Rational::parse(&h.lower, &mut b).unwrap(), &mut b)
                .unwrap()
                .is_lt()
        );
        assert!(
            !hi.compare(&nrz_cas::Rational::parse(&h.upper, &mut b).unwrap(), &mut b)
                .unwrap()
                .is_gt()
        );
        assert_eq!(hi.sub(&lo, &mut b).unwrap().exact_string(&mut b).unwrap(), width);
    }
}

fn check_prefix_pins() {
    let state = fixtures::case("conserved");
    for (precision, expected) in [(2, 4_219_729), (4, 4_924_286)] {
        for cap in [expected, expected - 1] {
            let mut p = conserved_policy(&state, "1/16");
            p.precision = Precision::AbsoluteWidthBits(vec![precision]);
            p.enclosure.as_mut().unwrap().refinement.precision = precision;
            p.maximum_work = cap;
            p.enclosure.as_mut().unwrap().operation.work = cap;
            let result = Session::new(&p, "1/400");
            assert_eq!(result.is_ok(), cap == expected);
            if let Ok(session) = result {
                assert_eq!(session.work(), expected);
            }
        }
    }
}

/// Claim: Declared dyadic proposals project to the singleton hull, and wall binding retains source ranges.
/// ´claim:pnlegacy:legacy-conserved-projection´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `conserved_projection` and `check_wall_binding`.
/// ´test:crate:legacy-conserved-projection´
#[test]
fn legacy_conserved_projection() {
    check_evaluated_contraction();
    check_wall_binding();
    let state = fixtures::case("singleton-hull");
    let mut starts = BTreeSet::new();
    for grid in ["1/16", "1/4"] {
        let p = conserved_policy(&state, grid);
        let bound = bind(&state, p);
        let accepted = fence::search(&bound, None).unwrap();
        let result = conserved::solve(&bound, &accepted).unwrap();
        let round = &result.rounds[0];
        let start = round.proposals[0].point.values().next().unwrap();
        starts.insert(start.clone());
        assert!(Fraction::parse(start).order(Fraction(1, 3)).is_lt());
        assert!(round.certified.point.values().all(|point| point == "1/3"));
        assert!(
            round
                .standing
                .values()
                .all(|range| range.lower == "1/3" && range.upper == "1/3")
        );
        assert_eq!(round.residual, "0");
        conserved::replay(&bound, &result).unwrap();
        for case in [1, 0] {
            let mut changed = result.clone();
            if case == 0 {
                *changed.rounds[0].proposals[0].point.values_mut().next().unwrap() = "9".into();
            } else {
                changed.rounds[0].contraction = "1".into();
            }
            let refused = conserved::replay(&bound, &changed);
            assert!(if case == 0 {
                matches!(refused, Err(conserved::Error::Scope))
            } else {
                matches!(refused, Err(conserved::Error::Residual))
            });
        }
    }
    assert_eq!(starts.len(), 2);
    let p = conserved_policy(&state, "1/3");
    let bound = bind(&state, p);
    let accepted = fence::search(&bound, None).unwrap();
    assert!(matches!(conserved::solve(&bound, &accepted), Err(conserved::Error::Scope)));
}

fn check_evaluated_contraction() {
    let state = fixtures::case("conserved");
    for rung in ["1/8", "0"] {
        let mut p = conserved_policy(&state, "1/16");
        p.grid = if rung == "0" {
            vec!["0".into()]
        } else {
            vec![rung.into(), "0".into()]
        };
        let bound = bind(&state, p);
        let accepted = fence::search(&bound, None).unwrap();
        assert_eq!(accepted.selected.as_deref(), Some(rung));
        let result = conserved::solve(&bound, &accepted).unwrap();
        let round = &result.rounds[0];
        let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
        let c = nrz_cas::Rational::parse(&round.contraction, &mut b).unwrap();
        let upper = nrz_cas::Rational::parse(&accepted.evidence.attempts.last().unwrap().margined_fence.upper, &mut b).unwrap();
        let margin = nrz_cas::Rational::parse("5/4", &mut b).unwrap();
        assert_eq!(c, upper.div(&margin, &mut b).unwrap());
        assert!(accepted.evidence.hull.values().all(|hull| hull.lower != hull.upper));
        if rung == "0" {
            assert!(c.is_zero());
            assert_eq!(round.standing, round.certified.image);
        } else {
            let old = nrz_cas::Rational::parse("4/5", &mut b).unwrap();
            assert!(c.compare(&old, &mut b).unwrap().is_lt());
            let r = nrz_cas::Rational::parse(&round.residual, &mut b).unwrap();
            let radius = nrz_cas::Rational::parse(&round.radius, &mut b).unwrap();
            let old_radius = r.mul(&nrz_cas::Rational::parse("5", &mut b).unwrap(), &mut b).unwrap();
            assert!(radius.compare(&old_radius, &mut b).unwrap().is_lt());
        }
        conserved::replay(&bound, &result).unwrap();
        if rung == "0" {
            let mut bad = accepted.clone();
            bad.evidence.attempts.last_mut().unwrap().margined_fence.upper = "1/2".into();
            assert!(conserved::solve(&bound, &bad).is_err());
        }
    }
}

fn check_wall_binding() {
    for (name, wall) in [("wall-binding-2", "2"), ("wall-binding-1/8", "1/8")] {
        let state = fixtures::case(name);
        assert_eq!(state.last_wall.as_deref(), Some(wall));
        for ceiling in [3, 1, 4, 2] {
            let mut p = conserved_policy(&state, "1/16");
            p.enclosure.as_mut().unwrap().refinement.reduction_ceiling = ceiling;
            let got = BoundProcedure::new(&state, p, Limits::default());
            if ceiling < 2 || (wall == "1/8" && ceiling < 4) {
                assert!(matches!(got, Err(ProcedureError::WallRange)));
            } else {
                assert!(got.is_ok());
            }
        }
    }
}
