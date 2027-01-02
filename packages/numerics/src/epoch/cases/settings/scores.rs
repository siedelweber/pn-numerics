//! Cell witnesses and unnormalised numbers (´alg:pnset:cells´).
use super::*;
use crate::epoch::arithmetic::questions::gain::ROOM;
use acts::{cell, roots};
use fence::opened;
use inputs::{act, actor, gross, profile, registration};

/// The factors of the families as declared, then the scores between A and B. Each side finds the family of a cell itself.
fn project(c: &Causes, b: u32, cells: &[Cell], factors: &[&str], scores: &str) {
    let a = |side| opened(side, ROOM, ROOM);
    let own = c.standing_rules.self_base.number.clone();
    let families = c.standing_rules.families.iter().cloned();
    let mut rows: Vec<_> = families.zip(factors.iter().copied().map(fraction)).collect();
    rows.sort_by_key(|row| row.0.clone());
    let exact = rows.iter().map(|row| row.1.clone()).collect();
    assert_eq!(evaluate::request::factors(&mut a(Evaluate), c).unwrap(), (own.clone(), exact));
    assert_eq!(check::probe::factors(&mut a(Check), c).unwrap(), (own, rows));

    let made = evaluate::tests::declared_scores(&mut a(Evaluate), c, b).unwrap();
    let made: Vec<_> = made.into_iter().map(|x| (x.from, x.to, x.weight.into_pair())).collect();
    assert_eq!(made, spread::edges(scores), "Evaluate");
    let (keys, cells) = ([actor("A"), actor("B")], cells.iter().collect::<Vec<_>>());
    let read = check::probe::declared_scores(&mut a(Check), c, b, &keys.each_ref(), &cells).unwrap();
    let read: Vec<_> = read.into_iter().map(|x| (x.from, x.to, x.weight.into_pair())).collect();
    assert_eq!(read, spread::edges(scores), "Check");
}

/// Claim: The raw scores retain family and home scale (´alg:pnset:factors´), (´alg:pnset:bases´).
/// Evidence: In Three one half falls on the first domain, and in `EqualEnds` only the middle weight differs. In Dark removing
/// the edge must preserve the recipient. In Older the family stands in the list of prior acts.
/// ´claim:pnset:declared-scores´
/// ´test:unit:declared-scores´
#[test]
fn declared_scores() {
    let mut runs = Runs::default();
    for (id, opinion, scores) in [
        ("Guide", "4", "AA 1, AB 1, BB 1"),
        ("OwnBase", "4", "AA 2, AB 1, BB 2"),
        ("Dark", "0", "AA 1, BB 1"),
        ("SecondAlone", "5", "AA 1, AB 5/4, BB 1"),
        ("Three", "15/8", "AA 1, AB 15/32, BB 1"),
        ("EqualEnds", "5/2", "AA 1, AB 5/8, BB 1"),
        ("Folded", "4", "AA 1, AB 2, BB 1"),
        ("Older", "4", "AA 1, AB 1, BB 1"),
    ] {
        runs.row(id, || {
            let mut c = row();
            let mut cells = roots();
            cells.push(Cell {
                author: actor("A"),
                ..cell("c", "Opinion", "1/4 1/4", "B")
            });
            let p = &mut c.standing_rules;
            match id {
                "OwnBase" => p.self_base = q("3/2"),
                "Dark" => weights(p, &[("X", "0"), ("Y", "0")]),
                "SecondAlone" => shares(p, "Opinion", &[("X", "0"), ("Y", "1")]),
                "Three" => shares(p, "Opinion", &[("X", "1/2"), ("Y", "1/4"), ("Z", "1/4")]),
                "EqualEnds" => {
                    weights(p, &[("Z", "1"), ("U", "1/2")]);
                    shares(p, "Registration", &[("U", "1")]);
                    shares(p, "Opinion", &[("X", "1/4"), ("Y", "3/8"), ("Z", "3/8")]);
                }
                "Older" => {
                    c = acts::carried(c);
                    c.entering.prior_amounts = vec![history::prior("A", "80/37", "6/37"), history::prior("B", "77/37", "3/37")];
                }
                "Folded" => {
                    c.present.capacity = count("4");
                    c.entering.gross[0] = gross("A", "83/37");
                    c.entering.current[2].mandatory[1].value = q("0");
                    opinion_inputs::opinion(&mut c, "d", "A", "PB", "0", "1");
                    cells[2].acts.push(act("d"));
                    cells[2].coordinates[1].value = q("1");
                }
                _ => {}
            }
            history::success(&c, &record(&c), false);
            acts::check_cells(&c, &cells);
            project(&c, 32, &cells, &["1/2", opinion], scores);
        });
    }
    for (id, own, scores) in [
        ("Digits", "1/2", "AA 9/16 5/8, BB 1/2"),
        ("Product", "1/1048576", "AA 3/32 9/64, BB 1/1048576"),
        ("TwoHome", "1/16", "AA 9/8, BB 1 9/8"),
    ] {
        runs.row(id, || four_digits(own, scores, id == "TwoHome"));
    }
    runs.row("Nineteen", nineteen);
    runs.finish();
}

