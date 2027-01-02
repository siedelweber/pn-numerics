//! A list with strengths between one and zero, every row by hand (´sec:pnwidth:prefix´).
use super::super::account::Receipt;
use super::super::arithmetic::producer;
use super::super::arithmetic::questions::gain::ROOM;
use super::*;
use crate::epoch::reason::Reason;
use Ending::{Date, Extra, Finer, High, Long, Low, Missing, Order, Rung, Size, Spelling};
use FindingState::{Contradicted, Defective, Established, Unresolved};
use Operand::{Length, Number, Value as Given};
use Operation::{Check, Evaluate};
use Relation::{GreaterEqual, Less, LessEqual};
use Verdict::{Fail, Indecisive, Pass};
use assessment::{point, q, test};
use fence::{
    ACCOUNT, EXPRESSION, SCRATCH, bill, charged, comparisons, exhausted, finding, grid, opened, requested, short, support,
};
use inputs::{s, t};
use operands::both;
use replay::place;
use trial::interval;

mod epochs;

const GRID: &str = "1 2/3 1/3 0";
const FLOOR: &str = "3/37";
const RUNGS: &str = "standing_rules.rungs";
const FENCE: Place = super::super::leaves::place(Projection::Epoch, "Epoch.fence");
const ROW: &str = "record.attempts";
const STRENGTH: &str = "record.attempts.rung";
const CELL: &str = "record.attempts.support";
const LOWER: &str = "record.attempts.support.lower";
const UPPER: &str = "record.attempts.support.upper";

type Text = &'static str;

/// Rungs, then position, reason and what the refusal shows. A wrong length has no position, and `big` is 2⁴⁰⁹⁶.
type List = (Text, Text, Option<u32>, Text, Text);
#[rustfmt::skip]
const LISTS: &[List] = &[
    ("FullRoom", "1 4096/4097 999/1000 25/33 3/4 23/32 1/18446744073709551615 0", None, "", ""),
    ("Tall", "1 4097/4098 0", Some(1), "setting", "4097/4098"),
    ("Wide", "1 1/18446744073709551616 0", Some(1), "setting", "1/18446744073709551616"),
    ("Odd", "1 25/32 1/18446744073709551616 0", Some(1), "setting", "25/32"),
    ("Tail", "1 1/2 25/64 0", Some(2), "setting", "25/64"),
    ("Priority", "1 1/18446744073709551616 1/18446744073709551616 0", Some(2), "order", "1/18446744073709551616 < 1/18446744073709551616"),
    ("Thirds", GRID, None, "", ""),
    ("TextDeceives", "1 1/2 2/5 0", None, "", ""),
    ("FloatDeceives", "1 1/1152921504606846976 1/1152921504606846977 0", None, "", ""),
    ("Eleven", "1 9/10 4/5 7/10 3/5 1/2 2/5 3/10 1/5 1/10 0", None, "", ""),
    ("NeighboursExchanged", "1 1/1152921504606846977 1/1152921504606846976 0", Some(2), "order",
        "1/1152921504606846976 < 1/1152921504606846977"),
    ("LastGoesUp", "1 4/5 1/2 3/5 0", Some(3), "order", "3/5 < 1/2"),
    ("Repeated", "1 2/3 2/3 0", Some(2), "order", "2/3 < 2/3"),
    ("GoesUp", "1 2/3 3/4 0", Some(2), "order", "3/4 < 2/3"),
    ("BesideOne", "1 1 0", Some(1), "order", "1 < 1"),
    ("BesideOne", "1 3/2 0", Some(1), "order", "3/2 < 1"),
    ("BesideZero", "1 0 0", Some(1), "order", "0 < 0"),
    ("BesideZero", "1 -1/2 0", Some(1), "order", "0 < -1/2"),
    ("HalfAtTheHead", "1/2 2/3 0", Some(1), "order", "2/3 < 1/2"),
    ("FirstFault", "1 0 1/4 0", Some(1), "order", "0 < 0"),
    ("FirstFault", "1 3/2 0 0", Some(1), "order", "3/2 < 1"),
    ("FirstFault", "-1 -1/2 0", Some(1), "order", "0 < -1/2"),
    ("NoStrength", "", None, "setting", "0"),
    ("OneStrength", "1", None, "setting", "1"),
    ("WrongEnds", "2 0", Some(0), "setting", "2"),
    ("WrongEnds", "1 1/3", Some(1), "setting", "1/3"),
    ("WrongEnds", "1 1/2 2/3", Some(2), "setting", "2/3"),
    ("TwoAtTheHead", "2 3/2 0", Some(0), "setting", "2"),
    ("BadText", "1 2/3 sqrt(2) 0", Some(2), "spelling", "sqrt(2)"),
    ("BadText", "1 2/3 2/6 0", Some(2), "spelling", "2/6"),
    ("BadText", "1 2/3 01 0", Some(2), "spelling", "01"),
    ("TextBeforeOrder", "1 0 01 0", Some(2), "spelling", "01"),
    ("TooLong", "1 2/3 1/big 0", Some(2), "size", "1/big"),
    ("TextBeforeSize", "1 2/3 1/big 01 0", Some(3), "spelling", "01"),
    ("SizeBeforeOrder", "1 1 1/big 0", Some(2), "size", "1/big"),
];

