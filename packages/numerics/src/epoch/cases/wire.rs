//! Exact matrix powers for the untilted map (´def:pnnum:standing-map´). Entry i,j transports a unit from i to j.
//! The rows give reduced balances, counts, emissions and directed scores before normalization.
use super::*;
use crate::epoch::reason::Reason;
use Operation::{Check, Evaluate};
use amounts::Numbers;
use assessment::q;
use door_books::kept;
use inputs::{act, actor, anchor, gross, profile, registration, s, t};
use whole::{ends, less, op};

/// The same enclosure checks for the hand record and the delivered one.
pub(super) fn verified(id: &str, data: &Numbers, claims: &[ZeroRow], findings: Option<&[Finding]>) -> Vec<String> {
    let real = find(id).map_or_else(|| truth(id, data), Epoch::reference);
    assert_eq!(claims.len(), real.len());
    data.people
        .iter()
        .zip(claims)
        .zip(real)
        .map(|((person, claim), rate)| {
            let [a, b] = outward_books::ends(id, person.who, person.standing[0]);
            let [lo, hi] = [claim.range.lower.0.as_str(), claim.range.upper.0.as_str()];
            assert!(!less(lo, a) && !less(b, hi));
            if findings.is_some() && [a, b] == [lo, hi] {
                format!("{lo}:{hi}")
            } else if let Some(all) = findings {
                let f = all
                    .iter()
                    .find(|f| f.part == Part::Equilibrium && f.subject == Some(actor(person.who)))
                    .unwrap();
                let own = whole::own(std::slice::from_ref(f));
                contains([&own.lower.0, &own.upper.0], &rate, "1/1099511627776");
                assert!(!less(&own.lower.0, lo) && !less(hi, &own.upper.0));
                format!("{}:{}", own.lower.0, own.upper.0)
            } else {
                contains([lo, hi], &rate, "1/1048576");
                if a == b { a.to_owned() } else { format!("{lo}:{hi}") }
            }
        })
        .collect()
}

pub(super) fn proofs(id: &str, data: &Numbers, claims: &[ZeroRow], findings: &[Finding]) -> Vec<Vec<Comparison>> {
    claims
        .iter()
        .zip(verified(id, data, claims, Some(findings)))
        .map(|(r, span)| {
            let [a, b] = ends(&span);
            whole::comparisons(&r.actor, &r.range, &fence::dated(trial::interval(&format!("{a} {b}"))))
        })
        .collect()
}

type Matrix = Vec<Vec<String>>;
const FOUR: &[&str] = &["1/2", "1/4", "1/8", "1/8"];

fn powers(mut rows: Matrix, weights: &[&str]) -> (Matrix, Vec<Vec<String>>) {
    let n = rows.len();
    let square =
        |entry: &mut dyn FnMut(usize, usize) -> String| (0..n).map(|i| (0..n).map(|j| entry(i, j)).collect()).collect::<Matrix>();
    for r in &mut rows {
        let total = r.iter().fold(String::from("0"), |x, y| op(&x, '+', y));
        for x in r {
            *x = op(x, '/', &total);
        }
    }
    let mut power = rows.clone();
    let mut mix = square(&mut |_, _| "0".into());
    let mut first = vec![];
    for m in weights {
        first.push(power[0].clone());
        mix = square(&mut |i, j| op(&mix[i][j], '+', &op(m, '*', &power[i][j])));
        power = square(&mut |i, j| (0..n).fold(String::from("0"), |v, k| op(&v, '+', &op(&power[i][k], '*', &rows[k][j]))));
    }
    (mix, first)
}

