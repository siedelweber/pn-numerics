//! Membership before any score (´alg:pnacts:recipient´).
use super::*;

// The list and the row of each member come from the causes, and only who belongs together from the sheet.
pub(super) fn groups(c: &Causes, want: &[Cell]) {
    let place = |acts: &[Act], id: &Key| acts.iter().position(|a| a.identity == *id);
    let member = |id: &Key| {
        let prior = place(&c.entering.prior, id);
        let i = prior.or_else(|| place(&c.entering.current, id)).unwrap();
        (id.clone(), prior.is_some(), i)
    };
    let mut expected: Vec<Vec<_>> = want.iter().map(|x| x.acts.iter().map(member).collect()).collect();
    expected.sort();
    for mut got in [
        evaluate::tests::history_groups(&mut opened(Evaluate, 1 << 62, 1 << 62), c),
        check::probe::history_runs(&mut opened(Check, 1 << 62, 1 << 62), c),
    ] {
        got.sort();
        assert_eq!(got, expected);
    }
}

// c and every act behind d are prior ones, and B writes d now.
fn second(acts: Vec<Act>) -> Causes {
    let mut c = now();
    c.present.capacity = count("4");
    c.entering.completed[1] = gross("B", "80/37");
    c.entering.current.truncate(2);
    c.entering.current.extend(acts);
    let d = c.entering.current.remove(3);
    let mut c = carried(c);
    sound::set_price(&mut c, "33/370");
    c.entering.current.push(d);
    c
}
pub(super) fn cancel() -> Causes {
    second(vec![invite("c", "C PA", "1 1", "0"), invite("d", "C PA", "-1 -1", "1")])
}

/// The acts c, d and e of a row, its cells beside a and b, and the scores.
type Fold = (&'static str, Vec<Act>, Vec<Cell>, &'static str);
#[rustfmt::skip]
fn folds() -> [Fold; 14] {
    let old = || invite("c", "C PA", "1 1", "0");
    let (i, r) = ("Invitation", "Reference");
    let refer = |id, ends, xy| row(id, r, ends, xy);
    let meet = |id, xy| row(id, "Participant", "C D", xy);
    let turned = |mut a: Act| { a.incidence.reverse(); a };
    let backwards = |mut a: Act| { a.mandatory.reverse(); a };
    let continued = |mut a: Act| { a.contextual.push(note("continuity", "1")); a };
    let by_a = |mut a: Act| { a.author = actor("A"); a.source = actor("A"); a };
    let cell_of_a = |f, xy, to| Cell { author: actor("A"), ..cell("d", f, xy, to) };
    let apart = "AA 2, BA 1, BB 3";
    [
        ("Cancel", vec![old(), invite("d", "C PA", "-1 -1", "1")], vec![cell("cd", i, "0 0", "B")], "AA 2, BB 2"),
        ("CancelNoNote", vec![old(), row("d", i, "C PA", "-1 -1")], vec![cell("cd", i, "0 0", "B")], "AA 2, BB 2"),
        ("OtherChat", vec![old(), invite("d", "D PA", "-1 -1", "1")], vec![cell("c", i, "1 1", "A"), cell("d", i, "-1 -1", "B")], apart),
        ("Undo", vec![old(), row("d", "De-invite", "C PA", "")], vec![cell("c", i, "1 1", "A"), cell("d", "De-invite", "", "B")], apart),
        ("LegsTurned", vec![refer("c", "R PA", "1 1"), turned(refer("d", "R PA", "-1 -1"))], vec![cell("cd", r, "0 0", "B")], "AA 2, BB 2"),
        ("LegsTurnedBetween", vec![refer("c", "C PA", "1 1"), turned(refer("d", "C PA", "-1 -1")), refer("e", "R PA", "1 1")],
            vec![cell("cd", r, "0 0", "B"), cell("e", r, "1 1", "A")], "AA 2, BA 1, BB 2"),
        ("OtherFamily", vec![old(), refer("d", "C PA", "-1 -1")], vec![cell("c", i, "1 1", "A"), cell("d", r, "-1 -1", "B")], apart),
        ("OtherTag", vec![refer("c", "R PA", "1 1"), refer("d", "R S", "-1 -1")], vec![cell("c", r, "1 1", "A"), cell("d", r, "-1 -1", "B")], apart),
        ("ByName", vec![invite("c", "C PA", "1 1/4", "0"), backwards(invite("d", "C PA", "-3/4 1/2", "1"))],
            vec![cell("cd", i, "1/4 3/4", "A")], "AA 2, BA 1859775393/4294967296 3719550787/8589934592, BB 2"),
        ("LowClip", vec![invite("c", "C PA", "-1 1", "0"), invite("d", "C PA", "-1 -1/4", "1")],
            vec![cell("cd", i, "-1 3/4", "B")], "AA 2, BB 192335709/67108864 3077371345/1073741824"),
        ("Alike", vec![meet("c", "1 1"), continued(meet("d", "-1 -1"))],
            vec![cell("c", "Participant", "1 1", "B"), cell("d", "Participant", "-1 -1", "B")], "AA 2, BB 4"),
        ("ClipLast", vec![refer("c", "R PA", "1 1"), refer("d", "R PA", "1/2 -1/2"), refer("e", "R PA", "-1/2 1/2")],
            vec![cell("cde", r, "1 1", "A")], "AA 2, BA 1, BB 2"),
        ("TwoWriters", vec![refer("c", "R PA", "1 1"), by_a(refer("d", "R PA", "-1 -1"))],
            vec![cell("c", r, "1 1", "A"), cell_of_a(r, "-1 -1", "A")], "AA 3, BA 1, BB 2"),
        ("BothWays", vec![old(), by_a(invite("d", "C PB", "1 1", "0"))],
            vec![cell("c", i, "1 1", "A"), cell_of_a(i, "1 1", "B")], "AA 2, AB 1, BA 1, BB 2"),
    ]
}

