//! A claimed image has to be proved for everybody, on both sides (´arg:pnwidth:image´). In every table a comma stands
//! between people and a space between two ends or two points. One number is a range of one point, and n@b is n/2ᵇ.
use super::super::account::{Account, Phase, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM, steps};
use super::super::arithmetic::questions::{ascending, stop};
use super::super::leaves::{at, place};
use super::*;
use crate::epoch::reason::Reason;
use FindingState::{Contradicted, Unresolved};
use Operation::{Check, Evaluate};
use Phase::{Production, Verification};
use Quantity::Count;
use Verdict::{Fail as F, Indecisive as I, Pass as P};
use check::probe::{self, Claim, Proved};
use fence::{ACCOUNT, EXPRESSION, bill, charged, comparisons, exhausted, opened, short, support, too_large};
use forward::{Accepted, Step};
use inputs::{actor, s, t};
use rows::row;
use trial::{interval, number};

const AT: Place = place(Projection::Epoch, "Epoch.trial");
const IMAGE: Place = place(Projection::Record, "record.image");
/// Less than one activation costs (´alg:pnwidth:one-activation´).
const LITTLE: u64 = 10_000_000;

/// The names of Evaluate in one place, as the probe has those of Check.
mod forward {
    pub(super) use super::evaluate::hop::Mass;
    pub(super) use super::evaluate::propose::{Accepted, Map, Step, clip, constant, middle, outgoing, propose, raw, step, trial};
}

pub(super) fn points(text: &str) -> Vec<Fraction> {
    text.split(' ').map(number).collect()
}

pub(super) fn pairs(text: &str) -> Vec<Pair> {
    text.split(", ").map(interval).collect()
}

fn people() -> [Key; 3] {
    ["a", "b", "c"].map(actor)
}

/// Compares the answer on a fresh account, or the stop with this name in this phase.
fn answers<T: std::fmt::Debug + PartialEq>(
    (half, phase): (Operation, Phase),
    call: impl FnOnce(&mut Account) -> Result<T, Fault>,
    want: Result<T, &str>,
) {
    let mut a = opened(half, ROOM, ROOM);
    let result = call(&mut a);
    let r = &a.reply(()).receipt;
    let identity = |place| stop(r, FaultKind::BackendFailure, place, Reason::IDENTITY, Origin::Backend);
    let want = want.map_err(|name| match name {
        "Identity" => identity(AT),
        "OtherRecovery" => identity(place(Projection::Epoch, "Epoch.anchor")),
        "TooLarge" => too_large(r, AT),
        "NotNarrow" => exhausted(r, AT),
        "NoImage" => exhausted(r, EXPRESSION),
        _ => panic!("no stop {name}"),
    });
    assert_eq!(result, want.map_err(|fault| Fault { phase, ..fault }));
}

/// Claim: An image is cut to its hull on both sides, and a middle after it was rounded (´alg:pnwidth:clip´),
/// (´verif:pnwidth:middle´).
/// Evidence: The fifth hull alone differs, and ends cross at the first person and at the last. The last of `SixMiddles` changes
/// if both ends are rounded before the mean. A quarter of a step is written as q.
/// ´claim:pnwidth:proof-ends´
/// ´test:unit:proof-ends´
#[test]
fn proof_ends() {
    #[rustfmt::skip]
    let clips = [
        ("SevenPairs", "1 4, 1 4, 1 4, 1 4, 2, 1 4, 1 4", "0 3, 2 5, 2 3, 0 5, 1 3, 0 1, 4 6", Ok("1 3, 2 4, 2 3, 1 4, 2, 1, 4")),
        ("FirstAbove", "1 4, 1 4", "5 6, 2 3", Err("Identity")),
        ("LastBelow", "1 4, 1 4", "2 3, 0 1/2", Err("Identity")),
    ];
    // Ends, hulls and the points at 32 and at 64 bits.
    #[rustfmt::skip]
    let middles = [
        ("SixMiddles", "0 4q, 4q 8q, 8q 12q, 0 6q, 0 2q, 0 5q", "0 12q, 0 12q, 0 12q, 0 12q, 0 12q, 0 12q", ["0 8q 8q 4q 0 4q"; 2]),
        ("HullAfterRounding", "1q 3q, 5q 7q", "1q 3q, 5q 7q", ["1q 7q"; 2]),
        ("TwoGrids", "0 1@40", "0 1@40", ["0", "1@41"]),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let clip = if half == Check { probe::clip } else { forward::clip };
        for (name, hulls, raw, want) in clips {
            runs.row(&format!("{name} {half:?}"), || {
                let call = |a: &mut Account| clip(a, &pairs(hulls), &pairs(raw));
                answers((half, fence::phase(half)), call, want.map(pairs));
            });
        }
    }
    for (name, ends, hulls, both) in middles {
        for (bits, want) in [32, 64].into_iter().zip(both) {
            runs.row(&format!("{name} {bits}"), || {
                let read = |text: &str| text.replace('q', &format!("@{}", bits + 2));
                let call = |a: &mut Account| forward::middle(a, bits, &pairs(&read(ends)), &pairs(&read(hulls)));
                answers((Evaluate, Production), call, Ok(points(&read(want))));
            });
        }
    }
    runs.finish();
}

type Shown<T> = (Vec<Finding>, Result<T, Conclusion>);
/// A person by position, their claim and their own pair.
type Judged<'a> = (usize, &'a str, &'a str);

/// How Check ends with this fault, or without one after an exclusion. It names the person of the comparisons that it shows
/// (´conv:pnwidth:box´).
fn ending<T>(fault: Option<Fault>, (who, claim, own): Judged<'_>, verdicts: &[Verdict]) -> Shown<T> {
    let phase = Verification;
    let fault = fault.map(|fault| Fault { phase, ..fault });
    let evidence = comparisons(&support(interval(claim)), &interval(own), verdicts);
    let mut shown = match &fault {
        Some(fault) => fence::finding(fault.place, Unresolved, Some(fault.reason), evidence),
        None => fence::finding(at(IMAGE, who), Contradicted, Some(Reason::SUPPORT), evidence),
    };
    shown.part = Part::Equilibrium;
    for comparison in &mut shown.evidence {
        if let Comparison::Tested(test) = comparison {
            test.subject = Some(people()[who].clone());
            shown.subject.clone_from(&test.subject);
        }
    }
    (
        vec![shown],
        Err(fault.map_or(Conclusion::Invalid, |fault| Conclusion::NotEstablished { fault })),
    )
}

