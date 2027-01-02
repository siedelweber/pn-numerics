//! Both readings of paired acts (´tab:pnacts:families´).
use super::*;
use Operation::{Check, Evaluate};
use assessment::count;
use fence::opened;
use history::{AMPLE, success};
use history_books::listed;
use inputs::{act, actor, gross, name, note, registration};
use spread::act_bases;

mod cells;
mod defects;
pub(super) mod epochs;
mod sale;

// Family, payload letters along the path, mandatory columns and recipient.
#[rustfmt::skip]
pub(super) const FAMILIES:[(&str,&str,&str,&str);19]=[
("Registration","PB","","—"),
("Opinion","PA","polarity reaction","A"),
("Reference","R PA","enthusiasm effort","A"),
("Invitation","C PA","urgency formality","A"),
("Publish","PA","attachment","B"),
("Owner","PA","attachment","B"),
("Affinity","PA","association attraction","B"),
("Join Request","PA","urgency formality","B"),
("Tag","PA Y","relevance confidence","B"),
("Review","PA L","enthusiasm effort","B"),
("Send","C M","importance","B"),
("Bid","I O","generosity urgency","B"),
("Participant","C D","interactivity responsibility","B"),
("Withdraw","PA","","B"),
("Rescind","PA","","B"),
("Leave","PA","","B"),
("De-invite","C PA","","B"),
("Accept","A","comfort equity","B"),
("Ratify","A","comfort equity","B"),
];

fn node(x: &str) -> Key {
    let tag = match x {
        "PA" | "PB" | "PN" => return key(2, &x[1..]),
        "S" => return key(15, "A"),
        "A" => 1,
        "I" => 4,
        "C" | "D" => 10,
        "Y" => 11,
        "L" => 12,
        "M" => 13,
        "O" => 14,
        "R" => 15,
        _ => panic!("{x}"),
    };
    key(tag, x)
}
fn triple(role: &str, end: &str, position: u32) -> Incidence {
    Incidence {
        role: key(6, role),
        endpoint: node(end),
        position,
    }
}
pub(super) fn now() -> Causes {
    let mut c = history::example("Start");
    c.present.capacity = count("5");
    c.entering.gross[1] = gross("B", "160/37");
    for (f, _, names, _) in &FAMILIES[2..] {
        let mut mass = c.standing_rules.masses[0].clone();
        mass.family = name(f);
        c.standing_rules.masses.push(mass);
        c.standing_rules.families.push(name(f));
        for n in names.split_whitespace() {
            let mut coord = c.standing_rules.coordinates[0].clone();
            coord.family = name(f);
            coord.name = name(n);
            c.standing_rules.coordinates.push(coord);
        }
    }
    for a in &mut c.entering.current[..2] {
        a.target.bytes.remove(0);
        a.incidence[0].endpoint = a.target.clone();
    }
    for a in &mut c.frame.anchors {
        a.profile.bytes.remove(0);
    }
    c.entering.current[2] = invite("c", "C PA", "1 1", "0");
    c
}
// The numbers that the sheet gives to one name and to two.
fn values(names: &str) -> &'static str {
    ["", "1/4", "1 1/4"][names.split_whitespace().count()]
}
fn named(f: &str, xy: &str) -> Vec<Named> {
    let names = FAMILIES.iter().find(|r| r.0 == f).unwrap().2;
    assert_eq!(names.split_whitespace().count(), xy.split_whitespace().count());
    names
        .split_whitespace()
        .zip(xy.split_whitespace())
        .map(|(n, x)| note(n, x))
        .collect()
}
pub(super) fn row(id: &str, f: &str, ends: &str, xy: &str) -> Act {
    let mut a = registration(id, "B", "B");
    a.family = name(f);
    a.incidence = if let Some((x, y)) = ends.split_once(' ') {
        vec![triple("A", x, 0), triple("T", y, 1)]
    } else {
        vec![triple("Binary", ends, 0)]
    };
    a.target = a.incidence.last().unwrap().endpoint.clone();
    a.mandatory = named(f, xy);
    a
}
pub(super) fn invite(id: &str, ends: &str, xy: &str, relevance: &str) -> Act {
    let mut a = row(id, "Invitation", ends, xy);
    a.contextual.push(note("relevance", relevance));
    a
}
// Now with the c of a family. Without one b itself is the act of the row.
fn subject(i: usize) -> Causes {
    let (f, ends, names, _) = FAMILIES[i];
    let mut c = now();
    c.entering.current.truncate(2);
    if i > 0 {
        c.entering.current.push(row("c", f, ends, values(names)));
    }
    c
}
// Then, where every act is a prior one and B has paid 3/37 for each of its own.
pub(super) fn carried(mut c: Causes) -> Causes {
    let mut next = history::example("Return");
    next.standing_rules = c.standing_rules;
    next.frame.anchors = c.frame.anchors;
    next.present.capacity = c.present.capacity;
    let paid = format!("{}/37", 3 * (c.entering.current.len() - 1));
    next.entering.prior_amounts[0] = PriorAmounts {
        actor: actor("B"),
        gross: c.entering.gross[1].amount.clone(),
        debit: gross("B", &paid).amount,
    };
    next.entering.gross = c.entering.gross;
    next.entering.current.clear();
    for a in &mut c.entering.current {
        a.completion = Completion::Complete(history::old());
        for n in a.mandatory.iter_mut().chain(&mut a.contextual) {
            n.value.vintage = history::old();
        }
    }
    next.entering.prior = c.entering.current;
    sound::set_price(&mut next, "3/37");
    next
}