fn reference(
    balances: &str,
    counts: &str,
    unit: &str,
    price: &str,
    edges: &str,
    masses: &[&str],
) -> (Vec<String>, Vec<[String; 2]>, String) {
    let count = counts.split_ascii_whitespace().collect::<Vec<_>>();
    let n = count.len();
    let money = balances
        .split_ascii_whitespace()
        .map(|b| op(b, '/', unit))
        .collect::<Vec<_>>();
    let amount = money.iter().map(String::as_str).collect::<Vec<_>>();
    let rates = (0..n).map(|i| op(amount[i], '/', count[i])).collect::<Vec<_>>();
    let emit = rates
        .iter()
        .map(|rate| {
            let share = op(&op(rate, '*', unit), '/', price);
            if less(&share, "1") { share } else { "1".into() }
        })
        .collect::<Vec<_>>();
    let mut rows = vec![vec![String::from("0"); n]; n];
    for (i, r) in rows.iter_mut().enumerate() {
        r[i] = "2".into();
    }
    for edge in edges.split_ascii_whitespace() {
        let [i, j] = edge.as_bytes()[..2] else { unreachable!() };
        let cell = &mut rows[usize::from(i - b'A')][usize::from(j - b'A')];
        *cell = op(cell, '+', edge.get(2..).filter(|x| !x.is_empty()).unwrap_or("1"));
    }
    let (mix, _) = powers(rows, masses);
    // For strictly positive masses, a positive entry records reach including all shorter paths.
    let mut width = "0".to_owned();
    let hulls = (0..n)
        .map(|j| {
            let (mut low, mut high) = (&rates[j], &rates[j]);
            for (i, row) in mix.iter().enumerate() {
                if emit[i] != "0" && row[j] != "0" {
                    if less(&rates[i], low) {
                        low = &rates[i];
                    }
                    if less(high, &rates[i]) {
                        high = &rates[i];
                    }
                }
            }
            let span = op(high, '-', low);
            if less(&width, &span) {
                width = span;
            }
            [low.clone(), high.clone()]
        })
        .collect();
    let rates = (0..n)
        .map(|j| {
            let incoming = |v: &[&str]| {
                let keep = op(&op("1", '-', &emit[j]), '*', v[j]);
                (0..n).fold(keep, |sum, i| op(&sum, '+', &op(&op(v[i], '*', &emit[i]), '*', &mix[i][j])))
            };
            op(&incoming(&amount), '/', &incoming(&count))
        })
        .collect();
    (rates, hulls, width)
}

/// Claim: Dense products transport the emitted counts and retain the rest (´def:pnnum:standing-map´).
/// Evidence: Powers checked before mixing, old one-step answers before partial emission and relays, each with the width.
/// ´test:unit:wire-reference´
#[test]
fn wire_reference() {
    let mut runs = Runs::default();
    runs.row("OneUnit", || {
        let (s, rows) = powers(
            ["2 1 0 0", "0 2 1 0", "0 0 2 1", "0 0 0 1"]
                .map(|v| v.split(' ').map(str::to_owned).collect())
                .to_vec(),
            FOUR,
        );
        assert_eq!(
            rows.iter().map(|r| r.join(" ")).collect::<Vec<_>>(),
            ["2/3 1/3 0 0", "4/9 4/9 1/9 0", "8/27 4/9 2/9 1/27", "16/81 32/81 8/27 1/9"]
        );
        assert_eq!(s[0], ["41/81", "31/81", "5/54", "1/54"]);
    });
    #[rustfmt::skip]
    let inputs = [
        ("OneHop","2 0","2 1","3/37","AB","1 2/5","1"),
        ("OneHop","71/37 1","3 1","3/37","AB","71/111 91/111","40/111"),
        ("OneHop","4 2 1","2 2 1","3/37","AB BC","2 4/3 1","1"),
        ("OneHop","3/37 2 1","2 2 1","3/37","AB BC","3/74 299/370 1","71/74"),
        ("OneHop","2 2 6","2 1 2","3/37","AB CB","1 2 3","2"),
        ("OneHop","3 2 3","3 1 1","3/37","AB AC","1 11/7 15/7","2"),
        ("OneHop","2 4 6","2 2 2","3/37","AB BC CA","5/3 5/3 8/3","2"),
        ("OneHop","1 4 8","1 2 2","3/37","CB BA","7/5 8/3 4","2"),
        ("OneHop","2 3 4","2 1 2","3/37","AB CB","1 15/7 2","2"),
        ("OneHop","3 1 3","3 1 1","3/37","AB AC","1 1 15/7","2"),
        ("FourHops","12 2 0","2 2 1","3/37","AB BC","6 227/72 188/179","6"),
        ("FourHops","120 0 0 0 1","2 2 2 2 1","3/37","AB BC CD DE","60 465/28 300/59 660/659 384/325","60"),
        ("FourHops","2 0 4","2 2 2","3/37","AB BC CA","279/196 123/319 246/133","2"),
        ("FourHops","4 2 0","2 2 2","3/37","AB BC CA","246/133 279/196 123/319","2"),
        ("FourHops","3/37 2 1","2 2 1","3/37","AB BC","3/74 6161/8362 11941/12580","71/74"),
    ];
    for (row, b, n, f, edges, want, width) in inputs {
        runs.row(row, || {
            let masses: &[&str] = if row == "OneHop" { &["1"] } else { FOUR };
            let (rates, _, found) = reference(b, n, "1", f, edges, masses);
            assert_eq!((rates.join(" ").as_str(), found.as_str()), (want, width));
        });
    }
    runs.finish();
}