/// The same after the last round. Without a comparison there was no range.
fn last<T>(r: &Receipt, judged: Judged<'_>, verdicts: &[Verdict]) -> Shown<T> {
    let place = if verdicts.is_empty() { EXPRESSION } else { AT };
    let open = !verdicts.contains(&F);
    ending(open.then(|| exhausted(r, place)), judged, verdicts)
}

fn claims<'a>(actors: &'a [Key], point: &'a [Fraction], images: &'a [Pair]) -> Vec<Claim<'a>> {
    assert_eq!([point.len(), images.len()], [actors.len(); 2]);
    let rows = actors.iter().zip(images);
    rows.map(|(actor, image)| Claim { actor, image }).collect()
}

/// One round at b, or with 0 over the hulls. Points, claims and own pairs.
fn round(b: u32, [point, images, own]: [&str; 3], storage: u64, work: u64) -> Reply<Shown<bool>> {
    let (keys, point, images) = (people(), points(point), pairs(images));
    let claims = claims(&keys[..point.len()], &point, &images);
    let own = (own != "none").then(|| pairs(own));
    let account = opened(Check, storage, work);
    probe::judge(account, &t(), (b > 0).then_some(b), &claims, own.as_deref())
}

/// Claim: One round proves everybody or nobody, and an exclusion ends it even behind an open person
/// (´verif:pnwidth:box´), (´verif:pnwidth:box-order´).
/// Evidence: The third person of `OwnClaims` alone is excluded, by an own range of one point. In Anew B is open at
/// 48 and A at 80. In `LastByte` the comparison that was paid is shown without the second.
/// ´claim:pnwidth:proof-rounds´
/// ´test:unit:proof-rounds´
#[test]
fn proof_rounds() {
    let all: &[u32] = &[0, 48, 80, 144];
    // Name, rounds, own pairs, then the person who decides and the comparisons. Before 144 an open one shows nothing.
    #[rustfmt::skip]
    let table = [
        ("Equal", all, "1 3", 0, &[P, P][..]),
        ("Inside", all, "2", 0, &[P, P]),
        ("Around", all, "0 4", 0, &[I, I]),
        ("TouchesBelow", all, "0 1", 0, &[I, P]),
        ("OverlapsBelow", all, "0 2", 0, &[I, P]),
        ("TouchesAbove", all, "3 4", 0, &[P, I]),
        ("OverlapsAbove", all, "2 4", 0, &[P, I]),
        ("Below", all, "0 1/2", 0, &[F, P]),
        ("Above", all, "4 5", 0, &[P, F]),
        ("OpenThenExcluded", &[48, 144], "0 2, 4 5, 0 1/2", 1, &[P, F]),
        ("ExcludedTheOtherWay", &[48, 144], "0 2, 0 1/2, 4 5", 1, &[F, P]),
        ("FirstOpen", &[144], "0 2, 2, 0 2", 0, &[I, P]),
        ("Anew", &[48], "1 3, 0 2", 1, &[I, P]),
        ("Anew", &[80], "2 4, 1 2", 0, &[P, I]),
        ("Anew", &[144], "2 3, 1", 0, &[P, P]),
        ("NoRange", &[48, 80, 144], "none", 0, &[]),
    ];
    let mut runs = Runs::default();
    for (name, rounds, own, who, verdicts) in table {
        let count = if own == "none" { 3 } else { own.split(", ").count() };
        let (point, images) = (vec!["2"; count].join(" "), vec!["1 3"; count].join(", "));
        for b in rounds {
            runs.row(&format!("{name} at {b}"), || {
                let Reply { result, receipt } = round(*b, [&point, &images, own], ROOM, ROOM);
                let proved = verdicts == [P, P];
                let want = if proved || *b != 144 && !verdicts.contains(&F) {
                    (vec![], Ok(proved))
                } else {
                    last(&receipt, (who, "1 3", own.split(", ").nth(who).unwrap()), verdicts)
                };
                assert_eq!(result, want);
            });
        }
    }
    runs.row("OwnClaims", || {
        let Reply { result, receipt } = round(48, ["2 12 22", "1 3, 11 13, 21 23", "2, 12, 24"], ROOM, ROOM);
        assert_eq!(result, last(&receipt, (2, "21 23", "24"), &[P, F]));
    });
    let judged = (0, "1 3", "0 4");
    let around = |storage, work| round(144, ["2", judged.1, judged.2], storage, work);
    let Usage { storage, work, .. } = charged(&around(ROOM, ROOM).receipt);
    runs.row("LastWork", || {
        let Reply { result, receipt } = around(ROOM, work);
        assert_eq!(result, last(&receipt, judged, &[I, I]));
        let Reply { result, receipt } = around(ROOM, work - 1);
        let cut = |place| Some(short(&receipt, work - 1, work - charged(&receipt).work, place));
        let allowed = [ending(cut(ACCOUNT), judged, &[I]), ending(cut(at(IMAGE, 0)), judged, &[])];
        assert!(allowed.contains(&result), "{result:?} is not among {allowed:?}");
    });
    runs.row("LastByte", || {
        let Reply { result, receipt } = around(storage - 1, ROOM);
        let cut = bill(&receipt, storage - 1, storage - charged(&receipt).storage);
        assert_eq!(result, ending(Some(cut), judged, &[I]));
    });
    runs.finish();
}

