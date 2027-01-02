//! Which fault wins on the caller and on the supplied copy (´tab:pnacts:tests´).
use super::*;
use crate::epoch::reason::Reason;
use FindingState::{Contradicted, Defective, Unresolved};
use Operand::{Key as K, Position, Value as V};
use Part::{Association, Declarations};
use Shown::{Both, One, Row};
use assessment::{q, test};

pub(super) type Proof = (Option<ActField>, Shown);
/// A field without the prefix of the copy, its row and what stands there.
type Answer = (String, Option<u32>, Proof);

pub(super) fn one(x: Key) -> Proof {
    (None, One(K(x)))
}
pub(super) fn leg(x: Incidence) -> Proof {
    incident(x, Row)
}
pub(super) fn incident(leg: Incidence, shown: Shown) -> Proof {
    (Some(ActField::Leg(leg)), shown)
}
pub(super) fn coord(f: &str, n: &str) -> Proof {
    let (family, name) = (name(f), name(n));
    (Some(ActField::Coordinate { family, name }), Row)
}
pub(super) fn change(expected: Operand, actual: Operand) -> Shown {
    Both {
        expected: Some(expected),
        actual: Some(actual),
    }
}
fn dated(old: bool, x: &str) -> Value {
    let mut v = q(x);
    if old {
        v.vintage = history::old();
    }
    v
}
/// What a family shows whose shares come to less than one (´tab:pnset:tests´).
pub(super) fn mass_sum(x: &'static str, day: &Key) -> Proof {
    (
        None,
        Shown::Compared(vec![test(
            None,
            ratio(x, day),
            Relation::GreaterEqual,
            ratio("1", day),
            false,
        )]),
    )
}

