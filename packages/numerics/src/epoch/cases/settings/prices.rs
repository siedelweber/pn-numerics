//! Branch first, eligibility next (´alg:pnset:price´).
use super::*;
use crate::epoch::arithmetic::questions::gain::ROOM;
use crate::epoch::grid::{
    Branch, Cuts,
    Direction::{Down, Up},
    Inverse, Search, Selection, Winner,
};
use Verdict::{Fail as F, Pass as P};
use fence::opened;

const FLOOR: &str = "3/37";
const NEAR: &str = "41/500";
/// 2⁻⁶⁰.
const TINY: &str = "1/1152921504606846976";

/// Name, wall and W, then the two caps and the deadband, what follows, and what Check compares in this order.
type Choosing = (
    &'static str,
    [&'static str; 2],
    [&'static str; 3],
    [&'static str; 2],
    &'static [Verdict],
);

/// Claim: The current wall governs both steps, including the final grid (´alg:pnset:price´).
/// Evidence: On the grid of `DownRoot` the point nearest to the inverse lies behind the relative cap. In Sparse neither 8 nor 9
/// is eligible. In `BeyondOld` the index lies below the old lower step.
/// ´claim:pnset:declared-price´
/// ´test:unit:declared-price´
#[test]
fn declared_price() {
    #[rustfmt::skip]
    let rows: [Choosing; 16] = [
        ("Equal", ["3/34", "0"], ["1/10", "1/4", "3/37"], ["hold", "3/34"], &[P, P]),
        ("BelowEdge", ["3/34", "0"], ["1/10", "1/4", "1/16"], ["floor", FLOOR], &[F, P, P]),
        ("DownRoot", [NEAR, "64/465"], ["1/10", "1/200", "0"], ["down", "31/20"], &[P, F, F, F, F, F]),
        ("DownShort", [NEAR, "64/465"], ["1/10", "1/400", "0"], ["cap", "16359/200000"], &[P, F, F, F, F, P]),
        ("DownShort in the wall", [NEAR, "64/465"], ["41/200000", "1/4", "0"], ["cap", "16359/200000"], &[P, F, F, F, F, P]),
        ("DownShort in the band", [NEAR, "64/465"], ["1/10", "1/400", "1/300"], ["cap", "16359/200000"], &[P, F, F, P]),
        ("UpRelative", [FLOOR, "1"], ["1/10", "1/4", "0"], ["cap", "15/148"], &[F, F, P]),
        ("UpRelative in the band", [NEAR, "1"], ["1/10", "1/8", "1/4"], ["cap", "369/4000"], &[F, P]),
        ("UpRelative in the wall", [FLOOR, "1"], ["1/80", "1/4", "0"], ["cap", "277/2960"], &[F, F, P]),
        ("UpRoot", [FLOOR, "64/465"], ["1/10", "17/1500", "0"], ["up", "31/20"], &[F, F, F]),
        ("UpRoot capped", [FLOOR, "32/225"], ["1/10", "17/1500", "0"], ["cap", NEAR], &[F, F, P]),
        ("High", [FLOOR, "64/375"], ["1/10", "1/4", "1/4"], ["hold", FLOOR], &[P, P]),
        ("Tiny", [NEAR, "1600000000/11575998273"], ["1/10", "1/200", TINY], ["down", "3858666091/2500000000"],
            &[P, F, F, F, F, F]),
        ("BeyondOld", ["1/10", "64/465"], ["1/10", "1/4", "0"], ["down", "31/20"], &[P, F, F, F, P, F]),
        ("Sparse", ["87/1000", "64/465"], ["1/10", "1/4", "0"], ["down", "31/20"], &[P, F, F, F, P, F]),
        ("WallAlone", ["1/10", "4/75"], ["1/100", "1/10", "1/20"], ["hold", "1/10"], &[P, F, P]),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for &(id, [w, width], [a, r, h], [kind, number], shown) in &rows {
            runs.row(&format!("{id} {half:?}"), || {
                let mut c = base();
                caps(&mut c, a, r, h);
                if id == "WallAlone" {
                    c.standing_rules.margin = q("19/5");
                    walk(&c, half);
                }
                if id.ends_with("in the wall") {
                    c.controller.next_numeraire.number = fraction("1/10");
                }
                let (direction, number) = (if kind == "down" { Down } else { Up }, fraction(number));
                let inverse = matches!(kind, "down" | "up");
                let expected = if inverse {
                    Choice::Inverse {
                        branch: name("inverse"),
                        direction,
                        target: number.clone(),
                    }
                } else {
                    Choice::Chosen {
                        branch: name(kind),
                        ideal: number.clone(),
                    }
                };
                // What Evaluate hears from the walk before. In Tiny that settles nothing.
                let passed = id.starts_with("Down") || matches!(id, "BeyondOld" | "Sparse" | "WallAlone");
                let (evidence, result) = choice::configured(half, width, w, (ROOM, ROOM), &c, passed).result;
                assert_eq!(result, Ok(expected));
                let verdicts: Vec<_> = evidence.iter().map(decided).collect();
                assert_eq!(verdicts, if half == Check { shown } else { &[] });
                let branch = if inverse {
                    Branch::Inverse(Inverse {
                        direction,
                        target: &number,
                    })
                } else {
                    Branch::Rational { ideal: &number }
                };
                let select = |step, index, wall| grid(&c, half, w, branch, [step, index, wall]);
                match id {
                    "DownRoot" => select("1/2000", "164", NEAR),
                    "UpRoot" | "BeyondOld" => select("1/1000", "82", NEAR),
                    "UpRelative" => select("1/1000", "101", "101/1000"),

                    "Sparse" => select("1/100", "", ""),
                    _ => {}
                }
            });
        }
    }
    runs.finish();
}

fn decided(x: &Comparison) -> Verdict {
    match x {
        Comparison::Tested(test) => test.verdict.clone(),
        Comparison::Gain(gain) => gain.verdict.clone(),
        Comparison::Empty(_) => panic!("{x:?}"),
    }
}

/// The step on a Wall grid. Without an index 9 stands above 8 at the two ends. Only `BeyondOld` asks for a gain.
fn grid(c: &Causes, half: Operation, w: &str, branch: Branch<'_>, [step, index, wall]: [&str; 3]) {
    let question = Selection {
        metric: &Metric::Wall,
        origin: &fraction("0"),
        quantum: &fraction(step),
        wall: &q(w),
        branch,
        numeraire: &c.controller.next_numeraire,
    };
    let caps = evaluate::request::bounds(&mut opened(Evaluate, ROOM, ROOM), c).unwrap();
    let answer = choice::ask(
        half,
        (ROOM, ROOM),
        |a| cuts::bare(evaluate::select(a, &question, &caps)),
        |a| check::probe::select(a, &question, c),
    );
    let mut proof = Cuts::default();
    if w == "1/10" && half == Check {
        proof.upper = Some(replay::gain("33/400", Ge, "31/20", F));
    }
    let end = |n| ratio(n, &inputs::s());
    let expected = if index.is_empty() {
        Search::Ended(test(None, end("9"), Le, end("8"), false))
    } else {
        let winner = Winner {
            index: fraction(index),
            price: fraction(wall),
            wall: fraction(wall),
        };
        Search::Chosen((winner, proof))
    };
    assert_eq!(answer.result, (vec![], Ok(expected)));
}

/// `WallAlone` in the walk over the strengths, which selects one under its margin too.
fn walk(c: &Causes, half: Operation) {
    if half == Evaluate {
        let result = prefix::with_margin("4/75", "1/10", "1 0", ROOM, ROOM, &c.standing_rules.margin.number);
        assert_eq!(result.result, Ok(vec![(prefix::cell("32 4126147210+1"), P)]));
    } else {
        let mut c = c.clone();
        c.present.wall = q("1/10");
        let mut hand = record(&c);
        hand.attempts = vec![prefix::claim("1 0 1")];
        let reply = check::probe::attempts(opened(Check, ROOM, ROOM), &c, &hand, Some(&fraction("4/75")));
        assert_eq!(reply.result.1, Ok((q("1"), fraction("1"))));
    }
}