pub(super) fn cell(ids: &str, f: &str, xy: &str, to: &str) -> Cell {
    Cell {
        author: actor(if ids == "a" { "A" } else { "B" }),
        recipient: actor(to),
        acts: ids.chars().map(|x| act(&x.to_string())).collect(),
        coordinates: named(f, xy),
    }
}
pub(super) fn roots() -> Vec<Cell> {
    vec![cell("a", "Registration", "", "A"), cell("b", "Registration", "", "B")]
}
pub(super) fn with_c(f: &str, xy: &str, to: &str) -> Vec<Cell> {
    let mut v = roots();
    v.push(cell("c", f, xy, to));
    v
}
fn good(c: &Causes) {
    success(c, &record(c), false);
}
pub(super) fn check_cells(c: &Causes, want: &[Cell]) {
    cells::groups(c, want);
    let (made, _, end) = history::books(c);
    assert_eq!(made.unwrap(), want);
    let mut grouped = want.to_vec();
    grouped.sort_by_key(|x| x.author.clone());
    assert_eq!(end.unwrap(), grouped);
}
fn passes(c: &Causes, want: &[Cell]) {
    good(c);
    check_cells(c, want);
}
fn ledgers(c: &Causes) -> (Ledger, Vec<Finding>) {
    let a = |side| opened(side, 1 << 62, 1 << 62);
    let made = evaluate::tests::family_ledger(&mut a(Evaluate), c);
    let (findings, result) = check::probe::family_ledger(a(Check), c, &record(c)).result;
    result.unwrap();
    (made, findings)
}
fn check_book(c: &Causes, want: &Ledger) {
    let (book, findings) = ledgers(c);
    assert_eq!(&book, want);
    for (i, x) in want.authors.iter().enumerate() {
        assert_eq!(findings[i + 2].detail, Some(history_books::ledger_entry(want, x.clone())));
    }
    assert_eq!(
        findings[want.authors.len() + 2].detail,
        Some(Detail::Totals(Box::new(want.total.clone())))
    );
}
// B holds 1600 and owes 30 for each of these acts, which are all current or all prior.
fn billed(c: &Causes, letters: &'static str) {
    let n = i32::try_from(letters.len()).unwrap();
    let (fee, left) = (30 * n, 1600 - 30 * n);
    #[rustfmt::skip]
    let rows = if c.entering.prior.is_empty() { [
        ("A", "a", [0, 0, 0, 0, 30, 1, 30, 30, 30, 0, 1], &[][..]),
        ("B", letters, [0, 0, 0, 0, 1600, n, fee, 1600, fee, left, n], &[]),
        ("Total", "", [0, 0, 0, 0, 1630, n + 1, fee + 30, 1630, fee + 30, left, n + 1], &[]),
    ] } else { [
        ("A", "", [30, 30, 1, 0, 0, 0, 0, 30, 30, 0, 1], &[][..]),
        ("B", "", [1600, fee, n, left, 0, 0, 0, 1600, fee, left, n], &[]),
        ("Total", "", [1630, fee + 30, n + 1, left, 0, 0, 0, 1630, fee + 30, left, n + 1], &[]),
    ] };
    check_book(c, &listed(c, &rows));
}