/// The same with one more change of the causes.
type Changed = (Text, Text, fn(&mut Causes), Option<u32>, Text, Text);
#[rustfmt::skip]
const CHANGED: &[Changed] = &[
    ("OrderBeforeLength", "1 2/3 2/3 0", |c| c.standing_rules.depth_masses.truncate(3), Some(2), "order", "2/3 < 2/3"),
    ("FixedFirst", "1 25/32 0", |c| c.controller.full_strength.number = fraction("2"), None, "setting", "2"),
    ("LengthsInOrder", "1", |c| c.standing_rules.depth_masses.truncate(3), None, "setting", "1"),
    ("PriceBeforeOrder", "1 2/3 2/3 0", |c| supplied(c).number = fraction("1/10"), None, "price", "1/10 ≤ 3/37"),
    ("TextBeforeLength", "1 2/3 01 0", |c| c.standing_rules.hop_shape.truncate(3), Some(2), "spelling", "01"),
    ("DateInside", GRID, |c| c.standing_rules.rungs[1].vintage = s(), Some(1), "vintage", ""),
    ("DateInside", GRID, |c| c.standing_rules.rungs[2].boundary = s(), Some(2), "use", ""),
];

/// Rungs of the caller and of the copy, the position and both Values there, where one may be missing.
type Copied = (Text, Text, Text, u32, [Text; 2]);
const COPIES: &[Copied] = &[
    ("CopyDiffers", GRID, "1 2/3 1/4 0", 2, ["1/3", "1/4"]),
    ("CopyBeforeText", "1 2/3 01 0", GRID, 2, ["01", "1/3"]),
    ("CopyExchanged", GRID, "1 1/3 2/3 0", 1, ["2/3", "1/3"]),
    ("CopyShorter", GRID, "1 2/3 1/3", 3, ["0", ""]),
    ("CopyLonger", GRID, "1 2/3 1/3 0 0", 4, ["", "0"]),
];

pub(super) fn rungs(list: &str) -> Vec<Value> {
    list.split_whitespace().map(q).collect()
}

/// The epoch of (´ex:pncase:check´) over four hops with these rungs.
fn epoch(list: &str) -> Causes {
    let mut c = inputs::input("R").0;
    opinion_inputs::opinion(&mut c, "c", "A", "PB", "1", "1");
    depth::charter(&mut c.standing_rules);
    c.standing_rules.rungs = rungs(list);
    c
}

/// `1 < 1` as a comparison that does not hold.
fn failed(sides: &str, value: impl Fn(&str) -> Value) -> Comparison {
    let (left, rest) = sides.split_once(' ').unwrap();
    let (sign, right) = rest.split_once(' ').unwrap();
    let relation = match sign {
        "<" => Less,
        "≤" => LessEqual,
        _ => GreaterEqual,
    };
    test(None, value(left), relation, value(right), false)
}