/// Name, then cells, u, balances, counts, emissions, wall, hulls and q.
#[rustfmt::skip]
const MAPS: &[(&str, [&str; 8])] = &[
    ("Door", ["aa, bb, ab 1 1", "2", "4 9/5", "2 1", "1 1", "3/37", "1, 9/10 1", "13/24"]),
    ("Tiny", ["aa, bb, ab 1 1", "2", "4 1@999", "2 1", "1 1", "1@1000", "1, 1@1000 1", "13/24"]),
    ("Poor", ["aa, bb, ab 1 1", "1", "1/5 1/20", "2 1", "1 37/60", "3/37", "1/10, 1/20 1/10", "5/12"]),
    ("Own", ["aa, bb, ab 1 1", "1", "3 2/5", "5 1", "3/5 2/5", "1", "3/5, 2/5 3/5", "1/80"]),
    ("HugeGrid", ["aa, bb, ab 1 1", "2", "4835703278458516698824704 1208925819614629174706176", "2 1", "1 1", "41/500", "1208925819614629174706176, 604462909807314587353088 1208925819614629174706176", "0"]),
    ("Raw", ["aa, bb, ab 1 1", "2", "4 1", "2 1", "1 1/2", "1", "1, 1/2 1", "0"]),
    ("Grid", ["aa, bb, ab 1 1", "2", "4 1", "2 1", "1 1", "41/500", "1, 1/2 1", "0"]),
    ("FourDoor", ["aa, bb, ab 1 1", "1", "2 9/10", "2 1", "1 1", "3/37", "1, 9/10 1", "3/4"]),
    ("Ring", ["aa, bb, cc, ab 1 1, bc 1 1, ca 1 1", "1", "6/37 0 12/37", "2 2 2", "1 0 1", "3/37", "3/37 6/37, 0 6/37, 3/37 6/37", "0"]),
    ("Loner", ["aa, bb, cc, ab 1 1/2", "2", "4 1 4", "2 1 1", "1 1 1", "41/500", "1, 1/2 1, 2", "0"]),
    ("Narrow", ["aa, bb, ab 1 1", "1", "2 1048575@20", "2 1", "1 1", "3/37", "1, 1048575@20 1", "1"]),
    ("Homes", ["aa, bb, cc", "2", "2 2 2", "3 5 7", "1 1 1", "3/37", "0 1, 0 1, 0 1", "5/12"]),
    ("Alone", ["aa", "2", "2", "3", "1", "3/37", "0 1", "5/12"]),
    ("Half", ["aa", "2", "2", "2", "1", "3/37", "0 1", "5/12"]),
    ("Far", ["aa, bb", "2", "2147483648 2", "3 5", "1 1", "3/37", "268435456 536870912, 0 1", "5/12"]),
    ("FarRoot", ["aa, aa 1 1/2, bb", "2", "2147483648 2", "3 5", "1 1", "3/37", "268435456 536870912, 0 1", "5/12"]),
    ("Farther", ["aa, bb", "2", "2475880078570760549798248448 2", "3 5", "1 1", "3/37",
        "309485009821345068724781056 618970019642690137449562112, 0 1", "5/12"]),
];

/// Calls one side with a map of the table. Only the private types of the two sides differ.
macro_rules! with_map {
    // The own base and the factor of every cell are one.
    (@init forward, $n:expr, $($fields:tt)*) => {
        forward::Map {
            own: &crate::epoch::arithmetic::producer::Number::ONE,
            factors: &[fraction("1")],
            indices: &vec![0; $n],
            margin: &crate::epoch::cases::earlier_margin(),
            $($fields)*
        }
    };
    (@init probe, $n:expr, $($fields:tt)*) => { probe::Map { factors: None, $($fields)* } };
    (forward) => { super::super::arithmetic::producer::Number::ONE };
    (probe) => { fraction("1") };
    ($side:ident, $name:expr, |$map:ident, $hulls:ident, $q:ident| $call:expr) => {{
        let name = $name;
        let (_, columns) = MAPS.iter().find(|(known, _)| *known == name).unwrap();
        with_map!(@row $side, name, columns, &with_map!($side), |$map,$hulls,$q| $call)
    }};
    (@row $side:ident, $name:expr, $columns:expr, $rho:expr, |$map:ident,$hulls:ident,$q:ident| $call:expr) => {{
        let (name,columns)=($name,$columns);
        let [cells, u, balances, counts, emissions, wall, hulls, q] = columns;
        let [balances, counts, emissions] = [balances, counts, emissions].map(|text| points(text));
        let ($hulls, $q, cells, keys) = (pairs(hulls), number(q), spread::cells(cells), people());
        let masses = balances.iter().zip(&counts).zip(&emissions);
        let $map = with_map!(@init $side, cells.len(),
            hops: &if matches!(name, "Search" | "Grid" | "Ring" | "Loner" | "FourDoor" | "Weak" | "Raw" | "HugeGrid") {
                points("1/2 1/4 1/8 1/8")
            } else {
                points("1")
            },
            actors: &keys.iter().take($hulls.len()).collect::<Vec<_>>(),
            cells: &cells.iter().collect::<Vec<_>>(),
            masses: &masses
                .map(|((balance, count), emission)| $side::Mass {
                    balance,
                    count,
                    emission,
                })
                .collect::<Vec<_>>(),
            u: &number(u),
            wall: &number(wall),
            strength: $rho,
        );
        $call
    }};
}

fn prove(name: &str, work: u64, point: &str, images: &str) -> Reply<Shown<Proved>> {
    let (keys, point, images) = (people(), points(point), pairs(images));
    let claims = claims(&keys[..point.len()], &point, &images);
    let account = opened(Check, ROOM, work);
    with_map!(probe, name, |map, hulls, q| probe::prove(
        account,
        &t(),
        &map,
        &hulls,
        Some((&q, &point, &super::declared_margin())),
        &claims
    ))
}

