//! Held amounts, displays and writer controls (´tab:pnsecond:who´).
use super::history::{AMPLE, example};
use super::*;
use crate::epoch::reason::Reason;
use Relation::{GreaterEqual, LessEqual};
use assessment::{count, point, q, test};
use inputs::{act, actor, gross, name, s};
use whole::{less, op};

pub(super) type Line = (&'static str, &'static str, [i32; 11], &'static [i32]);

// Amounts in 1/370 U. The last row is a separate expectation, including each count.
#[rustfmt::skip]
fn lines(id: &str) -> &'static [Line] {
    let id = match id { "First"=>"Start","Cancel"=>"Return",_=>id };
    match id {
        "Two" => &[
            ("A", "a", [0,0,0,0,30,1,30,30,30,0,1], &[30,60,215]),
            ("B", "bcde", [0,0,0,0,1600,4,120,1600,120,1480,4], &[120,240,860]),
            ("Total", "", [0,0,0,0,1630,5,150,1630,150,1480,5], &[]),
        ],
        "Every" => &[
            ("A", "acegikmoq", [0,0,0,0,1935,9,270,1935,270,1665,9], &[270,540,1935]),
            ("B", "bdfhjlnpr", [0,0,0,0,3600,9,270,3600,270,3330,9], &[270,540,1935]),
            ("Total", "", [0,0,0,0,5535,18,540,5535,540,4995,18], &[]),
        ],
        "Start" => &[
            ("A", "a", [0,0,0,0,30,1,30,30,30,0,1], &[30, 60, 215]),
            ("B", "bc", [0,0,0,0,800,2,60,800,60,740,2], &[60, 120, 430]),
            ("Total", "", [0,0,0,0,830,3,90,830,90,740,3], &[]),
        ],
        "Return" | "LateFinish" => &[
            ("A", "", [30,30,1,0,0,0,0,30,30,0,1], &[]),
            ("B", "d", [800,60,2,740,0,1,33,800,93,707,3], &[93, 192, 648]),
            ("Total", "", [830,90,3,740,0,1,33,830,123,707,4], &[]),
        ],
        "Third" => &[
            ("A", "e", [30,30,1,0,400,1,30,430,60,370,2], &[60, 120, 430]),
            ("B", "", [800,93,3,707,0,0,0,800,93,707,3], &[]),
            ("Total", "", [830,123,4,707,400,1,30,1230,153,1077,5], &[]),
        ],
        "Fall" => &[
            ("A", "", [30,30,1,0,0,0,0,30,30,0,1], &[]),
            ("B", "d", [800,60,2,740,-1,1,33,799,93,706,3], &[93, 192, 648]),
            ("Total", "", [830,90,3,740,-1,1,33,829,123,706,4], &[]),
        ],
        "Between" => &[
            ("A", "", [30,30,1,0,0,0,0,30,30,0,1], &[]),
            ("B", "d", [800,60,2,740,-614,1,33,186,93,93,3], &[93, 192, 648]),
            ("Total", "", [830,90,3,740,-614,1,33,216,123,93,4], &[]),
        ],
        "Scaled" => &[
            ("A", "", [30,30,1,0,0,0,0,30,30,0,1], &[]),
            ("B", "d", [800,60,2,740,148,1,66,948,126,822,3], &[126, 324, 1236]),
            ("Total", "", [830,90,3,740,148,1,66,978,156,822,4], &[]),
        ],
        "Short" => &[
            ("A", "", [30,30,1,0,-1,0,0,29,30,-1,1], &[]),
            ("B", "d", [800,60,2,740,0,1,33,800,93,707,3], &[93, 192, 648]),
            ("Total", "", [830,90,3,740,-1,1,33,829,123,706,4], &[]),
        ],
        "Quiet" | "Eighth" => &[
            ("A", "", [30,30,1,0,0,0,0,30,30,0,1], &[]),
            ("B", "", [800,60,2,740,0,0,0,800,60,740,2], &[]),
            ("Total", "", [830,90,3,740,0,0,0,830,90,740,3], &[]),
        ],
        "Owing" => &[
            ("A", "", [30,30,1,0,-1,0,0,29,30,-1,1], &[]),
            ("B", "", [800,60,2,740,0,0,0,800,60,740,2], &[]),
            ("Total", "", [830,90,3,740,-1,0,0,829,90,739,3], &[]),
        ],
        "Solo" => &[
            ("B", "b", [0,0,0,0,400,1,30,400,30,370,1], &[30, 60, 215]),
            ("Total", "", [0,0,0,0,400,1,30,400,30,370,1], &[]),
        ],
        "Rest" => &[
            ("B", "", [400,30,1,370,0,0,0,400,30,370,1], &[]),
            ("Total", "", [400,30,1,370,0,0,0,400,30,370,1], &[]),
        ],
        "Early" => &[
            ("B", "bc", [0,0,0,0,800,2,60,800,60,740,2], &[60, 120, 356]),
            ("Total", "", [0,0,0,0,800,2,60,800,60,740,2], &[]),
        ],
        "Late" => &[
            ("A", "a", [0,0,0,0,30,1,30,30,30,0,1], &[30, 60, 178]),
            ("B", "", [800,60,2,740,0,0,0,800,60,740,2], &[]),
            ("Total", "", [800,60,2,740,30,1,30,830,90,740,3], &[]),
        ],
        "Trio" => &[
            ("A", "a", [0,0,0,0,329,1,33,329,33,296,1], &[33, 66, 218]),
            ("B", "", [60,60,2,0,0,0,0,60,60,0,2], &[]),
            ("C", "f", [700,60,2,640,59,1,33,759,93,666,3], &[93, 192, 648]),
            ("Total", "", [760,120,4,640,388,2,66,1148,186,962,6], &[]),
        ],

        _ => panic!("{id}"),
    }
}