/// Claim: The strengths descend as supplied before any setting counts, and the copy comes first (´alg:pnwidth:rungs´).
/// Evidence: The two neighbours that binary64 cannot tell apart pass in one order and fail in the other (´verif:pnwidth:rungs´).
/// ´claim:pnwidth:prefix-lists´
/// ´test:unit:prefix-lists´
#[test]
fn prefix_lists() {
    let mut runs = Runs::default();
    let big = base::power(4096);
    let mut row = |name: &str, list: &str, change: fn(&mut Causes), at: Option<u32>, reason: &'static str, shown: &str| {
        runs.row(name, || {
            let mut c = epoch(&list.replace("big", &big));
            change(&mut c);
            let price = |n: &str| base::value(Quantity::AmountPerAct(c.frame.unit.clone()), n, &t(), &t());
            let field = match (name, reason) {
                ("FixedFirst", _) => "controller.full_strength",
                (_, "price") => "present.price",
                _ => RUNGS,
            };
            let shown = match reason {
                "order" => Shown::Compared(vec![failed(shown, q)]),
                "price" => Shown::Compared(vec![failed(shown, price)]),
                "vintage" | "use" => both(Operand::Key(t()), Operand::Key(s())),
                "setting" if at.is_none() && field == RUNGS => Shown::One(Length(shown.parse().unwrap())),
                _ => Shown::One(Number(fraction(&shown.replace("big", &big)))),
            };
            let want = (!reason.is_empty()).then(|| (place(field, at), reason, shown));
            depth::settings(&c, |_| (), want);
        });
    };
    for &(name, list, at, reason, shown) in LISTS {
        row(name, list, |_| (), at, reason, shown);
    }
    for &(name, list, change, at, reason, shown) in CHANGED {
        row(name, list, change, at, reason, shown);
    }
    for &(name, list, copy, at, values) in COPIES {
        runs.row(name, || {
            let [expected, actual] = values.map(|n| (!n.is_empty()).then(|| Given(q(n))));
            let shown = Shown::Both { expected, actual };
            let want = (place("record.causes.standing_rules.rungs", Some(at)), "binding", shown);
            depth::settings(&epoch(list), |profile| profile.rungs = rungs(copy), Some(want));
        });
    }
    // The four-rung entry of `StillTooLong` is the whole NoWidth row (´verif:pnwidth:prefix´).
    runs.row("StillTooLong", || epochs::no_width("1 2/3 0"));
    runs.row("StillOutOfOrder", || {
        let c = epoch("1 1 0");
        let equal = Shown::Compared(vec![failed("1 < 1", q)]);
        wire::refused(&c, &record(&c), (place(RUNGS, Some(1)), "order", equal));
    });
    runs.finish();
}