/// Row with all families declared. Every family without a share in Split has the share 1 on X.
fn full() -> Causes {
    let mut c = acts::now();
    split(&mut c);
    for (f, ..) in &acts::FAMILIES[2..] {
        c.standing_rules.masses.push(mass(f, "X", "1"));
    }
    c.entering.gross = row().entering.gross;
    c
}

/// A keeps a Publish at home. In `TwoHome` the two cells there have exact scores and only the own base meets the rounding.
fn four_digits(own: &str, scores: &str, exact: bool) {
    let mut c = full();
    let p = &mut c.standing_rules;
    p.self_base = q(own);
    let (registration, publish, x) = if exact { ("1", "1", "1/16") } else { ("0", "1/3", "1/3") };
    weights(p, &[("Z", registration)]);
    if !exact {
        shares(p, "Publish", &[("U", "2/3"), ("X", "1/3")]);
    }
    c.entering.current[2] = Act {
        author: actor("A"),
        source: actor("A"),
        ..acts::row("c", "Publish", "PA", x)
    };
    let mut cells = acts::with_c("Publish", x, "A");
    cells[2].author = actor("A");
    acts::check_cells(&c, &cells);
    let mut factors = ["1"; 19];
    (factors[0], factors[1], factors[4]) = (registration, "4", publish);
    project(&c, 4, &cells, &factors, scores);
}

/// The place of a family is the byte of its domain, its weight and so its factor.
fn nineteen() {
    let mut c = acts::now();
    let places: Vec<_> = (1_u8..20).map(|i| (char::from(i).to_string(), i.to_string())).collect();
    let p = &mut c.standing_rules;
    p.weights = places.iter().map(|(k, n)| weight(k, n)).collect();
    let families = acts::FAMILIES.iter().zip(&places);
    p.masses = families.map(|((f, ..), (k, _))| mass(f, k, "1")).collect();
    c.entering.current.extend([
        acts::row("d", "Reference", "R PA", "1 1/4"),
        acts::row("e", "Publish", "PA", "1/4"),
    ]);
    let mut cells = acts::with_c("Invitation", "1 1", "A");
    cells.extend([cell("d", "Reference", "1 1/4", "A"), cell("e", "Publish", "1/4", "B")]);
    acts::check_cells(&c, &cells);
    let factors: Vec<_> = places.iter().map(|(_, n)| n.as_str()).collect();
    project(&c, 32, &cells, &factors, "AA 2, BA 11/2, BB 13/4");
}

/// The edges that Evaluate takes, and the hulls and W of both sides.
fn reaches(c: &Causes, edges: &[(usize, usize)], hulls: &str, width: &str) {
    let mut expected = depth::hulls(hulls);
    if let Some(third) = expected.get_mut(2) {
        third.actor = actor("S");
    }
    let width = (width != "0").then(|| fraction(width));
    let made = evaluate::tests::declared_reach(&mut opened(Evaluate, ROOM, ROOM), c).unwrap();
    assert_eq!(made, (edges.to_vec(), expected.clone(), width.clone()));
    let read = check::probe::declared_reach(opened(Check, ROOM, ROOM), c, &record(c)).result;
    assert_eq!(read.1, Ok((expected, width)));
}

/// An Invitation through C to the Profile of this person, beside Row.
fn invitation(c: &mut Causes, author: &str, to: &str) {
    let mut d = acts::invite("d", "C PA", "1 1", "0");
    (d.author, d.source) = (actor(author), actor(author));
    d.target = profile(to);
    d.incidence[1].endpoint = profile(to);
    c.entering.current.push(d);
}