/// Claim: The whole path and only mandatory signs decide allocation (´tab:pnacts:withdraw´), (´alg:pnacts:recipient´).
/// Evidence: A silent recipient separates old membership from a fresh debit. Reordering legs leaves the path fixed, also
/// where the key of another cell stands between the two stored orders.
/// ´claim:pnacts:act-folds´
/// ´test:unit:act-folds´
#[test]
fn act_folds() {
    let mut runs = Runs::default();
    for (id, acts, cells, scores) in folds() {
        runs.row(id, || {
            let (three, by_b) = (acts.len() == 3, acts[1].author == actor("B"));
            let mut c = second(acts);
            if !by_b {
                c.entering.completed[0] = gross("A", "40/37");
            }
            let mut want = roots();
            want.extend(cells);
            passes(&c, &want);
            act_bases(32, &want, scores);
            #[rustfmt::skip]
            let rows = match (by_b, three) {
                (false, _) => [
                    ("A", "d", [30, 30, 1, 0, 370, 1, 33, 400, 63, 337, 2], &[][..]),
                    ("B", "", [800, 60, 2, 740, 0, 0, 0, 800, 60, 740, 2], &[]),
                    ("Total", "", [830, 90, 3, 740, 370, 1, 33, 1200, 123, 1077, 4], &[]),
                ],
                (true, true) => [
                    ("A", "", [30, 30, 1, 0, 0, 0, 0, 30, 30, 0, 1], &[][..]),
                    ("B", "d", [800, 90, 3, 710, 0, 1, 33, 800, 123, 677, 4], &[]),
                    ("Total", "", [830, 120, 4, 710, 0, 1, 33, 830, 153, 677, 5], &[]),
                ],
                (true, false) => [
                    ("A", "", [30, 30, 1, 0, 0, 0, 0, 30, 30, 0, 1], &[][..]),
                    ("B", "d", [800, 60, 2, 740, 0, 1, 33, 800, 93, 707, 3], &[]),
                    ("Total", "", [830, 90, 3, 740, 0, 1, 33, 830, 123, 707, 4], &[]),
                ],
            };
            check_book(&c, &listed(&c, &rows));
        });
    }
    runs.row("LastLegAlone", || {
        let [old, new] = [("c", "1 1"), ("d", "-1 -1")].map(|(id, xy)| row(id, "Reference", "R PA", xy));
        let mut c = second(vec![old, new]);
        c.entering.current[0].incidence[1].endpoint = node("PB");
        let mut alone = with_c("Reference", "1 1", "A");
        alone.push(cell("d", "Reference", "-1 -1", "B"));
        groups(&c, &alone);
    });
    runs.finish();
}

