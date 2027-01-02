//! Whole epochs with a Trial (´conv:pnwidth:trial-join´): records by hand for Check, and for Evaluate the causes alone. A
//! standing is one number or two ends with a colon between them, as in `amounts`. The numbers of a record are written as in
//! `prove`, with a space between two ends.
use super::super::account::Receipt;
use super::*;
use crate::epoch::reason::Reason;
use Operation::{Check, Evaluate};
use Verdict::{Fail, Indecisive, Pass};
use amounts::Numbers;
use assessment::aggregate;
use door_books::kept;
use inputs::{actor, gross, input};
use large::{person, reached};
use nrz_cas::{Rational, limits::Budget};
use opinion_inputs::{member, opinion};
use registrations::Row;

/// A question mark behind a comparison leaves it open, and without one it fails. Below stand the causes for Evaluate, with
/// the marks of safety for everybody, of the threshold of the door for everybody and of the door.
#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    Row::new("OpenDoor", "–", "O", "present.policy", &[None], "29/10:3 ≥ 117/40 ?", "door"),
    Row::new("SharpDoorFails", "–", "O", "present.policy", &[None], "11793/4000:2359/800 ≥ 2949/1000", "door"),
    Row::new("AlmostThere", "–", "O", "present.policy", &[None], "2933/1000:741/250 ≥ 5867/2000 ?", "door"),
    Row::new("ZeroTiltPasses", "–", "OK", "", &[None], "–", ""),
    Row::new("BelowTheWall", "–", "S(B)", "present.wall", &[None], "B: 53/800:63/800 ≥ 3/37", "safety"),
    Row::new("AcrossTheWall", "–", "S(B)", "present.wall", &[None], "B: 1/20:1/10 ≥ 3/37 ?", "safety"),
    Row::new("MiddlePersonOpen", "–", "S(B)", "present.wall", &[None], "B: 1/20:13/100 ≥ 3/37 ?", "safety"),
    Row::new("FalseClaimForA", "–", "E(A)", "record.image", &[Some(0)], "A: 11/10 ≤ 1:1", "support"),
    Row::new("ExchangedRanges", "–", "E(B)", "record.image", &[Some(1)], "–", "support"),
    Row::new("FalseClaimForB", "–", "E(B)", "record.image", &[Some(1)], "B: 9/10:1 ≤ 0", "support"),
    Row::new("WholeHulls", "–", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    Row::new("DoorPasses", "OK", "OK", "", &[None], "++ +! +", ""),
    Row::new("DoorStaysOpen", "rejects O", "–", "", &[None], "++ +! ?", ""),
    Row::new("OnlySafetyFails", "rejects S(B)", "–", "", &[None], "+! +! +", ""),
    Row::new("EveryGateFails", "rejects K, P, S(A), S(B), O", "–", "", &[None], "!! !! !", ""),
];

/// Name, wall and numeraire, then for each person the acts and the gross, debit, balance, rate and emission, and the totals.
type Epoch = (
    &'static str,
    [&'static str; 2],
    &'static [(&'static str, &'static str, [&'static str; 5])],
    [&'static str; 4],
);
#[rustfmt::skip]
const EPOCHS: &[Epoch] = &[
    ("Door", ["3/37", "1"], &[("A", "a c", ["80/37", "6/37", "2", "1", "1"]), ("B", "b", ["363/370", "3/37", "9/10", "9/10", "1"])], ["1163/370", "3", "9/37", "29/10"]),
    ("Doubled", ["3/37", "2"], &[("A", "a c", ["160/37", "12/37", "4", "1", "1"]), ("B", "b", ["363/185", "6/37", "9/5", "9/10", "1"])], ["1163/185", "3", "18/37", "29/5"]),
    ("Poor", ["3/37", "1"], &[("A", "a c", ["67/185", "6/37", "1/5", "1/10", "1"]), ("B", "b", ["97/740", "3/37", "1/20", "1/20", "37/60"])], ["73/148", "3", "9/37", "1/4"]),
    ("Crowded", ["1/10", "2"], &[("A", "a c", ["16/25", "2/5", "6/25", "3/50", "3/5"]), ("B", "b", ["39/100", "1/5", "19/100", "19/200", "19/20"])], ["103/100", "3", "3/5", "43/100"]),
    // C writes on A and A on B.
    ("Chain", ["3/37", "1"], &[("A", "a d", ["781/1850", "6/37", "13/50", "13/100", "1"]), ("B", "b", ["97/740", "3/37", "1/20", "1/20", "37/60"]), ("C", "c e", ["67/185", "6/37", "1/5", "1/10", "1"])], ["3387/3700", "5", "15/37", "51/100"]),
];

