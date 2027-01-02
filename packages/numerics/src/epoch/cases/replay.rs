//! Ordered independent replay (´tab:pnfirst:findings´).
use super::super::grid::Direction;
use super::*;
use crate::epoch::reason::Reason;
use Part::*;
use amounts::Numbers;
use assessment::{assessment, point, q, schedule, test};
use inputs::actor;

pub(super) fn place(field: &'static str, row: Option<u32>) -> Place {
    let projection = if field.starts_with("record.") {
        Projection::Record
    } else if field.starts_with("Epoch.") {
        Projection::Epoch
    } else {
        Projection::Causes
    };
    Place { projection, field, row }
}

pub(super) fn closed(part: Part, field: &'static str, detail: Option<Detail>, evidence: Vec<Comparison>) -> Finding {
    Finding {
        part,
        place: place(field, None),
        subject: None,
        state: FindingState::Established,
        reason: None,
        evidence,
        detail,
    }
}

pub(super) fn opening() -> Vec<Finding> {
    vec![
        closed(Association, "record.causes", None, vec![]),
        closed(Declarations, "present.price", None, vec![]),
    ]
}

fn offset(id: &str, a: &Key) -> u32 {
    if let Some(row) = wire::find(id) {
        return u32::try_from(row.people().rev().position(|who| actor(who) == *a).unwrap()).unwrap();
    }
    let order = match id {
        "V2" => &["B"][..],
        "Q3" => &["D", "C", "B", "A"][..],
        "V12" | "Q14" | "Q16" | "Q33" | "Q39" => &["C", "B", "A"][..],
        "W12" | "Q15" | "Q17" | "Q38" | "ThreeHulls" => &["B", "C", "A"][..],
        "W1" | "V19" | "W9" | "W10" | "W11" => &["C", "A", "B"][..],
        "Q18" => &["B", "A", "C"][..],
        "V13" | "V17" | "J17" | "S16" | "S17" | "H11" | "H-P16" | "Q2" | "Q4" | "Q7" | "Q8" | "Q23" | "Q31" | "Q34"
        | "DownToGrid" => &["B", "A"][..],
        "W6" => &["B", "AB"][..],
        _ if whole::epoch(id) == Some("Chain") => &["B", "C", "A"][..],
        _ if whole::epoch(id).is_some() => &["B", "A"][..],
        _ => &["A", "B", "C", "D", "E"][..],
    };
    u32::try_from(order.iter().position(|k| actor(k) == *a).unwrap()).unwrap()
}
fn person(id: &str, part: Part, a: &Key, detail: Detail, evidence: Vec<Comparison>) -> Finding {
    let mut f = closed(part, "entering.gross", Some(detail), evidence);
    f.place.row = Some(offset(id, a));
    f.subject = Some(a.clone());
    f
}
fn accounts(id: &str, a: &Assessment, findings: &mut Vec<Finding>) {
    for (author, proof) in a.ledger.authors.iter().zip(&a.solvency) {
        let acts = a
            .ledger
            .acts
            .iter()
            .filter(|x| x.author == author.actor)
            .map(|x| x.act.clone())
            .collect();
        let d = Detail::Ledger {
            account: Box::new(author.clone()),
            acts,
        };
        findings.push(person(id, Ledger, &author.actor, d, vec![proof.comparison.clone()]));
    }
    findings.push(closed(
        Ledger,
        "Epoch.ledger",
        Some(Detail::Totals(Box::new(a.ledger.total.clone()))),
        vec![],
    ));
}

/// The balance of a person against the price of their acts, which only decides the emission.
pub(super) fn emission(id: &str, p: &amounts::Person, pass: bool) -> Comparison {
    let unit = assessment::unit(id);
    let [_, _, debit, balance] = p.books;
    test(
        Some(actor(p.who)),
        assessment::amount(&unit, balance),
        Relation::GreaterEqual,
        assessment::amount(&unit, debit),
        pass,
    )
}

