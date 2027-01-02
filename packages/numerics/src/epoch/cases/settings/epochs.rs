//! Whole epochs, each compared in every field (´alg:pnset:price´). The tables are those of the sheet.
use super::*;
use crate::epoch::reason::Reason;
use acts::{cell, roots};
use assessment::{aggregate, point};
use declared::{declare, wall};
use fence::{charged, support, too_large};
use history::AMPLE;
use history_books::{Line, cash, ledger_entry, listed, reaches};
use inputs::{act, actor, gross, s, t};
use prefix::claim;
use replay::{closed, place};
use whole::{ends, less, line, op};

/// The epoch Tenth, with Plain but for the margin and the strengths.
fn tenth() -> Causes {
    let (mut c, plain) = (row(), base());
    (c.controller, c.standing_rules) = (plain.controller, plain.standing_rules);
    c.standing_rules.margin = q("5/2");
    c.standing_rules.rungs = prefix::rungs("1 2/3 1/3 0");
    opinion(&mut c, "A", "PB", ["1", "1"]);
    c.entering.gross[1] = gross("B", "363/370");
    c.present.capacity = count("4");
    c.present.policy = q("1/2");
    c
}

fn start(id: &str) -> Causes {
    let mut c = match id {
        "Nobody" => empty(),
        "Weighted" | "Defaults" | "Open" => row(),
        _ => tenth(),
    };
    let thousandths = wall("0", "1/1000", "1/1000");
    match id {
        "Defaults" => {
            c.controller.deadband = q("1/20");
            c.present.capacity = count("10000");
            for u in [&mut c.present.numeraire, &mut c.controller.next_numeraire] {
                u.number = fraction("1/10");
            }
            supplied(&mut c).number = fraction("3/370");
            c.entering.gross = vec![gross("A", "8/37"), gross("B", "77/370")];
            declare(&mut c.controller.next_representation, &thousandths);
        }
        "Open" => weights(&mut c.standing_rules, &[("X", "0"), ("Y", "0")]),
        "Nobody" => {
            long::product(&mut c.standing_rules);
            c.standing_rules.margin = q(&base::power(4095));
        }
        "Turned" => {
            split(&mut c);
            caps(&mut c, "1/80", "1/4", "0");
            weights(&mut c.standing_rules, &[("X", "2"), ("Y", "6"), ("Z", "3/2")]);
            c.standing_rules.self_base = q("3/4");
            declare(&mut c.controller.next_representation, &thousandths);
            opinion(&mut c, "B", "PA", ["1", "1/16"]);
            c.entering.gross = vec![gross("A", "363/370"), gross("B", "80/37")];
        }
        "Large" => c.standing_rules.margin = q("1000000"),
        "TooLarge" => c.standing_rules.margin = q(&base::power(4095)),
        _ => {}
    }
    c
}

fn hand(id: &str, c: &Causes) -> Record {
    let attempts = |list: &[&str]| list.iter().copied().map(claim).collect::<Vec<_>>();
    let anchors = |ends| Image::ZeroAnchor(vec![rows::zero_row("A", "1"), rows::zero_row("B", ends)]);
    let (attempts, image) = match id {
        "Weighted" | "Defaults" => (attempts(&["1 7 8"]), anchors("142953/100000 1429531/1000000")),
        "Margin" => {
            let trial = vec![rows::row("A", "1", "1"), rows::row("B", "19/20", "94891/100000 23723/25000")];
            (attempts(&["1 5/4 3/2", "2/3 0 1"]), Image::Trial(trial))
        }
        "Turned" => {
            let trial = vec![rows::row("A", "19/20", "95027/100000 23757/25000"), rows::row("B", "1", "1")];
            (attempts(&["1 5/4 3/2", "2/3 0 1"]), Image::Trial(trial))
        }
        "Large" => (
            attempts(&["1 2 1000000", "2/3 2 1000000", "1/3 2 1000000"]),
            anchors("9/10 1"),
        ),
        "TooLarge" => (attempts(&["1 0 1"]), anchors("9/10 1")),
        _ => (attempts(&["1 0 0"]), Image::Unique),
    };
    Record {
        attempts,
        image,
        ..record(c)
    }
}