pub(super) fn cash(n: i32) -> Value {
    assessment::amount(&name("U"), &op(&n.to_string(), '/', "370"))
}

fn columns(day: &Key, [base, old, held, left, change, size, fee, end, paid, net, all]: [i32; 11]) -> Columns {
    let now = |v| Value {
        boundary: day.clone(),
        vintage: day.clone(),
        ..v
    };
    let amount = |x| now(cash(x));
    let number = |x: i32| now(count(&x.to_string()));
    Columns {
        prior_gross: amount(base),
        prior_debit: amount(old),
        prior_count: number(held),
        residual: amount(left),
        increment: amount(change),
        new_count: number(size),
        charge: amount(fee),
        gross: amount(end),
        debit: amount(paid),
        balance: amount(net),
        count: number(all),
    }
}

fn price(c: &Causes) -> Value {
    supplied(&mut c.clone()).clone()
}

// A standing, their mean or their sum against its bound, for one person or for all together.
pub(super) fn reaches(who: Option<&str>, left: &Support, bound: &str, pass: bool) -> Comparison {
    Comparison::Tested(Tested {
        subject: who.map(actor),
        left: left.clone(),
        relation: GreaterEqual,
        right: point(bound),
        verdict: if pass { Verdict::Pass } else { Verdict::Fail },
    })
}

fn tested(findings: &[Finding], part: Part) -> Vec<Comparison> {
    let rows = findings.iter().filter(|f| f.part == part);
    rows.flat_map(|f| f.evidence.clone()).collect()
}

fn ledger(id: &str, c: &Causes) -> Ledger {
    listed(c, lines(id))
}

pub(super) fn listed(c: &Causes, lines: &[Line]) -> Ledger {
    let (total, rows) = lines.split_last().unwrap();
    let mut acts = vec![];
    let mut authors = vec![];
    for &(who, letters, row, _) in rows {
        authors.push(AuthorColumns {
            actor: actor(who),
            columns: columns(&c.frame.current, row),
        });
        for a in letters.chars() {
            acts.push(Charge {
                act: act(&a.to_string()),
                author: actor(who),
                price: price(c),
            });
        }
    }
    acts.sort_by_key(|x| x.act.clone());
    Ledger {
        acts,
        authors,
        total: columns(&c.frame.current, total.2),
    }
}

pub(super) fn ledger_entry(book: &Ledger, author: AuthorColumns) -> Detail {
    let acts = book
        .acts
        .iter()
        .filter(|x| x.author == author.actor)
        .map(|x| x.act.clone())
        .collect();
    Detail::Ledger {
        account: Box::new(author),
        acts,
    }
}

fn rejected(id: &str) -> bool {
    matches!(id, "Scaled" | "Between" | "Short" | "Owing")
}

#[rustfmt::skip]
fn totals(id:&str)->[&'static str;4]{
    let id = match id { "First"=>"Start","Cancel"=>"Return",_=>id };
    match id {
        "Two"=>["9585/2042","1917/2042","2240/1021","0"],
        "Every"=>["27/2","3/4","9/2","0"],
        "Start"=>["402/161","134/161","321/322","1"],
        "Return"|"LateFinish"=>["707/1110","707/1110","76/555","3"],
        "Third"=>["1/2","1/2","0","3"],
        "Fall"=>["353/555","353/555","151/1110","3"],
        "Between"=>["31/370","31/370","-77/185","3"],
        "Scaled"=>["137/370","137/370","-24/185","3"],
        "Solo"=>["1","1","1/2","3"],
        "Early"=>["2","1","6/5","2"],
        "Late"=>["80/161","80/161","78/805","3"],
        "Trio"=>["7/5","7/10","2/5","2"],

        "Quiet"|"Eighth"|"Rest"=>["0","","0","4"],
        "Short"=>["","","","3"],"Owing"=>["","","","4"],_=>panic!("{id}")
    }
}

type Traits = (&'static str, [&'static str; 5], &'static str);

#[rustfmt::skip]
fn rates(id:&str)->&'static [Traits]{
    let id = match id { "First"=>"Start","Cancel"=>"Return",_=>id };
    match id {
        "Two" => &[("A",["0","0","0","1","1417/2042"],"-++"),("B",["1","1","1","1","1"],"+++")],
        "Every" => &[("A",["1/2","1","1/2","1/2","1/2"],"+++"),("B",["1","1","1","1","1"],"+++")],
        "Start"|"Quiet" => &[("A",["0","0","0","1","80/161"],"-+-"),("B",["1","1","1","1","1"],"+++")],
        "Return"|"LateFinish" => &[("A",["0","0","0","0","0"],"---"),("B",["707/1110","1","707/1110","707/1110","707/1110"],"+++")],
        "Third" => &[("A",["1/2","1","1/2","1/2","1/2"],"+++"),("B",["707/1110","1","707/1110","707/1110","707/1110"],"+++")],
        "Fall" => &[("A",["0","0","0","0","0"],"---"),("B",["353/555","1","353/555","353/555","353/555"],"+++")],
        "Between" => &[("A",["0","0","0","0","0"],"---"),("B",["31/370","31/33","31/370","31/370","31/370"],"+--")],
        "Scaled" => &[("A",["0","0","0","0","0"],"---"),("B",["137/370","1","137/370","137/370","137/370"],"++-")],
        "Eighth" => &[("A",["0","0","0","1","root"],"-+-"),("B",["1","1","1","1","1"],"+++")],
        "Solo"|"Rest"|"Early" => &[("B",["1","1","1","1","1"],"+++")],
        "Late" => &[("A",["0","0","0","1","80/161"],"-++"),("B",["1","1","1","1","1"],"+++")],
        "Trio" => &[("A",["4/5","1","4/5","4/5","4/5"],"+++"),("B",["0","0","0","0","0"],"---"),("C",["3/5","1","3/5","3/5","3/5"],"+++")],
        _ => panic!("{id}"),
    }
}

