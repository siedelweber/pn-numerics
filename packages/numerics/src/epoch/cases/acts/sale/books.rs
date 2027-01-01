//! The whole answers, with two independent records (´verif:pntrade:pair´).
use super::*;
use crate::epoch::arithmetic::questions::ascending;
use crate::epoch::reason::Reason;
use Relation::{GreaterEqual as Ge, LessEqual as Le};
use Verdict::{Fail, Pass};
use assessment::test as comparison;
use fence::grid;
use history_books::cash as money;
use receive::recipients;
use whole::{less, op};
type Line = (&'static str, &'static str, [i32; 11], &'static [i32]);

// Author, today's acts, eleven ledger columns and the allocation price followed by any additional benchmarks in 1/370 U.
#[rustfmt::skip]
fn lines(id:&str)->&'static [Line]{
    match id {
        "Wait"=>&[
            ("B","bk",[0,0,0,0,800,2,60,800,60,740,2],&[60,60,120,430]),
            ("S","ah",[0,0,0,0,430,2,60,430,60,370,2],&[60,60,120,430]),
            ("","",[0,0,0,0,1230,4,120,1230,120,1110,4],&[])],
        "Sale"|"NoEvent"|"Other"|"Negative"=>&[
            ("B","rs",[800,60,2,740,800,2,60,1600,120,1480,4],&[120,120,240,860]),
            ("S","",[430,60,2,370,0,0,0,430,60,370,2],&[60]),
            ("","",[1230,120,4,1110,800,2,60,2030,180,1850,6],&[])],
        "Later"=>&[
            ("B","q",[1600,120,4,1480,403,1,33,2003,153,1850,5],&[165,153,318,1078]),
            ("S","",[430,60,2,370,370,0,0,800,60,740,2],&[66]),
            ("","",[2030,180,6,1850,773,1,33,2803,213,2590,7],&[])],
        "Pair"|"Again"=>&[
            ("B","bkrs",[0,0,0,0,1600,4,120,1600,120,1480,4],&[120,120,240,860]),
            ("S","ach",[0,0,0,0,1200,3,90,1200,90,1110,3],&[90,90,180,645]),
            ("","",[0,0,0,0,2800,7,210,2800,210,2590,7],&[])],
        "Both"=>&[
            ("B","bekr",[0,0,0,0,1600,4,120,1600,120,1480,4],&[120,120,240,860]),
            ("S","ah",[0,0,0,0,800,2,60,800,60,740,2],&[60,60,120,430]),
            ("","",[0,0,0,0,2400,6,180,2400,180,2220,6],&[])],
        "Zero"=>&[
            ("B","bkr",[0,0,0,0,1200,3,90,1200,90,1110,3],&[90,90,180,645]),
            ("S","ah",[0,0,0,0,60,2,60,60,60,0,2],&[60,60,120,430]),
            ("","",[0,0,0,0,1260,5,150,1260,150,1110,5],&[])],
        "Short"=>&[
            ("B","bkr",[0,0,0,0,1200,3,90,1200,90,1110,3],&[90,90,180,645]),
            ("S","ah",[0,0,0,0,50,2,60,50,60,-10,2],&[60,60,120,430]),
            ("","",[0,0,0,0,1250,5,150,1250,150,1100,5],&[])],
        "Self"=>&[
            ("B","abkr",[0,0,0,0,1600,4,120,1600,120,1480,4],&[120,120,240,860]),
            ("","",[0,0,0,0,1600,4,120,1600,120,1480,4],&[])],
        "Start"=>&[
            ("B","bk",[0,0,0,0,800,2,60,800,60,740,2],&[60,60,120,430]),
            ("","",[0,0,0,0,800,2,60,800,60,740,2],&[])],
        "Join"=>&[
            ("B","r",[800,60,2,740,400,1,30,1200,90,1110,3],&[90,90,180,645]),
            ("S","ah",[0,0,0,0,800,2,60,800,60,740,2],&[60,60,120,430]),
            ("","",[800,60,2,740,1200,3,90,2000,150,1850,5],&[])],
        _=>panic!("{id}")
    }
}