/// The eleven columns in 1/370 U and the three benchmarks. The total stands last.
#[rustfmt::skip]
fn lines(id: &str) -> &'static [Line] {
    match id {
        "Nobody" => &[("", "", [0; 11], &[])],
        "Weighted" | "Open" => &[
            ("A", "ac", [0, 0, 0, 0, 800, 2, 60, 800, 60, 740, 2], &[60, 120, 800]),
            ("B", "b", [0, 0, 0, 0, 770, 1, 30, 770, 30, 740, 1], &[30, 60, 400]),
            ("", "", [0, 0, 0, 0, 1570, 3, 90, 1570, 90, 1480, 3], &[]),
        ],
        "Defaults" => &[
            ("A", "ac", [0, 0, 0, 0, 80, 2, 6, 80, 6, 74, 2], &[6, 12, 80]),
            ("B", "b", [0, 0, 0, 0, 77, 1, 3, 77, 3, 74, 1], &[3, 6, 40]),
            ("", "", [0, 0, 0, 0, 157, 3, 9, 157, 9, 148, 3], &[]),
        ],
        "Turned" => &[
            ("A", "a", [0, 0, 0, 0, 363, 1, 30, 363, 30, 333, 1], &[30, 60, 215]),
            ("B", "bc", [0, 0, 0, 0, 800, 2, 60, 800, 60, 740, 2], &[60, 120, 430]),
            ("", "", [0, 0, 0, 0, 1163, 3, 90, 1163, 90, 1073, 3], &[]),
        ],
        _ => &[
            ("A", "ac", [0, 0, 0, 0, 800, 2, 60, 800, 60, 740, 2], &[60, 120, 430]),
            ("B", "b", [0, 0, 0, 0, 363, 1, 30, 363, 30, 333, 1], &[30, 60, 215]),
            ("", "", [0, 0, 0, 0, 1163, 3, 90, 1163, 90, 1073, 3], &[]),
        ],
    }
}