// The selected rung: one where the fence does not ask, zero below it, and a positive one only with Trial.
fn rung(id: &str) -> &'static str {
    match id {
        "Eighth" => "1/8",
        "Two" | "First" | "Start" | "Late" | "Quiet" => "0",
        _ => "1",
    }
}

fn certificate(id: &str) -> Comparison {
    let end = if id == "Eighth" { "3569879101/4294967296" } else { "0" };
    test(None, q(end), LessEqual, q("1"), true)
}

// What the strength leaves open stands as a range around the number of the sheet, and everything else exactly.
fn proof(s: &Support, x: &str, open: bool) {
    if !open {
        assert_eq!(s, &point(x));
        return;
    }
    let Support::Range(a) = s else { panic!("{s:?} for {x}") };
    let (lo, hi) = (&a.lower.0, &a.upper.0);
    assert_eq!(s, &write::range(lo, hi));
    assert!(!less(hi, lo) && !less("1/1048576", &op(hi, '-', lo)));
    if x == "root" {
        assert!(!less("494630721225666076139943948864/1000000000000000000000000000000", lo));
        assert!(!less(hi, "494630721225666076139943948863/1000000000000000000000000000000"));
    } else {
        assert!(!less(x, lo) && !less(hi, x), "{s:?} misses {x}");
    }
}

fn status(id: &str, who: &str) -> [bool; 3] {
    if matches!(id, "Short" | "Owing") {
        return [who == "B", false, false];
    }
    let marks = rates(id).iter().find(|p| p.0 == who).unwrap().2.as_bytes();
    [0, 1, 2].map(|i| marks[i] == b'+')
}

fn require_books(id: &str, c: &Causes, a: &Assessment) {
    let want = ledger(id, c);
    assert_eq!(a.ledger, want);
    let [_, _, _, slack] = totals(id);
    assert_eq!(a.slack, count(slack));
    assert_eq!(
        a.capacity,
        test(
            None,
            want.total.new_count.clone(),
            LessEqual,
            c.present.capacity.clone(),
            true
        )
    );
    assert_eq!(
        a.policy,
        test(None, c.present.wall.clone(), LessEqual, c.present.policy.clone(), true)
    );
    let rows = lines(id);
    let mut facts = vec![];
    let mut displays = vec![];
    let mut benchmarks = vec![];
    for &(who, _, amounts, levels) in &rows[..rows.len() - 1] {
        let item = |payment, pass| Personal {
            actor: actor(who),
            comparison: test(Some(actor(who)), cash(amounts[9]), GreaterEqual, payment, pass),
        };
        facts.push(item(cash(0), amounts[9] >= 0));
        displays.push(item(price(c), status(id, who)[0]));
        if let &[payment, wall, door] = levels {
            benchmarks.push(Benchmarks {
                actor: actor(who),
                payment: cash(payment),
                wall: cash(wall),
                door: cash(door),
            });
        }
    }
    assert_eq!(a.solvency, facts);
    assert_eq!(a.balances, displays);
    assert_eq!(a.benchmarks, benchmarks);
}

// Exact published and recovered cells, lower numerators, over 2^32 and 2^48.
fn attempts(id: &str, r: &Record, findings: &[Finding], hand: bool) {
    use Verdict::{Fail, Pass};
    let (low, inside) = match id {
        "Two" | "First" | "Start" | "Late" => (31_427_275_053, 2_059_617_897_882_931),
        "Quiet" | "Eighth" => (28_559_032_800, 1_871_644_773_635_519),
        _ => (0, 0),
    };
    let mut published = record(&r.causes.0).attempts;
    if low > 0 {
        published[0].support = match (hand, id) {
            (true, "Quiet") => write::range("6", "7"),
            (true, _) => write::range("7", "8"),
            _ => write::cell(low, 32),
        };
    }
    if id == "Eighth" {
        published.push(Attempt {
            rung: q("1/8"),
            support: write::cell(3_569_879_100, 32),
        });
    }
    assert_eq!(r.attempts, published);
    let mut found = findings.iter().filter(|x| x.part == Part::Attempts);
    for (i, a) in published.iter().enumerate() {
        let decided = i + 1 == published.len();
        let numerator = if i == 0 { inside } else { 233_955_596_704_439 };
        let checks = if numerator == 0 {
            replay::attempt("", ["0", "0"]).evidence
        } else {
            let pair = fence::grid(48, numerator, numerator + 1);
            fence::comparisons(&a.support, &pair, &[Pass, Pass, if i == 0 { Fail } else { Pass }])
        };
        let row = found.next().unwrap();
        assert_eq!(row.evidence, checks);
        assert_eq!(row.detail, decided.then(|| Detail::Selected(q(rung(id)))));
    }
    assert!(found.next().is_none());
}