pub(super) fn bounds(f: &str, n: &str, x: &str, value: impl Fn(&'static str) -> Value) -> Proof {
    let (left, right) = if x == "2" { ("2", "1") } else { ("-1", "-2") };
    let failed = test(None, value(left), Relation::LessEqual, value(right), false);
    (coord(f, n).0, Shown::Compared(vec![failed]))
}
fn field(old: bool, tail: &str) -> String {
    format!("entering.{}.{tail}", if old { "prior" } else { "current" })
}

// Each side gives one of the answers. Check shows a failed comparison behind the passed ones and not in its detail.
pub(super) fn stop(c: &Causes, r: &Record, why: &str, answers: &[Answer]) {
    let copy = why == "binding";
    let first = answers[0].0.as_str();
    let (fault, findings, end) = history::pair(c, r, copy);
    let (last, before) = findings.split_last().unwrap();
    let names = matches!(why, "missing" | "extra") && (first.ends_with("mandatory") || first.contains("coordinates"));
    let foreign = |(_, _, proof): &Answer| matches!(&proof.1, One(K(x)) if matches!(x.tag, 9 | 16));
    let unknown = matches!(why, "form" | "name" | "setting") || why == "kind" && answers.iter().any(foreign);
    let (state, kind) = if unknown {
        (Unresolved, FaultKind::Unsupported)
    } else if matches!(why, "kind" | "duplicate") {
        (Defective, FaultKind::InvalidRequest)
    } else {
        (Contradicted, FaultKind::InvalidRequest)
    };
    let early = names || matches!(why, "kind" | "duplicate" | "binding" | "name" | "form");
    let part = if early { Association } else { Declarations };
    let (projection, prefix) = if copy {
        (Projection::Record, "record.causes.")
    } else {
        (Projection::Causes, "")
    };
    let answer = |p: &Place, w: Option<&Witness>| -> Answer {
        assert_eq!(p.projection, projection);
        let proof = w.map_or((None, Row), |w| (w.within.clone(), w.shown.clone()));
        (p.field.strip_prefix(prefix).unwrap().to_owned(), p.row, proof)
    };
    if !copy {
        let f = fault.unwrap();
        assert_eq!(
            (f.kind, f.reason.code(), f.origin, f.operation),
            (kind, why, Origin::Input, Evaluate)
        );
        let made = answer(&f.place, f.witness.as_deref());
        assert!(answers.contains(&made), "{made:?} versus {answers:?}");
    }
    assert_eq!(before, &replay::opening()[..usize::from(!early)]);
    assert_eq!(
        (last.part, last.reason.map(Reason::code), last.state, last.subject.as_ref()),
        (part, Some(why), state, None)
    );
    let mut found = match &last.detail {
        Some(Detail::Refusal(w)) => answer(&last.place, Some(w)),
        None => answer(&last.place, None),
        x => panic!("{x:?}"),
    };
    // The error limit is the last comparison, behind the bindings and before the settings.
    let mut passed = verdict::declaration_evidence(c);
    let keep = match why {
        "setting" => passed.len(),
        "range" if first.starts_with("standing_rules.masses[") => {
            let Shown::Compared(comparisons) = &answers[0].2.1 else {
                unreachable!()
            };
            assert_eq!(found.2.1, Row);
            passed.extend_from_slice(comparisons);
            found.2.1 = answers[0].2.1.clone();
            passed.len()
        }
        _ if !early && (first.contains("settlements") || first.ends_with("act_references")) => passed.len() - 1,
        "range" | "boundary" | "source" | "anchor" | "endpoint" | "position" => passed.len() - 1,
        "missing" | "extra" if first.ends_with(".incidence") => passed.len() - 1,
        _ => 0,
    };
    passed.truncate(keep);
    if why == "range" && !first.starts_with("standing_rules.masses[") {
        assert_eq!(found.2.1, Row);
        let failed = last.evidence.last().unwrap();
        found.2.1 = Shown::Compared(vec![failed.clone()]);
        passed.push(failed.clone());
    }
    assert_eq!(last.evidence, passed);
    assert!(answers.contains(&found), "{found:?} versus {answers:?}");
    if unknown {
        let Err(Conclusion::NotEstablished { fault: f }) = end else {
            panic!("{end:?}")
        };
        assert_eq!(
            (f.kind, f.reason.code(), f.origin, f.place, f.witness),
            (kind, why, Origin::Input, last.place, None)
        );
    } else {
        assert_eq!(end, Err(Conclusion::Invalid));
    }
}
pub(super) fn refuse(c: &Causes, old: bool, i: usize, tail: &str, why: &str, proof: Proof) {
    stop(c, &record(c), why, &[(field(old, tail), u32::try_from(i).ok(), proof)]);
}
pub(super) fn kind(c: &Causes, target: bool, i: usize, k: Key) {
    if target {
        return refuse(c, false, i, "target", "kind", one(k));
    }
    let l = c.entering.current[i].incidence.iter().find(|l| l.endpoint == k).unwrap();
    refuse(c, false, i, "incidence.endpoint", "kind", incident(l.clone(), One(K(k))));
}
pub(super) fn ca(c: &mut Causes, old: bool, i: usize) -> &mut Act {
    let rows = if old { &mut c.entering.prior } else { &mut c.entering.current };
    &mut rows[i]
}
fn either(old: bool, c: Causes) -> Causes {
    if old { carried(c) } else { c }
}
fn two_lists() -> Causes {
    let mut c = carried(now());
    c.entering.current.push(invite("d", "C PA", "1 1", "0"));
    c
}

/// Claim: Each name and position matters independently (´conv:pnacts:names´), (´verif:pnacts:rows´).
/// Evidence: Omitting each member and changing either extreme separately exposes unchecked columns.
/// ´claim:pnacts:act-columns´
/// ´test:unit:act-columns´
#[test]
fn act_columns() {
    let mut runs = Runs::default();
    for (i, &(f, ends, names, _)) in FAMILIES[..17].iter().enumerate() {
        for old in [false, true] {
            runs.row(&format!("{f} {old}"), || {
                let c = either(old, subject(i));
                let at = if i == 0 { 1 } else { 2 };
                let fails = |tail: &str, why: &str, proof: Proof, edit: &dyn Fn(&mut Act)| {
                    let mut c = c.clone();
                    edit(ca(&mut c, old, at));
                    refuse(&c, old, at, tail, why, proof);
                };
                for (k, n) in names.split_whitespace().enumerate() {
                    fails("mandatory", "missing", coord(f, n), &|a| drop(a.mandatory.remove(k)));
                    for x in ["2", "-2"] {
                        fails("mandatory", "range", bounds(f, n, x, |v| dated(old, v)), &|a| {
                            a.mandatory[k].value.number = fraction(x);
                        });
                    }
                }
                if let Some((n, _)) = names.split_once(' ') {
                    fails("mandatory", "missing", coord(f, n), &|a| a.mandatory.clear());
                }
                let more = if names.contains("effort") { "attachment" } else { "effort" };
                fails("mandatory", "extra", coord(f, more), &|a| {
                    a.mandatory.push(Named {
                        name: name(more),
                        value: dated(old, "1"),
                    });
                });
                let lost = if ends.contains(' ') {
                    one(key(6, "A"))
                } else {
                    leg(triple("Binary", ends, 0))
                };
                fails("incidence", "missing", lost, &|a| a.incidence.clear());
            });
        }
    }
    runs.finish();
}

fn empty() -> Causes {
    let mut c = now();
    c.entering.current.clear();
    c.entering.gross.clear();
    c.frame.anchors.clear();
    c
}
pub(super) fn small(p: &mut StandingRules) {
    p.families.truncate(2);
    p.coordinates.truncate(2);
    p.masses.truncate(2);
}

/// A row, its change to the standing rules, the field, its row, the reason and the evidence.
type Gap = (
    &'static str,
    fn(&mut StandingRules),
    &'static str,
    Option<u32>,
    &'static str,
    Proof,
);
#[rustfmt::skip]
fn gaps() -> [Gap; 12] {
    let none = || (None, Row);
    let number = |x| (None, One(Operand::Number(fraction(x))));
    let (reference, enthusiasm) = ("standing_rules.families[Reference]", "standing_rules.coordinates[Reference,enthusiasm]");
    [
        ("Neither", |p| { small(p); p.families.clear(); }, "standing_rules.families[Registration]", None, "missing", none()),
        ("ByClips", |p| { small(p); p.families.push(name("Leave")); }, reference, None, "missing", none()),
        ("ByMass", |p| { let bid = p.masses.remove(11); small(p); p.masses.push(bid); }, reference, None, "missing", none()),
        ("ByCoordinate", |p| { let bid = p.coordinates.remove(18); small(p); p.coordinates.push(bid); }, reference, None, "missing", none()),
        ("MassGap", |p| { p.families.reverse(); p.masses.remove(4); p.masses.remove(2); }, "standing_rules.masses[Publish]", None, "range", mass_sum("0",&inputs::t())),
        ("WrongMass", |p| p.masses[12].value = q("1/2"), "standing_rules.masses[Participant]", None, "range", mass_sum("1/2",&inputs::t())),
        ("NarrowClip low", |p| p.coordinates[13].lower = q("0"), "standing_rules.coordinates.lower", Some(13), "setting", number("0")),
        ("NarrowClip high", |p| { publish_first(p); p.coordinates[5].upper = q("1/2"); },
            "standing_rules.coordinates.upper", Some(5), "setting", number("1/2")),
        ("NoNames", |p| drop(p.coordinates.drain(2..4)), enthusiasm, None, "missing", none()),
        ("NoNames later", |p| { p.coordinates.drain(2..4); p.families.remove(16); p.masses.remove(16); }, enthusiasm, None, "missing", none()),
        ("ForeignName", |p| { publish_first(p); p.coordinates[5].name = name("relevance"); },
            "standing_rules.coordinates", Some(5), "extra", coord("Invitation", "relevance")),
        ("Later", |p| { p.families.truncate(17); p.coordinates.truncate(21); }, "standing_rules.families[Accept]", None, "missing", none()),
    ]
}
fn publish_first(p: &mut StandingRules) {
    p.families[..5].rotate_right(1);
    p.coordinates[..7].rotate_right(1);
}

/// Claim: A declaration is complete even without writers (´dec:pnacts:declared´).
/// Evidence: A mass, a clip, a coordinate and each list alone independently trigger the first omission. Each family in turn
/// lacks its clip, its mass or one name, and the place has to say which.
/// ´claim:pnacts:act-declarations´
/// ´test:unit:act-declarations´
#[test]
fn act_declarations() {
    let mut runs = Runs::default();
    let fails = |mut c: Causes, edit: &dyn Fn(&mut StandingRules), field: &str, row, why: &str, proof: Proof| {
        edit(&mut c.standing_rules);
        stop(&c, &record(&c), why, &[(field.to_owned(), row, proof)]);
    };
    runs.row("All", || {
        let mut c = empty();
        let p = &mut c.standing_rules;
        p.families.reverse();
        p.masses.reverse();
        p.coordinates.reverse();
        good(&c);
        let p = &mut c.standing_rules;
        for mass in &mut p.masses {
            mass.domain = key(5, std::str::from_utf8(&mass.family.bytes).unwrap());
        }
        let domains = p.masses.iter().map(|mass| mass.domain.clone());
        p.weights = domains.map(|name| Named { name, value: q("1") }).collect();
        good(&c);
    });
    for family in ["Accept", "Ratify"] {
        runs.row(&format!("Later {family}"), || {
            let mut c = now();
            c.entering.current[2] = row("c", family, "PA", "1 1");
            refuse(&c, false, 2, "target", "kind", one(node("PA")));
        });
    }
    for (id, edit, field, row, why, proof) in gaps() {
        runs.row(id, || fails(empty(), &edit, field, row, why, proof));
    }
    for old in [false, true] {
        runs.row(&format!("ByAct {old}"), || {
            let field = "standing_rules.families[Reference]";
            fails(either(old, now()), &small, field, None, "missing", (None, Row));
        });
    }
    runs.row("MassGap late", || {
        let mut c = now();
        c.entering.current[2].mandatory[0].value.number = fraction("2");
        c.standing_rules.masses.remove(4);
        refuse(
            &c,
            false,
            2,
            "mandatory",
            "range",
            bounds("Invitation", "urgency", "2", |v| dated(false, v)),
        );
    });
    for (i, &(f, _, names, _)) in FAMILIES.iter().enumerate().skip(2) {
        runs.row(&format!("Last {f}"), || {
            let lacks = |edit: &dyn Fn(&mut StandingRules), field: &str, why| fails(empty(), edit, field, None, why, (None, Row));
            let clips = format!("standing_rules.families[{f}]");
            lacks(&|p| drop(p.families.remove(i)), &clips, "missing");
            fails(
                empty(),
                &|p| drop(p.masses.remove(i)),
                &format!("standing_rules.masses[{f}]"),
                None,
                "range",
                mass_sum("0", &inputs::t()),
            );
            for n in names.split_whitespace() {
                let edit = |p: &mut StandingRules| p.coordinates.retain(|x| x.family != name(f) || x.name != name(n));
                lacks(&edit, &format!("standing_rules.coordinates[{f},{n}]"), "missing");
            }
        });
    }
    runs.finish();
}

// The act at 2 as the row changes it, and the reason and the answer. In the sheet its first state is an Invitation.
#[rustfmt::skip]
fn defect(c: &mut Causes, old: bool, id: &str) -> (&'static str, Answer) {
    let a = if old { &mut c.entering.prior[2] } else { &mut c.entering.current[2] };
    let begin = |end: &str, position| triple("A", end, position);
    let close = |end: &str, position| triple("T", end, position);
    let role = |x: &str| one(key(6, x));
    let invited = |n: &str| coord("Invitation", n);
    let twice = Shown::Positions(0, 2);
    let (tail, why, proof) = match id {
        "WrongTarget" => { a.target = node("C"); a.incidence.push(begin("C", 0)); ("target", "kind", one(node("C"))) }
        "WrongEnd" => {
            a.incidence = vec![begin("C", 0), close("C", 0), begin("C", 0)];
            ("incidence.endpoint", "kind", incident(close("C", 0), One(K(node("C")))))
        }
        "Twice" => { a.incidence.push(begin("C", 0)); ("incidence", "duplicate", incident(begin("C", 0), twice)) }
        "TwiceUnknown" => { a.incidence.push(begin("C", 0)); a.target.tag = 9; ("incidence", "duplicate", incident(begin("C", 0), twice)) }
        "NameTwice" => { a.mandatory.push(a.mandatory[0].clone()); a.incidence.pop(); ("mandatory", "duplicate", (invited("urgency").0, twice)) }
        "UnknownFamily" => {
            a.family = name("Other"); a.target = node("A"); a.incidence = vec![triple("Binary", "A", 0)];
            ("family", "name", one(name("Other")))
        }
        "OldRole" => { a.incidence[1] = triple("Binary", "PA", 1); a.mandatory.remove(0); ("incidence.role", "name", leg(triple("Binary", "PA", 1))) }
        "OldRoleAstray" => { a.incidence[1] = triple("Binary", "C", 1); ("incidence.role", "name", leg(triple("Binary", "C", 1))) }
        "NoColumnA" => { a.incidence[0] = triple("Z", "PA", 0); ("incidence.role", "name", leg(triple("Z", "PA", 0))) }
        "NoColumnT" => { a.incidence[1] = triple("Z", "C", 1); ("incidence.role", "name", leg(triple("Z", "C", 1))) }
        "PairRoleA" | "PairRoleT" => {
            a.family = name("Publish"); a.contextual.clear();
            a.mandatory = vec![Named { name: name("attachment"), value: dated(old, "1/4") }];
            a.incidence = vec![triple(&id[8..], "PA", 0)];
            ("incidence.role", "name", leg(triple(&id[8..], "PA", 0)))
        }
        "Half" => {
            a.incidence.pop(); a.mandatory.remove(0); a.completion = Completion::Incomplete(vec![key(6, "T")]);
            ("completion", "form", (None, One(Operand::Completion(a.completion.clone()))))
        }
        "Rename" => { a.mandatory[0].name = name("effort"); ("mandatory", "extra", invited("effort")) }
        "WrongMap" => {
            a.family = name("Tag"); a.target = node("Y"); a.incidence = vec![begin("PA", 0), close("Y", 1)];
            a.mandatory = vec![Named { name: name("confidence"), value: dated(old, "1/4") }];
            a.contextual = vec![Named { name: name("relevance"), value: dated(old, "1") }];
            ("mandatory", "missing", coord("Tag", "relevance"))
        }
        "FalseRoot" => {
            let done = a.completion.clone();
            *a = Act { author: actor("A"), source: actor("A"), completion: done, ..row("c", "Leave", "PA", "") };
            c.frame.anchors[0].registration = act("c");
            return ("anchor", ("frame.anchors".to_owned(), Some(0), one(act("c"))));
        }
        "RangeFirst" => {
            a.mandatory[0].value.number = fraction("2"); a.source = actor("A"); a.incidence.pop();
            ("mandatory", "range", bounds("Invitation", "urgency", "2", |v| dated(old, v)))
        }
        "TooLate" => {
            a.source = actor("A"); a.incidence.remove(0); a.completion = Completion::Complete(inputs::s());
            ("completion", "boundary", if old { one(inputs::s()) } else { (None, change(K(inputs::t()), K(inputs::s()))) })
        }
        "Author" => { a.source = actor("A"); a.incidence.remove(0); ("source", "source", (None, change(K(actor("B")), K(actor("A"))))) }
        "NoA" => { a.incidence.remove(0); ("incidence", "missing", role("A")) }
        "NoAT" => { a.incidence = vec![close("PA", 1), close("PB", 1)]; ("incidence", "missing", role("A")) }
        "OtherA" => { a.incidence = vec![begin("D", 0), begin("C", 0)]; ("incidence", "extra", leg(begin("D", 0))) }
        "NoT" => { a.incidence.pop(); ("incidence", "missing", role("T")) }
        "OtherT" => { a.incidence.push(close("PB", 1)); ("incidence", "extra", leg(close("PB", 1))) }
        "OtherPerson" => {
            a.incidence = vec![begin("C", 1), close("PB", 0)];
            ("incidence.endpoint", "endpoint", incident(close("PB", 0), One(K(node("PA")))))
        }
        "BothPlaces" => { a.incidence = vec![begin("C", 1), close("PA", 0)]; ("incidence.position", "position", leg(begin("C", 1))) }
        "PlaceOfT" => { a.incidence[1].position = 0; ("incidence.position", "position", leg(close("PA", 0))) }
        _ => panic!("{id}"),
    };
    (why, (field(old, tail), Some(2), proof))
}

/// Claim: A half or swapped act has a first witness even in history (´tab:pnacts:tests´), (´conv:pnacts:missing´).
/// Evidence: Each change hides a later one or distinguishes the two roles.
/// ´claim:pnacts:act-priority´
/// ´test:unit:act-priority´
#[test]
fn act_priority() {
    let mut runs = Runs::default();
    let rows = "WrongTarget WrongEnd Twice TwiceUnknown NameTwice UnknownFamily OldRole OldRoleAstray NoColumnA NoColumnT \
        PairRoleA PairRoleT Half Rename WrongMap FalseRoot RangeFirst TooLate Author NoA NoAT OtherA NoT OtherT \
        OtherPerson BothPlaces PlaceOfT";
    for id in rows.split_whitespace() {
        for old in [false, true] {
            runs.row(&format!("{id} {old}"), || {
                let mut c = either(old, now());
                let (why, answer) = defect(&mut c, old, id);
                stop(&c, &record(&c), why, &[answer]);
            });
        }
    }
    let late = (field(true, "incidence"), Some(2), one(key(6, "T")));
    let fresh = (field(false, "incidence"), Some(0), one(key(6, "A")));
    for (id, lost, answers) in [("OldFirst", 1, vec![late.clone()]), ("TwoHalves", 0, vec![late, fresh])] {
        runs.row(id, || {
            let mut c = two_lists();
            c.entering.prior[2].incidence.pop();
            c.entering.current[0].incidence.remove(lost);
            stop(&c, &record(&c), "missing", &answers);
        });
    }
    runs.finish();
}

// The copy of the act at 2 as the row changes it, its field and each answer that is right.
#[rustfmt::skip]
fn copied(copy: &mut Causes, old: bool, id: &str) -> (&'static str, Vec<Proof>) {
    let gone = |l: Incidence| { let at = Some(Position(l.position)); incident(l, Both { expected: at, actual: None }) };
    let added = |l: Incidence| { let at = Some(Position(l.position)); incident(l, Both { expected: None, actual: at }) };
    let other = |n: &str, caller: &str, here: &str| (coord("Invitation", n).0, change(V(dated(old, caller)), V(dated(old, here))));
    let chat = || triple("A", "C", 0);
    let person = || triple("T", "PA", 1);
    if id == "OldFirst" {
        let d = &mut copy.entering.current[0];
        d.target = node("PB"); d.incidence[1] = triple("T", "PB", 1);
    }
    let a = ca(copy, old, 2);
    match id {
        "OtherChat" => { let new = triple("A", "D", 0); a.incidence[0] = new.clone(); ("incidence", vec![gone(chat()), added(new)]) }
        "OtherLast" => { let new = triple("T", "PB", 1); a.incidence[1] = new.clone(); ("incidence", vec![gone(person()), added(new)]) }
        "OtherPosition" => { let new = triple("T", "PA", 0); a.incidence[1] = new.clone(); ("incidence", vec![gone(person()), added(new)]) }
        "LegGone" => { a.incidence.pop(); ("incidence", vec![gone(person())]) }
        "LegTwice" => { a.incidence.push(chat()); ("incidence", vec![added(chat())]) }
        "TargetFirst" => {
            a.target = node("PB"); a.incidence[1] = triple("T", "PB", 1);
            ("target", vec![(None, change(K(node("PA")), K(node("PB"))))])
        }
        "NamesMoved" => {
            a.mandatory[0].value.number = fraction("1"); a.mandatory[1].value.number = fraction("1/4");
            ("mandatory", vec![other("urgency", "1/4", "1"), other("formality", "1", "1/4")])
        }
        _ => { a.contextual[0].value.number = fraction("1"); ("contextual", vec![other("relevance", "0", "1")]) }
    }
}

/// Claim: Every leg and both maps bind the copy (´conv:pnacts:copy´), (´conv:pnacts:values´).
/// Evidence: Moving a row changes no association. A changed triple can expose either side.
/// ´claim:pnacts:act-binding´
/// ´test:unit:act-binding´
#[test]
fn act_binding() {
    let mut runs = Runs::default();
    let rows = "OtherChat OtherLast OtherPosition LegGone LegTwice TargetFirst NamesMoved Context ContextGap Turned";
    let both = rows.split_whitespace().flat_map(|id| [(id, false), (id, true)]);
    for (id, old) in both.chain([("OldFirst", true)]) {
        runs.row(&format!("{id} {old}"), || {
            let mut c = if id == "OldFirst" { two_lists() } else { either(old, now()) };
            if id == "ContextGap" {
                c.standing_rules.families.remove(16);
                c.standing_rules.masses.remove(16);
            }
            if id == "NamesMoved" {
                ca(&mut c, old, 2).mandatory[0].value.number = fraction("1/4");
            }
            let mut r = record(&c);
            if id == "Turned" {
                ca(&mut r.causes.0, old, 2).incidence.reverse();
                return success(&c, &r, true);
            }
            let (tail, proofs) = copied(&mut r.causes.0, old, id);
            let answers: Vec<_> = proofs.into_iter().map(|proof| (field(old, tail), Some(2), proof)).collect();
            stop(&c, &r, "binding", &answers);
        });
    }
    runs.finish();
}

/// Claim: Kind and identity are different checks (´tab:pnacts:changed´).
/// Evidence: Changing just one end prevents a valid nonperson from hiding a broken leg.
/// ´claim:pnacts:act-node-changes´
/// ´test:unit:act-node-changes´
#[test]
fn act_node_changes() {
    let mut runs = Runs::default();
    let about = |i: usize, target: Option<&str>, end: Option<&str>| {
        let mut c = subject(1);
        small(&mut c.standing_rules);
        let a = &mut c.entering.current[i];
        a.target = target.map_or_else(|| a.target.clone(), node);
        a.incidence[0].endpoint = end.map_or_else(|| a.incidence[0].endpoint.clone(), node);
        c
    };
    for n in ["I", "C", "Y", "L", "M", "O", "R", "S"] {
        runs.row(n, || {
            passes(&about(2, Some(n), Some(n)), &with_c("Opinion", "1 1/4", "B"));
            for (c, end, target) in [(about(2, Some(n), None), "PA", n), (about(2, None, Some(n)), n, "PA")] {
                let proof = incident(triple("Binary", end, 0), One(K(node(target))));
                refuse(&c, false, 2, "incidence.endpoint", "endpoint", proof);
            }
        });
    }
    runs.row("KindAlone", || {
        kind(&about(2, Some("A"), None), true, 2, node("A"));
        kind(&about(2, None, Some("A")), false, 2, node("A"));
        kind(&about(1, None, Some("M")), false, 1, node("M"));
    });
    runs.finish();
}