/// W, the selected strength and what the free range of Evaluate has to meet. Then for A and B the rate, the hull and what
/// Check recovers from the record by hand.
#[rustfmt::skip]
fn persons(id: &str) -> ([&'static str; 3], &'static [[&'static str; 3]]) {
    match id {
        "Weighted" | "Defaults" => (["1", "0", "213/149"], &[["1"; 3], ["2", "1:2", "142953/100000:1429531/1000000"]]),
        "Open" => (["0", "1", ""], &[["1"; 3], ["2"; 3]]),
        "Margin" => (["1/10", "2/3", "94891/100000:948911/1000000"],
            &[["1"; 3], ["9/10", "9/10:1", "56891/60000:142447/150000"]]),
        "Turned" => (["1/10", "2/3", "95027/100000:950271/1000000"],
            &[["9/10", "9/10:1", "11401/12000:14257/15000"], ["1"; 3]]),
        "Large" => (["1/10", "0", "1529/1610"], &[["1"; 3], ["9/10", "9/10:1", "9/10:1"]]),
        _ => (["0", "1", ""], &[]),
    }
}

/// The pair of Evaluate and R of Check at each strength. For Large the sheet gives none, because there one step of nrz is
/// multiplied by 375000.
fn fences(id: &str) -> &'static [[&'static str; 2]] {
    match id {
        "Weighted" | "Defaults" => &[["32 31427275053+1", "48 2059617897882931+1"]],
        "Margin" | "Turned" => &[
            ["32 6285455010+1", "48 411923579576586+1"],
            ["32 4190303340+1", "48 274615719717724+1"],
        ],
        "Large" => &[],
        _ => &[["0 0+0", "0 0+0"]],
    }
}

fn cells(id: &str) -> Vec<Cell> {
    let mut cells = roots();
    let to_b = |xy| Cell {
        author: actor("A"),
        ..cell("c", "Opinion", xy, "B")
    };
    match id {
        "Nobody" => cells.clear(),
        "Turned" => cells.push(cell("c", "Opinion", "1 1/16", "A")),
        "Margin" | "Large" => cells.push(to_b("1 1")),
        _ => cells.push(to_b("1/4 1/4")),
    }
    cells
}

/// What Evaluate may choose itself: the two ends of a standing whose hull is no point, and the pairs of Large.
fn chosen(id: &str, c: &Causes, found: &Solution) -> (Vec<String>, Vec<Attempt>) {
    let ([_, _, meets], people) = persons(id);
    let [from, to] = ends(meets);
    let rates = people.iter().zip(&found.standing).map(|([_, hull, _], person)| {
        if !hull.contains(':') {
            return (*hull).to_owned();
        }
        let Support::Range(range) = &person.reduced else {
            panic!("{person:?}")
        };
        let (low, high) = (&range.lower.0, &range.upper.0);
        assert!(!less(high, from) && !less(to, low), "{range:?}");
        assert!(!less("1/1048576", &op(high, '-', low)), "{range:?}");
        format!("{low}:{high}")
    });
    let pairs: Vec<_> = if id == "Large" {
        let pairs = found.attempts.iter().map(|attempt| attempt.support.clone());
        pairs.inspect(|pair| assert!(less("1", &verdict::bounds(pair).0.0))).collect()
    } else {
        fences(id).iter().map(|pair| support(prefix::cell(pair[0]))).collect()
    };
    assert!(id != "Large" || pairs.len() == 3, "{pairs:?}");
    let strengths = c.standing_rules.rungs.iter().cloned().zip(pairs);
    (
        rates.collect(),
        strengths.map(|(rung, support)| Attempt { rung, support }).collect(),
    )
}

/// What follows from these standings. One is a number, or two ends with a colon between them.
fn judged(id: &str, c: &Causes, rates: &[String], attempts: Vec<Attempt>, image: Image) -> Admission {
    let ([width, rung, _], people) = persons(id);
    let present = &c.present;
    let [unit, safe, policy] = [&present.numeraire, &present.wall, &present.policy].map(|value| value.number.0.as_str());
    let rows = || lines(id).iter().zip(rates);
    let named = || people.iter().zip(["A", "B"].map(actor));
    let standing = rows().map(|(row, rate)| Standing {
        actor: actor(row.0),
        reduced: aggregate(rate),
        full: assessment::full(&name("U"), &line(rate, unit, "0")),
    });
    let sources = named().map(|([rate, ..], actor)| Source {
        actor,
        rate: q(rate),
        emission: q("1"),
    });
    let hulls = named().map(|([_, hull, _], actor)| {
        let [lower, upper] = ends(hull).map(q);
        Hull { actor, lower, upper }
    });
    let mut stamps: Vec<Stamp> = vec![];
    let mut sum = "0".to_owned();
    let mut thresholds = vec![];
    for (&(who, letters, row, _), rate) in rows() {
        stamps.extend(letters.chars().map(|letter| Stamp {
            act: act(&letter.to_string()),
            author: actor(who),
            reduced: aggregate(rate),
        }));
        sum = line(rate, &row[5].to_string(), &sum);
        let [wall, door] = [safe, policy].map(|bound| reaches(Some(who), &aggregate(rate), bound, true));
        let actor = actor(who);
        thresholds.push(Thresholds { actor, wall, door });
    }
    stamps.sort_by_key(|stamp| stamp.act.clone());
    let acts = stamps.len().to_string();
    let nothing = || Comparison::Empty(Reason::NO_ACTS);
    let mean = (!people.is_empty()).then(|| aggregate(&line(&sum, &format!("1/{acts}"), "0")));
    let selected = attempts.iter().find(|attempt| attempt.rung == q(rung));
    let proved = selected.map_or("0", |attempt| verdict::bounds(&attempt.support).1.0.as_str());
    let certificate = test(None, q(proved), Le, q("1"), true);
    let safety = thresholds.iter().map(|person| Personal {
        actor: person.actor.clone(),
        comparison: person.wall.clone(),
    });
    Admission {
        certificate: if people.is_empty() { nothing() } else { certificate },
        door: mean.as_ref().map_or_else(nothing, |mean| reaches(None, mean, policy, true)),
        mean,
        headroom: aggregate(&line(policy, &op("0", '-', &acts), &sum)),
        stamp_sum: aggregate(&sum),
        stamps,
        safety: safety.collect(),
        thresholds,
        solution: Solution {
            cells: cells(id),
            sources: sources.collect(),
            hulls: hulls.collect(),
            standing: standing.collect(),
            width: point(width),
            rung: q(rung),
            attempts,
            image,
        },
    }
}

/// The whole answer of Evaluate around it.
fn answer(id: &str, c: &Causes, judged: Admission) -> Assessment {
    let (_, people) = lines(id).split_last().unwrap();
    let covers = |bound: &Value| {
        let tested = people.iter().map(|&(who, _, row, _)| Personal {
            actor: actor(who),
            comparison: test(Some(actor(who)), cash(row[9]), Ge, bound.clone(), true),
        });
        tested.collect::<Vec<_>>()
    };
    let benchmarks = people.iter().map(|&(who, _, _, levels)| Benchmarks {
        actor: actor(who),
        payment: cash(levels[0]),
        wall: cash(levels[1]),
        door: cash(levels[2]),
    });
    let ledger = listed(c, lines(id));
    let written = ledger.total.new_count.clone();
    let price = supplied(&mut c.clone()).clone();
    let present = &c.present;
    Assessment {
        ledger,
        solvency: covers(&cash(0)),
        balances: covers(&price),
        benchmarks: benchmarks.collect(),
        slack: count(&op(&present.capacity.number.0, '-', &written.number.0)),
        capacity: test(None, written, Le, present.capacity.clone(), true),
        policy: test(None, present.wall.clone(), Le, present.policy.clone(), true),
        admission: AfterSolvency::Judged(Box::new(judged)),
    }
}

fn plan(id: &str, c: &Causes) -> Schedule {
    let (branch, ideal, wall) = match id {
        "Weighted" => ("cap", "15/148", "15/148"),
        "Defaults" => ("cap", "15/148", "101/1000"),
        "Open" | "Nobody" => ("hold", "3/37", "3/37"),
        "Turned" => ("cap", "277/2960", "93/1000"),
        _ => ("cap", "33/370", "33/370"),
    };
    let numeraire = c.controller.next_numeraire.clone();
    let dated = |n: &str, day: &Key| base::value(Quantity::Ratio, n, &s(), day);
    let moved = |n: &str| dated(n, &if branch == "hold" { t() } else { s() });
    Schedule {
        boundary: s(),
        wall: moved(wall),
        price: Value {
            number: fraction(&op(&numeraire.number.0, '*', wall)),
            ..numeraire.clone()
        },
        numeraire,
        floor: moved("3/37"),
        policy: dated(&c.present.policy.number.0, &t()),
        branch: name(branch),
        ideal: Ideal::Rational(moved(ideal)),
    }
}

fn delivery(id: &str, c: &Causes, plan: &Schedule) -> Vec<Comparison> {
    use Verdict::{Fail, Pass};
    let below = |x: &str, y: &str, pass| test(None, q(x), Le, q(y), pass);
    let price = |[low, step, band, high, target]: [&str; 5]| {
        vec![
            replay::gain(low, Le, target, Fail),
            below(step, band, false),
            replay::gain(high, Ge, target, Pass),
        ]
    };
    let mut list = match id {
        "Weighted" => price(["3/37", "3/148", "0", "15/148", "16/75"]),
        "Defaults" => price(["63/740", "3/148", "3/740", "15/148", "16/75"]),
        "Open" | "Nobody" => vec![below("3/37", "3/37", true); 2],
        "Turned" => price(["3/37", "1/80", "0", "277/2960", "16/15"]),
        "Large" => price(["63/740", "3/370", "3/740", "33/370", "1/375000"]),
        _ => price(["63/740", "3/370", "3/740", "33/370", "16/15"]),
    };
    list.push(verdict::error(&c.controller.next_representation));
    list.push(test(None, plan.wall.clone(), Le, plan.policy.clone(), true));
    list
}

/// R of Check at this strength. For Large it has to lie in the supplied range.
fn inner(id: &str, i: usize, found: &[Finding]) -> Pair {
    if id != "Large" {
        return prefix::cell(fences(id)[i][1]);
    }
    let tried = found.iter().filter(|f| f.part == Part::Attempts).nth(i).unwrap();
    let Some(Comparison::Tested(Tested {
        right: Support::Range(own),
        ..
    })) = tried.evidence.first()
    else {
        panic!("{tried:?}")
    };
    assert!(!less(&own.lower.0, "2") && !less("1000000", &own.upper.0), "{own:?}");
    Pair {
        lower: own.lower.clone(),
        upper: own.upper.clone(),
    }
}

/// Every finding of a valid answer in the usual order (´tab:pnfirst:findings´). Only the ranges that Check finds itself come
/// from its findings, and the claims have to contain them.
fn findings(id: &str, c: &Causes, r: &Record, answer: &Assessment, found: &[Finding]) -> Vec<Finding> {
    let AfterSolvency::Judged(gates) = &answer.admission else {
        unreachable!()
    };
    let (sol, authors) = (&gates.solution, &answer.ledger.authors);
    let nobody = |part, field| closed(part, field, None, vec![Comparison::Empty(Reason::NO_AUTHORS)]);
    let own = |part, i: usize, detail, evidence| Finding {
        subject: Some(authors[i].actor.clone()),
        place: place("entering.gross", Some(u32::from(i > 0))),
        ..closed(part, "", Some(detail), evidence)
    };
    let mut want = replay::opening();
    want[1].evidence = verdict::declaration_evidence(c);
    for (i, author) in authors.iter().enumerate() {
        let detail = ledger_entry(&answer.ledger, author.clone());
        want.push(own(Part::Ledger, i, detail, vec![answer.solvency[i].comparison.clone()]));
    }
    if authors.is_empty() {
        want.push(nobody(Part::Ledger, "Epoch.ledger"));
        want.push(nobody(Part::Allocation, "Epoch.width"));
    } else {
        let totals = Detail::Totals(Box::new(answer.ledger.total.clone()));
        want.push(closed(Part::Ledger, "Epoch.ledger", Some(totals), vec![]));
        for (i, (source, hull)) in sol.sources.iter().zip(&sol.hulls).enumerate() {
            let cells = sol.cells.iter().filter(|cell| cell.author == source.actor);
            let detail = Detail::Allocation {
                cells: cells.cloned().collect(),
                source: Box::new(source.clone()),
                hull: Box::new(hull.clone()),
            };
            // Nothing is prior, so the debit is the price of all acts.
            let Columns { balance, debit, .. } = authors[i].columns.clone();
            let emits = test(Some(source.actor.clone()), balance, Ge, debit, true);
            want.push(own(Part::Allocation, i, detail, vec![emits]));
        }
        let width = Detail::Width(sol.width.clone());
        want.push(closed(Part::Allocation, "Epoch.width", Some(width), vec![]));
    }
    for (i, attempt) in r.attempts.iter().enumerate() {
        let last = i + 1 == r.attempts.len();
        let passes = last && sol.rung != q("0");
        let end = if passes { Verdict::Pass } else { Verdict::Fail };
        let verdicts = [Verdict::Pass, Verdict::Pass, end];
        let mut tried = prefix::proof(i, &attempt.support, &inner(id, i, found), &verdicts);
        tried.detail = last.then(|| Detail::Selected(sol.rung.clone()));
        want.push(tried);
    }
    let claims: Vec<_> = match &r.image {
        Image::Unique => vec![],
        Image::Trial(rows) => rows.iter().map(|row| &row.range).collect(),
        Image::ZeroAnchor(rows) => rows.iter().map(|row| &row.range).collect(),
    };
    let mut proofs = found.iter().filter(|f| f.part == Part::Equilibrium);
    for (i, person) in sol.standing.iter().enumerate() {
        let proof = proofs.next().unwrap();
        let evidence = claims.get(i).map_or_else(Vec::new, |claim| {
            whole::comparisons(&person.actor, claim, &whole::own(std::slice::from_ref(proof)))
        });
        want.push(own(Part::Equilibrium, i, Detail::Equilibrium(person.clone()), evidence));
    }
    if authors.is_empty() {
        want.push(nobody(Part::Equilibrium, "record.image"));
    }
    for (part, field, comparison) in [
        (Part::Capacity, "present.capacity", &answer.capacity),
        (Part::Policy, "present.policy", &answer.policy),
        (Part::Certificate, "Epoch.certificate", &gates.certificate),
    ] {
        want.push(closed(part, field, None, vec![comparison.clone()]));
    }
    for (i, safe) in gates.safety.iter().enumerate() {
        let stamps = gates.stamps.iter().filter(|stamp| stamp.author == safe.actor);
        let detail = Detail::Safety(stamps.cloned().collect());
        want.push(own(Part::Safety, i, detail, vec![safe.comparison.clone()]));
    }
    let mut door = gates.door.clone();
    if authors.is_empty() {
        want.push(Finding {
            state: FindingState::Inapplicable,
            reason: Some(Reason::NO_ACTS),
            ..closed(Part::Safety, "Epoch.safety", None, vec![])
        });
    } else {
        let bound = op(&c.present.policy.number.0, '*', &answer.ledger.total.new_count.number.0);
        door = reaches(None, &gates.stamp_sum, &bound, true);
    }
    want.push(closed(Part::Door, "Epoch.door", None, vec![door]));
    let compared = delivery(id, c, &plan(id, c));
    want.push(closed(Part::Delivery, "Epoch.schedule", None, compared));
    want
}

fn normal(id: &str) {
    let c = start(id);
    let made = evaluate::run(&c, AMPLE).result;
    let Evaluation::Delivered {
        assessment,
        schedule,
        record: own,
    } = &made
    else {
        panic!("{made:?}")
    };
    let AfterSolvency::Judged(found) = &assessment.admission else {
        panic!("{assessment:?}")
    };
    // At zero width nothing is free. Otherwise Check proves the image that Evaluate has found.
    let image = if persons(id).0[0] == "0" {
        Image::Unique
    } else {
        found.solution.image.clone()
    };
    let (free, attempts) = chosen(id, &c, &found.solution);
    let published = Record {
        attempts: attempts.clone(),
        image: image.clone(),
        ..record(&c)
    };
    let want = answer(id, &c, judged(id, &c, &free, attempts, image));
    assert_eq!(**assessment, want);
    assert_eq!(**schedule, plan(id, &c));
    assert_eq!(**own, published);

    let by_hand = persons(id).1.iter().map(|person| person[2].to_owned()).collect();
    for (r, rates) in [(published, free), (hand(id, &c), by_hand)] {
        let want = answer(id, &c, judged(id, &c, &rates, r.attempts.clone(), r.image.clone()));
        let result = check::run(&c, &r, AMPLE).result;
        assert_eq!(result.findings, findings(id, &c, &r, &want, &result.findings));
        let AfterSolvency::Judged(gates) = want.admission else {
            unreachable!()
        };
        let valid = Conclusion::Valid {
            ledger: Box::new(want.ledger),
            standing: gates.solution.standing,
            schedule: Box::new(plan(id, &c)),
        };
        assert_eq!((result.reached, result.conclusion), (Part::Delivery, valid));
    }
}

/// The product with the margin does not fit. Everything up to W is established then, and the gain has no scratch yet.
fn too_long() {
    let c = start("TooLarge");
    let at = place("Epoch.fence", None);
    let made = evaluate::run(&c, AMPLE);
    assert_eq!(
        made.result,
        Evaluation::Stopped {
            fault: too_large(&made.receipt, at),
            findings: vec![],
        }
    );
    let reply = check::run(&c, &hand("TooLarge", &c), AMPLE);
    let fault = too_large(&reply.receipt, at);
    assert_eq!(reply.result.conclusion, Conclusion::NotEstablished { fault });
    let (last, before) = reply.result.findings.split_last().unwrap();
    assert!(before.iter().all(|f| f.state == FindingState::Established), "{before:?}");
    assert_eq!((before.len(), before[7].place), (8, place("Epoch.width", None)));
    let open = Finding {
        place: at,
        state: FindingState::Unresolved,
        reason: Some(Reason::SIZE),
        ..closed(Part::Attempts, "", None, vec![])
    };
    assert_eq!(last, &open);
    for receipt in [&made.receipt, &reply.receipt] {
        assert!(charged(receipt).storage < fence::SCRATCH, "{receipt:?}");
    }
}

/// Claim: Both calls go by the declaration in every part of an epoch (´alg:pnset:price´), (´alg:pnset:margin´).
/// Evidence: Defaults has the published caps, deadband, margin, own numeraire and capacity beside weighted acts. Turned gives
/// A the free standing and B the act with two coordinates. In Nobody a factor and the fence would both be too long.
/// ´claim:pnset:declared-epochs´
/// ´test:unit:declared-epochs´
#[test]
fn declared_epochs() {
    let mut runs = Runs::default();
    for id in ["Weighted", "Defaults", "Open", "Nobody", "Margin", "Turned", "Large"] {
        runs.row(id, || normal(id));
    }
    runs.row("TooLarge", too_long);
    runs.finish();
}