fn schedule(id: &str) -> Schedule {
    let (branch, w) = match id {
        "Two" | "First" | "Start" | "Late" => ("cap", "33/370"),
        "Quiet" | "Eighth" => ("cap", "363/3700"),
        "Cancel" | "Return" | "LateFinish" | "Fall" | "Trio" => ("floor", "3/37"),
        _ => ("hold", "3/37"),
    };
    let next = |n| base::value(Quantity::AmountPerAct(name("U")), n, &s(), &s());
    let ratio = |n, v| base::value(Quantity::Ratio, n, &s(), &v);
    let changed = |n| ratio(n, if branch == "hold" { inputs::t() } else { s() });
    Schedule {
        boundary: s(),
        numeraire: next("1"),
        wall: changed(w),
        price: next(w),
        floor: changed("3/37"),
        policy: ratio(if matches!(id, "Early" | "Late") { "2/5" } else { "1/2" }, inputs::t()),
        branch: key(7, branch),
        ideal: Ideal::Rational(changed(w)),
    }
}

fn standing(id: &str, who: &str, low: &str, high: &str, r: &str, x: &Standing) {
    proof(&x.reduced, r, low != high);
    if id == "Scaled" && who == "B" {
        assert_eq!(x.full, exact(gross(who, "137/185").amount));
    } else {
        let mut value = x.reduced.clone();
        let amount = Quantity::Amount(name("U"));
        match &mut value {
            Support::Exact(z) => z.quantity = amount,
            Support::Range(z) => z.quantity = amount,
        }
        assert_eq!(x.full, value);
    }
}

fn solution(id: &str, c: &Causes, a: &Admission) {
    let sol = &a.solution;
    let rung = rung(id);
    let wide = rung != "1";
    assert_eq!(sol.width, point(if wide { "1" } else { "0" }));
    assert_eq!(sol.rung, q(rung));
    assert_eq!(a.certificate, certificate(id));
    // Without width one point stands for all. Otherwise each person has a row, also one who is silent.
    let (form, people): (_, Vec<_>) = match &sol.image {
        Image::Unique => ("1", vec![]),
        Image::ZeroAnchor(v) => ("0", v.iter().map(|row| row.actor.clone()).collect()),
        Image::Trial(v) => ("1/8", v.iter().map(|row| row.actor.clone()).collect()),
    };
    assert_eq!(form, rung);
    assert_eq!(people, if wide { vec![actor("A"), actor("B")] } else { vec![] });
    let (cells, sources, hulls) = structure(id);
    assert_eq!(sol.cells, cells);
    assert_eq!(sol.sources, sources);
    assert_eq!(sol.hulls, hulls);

    let mut thresholds = vec![];
    let mut stamps = vec![];
    let mut safety = vec![];
    for (i, &(who, [_, _, low, high, r], _)) in rates(id).iter().enumerate() {
        let actor = actor(who);
        let x = &sol.standing[i];
        assert_eq!(x.actor, actor);
        standing(id, who, low, high, r, x);
        let [_, wall, door] = status(id, who);
        let wall = reaches(Some(who), &x.reduced, &c.present.wall.number.0, wall);
        thresholds.push(Thresholds {
            actor: actor.clone(),
            wall: wall.clone(),
            door: reaches(Some(who), &x.reduced, &c.present.policy.number.0, door),
        });
        let letters = lines(id)[i].1;
        for letter in letters.chars() {
            stamps.push(Stamp {
                act: act(&letter.to_string()),
                author: actor.clone(),
                reduced: x.reduced.clone(),
            });
        }
        if !letters.is_empty() {
            safety.push(Personal { actor, comparison: wall });
        }
    }
    assert_eq!(sol.standing.len(), rates(id).len());
    assert_eq!(a.safety, safety);
    if id == "Every" {
        stamps.sort_by_key(|x| x.act.clone());
    }
    assert_eq!(a.stamps, stamps);
    assert_eq!(a.thresholds, thresholds, "{id} displays");

    let [sum, mean, room, _] = totals(id);
    let open = matches!(id, "Two" | "First" | "Start" | "Late");
    proof(&a.stamp_sum, sum, open);
    proof(&a.headroom, room, open);
    if let Some(got) = &a.mean {
        proof(got, mean, open);
        assert_eq!(a.door, reaches(None, got, &c.present.policy.number.0, !rejected(id)));
    } else {
        assert_eq!((mean, &a.door), ("", &Comparison::Empty(Reason::NO_ACTS)));
    }
}

fn structure(id: &str) -> (Vec<Cell>, Vec<Source>, Vec<Hull>) {
    let mut sources = vec![];
    let mut hulls = vec![];
    for &(who, [rate, emission, low, high, _], _) in rates(id) {
        let actor = actor(who);
        sources.push(Source {
            actor: actor.clone(),
            rate: q(rate),
            emission: q(emission),
        });
        hulls.push(Hull {
            actor: actor.clone(),
            lower: q(low),
            upper: q(high),
        });
    }
    (expected_cells(id), sources, hulls)
}