/// Claim: A pass at the stated point proves or refutes the record, and only what is stated there gives the ranges
/// (´verif:pnwidth:box-record´).
/// Evidence: `NobodyReachesA`, `HullsRefute` and `StandsStill` each show somebody who could be left out: a person whom nobody
/// reaches, one whose claim is one point, and one whose claim is their own point. The claim of `OnlyAtThePoint` is true at
/// the middle and false at the stated point.
/// ´claim:pnwidth:proof-record´
/// ´test:unit:proof-record´
#[test]
fn proof_record() {
    let homes = "1/3 1/5 1/7";
    // Name, map, work left, points, claims, then own pairs and ranges.
    #[rustfmt::skip]
    let proved = [
        ("HullsProve", "Door", LITTLE, "1 9/10", "1, 9/10 1", "1, 9/10 1", "1, 9/10 1"),
        ("Sharp", "Door", ROOM, "1 25573/27260", "1, 136/145 441/470",
            "1, 528142236539984@49 528142236539998@49", "1, 434591/463420 9253/9860"),
        ("BelowTheWall", "Poor", ROOM, "1/10 1/20", "1/10, 1/20 7/100",
            "1/10, 37580957875439@49 37580957875441@49", "1/10, 1/20 2/25"),
        ("SameEnds", "Own", ROOM, "3/5 1/2", "-1 3/5, 279414489559157@49 279414489559174@49",
            "3/5, 279414489559157@49 279414489559174@49",
            "3/5, 133806572704412219/278660226943549440 71406885979580813/139330113471774720"),
        ("ProvedAt80", "Homes", ROOM, homes, "0 1, 450359962737049@51 1/4, 0 1/6",
            "805950546409752783137450@81 805950546409752783137451@81, 967140655691703339764940@82 967140655691703339764941@82, \
            690814754065502385546386@82 690814754065502385546387@82", "0 1, 0 7/12, 0 1/2"),
    ];
    // The same, but then the person who decides, their own pair and the comparisons.
    #[rustfmt::skip]
    let refused = [
        ("HullsRefute", "Door", LITTLE, "1 9/10", "1, 0", 1, "9/10 1", &[P, F][..]),
        ("NobodyReachesA", "Door", LITTLE, "1 9/10", "11/10 6/5, 9/10 1", 0, "1", &[F, P]),
        ("OnlyAtThePoint", "Door", ROOM, "1 1", "1, 9/10 4691/5000", 1, "528191109814036@49 528191109814048@49", &[P, F]),
        ("NoRangeInside", "Tiny", ROOM, "1 1@1000", "1, 1/2 1", 1, "none", &[]),
        ("RefutedAt80", "Homes", ROOM, homes, "0 1/3, 0 1/4, -1 321685687669321@51", 2,
            "690814754065502385546386@82 690814754065502385546387@82", &[P, F]),
        ("LastOverlap", "Homes", ROOM, homes, "0 1, 1/5 1, 0 1/7", 1,
            "17840596158824498513228574618118689204784332@146 17840596158824498513228574618118689204784333@146", &[I, P]),
        ("Alone", "Alone", ROOM, "1/3", "0 3/10", 0, "187649984473770@49 187649984473771@49", &[P, F]),
        ("StandsStill", "Half", ROOM, "1/4", "1/4", 0, "1/2", &[P, F]),
    ];
    let mut runs = Runs::default();
    for (name, map, work, point, images, own, ranges) in proved {
        runs.row(name, || {
            let (ranges, pairs) = (pairs(ranges), pairs(own));
            assert_eq!(prove(map, work, point, images).result, (vec![], Ok(Proved { ranges, pairs })));
        });
    }
    for (name, map, work, point, images, who, own, verdicts) in refused {
        runs.row(name, || {
            let Reply { result, receipt } = prove(map, work, point, images);
            let claim = images.split(", ").nth(who).unwrap();
            assert_eq!(result, last(&receipt, (who, claim, own), verdicts));
        });
    }
    runs.finish();
}

fn pass(point: &str, image: &str, ranges: &str) -> Accepted {
    let (point, image, ranges) = (points(point), pairs(image), pairs(ranges));
    Accepted {
        point: Some(point),
        image,
        ranges,
    }
}

/// The answer of Together, whose Trial goes out below.
fn together() -> Accepted {
    pass("1@20 1@19", "1/3145728 3/5242880, 1@19", "0 7/7864320, 5/3145728 7/3145728")
}

/// The answer of `FirstImage` from the middle of the hulls.
fn first() -> Accepted {
    let image = "1, 562949621935138@49 562949621935150@49";
    pass("1 2097151@21", image, "1, 1048575@20 281474937069011@48")
}

fn done(point: &str, image: &str, ranges: &str) -> Step {
    Step::Accepted(pass(point, image, ranges))
}

fn again(b: u32, nth: u32, point: &str) -> Step {
    let point = points(point);
    Step::Again { b, nth, point }
}

/// The b and number of an image and q, then hulls, points and raw images.
fn step(a: &mut Account, (b, nth, q): (u32, u32, &str), [hulls, point, raw]: [&str; 3]) -> Result<Step, Fault> {
    let raw = (raw != "none").then(|| pairs(raw));
    forward::step(
        a,
        b,
        nth,
        (&number(q), &super::earlier_margin()),
        &pairs(hulls),
        Some(&points(point)),
        raw.as_deref(),
    )
}