const F: &str = "3/37";
const NAMES: [&str; 5] = ["A", "B", "C", "D", "E"];
const ACTS: [&str; 9] = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
const PROFILES: [&str; 5] = ["PA", "PB", "PC", "PD", "PE"];

pub(super) struct Epoch {
    id: &'static str,
    balances: &'static str,
    edges: &'static str,
    capacity: &'static str,
    policy: &'static str,
    support: [&'static str; 2],
    claims: &'static str,
}

#[rustfmt::skip]
const NEW:&[Epoch]=&[
    Epoch { id: "Second", balances: "36/37 6/37 0", edges: "AB BC", capacity: "5", policy: "1/5", support: ["3","4"], claims: "18/37 9/37:39/148 3/37:33/370" },
    Epoch { id: "Relay", balances: "360/37 0 0 0 3/37", edges: "AB BC CD DE", capacity: "9", policy: "1/5", support: ["35","36"], claims: "180/37 48/37:51/37 15/37:18/37 3/37:33/370 33/370:18/185" },
    Epoch { id: "FourDoor", balances: "2 9/10", edges: "AB", capacity: "4", policy: "39/40", support: ["0","3/4"], claims: "1 237/250:949/1000" },
    Epoch { id: "GridCap", balances: "4 1", edges: "AB", capacity: "4", policy: "1/2", support: ["3","4"], claims: "1 37/50:3/4" },
    Epoch { id: "TrueEquality", balances: "4 1", edges: "AB", capacity: "4", policy: "295/322", support: ["3","4"], claims: "1 37/50:3/4" },
    Epoch { id: "ForeignWidth", balances: "4 1", edges: "AB", capacity: "4", policy: "9/10", support: ["3","4"], claims: "1 3/5:1" },
    Epoch { id: "Weight", balances: "4 1 4", edges: "AB", capacity: "4", policy: "1/2", support: ["3","4"], claims: "1 1/2:1 2" },
    Epoch { id: "MiddleFails", balances: "6/37 0 12/37", edges: "AB BC CA", capacity: "6", policy: F, support: ["23/20","6/5"], claims: "21/185:9/74 57/1850:117/3700 27/185:57/370" },
    Epoch { id: "LastFails", balances: "12/37 6/37 0", edges: "AB BC CA", capacity: "6", policy: F, support: ["23/20","6/5"], claims: "27/185:57/370 21/185:9/74 57/1850:117/3700" },
    Epoch { id: "StraddleAtZeroWidth", balances: "2 1", edges: "AB", capacity: "4", policy: "1/2", support: ["0","2"], claims: "1 1" },
];

pub(super) fn find(id: &str) -> Option<&'static Epoch> {
    NEW.iter().find(|row| row.id == id)
}