/// W, the rungs and the answer of Evaluate for each strength that it tries. `32 7+1` is [7, 8]/2³².
type Made = (Text, Text, Text, &'static [(Text, Verdict)]);
#[rustfmt::skip]
const EVALUATE: &[Made] = &[
    ("FirstWins", "1/10", GRID, &[("32 3142727505+1", Pass)]),
    ("MiddleWins", "1/5", GRID, &[("32 6285455010+1", Fail), ("32 4190303340+1", Pass)]),
    ("LastWins", "3/8", GRID, &[("32 11785228144+1", Fail), ("32 7856818763+1", Fail), ("32 3928409381+1", Pass)]),
    ("NoneWins", "1/2", GRID, &[("32 15713637526+1", Fail), ("32 10475758351+1", Fail), ("32 5237879175+1", Fail)]),
    ("FourthWins", "1/2", "1 2/3 1/3 1/4 0", &[
        ("32 15713637526+1", Fail), ("32 10475758351+1", Fail), ("32 5237879175+1", Fail), ("32 3928409381+1", Pass)]),
    ("HalfInTheMiddle", "1/5", "1 1/2 0", &[("32 6285455010+1", Fail), ("32 3142727505+1", Pass)]),
    ("TouchesOne", "128122207/625000000", GRID, &[("32 6442450943+1", Fail), ("32 4294967295+1", Pass)]),
    ("NarrowFirst", "36028797018963968/263631090929015175", GRID, &[
        ("48 281474976710656+1", Indecisive), ("32 2863311530+1", Pass)]),
    ("NarrowMiddle", "18014398509481984/87877030309671725", GRID, &[
        ("32 6442450943+2", Fail), ("48 281474976710656+1", Indecisive), ("32 2147483647+2", Pass)]),
    ("NarrowLast", "36028797018963968/87877030309671725", GRID, &[
        ("32 12884901887+2", Fail), ("32 8589934591+2", Fail), ("48 281474976710656+1", Indecisive)]),
    ("ExactStrength", "126100789566373888/474535963672227315", "1 18/35 0", &[
        ("32 8351325297+1", Fail), ("48 281474976710656+1", Indecisive)]),
];

/// W, the rungs and a record. Each attempt has its strength and support, Check's own range and the verdict of the support
/// against one. The selected strength and q stand last.
type Walk = (Text, Text, Text, &'static [(Text, Text, Verdict)], [Text; 2]);
#[rustfmt::skip]
const CHECK: &[Walk] = &[
    ("FirstWins", "1/10", GRID, &[("1 0 3/4", "48 205961789788293+1", Pass)], ["1", "3/4"]),
    ("MiddleWins", "1/5", GRID, &[
        ("1 5/4 3/2", "48 411923579576586+1", Fail), ("2/3 0 1", "48 274615719717724+1", Pass)], ["2/3", "1"]),
    ("LastWins", "3/8", GRID, &[("1 2 3", "48 772356711706099+1", Fail),
        ("2/3 3/2 2", "48 514904474470732+1", Fail), ("1/3 0 15/16", "48 257452237235366+1", Pass)], ["1/3", "15/16"]),
    ("NoneWins", "1/2", GRID, &[("1 3 4", "48 1029808948941465+1", Fail),
        ("2/3 2 3", "48 686539299294310+1", Fail), ("1/3 1 13/10", "48 343269649647155+1", Indecisive)], ["0", "0"]),
    ("FourthWins", "1/2", "1 2/3 1/3 1/4 0", &[
        ("1 3 4", "48 1029808948941465+1", Fail), ("2/3 2 3", "48 686539299294310+1", Fail),
        ("1/3 6/5 5/4", "48 343269649647155+1", Fail), ("1/4 0 1", "48 257452237235366+1", Pass)], ["1/4", "1"]),
    ("HalfInTheMiddle", "1/5", "1 1/2 0", &[
        ("1 5/4 3/2", "48 411923579576586+1", Fail), ("1/2 1/2 4/5", "48 205961789788293+1", Pass)], ["1/2", "4/5"]),
    ("LooseMiddle", "1/5", GRID, &[("1 5/4 3/2", "48 411923579576586+1", Fail),
        ("2/3 0 2", "48 274615719717724+1", Indecisive), ("1/3 0 5/8", "48 137307859858862+1", Pass)], ["1/3", "5/8"]),
    ("ContactFirst", "1/5", GRID, &[("1 0 823847159153173@49", "80 1769198302732691457398015+1", Indecisive),
        ("2/3 0 1", "48 274615719717724+1", Pass)], ["2/3", "1"]),
    ("NarrowFirst", "36028797018963968/263631090929015175", GRID, &[
        ("1 1 281474976710657@48", "48 281474976710656+1", Indecisive),
        ("2/3 0 1", "48 187649984473770+1", Pass)], ["2/3", "1"]),
    ("NarrowMiddle", "18014398509481984/87877030309671725", GRID, &[("1 1 2", "48 422212465065984+1", Indecisive),
        ("2/3 1 281474976710657@48", "48 281474976710656+1", Indecisive),
        ("1/3 0 1", "48 140737488355328+1", Pass)], ["1/3", "1"]),
    ("ExactStrength", "126100789566373888/474535963672227315", "1 18/35 0", &[
        ("1 1 2", "48 547312454715164+1", Indecisive), ("18/35 1 2", "48 281474976710656+1", Indecisive)], ["0", "0"]),
    ("NoWidth", "0", GRID, &[("1 0 2", "0 0+0", Indecisive), ("2/3 0 0", "0 0+0", Pass)], ["2/3", "0"]),
];

fn made(id: &str) -> &'static Made {
    EVALUATE.iter().find(|r| r.0 == id).unwrap()
}

fn walk(name: &str) -> &'static Walk {
    CHECK.iter().find(|row| row.0 == name).unwrap()
}

pub(super) fn cell(own: &str) -> Pair {
    let (b, ends) = own.split_once(' ').unwrap();
    let (low, steps) = ends.split_once('+').unwrap();
    let low: u128 = low.parse().unwrap();
    grid(b.parse().unwrap(), low, low + steps.parse::<u128>().unwrap())
}

/// `7@144` is [7, 8]/2¹⁴⁴, also where the number does not fit a machine word.
fn finer(own: &str) -> Pair {
    let (n, b) = own.split_once('@').unwrap();
    interval(&format!("{own} {}@{b}", shift(n, 1)))
}

/// `1 2 3` is strength one with the support [2, 3], and `1 =1` has the exact number one.
pub(super) fn claim(text: &str) -> Attempt {
    let (rung, text_support) = text.split_once(' ').unwrap();
    let support = if text_support == "=1" {
        point("1")
    } else {
        support(interval(text_support))
    };
    Attempt { rung: q(rung), support }
}

/// A record with a comma between its attempts. P, Q and S are those of the walk.
fn claims(known: &Walk, text: &str) -> Vec<Attempt> {
    let row = |row: &str| claim("PQS".find(row).map_or(row, |i| known.3[i].0));
    text.split_terminator(',').map(row).collect()
}

fn position(field: &'static str, i: usize) -> Place {
    place(field, Some(u32::try_from(i).unwrap()))
}

