//! Reach, scales and settings over several hops (´alg:pnwidth:reach´), (´sec:pnwidth:four´).
use super::super::account::{Phase, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::questions::stop;
use super::super::arithmetic::{producer, verifier};
use super::*;
use crate::epoch::reason::Reason;
use FindingState::{Contradicted, Defective, Unresolved};
use Operand::{Key as Date, Length, Number, Value as Given};
use Operation::{Check, Evaluate};
use assessment::q;
use evaluate::accounts::Edge;
use fence::{bill, charged, opened, phase, too_large};
use inputs::{actor, s, t};
use operands::both;
use replay::place;
use trial::{closed, interval};

const SPACE: u64 = ROOM - OPENING.storage;
const WORK: u64 = ROOM - OPENING.work;
const NAMES: [&str; 5] = ["A", "B", "C", "D", "E"];

/// Two numbers for each person in the order of the names. One stands for both if they are equal.
fn pairs(text: &str) -> impl Iterator<Item = (Key, Value, Value)> {
    let people = text.split_terminator(", ").map(interval).zip(NAMES);
    people.map(|(Pair { lower, upper }, name)| (actor(name), q(&lower.0), q(&upper.0)))
}

pub(super) fn hulls(text: &str) -> Vec<Hull> {
    let hull = |(actor, least, greatest)| Hull {
        actor,
        lower: least,
        upper: greatest,
    };
    pairs(text).map(hull).collect()
}

/// `AB` is an edge from A to B. Check gets the edges as cells and beside them the Registration of each person at home.
fn reach(half: Operation, hops: usize, [edges, people]: [&str; 2], storage: u64, work: u64) -> Reply<Result<Vec<Hull>, Fault>> {
    let source = |(actor, rate, emission)| Source { actor, rate, emission };
    let sources: Vec<_> = pairs(people).map(source).collect();
    let mut a = opened(half, storage, work);
    let answer = if half == Evaluate {
        let person = |letter: u8| usize::from(letter - b'A');
        let edge = |ab: &[u8]| Edge {
            from: person(ab[0]),
            to: person(ab[1]),
        };
        let edges: Vec<_> = edges.split_whitespace().map(|ab| edge(ab.as_bytes())).collect();
        evaluate::standing::reach(&mut a, hops, &sources, &edges)
    } else {
        let cells = NAMES.map(|name| {
            let mut cells = vec![opinion_cells::cell(name, &["r"], name, None)];
            for ab in edges.split_whitespace().filter(|ab| ab.starts_with(name)) {
                cells.push(opinion_cells::cell(name, &["o"], &ab[1..], Some(("1", "1"))));
            }
            cells
        });
        let people: Vec<_> = sources.iter().zip(cells.iter().map(Vec::as_slice)).collect();
        check::probe::reach(&mut a, hops, &people)
    };
    closed(half, a, answer)
}

/// Claim: A silent recipient can forward both extrema on a later hop, and every hop is taken (´verif:pnwidth:reach´),
/// (´verif:pnwidth:reach-width´), (´verif:pnwidth:reach-meet´).
/// Evidence: Reversing names exposes an in-place update. Two first arrivals must survive in either order. The greatest width
/// can stand still, or every hull, while a hop is still owed.
/// ´claim:pnwidth:four-reach´
/// ´test:unit:four-reach´
#[test]
fn four_reach() {
    type Case<'a> = (&'a str, [&'a str; 2], usize, &'a [&'a str]);
    let moving = ["AB BC CD", "1 1, 2 1, 3 1, 4 1"];
    let last = "1, 1 2, 1 3, 1 4";
    // Name, edges by source, rate and emission of each person, and the hulls from this number of hops on.
    #[rustfmt::skip]
    let cases: [Case<'_>; 10] = [
        ("SilentRelay", ["AB BC CD", "4 1, 0 0, 2 1, 3 1"], 1, &["4, 0 4, 2, 2 3", "4, 0 4, 2 4, 2 3", "4, 0 4, 2 4, 2 4"]),
        ("SilentRelay reversed", ["BA CB DC", "3 1, 2 1, 0 0, 4 1"], 1,
            &["2 3, 2, 0 4, 4", "2 3, 2 4, 0 4, 4", "2 4, 2 4, 0 4, 4"]),
        ("BothEndsMove", moving, 1, &["1, 1 2, 2 3, 3 4", "1, 1 2, 1 3, 2 4", last, last]),
        ("WidestFirst", ["AB BC CD", "4 1, 1 1, 2 1, 3 1"], 3, &["4, 1 4, 1 4, 1 4"]),
        ("FourthEdge", ["AB BC CD DE", "1 1, 2 1, 3 1, 4 1, 5 1"], 3, &["1, 1 2, 1 3, 1 4, 2 5", "1, 1 2, 1 3, 1 4, 1 5"]),
        ("HalfEmitter", ["AB BC CD", "1/2 1/2, 0 0, 2 1, 3 1"], 2, &["1/2, 0 1/2, 1/2 2, 2 3"]),
        ("EmptyForTwoSteps", ["AB BC CD", "0 0, 0 0, 2 1, 3 1"], 2, &["0, 0, 2, 2 3"]),
        ("TwoArrive", ["AC BC CD", "4 1, 1 1, 0 0, 2 1"], 1, &["4, 1, 0 4, 2", "4, 1, 0 4, 1 4"]),
        ("TwoArrive reversed", ["BA CB DB", "2 1, 0 0, 1 1, 4 1"], 1, &["2, 0 4, 1, 4", "1 4, 0 4, 1, 4"]),
        ("Nobody", ["", ""], 4, &[""]),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for (name, graph, first, answers) in cases {
            for (hops, want) in (first..).zip(answers) {
                runs.row(&format!("{name} {half:?} {hops}"), || {
                    assert_eq!(reach(half, hops, graph, SPACE, WORK).result, Ok(hulls(want)));
                });
            }
        }
        let ask = |hops, storage, work| reach(half, hops, moving, storage, work);
        let work = [3, 4, 5].map(|hops| charged(&ask(hops, SPACE, WORK).receipt).work);
        runs.row(&format!("MoreWorkAtFour {half:?}"), || {
            assert!(work[0] < work[1] && work[1] < work[2], "{work:?}");
        });
        runs.row(&format!("ReachLastWork, ReachLastByte {half:?}"), || {
            let three = |storage, work| ask(3, storage, work);
            spread::limits(&three, &hulls(last), place("Epoch.width", None));
        });
    }
    runs.finish();
}

/// Claim: Price inverts the entire margin at full strength (´verif:pnwidth:four-factor´).
/// Evidence: A seventh distinguishes exact division and the final fitting input separates cancellation from overflow.
/// ´claim:pnwidth:four-scales´
/// ´test:unit:four-scales´
#[test]
fn four_scales() {
    let (big, fits, last) = (base::power(4095), base::power(4093), base::multiple(75, 4089));
    let inverse = format!("1/{last}");
    let rows = [
        ("OneExponent", 1, "1/5", "1/2", "2"),
        ("FullShape", 4, "1/5", "15/16", "16/15"),
        ("HalfAsWide", 4, "1/10", "15/32", "32/15"),
        ("NoBinaryForm", 4, "1/7", "75/112", "112/75"),
        ("LastThatFits", 4, &fits, &last, &inverse),
        ("TooLong", 4, &big, "size", "size"),
        ("LiteralFirst", 4, &big, "limit", "limit"),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for (name, depth, width, factor, target) in rows {
            for (field, want) in [("Epoch.fence", factor), ("present.wall", target)] {
                runs.row(&format!("{name} {field} {half:?}"), || {
                    let at = place(field, None);
                    let mut a = opened(half, if want == "limit" { 0 } else { 1 << 20 }, WORK);
                    macro_rules! call {
                        (@invoke producer,$fun:ident,$a:ident,$d:ident,$x:ident) => {
                            $fun(&mut $a,$d,&super::earlier_margin(),&$x)
                        };
                        (@invoke verifier,$fun:ident,$a:ident,$d:ident,$x:ident) => {
                            $fun(&mut $a,$d,&$x,&super::declared_margin())
                        };
                        ($half:ident, $factor:path, $target:path) => {{
                            let x = $half::read(at, &fraction(width), &mut opened(half, SPACE, WORK)).unwrap();
                            let call = if field == "Epoch.fence" { $factor } else { $target };
                            call!(@invoke $half, call, a, depth, x).map($half::Number::into_fraction)
                        }};
                    }
                    let result = match half {
                        Evaluate => call!(producer, evaluate::fence::factor, evaluate::price::target),
                        Check => call!(verifier, check::probe::factor, check::probe::target),
                    };
                    let receipt = &closed(half, a, ()).receipt;
                    let expected = match want {
                        "size" => Err(too_large(receipt, at)),
                        // The first literal is the hop sum doubled, or its reciprocal on the way out.
                        "limit" => Err(bill(receipt, 0, 4)),
                        _ => Ok(fraction(want)),
                    };
                    assert_eq!(result, expected);
                });
            }
        }
    }
    runs.finish();
}

/// The four hops of (´def:pniface:charter´).
pub(super) fn charter(p: &mut StandingRules) {
    p.depth.number = fraction("4");
    p.depth_masses = ["1/2", "1/4", "1/8", "1/8"].map(q).to_vec();
    p.hop_shape = ["1", "1/2", "1/4", "1/8"].map(q).to_vec();
}

/// The causes of (´ex:pncase:grid´) with that profile.
fn causes() -> Causes {
    let mut c = inputs::input("PriceCap").0;
    declared::declare(&mut c.present.representation, &declared::GRID);
    charter(&mut c.standing_rules);
    c
}

/// The fault of Evaluate, then the findings and the conclusion of Check. Only a refusal of scope leaves a fault beside the
/// finding. A wrong number, length or price stands behind the tests that passed before it (´conv:pnfirst:witness´), a list
/// that does not descend shows its failed comparison alone (´alg:pnwidth:rungs´).
pub(super) fn refusal(
    c: &Causes,
    made: &Receipt,
    seen: &Receipt,
    (at, reason, shown): (Place, &'static str, Shown),
) -> (Fault, (Vec<Finding>, Conclusion)) {
    let (kind, state) = match reason {
        "setting" | "rungs" | "size" => (FaultKind::Unsupported, Unresolved),
        "duplicate" | "spelling" => (FaultKind::InvalidRequest, Defective),
        _ => (FaultKind::InvalidRequest, Contradicted),
    };
    // A number that is too long is refused in the name of nrz (´alg:pnfirst:arithmetic´).
    let origin = if reason == "size" { Origin::Backend } else { Origin::Input };
    let fault = |receipt| stop(receipt, kind, at, Reason::expected(reason), origin);
    let witness = Box::new(Witness { within: None, shown });
    let mut stopped = fault(made);
    stopped.witness = Some(witness.clone());
    let mut findings = replay::opening();
    if matches!(reason, "binding" | "duplicate") {
        findings.pop();
    }
    let last = findings.last_mut().unwrap();
    last.place = at;
    last.state = state;
    last.reason = Some(Reason::expected(reason));
    if matches!(reason, "setting" | "rungs" | "price" | "range" | "positive" | "nonnegative") {
        last.evidence = verdict::declaration_evidence(c);
    }
    if let Shown::Compared(failed) = &witness.shown {
        // The price stands before the last one of the six, the declared error.
        if reason == "price" {
            last.evidence.pop();
        }
        last.evidence.extend_from_slice(failed);
    } else {
        last.detail = Some(Detail::Refusal(witness));
    }
    let conclusion = if state == Unresolved {
        Conclusion::NotEstablished { fault: fault(seen) }
    } else {
        Conclusion::Invalid
    };
    (stopped, (findings, conclusion))
}

/// Nothing wanted means success. Evaluate sees no copy, so a difference there is asked of Check alone.
pub(super) fn settings(c: &Causes, change: impl FnOnce(&mut StandingRules), want: Option<(Place, &'static str, Shown)>) {
    let mut r = record(c);
    sound::range(&mut r, "0", "4");
    change(&mut r.causes.0.standing_rules);
    declarations(c, &r, want);
}

pub(super) fn declarations(causes: &Causes, copy: &Record, want: Option<(Place, &'static str, Shown)>) {
    let mut a = opened(Evaluate, SPACE, WORK);
    a.phase(Phase::Preparation);
    let answer = evaluate::request::settings(&mut a, causes);
    let made = a.reply(()).receipt;
    let reply = check::probe::settings(opened(Check, SPACE, WORK), causes, copy);
    assert_eq!((made.phase, reply.receipt.phase), (Phase::Preparation, phase(Check)));
    let Some(want) = want else {
        let mut findings = replay::opening();
        findings[1].evidence = verdict::declaration_evidence(causes);
        assert_eq!(answer, Ok(()));
        assert_eq!(reply.result, (findings, Ok(())));
        return;
    };
    let copied = want.1 == "binding";
    let (fault, (findings, conclusion)) = refusal(causes, &made, &reply.receipt, want);
    let allowed = |p: &Place| match fault.witness.as_deref().map(|w| &w.shown) {
        Some(Shown::Positions(i, j)) => {
            p.field == fault.place.field && p.projection == fault.place.projection && (p.row == Some(*i) || p.row == Some(*j))
        }
        _ => false,
    };
    if !copied {
        let mut got = answer.unwrap_err();
        if allowed(&got.place) {
            got.place = fault.place;
        }
        assert_eq!(got, fault);
    }
    let mut result = reply.result;
    let last = result.0.last_mut().unwrap();
    if allowed(&last.place) {
        last.place = fault.place;
    }
    assert_eq!(result, (findings, Err(conclusion)));
}

/// Claim: Four hops require the listed numbers in position, with copy and spelling first (´verif:pnwidth:settings´).
/// Evidence: Exchanging entries preserves their sum, while an extra or missing copy defeats even a bad depth.
/// ´claim:pnwidth:four-settings´
/// ´test:unit:four-settings´
#[test]
fn four_settings() {
    type Row = (&'static str, fn(&mut Causes), &'static str, Option<u32>, &'static str, Shown);
    type Copied = (&'static str, fn(&mut StandingRules), &'static str, u32, [Option<Operand>; 2]);
    const DEPTH: &str = "standing_rules.depth";
    const MASSES: &str = "standing_rules.depth_masses";
    const SHAPE: &str = "standing_rules.hop_shape";
    const RUNGS: &str = "standing_rules.rungs";
    fn old(c: &mut Causes) {
        c.standing_rules.depth.number = fraction("1");
    }
    fn cut(c: &mut Causes) {
        old(c);
        c.standing_rules.depth_masses.truncate(3);
        c.standing_rules.hop_shape.truncate(3);
    }
    let number = |x| Shown::One(Number(fraction(x)));
    let len = |n| Shown::One(Length(n));
    let dates = || both(Date(t()), Date(s()));
    let eighth = || Some(Given(q("1/8")));
    let mut later = q("1/8");
    later.vintage = s();
    #[rustfmt::skip]
    let table: [Row; 26] = [
        ("EachNumberFixed", |c| c.standing_rules.depth.number = fraction("2"), DEPTH, None, "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.depth_masses[0] = q("2"), MASSES, Some(0), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.depth_masses[1] = q("2"), MASSES, Some(1), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.depth_masses[2] = q("2"), MASSES, Some(2), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.depth_masses[3] = q("2"), MASSES, Some(3), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.hop_shape[0] = q("2"), SHAPE, Some(0), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.hop_shape[1] = q("2"), SHAPE, Some(1), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.hop_shape[2] = q("2"), SHAPE, Some(2), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.hop_shape[3] = q("2"), SHAPE, Some(3), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.rungs[0] = q("2"), RUNGS, Some(0), "setting", number("2")),
        ("EachNumberFixed", |c| c.standing_rules.rungs[1] = q("2"), RUNGS, Some(1), "setting", number("2")),
        ("EachNumberFixed", |c| c.controller.full_strength.number = fraction("2"),
            "controller.full_strength", None, "setting", number("2")),
        ("SameNumbersExchanged", |c| c.standing_rules.depth_masses.swap(0, 1), MASSES, Some(0), "setting", number("1/4")),
        ("SameNumbersExchanged", |c| c.standing_rules.hop_shape.swap(2, 3), SHAPE, Some(2), "setting", number("1/8")),
        ("LadderFirst", |c| { cut(c); c.standing_rules.rungs.insert(1, q("2/3")); }, MASSES, None, "setting", len(3)),
        ("MassesBeforeShape", cut, MASSES, None, "setting", len(3)),
        ("ShapeBeforeDepth", |c| { old(c); c.standing_rules.hop_shape.truncate(3); }, SHAPE, None, "setting", len(3)),
        ("DepthLast", old, DEPTH, None, "setting", number("1")),
        ("ShortLadder", |c| { old(c); c.standing_rules.rungs.truncate(1); }, RUNGS, None, "setting", len(1)),
        ("ShortLadder at depth 4", |c| c.standing_rules.rungs.truncate(1), RUNGS, None, "setting", len(1)),
        ("FifthEntry", |c| c.standing_rules.depth_masses.push(q("0")), MASSES, None, "setting", len(5)),
        ("FifthEntry", |c| c.standing_rules.hop_shape.push(q("1/16")), SHAPE, None, "setting", len(5)),
        ("OldProfile", |c| { old(c); (c.standing_rules.depth_masses, c.standing_rules.hop_shape) = (vec![q("1")], vec![q("1")]); },
            MASSES, None, "setting", len(1)),
        ("SpellingFirst", |c| c.standing_rules.rungs.push(q("2/2")), RUNGS, Some(2), "spelling", number("2/2")),
        ("DateOfTheFourth", |c| c.standing_rules.depth_masses[3].vintage = s(), MASSES, Some(3), "vintage", dates()),
        ("DateOfTheFourth", |c| c.standing_rules.hop_shape[3].boundary = s(), SHAPE, Some(3), "use", dates()),
    ];
    #[rustfmt::skip]
    let copies: [Copied; 3] = [
        ("MissingInTheCopy", |p| p.depth_masses.truncate(3), "record.causes.standing_rules.depth_masses", 3, [eighth(), None]),
        ("ExtraInTheCopy", |p| p.depth_masses.push(q("1/8")), "record.causes.standing_rules.depth_masses", 4, [None, eighth()]),
        ("DateInTheCopy", |p| p.hop_shape[3].vintage = s(), "record.causes.standing_rules.hop_shape", 3, [eighth(), Some(Given(later))]),
    ];
    let mut runs = Runs::default();
    runs.row("FourAccepted", || settings(&causes(), |_| (), None));

    for (name, edit, field, row, reason, shown) in table {
        runs.row(&format!("{name} {field} {row:?}"), || {
            let mut c = causes();
            edit(&mut c);
            settings(&c, |_| (), Some((place(field, row), reason, shown)));
        });
    }
    for (name, change, field, row, [expected, actual]) in copies {
        runs.row(name, || {
            let mut c = causes();
            old(&mut c);
            let shown = Shown::Both { expected, actual };
            settings(&c, change, Some((place(field, Some(row)), "binding", shown)));
        });
    }
    runs.finish();
}