impl Epoch {
    pub(super) fn people(&self) -> impl DoubleEndedIterator<Item = &'static str> {
        NAMES[..self.balances.split_whitespace().count()].iter().copied()
    }
    fn grid(&self) -> bool {
        assessment::wall(self.id) == "41/500"
    }
    fn unit(&self) -> &'static str {
        if self.grid() { "2" } else { "1" }
    }
    fn acts(&self) -> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
        let home = self.people().map(|a| (a, a, ""));
        let away = self
            .edges
            .split_whitespace()
            .map(|edge| (&edge[..1], &edge[1..], if self.id == "Weight" { "1/2" } else { "1" }));

        ACTS.into_iter().zip(home.chain(away)).map(|(id, (a, b, r))| (id, a, b, r))
    }
    pub(super) fn cells(&self) -> Vec<Cell> {
        self.acts()
            .map(|(id, a, b, r)| opinion_cells::cell(a, &[id], b, (!r.is_empty()).then_some(("1", r))))
            .collect()
    }
    pub(super) fn hull(&self, who: &str) -> [&'static str; 2] {
        match (self.id, who) {
            ("Second", "A") => ["18/37"; 2],
            ("Second", "B") => [F, "18/37"],
            ("Second", _) => ["0", "18/37"],
            ("Relay", "A") => ["180/37"; 2],
            ("Relay", "E") => [F, "180/37"],
            ("Relay", _) => ["0", "180/37"],
            ("MiddleFails", "B") | ("LastFails", "C") => ["0", "6/37"],
            ("MiddleFails" | "LastFails", _) => [F, "6/37"],
            ("FourDoor", "B") => ["9/10", "1"],
            ("StraddleAtZeroWidth", _) => ["1"; 2],
            (_, "B") => ["1/2", "1"],
            (_, "C") => ["2"; 2],
            _ => ["1"; 2],
        }
    }
    fn books(&self) -> Numbers {
        let calculate = |a: &str, sign, b: &str| kept(op(a, sign, b));
        let price = assessment::price(self.id);
        let people = self
            .people()
            .zip(self.balances.split_whitespace())
            .map(|(who, balance)| {
                let count = if self.acts().filter(|x| x.1 == who).count() == 2 {
                    "2"
                } else {
                    "1"
                };
                let debit = calculate(price, '*', count);
                let rate = calculate(balance, '/', &op(self.unit(), '*', count));
                large::person(
                    who,
                    [calculate(balance, '+', debit), count, debit, balance],
                    [rate, "", if rate == "0" { "0" } else { "1" }],
                )
            })
            .collect::<Vec<_>>();
        let totals = std::array::from_fn(|i| people.iter().fold("0", |x, p| calculate(x, '+', p.books[i])));
        let stamps = self.acts().map(|(id, a, _, _)| (id, a, "")).collect::<Vec<_>>();
        Numbers {
            capacity: self.capacity,
            ..large::reached(people, totals, stamps.leak(), self.policy)
        }
    }
    fn causes(&self) -> Causes {
        let mut c = base();
        depth::charter(&mut c.standing_rules);
        let data = self.books();
        c.entering.gross = data.people.iter().rev().map(|p| gross(p.who, p.books[0])).collect();
        c.present.capacity.number = fraction(self.capacity);
        c.present.policy.number = fraction(self.policy);
        if self.grid() {
            let grid = declared::GRID;
            declared::declare(&mut c.present.representation, &grid);
            declared::declare(&mut c.controller.next_representation, &grid);
            c.present.wall.number = fraction("41/500");
            c.present.numeraire.number = fraction("2");
            c.controller.next_numeraire.number = fraction("2");
            supplied(&mut c).number = fraction("41/250");
        }
        let index = |a| NAMES.iter().position(|&x| x == a).unwrap();
        for (id, a, b, reaction) in self.acts() {
            let (i, j) = (index(a), index(b));
            if a == b {
                c.frame.anchors.push(anchor(a, PROFILES[i], id));
                c.entering.current.push(registration(id, a, PROFILES[i]));
            } else {
                opinion_inputs::opinion(&mut c, id, a, PROFILES[j], "1", reaction);
                let row = opinion_inputs::member(&mut c, id);
                row.act_references = [i, j].map(|k| act(ACTS[k])).to_vec();
                row.profile_references = [i, j].map(|k| profile(PROFILES[k])).to_vec();
            }
        }
        c
    }
    fn image(&self, ranges: &str) -> Image {
        constant(self.people(), ranges.split_whitespace())
    }
    fn recovered(&self, rates: &[&str]) -> Numbers {
        whole::recover(self.books(), rates, [assessment::wall(self.id), self.unit()])
    }
}
pub(super) fn schedule(row: &Epoch) -> Schedule {
    let (branch, ideal, wall, price) = if row.grid() {
        ("cap", "451/5000", "9/100", "9/50")
    } else if matches!(row.id, "Second" | "Relay") {
        ("cap", "33/370", "33/370", "33/370")
    } else {
        ("hold", F, F, F)
    };
    let next = |x| base::value(Quantity::AmountPerAct(assessment::unit(row.id)), x, &s(), &s());
    let carry = |x| base::value(Quantity::Ratio, x, &s(), &t());
    let changed = |x| if branch == "hold" { carry(x) } else { ratio(x, &s()) };
    Schedule {
        boundary: s(),
        numeraire: next(row.unit()),
        wall: changed(wall),
        price: next(price),
        floor: changed(F),
        policy: carry(row.policy),
        branch: key(7, branch),
        ideal: Ideal::Rational(changed(ideal)),
    }
}

pub(super) fn delivery(row: &Epoch) -> Vec<Comparison> {
    use Relation::{GreaterEqual as Ge, LessEqual as Le};
    use Verdict::{Fail, Pass};
    use replay::gain;
    let le = |x, y, pass| assessment::test(None, q(x), Le, q(y), pass);
    let mut list = match row.id {
        "Second" | "Relay" => {
            let target = if row.id == "Second" { "296/675" } else { "148/3375" };
            vec![
                gain("63/740", Le, target, Fail),
                le("3/370", "3/740", false),
                gain("33/370", Ge, target, Pass),
            ]
        }
        "StraddleAtZeroWidth" => return vec![],
        "FourDoor" => vec![gain("63/740", Le, "32/15", Pass), le("57/740", F, true)],
        _ if row.grid() => vec![
            gain("861/10000", Le, "32/75", Fail),
            le("41/5000", "41/10000", false),
            gain("451/5000", Ge, "32/75", Pass),
        ],
        _ => return vec![],
    };
    list.push(verdict::error(&row.causes().controller.next_representation));
    let next = schedule(row);
    list.push(assessment::test(None, next.wall, Le, next.policy, true));
    list
}

