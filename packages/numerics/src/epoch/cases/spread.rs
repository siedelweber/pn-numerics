//! Scores and one hop before the hulls (´alg:pnwidth:bases´), (´alg:pnwidth:tilt´), (´alg:pnwidth:pass´).
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::questions::{ascending, stop};
use super::super::arithmetic::{producer, verifier};
use super::super::leaves::place;
use super::*;
use Answer::{Images, Insufficient, Scores};
use Call::{Bases, Pass, Tilt};
use Operation::{Check, Evaluate};
use base::power;
use fence::{ACCOUNT, EXPRESSION, bill, charged, opened, requested, short, too_large};
use trial::{activation, closed, interval};

const AT: Place = place(Projection::Epoch, "Epoch.trial");
const SPACE: u64 = ROOM - OPENING.storage;
const WORK: u64 = ROOM - OPENING.work;

/// Source, recipient and weight.
type Edge = (usize, usize, Pair);
/// Balance, count and emission of one person, or both masses after the hop and their quotient.
type Person<'a> = [&'a str; 3];
/// Name, b, bases, wall, coordinates and answer.
type Tilted<'a> = (&'a str, u32, &'a str, &'a str, &'a [&'a str], Answer);
/// Name, u, people, scores and images.
type Passed<'a> = (&'a str, &'a str, &'a [Person<'a>], &'a str, &'a [Person<'a>]);

#[derive(Clone, Copy)]
enum Call<'a> {
    Bases(usize, &'a [Cell]),
    Tilt(&'a [Edge], &'a str, &'a [&'a str]),
    Pass(&'a str, &'a [Person<'a>], &'a [Edge]),
}

#[derive(Debug, PartialEq)]
enum Answer {
    Scores(Vec<Edge>),
    Insufficient,
    Images(Vec<[Pair; 3]>),
}

/// The names of Evaluate in one place, as the probe has those of Check.
mod forward {
    pub(super) use super::evaluate::digits::{Digits, Powers, enclose};
    pub(super) use super::evaluate::hop::{Mass, pass};
    pub(super) use super::evaluate::scores::{Roots, Score, bases, tilt};
}

// Only the private types and the imports differ. Supplied scores are enclosed on another account, so the receipt shows
// only what the call spends.
fn ask(half: Operation, b: u32, call: Call<'_>, storage: u64, work: u64) -> Reply<Result<Answer, Fault>> {
    let mut a = opened(half, storage, work);
    macro_rules! enter {
        ($route:path, $numbers:path) => {{
            use $numbers as numbers;
            use $route as route;
            let mut powers = route::Powers::new(32);
            let supplied = |edges: &[Edge]| -> Vec<route::Score> {
                let (mut other, mut table) = (opened(half, SPACE, WORK), route::Powers::new(32));
                edges
                    .iter()
                    .map(|(from, to, Pair { lower, upper })| {
                        let [low, high] = [lower, upper].map(|end| numbers::Number::paid(&end.0, &mut other).unwrap());
                        route::Score {
                            from: *from,
                            to: *to,
                            weight: route::enclose(&mut other, &mut table, b, (&low, &high)).unwrap(),
                        }
                    })
                    .collect()
            };
            let show = |scores: Option<Vec<route::Score>>| match scores {
                Some(list) => Scores(list.into_iter().map(|x| (x.from, x.to, x.weight.into_pair())).collect()),
                None => Insufficient,
            };
            match call {
                Bases(count, cells) => {
                    let keys = ["A", "B", "C", "D"].map(inputs::actor);
                    let actors: Vec<_> = keys[..count].iter().collect();
                    let cells: Vec<_> = cells.iter().collect();
                    route::bases(&mut a, &mut powers, b, &actors, &cells).map(show)
                }
                Tilt(edges, wall, point) => {
                    let point: Vec<_> = point.iter().copied().map(fraction).collect();
                    let roots = &mut route::Roots::default();
                    route::tilt(&mut a, &mut powers, b, &supplied(edges), &fraction(wall), &point, roots).map(show)
                }
                Pass(unit, people, edges) => {
                    let values: Vec<_> = people.iter().map(|person| person.map(fraction)).collect();
                    let people: Vec<_> = values
                        .iter()
                        .map(|[balance, count, emission]| route::Mass {
                            balance,
                            count,
                            emission,
                        })
                        .collect();
                    route::pass(&mut a, &mut powers, b, &fraction(unit), &people, &supplied(edges)).map(|list| {
                        let rows = list.into_iter().map(|x| [x.amount, x.count, x.image]);
                        Images(rows.map(|row| row.map(route::Digits::into_pair)).collect())
                    })
                }
            }
        }};
    }
    let result = match half {
        Evaluate => enter!(forward, producer),
        Check => enter!(check::probe, verifier),
    };
    closed(half, a, result)
}