/// Lower end ≤ R and R ≤ upper end, then the support against one. At zero width R is the exact number zero.
pub(super) fn proof(i: usize, support: &Support, own: &Pair, verdicts: &[Verdict]) -> Finding {
    let mut evidence = comparisons(support, own, verdicts);
    if own.upper.0 == "0" {
        let (low, high) = verdict::bounds(support);
        evidence[0] = test(None, q(&low.0), LessEqual, q("0"), verdicts[0] == Pass);
        evidence[1] = test(None, q("0"), LessEqual, q(&high.0), verdicts[1] == Pass);
    }
    finding(position(CELL, i), Established, None, evidence)
}

/// The findings of so many attempts of a walk. Only the last one of them all shows the selection.
fn established(known: &Walk, count: usize) -> Vec<Finding> {
    let lines = known.3.iter().take(count).enumerate();
    let mut findings: Vec<_> = lines
        .map(|(i, (text, own, verdict))| proof(i, &claim(text).support, &cell(own), &[Pass, Pass, verdict.clone()]))
        .collect();
    if count == known.3.len() {
        findings[count - 1].detail = Some(Detail::Selected(q(known.4[0])));
    }
    findings
}

fn produce(w: &str, wall: &str, list: &str, storage: u64, work: u64) -> Reply<Result<Vec<(Pair, Verdict)>, Fault>> {
    with_margin(w, wall, list, storage, work, &super::declared_margin())
}

pub(super) fn with_margin(
    w: &str,
    wall: &str,
    list: &str,
    storage: u64,
    work: u64,
    margin: &Fraction,
) -> Reply<Result<Vec<(Pair, Verdict)>, Fault>> {
    let read = |n| producer::read(FENCE, &fraction(n), &mut opened(Evaluate, ROOM, ROOM)).unwrap();
    let mut a = opened(Evaluate, storage, work);
    let answer = evaluate::fence::fence(&mut a, 4, &read(&margin.0), &read(w), &read(wall), &rungs(list));
    trial::closed(Evaluate, a, answer)
}

type Followed = Reply<(Vec<Finding>, Result<(Value, Fraction), Conclusion>)>;

fn follow(w: &str, wall: &str, list: &str, attempts: Vec<Attempt>, storage: u64, work: u64) -> Followed {
    let mut c = epoch(list);
    c.present.wall.number = fraction(wall);
    let mut r = record(&c);
    r.attempts = attempts;
    let width = fraction(w);
    check::probe::attempts(opened(Check, storage, work), &c, &r, (w != "0").then_some(&width))
}

/// The whole walk of Evaluate with this much left, and the work that it takes.
fn produced(name: &str, storage: u64, work: u64) -> u64 {
    let (_, w, list, lines) = made(name);
    let want: Vec<_> = lines.iter().map(|(own, verdict)| (cell(own), verdict.clone())).collect();
    let reply = produce(w, FLOOR, list, storage, work);
    assert_eq!(reply.result, Ok(want));
    charged(&reply.receipt).work
}

/// The same for Check.
fn followed(name: &str, storage: u64, work: u64) -> u64 {
    let known = walk(name);
    let (_, w, list, lines, [rung, end]) = known;
    let attempts = lines.iter().map(|line| claim(line.0)).collect();
    let reply = follow(w, FLOOR, list, attempts, storage, work);
    let want = (established(known, lines.len()), Ok((q(rung), fraction(end))));
    assert_eq!(reply.result, want);
    charged(&reply.receipt).work
}

/// Claim: Both walks start each strength anew, and Check goes by the published end (´verif:pnwidth:ladder´).
/// Evidence: Every end is exact, so a rounding before the product shows. In `LooseMiddle` the own range of Check would pass
/// where the published one does not.
/// ´claim:pnwidth:prefix-walk´
/// ´test:unit:prefix-walk´
#[test]
fn prefix_walk() {
    let mut runs = Runs::default();
    for (name, ..) in EVALUATE {
        runs.row(&format!("{name} Evaluate"), || {
            produced(name, ROOM, ROOM);
        });
    }
    for (name, ..) in CHECK {
        runs.row(&format!("{name} Check"), || {
            followed(name, ROOM, ROOM);
        });
    }
    runs.finish();
}

/// The findings before a stop, then the unresolved one with what was paid for.
fn stopped(reply: &Followed, mut findings: Vec<Finding>, fault: Fault, evidence: Vec<Comparison>) {
    findings.push(finding(fault.place, Unresolved, Some(fault.reason), evidence));
    assert_eq!(reply.result, (findings, Err(Conclusion::NotEstablished { fault })));
}