/// Claim: A miss moves everybody, and one count runs through both precisions (´verif:pnwidth:goal´), (´verif:pnwidth:correct´).
/// Evidence: Rows with one person who passes or stands still also have the people exchanged, so a test of the first or the last
/// person alone fails. In `InsideOneStep` the next point lies outside its own pair. `SumTooLarge` shows a point that is formed
/// after the last image.
/// ´claim:pnwidth:proof-steps´
/// ´test:unit:proof-steps´
#[test]
fn proof_steps() {
    // One is 1 throughout, Near has the hull [0, 4h] and the point h, Six the hull [2, 10] and the point 6.
    let (one_near, near_one, near) = (["1, 0 1@18", "1 1@20"], ["0 1@18, 1", "1@20 1"], ["0 1@18", "1@20"]);
    let (six, twice) = (["2 10", "6"], ["2 10, 2 10", "6 6"]);
    let gap = ["2 10, 2 10", "5 92233720368547758081@64"];
    // Name, b and number of the image, hulls and points, raw images, answer.
    #[rustfmt::skip]
    let table = [
        ("Narrower", 48, 1, one_near, "1, 1@20 11@23", Ok(done("1 1@20", "1, 1@20 11@23", "1, 13@24 25@24"))),
        ("Narrower", 48, 1, near_one, "1@20 11@23, 1", Ok(done("1@20 1", "1@20 11@23, 1", "13@24 25@24, 1"))),
        ("AtTheGoal", 48, 1, one_near, "1, 1@20 3@21", Ok(done("1 1@20", "1, 1@20 3@21", "1, 3@22 7@22"))),
        ("AtTheGoal", 48, 1, near_one, "1@20 3@21, 1", Ok(done("1@20 1", "1@20 3@21, 1", "3@22 7@22, 1"))),
        ("Wider", 48, 1, one_near, "1, 1@20 13@23", Ok(again(80, 2, "1 21@24"))),
        ("Wider", 48, 1, near_one, "1@20 13@23, 1", Ok(again(80, 2, "21@24 1"))),
        ("RangeCut", 48, 1, ["0 1@18", "0"], "0 5@23", Ok(done("0", "0 5@23", "0 15@24"))),
        ("CutFirst", 48, 1, ["1, 0 4", "1 2"], "0 3, 2", Ok(done("1 2", "1, 2", "1, 2"))),
        ("OutsideItsHull", 48, 1, ["1, 0 4", "1 2"], "2 3, 2", Err("Identity")),
        ("Together", 48, 1, ["0 1@18, 0 1@18", "1@20 1@19"], "1/3145728 3/5242880, 1@19", Ok(Step::Accepted(together()))),
        ("AtTheCutoff", 48, 1, twice, "0 67108865@25, 4 134217729@25", Ok(again(48, 2, "134217729@26 268435457@26"))),
        ("OneIsWider", 48, 1, twice, "2 67108865@25, 4 67108865@24", Ok(again(80, 2, "134217729@26 134217729@25"))),
        ("OneIsWider", 48, 1, twice, "4 67108865@24, 2 67108865@25", Ok(again(80, 2, "134217729@25 134217729@26"))),
        ("MiddleOfThePair", 48, 5, six, "0 6", Ok(again(80, 6, "4"))),
        ("EverybodyMoves", 48, 1, ["0 1@20, 2 10", "0 6"], "1@21, 0 6", Ok(again(80, 2, "1@21 4"))),
        ("SamePointAt48", 48, 1, six, "3 9", Ok(again(80, 2, "6"))),
        ("SamePointAt80", 80, 2, six, "3 9", Err("NotNarrow")),
        ("OneStandsStill", 80, 2, twice, "3 9, 0 6", Ok(again(80, 3, "6 4"))),
        ("OneStandsStill", 80, 2, twice, "0 6, 3 9", Ok(again(80, 3, "4 6"))),
        ("InsideOneStep", 80, 2, ["0 1", "1"], "1@66 3@66", Ok(again(80, 3, "0"))),
        ("StaysAt80", 80, 2, six, "4", Ok(again(80, 3, "4"))),
        ("LastMiss", 48, 32, six, "4", Ok(again(48, 33, "4"))),
        ("LastMiss", 48, 33, six, "4", Err("NotNarrow")),
        ("LastAccepted", 48, 33, near, "1@20 3@21", Ok(done("1@20", "1@20 3@21", "3@22 7@22"))),
        ("LastAccepted", 80, 33, near, "1@20 3@21", Ok(done("1@20", "1@20 3@21", "3@22 7@22"))),
        ("NoRangeAt48", 48, 3, gap, "none", Ok(again(80, 4, gap[1]))),
        ("NoRangeAt48", 80, 4, gap, "none", Err("NoImage")),
        ("NoRangeAtTheEnd", 48, 32, gap, "none", Ok(again(80, 33, gap[1]))),
        ("NoRangeAtTheEnd", 48, 33, gap, "none", Err("NoImage")),
    ];
    let production = (Evaluate, Production);
    let mut runs = Runs::default();
    for (i, (name, b, nth, [hulls, point], raw, want)) in table.into_iter().enumerate() {
        runs.row(&format!("{name}, line {i}"), || {
            answers(production, |a| step(a, (b, nth, "5/12"), [hulls, point, raw]), want);
        });
    }
    let (big, hull) = (&BOUNDARY[0], format!("{} {}", BOUNDARY[0], shift(&BOUNDARY[0], 1)));
    for (nth, name) in [(32, "TooLarge"), (33, "NotNarrow")] {
        runs.row(&format!("SumTooLarge {nth}"), || {
            answers(production, |a| step(a, (80, nth, "0"), [&hull, big, &hull]), Err(name));
        });
    }
    runs.row("LastWidth", || {
        let goal = |work| {
            let mut a = opened(Evaluate, ROOM, work);
            let result = step(&mut a, (48, 1, "5/12"), [one_near[0], one_near[1], "1, 1@20 3@21"]);
            a.reply(result)
        };
        let whole = goal(ROOM);
        let work = charged(&whole.receipt).work;
        assert_eq!(goal(work).result, whole.result);
        let Reply { result, receipt } = goal(work - 1);
        let allowed = [ACCOUNT, AT].map(|place| Err(short(&receipt, work - 1, work - charged(&receipt).work, place)));
        assert!(allowed.contains(&result), "{result:?} is not among {allowed:?}");
    });
    runs.finish();
}