/// Name, epoch, policy and capacity, the support, the standings, and for each person the point, the claim and the range that
/// Check finds itself. Without them the image is Unique. Evaluate gets no record, and its rates stand for the standings.
type Case = (
    &'static str,
    &'static str,
    [&'static str; 2],
    [&'static str; 2],
    &'static [&'static str],
    &'static [[&'static str; 3]],
);
const ONE: [&str; 3] = ["1"; 3];
const TENTH: [&str; 3] = ["1/10"; 3];
const HULL: [&str; 3] = ["9/10", "9/10 1", "9/10 1"];
const SHARP: [&str; 3] = [
    "1897/2000",
    "2371/2500 4743/5000",
    "948516719073189367682848371971/1000000000000000000000000000000",
];
const NO_RECORD: [&str; 2] = ["0", "0"];
#[rustfmt::skip]
const CASES: &[Case] = &[
    ("OpenDoor", "Door", ["39/40", "4"], ["0", "3/4"], &["1", "9/10:1"], &[ONE, HULL]),
    ("SharpDoorFails", "Door", ["983/1000", "4"], ["0", "3/4"], &["1", "3793/4000:759/800"], &[ONE, SHARP]),
    ("AlmostThere", "Doubled", ["5867/6000", "4"], ["0", "3/4"], &["1", "933/1000:241/250"], &[["1", "1 101/100", "1"], [SHARP[0],"237/250 949/1000",SHARP[2]]]),
    ("ZeroTiltPasses", "Door", ["983/1000", "4"], ["0", "4"], &["1", "949/1000:19/20"], &[]),
    ("BelowTheWall", "Poor", ["3/37", "4"], ["0", "3/4"], &["1/10", "53/800:63/800"], &[TENTH, ["29/400", "7/100 3/40", "72734837019406367512058498034/1000000000000000000000000000000"]]),
    ("AcrossTheWall", "Poor", ["3/37", "4"], ["0", "5/12"], &["1/10", "1/20:1/10"], &[TENTH, ["1/20", "1/20 1/10", "1/20 1/10"]]),
    ("MiddlePersonOpen", "Chain", ["3/37", "5"], ["0", "3/4"], &["1/10:13/100", "1/20:13/100", "1/10"], &[["13/100", "1/10 13/100", "1/10 13/100"], ["1/20", "1/20 13/100", "1/20 13/100"], TENTH]),
    // A refused image shows nobody's standing.
    ("FalseClaimForA", "Door", ["1/2", "4"], ["0", "1"], &["1", "9/10:1"], &[["1", "11/10 6/5", "1"], HULL]),
    ("ExchangedRanges", "Door", ["39/40", "4"], ["0", "3/4"], &["1", "9/10:1"], &[["1", "9/10 1", "1"], ["9/10", "1", "237/250 949/1000"]]),
    ("FalseClaimForB", "Door", ["39/40", "2"], ["0", "1"], &["1", "9/10:1"], &[ONE, ["9/10", "0", "9/10 1"]]),
    ("WholeHulls", "Door", ["39/40", "2"], ["0", "1"], &["1", "9/10:1"], &[ONE, HULL]),
    // Only Check knows its range of B here.
    ("StillOpen", "Crowded", ["1/20", "2"], ["0", "1"], &["3/50", "3/50:19/200"], &[["3/50"; 3], ["9/100", "3/50 9236235683826124459010717215059043448316874831277/100000000000000000000000000000000000000000000000000", ""]]),
    ("DoorPasses", "Doubled", ["39/40", "3"], NO_RECORD, &["1", "9/10"], &[]),
    // One third of 2+s, where s is the first number of `standing`.
    ("DoorStaysOpen", "Doubled", ["589703346951844985727985411019/600000000000000000000000000000", "4"], NO_RECORD, &["1", "9/10"], &[]),
    ("OnlySafetyFails", "Poor", ["3/37", "4"], NO_RECORD, &["1/10", "1/20"], &[]),
    ("EveryGateFails", "Crowded", ["1/20", "2"], NO_RECORD, &["3/50", "19/200"], &[]),
];

