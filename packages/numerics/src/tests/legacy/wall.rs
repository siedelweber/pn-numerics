//! Numerical consumption of the separately bound inverse-wall reference.
//! (´tab:pnlegacy:tests´) (´dec:pnlegacy:reference´)

use super::{
    fixtures,
    map::{Q, independent_activation},
};
use crate::{
    backend,
    evidence::{
        conserved::SolveRecord,
        legacy_input::FrozenState,
        preparation_procedure::Procedure,
        primitive::{Node, Range},
        solve::{Completion, Precision},
        wall::{Floor, Inputs, Previous, Record},
    },
    legacy::{
        bound::{BoundProcedure, ProcedureError},
        conserved, fence,
        wall::{BoundReference, Error},
    },
    preparation::{self, activation},
};
use nrz_cas::limits::Limits;

fn policy(state: &FrozenState, inverse: bool) -> Procedure {
    let mut p = fixtures::fence_procedure(state);
    p.precision = Precision::AbsoluteWidthBits(vec![8, 16, 24]);
    p.grid = vec!["1".into(), "1/2".into(), "0".into()];
    p.endpoint_grid = "1/128".into();
    p.maximum_iterations = 2;
    p.maximum_work = 2_000_000_000;
    p.maximum_solve_work = p.maximum_work;
    p.maximum_replay_work = p.maximum_work;
    let limits = p.enclosure.as_mut().unwrap();
    limits.operation.work = p.maximum_work;
    limits.operation.arithmetic_steps = 100_000_000;
    limits.operation.literal_bytes = 4096;
    limits.store = limits.operation.clone();
    limits.refinement.precision = 8;
    limits.refinement.reduction_ceiling = 2;
    limits.refinement.rounds = 2;
    let profile = p.fence.as_mut().unwrap();
    profile.shape = vec!["one".into(), "half".into(), "quarter".into(), "eighth".into()];
    profile.inverse_wall = inverse;
    p
}

fn definition() -> Inputs {
    Inputs {
        width: "1".into(),
        cumulative_tilt: "15/8".into(),
        bracket: Range {
            lower: "1/2".into(),
            upper: "1".into(),
        },
        stopping_width: "1/128".into(),
        maximum_steps: 64,
        maximum_work: 2_000_000_000,
        maximum_replay_work: 2_000_000_000,
        floor: Floor::Rational,
        previous: Previous::Target,
        door: "1".into(),
        absolute_cap: "1/10".into(),
        relative_cap: "1/4".into(),
        deadband: "1/20".into(),
    }
}

fn bind_reference<'a>(bound: &'a BoundProcedure<'_>, input: Inputs) -> BoundReference<'a> {
    BoundReference {
        procedure: bound.inputs().1,
        input,
    }
}

fn enclosed_fence(bound: &BoundProcedure<'_>, result: &fence::Search) {
    let p = bound.inputs().1;
    assert_eq!(result.evidence.attempts[0].completion, Completion::Fail);
    for attempt in &result.evidence.attempts {
        for index in &attempt.primitives {
            let record = &result.evidence.primitives[*index];
            let input = activation::fence::Inputs {
                wall: "1/2".into(),
                bleed_squared: "1/400".into(),
                width: "1".into(),
                margin: "5/4".into(),
                cumulative_tilt: if attempt.rung == "1" { "15/8" } else { "15/16" }.into(),
            };
            let query = activation::fence::query(p, &input).unwrap().query;
            assert_eq!(record.query, query);
            let mut policy = p.clone();
            policy.enclosure.as_mut().unwrap().refinement.precision = record.precision;
            let endpoint = backend::evaluate(&policy.core(), &query, None).unwrap();
            assert_eq!(endpoint.bounds, record.evidence.bounds);
        }
    }
    let left = independent_activation(Q(1, 2), false, true);
    let right = independent_activation(Q(65, 128), false, true);
    assert!(!left.0.le(Q(16, 75)));
    assert!(!Q(16, 75).le(right.1));
}

fn enclosed_work(
    state: &FrozenState,
    p: &Procedure,
    wall: &Record,
    fence: &fence::Search,
    solved: &SolveRecord,
    costs: (u64, u64),
) {
    let (production, replay) = costs;
    for (n, r, passes) in [
        (production - 1, replay, false),
        (production, replay, true),
        (production, replay - 1, false),
    ] {
        let mut policy = p.clone();
        policy.maximum_solve_work = n;
        policy.maximum_replay_work = r;
        let bound = BoundProcedure::new(state, policy, Limits::default()).unwrap();
        let reference = bind_reference(&bound, definition());
        let consumed = if p.fence.as_ref().unwrap().inverse_wall {
            Some(reference.consume(&bound, wall).unwrap())
        } else {
            None
        };
        let active = consumed.as_ref().unwrap_or(&bound);
        assert_eq!(conserved::solve(active, fence).is_ok(), passes, "production={n} replay={r}");
        assert_eq!(conserved::replay(active, solved).is_ok(), r == replay);
    }
}