/// Older epochs, with the same four powers as the new ones (´conv:pnwidth:earlier´).
pub(super) fn truth(id: &str, data: &Numbers) -> Vec<String> {
    let edges = match write::base_id(id) {
        "Q11" | "RootFirst" => "AB1/10",
        "Q12" | "Q13" => "AB BC",
        "Q14" | "Q33" => "CB BA",
        "Q15" | "Q38" => "AB CB",
        "Q16" | "Q17" | "Q39" => "AB AC",
        "Q18" => "AB BC CA",
        "ThreeHulls" => "CB CA AC",
        _ => "AB",
    };
    let column = |i: usize| data.people.iter().map(|p| p.books[i]).collect::<Vec<_>>().join(" ");
    let unit = unit(id);
    let price = assessment::price(id);
    let (standings, hulls, width) = reference(&column(3), &column(1), unit, price, edges, FOUR);
    assert_eq!(width, write::width(id), "{id}");
    for (p, hull) in data.people.iter().zip(hulls) {
        assert_eq!(hull, outward_books::ends(id, p.who, p.standing[0]), "{id} {}", p.who);
    }
    standings
}

pub(super) fn unit(id: &str) -> &'static str {
    if id == "LargeUnit" {
        "37"
    } else {
        write::terms(id).map_or("1", |terms| terms[2])
    }
}

/// Whether the record by hand claims the standings at zero tilt, also where the fence of Evaluate passes.
pub(super) fn anchored(id: &str) -> bool {
    write::open(id) && whole::epoch(id).is_none() && !matches!(id, "BigWall" | "TrialFirst" | "TrialRoot" | "NoAttempt")
}

/// One range for each person, with a colon between its ends.
fn constant<'a>(people: impl Iterator<Item = &'static str>, ranges: impl Iterator<Item = &'a str>) -> Image {
    let claim = |(who, range): (&str, &str)| rows::zero_row(who, &range.replace(':', " "));
    Image::ZeroAnchor(people.zip(ranges).map(claim).collect())
}

/// The claims by hand of an older row.
pub(super) fn hand(data: &Numbers) -> Image {
    let people = || data.people.iter().map(|person| person.who);
    constant(people(), people().map(|who| data.stamp(who)))
}

/// The books of an older row with the claims by hand, wider than the proof except where the hull suffices. Without an entry
/// a person claims the hull.
pub(super) fn moved(id: &str, data: Numbers) -> Numbers {
    let base = write::base_id(id);
    let claims: &[&str] = match base {
        "Straddle" | "LargeUnit" => &["3/5", "17/50:7/20"],
        "HalfEmission" => &["3/74", "17/25:69/100"],
        "Q9" => &["1", "49/100:1/2"],
        "Q10" | "Q19" | "Q20" => &["71/111", "39/50:79/100"],
        "Q11" | "RootFirst" => &["71/111", "23/25:93/100"],
        "Q12" => &["2", "143/100:36/25", "11/10:111/100"],
        "Q13" => &["3/74", "73/100:37/50", "47/50:19/20"],
        "Q14" => &["11/10:111/100", "143/100:36/25", "2"],
        "Q15" => &["1", "19/10:21/10", "3"],
        "Q16" => &["1", "3/2:151/100", "2:201/100"],
        "Q17" => &["1", "2:201/100", "3/2:151/100"],
        "Q18" => &["93/50:187/100", "17/10:171/100", "243/100:61/25"],
        "Q33" => &["87/50:7/4", "143/50:287/100", "4"],
        "Q38" => &["1", "2:201/100", "2"],
        "Q39" => &["1", "1", "2:201/100"],
        _ => &[],
    };
    let truth = truth(id, &data);
    let rates = data
        .people
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let [lo, hi] = outward_books::ends(id, p.who, p.standing[0]);
            let range = claims
                .get(i)
                .copied()
                .unwrap_or_else(|| if lo == hi { lo } else { kept(format!("{lo}:{hi}")) });
            contains(ends(range), &truth[i], "100");
            range
        })
        .collect::<Vec<_>>();
    whole::recover(data, &rates, [assessment::wall(id), unit(id)])
}