fn allocation(id: &str, sol: &Solution, findings: &mut Vec<Finding>, data: &Numbers) {
    for ((source, hull), p) in sol.sources.iter().zip(&sol.hulls).zip(&data.people) {
        let cells = sol.cells.iter().filter(|x| x.author == source.actor).cloned().collect();
        let d = Detail::Allocation {
            cells,
            source: Box::new(source.clone()),
            hull: Box::new(hull.clone()),
        };
        // The emission is full where the balance reaches pH, and nowhere else.
        let proof = emission(id, p, p.standing[2] == "1");
        findings.push(person(id, Allocation, &source.actor, d, vec![proof]));
    }
    let width = Detail::Width(sol.width.clone());
    findings.push(closed(Allocation, "Epoch.width", Some(width), vec![]));
}

/// The supplied support around the range that Check finds itself. The support alone chooses the rung, not the range
/// inside it (´alg:pnwidth:verdict´).
pub(super) fn attempt(id: &str, ends: [&str; 2]) -> Finding {
    let except = |row: &str| if id == row { Verdict::Fail } else { Verdict::Pass };
    let fence = whole::at_most(&ends.join(":"), "1");
    let rung = if fence == Verdict::Pass { "1" } else { "0" };
    let evidence = if declared::own(id) {
        published(id)
    } else {
        supported(id, ends, [except("X24"), except("Q10-Zero"), fence])
    };
    let mut attempt = closed(Attempts, "record.attempts.support", Some(Detail::Selected(q(rung))), evidence);
    attempt.place.row = Some(0);
    attempt
}

/// Both ends of a support against the range that Check finds, and the support against one.
fn supported(id: &str, [lower, upper]: [&str; 2], [above, below, fence]: [Verdict; 3]) -> Vec<Comparison> {
    let found = write::fresh(id, Operation::Check).unwrap_or_else(|| point("0"));
    let compare = |left, right, verdict| {
        Comparison::Tested(Tested {
            subject: None,
            left,
            relation: Relation::LessEqual,
            right,
            verdict,
        })
    };
    vec![
        compare(point(lower), found.clone(), above),
        compare(found, point(upper), below),
        compare(write::range(lower, upper), point("1"), fence),
    ]
}

/// The same for the record that Evaluate delivers at an open hull. Its own range lies above one.
fn published(id: &str) -> Vec<Comparison> {
    use Verdict::{Fail, Pass};
    let Some(Support::Range(own)) = write::fresh(id, Operation::Evaluate) else {
        panic!("{id} has no range")
    };
    supported(id, [&own.lower.0, &own.upper.0], [Pass, Pass, Fail])
}

fn gates(id: &str, data: &Numbers, a: &Assessment, b: &Admission, findings: &mut Vec<Finding>) {
    findings.push(closed(Capacity, "present.capacity", None, vec![a.capacity.clone()]));
    findings.push(closed(Policy, "present.policy", None, vec![a.policy.clone()]));
    let certificate = if id == "V29" {
        test(None, q("1"), Relation::LessEqual, q("1"), true)
    } else {
        b.certificate.clone()
    };
    findings.push(closed(Certificate, "Epoch.certificate", None, vec![certificate]));
    for safe in &b.safety {
        let stamps = b.stamps.iter().filter(|x| x.author == safe.actor).cloned().collect();
        findings.push(person(
            id,
            Safety,
            &safe.actor,
            Detail::Safety(stamps),
            vec![safe.comparison.clone()],
        ));
    }
    let door = assessment::door(data, data.door[0], data.door[3]);
    findings.push(closed(Door, "Epoch.door", None, vec![door]));
    let compared = if let Some(row) = wire::find(id) {
        wire::delivery(row)
    } else if branch_row(id) {
        evidence(id)
    } else {
        vec![]
    };
    findings.push(closed(Delivery, "Epoch.schedule", None, compared));
}

/// What stands in the way of a price repeats the last comparison.
pub(super) fn barrier(id: &str) -> Barrier {
    Barrier {
        reason: Reason::expected(registrations::named(id).word),
        evidence: evidence(id).pop().expect("a comparison"),
    }
}