type Change = (&'static str, fn(&mut Vec<TrialRow>));

/// Claim: Only the accepted point and image go out, and the ranges recovered from them are the accepted ones
/// (´alg:pnwidth:trial-copy´), (´alg:pnwidth:goal´).
/// Evidence: Each change stands alone. Another point of B leaves all ranges as they are, because A sets the distance, and only
/// the comparison of the points shows it. `OtherRanges` leaves the Trial as it is and reaches the second test.
/// ´claim:pnwidth:proof-outgoing´
/// ´test:unit:proof-outgoing´
#[test]
fn proof_outgoing() {
    #[rustfmt::skip]
    let changes: [Change; 19] = [
        ("OtherRows", |v| v.truncate(1)),
        ("OtherRows", |v| v.push(row("c", "1/524288", "1/524288"))),
        ("OtherPersons", |v| v.swap(0, 1)),
        ("OtherPersons", |v| { v[0].actor = actor("b"); v[1].actor = actor("a"); }),
        ("OtherPersons", |v| v[1].actor = actor("c")),
        ("OtherNumbers", |v| v[0].point.number = number("1@21")),
        ("OtherNumbers", |v| v[0].range.lower = number("1@22")),
        ("OtherNumbers", |v| v[0].range.lower = number("1@21")),
        ("OtherNumbers", |v| v[0].range.upper = number("1/1572864")),
        ("OtherNumbers", |v| v[0].range.upper = number("1@21")),
        ("OtherNumbers", |v| v[1].point.number = number("9@22")),
        ("OtherNumbers", |v| v[1].range.lower = number("7@22")),
        ("OtherNumbers", |v| v[1].range.upper = number("9@22")),
        ("OtherSubjects", |v| v[1].point.quantity = Count),
        ("OtherSubjects", |v| v[1].point.boundary = s()),
        ("OtherSubjects", |v| v[1].point.vintage = s()),
        ("OtherSubjects", |v| v[1].range.quantity = Count),
        ("OtherSubjects", |v| v[1].range.boundary = s()),
        ("OtherSubjects", |v| v[1].range.vintage = s()),
    ];
    let keys = people();
    let actors = [&keys[0], &keys[1]];
    let written = || vec![row("a", "1/1048576", "1/3145728 3/5242880"), row("b", "1/524288", "1/524288")];
    let ends = "281474810967569/281474976710656 281474810967575/281474976710656";
    let other = Image::Trial(vec![row("a", "1", "1"), row("b", "2097151/2097152", ends)]);
    let send = |pass: &Accepted, image: &Image, [hulls, q]: [&str; 2], want| {
        let call = |a: &mut Account| {
            forward::outgoing(
                a,
                &t(),
                &actors,
                (&number(q), &super::earlier_margin()),
                &pairs(hulls),
                pass,
                image,
            )
        };
        answers((Evaluate, Verification), call, want);
    };
    let wide = ["0 1@18, 0 1@18", "5/12"];
    let mut runs = Runs::default();
    runs.row("PointAndImage", || {
        let call = |a: &mut Account| forward::trial(a, &t(), &actors, &together());
        answers((Evaluate, Production), call, Ok(Image::Trial(written())));
    });
    runs.row("Unchanged", || send(&together(), &Image::Trial(written()), wide, Ok(())));
    runs.row("Unchanged", || send(&first(), &other, ["1, 1048575@20 1", "1"], Ok(())));
    runs.row("OtherTag", || send(&together(), &Image::Unique, wide, Err("Identity")));
    for (i, (name, change)) in changes.into_iter().enumerate() {
        runs.row(&format!("{name}, line {i}"), || {
            let mut list = written();
            change(&mut list);
            send(&together(), &Image::Trial(list), wide, Err("Identity"));
        });
    }
    for (i, range) in [
        (0, "1/15728640 7/7864320"),
        (0, "0 1@20"),
        (1, "1/786432 7/3145728"),
        (1, "5/3145728 1@19"),
    ] {
        runs.row(&format!("OtherRanges {range}"), || {
            let mut pass = together();
            pass.ranges[i] = interval(range);
            send(&pass, &Image::Trial(written()), wide, Err("OtherRecovery"));
        });
    }
    runs.finish();
}

/// The six conditions in steps of 2⁻⁶⁴. The standing of B lies strictly between S and S+1, and c/(1−c) is 13/17 at this fence
/// (´lem:pnnum:residual-bound´).
fn door(pass: &Accepted) {
    const S: u128 = 17_306_166_292_301_445_030;
    let one = interval("1");
    assert_eq!(
        (&pass.point.as_ref().unwrap()[0], &pass.image[0], &pass.ranges[0]),
        (&one.lower, &one, &one)
    );
    let (point, image, range) = (&pass.point.as_ref().unwrap()[1], &pass.image[1], &pass.ranges[1]);
    ascending(&["9/10", &point.0, "1"]);
    let point = steps(point, 64);
    let [left, right] = [&image.lower, &image.upper].map(|end| steps(end, 48) << 16);
    assert!(left <= right && right - left <= 1 << 21, "{pass:?}");
    assert!(500 * left.saturating_sub(S + 1) <= point.saturating_sub(S), "{pass:?}");
    assert!(500 * S.saturating_sub(right) <= (S + 1).saturating_sub(point), "{pass:?}");
    let distance = point.abs_diff(left).max(point.abs_diff(right));
    let [least, most] = [17 * left - 13 * distance, 17 * right + 13 * distance];
    assert!(
        least <= 17 * (S + 1) && 17 * S <= most && most - least <= 17 << 44,
        "{pass:?}"
    );
    for (end, want) in [(&range.lower.0, least), (&range.upper.0, most)] {
        let want = format!("{want}/{}", 17_u128 << 64);
        ascending(&[end, &want, end]);
    }
}

/// `SameEnds` alone takes the q that Own has in the table. Here it is zero.
fn propose(a: &mut Account, name: &str) -> Result<Accepted, Fault> {
    with_map!(forward, name, |map, hulls, q| {
        let q = if name == "Own" { number("0") } else { q };
        forward::propose(a, &map, &hulls, &q)
    })
}

/// Claim: A proposal ends with an image that was tested at its own point, or stops (´verif:pnwidth:first-image´),
/// (´verif:pnwidth:own-image´).
/// Evidence: No point of the hull moves the image of Own or Narrow by a step of 2⁻³², so a search starts at that image and
/// every other machine in the middle. `GoesTo80` needs a correction at 80. In `RootAt80` bases that are kept from 48 never let
/// the range become narrow. `NeverNarrow` comes back to its own point.
/// ´claim:pnwidth:proof-proposal´
/// ´test:unit:proof-proposal´
#[test]
fn proof_proposal() {
    let own = "3/5, 279414489559157@49 279414489559174@49";
    let (start, narrow) = if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
        let ranges = "1, 281474810957397@48 281474810977747@48";
        let image = "1, 562949621935138@49 562949621935150@49";
        ("3/5 2131763379@32", pass("1 4294964767@32", image, ranges))
    } else {
        ("3/5 1/2", first())
    };
    let far = "375299968947541@20 450359962737049@51";
    #[rustfmt::skip]
    let table = [
        ("OwnImage", "Own", Ok(pass(start, own, own))),
        ("FirstImage", "Narrow", Ok(narrow)),
        ("GoesTo80", "Far", Ok(pass(far,
            "805950546409752783137450@51 805950546409752783137451@51, 967140655691703339764940@82 967140655691703339764941@82",
            "1611901092819504850447017@52 1611901092819506282102785@52, 967139887077366577286348@82 967141424306040102243533@82"))),
        ("RootAt80", "FarRoot", Ok(pass(far,
            "805950546409752783137447@51 805950546409752783137454@51, 967140655691703339764940@82 967140655691703339764941@82",
            "805950546409752425223504@51 805950546409753141051397@51, 967139887077363356060876@82 967141424306043323469005@82"))),
        ("NeverNarrow", "Farther", Err("NotNarrow")),
    ];
    let mut runs = Runs::default();
    for (name, map, want) in table {
        runs.row(name, || answers((Evaluate, Production), |a| propose(a, map), want));
    }
    runs.row("Door", || door(&propose(&mut opened(Evaluate, ROOM, ROOM), "Door").unwrap()));
    runs.finish();
}

const RAW48: &str = "210669159587785@48 210669159587793@48";
const RAW80: &str = "904817150705359102808034@80 904817150705359102808043@80";
const OWN144: &str = "16690930412564845270528286036361040754476020@144 16690930412564845270528286036361040754476030@144";

/// The image of each person of Ring at 5/37, 6/37 and 3/37, calculated apart from both sides to thirty decimals.
const POWERS: [&str; 3] = [
    "111096928169934230230344423393",
    "28362356978991940063800449838",
    "152877792417185419164412567035",
];