/// Family, path, coordinates and recipient of an act of B that has a cell of its own.
type Line = (&'static str, &'static str, &'static str, &'static str);
const D: Line = ("Reference", "R PA", "1 1/4", "A");
const E: Line = ("Publish", "PA", "1/4", "B");

fn beside(d: Line, e: Line) -> (Causes, Vec<Cell>) {
    let (mut c, mut v) = (now(), with_c("Invitation", "1 1", "A"));
    for (id, (f, ends, xy, to)) in [("d", d), ("e", e)] {
        c.entering.current.push(row(id, f, ends, xy));
        v.push(cell(id, f, xy, to));
    }
    (c, v)
}
pub(super) fn two() -> (Causes, Vec<Cell>) {
    beside(D, E)
}
/// Claim: Arity chooses the weight and the destination separately (´dec:pnfirst:weights´), (´tab:pnacts:one´).
/// Evidence: The same payload with a new tag isolates lookup. Thirds separates term rounding from final rounding. A quarter
/// stands first in a pair and alone, so nobody can take the two for one question.
/// ´claim:pnacts:act-scores´
/// ´test:unit:act-scores´
#[test]
fn act_scores() {
    let there = ("Opinion", "S", "1 1/4", "B");
    let mut runs = Runs::default();
    for (id, d, e, scores) in [
        ("Negative", D, ("Publish", "PA", "-1/4", "B"), "AA 2, BA 3/2, BB 9/4"),
        ("PositivePair", D, ("Affinity", "PA", "1/4 1/4", "B"), "AA 2, BA 3/2, BB 9/4"),
        ("QuarterTwice", ("Reference", "R PA", "1/4 1", "A"), E, "AA 2, BA 3/2, BB 9/4"),
        ("SameBytes", ("Reference", "R S", "1 1/4", "B"), E, "AA 2, BA 1, BB 11/4"),
        ("OpinionThere", there, E, "AA 2, BA 1, BB 11/4"),
        ("TakenBack", there, ("Opinion", "S", "-1 -1/4", "B"), "AA 2, BA 1, BB 2"),
    ] {
        runs.row(id, || {
            let (c, mut v) = beside(d, e);
            if id == "TakenBack" {
                v.truncate(3);
                v.push(cell("de", "Opinion", "0 0", "B"));
            }
            passes(&c, &v);
            act_bases(32, &v, scores);
        });
    }
    for (id, f, acts, weight) in [
        ("Twins", "Publish", &["-3/4", "-3/4"][..], "7/2"),
        ("Nothing", "Publish", &["-3/4", "0"], "11/4"),
        ("Thirds", "Publish", &["-1/3", "-1/3", "-1/3"], "11/4 13/4"),
        ("OneZero", "Affinity", &["0 1"], "2"),
    ] {
        runs.row(id, || {
            let (mut c, mut v) = (now(), roots());
            c.entering.current.truncate(2);
            for (letter, xy) in ["c", "d", "e"].into_iter().zip(acts) {
                c.entering.current.push(row(letter, f, "PA", xy));
                v.push(cell(letter, f, xy, "B"));
            }
            check_cells(&c, &v);
            act_bases(4, &v, &format!("AA 2, BB {weight}"));
        });
    }
    runs.finish();
}