fn expected_cells(id: &str) -> Vec<Cell> {
    if matches!(id, "Two" | "Every" | "First" | "Cancel") {
        return super::acts::epochs::expected(id);
    }
    let mut cells = vec![];
    let home = |letter: &str, person: &str| opinion_cells::cell(person, &[letter], person, None);
    if !matches!(id, "Rest" | "Solo" | "Early") {
        cells.push(home("a", "A"));
    }
    cells.push(home("b", "B"));
    match id {
        "Rest" | "Solo" => {}
        "Trio" => {
            cells.push(opinion_cells::cell("C", &["f", "h"], "C", Some(("-1/2", "-1/2"))));
            cells.push(opinion_cells::cell("B", &["g"], "A", Some(("1", "1"))));
            cells.push(home("k", "C"));
        }
        "Start" | "Early" | "Late" | "Quiet" | "Eighth" => cells.push(opinion_cells::cell(
            "B",
            &["c"],
            if id == "Early" { "B" } else { "A" },
            Some(("1", "1")),
        )),
        _ => {
            cells.push(opinion_cells::cell("B", &["c", "d"], "B", Some(("0", "0"))));
            if id == "Third" {
                cells.push(home("e", "A"));
            }
        }
    }
    cells
}
fn negative(id: &str, j: &Judgment) {
    let (part, field, row, reason, who) = match id {
        "Scaled" => (Part::Door, "present.policy", None, "door", None),
        "Between" => (Part::Safety, "present.wall", None, "safety", Some(actor("B"))),
        _ => (Part::Ledger, "entering.gross", Some(0), "solvency", Some(actor("A"))),
    };
    assert_eq!(j.conclusion, Conclusion::Invalid);
    assert_eq!(j.reached, part);
    let at = j.findings.last().unwrap();
    let place = replay::place(field, row);
    assert_eq!(
        (at.state, at.reason.map(Reason::code), at.place, &at.subject, &at.detail),
        (FindingState::Contradicted, Some(reason), place, &who, &None)
    );
    let comparison = match reason {
        "door" => test(None, q("137/370"), GreaterEqual, q("1/2"), false),
        "safety" => test(who, q("31/370"), GreaterEqual, q("33/370"), false),
        _ => test(who, cash(-1), GreaterEqual, cash(0), false),
    };
    assert_eq!(at.evidence, [comparison]);
}

fn view(id: &str, c: &Causes, a: &Assessment) {
    require_books(id, c, a);
    match &a.admission {
        AfterSolvency::Insolvent => assert!(matches!(id, "Short" | "Owing")),
        AfterSolvency::Judged(g) => solution(id, c, g),
    }
}

fn delivery(id: &str, c: &Causes) -> Vec<Comparison> {
    use Verdict::{Fail, Pass};
    let plan = schedule(id);
    let le = |x, y, pass| test(None, q(x), LessEqual, q(y), pass);
    let mut v = match id {
        "Two" | "First" | "Start" | "Late" => vec![
            replay::gain("63/740", LessEqual, "16/75", Fail),
            le("3/370", "3/740", false),
            replay::gain("33/370", GreaterEqual, "16/75", Pass),
        ],
        "Quiet" | "Eighth" => {
            let gain = |x, n, relation, verdict| {
                let Support::Range(r) = write::cell(n, 48) else {
                    unreachable!()
                };
                Comparison::Gain(Box::new(GainComparison {
                    wall: q(x),
                    left: *r,
                    relation,
                    right: q("16/75"),
                    verdict,
                }))
            };
            vec![
                gain("693/7400", 380_150_600_844_087, LessEqual, Fail),
                le("33/3700", "33/7400", false),
                gain("363/3700", 362_731_759_565_825, GreaterEqual, Pass),
            ]
        }
        "Cancel" | "Return" | "LateFinish" | "Fall" | "Trio" => vec![
            le("627/7400", "3/37", false),
            le("3/37", "693/7400", true),
            le("297/3700", "3/37", true),
        ],
        _ => vec![le("57/740", "3/37", true), le("3/37", "63/740", true)],
    };
    v.push(verdict::error(&c.controller.next_representation));
    v.push(test(None, plan.wall, LessEqual, plan.policy, true));
    v
}