#[rustfmt::skip]
fn cells_for(id:&str,c:&Causes)->Vec<Cell>{
    let normal="aB rS";
    let (past,now,to,numbers,scores)=match id{
        "Wait"=>("","hkba","","","BB 3, SS 9/4"),
        "Sale"=>("hkba","rs",normal,"","BB ^7/2, BS 1, SB 1/4, SS 2"),
        "NoEvent"=>("hkba","rs","","","BB ^9/2, SS 9/4"),
        "Other"=>("hkba","rs","aB sS","","BB 4, BS ^1/2, SB 1/4, SS 2"),
        "Negative"=>("hkba","rs","rS","a -1/4 1/4","BB ^7/2, BS 1, SS 9/4"),
        "Later"=>("hkbars","q",normal,"","BB ^9/2, BS 1, SB 1/4, SS 2"),
        "Pair"|"Again"=>("","hkbacrs","aB cB rS sS","","BB 3, BS ^3/2, SB 1/2, SS 2"),
        "Both"=>("","hkbear",normal,"","BB 4, BS 1, SB 1/4, SS 2"),
        "Zero"=>("","hkbar","aB","r 0 1","BB 3, SB 1/4, SS 2"),
        "Self"=>("","kbar","","","BB 17/4"),
        "Start"=>("","kb","","","BB 3"),
        "Join"=>("kb","har",normal,"","BB 3, BS 1, SB 1/4, SS 2"),
        _=>panic!("{id}"),
    };
    recipients(c,past,now,to,numbers,scores)
}