fn enclosed_refusals(bound: &BoundProcedure<'_>, wall: &Record, solved: &SolveRecord) {
    let mut wrong_bleed = bound.inputs().1.clone();
    wrong_bleed.fence.as_mut().unwrap().bleed_squared = "one".into();
    let changed = BoundProcedure::new(bound.inputs().0, wrong_bleed, Limits::default()).unwrap();
    let reference = bind_reference(&changed, definition());
    assert!(matches!(
        reference.consume(&changed, wall),
        Err(Error::Fence(fence::Error::Profile))
    ));
    for field in [1, 0] {
        let mut input = definition();
        if field == 0 {
            input.width = "2".into();
        } else {
            input.cumulative_tilt = "1".into();
        }
        let reference = bind_reference(bound, input);
        assert!(matches!(reference.consume(bound, wall), Err(Error::Scope)));
    }
    let reference = bind_reference(bound, definition());
    let mut changed = wall.clone();
    changed.target.as_mut().unwrap().upper = "1".into();
    assert!(matches!(
        reference.consume(bound, &changed),
        Err(Error::Wall(preparation::wall::Error::Record))
    ));
    let active = reference.consume(bound, wall).unwrap();
    let mut zero = conserved::evaluate_map(&active, "0", &solved.rounds[0].certified.point, 8).unwrap();
    assert_eq!(zero.primitives.len(), 0);
    zero.wall_enclosure.as_mut().unwrap().upper = "1".into();
    assert!(matches!(conserved::replay_map(&active, &zero), Err(conserved::Error::Scope)));
    let mut input = definition();
    input.previous = Previous::Rational(fixtures::epoch_wall_floor_rational().into());
    let capped = preparation::wall::evaluate(bound.inputs().1, &input).unwrap();
    let reference = bind_reference(bound, input);
    assert!(matches!(
        reference.consume(bound, &capped),
        Err(Error::Procedure(ProcedureError::WallRange))
    ));
}

/// Claim: The replayed inverse-wall enclosure retains its frozen scope and declared solve limits.
/// ´claim:pnlegacy:legacy-enclosed-wall-solve´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `enclosed_wall_solve`, `enclosed_work`, `enclosed_refusals` and `enclosed_fence`.
/// ´test:crate:legacy-enclosed-wall-solve´
#[test]
fn legacy_enclosed_wall_solve() {
    let state = fixtures::case("enclosed");
    let before = state.view().clone();
    let charged_wall = state.last_wall.clone();
    for inverse in [true, false] {
        let p = policy(&state, inverse);
        let bound = BoundProcedure::new(&state, p.clone(), Limits::default()).unwrap();
        let input = definition();
        let wall = preparation::wall::evaluate(&p, &input).unwrap();
        assert_eq!(wall.target.as_ref().unwrap().lower, "1/2");
        assert_eq!(wall.target.as_ref().unwrap().upper, "65/128");
        let reference = bind_reference(&bound, input);
        let consumed = if inverse {
            Some(reference.consume(&bound, &wall).unwrap())
        } else {
            None
        };
        let active = consumed.as_ref().unwrap_or(&bound);
        let fence = fence::search(active, None).unwrap();
        assert_eq!(fence.selected.as_deref(), Some(if inverse { "1/2" } else { "1" }));
        if inverse {
            enclosed_fence(&bound, &fence);
        }
        let solved = conserved::solve(active, &fence).unwrap();
        let checked = conserved::replay(active, &solved).unwrap();
        assert_eq!(solved.rounds.len(), 3);
        assert_eq!(
            solved.rounds.last().unwrap().standing,
            checked.rounds.last().unwrap().standing
        );
        if inverse {
            for round in &solved.rounds {
                let map = &round.certified;
                let activations = &map.primitives[2..2 + map.point.len()];
                assert_eq!(activations.len(), 5);
                for activation in activations {
                    let query = &activation.query;
                    assert_eq!(query.coordinates[3], *wall.target.as_ref().unwrap());
                    assert!(
                        query
                            .nodes
                            .iter()
                            .any(|node| matches!(node, Node::Clamp(0, index) if query.nodes[*index] == Node::Coordinate(3)))
                    );
                }
            }
            let mut changed = solved.clone();
            changed.rounds[0].certified.wall_enclosure.as_mut().unwrap().upper = "1".into();
            assert!(matches!(conserved::replay(active, &changed), Err(conserved::Error::Scope)));
        }
        let (production, replay, residuals) = if inverse {
            (
                612_584_299,
                380_980_787,
                [
                    "5670141826438649515891619368601199708332953414052388146919623/981010981479406899837363992476113976808150623333565068647018368",
                    "158459167044379273832471725989253443784384870325214392084444336722433273594407277236757607522198685041639631556016670729113/41698426653304478132274004120036559947438140753445930447086199182362541242148577432681496137945158911327465068169836485201280",
                    "154384356534326173951113198299405577634554285670260280189045521572196148144100982293584088608415339639816313833558425587755955994232765063577225262164976701288127670987487175037028274684088163898954996761/40677082559805512101152199789879933607564018006795460058126514322933456888137157109515011992513424507201615092650143047085721624065839183451394697839601295923799011604521478146473911063886593048570925736576",
                ],
            )
        } else {
            (
                455_927_402,
                252_822_503,
                [
                    "95835251845316451407327/17577709914569017269853056",
                    "1342422069073379924110811894088156726642243/372794307304807277232275496297520517193064960",
                    "173939885486187734702589247281184449958500746197177318821128591607/48412748022768835731083442280110380961561562754342471004276514293632",
                ],
            )
        };
        assert_eq!((solved.work, checked.work), (production, replay));
        assert_eq!(
            solved.rounds.iter().map(|round| round.residual.as_str()).collect::<Vec<_>>(),
            residuals
        );
        enclosed_work(&state, active.inputs().1, &wall, &fence, &solved, (production, replay));
        if inverse {
            enclosed_refusals(&bound, &wall, &solved);
        }
    }
    assert_eq!(state.view(), &before);
    assert_eq!(state.last_wall, charged_wall);
}