/// Ends the findings at the gate that the row names. There it repeats the failed comparison, which the numbers must give.
fn finish(id: &str, mut j: Judgment) -> Judgment {
    let row = registrations::named(id);
    if !row.fails() {
        return j;
    }
    let (part, subject) = (row.part(), row.subject());
    let i = j
        .findings
        .iter()
        .position(|f| f.part == part && f.subject == subject)
        .unwrap();
    j.findings.truncate(i + 1);
    // An image that is refused leaves no standing of anybody (´alg:pnwidth:verdict´).
    j.findings
        .retain(|f| part != Equilibrium || f.part < part || f.subject == subject);
    let last = j.findings.last_mut().expect("the deciding finding");
    last.reason = Some(Reason::expected(row.word));
    last.state = if row.check == "Open" {
        FindingState::Unresolved
    } else {
        FindingState::Contradicted
    };
    last.detail = None;
    j.reached = part;
    j.conclusion = Conclusion::Invalid;
    // A person who cannot pay stays at their own row of F.
    if part != Ledger {
        last.place = place(row.field, row.offsets[0]);
    }
    row.accepts(last.place);
    if part == Delivery {
        j.conclusion = Conclusion::Undelivered { barrier: barrier(id) };
    } else if row.operand != "–" {
        // An image has two comparisons, and the row states the one that refuses it.
        let passes = |x: &Comparison| matches!(x, Comparison::Tested(test) if test.verdict == Verdict::Pass);
        let missed: Vec<_> = last.evidence.iter().filter(|x| !passes(x)).cloned().collect();
        assert_eq!(missed, [outward::comparison(row)], "{id}");
    }
    j
}

pub(super) fn recovered(id: &str) -> Judgment {
    beside(id, &[])
}

/// The same beside the findings of a call, whose own ranges meet numbers from outside before they stand here.
pub(super) fn beside(id: &str, found: &[Finding]) -> Judgment {
    let proofs = whole::proofs(id, found);
    finish(id, complete(id, &amounts::numbers(id), write::support(id), &proofs))
}

/// Check with these books and this support, as if nothing failed. The comparisons of a Trial stand beside the standings of
/// its persons, and without them the image is Unique.
pub(super) fn complete(id: &str, data: &Numbers, support: [&str; 2], proofs: &[Vec<Comparison>]) -> Judgment {
    let trial = !proofs.is_empty() && !whole::less("1", support[1]);
    let a = assessment::filled(id, data, trial.then_some(support[1]));
    let mut findings = opening();
    accounts(id, &a, &mut findings);
    let mut conclusion = Conclusion::Invalid;
    if let AfterSolvency::Judged(b) = &a.admission {
        allocation(id, &b.solution, &mut findings, data);
        findings.push(attempt(id, support));
        for (i, row) in b.solution.standing.iter().enumerate() {
            let proof = proofs.get(i).cloned().unwrap_or_default();
            findings.push(person(id, Equilibrium, &row.actor, Detail::Equilibrium(row.clone()), proof));
        }
        gates(id, data, &a, b, &mut findings);
        conclusion = Conclusion::Valid {
            ledger: Box::new(a.ledger),
            standing: b.solution.standing.clone(),
            schedule: Box::new(schedule(id)),
        };
    }
    Judgment {
        reached: Delivery,
        findings,
        conclusion,
    }
}

pub(super) fn books(id: &str) -> Vec<Finding> {
    let a = assessment(id);
    let mut findings = opening();
    accounts(id, &a, &mut findings);
    findings
}

/// S15 stops after the attempt.
pub(super) fn before_stop(id: &str) -> Vec<Finding> {
    let a = assessment(id);
    let AfterSolvency::Judged(b) = &a.admission else {
        panic!("{id} does not reach allocation")
    };
    let mut findings = books(id);
    allocation(id, &b.solution, &mut findings, &amounts::numbers(id));
    findings.push(attempt(id, write::support(id)));
    findings
}

// The gain at a wall lies between this multiple of 1/2⁴⁸ and the next, calculated by hand (´calc:pnwidth:gain´).
pub(super) fn gain(x: &str, relation: Relation, target: &str, verdict: Verdict) -> Comparison {
    let i = match x {
        "33/400" => 431_805_982_301_678,
        "15/148" => 351_011_757_509_863,
        "277/2960" => 380_427_093_476_294,
        "3/37" => 439_385_151_548_358,
        "1653/20000" => 431_019_776_824_252,
        "63/740" => 418_392_394_530_265,
        "861/10000" => 413_683_692_590_055,
        "33/370" => 399_284_218_375_577,
        "9/100" => 395_666_383_012_360,
        "451/5000" => 394_783_843_989_988,
        "1827/20000" => 389_783_181_556_825,
        "19/200" => 374_702_119_064_883,
        "21/200" => 338_678_443_070_610,
        "21/100" => 164_992_533_714_777,
        "19/40" => 64_367_411_870_319,
        "21/40" => 56_684_481_866_136,
        "11/100" => 323_084_180_763_809,
        _ => panic!("gain at {x}"),
    };
    probe(x, write::cell(i, 48), relation, target, verdict)
}