/// Claim: Each map works without tilt or with the point clamped at the wall (´alg:pnwidth:map-four´).
/// Evidence: The retained amount changes the last bit, and tilted powers move both channels. In `RingPowers` everybody is also
/// reached through somebody else, and with three points a tilt by the wrong person or power moves every image.
/// ´test:unit:wire-raw´
#[test]
fn wire_raw() {
    #[rustfmt::skip]
    let inputs=[
        ("Raw48",48,None,3,RAW48),
        ("Raw80",80,None,4,RAW80),
        ("Raw144",144,None,3,"16690930412564845270528286036361040754476021@144 16690930412564845270528286036361040754476030@144"),
        ("ClampedPowers",48,Some("1 1/2"),10,"209083973615918@48 209083973615932@48"),
        ("SmallWall",48,Some("1@1000 1@1000"),0,""),
    ];
    let mut runs = Runs::default();
    for (name, b, z, j, right) in inputs {
        let point = z.map(points);
        let unit = super::base::halved("1", if j == 10 { 48 } else { b - 1 });
        let d = whole::op(&j.to_string(), '*', &unit);
        let want = (j != 0).then(|| pairs(&format!("{} {}, {right}", whole::op("1", '-', &d), whole::op("1", '+', &d))));
        for half in [Check, Evaluate] {
            if half == Evaluate && b == 144 {
                continue;
            }
            runs.row(&format!("{name} {half:?}"), || {
                let mut a = opened(half, ROOM, ROOM);
                macro_rules! read {
                    ($route:ident,$pass:expr) => {
                        with_map!($route, "Raw", |map, _h, _q| {
                            let mut map = map;
                            let tiny = number("1@1000");
                            if j == 0 {
                                map.wall = &tiny;
                            }
                            ($pass)(&mut a, &map, b, point.as_deref())
                        })
                    };
                }
                let got = match half {
                    Check => read!(probe, probe::raw),
                    Evaluate => read!(forward, |account, map, b, p| forward::raw(account, map, b, p, &mut None)),
                };
                assert_eq!(got.as_ref(), Ok(&want));
            });
        }
    }
    for half in [Check, Evaluate] {
        runs.row(&format!("RingPowers {half:?}"), || {
            let (mut a, point) = (opened(half, ROOM, ROOM), points("5/37 6/37 3/37"));
            let z = Some(point.as_slice());
            let got = match half {
                Check => with_map!(probe, "Ring", |map, _h, _q| probe::raw(&mut a, &map, 80, z)),
                Evaluate => with_map!(forward, "Ring", |map, _h, _q| forward::raw(&mut a, &map, 80, z, &mut None)),
            };
            let got = got.unwrap().expect("a range for everybody");
            assert_eq!(got.len(), POWERS.len());
            for (own, digits) in got.iter().zip(POWERS) {
                let real = whole::op(digits, '/', &format!("1{}", "0".repeat(30)));
                wire::contains([&own.lower.0, &own.upper.0], &real, "1/1099511627776");
            }
        });
    }
    runs.finish();
}

fn anchor(work: u64, storage: u64) -> Reply<Result<Accepted, Fault>> {
    let mut a = opened(Evaluate, storage, work);
    let result = with_map!(forward, "Grid", |map, hulls, _q| forward::constant(&mut a, &map, &hulls));
    a.reply(result)
}

/// Claim: One producer image at 80, no coordinate and no retry (´alg:pnwidth:constant-out´).
/// Evidence: On a larger scale the grid has no acceptable width. A wrong vintage leaves the numbers unchanged.
/// ´test:unit:anchor-out´
#[test]
fn anchor_out() {
    let mut runs = Runs::default();
    let pass = anchor(ROOM, ROOM).result.unwrap();
    let want = pairs(&format!("1, {RAW80}"));
    runs.row("Make80", || {
        assert_eq!((&pass.point, &pass.image, &pass.ranges), (&None, &want, &want));
    });
    runs.row("TooWide", || {
        answers::<Accepted>(
            (Evaluate, Production),
            |a| with_map!(forward, "HugeGrid", |map, hulls, _q| forward::constant(a, &map, &hulls)),
            Err("NotNarrow"),
        );
    });
    runs.row("CountBeforeMap", || {
        for which in [0, 1] {
            answers::<Accepted>(
                (Evaluate, Production),
                |a| {
                    with_map!(forward, "Grid", |map, hulls, _q| {
                        let mut m = map;
                        if which == 0 {
                            m.masses = &m.masses[..1];
                        }
                        forward::constant(a, &m, &hulls[..=usize::from(which == 0)])
                    })
                },
                Err("Identity"),
            );
        }
    });
    runs.row("Outgoing", || {
        let keys = people();
        let image = forward::trial(&mut opened(Evaluate, ROOM, ROOM), &t(), &[&keys[0], &keys[1]], &pass).unwrap();
        let Image::ZeroAnchor(list) = &image else {
            panic!("{image:?}")
        };
        for edit in 0..4 {
            let mut rows = list.clone();
            if edit == 1 {
                rows[1].range.vintage = s();
            }
            if edit == 2 {
                rows[1].range.upper = fraction("1");
            }
            let sent = if edit == 3 { Image::Unique } else { Image::ZeroAnchor(rows) };
            answers(
                (Evaluate, Verification),
                |a| {
                    forward::outgoing(
                        a,
                        &t(),
                        &[&keys[0], &keys[1]],
                        (&fraction("0"), &super::earlier_margin()),
                        &pairs("1, 1/2 1"),
                        &pass,
                        &sent,
                    )
                },
                if edit == 0 { Ok(()) } else { Err("Identity") },
            );
        }
    });
    runs.row("WeightStopped", || {
        let mut work = 0;
        loop {
            let mut a = opened(Evaluate, ROOM, work);
            let stop = with_map!(forward, "Loner", |map, hulls, _q| forward::constant(&mut a, &map, &hulls)).unwrap_err();
            assert_eq!(stop.reason.code(), "limit");
            let FaultKind::ResourceExhausted(event) = stop.kind else {
                panic!("{stop:?}")
            };
            assert_eq!(event.category, Category::Work);
            if stop.place == EXPRESSION && stop.origin == Origin::Backend {
                break;
            }
            let next = charged(&a.reply(()).receipt).work + event.requested;
            assert!(next > work);
            work = next;
        }
        let mut a = opened(Evaluate, ROOM, ROOM);
        let ok = with_map!(forward, "Loner", |map, hulls, _q| forward::constant(&mut a, &map, &hulls)).unwrap();
        let p = &ok.ranges[1];
        ascending(&[
            &p.lower.0,
            "724214292124935920807218093523/1000000000000000000000000000000",
            &p.upper.0,
        ]);
    });
    runs.finish();
}

