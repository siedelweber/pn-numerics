//! The search for an allowed price by halving (´alg:pnwidth:halve´) and the choice around it (´alg:pnwidth:select´), each
//! side alone against one table. The other contacts and a missing gain have their rows in choice.rs, because either side
//! compares a gain in one place for the branch and for a split (´alg:pnwidth:cut´).
use super::super::account::Receipt;
use super::super::arithmetic::questions::gain::{ROOM, gain};
use super::super::grid::{Branch, Cuts, Direction, Halving, Inverse, Search, Selection, Winner};
use super::super::leaves::place;
use super::*;
use Conclusion::NotEstablished;
use Direction::{Down, Up};
use End::{Empty, Found, Open, TooLarge};
use Metric::{Price, Wall};
use Operation::{Check, Evaluate};
use Relation::{GreaterEqual as Ge, LessEqual as Le};
use Search::{Chosen, Ended};
use Verdict::{Fail, Indecisive, Pass};
use assessment::{q, test};
use base::halved;
use check::probe::Decision;
use fence::{EXPRESSION, bill, charged, dated, exhausted, loan_spent, precisions, requested, too_large};
use inputs::{name, s, t};

const WALL: Place = place(Projection::Causes, "present.wall");
const GRID: Place = place(Projection::Causes, "controller.next_representation");
const F: &str = "3/37";
/// T of (´ex:pncase:inverse´).
const TARGET: &str = "40/27";
/// The walls halfway between the prices 315, 316 and 317 of its grid.
const A: &str = "631/7400";
const B: &str = "633/7400";
/// 21/20 of F, where the hard rows split last.
const X: &str = "63/740";

/// The gain at a wall between adjacent multiples of 1/2ᵇ (´calc:pnwidth:probes´). Each row has the lower one for b=48, 80
/// and 144.
#[rustfmt::skip]
fn range(wall: &str, b: u32) -> Pair {
    let [early, later, last] = match wall {
        A => ["417726580183857", "1794122000559591323319369", "33095709381334566091542023570797351590354600"],
        B => ["416401179746139", "1788429449025487689852121", "32990700340058553674372116868986349177794157"],
        X => ["418392394530265", "1796981651402619868374809", "33148460628576081428290127402510631595710322"],
        "6337/74000" => ["415939240070151", "1786445433224394055212522", "32954101708337583561048218229168957677030961"],
        "647/7400" => ["407349805613955", "1749554093143895482844204", "32273576599336442868357470057480420417348442"],
        "861/10000" => ["413683692590055", "1776757930562807691227768", "32775398826025919793266306184072354404810488"],
        "183/2000" => ["389140056250865", "1671343815161068450178227", "30830851617453551678611654028060876207686747"],
        "189/2000" => ["376700168032182", "1617914902095926930425028", "29845262132004409514591624126147129171316671"],
        "47/500" => ["378719151554451", "1626586370295237836836829", "30005222486620408814401682049461563242379680"],
        _ => panic!("no gain at {wall}"),
    };
    let low = match b { 48 => early, 80 => later, _ => last };
    Pair { lower: fraction(&halved(low, b)), upper: fraction(&halved(&shift(low, 1), b)) }
}

/// The ideal move and T, or for a proved branch its ideal wall.
type Aim<'a> = (Direction, &'a str);

/// An ascent asks for ≤ and a descent for ≥ (´tab:pnwidth:halve´).
pub(super) fn proof((direction, target): Aim<'_>, wall: &str, b: u32, verdict: Verdict) -> Comparison {
    Comparison::Gain(Box::new(GainComparison {
        wall: q(wall),
        left: dated(range(wall, b)),
        relation: if direction == Up { Le } else { Ge },
        right: q(target),
        verdict,
    }))
}

