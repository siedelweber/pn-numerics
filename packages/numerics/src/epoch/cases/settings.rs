//! Settings in both projections (´alg:pnset:read´).
use super::*;
use Operand::{Key as K, Number as N, Value as V};
use Operation::{Check, Evaluate};
use Relation::{Greater as G, GreaterEqual as Ge, Less as L, LessEqual as Le};
use Shown::{Both, Compared, One, Positions};
use assessment::{count, q, test};
use inputs::name;

mod chains;
mod epochs;
mod long;
mod prices;
mod scores;

const A: &str = "controller.absolute_cap";
const R: &str = "controller.relative_cap";
const H: &str = "controller.deadband";
const LIMIT: &str = "controller.next_representation.limit";
const BASE: &str = "standing_rules.self_base";
const MARGIN: &str = "standing_rules.margin";
const DEPTH: &str = "standing_rules.depth";
const RUNGS: &str = "standing_rules.rungs";
const WEIGHTS: &str = "standing_rules.weights";
const SHARES: &str = "standing_rules.masses";
const OPINION: &str = "standing_rules.masses[Opinion]";
const REGISTRATION: &str = "standing_rules.masses[Registration]";

fn domain(k: &str) -> Key {
    key(5, k)
}

fn weight(k: &str, n: &str) -> Named {
    Named {
        name: domain(k),
        value: q(n),
    }
}

fn mass(f: &str, k: &str, n: &str) -> Mass {
    Mass {
        family: name(f),
        domain: domain(k),
        value: q(n),
    }
}

/// Replaces these weights and leaves the other rows and their places.
fn weights(p: &mut StandingRules, rows: &[(&str, &str)]) {
    for (k, n) in rows {
        p.weights.iter_mut().find(|w| w.name == domain(k)).unwrap().value = q(n);
    }
}

/// Replaces all shares of this family where they stood.
fn shares(p: &mut StandingRules, family: &str, v: &[(&str, &str)]) {
    let pos = p.masses.iter().position(|m| m.family == name(family)).unwrap();
    p.masses.retain(|m| m.family != name(family));
    p.masses.splice(pos..pos, v.iter().map(|(k, n)| mass(family, k, n)));
}

fn caps(c: &mut Causes, a: &str, r: &str, h: &str) {
    c.controller.absolute_cap = q(a);
    c.controller.relative_cap = q(r);
    c.controller.deadband = q(h);
}

fn split(c: &mut Causes) {
    let p = &mut c.standing_rules;
    p.self_base = q("1/2");
    p.weights = vec![weight("X", "1"), weight("Y", "5"), weight("Z", "1/2"), weight("U", "0")];
    p.masses = vec![
        mass("Registration", "Z", "1"),
        mass("Opinion", "X", "1/4"),
        mass("Opinion", "Y", "3/4"),
    ];
    caps(c, "1/10", "1/4", "0");
}

/// The epoch Empty.
fn empty() -> Causes {
    let mut c = base();
    c.present.capacity = count("3");
    c.present.policy = q("1");
    split(&mut c);
    c
}

/// Puts this Opinion in the place of c. It refers to nothing.
fn opinion(c: &mut Causes, author: &str, target: &str, [x, y]: [&str; 2]) {
    c.entering.current.truncate(2);
    opinion_inputs::opinion(c, "c", author, target, x, y);
    let act = &mut c.entering.current[2];
    act.act_references.clear();
    act.profile_references.clear();
}

/// The epoch Row.
fn row() -> Causes {
    let mut c = history::example("Start");
    opinion(&mut c, "A", "PB", ["1/4", "1/4"]);
    c.entering.gross = vec![inputs::gross("A", "80/37"), inputs::gross("B", "77/37")];
    c.present.capacity = count("3");
    c.present.policy = q("1");
    split(&mut c);
    c
}