fn find(id: &str) -> Option<&'static Case> {
    CASES.iter().find(|case| case.0 == id)
}

/// The name of the epoch whose books a row has.
pub(super) fn epoch(id: &str) -> Option<&'static str> {
    find(id).map(|case| case.1)
}

fn terms(name: &str) -> &'static Epoch {
    EPOCHS.iter().find(|epoch| epoch.0 == name).expect("an epoch of the table")
}

pub(super) fn wall(id: &str) -> Option<&'static str> {
    epoch(id).map(|name| terms(name).1[0])
}

pub(super) fn support(id: &str) -> Option<[&'static str; 2]> {
    find(id).map(|case| case.3)
}

/// One exact operation on small numbers. It asks neither of the two calls.
pub(super) fn op(left: &str, sign: char, right: &str) -> String {
    let mut budget = Budget::new(reference::bounds()).unwrap();
    let [x, y] = [left, right].map(|text| Rational::parse(text, &mut budget).unwrap());
    let result = match sign {
        '+' => x.add(&y, &mut budget),
        '-' => x.sub(&y, &mut budget),
        '*' => x.mul(&y, &mut budget),
        _ => x.div(&y, &mut budget),
    };
    result.unwrap().exact_string(&mut budget).unwrap()
}

pub(super) fn less(left: &str, right: &str) -> bool {
    op(left, '-', right).starts_with('-')
}

pub(super) fn ends(text: &str) -> [&str; 2] {
    text.split_once(':').map_or([text; 2], |(lower, upper)| [lower, upper])
}

/// Whether left ≤ right holds for every two numbers of the ranges, for none or only for some (´alg:pnwidth:contain´).
pub(super) fn at_most(left: &str, right: &str) -> Verdict {
    let [[least, most], [lower, upper]] = [left, right].map(ends);
    if !less(lower, most) {
        Pass
    } else if less(upper, least) {
        Fail
    } else {
        Indecisive
    }
}

/// Both ends of kx+y, or one number if they are equal.
pub(super) fn line(x: &str, k: &str, y: &str) -> String {
    let [lower, upper] = [0, 1].map(|end| op(&op(ends(x)[end], '*', k), '+', ends(y)[end]));
    if lower == upper { lower } else { format!("{lower}:{upper}") }
}

/// These books with the standings that an image gives. What follows from them is calculated exactly
/// (´alg:pnwidth:write´), and benchmarks by hand stay.
pub(super) fn recover(mut data: Numbers, standings: &[&str], [wall, numeraire]: [&str; 2]) -> Numbers {
    let floor = if less(data.policy, wall) { wall } else { data.policy };
    let price = op(data.people[1].books[2], '/', data.people[1].books[1]);
    let count = data.totals[1];
    let mut sum = "0".to_owned();
    for (person, rate) in data.people.iter_mut().zip(standings) {
        let [_, acts, debit, balance] = person.books;
        let units = op(numeraire, '*', acts);
        let level = |limit: &str| kept(line(limit, &units, debit));
        if person.amounts == [""; 3] {
            person.amounts = [debit, level(wall), level(floor)];
        }
        person.standing[1] = kept(line(rate, numeraire, "0"));
        person.passes =
            [("0", balance), (price.as_str(), balance), (wall, *rate), (floor, *rate)].map(|(x, y)| at_most(x, y) == Pass);
        sum = line(rate, acts, &sum);
    }
    let people = &data.people;
    let stamp = |who: &str| standings[people.iter().position(|person| person.who == who).unwrap()];
    let stamps = data
        .stamps
        .iter()
        .map(|&(act, who, _)| (act, who, kept(stamp(who).to_owned())));
    data.stamps = stamps.collect::<Vec<_>>().leak();
    let mean = line(&sum, &format!("1/{count}"), "0");
    let room = line(floor, &format!("-{count}"), &sum);
    data.door = [sum, mean, room, line(floor, count, "0")].map(kept);
    data.slack = kept(op(data.capacity, '-', count));
    data
}