/// Both sides end at the first strength. The comparisons that Check shows are the answer.
fn stops(w: &str, wall: &str, attempts: Vec<Attempt>, left: u64, fault: fn(&Receipt) -> Fault) -> Vec<Comparison> {
    let made = produce(w, wall, GRID, left, ROOM);
    assert_eq!(made.result, Err(fault(&made.receipt)));
    let reply = follow(w, wall, GRID, attempts, left, ROOM);
    let evidence = reply.result.0[0].evidence.clone();
    stopped(&reply, vec![], fault(&reply.receipt), evidence.clone());
    evidence
}

/// One unit of work is missing, at `account` or in the calculation there.
fn unpaid(receipt: &Receipt, fault: &Fault, left: u64, there: Place) {
    assert!([ACCOUNT, there].contains(&fault.place), "{fault:?}");
    assert_eq!(*fault, short(receipt, left, requested(fault), fault.place));
}

/// Claim: A stop ends the walk and never leads to the next strength (´tab:pnwidth:stops´).
/// Evidence: `OpenLater` offers a third support that would pass. One and a half reservations serve two strengths, and none is
/// made before the row is read or at zero width (´verif:pnwidth:edge´).
/// ´claim:pnwidth:prefix-stops´
/// ´test:unit:prefix-stops´
#[test]
fn prefix_stops() {
    let mut runs = Runs::default();
    let half = SCRATCH / 2;
    runs.row("NoScratch", || {
        let attempts = claims(walk("LastWins"), "P,Q,S");
        let shown = stops("3/8", FLOOR, attempts, half, |r| bill(r, SCRATCH / 2, SCRATCH));
        assert!(shown.is_empty(), "{shown:?}");
    });
    runs.row("OrderBeforeScratch", || {
        ends("LastWins", "1 2 1,Q,S", 0, Order("2 ≤ 1"), half);
    });
    runs.row("NoScratchAtZero", || {
        followed("NoWidth", half, ROOM);
    });
    runs.row("OneReservation", || {
        produced("NarrowMiddle", SCRATCH + half, ROOM);
        followed("ContactFirst", SCRATCH + half, ROOM);
    });
    runs.row("NoGain", || {
        let attempts = claims(walk("NoneWins"), "1 0 4,Q,S");
        let shown = stops("1/2", "1/1099511627776", attempts, ROOM, |r| exhausted(r, EXPRESSION));
        assert!(shown.is_empty(), "{shown:?}");
    });
    runs.row("NeverNarrow", || {
        let w = format!("{}/75", base::power(168));
        let first = claim("1 0 1");
        // Which of the four widest pairs the gain gives stays open.
        let open = [4, 8, 12, 16].map(|high| comparisons(&first.support, &grid(0, 0, high), &[Pass, Indecisive]));
        let shown = stops(&w, &base::power(90), vec![first], ROOM, |r| exhausted(r, FENCE));
        assert!(open.contains(&shown), "{shown:?}");
    });
    runs.row("OpenLater", || {
        let end = "21757298870767515573215338355859320088932673@144";
        let known = walk("MiddleWins");
        let attempts = claims(known, &format!("P,2/3 0 {end},1/3 0 5/8"));
        let evidence = comparisons(&attempts[1].support, &finer(end), &[Pass, Indecisive]);
        let reply = follow("1/5", FLOOR, GRID, attempts, ROOM, ROOM);
        stopped(&reply, established(known, 1), exhausted(&reply.receipt, FENCE), evidence);
    });
    runs.row("LastWork Evaluate", || {
        let work = produced("MiddleWins", ROOM, ROOM);
        produced("MiddleWins", ROOM, work);
        let cut = produce("1/5", FLOOR, GRID, ROOM, work - 1);
        unpaid(&cut.receipt, &cut.result.unwrap_err(), work - 1, FENCE);
    });
    runs.row("LastWork Check", || {
        let known = walk("ContactFirst");
        let work = followed("ContactFirst", ROOM, ROOM);
        followed("ContactFirst", ROOM, work);
        let cut = follow("1/5", FLOOR, GRID, claims(known, "P,Q"), ROOM, work - 1);
        let Err(Conclusion::NotEstablished { fault }) = &cut.result.1 else {
            panic!("{:?}", cut.result)
        };
        unpaid(&cut.receipt, fault, work - 1, position(CELL, 1));
        // How many comparisons were paid for stays open, not their order.
        let evidence = cut.result.0[1].evidence.clone();
        assert!(established(known, 2)[1].evidence.starts_with(&evidence));
        stopped(&cut, established(known, 1), fault.clone(), evidence);
    });
    // The second gain is nearly all that the second strength adds, so half of it ends inside that loan.
    runs.row("CutInTheLoan", || {
        let w = walk("NarrowMiddle").1;
        let [one, two] = ["1 0", "1 2/3 0"].map(|list| charged(&produce(w, FLOOR, list, ROOM, ROOM).receipt).work);
        let left = one + (two - one) / 2;
        let cut = produce(w, FLOOR, GRID, ROOM, left);
        let fault = cut.result.unwrap_err();
        assert_eq!(fault, short(&cut.receipt, left, requested(&fault), EXPRESSION));
    });
    runs.finish();
}