/// The place, the reason and what stands beside it.
type Defect = (Place, &'static str, Shown);

fn at(field: &'static str, i: Option<u32>) -> Place {
    replay::place(field, i)
}

/// A comparison that fails. Its bound decides the reason.
fn edge(f: &'static str, i: Option<u32>, l: &str, op: Relation, r: &str) -> Defect {
    let why = match (f, &op) {
        (RUNGS, _) => "order",
        (_, G) if r == "0" => "positive",
        (_, Ge) if r == "0" => "nonnegative",
        _ => "range",
    };
    (at(f, i), why, Compared(vec![test(None, q(l), op, q(r), false)]))
}

/// Claim: Each bound applies even in silence (´tab:pnset:tests´).
/// Evidence: Every line runs in Row and in Empty. The failed comparison is the same, and those before it follow the epoch
/// (´conv:pnfirst:witness´).
/// ´claim:pnset:bounds-cases´
/// ´test:unit:bounds-cases´
#[test]
fn bounds_cases() {
    #[rustfmt::skip]
    let taken = [
        ("Least", "1/4096", "1/4096", "0", "1/4096", "1/4096", "0"),
        ("Greatest", "1000000", "2047/2048", "4095/4096", "1000000", "1000000", "1000000"),
        ("Weightless", "1/10", "1/4", "0", "1/2", "0", "0"),
    ];
    let mut runs = Runs::default();
    for original in [row(), empty()] {
        for (id, a, r, h, s, y, u) in taken {
            runs.row(id, || {
                let mut c = original.clone();
                caps(&mut c, a, r, h);
                let p = &mut c.standing_rules;
                p.self_base = q(s);
                weights(p, &[("Y", y), ("U", u)]);
                if id == "Weightless" {
                    weights(p, &[("X", "0"), ("Z", "0")]);
                }
                history::success(&c, &record(&c), false);
            });
        }
        refused(&original, &mut runs);
        repaired(&original, &mut runs);
    }
    runs.finish();
}

/// A change of the causes and the refusal that it has to give.
type Spoiled = (&'static str, fn(&mut Causes), Defect);

fn refused(original: &Causes, runs: &mut Runs) {
    #[rustfmt::skip]
    let rows: [Spoiled; 21] = [
        ("Minus", |c| c.controller.absolute_cap = q("-1"), edge(A, None, "-1", G, "0")),
        ("Minus", |c| c.controller.relative_cap = q("-1/4"), edge(R, None, "-1/4", G, "0")),
        ("Minus", |c| c.controller.deadband = q("-1/20"), edge(H, None, "-1/20", Ge, "0")),
        ("Minus", |c| c.standing_rules.self_base = q("-1"), edge(BASE, None, "-1", G, "0")),
        ("Minus", |c| c.standing_rules.margin = q("-5/2"), edge(MARGIN, None, "-5/2", G, "1")),
        ("Nought", |c| c.controller.relative_cap = q("0"), edge(R, None, "0", G, "0")),
        ("Nought", |c| c.standing_rules.margin = q("0"), edge(MARGIN, None, "0", G, "1")),
        ("Above", |c| c.controller.relative_cap = q("5/4"), edge(R, None, "5/4", L, "1")),
        ("Above", |c| c.controller.deadband = q("9/8"), edge(H, None, "9/8", L, "1")),
        ("Cancel", |c| shares(&mut c.standing_rules, "Opinion", &[("X", "-1/4"), ("Y", "5/4")]),
            edge(SHARES, Some(1), "-1/4", Ge, "0")),
        ("Half", |c| shares(&mut c.standing_rules, "Opinion", &[("X", "1/4"), ("Y", "1/4")]),
            edge(OPINION, None, "1/2", Ge, "1")),
        ("Half", |c| shares(&mut c.standing_rules, "Opinion", &[("X", "1/2")]), edge(OPINION, None, "1/2", Ge, "1")),
        ("Double", |c| shares(&mut c.standing_rules, "Opinion", &[("X", "1"), ("Y", "1")]), edge(OPINION, None, "2", Le, "1")),
        ("Nearly", |c| shares(&mut c.standing_rules, "Opinion", &[("X", "1/2"), ("Y", "576460752303423489/1152921504606846976")]),
            edge(OPINION, None, "1152921504606846977/1152921504606846976", Le, "1")),
        ("NoShare", |c| shares(&mut c.standing_rules, "Opinion", &[]), edge(OPINION, None, "0", Ge, "1")),
        ("WeightsByKey", |c| weights(&mut c.standing_rules, &[("X", "-3"), ("U", "-1")]), edge(WEIGHTS, Some(3), "-1", Ge, "0")),
        ("SharesByKey", |c| c.standing_rules.masses = vec![
                mass("Registration", "U", "-1"), mass("Opinion", "Y", "-2"), mass("Opinion", "X", "-3"),
            ], edge(SHARES, Some(2), "-3", Ge, "0")),
        ("FirstMissing", |c| c.standing_rules.weights.retain(|w| w.name != domain("X") && w.name != domain("Z")),
            (at(SHARES, Some(0)), "missing", One(K(domain("Z"))))),
        ("ZeroMissing", |c| {
                c.standing_rules.weights.remove(0);
                shares(&mut c.standing_rules, "Opinion", &[("X", "0"), ("Y", "1")]);
            }, (at(SHARES, Some(1)), "missing", One(K(domain("X"))))),
        ("TwiceWeight", |c| c.standing_rules.weights.push(weight("X", "2")),
            (at(WEIGHTS, Some(0)), "duplicate", Positions(0, 4))),
        ("TwiceShare", |c| c.standing_rules.masses.push(mass("Opinion", "Y", "0")),
            (at(SHARES, Some(2)), "duplicate", Positions(2, 3))),
    ];
    for (id, spoil, want) in rows {
        runs.row(id, || {
            let mut c = original.clone();
            spoil(&mut c);
            depth::declarations(&c, &record(&c), Some(want));
        });
    }
}

/// The ladder Repair. A run has the fault of its own line and those of all lines below it.
fn repaired(original: &Causes, runs: &mut Runs) {
    let setting = |field, n: &str| (at(field, None), "setting", One(N(fraction(n))));
    let later = |n: &str| ratio(n, &inputs::s());
    let error = Compared(vec![test(None, later("1/100"), Le, later("0"), false)]);
    #[rustfmt::skip]
    let lines: [Spoiled; 14] = [
        ("Repair 1", |c| drop(c.standing_rules.weights.remove(2)), (at(SHARES, Some(0)), "missing", One(K(domain("Z"))))),
        ("Repair 2", |c| c.standing_rules.rungs.insert(0, q("1")), edge(RUNGS, Some(1), "1", L, "1")),
        ("Repair 3", |c| c.controller.absolute_cap = q("0"), edge(A, None, "0", G, "0")),
        ("Repair 4", |c| c.controller.relative_cap = q("1"), edge(R, None, "1", L, "1")),
        ("Repair 5", |c| c.controller.deadband = q("1"), edge(H, None, "1", L, "1")),
        ("Repair 6", |c| c.standing_rules.self_base = q("0"), edge(BASE, None, "0", G, "0")),
        // The margin has one number only. Up to here it is this one and not that of line 14.
        ("Repair 7", |c| c.standing_rules.margin = q("1"), edge(MARGIN, None, "1", G, "1")),
        ("Repair 8", |c| weights(&mut c.standing_rules, &[("U", "-1")]), edge(WEIGHTS, Some(3), "-1", Ge, "0")),
        ("Repair 9", |c| c.standing_rules.masses[1].value = q("-1/4"), edge(SHARES, Some(1), "-1/4", Ge, "0")),
        ("Repair 10", |c| c.standing_rules.masses[2].value = q("5/4"), edge(OPINION, None, "3/2", Le, "1")),
        ("Repair 11", |c| c.standing_rules.masses[0].value = q("1/2"), edge(REGISTRATION, None, "1/2", Ge, "1")),
        ("Repair 12", |c| declared::declare(&mut c.controller.next_representation, &declared::wall("0", "1/100", "0")),
            (at(LIMIT, None), "setting", error)),
        ("Repair 13", |c| c.standing_rules.depth = count("3"), setting(DEPTH, "3")),
        ("Repair 14", |c| c.standing_rules.margin = q("6/5"), setting(MARGIN, "6/5")),
    ];
    for (i, (id, _, want)) in lines.iter().enumerate() {
        runs.row(id, || {
            let mut c = original.clone();
            for (_, spoil, _) in lines[i..].iter().rev() {
                spoil(&mut c);
            }
            depth::declarations(&c, &record(&c), Some(want.clone()));
        });
    }
}

fn binding(field: &'static str, row: Option<u32>, expected: Option<Operand>, actual: Operand) -> Defect {
    let shown = Both {
        expected,
        actual: Some(actual),
    };
    (at(field, row), "binding", shown)
}

/// What changes in both, what changes in the copy alone, and the refusal.
type Copied = (&'static str, fn(&mut Causes), fn(&mut Causes), Defect);

/// Claim: The exact rows bind even outside the support (´conv:pnset:support´).
/// Evidence: `SameFactor` changes two weights while keeping the result 4.
/// ´claim:pnset:copy-settings´
/// ´test:unit:copy-settings´
#[test]
fn copy_settings() {
    const COPIED_CAP: &str = "record.causes.controller.relative_cap";
    const COPIED_MARGIN: &str = "record.causes.standing_rules.margin";
    const COPIED_WEIGHTS: &str = "record.causes.standing_rules.weights";
    const COPIED_SHARES: &str = "record.causes.standing_rules.masses";
    let pair = |field, i, x: &str, y: &str| binding(field, i, Some(V(q(x))), V(q(y)));
    #[rustfmt::skip]
    let rows: [Copied; 7] = [
        ("SameFactor", |_| {}, |c| weights(&mut c.standing_rules, &[("X", "4"), ("Y", "4")]),
            pair(COPIED_WEIGHTS, Some(0), "1", "4")),
        ("SameSum", |_| {}, |c| shares(&mut c.standing_rules, "Opinion", &[("X", "1/2"), ("Y", "1/2")]),
            pair(COPIED_SHARES, Some(1), "1/4", "1/2")),
        ("Spare", |_| {}, |c| weights(&mut c.standing_rules, &[("U", "7")]), pair(COPIED_WEIGHTS, Some(3), "0", "7")),
        ("CopyFirst", |c| c.controller.absolute_cap = q("0"), |c| c.controller.relative_cap = q("1/8"),
            pair(COPIED_CAP, None, "1/4", "1/8")),
        ("CopyFirst", |c| drop(c.standing_rules.weights.remove(2)), |c| c.controller.relative_cap = q("1/8"),
            pair(COPIED_CAP, None, "1/4", "1/8")),
        ("CopyMargin", |_| {}, |c| c.standing_rules.margin = q("5/2"), pair(COPIED_MARGIN, None, "5/4", "5/2")),
        ("CopyTwice", |_| {}, |c| c.standing_rules.weights.push(weight("Z", "1/2")),
            binding(COPIED_WEIGHTS, Some(4), None, K(domain("Z")))),
    ];
    let mut runs = Runs::default();
    for (id, both, copy, want) in rows {
        runs.row(id, || {
            let mut c = row();
            both(&mut c);
            let mut r = record(&c);
            copy(&mut r.causes.0);
            depth::declarations(&c, &r, Some(want));
        });
    }
    runs.row("CopyTurned", || {
        let turned = |p: &mut StandingRules| {
            p.masses.reverse();
            p.weights.reverse();
        };
        depth::settings(&row(), turned, None);
    });
    runs.finish();
}

/// Claim: Import pays for both keys of a share (´tab:pnfirst:charges´).
/// Evidence: The seven bytes of Opinion distinguish it from a weight and a longer literal adds no visit.
/// ´claim:pnset:settings-import´
/// ´test:unit:settings-import´
#[test]
fn settings_import() {
    let mut runs = Runs::default();
    for (side, copies) in [(Evaluate, 1), (Check, 2)] {
        let before = history::import(side, empty());
        for (id, read, work, owned) in [("Share", 107, 6, 11), ("Weight", 84, 5, 4), ("LongNumber", 18, 0, 18)] {
            runs.row(id, || {
                let mut c = empty();
                let p = &mut c.standing_rules;
                match id {
                    "Share" => p.masses.push(mass("Opinion", "Z", "0")),
                    "Weight" => p.weights.push(weight("V", "0")),
                    _ => weights(p, &[("X", "123456789/100000000")]),
                }
                let after = history::import(side, c);
                assert_eq!(after.read - before.read, copies * read);
                assert_eq!(after.work - before.work, copies * work);
                let (stored, texts) = (after.storage - before.storage, copies * owned);
                // A further row stores more than its texts. How much more depends on the build.
                if work == 0 {
                    assert_eq!(stored, texts);
                } else {
                    assert!(stored > texts, "{stored}");
                }
            });
        }
    }
    runs.finish();
}