pub(super) fn books(name: &str, [policy, capacity]: [&'static str; 2], standings: &[&str]) -> Numbers {
    let &(_, wall_and_unit, people, totals) = terms(name);
    let count = |acts: &str| if acts.contains(' ') { "2" } else { "1" };
    let persons = people.iter().map(|&(who, acts, [gross, debit, balance, rate, emission])| {
        person(who, [gross, count(acts), debit, balance], [rate, "", emission])
    });
    let mut stamps: Vec<_> = people
        .iter()
        .flat_map(|&(who, acts, _)| acts.split(' ').map(move |act| (act, who, "")))
        .collect();
    stamps.sort_unstable();
    let data = Numbers {
        capacity,
        ..reached(persons.collect(), totals, stamps.leak(), policy)
    };
    recover(data, standings, wall_and_unit)
}

pub(super) fn numbers(id: &str) -> Option<Numbers> {
    let &(_, name, limits, _, standings, _) = find(id)?;
    let next_price = if id == "DoorPasses" { "9/37" } else { "3/37" };
    Some(Numbers {
        next_price,
        ..books(name, limits, standings)
    })
}

/// B stands before A in F, and C behind B.
pub(super) fn edit(id: &str, c: &mut Causes) {
    let (Some(data), Some(name)) = (numbers(id), epoch(id)) else {
        return;
    };
    let [wall, numeraire] = terms(name).1;
    if name == "Crowded" {
        for (coordinate, n) in member(c, "c").mandatory.iter_mut().zip(["1/4", "1/25"]) {
            coordinate.value.number = fraction(n);
        }
    } else if name == "Chain" {
        opinion(c, "d", "A", "PB", "1", "1");
        opinion(c, "e", "C", "PA", "1", "1");
    }
    c.entering.gross = data.people.iter().map(|person| gross(person.who, person.books[0])).collect();
    c.entering.gross.rotate_left(1);
    c.present.policy.number = fraction(data.policy);
    c.present.capacity.number = fraction(data.capacity);
    c.present.wall.number = fraction(wall);
    c.present.numeraire.number = fraction(numeraire);
    c.controller.next_numeraire.number = fraction(if id == "DoorPasses" { "3" } else { numeraire });
    supplied(c).number = fraction(assessment::price(id));
}

/// The image of a record by hand.
pub(super) fn image(id: &str) -> Image {
    match id {
        "ZeroTiltPasses" => return Image::ZeroAnchor(vec![rows::zero_row("A", "1"), rows::zero_row("B", "949/1000 19/20")]),
        "TrialFirst" | "TrialRoot" | "NoAttempt" => return Image::Trial(rows::trial()),
        _ if wire::anchored(id) => return wire::hand(&amounts::numbers(id)),
        _ => {}
    }
    let Some(case) = find(id).filter(|case| !case.5.is_empty()) else {
        return Image::Unique;
    };
    let people = terms(case.1).2.iter().zip(case.5);
    Image::Trial(
        people
            .map(|(person, claim)| rows::row(person.0, claim[0], claim[1]))
            .collect(),
    )
}

/// Both comparisons of a person, with the claim around the range that Check finds (´conv:pnwidth:box´).
pub(super) fn within(row: &TrialRow, own: &RangeSupport) -> Vec<Comparison> {
    comparisons(&row.actor, &row.range, own)
}

pub(super) fn comparisons(who: &Key, claim: &RangeSupport, own: &RangeSupport) -> Vec<Comparison> {
    let found = format!("{}:{}", own.lower.0, own.upper.0);
    let compare = |left: &str, right: &str| {
        Comparison::Tested(Tested {
            subject: Some(who.clone()),
            left: aggregate(left),
            relation: Relation::LessEqual,
            right: aggregate(right),
            verdict: at_most(left, right),
        })
    };
    vec![compare(&claim.lower.0, &found), compare(&found, &claim.upper.0)]
}

/// The same for everybody in a record by hand. The ranges that Check finds itself come from its findings, if there are any.
pub(super) fn proofs(id: &str, findings: &[Finding]) -> Vec<Vec<Comparison>> {
    if id == "ZeroTiltPasses" {
        let own = own(findings);
        wire::contains([&own.lower.0, &own.upper.0], "1529/1610", "1/1099511627776");
        return vec![
            within(&rows::row("A", "1", "1"), &rows::row("A", "1", "1").range),
            within(&rows::row("B", "1", "949/1000 19/20"), &own),
        ];
    }
    let rows = match image(id) {
        Image::ZeroAnchor(claims) if !findings.is_empty() => {
            return wire::proofs(id, &amounts::numbers(id), &claims, findings);
        }
        Image::Trial(rows) => rows,
        _ => return vec![],
    };
    let Some(case) = find(id) else {
        // These claims are the hulls, which prove them.
        return rows.iter().map(|row| within(row, &row.range)).collect();
    };
    rows.iter()
        .zip(case.5)
        .map(|(row, claim)| {
            if id == "ExchangedRanges" && claim[0] == "9/10" {
                let range = own(findings);
                let (low, high) = claim[2].split_once(' ').unwrap();
                assert!(!less(&range.lower.0, low) && !less(high, &range.upper.0));
                within(row, &range)
            } else if claim[2].len() > 45 {
                let range = own(findings);
                let fixed = op(claim[2], '+', "0");
                wire::contains([&range.lower.0, &range.upper.0], &fixed, "1/1099511627776");
                within(row, &range)
            } else {
                within(row, &fence::dated(trial::interval(claim[2])))
            }
        })
        .collect()
}

fn mark(comparison: &Comparison) -> char {
    let Comparison::Tested(test) = comparison else {
        panic!("{comparison:?}")
    };
    match test.verdict {
        Pass => '+',
        Fail => '!',
        Indecisive => '?',
    }
}

pub(super) fn marks(judged: &Admission) -> String {
    let safety: String = judged.safety.iter().map(|person| mark(&person.comparison)).collect();
    let floor: String = judged.thresholds.iter().map(|person| mark(&person.door)).collect();
    format!("{safety} {floor} {}", mark(&judged.door))
}

/// The standing of B lies between these two numbers, one unit of the last of 30 decimals apart. Behind them stands a bound
/// for the slope of the image of B (´verif:pnwidth:trial-door´).
pub(super) fn standing(id: &str) -> ([String; 2], &'static str) {
    let (digits, slope) = match write::base_id(id) {
        "Down" | "Short" | "Reach" => ("972554050141916396065199016004", "1/400"),
        "TrialRoot" => ("913782085814708900864236545104", "1/400"),
        "Poor" => ("72734837019406367512058498034", "0"),
        "Crowded" => ("92362356838261244590107172150", "0"),
        "DownInverse" => ("918598336746144599115161949206", "1/400"),
        "FloorInverse" => ("929115892667387983152609879405", "1/400"),
        _ => ("948516734759224928639927055095", "1/400"),
    };
    let unit = format!("1/1{}", "0".repeat(30));
    let least = op(digits, '*', &unit);
    let most = op(&least, '+', &unit);
    ([least, most], slope)
}

/// Whether the true image of B at this point can lie between these ends.
pub(super) fn holds(id: &str, point: &str, lower: &str, upper: &str) -> bool {
    let ([least, most], slope) = standing(id);
    let moved = |from: &str, to: &str| {
        if less(from, to) {
            op(slope, '*', &op(to, '-', from))
        } else {
            "0".to_owned()
        }
    };
    let highest = op(&most, '+', &moved(&least, point));
    let lowest = op(&least, '-', &moved(point, &most));
    !less(&highest, lower) && !less(upper, &lowest)
}

/// What a reader has to recover for B from this Trial and this end of the fence (´lem:pnnum:residual-bound´). The point is
/// free, so the Trial meets its bounds first.
pub(super) fn range_of_b(id: &str, data: &Numbers, image: &[TrialRow], fence: &str) -> String {
    let [first, second] = [0, 1].map(|i| data.people[i].standing[0]);
    let [least, greatest] = outward_books::ends(id, "B", second);
    let [_, TrialRow { point, range, .. }] = image else {
        panic!("{image:?}")
    };
    let (point, lower, upper) = (&point.number.0, &range.lower.0, &range.upper.0);
    let written = [
        rows::row("A", first, first),
        rows::row("B", point, &format!("{lower} {upper}")),
    ];
    assert_eq!(image, written);
    for number in [point, lower, upper] {
        assert!(!less(number, least) && !less(greatest, number), "{image:?}");
    }
    assert!(!less(upper, lower) && holds(id, point, lower, upper), "{image:?}");

    let distance = |end: &str| op(end, '-', point).trim_start_matches('-').to_owned();
    let (below, above) = (distance(lower), distance(upper));
    let farthest = if less(&below, &above) { above } else { below };
    let ratio = op(fence, '*', "4/5");
    let widening = op(&op(&ratio, '*', &farthest), '/', &op("1", '-', &ratio));
    let (from, to) = (op(lower, '-', &widening), op(upper, '+', &widening));
    let from = if less(&from, least) { least } else { from.as_str() };
    let to = if less(greatest, &to) { greatest } else { to.as_str() };
    let ([before, after], _) = standing(id);
    // It holds the standing and is at most 1/2²⁰ wide (´alg:pnwidth:goal´).
    assert!(!less(&after, from) && !less(to, &before), "{from}:{to}");
    assert!(!less("1/1048576", &op(to, '-', from)), "{from}:{to}");
    if from == to { from.to_owned() } else { format!("{from}:{to}") }
}

/// Both Trial claims on the delivered record. A is fixed, B must contain the image at the supplied point.
pub(super) fn trial_proofs(id: &str, data: &Numbers, image: &[TrialRow], findings: &[Finding]) -> Vec<Vec<Comparison>> {
    let mine = own(findings);
    let point = &image[1].point.number.0;
    assert!(holds(id, point, &mine.lower.0, &mine.upper.0), "{mine:?}");
    let [least, greatest] = outward_books::ends(id, "B", data.people[1].standing[0]);
    // When the hull itself proves the claim Check must present both hull ends.
    if [image[1].range.lower.0.as_str(), image[1].range.upper.0.as_str()] == [least, greatest] {
        assert_eq!(mine, image[1].range);
    } else {
        assert!(!less("1/1099511627776", &op(&mine.upper.0, '-', &mine.lower.0)));
    }
    vec![within(&image[0], &image[0].range), within(&image[1], &mine)]
}

/// The receipt of a call that has reserved its scratch only once (´alg:pnwidth:reserve´).
fn reserved_once(c: &Causes, receipt: &Receipt, half: Operation) {
    verdict::receipt(c, receipt, half);
    assert!(receipt.usage.storage < 2 * fence::SCRATCH, "{:?}", receipt.usage);
}

/// The range that Check has found for the last person whose image it shows.
pub(super) fn own(findings: &[Finding]) -> RangeSupport {
    let last = findings.iter().rfind(|finding| finding.part == Part::Equilibrium);
    let evidence = last.and_then(|finding| finding.evidence.first());
    let Some(Comparison::Tested(Tested {
        right: Support::Range(found),
        ..
    })) = evidence
    else {
        panic!("{last:?}")
    };
    (**found).clone()
}

/// Evaluate at rung one, and Check on the record that it delivers (´verif:pnwidth:trial-door´). Both answers are compared
/// whole. What a free point leaves open follows from the Trial in the answer.
pub(super) fn produce(row: &Row, c: &Causes) {
    let reply = evaluate::run(c, write_limits::room(row.id, Evaluate));
    compare_evaluation(row, c, &reply);
}

pub(super) fn compare_evaluation(row: &Row, c: &Causes, reply: &Reply<Evaluation>) {
    let id = row.id;
    let Reply { result, receipt } = reply;
    let result = result.clone();
    reserved_once(c, receipt, Evaluate);
    let (Evaluation::Rejected { assessment: found }
    | Evaluation::Undelivered { assessment: found, .. }
    | Evaluation::Delivered { assessment: found, .. }) = &result
    else {
        panic!("{result:?}")
    };
    let AfterSolvency::Judged(found) = &found.admission else {
        panic!("{found:?}")
    };
    let Some(Support::Range(published)) = write::fresh(id, Evaluate) else {
        panic!("no fence of {id}")
    };
    let fence = [published.lower.0.as_str(), published.upper.0.as_str()];
    let given = amounts::numbers(id);
    let present = [&c.present.wall, &c.present.numeraire].map(|value| value.number.0.as_str());
    let (data, trial) = match &found.solution.image {
        Image::Trial(image) if write::positive(id) => {
            let second = range_of_b(id, &given, image, fence[1]);
            let first = given.people[0].standing[0];
            (recover(given, &[first, &second], present), Some(fence[1]))
        }
        Image::ZeroAnchor(claims) if !write::positive(id) => {
            let rates = wire::verified(id, &given, claims, None);
            let rates = rates.iter().map(String::as_str).collect::<Vec<_>>();
            (recover(given, &rates, present), None)
        }
        image => panic!("{id} {image:?}"),
    };
    let mut want = assessment::filled(id, &data, trial);
    let AfterSolvency::Judged(judged) = &mut want.admission else {
        unreachable!()
    };
    judged.solution.image = found.solution.image.clone();
    // The operand of these two is the wrong image that Check finds (´verif:pnwidth:order´).
    let marked = match id {
        "TrialFirst" => "++ +! +",
        "TrialRoot" => "++ +! !",
        _ => row.operand,
    };
    if marked != "–" && trial.is_some() {
        assert_eq!(marks(judged), marked);
    }
    assert_eq!(result, registrations::answer(id, c, want), "{id} Evaluate");

    let Evaluation::Delivered { record: out, .. } = &result else {
        return;
    };
    let Reply { result, receipt } = check::run(c, out, AMPLE);
    reserved_once(c, &receipt, Check);
    let proofs = match &out.image {
        Image::ZeroAnchor(claims) => wire::proofs(id, &data, claims, &result.findings),
        Image::Trial(image) => trial_proofs(id, &data, image, &result.findings),
        Image::Unique => unreachable!(),
    };
    assert!(
        proofs.iter().flatten().all(|comparison| mark(comparison) == '+'),
        "{proofs:?}"
    );
    let want = replay::complete(id, &data, fence, &proofs);
    assert_eq!((result.reached, &result.conclusion), (want.reached, &want.conclusion));
    registrations::compare_prefix(c, &result.findings, &want.findings);
}

/// The claim of B ends inside every range that Check can find, and the last one is at most 1/2¹³⁸ wide.
fn still_open() {
    let (c, r) = input("StillOpen");
    let Reply { result, receipt } = check::run(&c, &r, AMPLE);
    reserved_once(&c, &receipt, Check);
    let Image::Trial(claims) = &r.image else { unreachable!() };
    let mine = own(&result.findings);
    let (lower, upper, end) = (&mine.lower.0, &mine.upper.0, &claims[1].range.upper.0);
    let finest = format!("1/{}", base::power(138));
    assert!(
        less(lower, end) && less(end, upper) && !less(&finest, &op(upper, '-', lower)),
        "{mine:?}"
    );
    let mut want = replay::before_stop("StillOpen");
    want.push(Finding {
        subject: Some(actor("B")),
        state: FindingState::Unresolved,
        reason: Some(Reason::PRECISION),
        ..replay::closed(Part::Equilibrium, "Epoch.trial", None, within(&claims[1], &mine))
    });
    registrations::compare_prefix(&c, &result.findings, &want);
    let fault = fence::exhausted(&receipt, replay::place("Epoch.trial", None));
    assert_eq!(
        (result.reached, result.conclusion),
        (Part::Equilibrium, Conclusion::NotEstablished { fault })
    );
}

/// Claim: Only what the record publishes passes a gate, and only with the whole range (´verif:pnwidth:admit´),
/// (´verif:pnwidth:safety´). What Evaluate delivers gives the same standings in Check (´verif:pnwidth:trial-door´).
/// Evidence: In `AlmostThere` the honest range alone leaves the door open, and in `DoorStaysOpen` the policy lies in every
/// honest range. In `MiddlePersonOpen` safety fails neither for the first nor for the last person nor for the first with a
/// range. The gates would pass in `FalseClaimForA`. In `ExchangedRanges` each claim holds the image of the other person, so
/// only the name beside it is wrong. Numeraire, wall, weight and emission differ from one in some row.
/// ´test:unit:whole-epochs´
#[test]
fn whole_epochs() {
    let mut runs = Runs::default();
    for row in ROWS {
        runs.row(row.id, || {
            let (c, r) = input(row.id);
            if row.eval == "–" {
                registrations::replay_one(row, &c, &check::run(&c, &r, AMPLE));
            } else {
                produce(row, &c);
            }
        });
    }
    runs.row("StillOpen", still_open);
    runs.finish();
}

/// Name, a row with the epoch, policy and capacity, standings, the sum, mean and headroom, the marks, and whether all pass.
type Gate<'a> = (
    &'a str,
    &'a str,
    [&'static str; 2],
    &'a [&'a str],
    [&'a str; 3],
    &'a str,
    bool,
);

/// Claim: A person passes on the lower end alone, everybody is asked, and each gate rejects by itself
/// (´verif:pnwidth:safety´), (´alg:pnwidth:write´).
/// Evidence: The standings are given, so nothing is searched. Both contacts, each gate failing or open alone, and the whole
/// assessment whatever fails. In the last row only the second of two ranges fails, and it belongs to the middle person.
/// ´test:unit:given-standings´
#[test]
fn given_standings() {
    #[rustfmt::skip]
    let table: [Gate<'_>; 12] = [
        ("HalfOpen", "BelowTheWall", ["1/2", "4"], &["1/10", "1/20:1/10"], ["1/4:3/10", "1/12:1/10", "-5/4:-6/5"], "+? !! !", false),
        ("HalfUpperTouch", "BelowTheWall", ["1/2", "4"], &["1/10", "1/20:3/37"], ["1/4:52/185", "1/12:52/555", "-5/4:-451/370"], "+? !! !", false),
        ("HalfLowerTouch", "BelowTheWall", ["1/2", "4"], &["1/10", "3/37:1/10"], ["52/185:3/10", "52/555:1/10", "-451/370:-6/5"], "++ !! !", false),
        ("OnlySafetyOpen", "BelowTheWall", ["3/37", "4"], &["1/10", "1/20:1/10"], ["1/4:3/10", "1/12:1/10", "1/148:21/370"], "+? +? +", false),
        ("UpperEndTouches", "BelowTheWall", ["3/37", "4"], &["1/10", "1/20:3/37"], ["1/4:52/185", "1/12:52/555", "1/148:7/185"], "+? +? +", false),
        ("LowerEndTouches", "BelowTheWall", ["3/37", "4"], &["1/10", "3/37:1/10"], ["52/185:3/10", "52/555:1/10", "7/185:21/370"], "++ ++ +", true),
        ("OnlyCapacity", "BelowTheWall", ["3/37", "2"], &["1/10", "3/37:1/10"], ["52/185:3/10", "52/555:1/10", "7/185:21/370"], "++ ++ +", false),
        ("OnlyPolicy", "BelowTheWall", ["1/20", "4"], &["1/10", "3/37:1/10"], ["52/185:3/10", "52/555:1/10", "7/185:21/370"], "++ ++ +", false),
        ("OnlyDoorOpen", "BelowTheWall", ["97/1000", "4"], &["1/10", "3/37:1/10"], ["52/185:3/10", "52/555:1/10", "-367/37000:9/1000"], "++ +? ?", false),
        ("FirstPersonFails", "BelowTheWall", ["3/37", "4"], &["1/20:3/40", "1/5:1/4"], ["3/10:2/5", "1/10:2/15", "21/370:29/185"], "!+ !+ +", false),
        ("EverythingTouches", "BelowTheWall", ["1/10", "3"], &["1/10:3/20", "1/10:1/5"], ["3/10:1/2", "1/10:1/6", "0:1/5"], "++ ++ +", true),
        ("MiddlePersonFails", "MiddlePersonOpen", ["3/37", "5"], &["1/10:1/5", "1/20:3/40", "1/10"], ["9/20:27/40", "9/100:27/200", "33/740:399/1480"], "+!+ +!+ +", false),
    ];
    let mut runs = Runs::default();
    for (name, id, limits, standings, shown, marked, passes) in table {
        runs.row(name, || {
            let mut c = input(id).0;
            c.present.policy.number = fraction(limits[0]);
            c.present.capacity.number = fraction(limits[1]);
            let data = books(epoch(id).expect("its epoch"), limits, standings);
            assert_eq!(data.door[..3], shown);
            let mut want = assessment::filled(id, &data, Some("5/12"));
            let AfterSolvency::Judged(judged) = &mut want.admission else {
                unreachable!()
            };
            judged.solution.attempts[0].support = write::range("0", "5/12");
            assert_eq!(marks(judged), marked);
            let solution = judged.solution.clone();
            assert_eq!(evaluate::tests::on_standings(&c, solution), Ok((want, passes)));
        });
    }
    runs.finish();
}