struct Sheet<'a> {
    id: &'a str,
    c: &'a Causes,
    book: Ledger,
    cells: Vec<Cell>,
    sources: Vec<Source>,
    hulls: Vec<Hull>,
    // B, S; sum, mean, headroom, slack, limit and the comparison at Check's door.
    gates: [&'static str; 8],
    wide: bool,
}
impl<'a> Sheet<'a> {
    fn new(id: &'a str, c: &'a Causes) -> Self {
        let book = listed(c, lines(id));
        let cells = if id == "Short" { vec![] } else { cells_for(id, c) };
        #[rustfmt::skip]
    let gates=match id{
        "Wait"=>["1","1/2","3","3/4","1","0","4","2"],
        "Sale"=>["173/183","523/726","346/183","173/183","163/183","2","4","1"],
        "NoEvent"=>["1","1/2","2","1","1","2","4","1"],
        "Other"=>["181977/191302","80463/123626","181977/95651","181977/191302","86326/95651","2","4","1"],
        "Negative"=>["1","15886/22447","2","1","1","2","4","1"],
        "Later"=>["1","1","1","1","1/2","3","4","1/2"],
        "Pair"|"Again"=>["1","1","7","1","7/2","0","7","7/2"],
        "Both"=>["1","1","6","1","3","0","6","3"],
        "Zero"=>["1","0","3","3/5","1/2","0","5",""],
        "Short"=>["","","","","","0","5",""],
        "Self"=>["1","","4","1","2","0","4","2"],
        "Start"=>["1","","2","1","1","2","4","1"],
        "Join"=>["1","1","3","1","3/2","1","4","3/2"],
        _=>panic!("{id}"),
    };
        let wide = matches!(id, "Sale" | "Other" | "Negative");
        let mut sources = vec![];
        let mut hulls = vec![];
        if id != "Short" {
            for (i, column) in book.authors.iter().enumerate() {
                let who = column.actor.clone();
                let rate = match (id, i) {
                    ("Wait" | "Sale" | "NoEvent" | "Other" | "Negative", 1) => "1/2",
                    ("Zero", 1) => "0",
                    _ => "1",
                };
                let low = if wide && (id != "Negative" || i == 1) { "1/2" } else { rate };
                sources.push(Source {
                    actor: who.clone(),
                    rate: ratio(rate, &c.frame.current),
                    emission: ratio(if rate == "0" { "0" } else { "1" }, &c.frame.current),
                });
                hulls.push(Hull {
                    actor: who,
                    lower: ratio(low, &c.frame.current),
                    upper: ratio(if wide { "1" } else { rate }, &c.frame.current),
                });
            }
        }
        Self {
            id,
            c,
            book,
            cells,
            sources,
            hulls,
            gates,
            wide,
        }
    }
    fn today(&self, mut v: Value) -> Value {
        v.boundary = self.c.frame.current.clone();
        v.vintage = self.c.frame.current.clone();
        v
    }
    fn q(&self, n: &str) -> Value {
        ratio(n, &self.c.frame.current)
    }
    fn amount(&self, n: i32) -> Value {
        self.today(money(n))
    }
    fn n(&self, n: &str) -> Value {
        self.today(count(n))
    }
    fn band(&self, pair: &str) -> Support {
        if let Some((x, y)) = pair.split_once(' ') {
            let mut v = write::range(x, y);
            let Support::Range(r) = &mut v else { unreachable!() };
            r.boundary = self.c.frame.current.clone();
            r.vintage = self.c.frame.current.clone();
            v
        } else {
            exact(self.q(pair))
        }
    }
    fn manuscript(&self) -> Record {
        let mut r = record(self.c);
        let [b, s] = match self.id {
            "Sale" => ["47/50 19/20", "18/25 73/100"],
            "Other" => ["19/20 24/25", "13/20 33/50"],
            "Negative" => ["1 1", "7/10 71/100"],
            _ => return r,
        };
        r.attempts[0].support = self.band("3 4");
        let zero = |who, x| {
            let Support::Range(range) = self.band(x) else { unreachable!() };
            ZeroRow {
                actor: actor(who),
                range: *range,
            }
        };
        r.image = Image::ZeroAnchor(vec![zero("B", b), zero("S", s)]);
        r
    }
    fn published(&self) -> Vec<Attempt> {
        let mut attempts = record(self.c).attempts;
        if self.wide {
            let Support::Range(mut r) = write::cell(15_713_637_526, 32) else {
                unreachable!()
            };
            r.boundary = self.c.frame.current.clone();
            r.vintage = self.c.frame.current.clone();
            attempts[0].support = Support::Range(r);
        }
        attempts
    }
    fn date_of_range(&self, range: &RangeSupport) {
        let day = &self.c.frame.current;
        assert_eq!(
            (&range.boundary, &range.vintage, &range.quantity),
            (day, day, &Quantity::Ratio)
        );
    }
    fn contains(&self, standing: &Support, x: &str, open: bool) {
        if !open {
            assert_eq!(standing, &exact(self.q(x)));
            return;
        }
        let Support::Range(r) = standing else { panic!("{standing:?}") };
        let (low, high) = (&r.lower.0, &r.upper.0);
        self.date_of_range(r);
        assert!(!less(x, low) && !less(high, x), "{standing:?} misses {x}");
    }
    fn person(&self, i: usize, p: &Standing, manual: bool) {
        assert_eq!(p.actor, self.book.authors[i].actor);
        let open = self.hulls[i].lower != self.hulls[i].upper;
        self.contains(&p.reduced, self.gates[i], open);
        if open {
            let Support::Range(r) = &p.reduced else { unreachable!() };
            if manual {
                let Image::ZeroAnchor(rows) = self.manuscript().image else {
                    unreachable!()
                };
                assert_eq!(**r, rows[i].range);
            } else {
                assert!(!less("1/1048576", &op(&r.upper.0, '-', &r.lower.0)));
            }
        }
        // u is one. Check each amount's own dimension before comparing its two bounds.
        let mut full = p.full.clone();
        let kind = match &mut full {
            Support::Range(v) => &mut v.quantity,
            Support::Exact(v) => &mut v.quantity,
        };
        assert_eq!(*kind, Quantity::Amount(name("U")));
        *kind = Quantity::Ratio;
        assert_eq!(full, p.reduced);
    }
    fn check_at(&self, who: Option<Key>, left: &Support, n: &str, pass: bool) -> Comparison {
        Comparison::Tested(Tested {
            subject: who,
            left: left.clone(),
            relation: Ge,
            right: exact(self.q(n)),
            verdict: if pass { Pass } else { Fail },
        })
    }
    fn wall(&self) -> &str {
        if self.id == "Later" { "33/370" } else { "3/37" }
    }
    fn certificate(&self) -> Comparison {
        comparison(None, self.q("0"), Le, self.q("1"), true)
    }
    fn shown(&self, a: &Assessment) {
        assert_eq!(a.ledger, self.book);
        assert_eq!(a.slack, self.n(self.gates[5]));
        assert_eq!(
            a.capacity,
            comparison(None, self.book.total.new_count.clone(), Le, self.n(self.gates[6]), true)
        );
        assert_eq!(a.policy, comparison(None, self.q(self.wall()), Le, self.q("1/2"), true));
        let mut facts = vec![];
        let mut balances = vec![];
        let mut levels = vec![];
        for &(who, _, x, marks) in &lines(self.id)[..self.book.authors.len()] {
            let personal = |cost, pass| Personal {
                actor: actor(who),
                comparison: comparison(Some(actor(who)), self.amount(x[9]), Ge, cost, pass),
            };
            facts.push(personal(self.amount(0), x[9] >= 0));
            let price = self.today(base::value(
                Quantity::AmountPerAct(name("U")),
                self.wall(),
                &inputs::t(),
                &inputs::t(),
            ));
            balances.push(personal(price, x[9] >= 30));
            if let &[_, p, w, d] = marks {
                levels.push(Benchmarks {
                    actor: actor(who),
                    payment: self.amount(p),
                    wall: self.amount(w),
                    door: self.amount(d),
                });
            }
        }
        assert_eq!(a.solvency, facts);
        assert_eq!(a.balances, balances);
        assert_eq!(a.benchmarks, levels);
        if self.id == "Short" {
            assert!(matches!(a.admission, AfterSolvency::Insolvent));
            return;
        }
        let AfterSolvency::Judged(a) = &a.admission else { panic!() };
        let s = &a.solution;
        assert_eq!(s.attempts, self.published());
        assert_eq!(s.rung, self.q(if self.wide { "0" } else { "1" }));
        assert_eq!(s.width, exact(self.q(if self.wide { "1/2" } else { "0" })));
        assert_eq!(a.certificate, self.certificate());
        assert_eq!((&s.cells, &s.sources, &s.hulls), (&self.cells, &self.sources, &self.hulls));
        assert_eq!(s.standing.len(), self.sources.len());
        let mut safety = vec![];
        let mut stamps = vec![];
        let mut limits = vec![];
        for (i, x) in s.standing.iter().enumerate() {
            self.person(i, x, false);
            let ok = !(self.id == "Zero" && i == 1);
            let wall = self.check_at(Some(x.actor.clone()), &x.reduced, self.wall(), ok);
            limits.push(Thresholds {
                actor: x.actor.clone(),
                wall: wall.clone(),
                door: self.check_at(Some(x.actor.clone()), &x.reduced, "1/2", ok),
            });
            let letters = lines(self.id)[i].1;
            if !letters.is_empty() {
                safety.push(Personal {
                    actor: x.actor.clone(),
                    comparison: wall,
                });
            }
            for ch in letters.chars() {
                stamps.push(Stamp {
                    act: act(&ch.to_string()),
                    author: x.actor.clone(),
                    reduced: x.reduced.clone(),
                });
            }
        }
        stamps.sort_by_key(|s| s.act.clone());
        assert_eq!(a.stamps, stamps);
        assert_eq!(a.thresholds, limits);
        assert_eq!(a.safety, safety);
        let [_, _, sum, mean, room, ..] = self.gates;
        let open = matches!(self.id, "Sale" | "Other");
        self.contains(&a.stamp_sum, sum, open);
        self.contains(&a.headroom, room, open);
        let average = a.mean.as_ref().unwrap();
        self.contains(average, mean, open);
        assert_eq!(a.door, self.check_at(None, average, "1/2", true));
    }