/// What ends a walk and what it shows. `Long` is the strength 2⁴⁰⁹⁶ in place of 2/3. The lower or the upper end fails
/// against the own range of the walk, and with `Finer` the upper one against this range.
#[derive(Clone, Copy)]
enum Ending {
    Missing(Text),
    Extra(Text),
    Rung(Text),
    Long,
    Spelling(Text, Text),
    Date(Text),
    Size,
    Order(Text),
    Low,
    High,
    Finer(Text),
}

/// Attempts at W=3/8, where P, Q and S are those of `LastWins`, and the position of the ending.
#[rustfmt::skip]
const RECORDS: &[(&str, &str, usize, Ending)] = &[
    ("Missing", "", 0, Missing("1")),
    ("Missing", "P", 1, Missing("2/3")),
    ("Missing", "P,Q", 2, Missing("1/3")),
    ("Skipped", "Q,S", 0, Rung("2/3 ≥ 1")),
    ("Skipped", "P,S", 1, Rung("1/3 ≥ 2/3")),
    ("Repeated", "P,1 3/2 2,S", 1, Rung("1 ≤ 2/3")),
    ("Repeated", "P,Q,2/3 0 15/16", 2, Rung("2/3 ≤ 1/3")),
    ("Exchanged", "Q,P,S", 0, Rung("2/3 ≥ 1")),
    ("Exchanged", "P,1/3 3/2 2,2/3 0 15/16", 1, Rung("1/3 ≥ 2/3")),
    ("Exchanged", "S,Q,P", 0, Rung("1/3 ≥ 1")),
    ("Foreign", "9/10 2 3,Q,S", 0, Rung("9/10 ≥ 1")),
    ("Foreign", "P,1/2 3/2 2,S", 1, Rung("1/2 ≥ 2/3")),
    ("Foreign", "P,Q,1/4 0 15/16", 2, Rung("1/4 ≥ 1/3")),
    ("ZeroForTheLast", "P,Q,0 0 15/16", 2, Rung("0 ≥ 1/3")),
    ("LongStrength", "P,big 3/2 2,S", 1, Long),
    ("SurplusBehindThree", "P,Q,S,0 01 1", 3, Extra("0")),
    ("StrengthBeforeSize", "P,1 big 2", 1, Rung("1 ≤ 2/3")),
    ("TextBeforeStrength", "P,1 big 01", 1, Spelling(UPPER, "01")),
    ("LowBeforeHigh", "1 02 03", 0, Spelling(LOWER, "02")),
    ("BadText", "P,4/6 3/2 2", 1, Spelling(STRENGTH, "4/6")),
    ("BadText", "P,2/3 01 2", 1, Spelling(LOWER, "01")),
    ("BadText", "P,Q,1/3 0 2/2", 2, Spelling(UPPER, "2/2")),
    ("DateBeforeText", "P,Q,1/3 01 15/16", 2, Date(STRENGTH)),
    ("DateOfARange", "P,Q", 1, Date(CELL)),
    ("SizeAlone", "P,2/3 3/2 big", 1, Size),
    ("Reversed", "P,2/3 2 1", 1, Order("2 ≤ 1")),
    ("Reversed", "P,Q,1/3 1 0", 2, Order("1 ≤ 0")),
    ("Beside", "1 3 4", 0, Low),
    ("Beside", "1 3/2 2", 0, High),
    ("Beside", "P,2/3 2 3", 1, Low),
    ("Beside", "P,2/3 1 3/2", 1, High),
    ("Beside", "P,Q,1/3 1 2", 2, Low),
    ("Beside", "P,Q,1/3 0 1/2", 2, High),
    ("SupportBeforeMissing", "1 0 0", 0, High),
    ("SupportBeforeSurplus", "P,2/3 2 3,S,0 0 0", 1, Low),
];