/// Claim: Each listed act pays once and goes by the named end (´tab:pnacts:families´), (´verif:pnacts:rows´).
/// Evidence: Positive signs on an anchored Profile expose an unearned transfer even for singleton pairs. At the next
/// boundary the same act keeps its cell, and only the date of the coordinates moves.
/// ´claim:pnacts:act-families´
/// ´test:unit:act-families´
#[test]
fn act_families() {
    let mut runs = Runs::default();
    for (i, &(f, _, names, to)) in FAMILIES[..17].iter().enumerate() {
        let xy = values(names);
        let want = |xy: &str, to: &str| if i == 0 { roots() } else { with_c(f, xy, to) };
        runs.row(f, || {
            for c in [subject(i), carried(subject(i))] {
                passes(&c, &want(xy, to));
                billed(&c, if i == 0 { "b" } else { "bc" });
            }
        });
        runs.row(&format!("{f} Twin"), || {
            let (mut c, mut v) = (subject(i), want(xy, to));
            let mut twin = c.entering.current.last().unwrap().clone();
            let id = if i == 0 { "c" } else { "d" };
            twin.identity = act(id);
            c.entering.current.push(twin);
            if to == "A" {
                v[2] = cell("cd", f, "1 1/2", to);
            } else {
                v.push(cell(id, f, xy, "B"));
            }
            passes(&c, &v);
            billed(&c, if i == 0 { "bc" } else { "bcd" });
        });
        if names.contains(' ') {
            runs.row(&format!("{f} ValuesTurned"), || {
                let mut c = subject(i);
                c.entering.current[2].mandatory.reverse();
                passes(&c, &want(xy, to));
            });
        }
        if !names.is_empty() {
            runs.row(&format!("{f} Minus"), || {
                let mut c = subject(i);
                c.entering.current[2].mandatory.last_mut().unwrap().value.number = fraction("-1/2");
                passes(&c, &want(if names.contains(' ') { "1 -1/2" } else { "-1/2" }, "B"));
            });
        }
    }
    runs.finish();
}

/// Claim: Each end takes the nodes of its column and no others (´tab:pnacts:families´), (´conv:pnacts:node´).
/// Evidence: Every tag up to the first one behind the last stands once at each end. The target changes with the last leg and
/// has to show before it.
/// ´claim:pnacts:act-ends´
/// ´test:unit:act-ends´
#[test]
fn act_ends() {
    let mut runs = Runs::default();
    for (i, &(f, ends, ..)) in FAMILIES[..17].iter().enumerate() {
        for leg in 0..ends.split(' ').count() {
            let kinds: &[u8] = match (f, leg) {
                ("Registration", _) | ("Invitation" | "De-invite", 1) => &[2],
                ("Bid", 0) => &[4],
                ("Invitation" | "De-invite" | "Send", 0) | ("Participant", _) => &[10],
                ("Tag", 1) => &[11],
                ("Review", 1) => &[12],
                ("Send", 1) => &[13],
                ("Bid", 1) => &[14],
                _ => &[2, 4, 10, 11, 12, 13, 14, 15],
            };
            runs.row(&format!("{f} {leg}"), || {
                for tag in 0..=16 {
                    let mut c = subject(i);
                    let at = c.entering.current.len() - 1;
                    let a = &mut c.entering.current[at];
                    let end = key(tag, if i == 0 { "B" } else { "z" });
                    a.incidence[leg].endpoint = end.clone();
                    let target = leg + 1 == a.incidence.len();
                    if target {
                        a.target = end.clone();
                    }
                    if kinds.contains(&tag) {
                        good(&c);
                    } else {
                        defects::kind(&c, target, at, end);
                    }
                }
            });
        }
    }
    runs.finish();
}

/// Claim: Named signs alone decide an anchored allocation (´conv:pnacts:values´), (´alg:pnacts:recipient´).
/// Evidence: Each context varies beside the same mandatory facts and two paths return to the same node.
/// ´claim:pnacts:act-beside´
/// ´test:unit:act-beside´
#[test]
fn act_beside() {
    for (f, path, to) in [
        ("Reference", "PA PA", "A"),
        ("Participant", "C C", "B"),
        ("Invitation", "C PB", "B"),
    ] {
        let mut c = now();
        c.entering.current[2] = row("c", f, path, "1 1/4");
        passes(&c, &with_c(f, "1 1/4", to));
    }
    for (i, k, x) in [
        (3, "relevance", "0"),
        (3, "relevance", "-2"),
        (12, "continuity", "-2"),
        (8, "relevance", "-2"),
    ] {
        let mut c = subject(i);
        c.entering.current[2].contextual.push(note(k, x));
        let v = with_c(FAMILIES[i].0, "1 1/4", FAMILIES[i].3);
        passes(&c, &v);
        if i == 3 {
            act_bases(32, &v, "AA 2, BA 1/2, BB 2");
        }
    }
}