    fn schedule(&self) -> Schedule {
        let (branch, w) = if self.wide {
            ("cap", "33/370")
        } else if self.id == "Later" {
            ("floor", "3/37")
        } else {
            ("hold", "3/37")
        };
        let now = &self.c.frame.current;
        let next = &self.c.frame.successor;
        let wall = |n| base::value(Quantity::Ratio, n, next, if branch == "hold" { now } else { next });
        let price = |n| base::value(Quantity::AmountPerAct(name("U")), n, next, next);
        Schedule {
            boundary: next.clone(),
            numeraire: price("1"),
            wall: wall(w),
            price: price(w),
            floor: wall("3/37"),
            policy: base::value(Quantity::Ratio, "1/2", next, now),
            branch: key(7, branch),
            ideal: Ideal::Rational(wall(w)),
        }
    }

    fn delivery(&self) -> Vec<Comparison> {
        let s = self.schedule();
        let le = |x, y, pass| comparison(None, self.q(x), Le, self.q(y), pass);
        let mut tests = if self.wide {
            let gain = |x, n, relation, verdict| {
                let Support::Range(mut left) = write::cell(n, 48) else {
                    unreachable!()
                };
                left.boundary = self.c.frame.current.clone();
                left.vintage = left.boundary.clone();
                Comparison::Gain(Box::new(GainComparison {
                    wall: self.q(x),
                    left: *left,
                    relation,
                    right: self.q("32/75"),
                    verdict,
                }))
            };
            vec![
                gain("63/740", 418_392_394_530_265, Le, Fail),
                le("3/370", "3/740", false),
                gain("33/370", 399_284_218_375_577, Ge, Pass),
            ]
        } else if self.id == "Later" {
            vec![
                le("627/7400", "3/37", false),
                le("3/37", "693/7400", true),
                le("297/3700", "3/37", true),
            ]
        } else {
            vec![le("57/740", "3/37", true), le("3/37", "63/740", true)]
        };
        tests.push(verdict::error(&self.c.controller.next_representation));
        tests.push(comparison(None, s.wall, Le, s.policy, true));
        tests
    }