fn run(half: Operation, b: u32, call: Call<'_>) -> Answer {
    ask(half, b, call, SPACE, WORK).result.unwrap()
}

/// `AD 1 1/4` is a cell of Opinions from A to D and `DD` a Registration. The first acts increase in the written order.
pub(super) fn cells(text: &str) -> Vec<Cell> {
    text.split(", ")
        .enumerate()
        .map(|(i, cell)| {
            let (author, recipient) = cell[..2].split_at(1);
            let coordinates = cell[2..].trim_start().split_once(' ');
            opinion_cells::cell(author, &[&format!("{i:02}")], recipient, coordinates)
        })
        .collect()
}

/// `AB 3/4 7/8` is the score from A to B with both ends of its weight, and one number stands for equal ends.
fn edges(text: &str) -> Vec<Edge> {
    let person = |name: &str| "ABCD".find(name).unwrap();
    text.split_terminator(", ")
        .map(|edge| {
            let (from, to) = edge[..2].split_at(1);
            (person(from), person(to), interval(&edge[3..]))
        })
        .collect()
}

fn images(people: &[Person<'_>]) -> Answer {
    Images(people.iter().map(|person| person.map(interval)).collect())
}

/// Claim: Weights add at the frozen recipient and only other scores take its clamped activation
/// (´verif:pnwidth:scores´), (´verif:pnwidth:base´), (´verif:pnwidth:score-stop´).
/// Evidence: Repeated unequal roots separate a sum from its terms, and 80 digits show a question at a fixed precision.
/// Moving C changes two edges. The scores reach C before B, so the order of the questions decides between an insufficient
/// range and a refusal, in T3 and with exchanged coordinates in T4.
/// ´claim:pnwidth:spread-scores´
/// ´test:unit:spread-scores´
#[test]
fn spread_scores() {
    let (below, odd) = (BOUNDARY[2].as_str(), BOUNDARY[3].as_str());
    let small: &str = &format!("1/{}", power(1000));
    let tiny: &str = &format!("1/{}", shift(&power(2048), 1));
    let homes = "AA 2, AB 1, AC 1, AD 1/2, BB 2, BC 1, CC 2, DD 2";
    let (two, three) = ("AA 2, AB 1, BB 2", "AA 2, AC 1, BB 2, CB 1, CC 2");
    // Name, b, persons, cells and scores.
    #[rustfmt::skip]
    let bases = [
        ("B1 FourHomes", 32, 4, "DD, AD 1 1/4, CC, BC 1 1, BB, AC 1 1, AB 1 1, AA", homes),
        ("B2 RootsAndSums", 32, 3, "BB, BC 1 1/2, AA, BC 1/500 1/2, AA -1 1/2, BC 1/500 1/2000, AB 1/500 1/2000, BB 1 -1/2, \
            BC 1/500 1/2, BA 1 0, BA 0 1",
            "AA 726683443/268435456 2906733773/1073741824, AB 2199023255/2199023255552 274877907/274877906944, \
            BB 726683443/268435456 2906733773/1073741824, BC 414116631/536870912 3312933051/4294967296, CC 1"),
        ("B4 EightyDigits", 80, 2, "AA, BB, AB 1/500 1/2000",
            "AA 2, AB 309485009821345068724781/309485009821345068724781056 \
            618970019642690137449563/618970019642690137449562112, BB 2"),
    ];
    #[rustfmt::skip]
    let tilts: [Tilted<'_>; 4] = [
        ("T1 TwoBelowTheWall", 32, homes, "1/3", &["1/2", "1/8", "1/4", "1"], Scores(edges(
            "AA 2, AB 3448297181/4294967296 1724148591/2147483648, AC 3448297181/4294967296 1724148591/2147483648, \
            AD 3855527609/8589934592 1927763805/4294967296, BB 2, BC 3448297181/4294967296 1724148591/2147483648, CC 2, DD 2"))),
        ("T2 MoveC", 32, "AA 2, AB 0 1, AC 3/2, AD 1/2, BB 2, BC 3/8 5/8, CC 2, DD 2", "1/3", &["1/2", "1/8", "1", "1"],
            Scores(edges("AA 2, AB 0 1724148591/2147483648, AC 1445822853/1073741824 722911427/536870912, \
            AD 3855527609/8589934592 1927763805/4294967296, BB 2, BC 1445822853/4294967296 2409704757/4294967296, CC 2, DD 2"))),
        ("T3 NoRange", 32, three, small, &[below, small, below], Insufficient),
        ("T6 EightyDigits", 80, two, "1/3", &["1", "1"], Scores(edges(
            "AA 2, AB 1085234543960843590437919/1208925819614629174706176 \
            33913579498776362201185/37778931862957161709568, BB 2"))),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let mut row = |name: &str, f: &dyn Fn()| runs.row(&format!("{name} {half:?}"), f);
        for (name, b, count, input, want) in bases {
            row(name, &|| {
                assert_eq!(run(half, b, Bases(count, &cells(input))), Scores(edges(want)));
            });
        }
        row("B3 TinyPair", &|| {
            let answer = run(half, 32, Bases(2, &cells(&format!("AA, BB, AB {tiny} {tiny}"))));
            let Scores(list) = &answer else { panic!("{answer:?}") };
            let upper = &list[1].2.upper.0;
            ascending(&[tiny, upper, "1/281474976710656"]);
            assert_eq!(answer, Scores(edges(&format!("AA 2, AB 0 {upper}, BB 2"))));
        });
        for (name, b, input, wall, point, want) in &tilts {
            row(name, &|| {
                assert_eq!(run(half, *b, Tilt(&edges(input), wall, point)), *want);
            });
        }
        row("T1 OneQuestionForTwo", &|| {
            let point = ["1/2", "1/8", "1/4", "1"];
            let receipt = ask(half, 32, Tilt(&edges(homes), "1/3", &point), SPACE, WORK).receipt;
            let alone = |s| activation(half, s, 48, SPACE, WORK).receipt.child_work;
            assert!(receipt.child_work < 2 * alone("1/3") + alone("1"), "{receipt:?}");
        });
        for (name, input, wall, point, at) in [
            ("T4 StopBeforeNoRange", three, small, &[small, below, small][..], AT),
            ("T5 LargestSum", two, "1", &["1", odd][..], EXPRESSION),
        ] {
            row(name, &|| {
                let Reply { result, receipt } = ask(half, 32, Tilt(&edges(input), wall, point), SPACE, WORK);
                assert_eq!(result.unwrap_err(), too_large(&receipt, at));
            });
        }
    }
    runs.finish();
}

/// Claim: One source divisor feeds both channels, then retention enters the rounded arrivals
/// (´verif:pnwidth:chain´), (´verif:pnwidth:raw´), (´verif:pnwidth:roundings´), (´verif:pnwidth:pass-stop´).
/// Evidence: Unequal counts expose swapped channels. P12 separates successive outward roundings. A row and a count that can
/// be zero stop alike. Refusing the last debit must withhold every answer, even when the first person is ready.
/// ´claim:pnwidth:spread-pass´
/// ´test:unit:spread-pass´
#[test]
fn spread_pass() {
    #[rustfmt::skip]
    let table: [Passed<'_>; 8] = [
        ("P1 Chain", "2", &[["2", "2", "1/2"], ["8", "2", "1"], ["8", "1", "1"]], "AA 1, AB 1, BB 1, BC 1, CC 1",
            &[["3/4", "3/2", "1/2"], ["9/4", "3/2", "3/2"], ["6", "2", "3"]]),
        ("P2 UncertainEdge", "2", &[["6", "2", "1/2"], ["8", "1", "1"]], "AA 2, AB 3/4 7/8, BB 2",
            &[["9/4 11/4", "13/8 7/4", "5/4 7/4"], ["4 5", "5/4 11/8", "11/4 4"]]),
        ("P3 TwoThirdsKept", "3", &[["1", "1", "1/3"]], "AA 1",
            &[["9/32 3/8", "15/16 9/8", "1/4 13/32"]]),
        ("P4 SmallRemainder", "1", &[["1", "1", "31/32"], ["1", "1", "1"]], "AB 1, BB 1",
            &[["1/32", "1/32", "1"], ["15/8 2", "15/8 2", "15/16 9/8"]]),
        ("P5 ThreeArrivals", "1", &[["2", "1", "1"], ["1/8", "1", "1/2"], ["1/8", "1", "1"]], "AA 1, AB 1, BB 1, CB 1, CC 1",
            &[["1", "1/2", "2"], ["9/8 5/4", "2", "9/16 5/8"], ["1/16", "1/2", "1/8"]]),
        ("P6 TwoArrivals", "1", &[["2", "1", "1"], ["1/8", "1", "1/2"]], "AA 1, AB 1, BB 1",
            &[["1", "1/2", "2"], ["1 5/4", "3/2", "5/8 7/8"]]),
        ("P12 EveryStep", "3", &[["4", "19", "7/9"], ["18", "29", "1/3"], ["21", "6", "3/7"]],
            "AA 2, AB 5/8, AC 7/8, BA 9/8 5/4, BB 9/4, CB 9/8, CC 2",
            &[["5/4 9/4", "12 24", "13/256 3/16"], ["11/2 8", "22 36", "9/64 3/8"], ["5 15/2", "15/2 11", "7/16 1"]]),
        ("P13 SilentAndPenniless", "1", &[["19", "3", "4/5"], ["4", "3", "0"], ["0", "5", "1/5"], ["7", "10", "3/7"]],
            "AA 2, AB 0 1, BB 2, BC 9/8, CA 1/2 5/8, CB 9/8, CC 2, DA 7/8, DD 2",
            &[["11 26", "3 11/2", "2 9"], ["4 13", "13/4 5", "3/4 4"], ["0", "4 11/2", "0"], ["5 7", "8 10", "1/2 7/8"]]),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let mut row = |name: &str, f: &dyn Fn()| runs.row(&format!("{name} {half:?}"), f);
        for (name, unit, people, scores, want) in table {
            row(name, &|| {
                assert_eq!(run(half, 4, Pass(unit, people, &edges(scores))), images(want));
            });
        }
        for (name, count, scores) in [
            ("P10 LowerEndZero", 1, "AA 0 1"),
            ("P11 NoScores", 1, ""),
            ("P14 CountCanBeZero", 2, "AA 0 1, AB 1, BB 1"),
        ] {
            row(name, &|| {
                let people = [["1"; 3]; 2];
                let Reply { result, receipt } = ask(half, 4, Pass("1", &people[..count], &edges(scores)), SPACE, WORK);
                let want = stop(&receipt, FaultKind::BackendFailure, AT, "identity", Cause::Nrz);
                assert_eq!(result.unwrap_err(), want);
            });
        }
        // P2 again, first for what it spends.
        let (_, unit, people, scores, want) = table[1];
        let again = |storage, work| ask(half, 4, Pass(unit, people, &edges(scores)), storage, work);
        let Usage { storage, work, .. } = charged(&again(SPACE, WORK).receipt);
        row("P7 ExactWork", &|| {
            let Reply { result, receipt } = again(SPACE, work);
            assert_eq!(result.unwrap(), images(want));
            assert_eq!(charged(&receipt).work, work);
        });
        row("P8 LastWork", &|| {
            let Reply { result, receipt } = again(SPACE, work - 1);
            let fault = result.unwrap_err();
            let debit = work - charged(&receipt).work;
            let at = if fault.place == ACCOUNT { ACCOUNT } else { AT };
            assert_eq!(fault, short(&receipt, work - 1, debit, at));
        });
        row("P9 LastByte", &|| {
            let Reply { result, receipt } = again(storage - 1, WORK);
            let fault = result.unwrap_err();
            assert_eq!(fault, bill(&receipt, storage - 1, requested(&fault)));
        });
    }
    runs.finish();
}

/// Claim: Both masses separate the two recipients before division (´verif:pnwidth:joined´), (´verif:pninside:shares´).
/// Evidence: Each result is handed on, and rounded digits come back unchanged when they are enclosed again. A tilted home
/// passes the quotient but misses the first bounds. A sender lookup misses the second.
/// ´claim:pnwidth:spread-joined´
/// ´test:unit:spread-joined´
#[test]
fn spread_joined() {
    let input = cells("AA, BB, AB 1 1");
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for (name, coordinate, bounds) in [
            ("J1 SameCoordinate", "1", [("40/29", "25/18"), ("29/18", "47/29")]),
            ("J2 DifferentCoordinates", "1/10", [("40/27", "3/2"), ("3/2", "41/27")]),
        ] {
            runs.row(&format!("{name} {half:?}"), || {
                let Scores(bases) = run(half, 32, Bases(2, &input)) else {
                    panic!("no bases")
                };
                let Scores(tilted) = run(half, 32, Tilt(&bases, "3/37", &["1", coordinate])) else {
                    panic!("no scores")
                };
                let Images(list) = run(half, 32, Pass("1", &[["2", "2", "1"], ["1"; 3]], &tilted)) else {
                    panic!("no images")
                };
                assert_eq!(list.len(), 2);
                for ([amount, count, image], (left, right)) in list.iter().zip(bounds) {
                    for Pair { lower, upper } in [amount, count] {
                        ascending(&[left, &lower.0, &upper.0, right]);
                        assert!(lower.0 != left && upper.0 != right, "{lower:?} {upper:?}");
                    }
                    ascending(&[&image.lower.0, "1", &image.upper.0]);
                }
            });
        }
    }
    runs.finish();
}