fn probe(wall: &str, range: Support, relation: Relation, target: &str, verdict: Verdict) -> Comparison {
    let Support::Range(left) = range else { unreachable!() };
    Comparison::Gain(Box::new(GainComparison {
        wall: q(wall),
        left: *left,
        relation,
        right: q(target),
        verdict,
    }))
}

/// The middle of the last range of Check at 861/10000, which leaves the split of `SplitOpen` open.
const SPLIT: &str = "65550797652051839586532612368144708809620977/44601490397061246283071436545296723011960832";

/// The gain against a target inside the last range of a call, at H or at a split (´verif:pnwidth:overlap´).
pub(super) fn contact(id: &str, op: Operation) -> Comparison {
    let (wall, target) = match id {
        "Sharp" => ("63/740", "3593963302805239736749619/2417851639229258349412352"),
        "Open144" => (
            "63/740",
            "66296921257152162856580254805021263191420645/44601490397061246283071436545296723011960832",
        ),
        "SplitOpen" => ("861/10000", SPLIT),
        _ => unreachable!(),
    };
    let (bits, verdict) = match op {
        Operation::Evaluate => (80, Verdict::Indecisive),
        Operation::Check if id == "Sharp" => (144, Verdict::Pass),
        Operation::Check => (144, Verdict::Indecisive),
    };
    cuts::proof((Direction::Up, target), wall, bits, verdict)
}

/// What Evaluate leaves open, with the range that it finds itself (´tab:pnwidth:price´).
pub(super) fn undecided(id: &str) -> Barrier {
    use Relation::{GreaterEqual, LessEqual};
    let failed = |wall, below, relation, target| probe(wall, write::cell(below, 32), relation, target, Verdict::Fail);
    let evidence = match id {
        "UpInverse" => failed("33/370", 6_092_593_664, GreaterEqual, "40/27"),
        "DownInverse" => failed("9/100", 6_037_389_877, LessEqual, "27/20"),
        "FloorInverse" => failed("3/37", 6_704_485_344, LessEqual, "31/20"),
        _ => contact(id, Operation::Evaluate),
    };
    let reason = match registrations::named(id).word {
        // Check decides Sharp, so that row names no reason.
        "" => "branch",
        word => word,
    };
    Barrier {
        reason: Reason::expected(reason),
        evidence,
    }
}

/// Rows whose comparisons in Delivery stand in `evidence`. The others hold at zero width, where `verdict` expects them.
fn branch_row(id: &str) -> bool {
    write::terms(id).is_some() || write::open(id) && registrations::named(id).check == "OK"
}