    // Check prints the prior funds in input order, while the findings follow the actor keys.
    fn personal(&self, part: Part, i: usize, detail: Detail, evidence: Vec<Comparison>) -> Finding {
        let who = self.book.authors[i].actor.clone();
        let mut f = replay::closed(part, "entering.gross", Some(detail), evidence);
        f.place.row = Some(u32::from(self.book.authors.len() == 2 && who == actor("B")));
        f.subject = Some(who);
        f
    }

    fn failure(mut f: Finding, negative: bool) -> Finding {
        f.state = FindingState::Contradicted;
        f.reason = Some(if negative { Reason::SOLVENCY } else { Reason::SAFETY });
        f.place = if negative {
            replay::place("entering.gross", Some(0))
        } else {
            replay::place("present.wall", None)
        };
        f.detail = None;
        f
    }

    fn settings(&self) -> Vec<Finding> {
        use Part::{Allocation, Ledger};
        let mut list = replay::opening();
        list[1].evidence = verdict::declaration_evidence(self.c);
        for (i, column) in self.book.authors.iter().enumerate() {
            let detail = history_books::ledger_entry(&self.book, column.clone());
            let ok = self.id != "Short" || i == 0;
            let balance = column.columns.balance.clone();
            let test = comparison(Some(column.actor.clone()), balance, Ge, self.amount(0), ok);
            let f = self.personal(Ledger, i, detail, vec![test]);
            if !ok {
                list.push(Self::failure(f, true));
                return list;
            }
            list.push(f);
        }
        let total = Detail::Totals(Box::new(self.book.total.clone()));
        list.push(replay::closed(Ledger, "Epoch.ledger", Some(total), vec![]));
        for (i, x) in self.sources.iter().enumerate() {
            let authored = self.cells.iter().filter(|a| a.author == x.actor).cloned().collect();
            let detail = Detail::Allocation {
                cells: authored,
                source: Box::new(x.clone()),
                hull: Box::new(self.hulls[i].clone()),
            };
            let p = lines(self.id)[i].3[0];
            let balance = self.book.authors[i].columns.balance.clone();
            let ok = self.id != "Zero" || i == 0;
            let need = comparison(Some(x.actor.clone()), balance, Ge, self.amount(p), ok);
            list.push(self.personal(Allocation, i, detail, vec![need]));
        }
        let width = Detail::Width(exact(self.q(if self.wide { "1/2" } else { "0" })));
        list.push(replay::closed(Allocation, "Epoch.width", Some(width), vec![]));
        list
    }

    fn dated(&self, mut evidence: Vec<Comparison>) -> Vec<Comparison> {
        for x in &mut evidence {
            let Comparison::Tested(x) = x else { unreachable!() };
            for side in [&mut x.left, &mut x.right] {
                match side {
                    Support::Exact(v) => **v = self.today((**v).clone()),
                    Support::Range(r) => {
                        r.boundary = self.c.frame.current.clone();
                        r.vintage = r.boundary.clone();
                    }
                }
            }
        }
        evidence
    }