/// The same for another walk, whose attempts are P, Q and S.
#[rustfmt::skip]
const OTHERS: &[(&str, &str, &str, usize, Ending)] = &[
    ("SurplusBehindOne", "FirstWins", "P,P", 1, Extra("1")),
    ("SurplusBehindTwo", "MiddleWins", "P,Q,1/3 0 1", 2, Extra("1/3")),
    ("SurplusAfterNone", "NoneWins", "P,Q,S,S", 3, Extra("1/3")),
    ("SurplusAfterNone", "NoneWins", "P,Q,S,0 0 0", 3, Extra("0")),
    ("SurplusAtZeroWidth", "NoWidth", "P,Q,1/3 0 0", 2, Extra("1/3")),
    ("MissingAtZeroWidth", "NoWidth", "", 0, Missing("1")),
    ("MissingAtZeroWidth", "NoWidth", "P", 1, Missing("2/3")),
    ("BesideZeroWidth", "NoWidth", "P,2/3 1 1", 1, Low),
    ("RefutedAt80", "NarrowMiddle", "P,2/3 =1", 1, Finer("1208925819614629280003425@80")),
    ("RefutedAt144", "ContactFirst", "1 0 1769198302732691457398015@80", 0,
        Finer("32635948306151273359823007533788980133399009@144")),
];

/// Check ends at position i of this record, behind the findings of the attempts before it.
fn ends(name: &str, text: &str, i: usize, ending: Ending, storage: u64) {
    let known = walk(name);
    let big = base::power(4096);
    let mut attempts = claims(known, &text.replace("big", &big));
    let mine = || cell(known.3[i].1);
    let against = |own: &Pair, verdicts: &[Verdict]| proof(i, &attempts[i].support, own, verdicts).evidence;
    let (field, reason, evidence, shown) = match ending {
        Missing(rung) => (ROW, "missing", vec![], Some(Shown::One(Given(q(rung))))),
        Extra(rung) => (ROW, "extra", vec![], Some(Shown::One(Given(q(rung))))),
        Rung(sides) => (STRENGTH, "rung", vec![failed(sides, q)], None),
        Long => (STRENGTH, "rung", vec![], Some(both(Given(q("2/3")), Given(q(&big))))),
        Spelling(field, n) => (field, "spelling", vec![], Some(Shown::One(Number(fraction(n))))),
        Date(field) => (field, "vintage", vec![], Some(both(Operand::Key(t()), Operand::Key(s())))),
        Size => (UPPER, "size", vec![], Some(Shown::One(Number(fraction(&big))))),
        Order(sides) => (CELL, "order", vec![failed(sides, q)], None),
        Low => (CELL, "support", against(&mine(), &[Fail, Pass]), None),
        High => (CELL, "support", against(&mine(), &[Pass, Fail]), None),
        Finer(own) => (CELL, "support", against(&finer(own), &[Pass, Fail]), None),
    };
    let state = match ending {
        Low | High | Finer(_) => Contradicted,
        Size => Unresolved,
        _ => Defective,
    };
    if let Date(field) = ending {
        let row = &mut attempts[i];
        // One date serves both ends of a range (´conv:pnfirst:prefix´).
        let date = match &mut row.support {
            Support::Range(range) if field == CELL => &mut range.vintage,
            _ => &mut row.rung.vintage,
        };
        *date = s();
    }
    let mut last = finding(position(field, i), state, Some(Reason::expected(reason)), evidence);
    last.detail = shown.map(|shown| Detail::Refusal(Box::new(Witness { within: None, shown })));
    let mut findings = established(known, i);
    findings.push(last);
    let reply = follow(known.1, FLOOR, known.2, attempts, storage, ROOM);
    let conclusion = if state == Unresolved {
        Conclusion::NotEstablished {
            fault: fence::too_large(&reply.receipt, position(field, i)),
        }
    } else {
        Conclusion::Invalid
    };
    assert_eq!(reply.result, (findings, Err(conclusion)));
}

/// Claim: The first bad row ends the walk, and every finding before it stands (´alg:pnwidth:prefix´).
/// Evidence: One defect moves through the three places of a known record, also beside a wrong number of attempts and at zero
/// width (´verif:pnwidth:prefix´).
/// ´claim:pnwidth:prefix-records´
/// ´test:unit:prefix-records´
#[test]
fn prefix_records() {
    let mut runs = Runs::default();
    for &(name, text, i, ending) in RECORDS {
        runs.row(name, || ends("LastWins", text, i, ending, ROOM));
    }
    for &(name, known, text, i, ending) in OTHERS {
        runs.row(name, || ends(known, text, i, ending, ROOM));
    }
    runs.finish();
}