fn claim_grid(name: &str, text: &str, storage: u64, work: u64) -> Reply<Shown<Proved>> {
    with_map!(probe, name, |map, hulls, _q| {
        let claims = pairs(text);
        let names = people();
        let given = names
            .iter()
            .zip(&claims)
            .map(|(actor, image)| Claim { actor, image })
            .collect::<Vec<_>>();
        probe::prove(opened(Check, storage, work), &t(), &map, &hulls, None, &given)
    })
}

fn claim_counts(runs: &mut Runs) {
    for (name, mode) in [
        ("CountBeforeMap", 0),
        ("CountBeforeMap", 1),
        ("CountBeforeMap", 2),
        ("MissingClaim", 3),
        ("MissingClaim", 4),
        ("MissingClaim", 5),
    ] {
        runs.row(name, || {
            with_map!(probe, if mode < 3 { "Grid" } else { "FourDoor" }, |map, hulls, q| {
                let (mut map, mut hulls) = (map, hulls);
                if mode == 0 {
                    hulls.pop();
                }
                if mode == 1 {
                    map.masses = &map.masses[..1];
                }
                let people = people();
                let ranges = pairs("0 2, 0 2, 0 2");
                let mut claims = people
                    .iter()
                    .zip(&ranges)
                    .map(|(actor, image)| Claim { actor, image })
                    .collect::<Vec<_>>();
                claims.truncate([2, 2, 3, 1, 1, 2][mode]);
                let z = points(if mode == 5 { "1" } else { "1 19/20" });
                let r = probe::prove(
                    opened(Check, ROOM, ROOM),
                    &t(),
                    &map,
                    &hulls,
                    (mode >= 4).then_some((&q, &z[..], &super::declared_margin())),
                    &claims,
                );
                let (_, Err(Conclusion::NotEstablished { fault: f })) = r.result else {
                    panic!("{:?}", r.result)
                };
                assert_eq!(
                    f,
                    Fault {
                        phase: Verification,
                        ..stop(&r.receipt, FaultKind::BackendFailure, AT, Reason::IDENTITY, Origin::Backend)
                    }
                );
            });
        });
    }
}

/// Claim: Published ends give the answer even after later comparisons (´alg:pnwidth:constant-in´).
/// Evidence: A singleton stays open, each wider range first fits a different pass and every position can fail alone.
/// ´test:unit:anchor-in´
#[test]
fn anchor_in() {
    let mut runs = Runs::default();
    let around = |bits| {
        let d = super::base::halved("1", bits);
        format!("{} {}", whole::op("241/322", '-', &d), whole::op("241/322", '+', &d))
    };
    claim_counts(&mut runs);
    let grid = |name: &str, claim: &str| claim_grid(name, claim, ROOM, ROOM);
    let own = |range: &str| pairs(&format!("1, {range}"));
    #[rustfmt::skip]
    let table=[
        ("HullAlone","1/2 1".to_owned(),"1/2 1","1/2 1"),
        ("HullAlone","-1 2".to_owned(),"1/2 1","1/2 1"),
        ("At48",around(30),RAW48,""),
        ("At80",around(60),RAW80,""),
        ("At144",around(108),OWN144,""),
        ("TouchesOwnEnd",RAW48.to_owned(),RAW48,RAW48),
    ];
    for (row, b, p, range) in table {
        runs.row(row, || {
            assert_eq!(
                grid("Grid", &format!("0 2, {b}")).result,
                (
                    vec![],
                    Ok(Proved {
                        ranges: own(if range.is_empty() { &b } else { range }),
                        pairs: own(p)
                    })
                )
            );
        });
    }
    #[rustfmt::skip]
    let faults=[
        ("ExactOpen","Grid","0 2, 241/322",1,OWN144,[I,I]),
        ("TouchesOwnEnd","Grid","0 2, 1/2 16690930412564845270528286036361040754476020@144",1,OWN144,[P,I]),
        ("WrongSide","Grid","0 2, 1/2 7/10",1,RAW48,[P,F]),
        ("WrongSide","Grid","0 2, 3/4 1",1,RAW48,[F,P]),
        ("FalseEach","Ring","0 1/10, 0 6/37, 3/37 6/37",0,"64973677745949@49 129947355491907@50",[P,F]),
        ("FalseEach","Ring","3/37 6/37, 0 1/40, 3/37 6/37",1,"140797107726819@52 70398553863415@51",[P,F]),
        ("FalseEach","Ring","3/37 6/37, 0 6/37, 0 1/10",2,"168850666785171@50 168850666785183@50",[P,F]),
    ];
    for (row, name, text, i, proof, marks) in faults {
        runs.row(row, || {
            let reply = grid(name, text);
            assert_eq!(
                reply.result,
                last(&reply.receipt, (i, text.split(", ").nth(i).unwrap(), proof), &marks)
            );
        });
    }

    runs.row("LastUnits", || {
        let text = format!("0 2, {}", around(60));
        let check = |space, work| claim_grid("Grid", &text, space, work);
        let full = check(ROOM, ROOM);
        let Usage { storage, work, .. } = charged(&full.receipt);
        assert_eq!(check(ROOM, work).result, full.result);
        for (space, left) in [(ROOM, work - 1), (storage - 1, ROOM)] {
            let (_, Err(Conclusion::NotEstablished { fault: f })) = check(space, left).result else {
                panic!()
            };
            assert_eq!(f.reason.code(), "limit");
            if left == ROOM {
                assert_eq!(f.place, ACCOUNT);
            } else {
                let FaultKind::ResourceExhausted(d) = f.kind else { panic!() };
                assert_eq!(f.spent.work + d.requested, work + OPENING.work);
            }
        }
        let ask = |space, work| anchor(work, space);
        let want = anchor(ROOM, ROOM).result.unwrap();
        spread::limits(&ask, &want, AT);
    });
    runs.finish();
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod hints;