    fn attempt(&self, r: &Record, manual: bool) -> Finding {
        let rung = if self.wide { "0" } else { "1" };
        let given = if manual {
            self.manuscript().attempts
        } else {
            self.published()
        };
        assert_eq!(r.attempts, given);
        let evidence = if self.wide {
            let pair = grid(48, 1_029_808_948_941_465, 1_029_808_948_941_466);
            fence::comparisons(&given[0].support, &pair, &[Pass, Pass, Fail])
        } else {
            replay::attempt("", ["0", "0"]).evidence
        };
        if self.wide {
            let Image::ZeroAnchor(claims) = &r.image else { panic!() };
            assert_eq!(claims.len(), 2);
            for (i, row) in claims.iter().enumerate() {
                assert_eq!(row.actor, self.sources[i].actor);
                self.date_of_range(&row.range);
                ascending(&[&row.range.lower.0, self.gates[i], &row.range.upper.0]);
            }
        } else {
            assert_eq!(r.image, Image::Unique);
        }
        let detail = Detail::Selected(self.q(rung));
        let mut f = replay::closed(Part::Attempts, "record.attempts.support", Some(detail), self.dated(evidence));
        f.place.row = Some(0);
        f
    }

    fn read_record(&self, r: &Record, manual: bool) {
        use replay::closed;
        assert_eq!(&r.causes.0, self.c);
        let answer = check::run(self.c, r, AMPLE).result;
        let mut want = self.settings();
        let finish = |list: &[Finding]| {
            assert_eq!(answer.reached, list.last().unwrap().part);
            assert_eq!(answer.findings, list);
        };
        if self.id == "Short" {
            finish(&want);
            assert_eq!(answer.conclusion, Conclusion::Invalid);
            return;
        }
        want.push(self.attempt(r, manual));
        let mut persons = vec![];
        for i in 0..self.sources.len() {
            let f = &answer.findings[want.len()];
            let Some(Detail::Equilibrium(p)) = &f.detail else {
                panic!("{f:?}")
            };
            self.person(i, p, manual);
            let evidence = if let Image::ZeroAnchor(claims) = &r.image {
                let found = whole::own(std::slice::from_ref(f));
                self.date_of_range(&found);
                ascending(&[&found.lower.0, self.gates[i], &found.upper.0]);
                self.dated(whole::comparisons(&p.actor, &claims[i].range, &found))
            } else {
                vec![]
            };
            want.push(self.personal(Part::Equilibrium, i, Detail::Equilibrium(p.clone()), evidence));
            persons.push(p.clone());
        }
        let limit = comparison(None, self.book.total.new_count.clone(), Le, self.n(self.gates[6]), true);
        let policy = comparison(None, self.q(self.wall()), Le, self.q("1/2"), true);
        want.push(closed(Part::Capacity, "present.capacity", None, vec![limit]));
        want.push(closed(Part::Policy, "present.policy", None, vec![policy]));
        want.push(closed(Part::Certificate, "Epoch.certificate", None, vec![self.certificate()]));
        for (i, p) in persons.iter().enumerate() {
            let letters = lines(self.id)[i].1;
            if letters.is_empty() {
                continue;
            }
            let ok = self.id != "Zero" || i == 0;
            let evidence = self.check_at(Some(p.actor.clone()), &p.reduced, self.wall(), ok);
            let stamps = letters
                .chars()
                .map(|a| Stamp {
                    act: act(&a.to_string()),
                    author: p.actor.clone(),
                    reduced: p.reduced.clone(),
                })
                .collect();
            let f = self.personal(Part::Safety, i, Detail::Safety(stamps), vec![evidence]);
            if !ok {
                want.push(Self::failure(f, false));
                finish(&want);
                assert_eq!(answer.conclusion, Conclusion::Invalid);
                return;
            }
            want.push(f);
        }
        let [Comparison::Tested(d)] = answer.findings[want.len()].evidence.as_slice() else {
            panic!()
        };
        if manual && self.wide {
            let range = match self.id {
                "Sale" => "47/25 19/10",
                "Other" => "19/10 48/25",
                _ => "2",
            };
            assert_eq!(d.left, self.band(range));
        } else {
            self.contains(&d.left, self.gates[2], matches!(self.id, "Sale" | "Other"));
        }
        let door = self.check_at(None, &d.left, self.gates[7], true);
        want.push(closed(Part::Door, "Epoch.door", None, vec![door]));
        want.push(closed(Part::Delivery, "Epoch.schedule", None, self.delivery()));
        finish(&want);
        let Conclusion::Valid {
            ledger: book,
            standing: people,
            schedule: next,
        } = answer.conclusion
        else {
            panic!()
        };
        assert_eq!((*book, people, *next), (self.book.clone(), persons, self.schedule()));
    }