fn gates(id: &str, c: &Causes, findings: &[Finding], hand: bool) {
    let (wall, policy) = (&c.present.wall, &c.present.policy);
    let capacity = test(
        None,
        ledger(id, c).total.new_count,
        LessEqual,
        c.present.capacity.clone(),
        true,
    );
    assert_eq!(tested(findings, Part::Capacity), [capacity]);
    assert_eq!(
        tested(findings, Part::Policy),
        [test(None, wall.clone(), LessEqual, policy.clone(), true)]
    );
    assert_eq!(tested(findings, Part::Certificate), [certificate(id)]);
    let mut safe = findings.iter().filter(|f| f.part == Part::Safety);
    if totals(id)[3] == "4" {
        let f = safe.next().unwrap();
        assert_eq!(
            (f.state, f.reason.map(Reason::code), f.place.field),
            (FindingState::Inapplicable, Some("no acts"), "Epoch.safety")
        );
        let door = findings.iter().find(|f| f.part == Part::Door).unwrap();
        assert_eq!(
            (door.state, door.reason.map(Reason::code), door.place.field),
            (FindingState::Established, None, "Epoch.door")
        );
        assert_eq!(door.evidence, [Comparison::Empty(Reason::NO_ACTS)]);
        return;
    }
    let open = matches!(id, "Two" | "First" | "Start" | "Late");
    for &(who, letters, _, _) in lines(id).iter().filter(|x| !x.1.is_empty()) {
        let f = safe.next().unwrap();
        let [Comparison::Tested(x)] = f.evidence.as_slice() else {
            panic!("{f:?}")
        };
        let rate = rates(id).iter().find(|x| x.0 == who).unwrap().1[4];
        if hand && who == "A" {
            assert_eq!(x.left, hand_a(id));
        } else {
            proof(&x.left, rate, open && who == "A");
        }
        assert_eq!(f.subject, Some(actor(who)));
        assert_eq!(f.evidence, [reaches(Some(who), &x.left, &wall.number.0, id != "Between")]);
        if id == "Between" {
            return;
        }
        let stamps = letters
            .chars()
            .map(|ch| Stamp {
                act: act(&ch.to_string()),
                author: actor(who),
                reduced: x.left.clone(),
            })
            .collect();
        assert_eq!(f.detail, Some(Detail::Safety(stamps)));
    }
    assert!(safe.next().is_none());
    let gates = tested(findings, Part::Door);
    let [Comparison::Tested(d)] = gates.as_slice() else {
        panic!("{gates:?}")
    };
    if hand {
        assert_eq!(
            d.left,
            if id == "Two" {
                write::range("469/100", "47/10")
            } else {
                write::range("249/100", "5/2")
            }
        );
    } else {
        proof(&d.left, totals(id)[0], open);
    }
    let target = match id {
        "Early" => "4/5",
        "Late" => "2/5",
        "Two" => "5/2",
        "Every" => "9",
        "First" | "Start" => "3/2",
        "Trio" => "1",
        _ => "1/2",
    };
    assert_eq!(gates, [reaches(None, &d.left, target, id != "Scaled")]);
}

fn allocation(id: &str, c: &Causes, findings: &[Finding]) {
    let (cells, sources, hulls) = structure(id);
    let mut allocations = findings.iter().filter(|f| f.part == Part::Allocation);
    for (i, &(who, [_, emission, _, _, _], _)) in rates(id).iter().enumerate() {
        let f = allocations.next().unwrap();
        let authored = cells.iter().filter(|x| x.author == actor(who)).cloned().collect();
        assert_eq!(f.subject, Some(actor(who)));
        assert_eq!(
            f.detail,
            Some(Detail::Allocation {
                cells: authored,
                source: Box::new(sources[i].clone()),
                hull: Box::new(hulls[i].clone())
            })
        );
        // Balance ≥ pH, with every act of the person in H.
        let row = lines(id)[i].2;
        let need = gross(who, &op(&price(c).number.0, '*', &row[10].to_string())).amount;
        assert_eq!(
            f.evidence,
            [test(Some(actor(who)), cash(row[9]), GreaterEqual, need, emission == "1")]
        );
    }
    let width = if rung(id) == "1" { "0" } else { "1" };
    assert_eq!(allocations.next().unwrap().detail, Some(Detail::Width(point(width))));
}

// The standing of each person, which Check shows before its gates.
fn people(id: &str, findings: &[Finding], hand: bool) -> Vec<Standing> {
    let proofs = findings.iter().filter(|f| f.part == Part::Equilibrium);
    let shown = |f: &Finding| {
        let Some(Detail::Equilibrium(x)) = &f.detail else {
            panic!("{f:?}")
        };
        assert_eq!(f.subject.as_ref(), Some(&x.actor));
        x.clone()
    };
    let found: Vec<_> = proofs.map(shown).collect();
    assert_eq!(found.len(), rates(id).len());
    for (person, (who, [_, _, low, high, r], _)) in found.iter().zip(rates(id)) {
        assert_eq!(person.actor, actor(who));
        if hand && *who == "A" {
            assert_eq!(person.reduced, hand_a(id));
            let Support::Range(v) = hand_a(id) else { unreachable!() };
            let mut full = v;
            full.quantity = Quantity::Amount(name("U"));
            assert_eq!(person.full, Support::Range(full));
        } else {
            standing(id, who, low, high, r, person);
        }
    }
    found
}

fn hand_a(id: &str) -> Support {
    if id == "Two" {
        write::range("69/100", "7/10")
    } else {
        write::range("49/100", "1/2")
    }
}

fn results(id: &str, c: &Causes, r: &Record) {
    verify_record(id, c, r, false);
}

// The caller chooses the manuscript bounds before either route has run.
pub(super) fn verify_record(id: &str, c: &Causes, r: &Record, hand: bool) {
    let verdict = check::run(c, r, AMPLE).result;
    let book = ledger(id, c);
    let dates = verdict::declaration_evidence(c);
    assert_eq!(verdict.findings[1].evidence, dates);
    let mut entries = verdict.findings.iter().filter(|entry| entry.part == Part::Ledger);
    for author in &book.authors {
        let entry = entries.next().unwrap();
        let identity = &author.actor;
        let b = author.columns.balance.clone();
        let pass = !matches!(id, "Short" | "Owing");
        assert_eq!(entry.subject.as_ref(), Some(identity));
        assert_eq!(entry.evidence, [test(Some(identity.clone()), b, GreaterEqual, cash(0), pass)]);
        if !pass {
            negative(id, &verdict);
            return;
        }
        assert_eq!(entry.detail, Some(ledger_entry(&book, author.clone())));
    }
    assert_eq!(
        entries.next().unwrap().detail,
        Some(Detail::Totals(Box::new(book.total.clone())))
    );
    assert!(entries.next().is_none());
    allocation(id, c, &verdict.findings);
    attempts(id, r, &verdict.findings, hand);
    let proved = people(id, &verdict.findings, hand);
    gates(id, c, &verdict.findings, hand);
    if rejected(id) {
        negative(id, &verdict);
        return;
    }
    let Conclusion::Valid {
        ledger: given,
        standing: standings,
        schedule: next,
    } = &verdict.conclusion
    else {
        panic!("{:?}", verdict.conclusion)
    };
    assert_eq!(**given, book);
    assert_eq!(*standings, proved);
    let writers = lines(id).iter().filter(|x| !x.1.is_empty()).count();
    order(id, &verdict.findings, proved.len(), writers);
    assert_eq!(verdict.findings.last().unwrap().evidence, delivery(id, c));
    assert_eq!(**next, schedule(id));
    transfer(id, c, given, next);
}

