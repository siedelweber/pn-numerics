//! The rows of a Trial as Check reads them (´verif:pnwidth:trial-rows´), (´verif:pnwidth:trial-entry´). Each changes one
//! Trial and says how Check ends. The epochs write their Actors in capitals, so A is the Key of kind 1 with that byte.
//! Two more stand in write.rs: `TrialFirst` lacks the Trial that it needs, and `WideSupport` needs none.
use super::super::account::{Phase, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::questions::stop;
use super::*;
use FindingState::{Defective, Unresolved};
use Operation::Check;
use Part::{Association, Attempts, Equilibrium};
use Quantity::Count;
use Relation::{GreaterEqual as Ge, LessEqual as Le};
use assessment::{q, test};
use fence::ACCOUNT;
use inputs::{actor, input, s, t};
use operands::both;
use replay::place;

const T: &str = "Record.image";
const K: &str = "Record.image.actor";
const P: &str = "Record.image.point";
const R: &str = "Record.image.range";
const L: &str = "Record.image.range.low";
const H: &str = "Record.image.range.high";
// The rows of the two Actors.
const A: usize = 0;
const B: usize = 1;

/// The last finding: place, position, person, reason and what it shows.
type Last = (&'static str, Option<u32>, &'static str, &'static str, &'static str);
type Reading = (&'static str, fn(&mut Vec<TrialRow>), Last);
type Edit = fn(&mut Record, &mut Vec<TrialRow>);

const ACCEPTED: Last = ("", None, "", "", "");
const NO_ATTEMPT: Last = ("Record.attempts", Some(0), "", "missing", "rung 1");

#[rustfmt::skip]
const READER: &[Reading] = &[
    ("LeastEnd", |_| {}, ACCEPTED),
    ("GreatestEnd", |v| v[B] = row("B", "1", "-1 2"), ACCEPTED),
    ("ImageElsewhere", |v| v[B] = row("B", "9/10", "0 0"), ACCEPTED),
    // Tag and Actors
    ("UniqueAfterOne", |_| {}, (T, None, "", "missing", "Trial, Unique")),
    ("TrialAfterZero", |v| v[B].point.number = number("01"), (T, None, "", "extra", "Unique, Trial")),
    ("NoRows", Vec::clear, (K, Some(0), "", "missing", "A")),
    ("WithoutA", |v| drop(v.remove(A)), (K, Some(0), "", "missing", "A")),
    ("WithoutB", |v| v.truncate(1), (K, Some(1), "", "missing", "B")),
    ("WithC", |v| v.push(row("C", "1", "1 1")), (K, Some(2), "", "extra", "C")),
    ("Exchanged", |v| v.swap(A, B), (K, Some(0), "", "missing", "A")),
    ("LesserKey", |_| {}, (K, Some(1), "", "extra", "B")),
    ("GreaterKey", |v| v[B].actor = actor("C"), (K, Some(1), "", "missing", "B")),
    ("KeysBeforeNumbers", |v| { v.truncate(1); v[A].point.number = number("01"); }, (K, Some(1), "", "missing", "B")),
    // Quantities, dates and spelling
    ("PointQuantity", |v| v[B].point.quantity = Count, (P, Some(1), "B", "quantity", "Ratio, Count")),
    ("PointUse", |v| v[B].point.boundary = s(), (P, Some(1), "B", "use", "Today, Next")),
    ("PointVintage", |v| v[B].point.vintage = s(), (P, Some(1), "B", "vintage", "Today, Next")),
    ("ImageQuantity", |v| v[B].range.quantity = Count, (R, Some(1), "B", "quantity", "Ratio, Count")),
    ("ImageUse", |v| v[B].range.boundary = s(), (R, Some(1), "B", "use", "Today, Next")),
    ("ImageVintage", |v| v[B].range.vintage = s(), (R, Some(1), "B", "vintage", "Today, Next")),
    ("PointSpelling", |v| v[B].point.number = number("01"), (P, Some(1), "B", "spelling", "01")),
    ("LowSpelling", |v| v[B].range.lower = number("01"), (L, Some(1), "B", "spelling", "01")),
    ("HighSpelling", |v| v[B].range.upper = number("01"), (H, Some(1), "B", "spelling", "01")),
    ("Unreduced", |v| v[B].point.number = number("18/20"), (P, Some(1), "B", "spelling", "18/20")),
    ("PointQuantityFirst", |v| { v[B].point.quantity = Count; v[B].point.boundary = s(); }, (P, Some(1), "B", "quantity", "Ratio, Count")),
    ("PointUseFirst", |v| { v[B].point.boundary = s(); v[B].point.vintage = s(); }, (P, Some(1), "B", "use", "Today, Next")),
    ("PointDatesFirst", |v| { v[B].point.vintage = s(); v[B].point.number = number("01"); }, (P, Some(1), "B", "vintage", "Today, Next")),
    ("PointFirst", |v| { v[B].point.number = number("01"); v[B].range.quantity = Count; }, (P, Some(1), "B", "spelling", "01")),
    ("ImageQuantityFirst", |v| { v[B].range.quantity = Count; v[B].range.boundary = s(); }, (R, Some(1), "B", "quantity", "Ratio, Count")),
    ("ImageUseFirst", |v| { v[B].range.boundary = s(); v[B].range.vintage = s(); }, (R, Some(1), "B", "use", "Today, Next")),
    ("ImageDatesFirst", |v| { v[B].range.vintage = s(); v[B].range.lower = number("01"); }, (R, Some(1), "B", "vintage", "Today, Next")),
    ("LowFirst", |v| { v[B].range.lower = number("01"); v[B].range.upper = number("01"); }, (L, Some(1), "B", "spelling", "01")),
    ("RowFirst", |v| { v[A].range.upper = number("01"); v[B].point.quantity = Count; }, (H, Some(0), "A", "spelling", "01")),
    ("ReadingFirst", |v| { v[A].point = q("2"); v[B].range.upper = number("01"); }, (H, Some(1), "B", "spelling", "01")),
    // Numbers that are too large
    ("LowTooLarge", |v| v[B].range.lower = number("Z"), (L, Some(1), "B", "size", "Z")),
    ("HighTooLarge", |v| v[B].range.upper = number("Z"), (H, Some(1), "B", "size", "Z")),
    ("FirstTooLarge", |v| { v[B].point.number = number("Z"); v[B].range.lower = number("Z"); }, (P, Some(1), "B", "size", "Z")),
    ("SizeBeforeOrder", |v| { v[A].point.number = number("Z"); v[B] = row("B", "9/10", "1 0"); }, (P, Some(0), "A", "size", "Z")),
    ("SpellingBeforeSize", |v| { v[A].point.number = number("Z"); v[B].range.upper = number("01"); }, (H, Some(1), "B", "spelling", "01")),
    ("DateBeforeSize", |v| { v[A].point.number = number("Z"); v[B].range.vintage = s(); }, (R, Some(1), "B", "vintage", "Today, Next")),
    ("SameRowBeforeSize", |v| { v[B].range.lower = number("Z"); v[B].range.upper = number("01"); }, (H, Some(1), "B", "spelling", "01")),
    // Comparisons
    ("OrderFirst", |v| v[B] = row("B", "0", "1 0"), (R, Some(1), "B", "order", "1 ≤ 0")),
    ("EarlierHullFirst", |v| { v[A].point = q("2"); v[B] = row("B", "0", "1 0"); }, (P, Some(0), "A", "hull", "2 ≤ 1")),
    ("BelowHull", |v| v[B].point = q("0"), (P, Some(1), "B", "hull", "0 ≥ 9/10")),
    ("AboveHull", |v| v[B].point = q("2"), (P, Some(1), "B", "hull", "2 ≤ 1")),
    ("EarlierLeastFirst", |v| { v[A].point = q("0"); v[B].point = q("2"); }, (P, Some(0), "A", "hull", "0 ≥ 1")),
    ("AcrossTheWall", |v| v[B].point = q("0"), (P, Some(1), "B", "hull", "0 ≥ 1/20")),
];

/// The last row fixes the cause that a waiting kind of a Trial has to share.
#[rustfmt::skip]
const KINDS: &[(&str, Edit, Last)] = &[
    ("SurplusKind", |r, v| { r.attempts[0].mc = write::range("0", "4"); v[A].actor = key(2, "A"); }, (K, Some(0), "", "kind", "2 A")),
    ("ImageVintageKind", |_, v| v[A].range.vintage = key(2, "0"), (R, Some(0), "", "kind", "2 0")),
    ("ActorBeforeDates", |_, v| { v[A].actor = key(2, "A"); v[A].point.boundary = key(2, "0"); v[A].range.boundary = key(2, "0"); }, (K, Some(0), "", "kind", "2 A")),
    ("PointBeforeImage", |_, v| { v[A].point.boundary = key(2, "0"); v[A].range.boundary = key(2, "1"); }, (P, Some(0), "", "kind", "2 0")),
    ("RowBeforeRow", |_, v| { v[A].range.boundary = key(2, "0"); v[B].actor = key(2, "B"); }, (R, Some(0), "", "kind", "2 0")),
    ("KindBeforeRepeated", |_, v| { v.push(v[A].clone()); v[2].point.boundary = key(2, "0"); }, (P, Some(2), "", "kind", "2 0")),
    ("UnknownActor", |_, v| v[A].actor = key(9, "B"), (K, Some(0), "", "kind", "9 B")),
    ("UnknownPointVintage", |_, v| v[A].point.vintage = key(9, "0"), (P, Some(0), "", "kind", "9 0")),
    ("FirstUnknown", |_, v| { v[A].range.boundary = key(9, "0"); v[B].actor = key(9, "B"); }, (R, Some(0), "", "kind", "9 0")),
    ("UnknownThenMisplaced", |_, v| { v[A].actor = key(9, "A"); v[B].point.boundary = key(2, "0"); }, (P, Some(1), "", "kind", "2 0")),
    ("UnknownThenRepeated", |_, v| { v[A].actor = key(9, "A"); v.push(v[B].clone()); }, (K, Some(2), "", "duplicate", "1, 2")),
    ("RepeatedNotLesser", |_, v| v[B].actor = actor("A"), (K, Some(1), "", "duplicate", "0, 1")),
    ("RepeatedBeforeAttempt", |r, v| { r.attempts.clear(); v.push(v[A].clone()); }, (K, Some(2), "", "duplicate", "0, 2")),
    ("AttemptKindFirst", |r, v| { r.attempts[0].rung.boundary = key(2, "0"); v[A].actor = key(2, "A"); }, ("Record.attempts.rung", Some(0), "", "kind", "2 0")),
    ("KindBeforeCausesRepeated", |r, v| { r.causes.entering.completed.extend_from_within(B..); v[A].actor = key(2, "A"); }, (K, Some(0), "", "kind", "2 A")),
    ("CausesRepeatedFirst", |r, v| { r.causes.entering.completed.extend_from_within(B..); v.push(v[A].clone()); }, ("Entering.F", Some(2), "", "duplicate", "1, 2")),
    ("CausesUnknownWaits", |r, v| { r.causes.frame.successor = key(9, "1"); v.push(v[A].clone()); }, (K, Some(2), "", "duplicate", "0, 2")),
    ("AttemptUnknown", |r, _| if let Support::Range(x) = &mut r.attempts[0].mc { x.boundary = key(9, "0"); }, ("Record.attempts.support", Some(0), "", "kind", "9 0")),
];

/// `AttemptSize` fixes the cause that an oversized number of a Trial has to share.
#[rustfmt::skip]
const EPOCH: &[(&str, &str, Part, Edit, Last)] = &[
    ("WholeHulls", "TrialFirst", Equilibrium, |_, _| {}, ("Epoch.trial", None, "", "trial", "")),
    ("SurplusTrial", "WideSupport", Equilibrium, |_, _| {}, (T, None, "", "extra", "Unique, Trial")),
    ("AttemptFirst", "TrialFirst", Attempts, |r, v| { r.attempts.clear(); v[B].point.number = number("01"); }, NO_ATTEMPT),
    ("AttemptSize", "TrialFirst", Attempts, |r, _| r.attempts[0].mc = write::range(&BOUNDARY[1], "1"), ("Record.attempts.support.low", Some(0), "", "size", "Z")),
    ("WidthZero", "Q1", Equilibrium, |_, v| v[B] = row("B", "1", "1 1"), (T, None, "", "extra", "Unique, Trial")),
    ("StorageShort", "TrialFirst", Equilibrium, |_, v| v[B].point = q("2"), (P, Some(1), "B", "hull", "2 ≤ 1")),
];

pub(super) fn row(who: &str, point: &str, ends: &str) -> TrialRow {
    TrialRow {
        actor: actor(who),
        point: q(point),
        range: fence::dated(trial::interval(ends)),
    }
}

/// Every row begins with this Trial. The hulls are [1, 1] for A and [9/10, 1] for B.
fn trial() -> Vec<TrialRow> {
    vec![row("A", "1", "1 1"), row("B", "9/10", "9/10 1")]
}

/// Z is 2⁴⁰⁹⁶, the first number that is too large (´alg:pnwidth:fits´).
fn number(text: &str) -> Fraction {
    fraction(if text == "Z" { BOUNDARY[1].as_str() } else { text })
}

/// What a row shows in words. A misplaced or unknown Key stands as its kind and its byte.
fn word(text: &str) -> Operand {
    match text {
        "Trial" => Operand::Image(ImageTag::Trial),
        "Unique" => Operand::Image(ImageTag::Unique),
        "Ratio" => Operand::Quantity(Quantity::Ratio),
        "Count" => Operand::Quantity(Count),
        "Today" => Operand::Key(t()),
        "Next" => Operand::Key(s()),
        "A" | "B" | "C" => Operand::Key(actor(text)),
        "rung 1" => Operand::Value(q("1")),
        _ => match text.split_once(' ') {
            Some((kind, byte)) => Operand::Key(key(kind.parse().unwrap(), byte)),
            None => Operand::Number(number(text)),
        },
    }
}

/// A comparison stands in the evidence, everything else in the witness (´conv:pnfirst:witness´).
fn finding(part: Part, (field, index, who, reason, text): Last) -> Finding {
    let subject = (!who.is_empty()).then(|| actor(who));
    let failed = |(sign, relation): (&str, Relation)| {
        let (left, right) = text.split_once(sign)?;
        Some(test(subject.clone(), q(left), relation, q(right), false))
    };
    let evidence: Vec<_> = [(" ≤ ", Le), (" ≥ ", Ge)].into_iter().filter_map(failed).collect();
    let witness = match text.split_once(", ") {
        _ if text.is_empty() || !evidence.is_empty() => None,
        Some((i, j)) if reason == "duplicate" => Some(Shown::Positions(i.parse().unwrap(), j.parse().unwrap())),
        Some((expected, actual)) => Some(both(word(expected), word(actual))),
        None => Some(Shown::One(word(text))),
    };
    let waits = matches!(reason, "size" | "limit" | "trial") || text.starts_with("9 ");
    Finding {
        part,
        place: if field == "account" { ACCOUNT } else { place(field, index) },
        subject,
        state: if waits { Unresolved } else { Defective },
        reason: Some(reason),
        evidence,
        detail: witness.map(|shown| Detail::Refusal(Box::new(Witness { within: None, shown }))),
    }
}

/// The ending that belongs to a finding. Only a spent limit brings its category and the limits of the call.
fn ends(want: &Finding, end: &Conclusion, receipt: &Receipt, spent: Option<(Category, Limits)>) {
    let Conclusion::NotEstablished(fault) = end else {
        assert_eq!((end, want.state), (&Conclusion::Invalid, Defective));
        return;
    };
    assert_eq!(want.state, Unresolved);
    let why = want.reason.unwrap();
    let cause = match why {
        "kind" | "trial" => Cause::Input,
        "limit" if want.place == ACCOUNT => Cause::Limit,
        _ => Cause::Nrz,
    };
    // How much was requested is known only from the answer, and `exhausted` bounds it from below.
    let kind = spent.map_or(FaultKind::Unsupported, |(category, limits)| {
        limits::exhausted(fault, receipt, category, limits);
        fault.kind
    });
    assert_eq!(*fault, stop(receipt, kind, want.place, why, cause));
    let import = want.part == Association && why == "limit";
    assert_eq!(fault.phase, if import { Phase::Preparation } else { Phase::Verification });
}

/// The reader alone with the hull of A and this second one.
fn ask(image: &Image, positive: bool, (who, low): (&str, &str), work: u64) -> Reply<(Vec<Finding>, Result<(), Conclusion>)> {
    let hull = |who, low| Hull {
        actor: actor(who),
        least: q(low),
        greatest: q("1"),
    };
    let account = fence::opened(Check, ROOM - OPENING.storage, work);
    check::probe::trial(account, image, positive, &t(), &[hull("A", "1"), hull(who, low)])
}

/// The reader against the last finding of a row. It answers with the work of the reader.
fn read(image: &Image, positive: bool, hull: (&str, &str), work: u64, last: Last) -> u64 {
    let reply = ask(image, positive, hull, work);
    let paid = fence::charged(&reply.receipt).work;
    if last == ACCEPTED {
        assert_eq!(reply.result, (vec![], Ok(())));
        return paid;
    }
    let (found, end) = reply.result;
    let want = finding(Equilibrium, last);
    assert_eq!(found, std::slice::from_ref(&want));
    let limits = Usage {
        work: OPENING.work + work,
        ..AMPLE
    };
    let spent = (want.reason == Some("limit")).then_some((Category::Work, limits));
    ends(&want, &end.unwrap_err(), &reply.receipt, spent);
    paid
}

/// The whole call on an epoch with this Trial. Before the last finding stands everything of the earlier parts.
fn call(id: &str, part: Part, edit: Edit, last: Last, spent: Option<(Category, Limits)>) -> Receipt {
    let (_, mut r) = input(id);
    let mut rows = trial();
    edit(&mut r, &mut rows);
    r.image = Image::Trial(rows);
    let mut before = replay::before_stop(id);
    before.retain(|f| f.part < part);
    let reply = check::run(&r.causes, &r, spent.map_or(AMPLE, |(_, limits)| limits));
    let (found, prefix) = reply.result.findings.split_last().unwrap();
    let mut want = finding(part, last);
    // For a repeated Key the position of either row is right (´tab:pnfirst:reasons´).
    if let Some(Detail::Refusal(w)) = &want.detail
        && let Shown::Positions(i, _) = w.shown
        && found.place.row == Some(i)
    {
        want.place.row = Some(i);
    }
    registrations::compare_prefix(&r.causes, prefix, &before);
    assert_eq!((found, reply.result.reached), (&want, part));
    ends(&want, &reply.result.conclusion, &reply.receipt, spent);
    reply.receipt
}

/// Claim: Check reads the tag, the Actors and every number of a Trial in this order and compares only then
/// (´alg:pnwidth:trial-form´), (´alg:pnwidth:trial-values´). A limit on work names the person whose row is next or being read
/// (´conv:pnfirst:witness´).
/// Evidence: One or two changes by hand for each test, three Trials that pass and every amount of work too little for the first.
/// ´test:unit:trial-reader´
#[test]
fn trial_reader() {
    let room = ROOM - OPENING.work;
    let mut runs = Runs::default();
    for &(name, change, last) in READER {
        runs.row(name, || {
            let mut rows = trial();
            change(&mut rows);
            let image = match name {
                "UniqueAfterOne" => Image::Unique,
                _ => Image::Trial(rows),
            };
            let hull = match name {
                "LesserKey" => ("C", "9/10"),
                "AcrossTheWall" => ("B", "1/20"),
                _ => ("B", "9/10"),
            };
            read(&image, name != "TrialAfterZero", hull, room, last);
        });
    }
    runs.row("LastComparison", || {
        let image = Image::Trial(trial());
        let work = read(&image, true, ("B", "9/10"), room, ACCEPTED);
        read(&image, true, ("B", "9/10"), work - 1, (P, Some(1), "", "limit", ""));
    });
    // The amounts at which the person changes belong to the reader. Only their order is demanded.
    runs.row("WorkShort", || {
        let image = Image::Trial(trial());
        let work = read(&image, true, ("B", "9/10"), room, ACCEPTED);
        let mut named: Vec<_> = (0..work)
            .map(|left| {
                let [found]: [Finding; 1] = ask(&image, true, ("B", "9/10"), left).result.0.try_into().unwrap();
                let shown = (found.state, found.reason, found.evidence, found.detail);
                assert_eq!(shown, (Unresolved, Some("limit"), vec![], None), "with {left} left");
                found.subject
            })
            .collect();
        named.dedup();
        assert_eq!(named, [None, Some(actor("A")), Some(actor("B")), None]);
    });
    runs.finish();
}

/// Claim: Association tests the kinds of every Trial before the repeated Keys of the causes, and its repeated Actors after them
/// (´alg:pnwidth:trial-keys´).
/// Evidence: Kinds and repeated Keys compete in pairs, in the Trial, the attempt and the causes.
/// ´test:unit:association-rows´
#[test]
fn association_rows() {
    let mut runs = Runs::default();
    for &(name, edit, last) in KINDS {
        runs.row(name, || {
            call("TrialFirst", Association, edit, last, None);
        });
    }
    runs.finish();
}

/// Claim: On import a Trial pays for its tag, its list and ten fields in each row (´def:pnwidth:trial-rows´).
/// Evidence: Check refuses the missing attempt of three records that differ only in their Image, and one byte less to read
/// ends the import.
/// ´test:unit:trial-payments´
#[test]
fn trial_payments() {
    #[rustfmt::skip]
    let [empty, single]: [Edit; 2] = [
        |r, v| { r.attempts.clear(); v.clear(); },
        |r, v| { r.attempts.clear(); v.truncate(1); },
    ];
    let (c, r) = input("NoAttempt");
    let one = check::run(&c, &r, AMPLE).receipt.phases[0];
    let two = call("TrialFirst", Attempts, empty, NO_ATTEMPT, None).phases[0];
    let paid = call("TrialFirst", Attempts, single, NO_ATTEMPT, None);
    let three = paid.phases[0];
    let mut runs = Runs::default();
    runs.row("EmptyTrialPaid", || {
        assert_eq!((two.read - one.read, two.work - one.work), (16, 1));
    });
    runs.row("RowPaid", || {
        assert_eq!((three.read - two.read, three.work - two.work), (168, 10));
        assert_eq!(three.storage - two.storage, size_of::<TrialRow>() as u64 + 8);
    });
    runs.row("ImportShort", || {
        let limits = Usage {
            read: paid.usage.read - 1,
            ..AMPLE
        };
        let last = ("account", None, "", "limit", "");
        call("TrialFirst", Association, single, last, Some((Category::Read, limits)));
    });
    runs.finish();
}

/// Claim: The selection of the attempt decides which Image belongs here, and an accepted Trial ends before its map
/// (´alg:pnwidth:trial-form´), (´conv:pnwidth:trial-join´).
/// Evidence: One Trial at both selections and at width zero, beside an attempt that is refused, and one byte too little for a
/// comparison whose Actor is paid.
/// ´test:unit:trial-epoch´
#[test]
fn trial_epoch() {
    let mut runs = Runs::default();
    for &(name, id, part, edit, last) in EPOCH {
        runs.row(name, || {
            let paid = call(id, part, edit, last, None);
            if name == "StorageShort" {
                let limits = Usage {
                    storage: paid.usage.storage - 1,
                    ..AMPLE
                };
                let last = ("account", None, "B", "limit", "");
                call(id, part, edit, last, Some((Category::Storage, limits)));
            }
        });
    }
    runs.finish();
}