    fn both(&self) {
        let handwritten = self.manuscript();
        let result = evaluate::run(self.c, AMPLE).result;
        match result {
            Evaluation::Delivered {
                assessment: a,
                schedule: s,
                record: r,
            } => {
                assert!(!matches!(self.id, "Zero" | "Short"));
                self.shown(&a);
                assert_eq!(*s, self.schedule());
                let AfterSolvency::Judged(g) = &a.admission else {
                    unreachable!()
                };
                assert_eq!(r.attempts, self.published());
                assert_eq!(r.image, g.solution.image);
                self.read_record(&r, false);
            }
            Evaluation::Rejected { assessment: a } => {
                assert!(matches!(self.id, "Zero" | "Short"));
                self.shown(&a);
            }
            other => panic!("{other:?}"),
        }
        self.read_record(&handwritten, true);
    }
}

/// Claim: Only completed events move both cells, without billing yesterday again (´verif:pntrade:pair´).
/// Evidence: Ask both calls on the ledger rows and give Check also the independent ranges. Strength zero ends every wide
/// row, so `SaleTrial` gives Check a Trial, in which the silent seller has a row and does not count at the door.
/// ´claim:pntrade:sale-epochs´
/// ´test:unit:sale-epochs´
#[test]
#[rustfmt::skip]
fn sale_epochs() {
    let mut runs=Runs::default();
    for id in ["Wait","Sale","NoEvent","Other","Negative","Later","Pair","Again","Both","Zero","Short","Self","Start","Join"]{
        runs.row(id,||{
            let c=epoch(id);Sheet::new(id,&c).both();
            if id=="Both"{let mut j=c;j.entering.new_settlements[0].item=key(4,"J");Sheet::new(id,&j).both();}
        });
    }
    runs.row("SaleTrial", sale_trial);
    runs.finish();
}

// The seller keeps 363/185 − 6/37 for two acts. Accept and Ratify give both people the hull [9/10,1].
fn sale_trial() {
    let mut c = epoch("Sale");
    c.entering.gross[0].amount.number = fraction("363/185");
    c.entering.prior_amounts[1].gross.number = fraction("363/185");
    let today = &c.frame.current;
    let band = |low, high| RangeSupport {
        boundary: today.clone(),
        vintage: today.clone(),
        quantity: Quantity::Ratio,
        lower: fraction(low),
        upper: fraction(high),
    };
    let mut r = record(&c);
    r.attempts = vec![Attempt {
        rung: ratio("1", today),
        support: Support::Range(Box::new(band("0", "1"))),
    }];
    r.image = Image::Trial(
        [("B", "1"), ("S", "9/10")]
            .map(|(who, at)| TrialRow {
                actor: actor(who),
                point: ratio(at, today),
                range: band("9/10", "1"),
            })
            .into(),
    );
    let answer = check::run(&c, &r, AMPLE).result;
    let Conclusion::Valid { standing, schedule, .. } = &answer.conclusion else {
        panic!("{answer:?}")
    };
    let hull = Support::Range(Box::new(band("9/10", "1")));
    let people = standing.iter().map(|p| (&p.actor, &p.reduced)).collect::<Vec<_>>();
    assert_eq!(people, [(&actor("B"), &hull), (&actor("S"), &hull)]);
    let door = Comparison::Tested(Tested {
        subject: None,
        left: Support::Range(Box::new(band("9/5", "2"))),
        relation: Ge,
        right: exact(ratio("1", today)),
        verdict: Pass,
    });
    let gate = answer.findings.iter().find(|f| f.part == Part::Door).unwrap();
    assert_eq!(gate.evidence, [door]);
    assert_eq!(schedule.branch, key(7, "hold"));
    assert_eq!(schedule.price.number, fraction("3/37"));
}
