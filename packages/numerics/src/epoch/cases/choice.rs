//! The choice of the next wall alone, against answers fixed by hand (´tab:pnwidth:probe´).
use super::super::account::Account;
use super::super::arithmetic::questions::gain::{ROOM, gain};
use super::super::arithmetic::{producer, verifier};
use super::super::grid::Direction::{self, Down, Up};
use super::super::leaves::place;
use super::*;
use Conclusion::NotEstablished;
use End::{Cap, Floor, Hold, Open, Target};
use Operation::{Check, Evaluate};
use Relation::{GreaterEqual as Ge, LessEqual as Le};
use Step::{AtLeast, AtMost, Edge};
use Verdict::{Fail, Indecisive, Pass};
use assessment::{q, test};
use base::{halved, power};
use check::probe::Decision;
use fence::{
    EXPRESSION, SCRATCH, alone, bill, charged, dated, exhausted, grid, loan_spent, opened, phase, precisions, too_large,
};

const WALL: Place = place(Projection::Causes, "present.wall");
const F: &str = "3/37";
/// 21/20 of F.
const H: &str = "63/740";

/// Asks one side on an open account with this much left. Evaluate shows no comparisons, and its stop stays as it was
/// raised. The fence has reserved the scratch before (´alg:pnwidth:reserve´).
pub(super) fn ask<T>(
    half: Operation,
    (storage, work): (u64, u64),
    produce: impl FnOnce(&mut Account) -> Result<T, Fault>,
    examine: impl FnOnce(Account) -> Decision<T>,
) -> Decision<T> {
    let mut a = opened(half, storage, work);
    let reply = match half {
        Evaluate => {
            let result = produce(&mut a);
            let origin = result.as_ref().err().map(|fault| fault.origin);
            a.finish((vec![], result.map_err(|fault| NotEstablished { fault })), origin)
        }
        Check => examine(a),
    };
    assert_eq!(reply.receipt.phase, phase(half));
    assert!(charged(&reply.receipt).storage < SCRATCH, "the scratch is reserved again");
    reply
}

fn choose(half: Operation, width: &str, wall: &str, left: (u64, u64)) -> Decision<Choice> {
    let mut c = base();
    c.standing_rules.depth.number = fraction("1");
    configured(half, width, wall, left, &c, false)
}

pub(super) fn configured(
    half: Operation,
    width: &str,
    wall: &str,
    left: (u64, u64),
    causes: &Causes,
    passed: bool,
) -> Decision<Choice> {
    let (width, wall) = (fraction(width), q(wall));
    let produce = |a: &mut Account| evaluate::choose(a, &width, &wall, causes, passed);
    ask(half, left, produce, |a| check::probe::choose(a, &width, &wall, causes))
}

/// Each side reads T, and Check both ends too, on another account.
fn compare(half: Operation, pair: Option<&Pair>, relation: &Relation, target: &str, b: u32) -> Decision<Option<Verdict>> {
    let target = fraction(target);
    let produce = |a: &mut Account| {
        let target = producer::read(WALL, &target, &mut opened(half, ROOM, ROOM)).unwrap();
        evaluate::price::compare(a, pair, relation, &target, b)
    };
    let examine = |a: Account| {
        let read = |number: &Fraction| verifier::read(WALL, number, &mut opened(half, ROOM, ROOM)).unwrap();
        let ends = pair.map(|pair| (read(&pair.lower), read(&pair.upper)));
        let ends = ends.as_ref().map(|(low, high)| (low, high));
        check::probe::compare(a, ends, relation, &read(&target), b)
    };
    ask(half, (ROOM, ROOM), produce, examine)
}