/// Everything that Check compares in Delivery, in order: the branch, the cuts beside the chosen price, the error limit and
/// the next policy (´alg:pnwidth:show´). A row that stops at the choice ends with its last test.
pub(super) fn evidence(id: &str) -> Vec<Comparison> {
    use Direction::{Down, Up};
    use Relation::{GreaterEqual as Ge, LessEqual as Le};
    use Verdict::{Fail, Pass};
    let le = |x, y, pass| test(None, q(x), Le, q(y), pass);
    let from_above =
        |low, high, capped, reaches| vec![le(low, "3/37", false), le("3/37", high, true), le(capped, "3/37", reaches)];
    let outward_cap = |target, reached| {
        vec![
            gain("63/740", Le, target, Fail),
            le("3/370", "3/740", false),
            gain("33/370", Ge, target, reached),
        ]
    };
    #[rustfmt::skip]
    let mut list = match write::base_id(id) {
        "Door" | "Doubled" => vec![gain("63/740", Le, "32/15", Pass), le("57/740", "3/37", true)],
        "Q9" | "Q12" | "Q14" => outward_cap("16/75", Pass),
        "Q10" | "Q11" => outward_cap("74/125", Pass),
        "Q15" | "Q16" | "Q17" | "Q18" | "Q38" | "Q39" => outward_cap("8/75", Pass),
        "Q33" => outward_cap("16/225", Pass),
        "Lead" | "Three" | "Equal" | "Announce" | "Carry" => vec![gain("861/10000", Le, "32/75", Fail), le("41/5000", "41/10000", false), gain("451/5000", Ge, "32/75", Pass)],
        "HoldNew" | "LowHold" | "HoldLow" => vec![gain("63/740", Le, "20/13", Pass), le("57/740", "3/37", true)],
        "SettledStraddle" => vec![gain("63/740", Le, "3515081212386869/2251799813685248", Pass), le("57/740", "3/37", true)],
        "Edge" | "EdgeEqual" | "EdgeLow" => vec![le("3/37", "3/37", true), le("3/37", "63/703", true)],
        "Near" => from_above("61/740", "1281/14060", "549/7030", true),
        "Touch" => from_above("19/222", "7/74", "3/37", true),
        "Double" => vec![gain("21/100", Le, "4/7", Fail), le("1/100", "1/100", true)],
        "Band" => vec![gain("21/200", Le, "5/4", Pass), le("19/200", "3/37", false), gain("19/200", Ge, "5/4", Pass)],
        "Down" => vec![gain("21/200", Le, "4", Pass), le("19/200", "3/37", false), gain("19/200", Ge, "4", Fail), le("1/100", "1/200", false), le("9/100", "3/37", false), gain("9/100", Le, "4", Pass)],
        "Short" => vec![gain("21/40", Le, "4", Pass), le("19/40", "3/37", false), gain("19/40", Ge, "4", Fail), le("1/100", "1/40", true)],
        "Reach" => vec![gain("1827/20000", Le, "4", Pass), le("1653/20000", "3/37", false), gain("1653/20000", Ge, "4", Fail), le("87/10000", "87/20000", false), le("783/10000", "3/37", true), gain("3/37", Le, "4", Pass)],
        "UpInverse" => outward_cap("40/27", Fail),
        "SplitOpen" => outward_cap(SPLIT, Fail),
        "DownInverse" => vec![gain("21/200", Le, "27/20", Pass), le("19/200", "3/37", false), gain("19/200", Ge, "27/20", Fail), le("1/100", "1/200", false), le("9/100", "3/37", false), gain("9/100", Le, "27/20", Fail)],
        "FloorInverse" => vec![gain("1827/20000", Le, "31/20", Pass), le("1653/20000", "3/37", false), gain("1653/20000", Ge, "31/20", Fail), le("87/10000", "87/20000", false), le("783/10000", "3/37", true), gain("3/37", Le, "31/20", Fail)],
        "ZeroByTenth" => from_above("361/4000", "399/4000", "171/2000", false),
        "ZeroByHundredth" => from_above("19/40", "21/40", "49/100", false),
        "TargetFirst" => vec![gain("21/200", Le, "32/75", Fail), le("1/100", "1/200", false), gain("11/100", Ge, "32/75", Pass)],
        "Sharp" => vec![contact(id, Operation::Check), le("57/740", "3/37", true)],
        "Open144" => vec![contact(id, Operation::Check)],
        "Twice" => from_above("19/200", "21/200", "9/100", false),
        "WallFloor" | "WallFloorCoin" => from_above("1653/20000", "1827/20000", "783/10000", true),
        _ => vec![],
    };
    let cut = |direction, target, wall, verdict| cuts::proof((direction, target), wall, 48, verdict);
    match id {
        "UpToGrid" => list.extend([cut(Up, "40/27", "631/7400", Fail), cut(Up, "40/27", "633/7400", Pass)]),
        "DownToGrid" => list.extend([cut(Down, "27/20", "183/2000", Pass), cut(Down, "27/20", "189/2000", Fail)]),
        "SplitOpen" => list.push(contact(id, Operation::Check)),
        _ => {}
    }
    let check = registrations::named(id).check;
    if check == "Open" {
        return list;
    }
    list.push(verdict::error(&inputs::input(id).0.controller.next_representation));
    let next = schedule(id);
    list.push(test(None, next.wall, Relation::LessEqual, next.policy, check != "Barrier"));
    list
}