pub(super) fn contains([lo, hi]: [&str; 2], real: &str, limit: &str) {
    assert!(!less(hi, lo) && !less(limit, &op(hi, '-', lo)), "{lo}..{hi}");
    assert!(!less(real, lo) && !less(hi, real), "{real} outside {lo}..{hi}");
}

impl Epoch {
    fn reference(&self) -> Vec<String> {
        let data = self.books();
        let counts = data.people.iter().map(|p| p.books[1]).collect::<Vec<_>>().join(" ");
        let (mut rates, hulls, width) = reference(
            self.balances,
            &counts,
            self.unit(),
            assessment::price(self.id),
            self.edges,
            FOUR,
        );
        assert_eq!(width, write::width(self.id));
        for (person, hull) in self.people().zip(hulls) {
            assert_eq!(hull, self.hull(person));
        }
        match self.id {
            "FourDoor" => rates[1] = whole::standing(self.id).0[0].clone(),
            "Weight" => rates[1] = op("724214292124935920807218093523", '/', "1000000000000000000000000000000"),
            _ => {}
        }
        rates
    }

    // A foreign record supplies its rates. Only the proof interval is free, inside the independently checked claim.
    fn replay(&self, r: &Record, rates: &[&str], recovered: bool) {
        let c = &r.causes.0;
        let reply = check::run(c, r, AMPLE);
        verdict::receipt(c, &reply.receipt, Check);
        let got = reply.result;
        let data = self.recovered(rates);
        let proofs = match &r.image {
            Image::Unique => vec![],
            Image::ZeroAnchor(claims) => proofs(self.id, &data, claims, &got.findings),
            Image::Trial(rows) => whole::trial_proofs(self.id, &data, rows, &got.findings),
        };
        assert!(
            proofs
                .iter()
                .flatten()
                .all(|v| matches!(v,Comparison::Tested(x) if x.verdict==Verdict::Pass))
        );
        let Support::Range(f) = &r.attempts[0].support else {
            unreachable!()
        };
        let mut want = replay::complete(self.id, &data, [&f.lower.0, &f.upper.0], &proofs);
        let stop = match (self.id, recovered) {
            ("TrueEquality" | "ForeignWidth", false) => {
                Some((Part::Door, None, "present.policy", "door", FindingState::Contradicted))
            }
            ("MiddleFails" | "LastFails", _) => Some((
                Part::Safety,
                Some(actor(if self.id == "MiddleFails" { "B" } else { "C" })),
                "present.wall",
                "safety",
                FindingState::Contradicted,
            )),
            _ => None,
        };
        if let Some((part, subject, field, reason, state)) = stop {
            let at = want
                .findings
                .iter()
                .position(|f| f.part == part && f.subject == subject)
                .unwrap();
            want.findings.truncate(at + 1);
            let last = &mut want.findings[at];
            last.detail = None;
            last.place = replay::place(field, None);
            last.reason = Some(Reason::expected(reason));
            last.state = state;
            want.reached = part;
            want.conclusion = Conclusion::Invalid;
        }
        assert_eq!(
            (got.reached, &got.conclusion),
            (want.reached, &want.conclusion),
            "{:?}",
            got.findings.last()
        );
        registrations::compare_prefix(c, &got.findings, &want.findings);
    }
    pub(super) fn before_image(&self) -> (Record, Vec<Finding>) {
        let data = self.recovered(&self.claims.split_whitespace().collect::<Vec<_>>());
        (
            record(&self.causes()),
            replay::complete(self.id, &data, self.support, &[]).findings,
        )
    }
    fn hand(&self) {
        let c = self.causes();
        let mut r = record(&c);
        sound::range(&mut r, self.support[0], self.support[1]);
        let mut rates = self.claims.split_whitespace().collect::<Vec<_>>();
        r.image = match self.id {
            "FourDoor" => {
                rates[1] = "189/200:119/125";
                Image::Trial(vec![rows::row("A", "1", "1"), rows::row("B", "19/20", "237/250 949/1000")])
            }
            "StraddleAtZeroWidth" => Image::Unique,
            _ => self.image(self.claims),
        };
        self.replay(&r, &rates, false);
        if self.id == "StraddleAtZeroWidth" {
            r.image = self.image(self.claims);
            let reply = check::run(&c, &r, AMPLE);
            verdict::receipt(&c, &reply.receipt, Check);
            let mut prefix = replay::complete(self.id, &self.recovered(&rates), self.support, &[]).findings;
            prefix.retain(|f| f.part < Part::Equilibrium);
            prefix.push(rows::finding(
                Part::Equilibrium,
                ("record.image", None, "", "extra", "Unique, ZeroAnchor"),
            ));
            assert_eq!(
                (reply.result.reached, reply.result.conclusion),
                (Part::Equilibrium, Conclusion::Invalid)
            );
            registrations::compare_prefix(&c, &reply.result.findings, &prefix);
        }
        if self.id == "Weight" {
            rates[1] = "18/25:73/100";
            r.image = self.image(&rates.join(" "));
            self.replay(&r, &rates, false);
        }
    }
}