/// One comparison without its T and verdict. The gain lies in [m, m+1]/2⁴⁸ unless the row gives a finer range.
enum Step {
    /// The gain at this wall ≤ T, with m.
    AtMost(&'static str, u128),
    /// The gain at this wall ≥ T, with m.
    AtLeast(&'static str, u128),
    /// The first number ≤ the second.
    Edge(&'static str, &'static str),
}

/// What Check compares at this wall, in order. A row goes as far as it has verdicts.
#[rustfmt::skip]
fn steps(wall: &str, first: &Verdict) -> &'static [Step] {
    match (wall, first) {
        ("1/5", _) => &[AtMost("21/100", 164_992_533_714_777), Edge("1/100", "1/100")],
        ("41/500", _) => &[
            AtMost("861/10000", 413_683_692_590_055), Edge("41/5000", "41/10000"), AtLeast("451/5000", 394_783_843_989_988),
        ],
        (F, Pass) => &[AtMost(H, 418_392_394_530_265), Edge("57/740", F)],
        (F, _) => &[AtMost(H, 418_392_394_530_265), Edge("3/370", "3/740"), AtLeast("33/370", 399_284_218_375_577)],
        ("60/703", _) => &[AtMost("63/703", 397_372_048_499_853), Edge(F, F)],
        ("1/10", _) => &[
            AtMost("21/200", 338_678_443_070_610), Edge("19/200", F), AtLeast("19/200", 374_702_119_064_883),
            Edge("1/100", "1/200"), Edge("9/100", F), AtMost("9/100", 395_666_383_012_360),
        ],
        ("1/2", _) => &[
            AtMost("21/40", 56_684_481_866_136), Edge("19/40", F), AtLeast("19/40", 64_367_411_870_319),
            Edge("1/100", "1/40"),
        ],
        ("87/1000", _) => &[
            AtMost("1827/20000", 389_783_181_556_825), Edge("1653/20000", F), AtLeast("1653/20000", 431_019_776_824_252),
            Edge("87/10000", "87/20000"), Edge("783/10000", F), AtMost(F, 439_385_151_548_358),
        ],
        ("10/111", _) => &[
            AtMost("7/74", 376_320_563_179_697), Edge("19/222", F), AtLeast("19/222", 416_181_082_802_108),
            Edge("1/111", "1/222"), Edge(F, F), AtMost(F, 439_385_151_548_358),
        ],
        _ => panic!("no comparisons at {wall}"),
    }
}

enum End {
    Hold,
    /// With the ideal wall.
    Cap(&'static str),
    Floor,
    /// A proved inverse on this side of the old wall.
    Target(Direction),
    /// With the wall at which the last gain stays undecided.
    Open(&'static str),
}

struct Row {
    name: &'static str,
    wall: &'static str,
    /// W and T.
    numbers: [String; 2],
    verdicts: &'static [Verdict],
    end: End,
    /// The range of the comparison with this number, counted from one.
    finer: Option<(usize, Pair)>,
}

fn short(width: &str, target: &str) -> [String; 2] {
    [width.into(), target.into()]
}

/// W=2ᵇ⁺²/m and T=n/2ᵇ⁺¹, the middle of a range at b.
fn long(b: u32, m: &str, n: &str) -> [String; 2] {
    [format!("{}/{m}", power(b + 2)), halved(n, b + 1)]
}

/// [low, high]/2¹⁴⁴.
fn fine(low: &str, high: &str) -> Pair {
    Pair {
        lower: fraction(&halved(low, 144)),
        upper: fraction(&halved(high, 144)),
    }
}

/// The rows for both sides, whose last overlaps differ, and then those for Check alone.
#[rustfmt::skip]
fn rows(half: Operation) -> Vec<Row> {
    let row = |name, wall, numbers, verdicts: &'static [Verdict], end, finer| Row { name, wall, numbers, verdicts, end, finer };
    let middle = || grid(80, 1_796_981_651_402_619_868_374_809, 1_796_981_651_402_619_868_374_810);
    let mut rows = vec![
        row("UpByHundredth", "1/5", short("7/10", "4/7"), &[Fail, Pass], Cap("21/100"), None),
        row("UpByTenth", "41/500", short("1/2", "4/5"), &[Fail, Fail, Pass], Cap("451/5000"), None),
        row("InverseAbove", F, long(48, "4183923945302655", "836784789060531"), &[Fail, Fail, Fail], Target(Up), Some((1, middle()))),
        row("HoldsInside", "1/10", short("8/25", "5/4"), &[Pass, Fail, Pass], Hold, None),
    ];
    let at_step = long(144, "316345549428412563704378015838548456590782205", "63269109885682512740875603167709691318156441");
    let at_80 = long(80, "17969816514026198683748095", "3593963302805239736749619");
    let at_144 = long(144, "331484606285760814282901274025106315957103225", "66296921257152162856580254805021263191420645");
    if half == Evaluate {
        let step = grid(80, 1_714_912_659_732_027_135_031_965, 1_714_912_659_732_027_135_031_966);
        rows.extend([
            row("OpenAtStep", F, at_step, &[Fail, Fail, Indecisive], Open("33/370"), Some((3, step))),
            row("OverlapAt80", F, at_80, &[Indecisive], Open(H), Some((1, middle()))),
            row("OverlapAt144", F, at_144, &[Indecisive], Open(H), Some((1, middle()))),
        ]);
        return rows;
    }
    let step = fine("31634554942841256370437801583854845659078220", "31634554942841256370437801583854845659078221");
    let last = || fine("33148460628576081428290127402510631595710322", "33148460628576081428290127402510631595710323");
    let at_edge = long(144, "296869603837117830896941335406559998797196925", "59373920767423566179388267081311999759439385");
    let at_cap = long(144, "313479204947344578907206982570804188394009925", "62695840989468915781441396514160837678801985");
    let at_floor = || long(144, "348116781932280249171445413693749121422922775", "69623356386456049834289082738749824284584555");
    let edge = fine("29686960383711783089694133540655999879719692", "29686960383711783089694133540655999879719693");
    let cap = fine("31347920494734457890720698257080418839400992", "31347920494734457890720698257080418839400993");
    let floor = fine("34811678193228024917144541369374912142292277", "34811678193228024917144541369374912142292278");
    rows.extend([
        row("OpenAtStep", F, at_step, &[Fail, Fail, Indecisive], Open("33/370"), Some((3, step))),
        row("OverlapAt80", F, at_80, &[Pass, Pass], Hold, Some((1, last()))),
        row("OverlapAt144", F, at_144, &[Indecisive], Open(H), Some((1, last()))),
        row("EdgeMeetsFloor", "60/703", short("1/10", "4"), &[Pass, Pass], Hold, None),
        row("OpenAtLowerEdge", "1/10", at_edge, &[Pass, Fail, Indecisive], Open("19/200"), Some((3, edge))),
        row("DownByHundredth", "1/2", short("1/10", "4"), &[Pass, Fail, Fail, Pass], Cap("49/100"), None),
        row("DownByGain", "1/10", at_floor(), &[Pass, Fail, Fail, Fail, Fail, Pass], Cap("9/100"), None),
        row("InverseBelow", "1/10", short("8/27", "27/20"), &[Pass, Fail, Fail, Fail, Fail, Fail], Target(Down), None),
        row("OpenBelow", "1/10", at_cap, &[Pass, Fail, Fail, Fail, Fail, Indecisive], Open("9/100"), Some((6, cap))),
        row("DownPastFloor", "87/1000", short("1/10", "4"), &[Pass, Fail, Fail, Fail, Pass, Pass], Floor, None),
        row("DownToFloor", "10/111", short("1/10", "4"), &[Pass, Fail, Fail, Fail, Pass, Pass], Floor, None),
        row("InverseOverFloor", "87/1000", short("8/31", "31/20"), &[Pass, Fail, Fail, Fail, Pass, Fail], Target(Down), None),
        row("OpenAtFloor", "87/1000", at_floor(), &[Pass, Fail, Fail, Fail, Pass, Indecisive], Open(F), Some((6, floor))),
    ]);
    rows
}

impl Row {
    /// All comparisons in full, as Check shows them. In Evaluate only the last one counts, where it is undecided.
    fn tests(&self) -> Vec<Comparison> {
        let asked = |number: usize, wall: &str, relation: Relation, m: u128, verdict: &Verdict| {
            let finer = self.finer.as_ref().filter(|(at, _)| *at == number);
            let pair = finer.map_or_else(|| grid(48, m, m + 1), |(_, pair)| pair.clone());
            Comparison::Gain(Box::new(GainComparison {
                wall: q(wall),
                left: dated(pair),
                relation,
                right: q(&self.numbers[1]),
                verdict: verdict.clone(),
            }))
        };
        let steps = steps(self.wall, &self.verdicts[0]).iter().zip(self.verdicts);
        (1..)
            .zip(steps)
            .map(|(number, (step, verdict))| match *step {
                AtMost(wall, m) => asked(number, wall, Le, m, verdict),
                AtLeast(wall, m) => asked(number, wall, Ge, m, verdict),
                Edge(left, right) => test(None, q(left), Le, q(right), *verdict == Pass),
            })
            .collect()
    }

    fn run(&self, half: Operation, storage: u64, work: u64) -> Decision<Choice> {
        choose(half, &self.numbers[0], self.wall, (storage, work))
    }

    /// The whole answer with ample limits, and what it spent.
    fn verify(&self, half: Operation) -> Usage {
        let Reply { result, receipt } = self.run(half, ROOM, ROOM);
        let mut tests = self.tests();
        let chosen = |branch, ideal| {
            Ok(Choice::Chosen {
                branch: key(Key::DECLARATION, branch),
                ideal: fraction(ideal),
            })
        };
        let want = match self.end {
            Hold => chosen("hold", self.wall),
            Cap(ideal) => chosen("cap", ideal),
            Floor => chosen("floor", F),
            Target(direction) => Ok(Choice::Inverse {
                branch: key(Key::DECLARATION, "inverse"),
                direction,
                target: fraction(&self.numbers[1]),
            }),
            // The guide does not promise that the last gain arrives. Without it there is no comparison either.
            Open(wall) if gain(half, wall, precisions(half)[2] + 16).0 == Ok(None) => {
                tests.pop();
                Err(exhausted(&receipt, EXPRESSION))
            }
            Open(_) => Ok(Choice::Undecided(tests[tests.len() - 1].clone())),
        };
        assert_eq!(result, (shown(half, &tests), want.map_err(|fault| NotEstablished { fault })));
        charged(&receipt)
    }
}

/// Only Check shows its comparisons.
fn shown(half: Operation, tests: &[Comparison]) -> Vec<Comparison> {
    if half == Check { tests.to_vec() } else { vec![] }
}

/// Each pair alone, in both relations and at each b. Without a pair or a verdict the next b is due.
fn comparisons(runs: &mut Runs, half: Operation) {
    let rows = [
        ("MeetsUpperEnd", Some(grid(0, 1, 2)), "2", [Pass, Indecisive]),
        ("MeetsLowerEnd", Some(grid(0, 1, 2)), "1", [Indecisive, Pass]),
        ("Above", Some(grid(0, 1, 2)), "1/2", [Fail, Pass]),
        ("Below", Some(grid(0, 1, 2)), "5/2", [Pass, Fail]),
        // 1 + 1/2⁴⁰ between 1 and 1 + 1/2³².
        (
            "Inside",
            Some(grid(32, 1 << 32, (1 << 32) + 1)),
            "1099511627777/1099511627776",
            [Indecisive, Indecisive],
        ),
        ("Point", Some(grid(0, 1, 1)), "1", [Pass, Pass]),
        ("NoPair", None, "1", [Indecisive, Indecisive]),
    ];
    for (name, pair, target, verdicts) in rows {
        for (relation, verdict) in [Le, Ge].into_iter().zip(verdicts) {
            for b in precisions(half) {
                runs.row(&format!("{half:?} {name} {relation:?} at {b}"), || {
                    let Reply { result, receipt } = compare(half, pair.as_ref(), &relation, target, b);
                    let want = if verdict == Indecisive && b != precisions(half)[2] {
                        Ok(None)
                    } else if pair.is_none() {
                        Err(NotEstablished {
                            fault: exhausted(&receipt, EXPRESSION),
                        })
                    } else {
                        Ok(Some(verdict.clone()))
                    };
                    assert_eq!(result.1, want);
                });
            }
        }
    }
}

fn stops(runs: &mut Runs, half: Operation) {
    runs.row(&format!("{half:?} TargetTooLarge"), || {
        let Reply { result, receipt } = choose(half, &power(4095), F, (ROOM, ROOM));
        assert_eq!(
            result,
            (
                vec![],
                Err(NotEstablished {
                    fault: too_large(&receipt, WALL)
                })
            )
        );
    });
    // The wall 1/2⁴⁰ and 21/20 of it. Less work than the three gains cost alone would show that one was left out.
    runs.row(&format!("{half:?} NeverEnough"), || {
        let gains = alone(half, "21/21990232555520", false);
        let Reply { result, receipt } = choose(half, "1/2", "1/1099511627776", (ROOM, ROOM));
        assert_eq!(
            result,
            (
                vec![],
                Err(NotEstablished {
                    fault: exhausted(&receipt, EXPRESSION)
                })
            )
        );
        assert!(receipt.child_work > gains, "{} after {gains}", receipt.child_work);
    });
}

/// With 30,000,000 units less than it needs, every right program stops inside its last gain (´verif:pnwidth:work´).
fn cut_in_last_gain(half: Operation, row: &Row) {
    let left = row.verify(half).work - 30_000_000;
    let Reply { result, receipt } = row.run(half, ROOM, left);
    let want = loan_spent(&receipt, left, &result.1);
    assert_eq!(result, (shown(half, &row.tests()[..2]), Err(NotEstablished { fault: want })));
}

/// One byte is missing for the last payment of the run before. The comparisons paid by then stay as they are.
fn paid_in_order(row: &Row) {
    let tests = row.tests();
    let mut bytes = row.verify(Check).storage;
    let mut kept = vec![tests.len()];
    while kept.last() != Some(&0) {
        let left = bytes - 1;
        let Reply { result, receipt } = row.run(Check, left, ROOM);
        let paid = charged(&receipt).storage;
        let count = result.0.len();
        let want = bill(&receipt, left, bytes - paid);
        assert_eq!(result, (tests[..count].to_vec(), Err(NotEstablished { fault: want })));
        kept.push(count);
        bytes = paid;
    }
    kept.dedup();
    assert_eq!(kept, [2, 1, 0]);
}

/// Claim: Each side alone gives the next wall that (´tab:pnwidth:probe´) asks for, and an overlap is no stop
/// (´tab:pnwidth:delivery´).
/// Evidence: W, T, ranges, verdicts and ends are fixed by hand, and the gains are real ones. Check shows every
/// comparison it asked. Evaluate shows none that is decided, so there the work tells whether a gain was needless or a
/// precision was left out. The comparison of a rounded pair also runs alone, which reaches both contacts and a missing
/// pair (´verif:pnwidth:overlap´). One byte less at a time shows that Check pays for its comparisons one by one.
/// ´claim:pnwidth:choice-rows´
/// ´test:unit:choice-rows´
#[test]
fn choice_rows() {
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        comparisons(&mut runs, half);
        stops(&mut runs, half);
        for row in rows(half) {
            runs.row(&format!("{half:?} {}", row.name), || {
                let work = row.verify(half).work;
                match (half, row.name) {
                    (Evaluate, "UpByHundredth") => assert!(work < gain(half, "21/100", 64).1.child_work, "{work} for one gain"),
                    (Evaluate, "InverseAbove") => assert!(work >= alone(half, H, true), "{work} for two gains"),
                    _ => {}
                }
            });
            if row.name == "UpByTenth" {
                runs.row(&format!("{half:?} CutInLastGain"), || cut_in_last_gain(half, &row));
            }
            if (half, row.name) == (Check, "UpByHundredth") {
                runs.row("PaidInOrder", || paid_in_order(&row));
            }
        }
    }
    // After a pass Evaluate starts at the lower edge. The step ends on the floor, and that counts as arrival there. The
    // other prices after a pass stand behind a Trial in `write`.
    runs.row("Evaluate DownToFloor", || {
        let mut a = opened(Evaluate, ROOM, ROOM);
        let found = evaluate::price::decide(
            &mut a,
            1,
            &fraction("1/10"),
            &q("10/111"),
            true,
            Down,
            &evaluate::request::bounds(&mut opened(Evaluate, ROOM, ROOM), &base()).unwrap(),
        );
        let (branch, ideal) = (key(Key::DECLARATION, "floor"), fraction(F));
        assert_eq!(found, Ok(Choice::Chosen { branch, ideal }));
    });
    runs.finish();
}