/// Claim: Topology uses exact coefficients before scoring (´alg:pnset:cells´).
/// Evidence: One contribution survives below binary64 and a silent intermediary passes the other end. In Beside the first of
/// two cells from A to B weighs nothing and the second makes the edge.
/// ´claim:pnset:declared-reach´
/// ´test:unit:declared-reach´
#[test]
fn declared_reach() {
    let mut runs = Runs::default();
    runs.row("Crossed", || {
        let mut c = row();
        weights(&mut c.standing_rules, &[("X", "0")]);
        shares(&mut c.standing_rules, "Opinion", &[("X", "1"), ("Y", "0")]);
        reaches(&c, &[], "1, 2", "0");
    });
    runs.row("Faint", || {
        let mut c = row();
        let faint = format!("1/{}", base::power(1200));
        weights(&mut c.standing_rules, &[("X", &faint), ("Y", "0")]);
        reaches(&c, &[(0, 1)], "1, 1 2", "1");
    });
    // All nineteen families are declared, and the Profiles have one byte.
    let wide = || {
        let mut c = full();
        c.entering.current[2] = row().entering.current.remove(2);
        c.entering.current[2].target = profile("B");
        c.entering.current[2].incidence[0].endpoint = profile("B");
        c
    };
    runs.row("Beside", || {
        let mut c = wide();
        invitation(&mut c, "A", "B");
        weights(&mut c.standing_rules, &[("X", "0"), ("Y", "0")]);
        shares(&mut c.standing_rules, "Invitation", &[("Z", "1")]);
        c.entering.gross = vec![gross("A", "120/37"), gross("B", "77/37")];
        reaches(&c, &[(0, 1)], "1, 1 2", "1");
    });
    for (k, edges, hulls, width) in [
        ("X", &[(0, 1), (1, 2)][..], "1, 0 1, 1 3", "2"),
        ("U", &[(0, 1)][..], "1, 0 1, 3", "1"),
    ] {
        runs.row("Relay", || {
            let mut c = wide();
            c.entering.current.insert(2, registration("s", "S", "S"));
            invitation(&mut c, "B", "S");
            c.frame.anchors.push(inputs::anchor("S", "S", "s"));
            c.entering.gross = vec![gross("A", "80/37"), gross("B", "6/37"), gross("S", "114/37")];
            shares(&mut c.standing_rules, "Invitation", &[(k, "1")]);
            reaches(&c, edges, hulls, width);
        });
    }
    runs.finish();
}

/// Claim: The declared scores determine one floating step (´alg:pnwidth:hint´).
/// Evidence: Search keeps the sum of the two home terms fixed in both runs.
/// ´claim:pnset:declared-search´
/// ´test:unit:declared-search´
#[test]
fn declared_search() {
    use crate::epoch::arithmetic::producer::Number;
    use evaluate::{hint, hop::Mass, propose::Map};
    let a = &mut opened(Evaluate, ROOM, ROOM);
    let keys = [actor("a"), actor("b")];
    let cells = spread::cells("aa, ab 1/4 1/4, bb, ba 1/4 1/4");
    let two = fraction("2");
    let one = fraction("1");
    let people = ["3", "1"].map(fraction);
    let masses = people.each_ref().map(|balance| Mass {
        balance,
        count: &two,
        emission: &one,
    });
    for (own, registration) in [("1/2", "1/2"), ("3/4", "1/4")] {
        let mut c = row();
        let p = &mut c.standing_rules;
        p.self_base = q(own);
        weights(p, &[("Y", "2"), ("Z", registration)]);
        shares(p, "Opinion", &[("Y", "1")]);
        let (home, factors) = evaluate::request::factors(a, &c).unwrap();
        let map = Map {
            actors: &keys.each_ref(),
            cells: &cells.iter().collect::<Vec<_>>(),
            masses: &masses,
            u: &one,
            hops: &prove::points("1/2 1/4 1/8 1/8"),
            own: &Number::paid(&home.0, a).unwrap(),
            factors: &factors,
            indices: &[1, 0, 1, 0],
            margin: &earlier_margin(),
            strength: &Number::ONE,
            wall: &fraction("1/2"),
        };
        let (frozen, _) = hint::freeze(a, &map, &prove::pairs("0 2, 0 2")).unwrap().unwrap();
        let step = hint::update(a, &frozen, &[1., 1.]).unwrap();
        assert_eq!(step.len(), 2);
        for (got, want) in step.iter().zip([1.116_009_873, 0.883_990_127]) {
            assert!((got - want).abs() <= 1e-9);
        }
    }
}