/// Claim: Both calls use every depth through the last safety test (´verif:pnwidth:four-join´).
/// Evidence: Supplied supports select the rung and supplied claims reach the gates.
/// ´test:unit:wire-epochs´
#[test]
fn wire_epochs() {
    let mut runs = Runs::default();
    for row in NEW {
        if !matches!(row.id, "FourDoor" | "Weight") {
            runs.row(row.id, || row.hand());
        }
        if !matches!(row.id, "FourDoor" | "Weight" | "Relay" | "StraddleAtZeroWidth") {
            runs.row(row.id, || row.produce());
        }
    }
    runs.finish();
    old_request();
}

impl Epoch {
    fn produce(&self) {
        let causes = self.causes();
        let reply = evaluate::run(&causes, AMPLE);
        verdict::receipt(&causes, &reply.receipt, Evaluate);
        let (Evaluation::Delivered { assessment, .. } | Evaluation::Rejected { assessment }) = &reply.result else {
            panic!("{:?}", reply.result)
        };
        let AfterSolvency::Judged(found) = &assessment.admission else {
            unreachable!()
        };
        let Some(Support::Range(f)) = write::fresh(self.id, Evaluate) else {
            unreachable!()
        };
        // Accept a free enclosure only after checking against a separate standing. Its dates,
        // order and use throughout the ledger and the delivered record are fixed.
        let mut rates: Vec<&str> = vec![];
        let image = match &found.solution.image {
            Image::Trial(v) if self.id == "FourDoor" => {
                let second = whole::range_of_b(self.id, &self.books(), v, &f.upper.0);
                rates.extend(["1", kept(second)]);
                Image::Trial(v.clone())
            }
            Image::ZeroAnchor(claims) if self.id != "FourDoor" => {
                let recovered = verified(self.id, &self.books(), claims, None);
                rates.extend(recovered.into_iter().map(kept));
                self.image(&rates.join(" "))
            }
            other => panic!("{} {other:?}", self.id),
        };
        let books = self.recovered(&rates);
        let count = books.totals[1];
        let [lo, hi] = ends(books.door[0]);
        assert!(!less(&op(count, '/', "1048576"), &op(hi, '-', lo)));
        let cert = (self.id == "FourDoor").then_some(f.upper.0.as_str());
        let mut expected = assessment::filled(self.id, &books, cert);
        let AfterSolvency::Judged(judged) = &mut expected.admission else {
            unreachable!()
        };
        judged.solution.image = image.clone();
        let mut proof = record(&causes);
        proof.attempts[0].support = write::range(&f.lower.0, &f.upper.0);
        proof.image = image;
        let want = if matches!(self.id, "TrueEquality" | "MiddleFails" | "LastFails") {
            Evaluation::Rejected {
                assessment: Box::new(expected),
            }
        } else {
            Evaluation::Delivered {
                assessment: Box::new(expected),
                schedule: Box::new(schedule(self)),
                record: Box::new(proof),
            }
        };
        assert_eq!(reply.result, want, "{} Evaluate", self.id);
        if let Evaluation::Delivered { record: out, .. } = &reply.result {
            self.replay(out, &rates, true);
        }
    }
}

/// Claim: The last registration receives both amounts and counts (´verif:pnwidth:relay´).
/// Evidence: Exact fractions enclose the stamps of each person on the chain.
/// ´test:unit:wire-relay´
#[test]
fn wire_relay() {
    find("Relay").unwrap().produce();
}

/// Claim: Trial recovery uses the published fence and the image at the supplied point (´verif:pnwidth:four-door´).
/// Evidence: The residual bound checked against thirty decimals and both cells of the fence.
/// ´test:unit:wire-door´
#[test]
fn wire_door() {
    let row = find("FourDoor").unwrap();
    row.hand();
    row.produce();
}

/// Claim: Weight uses the square root throughout the epoch (´verif:pnwidth:four-join´).
/// Evidence: The isolated person changes neither width nor price. The hull alone proves the wide claim.
/// ´test:unit:wire-weight´
#[test]
fn wire_weight() {
    let row = find("Weight").unwrap();
    row.hand();
    row.produce();
}

