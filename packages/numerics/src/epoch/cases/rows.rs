//! The rows of a Trial as Check reads them (´verif:pnwidth:trial-rows´), (´verif:pnwidth:trial-entry´). Each changes one
//! Trial and says how Check ends. The epochs write their Actors in capitals, so A is the Key of kind 1 with that byte.
//! The capacity and order controls use the same hand Trial.
use super::super::account::{Phase, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::questions::stop;
use super::*;
use crate::epoch::reason::Reason;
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

const T: &str = "record.image";
const K: &str = "record.image.actor";
const P: &str = "record.image.point";
const R: &str = "record.image.range";
const L: &str = "record.image.range.lower";
const H: &str = "record.image.range.upper";
// The rows of the two Actors.
const A: usize = 0;
const B: usize = 1;

/// The last finding: place, position, person, reason and what it shows.
type Last = (&'static str, Option<u32>, &'static str, &'static str, &'static str);
type ZeroEdit = fn(&mut Vec<ZeroRow>);
type Reading = (&'static str, fn(&mut Vec<TrialRow>), Last);
type Edit = fn(&mut Record, &mut Vec<TrialRow>);

const ACCEPTED: Last = ("", None, "", "", "");
const NO_ATTEMPT: Last = ("record.attempts", Some(0), "", "missing", "rung 1");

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

/// The last row fixes the origin that a waiting kind of a Trial has to share.
#[rustfmt::skip]
const KINDS: &[(&str, Edit, Last)] = &[
    ("SurplusKind", |r, v| { r.attempts[0].support = write::range("0", "4"); v[A].actor = key(2, "A"); }, (K, Some(0), "", "kind", "2 A")),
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
    ("AttemptKindFirst", |r, v| { r.attempts[0].rung.boundary = key(2, "0"); v[A].actor = key(2, "A"); }, ("record.attempts.rung", Some(0), "", "kind", "2 0")),
    ("KindBeforeCausesRepeated", |r, v| { r.causes.0.entering.gross.extend_from_within(B..); v[A].actor = key(2, "A"); }, (K, Some(0), "", "kind", "2 A")),
    ("CausesRepeatedFirst", |r, v| { r.causes.0.entering.gross.extend_from_within(B..); v.push(v[A].clone()); }, ("entering.gross", Some(2), "", "duplicate", "1, 2")),
    ("CausesUnknownWaits", |r, v| { r.causes.0.frame.successor = key(9, "1"); v.push(v[A].clone()); }, (K, Some(2), "", "duplicate", "0, 2")),
    ("AttemptUnknown", |r, _| if let Support::Range(x) = &mut r.attempts[0].support { x.boundary = key(9, "0"); }, ("record.attempts.support", Some(0), "", "kind", "9 0")),
];

/// `AttemptSize` fixes the origin that an oversized number of a Trial has to share.
#[rustfmt::skip]
const EPOCH: &[(&str, &str, Part, Edit, Last)] = &[
    ("SurplusTrial", "WideSupport", Equilibrium, |_, _| {}, (T, None, "", "extra", "ZeroAnchor, Trial")),
    ("AttemptFirst", "TrialFirst", Attempts, |r, v| { r.attempts.clear(); v[B].point.number = number("01"); }, NO_ATTEMPT),
    ("AttemptSize", "TrialFirst", Attempts, |r, _| r.attempts[0].support = write::range(&BOUNDARY[1], "1"), ("record.attempts.support.lower", Some(0), "", "size", "Z")),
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
pub(super) fn trial() -> Vec<TrialRow> {
    vec![row("A", "1", "1 1"), row("B", "9/10", "9/10 1")]
}

/// Z is 2⁴⁰⁹⁶, the first number that is too large (´alg:pnwidth:fits´).
fn number(text: &str) -> Fraction {
    fraction(if text == "Z" { BOUNDARY[1].as_str() } else { text })
}

/// What a row shows in words. A misplaced or unknown Key stands as its kind and its byte.
fn word(text: &str) -> Operand {
    match text {
        "ZeroAnchor" => Operand::Image(ImageTag::ZeroAnchor),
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
pub(super) fn finding(part: Part, (field, index, who, reason, text): Last) -> Finding {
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
    let waits = matches!(reason, "size" | "limit" | "exact") || text.starts_with("9 ");
    Finding {
        part,
        place: if field == "account" { ACCOUNT } else { place(field, index) },
        subject,
        state: if waits { Unresolved } else { Defective },
        reason: Some(Reason::expected(reason)),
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
    let origin = match why {
        Reason::KIND | Reason::EXACT => Origin::Input,
        Reason::LIMIT if want.place == ACCOUNT => Origin::Limit,
        _ => Origin::Backend,
    };
    // How much was requested is known only from the answer, and `exhausted` bounds it from below.
    let kind = spent.map_or(FaultKind::Unsupported, |(category, limits)| {
        limits::exhausted(fault, receipt, category, limits);
        fault.kind
    });
    assert_eq!(*fault, stop(receipt, kind, want.place, why, origin));
    let import = want.part == Association && why == Reason::LIMIT;
    assert_eq!(fault.phase, if import { Phase::Preparation } else { Phase::Verification });
}

/// The reader alone with the hull of A and this second one.
fn ask(image: &Image, tag: ImageTag, (who, low): (&str, &str), work: u64) -> Reply<(Vec<Finding>, Result<(), Conclusion>)> {
    let hull = |who, low| Hull {
        actor: actor(who),
        least: q(low),
        greatest: q("1"),
    };
    let account = fence::opened(Check, ROOM - OPENING.storage, work);
    check::probe::image(account, image, tag, &t(), &[hull("A", "1"), hull(who, low)])
}

/// The reader against the last finding of a row. It answers with the work of the reader.
fn read(image: &Image, tag: ImageTag, hull: (&str, &str), work: u64, last: Last) -> u64 {
    let reply = ask(image, tag, hull, work);
    let paid = fence::charged(&reply.receipt).work;
    if last == ACCEPTED {
        assert_eq!(reply.result, (vec![], Ok(())));
        return paid;
    }
    let (found, end) = reply.result;
    let want = finding(
        if matches!(last.3, "kind" | "duplicate") {
            Association
        } else {
            Equilibrium
        },
        last,
    );
    assert_eq!(found, std::slice::from_ref(&want));
    let limits = Limits {
        work: OPENING.work + work,
        ..AMPLE
    };
    let spent = (want.reason == Some(Reason::LIMIT)).then_some((Category::Work, limits));
    ends(&want, &end.unwrap_err(), &reply.receipt, spent);
    paid
}

/// The whole call on an epoch with this Trial. Before the last finding stands everything of the earlier parts.
fn call(id: &str, part: Part, edit: Edit, last: Last, spent: Option<(Category, Limits)>) -> Receipt {
    call_image(
        id,
        part,
        |r| {
            let mut v = trial();
            edit(r, &mut v);
            Image::Trial(v)
        },
        last,
        spent,
    )
}

fn call_image(
    id: &str,
    part: Part,
    change: impl FnOnce(&mut Record) -> Image,
    last: Last,
    spent: Option<(Category, Limits)>,
) -> Receipt {
    let (mut r, mut before) = if let Some(row) = wire::find(id) {
        row.before_image()
    } else {
        (input(id).1, replay::before_stop(id))
    };
    r.image = change(&mut r);
    before.retain(|f| f.part < part);
    let reply = check::run(&r.causes.0, &r, spent.map_or(AMPLE, |(_, limits)| limits));
    let (found, prefix) = reply.result.findings.split_last().unwrap();
    let mut want = finding(part, last);
    // For a repeated Key the position of either row is right (´tab:pnfirst:reasons´).
    if let Some(Detail::Refusal(w)) = &want.detail
        && let Shown::Positions(i, _) = w.shown
        && found.place.row == Some(i)
    {
        want.place.row = Some(i);
    }
    registrations::compare_prefix(&r.causes.0, prefix, &before);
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
            let tag = match name {
                "TrialAfterZero" => ImageTag::Unique,
                _ => ImageTag::Trial,
            };
            read(&image, tag, hull, room, last);
        });
    }
    let (image, hull) = (Image::Trial(trial()), ("B", "9/10"));
    runs.row("LastComparison", || {
        let work = read(&image, ImageTag::Trial, hull, room, ACCEPTED);
        read(&image, ImageTag::Trial, hull, work - 1, (P, Some(1), "", "limit", ""));
    });
    // The amounts at which the person changes belong to the reader. Only their order is demanded.
    runs.row("WorkShort", || {
        let work = read(&image, ImageTag::Trial, hull, room, ACCEPTED);
        let mut named: Vec<_> = (0..work)
            .map(|left| {
                let [found]: [Finding; 1] = ask(&image, ImageTag::Trial, hull, left).result.0.try_into().unwrap();
                let shown = (found.state, found.reason, found.evidence, found.detail);
                assert_eq!(shown, (Unresolved, Some(Reason::LIMIT), vec![], None), "with {left} left");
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
    let (c, mut r) = input("NoAttempt");
    // The marker control imports only its tag. All three records lack the same attempt.
    r.image = Image::Unique;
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
        let limits = Limits {
            read: paid.usage.read - 1,
            ..AMPLE
        };
        let last = ("account", None, "", "limit", "");
        call("TrialFirst", Association, single, last, Some((Category::Read, limits)));
    });
    runs.finish();
}

/// Claim: The selection of the attempt decides which Image belongs here (´alg:pnwidth:trial-form´).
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
                let limits = Limits {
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

/// Every row of a constant image begins with these claims, inside the hulls [1, 1] and [1/2, 1].
fn good() -> Vec<ZeroRow> {
    vec![zero_row("A", "1"), zero_row("B", "37/50 3/4")]
}

/// Claim: The selection fixes the required tag before the range texts are read (´alg:pnwidth:constant-form´).
/// Evidence: Each pair of different tags and each first difference has its own refusal.
/// ´test:unit:constant-form´
#[test]
fn constant_form() {
    use ImageTag::ZeroAnchor;
    let mut runs = Runs::default();
    let test = |v, last| read(&Image::ZeroAnchor(v), ZeroAnchor, ("B", "1/2"), ROOM - OPENING.work, last);
    #[rustfmt::skip]
    let table: &[(&str, ZeroEdit,Last)] = &[
        ("Outside", |_|{}, ACCEPTED),
        ("Outside", |v| v[1]=zero_row("B","-1 2"), ACCEPTED),
        ("Outside", |v| v[1]=zero_row("B","0"), ACCEPTED),
        ("LeftToRight", |v| drop(v.remove(0)), (K,Some(0),"","missing","A")),
        ("LeftToRight", |v| v.truncate(1), (K,Some(1),"","missing","B")),
        ("LeftToRight", |v| v.push(zero_row("C","1")), (K,Some(2),"","extra","C")),
        ("LeftToRight", |v| v.swap(0,1), (K,Some(0),"","missing","A")),
        ("Subject", |v| v[1].range.quantity=Count, (R,Some(1),"B","quantity","Ratio, Count")),
        ("Subject", |v| v[1].range.boundary=s(), (R,Some(1),"B","use","Today, Next")),
        ("Subject", |v| v[1].range.vintage=s(), (R,Some(1),"B","vintage","Today, Next")),
        ("WhoFirst", |v| {v.truncate(1);v[0].range.lower=number("01");}, (K,Some(1),"","missing","B")),
        ("WhoFirst", |v| {v[0]=zero_row("A","2 1");v[1].range.upper=number("01");}, (H,Some(1),"B","spelling","01")),
        ("WhoFirst", |v| {v[0].range.lower=number("Z");v[1].range.upper=number("01");}, (H,Some(1),"B","spelling","01")),
        ("SizeFirst", |v| v[0].range.lower=number("Z"), (L,Some(0),"A","size","Z")),
        ("SizeFirst", |v| {v[0].range.lower=number("Z");v[1]=zero_row("B","1 0");}, (L,Some(0),"A","size","Z")),
        ("SizeFirst", |v| v[0]=zero_row("A","2 1"), (R,Some(0),"A","order","2 ≤ 1")),
    ];
    for &(name, edit, last) in table {
        runs.row(name, || {
            let mut v = good();
            edit(&mut v);
            test(v, last);
        });
    }
    for (i, who) in [(0, "A"), (1, "B")] {
        for field in [L, H] {
            runs.row("EachText", || {
                let mut v = good();
                let r = &mut v[i].range;
                *if field == L { &mut r.lower } else { &mut r.upper } = number("01");
                test(v, (field, Some(u32::try_from(i).unwrap()), who, "spelling", "01"));
            });
        }
    }
    tag_order(&mut runs);
    runs.finish();
}

fn tag_order(runs: &mut Runs) {
    use ImageTag::{Trial, Unique, ZeroAnchor};
    let mut bad = good();
    bad[0].range.lower = number("01");
    let mut trial = trial();
    trial[1].point.number = number("01");
    let (a, bad_trial) = (Image::ZeroAnchor(bad), Image::Trial(trial));
    let mut b = good();
    b[1].range.lower = number("01");
    let wrong_b = Image::ZeroAnchor(b);
    let same = Image::ZeroAnchor(vec![zero_row("A", "1"), zero_row("B", "1")]);
    #[rustfmt::skip]
    let tags = [
        ("UniqueWanted",Unique,&same,"extra","Unique, ZeroAnchor"),
        ("UniqueWanted",Unique,&a,"extra","Unique, ZeroAnchor"), ("UniqueWanted",Unique ,&bad_trial,"extra","Unique, Trial"),
        ("TrialWanted",Trial,&Image::Unique,"missing","Trial, Unique"), ("TrialWanted",Trial,&wrong_b,"missing","Trial, ZeroAnchor"),
        ("AnchorWanted",ZeroAnchor,&Image::Unique,"exact","ZeroAnchor, Unique"), ("AnchorWanted",ZeroAnchor ,&bad_trial,"extra","ZeroAnchor, Trial"),
        ("AnchorWanted",ZeroAnchor,&Image::Trial(vec![]),"extra","ZeroAnchor, Trial"),
    ];
    for (name, tag, image, why, shown) in tags {
        runs.row(name, || {
            let low = match tag {
                Unique => "1",
                Trial => "9/10",
                ZeroAnchor => "1/2",
            };
            read(image, tag, ("B", low), ROOM - OPENING.work, (T, None, "", why, shown));
        });
    }
    runs.row("Between", || {
        read(
            &Image::ZeroAnchor(good()),
            ZeroAnchor,
            ("C", "1/2"),
            ROOM - OPENING.work,
            (K, Some(1), "", "extra", "B"),
        );
    });
    for (name, kind, repeat, reason) in [
        ("Kinds", 2, false, "kind"),
        ("Kinds", 9, false, "kind"),
        ("Kinds", 9, true, "duplicate"),
        ("Between", 1, true, "duplicate"),
        ("Kinds", 1, false, "duplicate"),
    ] {
        runs.row(name, || {
            let mut v = good();
            v[0].actor = key(kind, "A");
            if kind == 1 {
                v[1] = v[0].clone();
            } else if repeat {
                v.push(v[1].clone());
            }
            let last = match kind {
                1 => (K, Some(1), "", reason, "0, 1"),
                2 => (K, Some(0), "", reason, "2 A"),
                _ if repeat => (K, Some(2), "", reason, "1, 2"),
                _ => (K, Some(0), "", reason, "9 A"),
            };
            let last = finding(Association, last);
            if kind == 1 && repeat {
                v[1] = zero_row("A", "1");
            }
            let reply = ask(
                &Image::ZeroAnchor(v),
                if repeat || kind != 1 { ZeroAnchor } else { Unique },
                ("B", "1/2"),
                ROOM - OPENING.work,
            );
            assert_eq!(reply.result.0, [last]);
        });
    }
    runs.row("BeforeAttempt", || {
        for repeated in [true, false] {
            call_image(
                "GridCap",
                if repeated { Association } else { Attempts },
                |r| {
                    r.attempts.clear();
                    let mut v = good();
                    if repeated {
                        v[1] = v[0].clone();
                    } else {
                        v[0] = zero_row("A", "2 1");
                    }
                    Image::ZeroAnchor(v)
                },
                if repeated {
                    (K, Some(1), "", "duplicate", "0, 1")
                } else {
                    NO_ATTEMPT
                },
                None,
            );
        }
    });
}

pub(super) fn zero_row(who: &str, pair: &str) -> ZeroRow {
    ZeroRow {
        actor: actor(who),
        range: row(who, "1", pair).range,
    }
}