// Everybody has a finding in Ledger, Allocation and Equilibrium, and in Safety only who writes now.
fn order(id: &str, findings: &[Finding], persons: usize, writers: usize) {
    let mut expected = vec![Part::Association, Part::Declarations];
    let mut add = |part, n| expected.extend(std::iter::repeat_n(part, n));
    add(Part::Ledger, persons + 1);
    add(Part::Allocation, persons + 1);
    add(Part::Attempts, if id == "Eighth" { 2 } else { 1 });
    add(Part::Equilibrium, persons);
    for part in [Part::Capacity, Part::Policy, Part::Certificate] {
        add(part, 1);
    }
    add(Part::Safety, writers.max(1));
    add(Part::Door, 1);
    add(Part::Delivery, 1);
    assert_eq!(findings.iter().map(|f| f.part).collect::<Vec<_>>(), expected);

    for f in findings {
        if let Some(person) = &f.subject {
            let offset = if id == "Trio" {
                match person.bytes[0] {
                    b'A' => 1,
                    b'B' => 2,
                    _ => 0,
                }
            } else {
                u32::from(person == &actor("B") && persons == 2)
            };
            assert_eq!(f.place, replay::place("entering.gross", Some(offset)));
        }
        if f.part != Part::Safety || writers > 0 {
            assert_eq!(f.state, FindingState::Established);
        }
    }
}

// ToReturn, ToThird, ToRest, ToLate. Rename the two current boundaries to match
// the independent example. The oldest one in Third needs a third, distinct key.
fn transfer(id: &str, c: &Causes, book: &Ledger, plan: &Schedule) {
    let target = match id {
        "Start" => "Return",
        "Return" => "Third",
        "Solo" => "Rest",
        "Early" => "Late",
        _ => return,
    };
    let next = example(target);
    let mut built = next.clone();
    let today = inputs::t();
    let renew = |value: &Value| Value {
        boundary: today.clone(),
        vintage: today.clone(),
        ..value.clone()
    };
    built.present.wall = renew(&plan.wall);
    built.present.policy = renew(&plan.policy);
    built.controller.floor = renew(&plan.floor);
    built.present.numeraire = renew(&plan.numeraire);
    *supplied(&mut built) = renew(&plan.price);
    let e = &mut built.entering;
    e.prior_amounts = book
        .authors
        .iter()
        .map(|author| PriorAmounts {
            actor: author.actor.clone(),
            gross: renew(&author.columns.gross),
            debit: renew(&author.columns.debit),
        })
        .collect();
    e.prior = c.entering.prior.clone();
    e.prior.extend(c.entering.current.clone());
    let rename = |k: &mut Key| *k = if *k == today { key(0, "t") } else { key(0, "u") };
    for a in &mut e.prior {
        let Completion::Complete(at) = &mut a.completion else {
            panic!()
        };
        rename(at);
        for n in &mut a.mandatory {
            n.value.boundary = today.clone();
            rename(&mut n.value.vintage);
        }
    }
    e.prior_amounts.sort_by(|x, y| y.actor.cmp(&x.actor));
    assert_eq!(built, next, "{target}");
}

fn epoch(id: &str) {
    epoch_input(id, &example(id));
}

pub(super) fn epoch_input(id: &str, c: &Causes) {
    let answer = evaluate::run(c, AMPLE);
    match answer.result {
        Evaluation::Delivered {
            assessment: a,
            schedule,
            record: r,
        } => {
            assert!(!rejected(id));
            assert_eq!(&r.causes.0, c);
            results(id, c, &r);
            view(id, c, &a);
            assert_eq!(*schedule, self::schedule(id));
            let AfterSolvency::Judged(g) = &a.admission else {
                unreachable!()
            };
            assert_eq!(r.attempts, g.solution.attempts);
            assert_eq!(r.image, g.solution.image);
        }
        Evaluation::Rejected { assessment: a } => {
            assert!(rejected(id));
            results(id, c, &record(c));
            view(id, c, &a);
        }
        x => panic!("{id} {x:?}"),
    }
}

/// Claim: Every participant keeps a ledger and standing through silence (´tab:pnsecond:who´).
/// Evidence: A negative increment, a new price and a silent first person separate all three omissions.
/// ´claim:pnsecond:history-epochs´
/// ´test:unit:history-epochs´
#[test]
fn history_epochs() {
    let mut runs = Runs::default();
    let rows = "Start Return LateFinish Third Fall Between Scaled Short Quiet Eighth Owing Solo Rest Early Late Trio";
    for id in rows.split_whitespace() {
        runs.row(id, || epoch(id));
    }
    runs.finish();
}