/// A cut that Check keeps: the wall, the first b that can decide there and the verdict.
type Cut = (&'static str, u32, Verdict);
const NONE: [Option<Cut>; 2] = [None, None];

enum End<T> {
    /// The answer, and in Check the last cut at the lower and at the upper end.
    Found(T, [Option<Cut>; 2]),
    /// The gain at this wall leaves T open at the last b.
    Open(&'static str),
    /// These two indices fail l ≤ h.
    Empty(&'static str, &'static str),
    TooLarge(Place),
}

type Answer<T> = Result<Search<(T, Cuts)>, Conclusion>;

impl<T: Clone> End<T> {
    /// `arrives` gives the first b, from the one asked on, at which the gain at a wall is sufficient.
    fn answer(&self, r: &Receipt, aim: Aim<'_>, arrives: &dyn Fn(&str, u32) -> Option<u32>) -> Answer<T> {
        let shown = |(wall, b, verdict): Cut| -> Result<Comparison, Conclusion> {
            let Some(b) = arrives(wall, b) else {
                return Err(NotEstablished {
                    fault: exhausted(r, EXPRESSION),
                });
            };
            Ok(proof(aim, wall, b, verdict))
        };
        match self {
            Found(answer, cuts) => {
                let [lower, upper] = cuts.clone().map(|cut| cut.map(shown).transpose());
                let mut cuts = Cuts {
                    lower: lower?,
                    upper: upper?,
                };
                if r.operation == Evaluate {
                    cuts = Cuts::default();
                }
                Ok(Chosen((answer.clone(), cuts)))
            }
            &Open(wall) => shown((wall, precisions(r.operation)[2], Indecisive)).map(Ended),
            &Empty(low, high) => Ok(Ended(test(None, ratio(low, &s()), Le, ratio(high, &s()), false))),
            &TooLarge(place) => Err(NotEstablished {
                fault: too_large(r, place),
            }),
        }
    }
}

/// Asks one question with this much storage and work left.
type Run<'a, T> = &'a dyn Fn(u64, u64) -> Decision<Search<(T, Cuts)>>;

/// Evaluate returns no cuts.
pub(super) fn bare<T>(answer: Result<Search<T>, Fault>) -> Result<Search<(T, Cuts)>, Fault> {
    answer.map(|search| match search {
        Chosen(answer) => Chosen((answer, Cuts::default())),
        Ended(test) => Ended(test),
    })
}

/// The whole answer at ample limits. It may show a finer range or run out of precisions only where the gain alone is
/// insufficient too.
fn verify<T: Clone + std::fmt::Debug + Eq>(run: Run<'_, T>, aim: Aim<'_>, end: &End<T>) -> Usage {
    let Reply { result, receipt } = run(ROOM, ROOM);
    if result != (vec![], end.answer(&receipt, aim, &|_, b| Some(b))) {
        let side = receipt.operation;
        let alone = |wall: &str, from: u32| {
            let sufficient = |b: &u32| *b >= from && gain(side, wall, b + 16).0.unwrap().is_some();
            precisions(side).into_iter().find(sufficient)
        };
        assert_eq!(result, (vec![], end.answer(&receipt, aim, &alone)));
    }
    charged(&receipt)
}

/// A quarter of the work is missing. The last gain has almost half or more, so its loan runs out
/// (´verif:pnwidth:cut-limits´).
fn interrupted<T: std::fmt::Debug + Eq>(run: Run<'_, T>, paid: Usage) {
    let left = paid.work - paid.work / 4;
    let Reply { result, receipt } = run(ROOM, left);
    let want = loan_spent(&receipt, left, &result.1);
    assert_eq!(result, (vec![], Err(NotEstablished { fault: want })));
}

/// Exactly the storage of what is built last is missing. Everything before it is then paid, and its first payment is
/// refused with nothing left over. A part that nobody pays for leaves too little for what comes before.
fn refused<T: std::fmt::Debug + Eq>(run: Run<'_, T>, paid: Usage, last: usize) {
    let left = paid.storage - last as u64;
    let Reply { result, receipt } = run(left, ROOM);
    let Err(NotEstablished { fault }) = &result.1 else {
        panic!("{result:?}")
    };
    let want = bill(&receipt, left, requested(fault));
    assert_eq!(result, (vec![], Err(NotEstablished { fault: want })));
    assert_eq!(charged(&receipt).storage, left);
}

/// The row of a gain comparison, its payload, two texts and six keys of one byte. Both ends of the range are paid when they
/// are rounded (´conv:pnwidth:cuts´).
fn comparison(wall: &str, target: &str) -> usize {
    size_of::<Comparison>() + size_of::<GainComparison>() + wall.len() + target.len() + 6
}

fn index(text: &str, cuts: [Option<Cut>; 2]) -> End<Fraction> {
    Found(fraction(text), cuts)
}

/// Claim: Each side finds the nearest price of an interval, asks one fresh question at each split and pays for every
/// comparison that it hands out (´tab:pnwidth:halve´), (´conv:pnwidth:cuts´).
/// Evidence: Ends, verdicts and ranges are fixed by hand. T stands in the middle of a range at 80 and at 144 bits, where a
/// decision before it settles nothing, and at an end of one, where equality counts for the old wall
/// (´verif:pnwidth:cut-contact´). The work of one gain alone shows whether a second one was asked. With a single index or
/// an excessive difference the storage has no room for a question (´alg:pnwidth:term´), (´verif:pnwidth:cut-limits´). Then
/// the last gain runs out of work, and storage falls short by one comparison.
/// ´claim:pnwidth:halving-rows´
/// ´test:unit:halving-rows´
#[test]
#[rustfmt::skip]
fn halving_rows() {
    let mut runs = Runs::default();
    // The middle of the range at X for 80 and for 144 bits, and the upper end of the first one above it for 48.
    let later = halved("3593963302805239736749619", 81);
    let never = halved("66296921257152162856580254805021263191420645", 145);
    let edge = halved("415939240070152", 48);
    let most = &BOUNDARY[2];
    let (negative, tiny) = (format!("-{most}"), format!("1/{most}"));
    let fine = ["1", "0", "1/3700"];
    let four = ["1", "12563/148000", "1/2000"];
    for side in [Evaluate, Check] {
        let [first, _, last] = precisions(side);
        let contact = range(X, last).lower.0;
        let (alone, spent) = gain(side, A, first + 16);
        let one = spent.child_work;
        let decided = if side == Check { index("0", [None, Some((X, 144, Fail))]) } else { Open(X) };
        // Name, direction and T, then u′, origin and quantum of the price, both indices and the end.
        let rows = [
            ("LastIndexWins", Up, TARGET, fine, ["313", "316"], index("316", [Some((A, 48, Fail)), None])),
            ("FromAbove", Down, TARGET, fine, ["315", "316"], index("316", [Some((A, 48, Pass)), None])),
            ("OnePrice", Up, TARGET, fine, ["316", "316"], index("316", NONE)),
            ("DecidedLater", Down, &later, four, ["0", "3"], decided),
            ("OpenInBoth", Down, &never, four, ["0", "3"], Open(X)),
            ("ContactPassesDown", Down, &contact, four, ["0", "3"],
                index("1", [Some((X, last, Pass)), Some(("6337/74000", 48, Fail))])),
            ("StartsAnew", Down, &edge, four, ["0", "3"], index("1", [Some((X, 48, Pass)), Some(("6337/74000", 80, Fail))])),
            ("DifferenceTooLarge", Up, TARGET, ["1000", "85", &tiny], [&negative, most], TooLarge(WALL)),
        ];
        for (id, direction, target, [unit, origin, quantum], [low, high], end) in rows {
            // Evaluate shows neither the range nor the cut that would tell.
            if (side, id) == (Evaluate, "StartsAnew") {
                continue;
            }
            runs.row(&format!("{side:?} {id}"), || {
                let question = Halving {
                    origin: &fraction(origin), quantum: &fraction(quantum), numeraire: &fraction(unit), boundary: &t(),
                    inverse: Inverse { direction, target: &fraction(target) },
                    indices: &Pair { lower: fraction(low), upper: fraction(high) },
                };
                let run = |storage, work| choice::ask(side, (storage, work),
                    |a| bare(evaluate::halve(a, &question)), |a| check::probe::halve(a, &question));
                let paid = verify(&run, (direction, target), &end);
                match id {
                    "FromAbove" => {
                        // Without this gain the run rightly asks again.
                        if alone != Ok(None) {
                            assert!((one..one + one / 2).contains(&paid.work), "{} for one gain of {one}", paid.work);
                        }
                        if side == Check {
                            refused(&run, paid, comparison(A, target));
                        }
                    }
                    "OpenInBoth" => {
                        interrupted(&run, paid);
                        refused(&run, paid, comparison(X, target));
                    }
                    // A gain pays for its question before it is asked. Here the operands are all that is paid. Work would show
                    // nothing, because exact calls on 4,096 bits cost more than a gain.
                    "OnePrice" | "DifferenceTooLarge" => {
                        let operands: usize = [unit, origin, quantum, low, high, target].map(str::len).iter().sum();
                        let bound = (operands + size_of::<Question>()) as u64;
                        assert!(paid.storage < bound, "{} bytes, {operands} of them for the operands", paid.storage);
                    }
                    _ => {}
                }
            });
        }
    }
    runs.finish();
}

fn pair([index, price, wall]: [&str; 3], cuts: [Option<Cut>; 2]) -> End<Winner> {
    let [index, price, wall] = [index, price, wall].map(fraction);
    Found(Winner { index, price, wall }, cuts)
}

/// 9/50 + 1/2²⁰⁴⁸ and 1/10000 + 1/3¹²⁸⁹ in lowest terms.
fn large_pair() -> [String; 2] {
    let three = (0..1289).fold(String::from("1"), |n, _| {
        let sum = door::plus(&format!("0{}", base::doubled(&n, 1)), &n);
        sum.trim_start_matches('0').to_owned()
    });
    let origin = format!("{}/{}", door::plus(&base::multiple(9, 2047), "25"), base::multiple(25, 2048));
    let quantum = format!("{}/{three}0000", door::plus(&three, "10000"));
    [origin, quantum]
}

/// Claim: Each side chooses the allowed price nearest the ideal between the old wall and the end of its step, or ends with
/// the one comparison that prevents it (´alg:pnwidth:select´).
/// Evidence: Index, pair and cuts are fixed by hand in both metrics (´verif:pnwidth:grid´), (´verif:pnwidth:inverse´).
/// Nearer prices lie beyond either cap and below the floor. A row without a cut spends less than a tenth of one gain, since
/// its exact calls have short numbers. In Evaluate only the contact shows that a descent asks for ≥
/// (´verif:pnwidth:descending´). Then the last gain runs out of work, and storage falls short by the text of the wall.
/// ´claim:pnwidth:selection-rows´
/// ´test:unit:selection-rows´
#[test]
#[rustfmt::skip]
fn selection_rows() {
    let mut runs = Runs::default();
    let [long, step] = large_pair();
    // The middle of the range at 861/10000 for 144 bits.
    let never = halved("65550797652051839586532612368144708809620977", 145);
    let contact = range("47/500", 80).lower.0;
    let around = || [Some((A, 48, Fail)), Some((B, 48, Pass))];
    for side in [Evaluate, Check] {
        let one = gain(side, A, precisions(side)[0] + 16).1.child_work;
        // Name, branch, old wall, ideal wall or T, next numeraire, metric, origin, quantum and end.
        let rows = [
            ("UpCapInPrice", "cap", "41/500", "451/5000", "2", Price, "0", "1/500", pair(["90", "9/50", "9/100"], NONE)),
            ("UpCapInWall", "cap", "41/500", "451/5000", "2", Wall, "0", "1/250", pair(["22", "22/125", "11/125"], NONE)),
            ("UpCapBelowOrigin", "cap", "41/500", "451/5000", "2", Wall, "101/1000", "1/250",
                pair(["-3", "89/500", "89/1000"], NONE)),
            ("UpCapByHundredth", "cap", "1/5", "21/100", "1/2", Price, "3/25", "1/200", pair(["-3", "21/200", "21/100"], NONE)),
            ("DownCapOnePrice", "cap", "1/10", "9/100", "2", Price, "0", "19/1000", pair(["10", "19/100", "19/200"], NONE)),
            ("DownCapByTenth", "cap", "19/200", "171/2000", "2", Price, "0", "1/2000",
                pair(["342", "171/1000", "171/2000"], NONE)),
            ("FloorInPrice", "floor", "87/1000", F, "2", Price, "0", "1/500", pair(["82", "41/250", "41/500"], NONE)),
            ("FloorEmpty", "floor", "87/1000", F, "2", Price, "0", "1/40", Empty("7", "6")),
            ("HoldOnGrid", "hold", "41/500", "41/500", "2", Price, "0", "1/500", pair(["82", "41/250", "41/500"], NONE)),
            ("HoldOffGrid", "hold", "41/500", "41/500", "21/10", Price, "0", "1/500", Empty("87", "86")),
            ("InverseUp", "up", F, TARGET, "1", Price, "0", "1/3700", pair(["316", "79/925", "79/925"], around())),
            ("InverseUpMoved", "up", F, TARGET, "1", Price, "4/37", "1/3700", pair(["-84", "79/925", "79/925"], around())),
            ("InverseUpInWall", "up", F, TARGET, "1/2", Wall, "671/7400", "2/925",
                pair(["-2", "639/14800", "639/7400"], [Some((A, 48, Fail)), Some(("647/7400", 48, Pass))])),
            ("InverseDown", "down", "1/10", "27/20", "1", Price, "0", "3/1000",
                pair(["31", "93/1000", "93/1000"], [Some(("183/2000", 48, Pass)), Some(("189/2000", 48, Fail))])),
            ("InverseDownContact", "down", "1/10", &contact, "1", Price, "183/2000", "1/200",
                pair(["1", "193/2000", "193/2000"], [Some(("47/500", 80, Pass)), None])),
            ("InverseOpen", "up", F, &never, "1", Price, "209/2500", "1/200", Open("861/10000")),
            ("InverseEmpty", "up", "41/500", "29/20", "1", Price, "0", "163/10000", Empty("6", "5")),
            ("NearerAboveCap", "up", F, TARGET, "1", Price, F, "41/5000", pair(["0", F, F], NONE)),
            ("NearerBelowCap", "down", "3/20", "8/9", "1", Price, "3/20", "21/2000", pair(["0", "3/20", "3/20"], NONE)),
            ("NearerBelowFloor", "down", "87/1000", "31/20", "1", Price, "101/1250", "1/250",
                pair(["1", "53/625", "53/625"], NONE)),
            ("OriginTooLarge", "cap", "41/500", "451/5000", "2", Wall, &BOUNDARY[0], "1/250", TooLarge(GRID)),
            ("PairTooLarge", "cap", "41/500", "451/5000", "2", Price, &long, &step, TooLarge(GRID)),
        ];
        for (id, tag, wall, number, unit, metric, origin, quantum, end) in rows {
            // In Check the cuts of InverseDown tell already.
            if (side, id) == (Check, "InverseDownContact") {
                continue;
            }
            runs.row(&format!("{side:?} {id}"), || {
                let direction = if tag == "down" { Down } else { Up };
                let target = &fraction(number);
                let branch = match tag {
                    "up" | "down" => Branch::Inverse(Inverse { direction, target }),
                    _ => Branch::Rational { ideal: target },
                };
                let question = Selection {
                    metric: &metric, origin: &fraction(origin), quantum: &fraction(quantum), wall: &q(wall), branch,
                    numeraire: &base::value(Quantity::AmountPerAct(name("U")), unit, &s(), &s()),
                };
                let causes = crate::epoch::fixtures::empty_causes();
                let caps = evaluate::request::bounds(&mut super::fence::opened(Evaluate, ROOM, ROOM), &causes).unwrap();
                let run = |storage, work| choice::ask(side, (storage, work),
                    |a| bare(evaluate::select(a, &question, &caps)), |a| check::probe::select(a, &question, &causes));
                let paid = verify(&run, (direction, number), &end);
                // A gain at another wall can be cheaper than this one (´calc:pnwidth:cuts´), so a tenth is the limit.
                if matches!(end, Empty(..) | Found(_, [None, None])) {
                    assert!(paid.work < one / 10, "{} without a gain, one costs {one}", paid.work);
                }
                if id == "InverseDown" {
                    interrupted(&run, paid);
                    refused(&run, paid, "93/1000".len());
                }
            });
        }
    }
    runs.finish();
}