/// Both public calls end in the declarations with the same answer (´alg:pnwidth:settings´).
pub(super) fn refused(c: &Causes, r: &Record, want: (Place, &'static str, Shown)) {
    let made = evaluate::run(c, AMPLE);
    verdict::receipt(c, &made.receipt, Evaluate);
    let reply = check::run(c, r, AMPLE);
    verdict::receipt(c, &reply.receipt, Check);
    let (fault, (findings, conclusion)) = depth::refusal(c, &made.receipt, &reply.receipt, want);
    assert_eq!(made.result, Evaluation::Stopped { fault, findings: vec![] });
    let want = Judgment {
        reached: Part::Declarations,
        findings,
        conclusion,
    };
    assert_eq!(reply.result, want);
}

/// One mass or a repeated strength still fails at the entries (´verif:pnwidth:rungs´).
fn old_request() {
    let mut runs = Runs::default();
    for middle in ["", "1"] {
        runs.row("OldRequest", || {
            let second = find("Second").unwrap();
            let mut c = second.causes();
            if middle.is_empty() {
                let profile = &mut c.standing_rules;
                profile.depth.number = fraction("1");
                profile.depth_masses = vec![q("1")];
                profile.hop_shape = vec![q("1")];
            } else {
                c.standing_rules.rungs.insert(1, q(middle));
            }
            let mut r = record(&c);
            sound::range(&mut r, "3", "4");
            r.image = second.image(second.claims);
            let equal = assessment::test(None, q("1"), Relation::Less, q("1"), false);
            let (field, row, reason, shown) = match middle {
                "" => ("standing_rules.depth_masses", None, "setting", Shown::One(Operand::Length(1))),
                _ => ("standing_rules.rungs", Some(1), "order", Shown::Compared(vec![equal])),
            };
            refused(&c, &r, (replay::place(field, row), reason, shown));
        });
    }
    runs.finish();
}

/// Claim: Check accepts the delivered record and both replies survive intervening calls and stops (´verif:standing:history´).
/// Evidence: `Second`, where C keeps one act, is asked again straight after `FourDoor`, and `FourDoor` straight after its own
/// two stops. Independent rates expose an error that both times share.
/// ´test:unit:wire-again´
#[test]
fn wire_again() {
    let handoff = |id| {
        let c = find(id).unwrap().causes();
        let made = evaluate::run(&c, AMPLE);
        let Evaluation::Delivered { record, .. } = &made.result else {
            panic!("{id} {:?}", made.result)
        };
        let checked = check::run(&c, record, AMPLE);
        let Conclusion::Valid { standing, .. } = &checked.result.conclusion else {
            panic!("{id} {:?}", checked.result.findings.last())
        };
        let root = whole::standing("FourDoor").0;
        let expected: &[&str] = if id == "FourDoor" {
            &["1", &root[0]]
        } else {
            &["18/37", "227/888", "564/6623"]
        };
        assert_eq!(standing.len(), expected.len());
        for ((person, real), name) in standing.iter().zip(expected).zip(["A", "B", "C"]) {
            assert_eq!(person.actor, actor(name));
            let bounds = match &person.reduced {
                Support::Exact(value) => [&value.number.0[..]; 2],
                Support::Range(range) => [&range.lower.0[..], &range.upper.0[..]],
            };
            contains(bounds, real, "1/1048576");
        }
        (made, checked)
    };
    let second = handoff("Second");
    let first = handoff("FourDoor");
    // No stop may stand between the two questions here, because it could clear what the first one left.
    assert_eq!(handoff("Second"), second);
    let c = find("FourDoor").unwrap().causes();
    let short = |work| Limits { work, ..AMPLE };
    let Evaluation::Delivered { record, .. } = &first.0.result else {
        unreachable!()
    };
    let stopped = evaluate::run(&c, short(first.0.receipt.usage.work - 1));
    assert!(matches!(stopped.result, Evaluation::Stopped { .. }));
    let reply = check::run(&c, record, short(first.1.receipt.usage.work - 1));
    assert!(matches!(reply.result.conclusion, Conclusion::NotEstablished { .. }));
    assert_eq!(handoff("FourDoor"), first);
    let Evaluation::Delivered { record: other, .. } = &second.0.result else {
        unreachable!()
    };
    let mixed = check::run(&c, other, AMPLE).result;
    assert_eq!(mixed.conclusion, Conclusion::Invalid);
    assert_eq!(mixed.findings.last().unwrap().reason.map(Reason::code), Some("binding"));
    assert!(mixed.findings.iter().all(|f| f.part == Part::Association));
}