fn enclosed(id: &str, f: &Finding, person: &str, claim: &RangeSupport, expected: &str) {
    let inside = whole::own(std::slice::from_ref(f));
    let bounds = write::range(&inside.lower.0, &inside.upper.0);
    if person == "A" {
        assert_eq!(f.subject, Some(actor("A")));
        if id == "FalseSilentA" {
            let (lo, hi) = verdict::bounds(&bounds);
            assert!(!less("80/161", &lo.0) && !less(&hi.0, "80/161"));
        } else {
            proof(&bounds, expected, true);
        }
    } else {
        assert_eq!(bounds, write::range("1", "1"));
    }
    assert_eq!(f.evidence, whole::comparisons(&actor(person), claim, &inside));
}

fn by_hand(id: &str, epoch: &str, range: &str, claim_a: &str, claim_b: &str) {
    let c = example(epoch);
    let mut r = record(&c);
    if id == "NoFence" {
        r.attempts.clear();
    } else {
        r.attempts[0].support = assessment::aggregate(range);
        let mut rows = vec![rows::zero_row("A", claim_a)];
        if !claim_b.is_empty() {
            rows.push(rows::zero_row("B", claim_b));
        }
        r.image = Image::ZeroAnchor(rows);
    }
    let j = check::run(&c, &r, AMPLE).result;
    let last = j.findings.last().unwrap();
    if id == "NoFence" || id == "NoSilentRow" {
        assert_eq!(j.conclusion, Conclusion::Invalid);
        let want = if id == "NoFence" {
            rows::finding(Part::Attempts, ("record.attempts", Some(0), "", "missing", "rung 1"))
        } else {
            rows::finding(Part::Equilibrium, ("record.image.actor", Some(1), "", "missing", "1 B"))
        };
        assert_eq!(last, &want);
        assert!(j.findings.iter().all(|x| !matches!(x.detail, Some(Detail::Equilibrium(_)))));
        return;
    }
    attempts(epoch, &r, &j.findings, true);
    let Image::ZeroAnchor(rows) = &r.image else { unreachable!() };
    let failed = id.starts_with("False");
    if failed {
        let index = usize::from(id == "FalseSilentB");
        let row = &rows[index];
        let f = last;
        let who = if index == 0 { "A" } else { "B" };
        enclosed(id, f, who, &row.range, "80/161");
        assert_eq!(j.reached, Part::Equilibrium);
        assert!(j.findings.iter().all(|x| !matches!(x.detail, Some(Detail::Equilibrium(_)))));

        assert_eq!(j.conclusion, Conclusion::Invalid);
        assert_eq!(
            (f.state, f.reason.map(Reason::code), &f.subject),
            (FindingState::Contradicted, Some("support"), &Some(row.actor.clone()))
        );
        assert_eq!(f.place, replay::place("record.image", Some(u32::from(who == "B"))));
        assert_eq!(f.detail, None);
        return;
    }
    let proofs = j.findings.iter().filter(|x| x.part == Part::Equilibrium);
    assert_eq!(proofs.clone().count(), 2);
    for (row, f) in rows.iter().zip(proofs) {
        enclosed(id, f, if row.actor == actor("A") { "A" } else { "B" }, &row.range, "80/161");
        assert_eq!(f.state, FindingState::Established);
    }
    let Conclusion::Valid {
        ledger: book,
        standing: people,
        schedule: next,
    } = j.conclusion
    else {
        panic!("{id}")
    };
    assert_eq!(*book, ledger(epoch, &c));
    assert_eq!(*next, schedule(epoch));
    let retained = write::range("49/100", "1/2");
    assert_eq!(
        people.iter().map(|p| (&p.actor, &p.reduced)).collect::<Vec<_>>(),
        [(&actor("A"), &retained), (&actor("B"), &point("1"))]
    );
    assert_eq!(tested(&j.findings, Part::Certificate), [certificate(epoch)]);
    let mut safety = vec![reaches(Some("A"), &retained, "3/37", true)];
    let (sum, target) = if id == "Touch" {
        safety.push(reaches(Some("B"), &point("1"), "3/37", true));
        (write::range("249/100", "5/2"), "3/2")
    } else {
        (retained, "2/5")
    };
    assert_eq!(tested(&j.findings, Part::Safety), safety);
    assert_eq!(tested(&j.findings, Part::Door), [reaches(None, &sum, target, true)]);
}

/// Claim: Check proves each silent row and retains the supplied range (´tab:pnsecond:who´).
/// Evidence: Each silent person alone is false and a missing second row is defective.
/// ´claim:pnsecond:history-records´
/// ´test:unit:history-records´
#[test]
#[rustfmt::skip]
fn history_records(){
    let mut runs=Runs::default();
    for (id,epoch,range,a,b) in [
        ("Touch","Start","7:8","49/100 1/2","1"),
        ("LateTouch","Late","7:8","49/100 1/2","1"),
        ("NoFence","Rest","","",""),
        ("FalseSilentA","Quiet","6:7","0","1"),
        ("FalseSilentB","Quiet","6:7","49/100 1/2","0"),
        ("NoSilentRow","Late","7:8","49/100 1/2",""),
    ]{runs.row(id,||by_hand(id,epoch,range,a,b));}
    runs.finish();
}
