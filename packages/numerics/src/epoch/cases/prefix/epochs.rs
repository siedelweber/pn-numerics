//! Whole epochs at the selected strength, delivered and by hand (´verif:pnwidth:strengths´), (´verif:pnwidth:prefix´).
use super::super::{
    assessment::{aggregate, count},
    inputs::{actor, gross},
    rows::row,
    verdict,
    whole::{less, op},
};
use super::*;
use crate::epoch::arithmetic::questions::ascending;

/// Name, the walk of the attempts, the gross of B, the target of the price and the standing of B to thirty decimals.
type Epoch = [&'static str; 5];
#[rustfmt::skip]
const EPOCHS: &[Epoch] = &[
    ["HeadHolds", "FirstWins", "363/370", HOLDS, "948516734759224928639927055095"],
    ["MiddleCaps", "MiddleWins", "163/185", "16/15", "897755808166660640106317251377"],
    ["LastCaps", "LastWins", "209/296", "128/225", "809701402020402445908075953357"],
    ["ZeroAfterThree", "NoneWins", "43/74", "32/75", "748447204968944099378881987577"],
    ["NarrowCrossing", "NarrowMiddle", "2848548467536035592/3251450121457853825", "3515081212386869/3377699720527872",
        "896036160027496303943012945249"],
    ["HalfWeight", "MiddleWins", "163/185", "16/15", "876782556047730752424737037386"],
    ["NoQuickStart", "MiddleWins", "326/185", "16/15", "864646508766037203817950678839"],
];

/// Name, epoch, the walk of the attempts and the image of B, then what the own range of Check contains and the recovered one.
/// The point of B is 1 − W/2.
type Hand = [&'static str; 6];
#[rustfmt::skip]
const HANDS: &[Hand] = &[
    ["HeadHolds", "HeadHolds", "FirstWins", "94851/100000 23713/25000", "948518123420195557685450143114", "37851/40000:190151/200000"],
    ["MiddleCaps", "MiddleCaps", "MiddleWins", "3591/4000 5611/6250", "897758824429140485836284895487", "711/800:22669/25000"],
    ["LastCaps", "LastCaps", "LastWins", "8097/10000 80971/100000", "809705464573894404634765540974", "8013/10000:81811/100000"],
    ["ZeroAfterThree", "ZeroAfterThree", "NoneWins", "37/50 3/4", "241/322", "37/50:3/4"],
    ["FineClaim", "MiddleCaps", "MiddleWins", "179551764885828097/200000000000000000 448879412214570243/500000000000000000",
        "897758824429140485836284895487", "35551764885828097/40000000000000000:453361763356289273/500000000000000000"],
    ["LooseMiddle", "MiddleCaps", "LooseMiddle", "89857/100000 44929/50000", "898572298049303320922665197426", "44857/50000:90001/100000"],
    ["NarrowCrossing", "NarrowCrossing", "NarrowMiddle", "69862631800189741/87877030309671725 1", "the hull",
        "69862631800189741/87877030309671725:1"],
    ["HalfWeight", "HalfWeight", "MiddleWins", "43841/50000 87683/100000", "876820155368913282885322860346", "4/5:19391/20000"],
];

/// The one target above the gain at the floor.
const HOLDS: &str = "32/15";
/// 1/2²⁰, the widest range that goes out.
const WIDEST: &str = "1/1048576";

fn causes(id: &str, gross_b: &str) -> Causes {
    let mut c = epoch(GRID);
    c.present.capacity.number = fraction("4");
    c.entering.gross = vec![gross("A", "80/37"), gross("B", gross_b)];
    match id {
        "HalfWeight" => opinion_inputs::member(&mut c, "c").mandatory[1].value.number = fraction("1/4"),
        "NoQuickStart" => opinion_inputs::opinion(&mut c, "d", "B", "PA", "1", &format!("1/{}", base::power(1075))),
        // Here B has the gross of A, and the Opinion goes to A.
        "GuessAsProof" => {
            c.entering.gross = vec![gross("B", "80/37"), gross("A", gross_b)];
            c.entering.current.pop();
            opinion_inputs::opinion(&mut c, "c", "B", "PA", "1", "1");
        }
        _ => {}
    }
    c
}

fn bounds(x: &Support) -> [&str; 2] {
    match x {
        Support::Exact(x) => [&x.number.0; 2],
        Support::Range(x) => [&x.lower.0, &x.upper.0],
    }
}

/// A number between s/10³⁰ and (s+1)/10³⁰ lies between the ends.
fn holds([low, high]: [&str; 2], s: &str) {
    let [least, most] = [s, &shift(s, 1)].map(|n| op(n, '/', &format!("1{}", "0".repeat(30))));
    assert!(!less(high, &least) && !less(&most, low), "{low}..{high} without {s}");
}

fn schedule(target: &str) -> Schedule {
    let mut plan = assessment::schedule("FourDoor");
    plan.policy.number = fraction("1/2");
    if target != HOLDS {
        plan.branch = key(7, "cap");
        plan.wall = ratio("33/370", &s());
        plan.ideal = Ideal::Rational(plan.wall.clone());
        plan.floor = ratio(FLOOR, &s());
        plan.price.number = fraction("33/370");
    }
    plan
}

fn found(j: &Judgment, part: Part) -> Vec<Finding> {
    j.findings.iter().filter(|f| f.part == part).cloned().collect()
}

/// Check finds the record valid, and every claim and the price for the reasons that it has to show.
fn valid(c: &Causes, r: &Record, attempts: &[Finding], target: &str) -> Judgment {
    let reply = check::run(c, r, AMPLE);
    verdict::receipt(c, &reply.receipt, Check);
    let j = reply.result;
    let plan = schedule(target);
    let Conclusion::Valid {
        standing: rates,
        schedule: offered,
        ..
    } = &j.conclusion
    else {
        panic!("{j:?}")
    };
    assert_eq!(**offered, plan);
    assert!(j.findings.iter().all(|f| f.state == Established), "{j:?}");
    assert_eq!(found(&j, Part::Attempts), attempts);
    let claims: Vec<_> = match &r.image {
        Image::Trial(rows) => rows.iter().map(|row| (&row.actor, &row.range)).collect(),
        Image::ZeroAnchor(rows) => rows.iter().map(|row| (&row.actor, &row.range)).collect(),
        Image::Unique => vec![],
    };
    let proofs = found(&j, Part::Equilibrium);
    assert_eq!([claims.len(), proofs.len(), rates.len()], [2; 3]);
    for (((name, (who, claim)), proof), rate) in ["A", "B"].into_iter().zip(claims).zip(&proofs).zip(rates) {
        assert_eq!([who, &rate.actor], [&actor(name); 2]);
        assert_eq!(bounds(&rate.full), bounds(&rate.reduced));
        assert_eq!(proof.detail, Some(Detail::Equilibrium(rate.clone())));
        let own = whole::own(std::slice::from_ref(proof));
        ascending(&[&claim.lower.0, &own.lower.0, &own.upper.0, &claim.upper.0]);
        assert_eq!(proof.evidence, whole::comparisons(who, claim, &own));
    }
    let below = |left, right, pass| test(None, q(left), LessEqual, q(right), pass);
    let mut price = if target == HOLDS {
        vec![replay::gain("63/740", LessEqual, target, Pass), below("57/740", FLOOR, true)]
    } else {
        vec![
            replay::gain("63/740", LessEqual, target, Fail),
            below("3/370", "3/740", false),
            replay::gain("33/370", GreaterEqual, target, Pass),
        ]
    };
    price.push(verdict::error(&c.controller.next_representation));
    price.push(test(None, plan.wall, LessEqual, plan.policy, true));
    assert_eq!(j.findings.last().unwrap().evidence, price);
    j
}

fn find(id: &str) -> &'static Epoch {
    EPOCHS.iter().find(|row| row[0] == id).unwrap()
}

fn by_hand(&[name, id, path, image, real, recovered]: &Hand) {
    let &[_, _, gross_b, target, _] = find(id);
    let (c, known) = (causes(id, gross_b), walk(path));
    let mut r = record(&c);
    r.attempts = known.3.iter().map(|line| claim(line.0)).collect();
    r.image = if name == "ZeroAfterThree" {
        Image::ZeroAnchor(vec![rows::zero_row("A", "1"), rows::zero_row("B", image)])
    } else {
        let point = op("1", '-', &op(known.1, '/', "2"));
        Image::Trial(vec![row("A", "1", "1"), row("B", &point, image)])
    };
    let j = valid(&c, &r, &established(known, known.3.len()), target);
    let Conclusion::Valid { standing: rates, .. } = &j.conclusion else {
        unreachable!()
    };
    assert_eq!([&rates[0].reduced, &rates[1].reduced], [&point("1"), &aggregate(recovered)]);
    let own = whole::own(&j.findings);
    let ends = [own.lower.0.as_str(), own.upper.0.as_str()];
    match real {
        "the hull" => assert_eq!(ends, whole::ends(recovered)),
        "241/322" => wire::contains(ends, real, WIDEST),
        _ => holds(ends, real),
    }
}

fn delivered(&[id, path, gross_b, target, real]: &Epoch) {
    let c = causes(id, gross_b);
    let reply = evaluate::run(&c, AMPLE);
    verdict::receipt(&c, &reply.receipt, Evaluate);
    let Evaluation::Delivered {
        assessment: answer,
        schedule: plan,
        record: out,
    } = reply.result
    else {
        panic!("{:?}", reply.result)
    };
    let AfterSolvency::Judged(judged) = &answer.admission else {
        unreachable!()
    };
    let (sol, known, made) = (&judged.solution, walk(path), made(path));
    let attempts: Vec<_> = rungs(made.2)
        .into_iter()
        .zip(made.3)
        .map(|(rung, line)| Attempt {
            rung,
            support: support(cell(line.0)),
        })
        .collect();
    let (width, strength) = (known.1, known.4[0]);
    let last = cell(made.3.last().unwrap().0).upper.0;
    let certificate = if strength == "0" { strength } else { &last };
    assert_eq!((*plan, whole::marks(judged)), (schedule(target), "++ ++ +".to_owned()));
    assert_eq!(
        (&sol.attempts, &sol.rung, &sol.width),
        (&attempts, &q(strength), &point(width))
    );
    assert_eq!(judged.certificate, test(None, q(certificate), LessEqual, q("1"), true));
    for (source, rate) in sol.sources.iter().zip(["1", &op("1", '-', width)]) {
        assert_eq!((&source.rate, &source.emission), (&q(rate), &q("1")));
    }

    // A has two stamps and B one, or two of its own Opinion.
    let [a, b] = [0, 1].map(|i| bounds(&sol.standing[i].reduced));
    holds(b, real);
    for [low, high] in [a, b] {
        assert!(!less(WIDEST, &op(high, '-', low)), "{low}..{high}");
    }
    let opened = id == "NoQuickStart";
    assert_eq!((a[1], matches!(&sol.standing[0].reduced, Support::Range(_))), ("1", opened));
    let (acts, twice) = if opened { ("4", "2") } else { ("3", "1") };
    let sums = [0, 1].map(|i| op(&op(a[i], '*', "2"), '+', &op(b[i], '*', twice)));
    let over = |n: &str| aggregate(&sums.each_ref().map(|sum| op(sum, '/', n)).join(":"));
    assert_eq!((&judged.stamp_sum, &judged.mean), (&over("1"), &Some(over(acts))));
    assert_eq!(answer.capacity, test(None, count(acts), LessEqual, count("4"), true));
    let stamps: Vec<_> = judged.stamps.iter().map(|stamp| (&stamp.author, &stamp.reduced)).collect();
    let people = [("A", 0), ("B", 1)].map(|(name, i)| (actor(name), &sol.standing[i].reduced));
    let want = people.iter().cycle().take(acts.parse().unwrap());
    assert_eq!(stamps, want.map(|(who, rate)| (who, *rate)).collect::<Vec<_>>());

    // Check goes by the published ends, so its verdicts are those of Evaluate's walk.
    let mut findings = established(known, known.3.len());
    for (i, (finding, (ends, verdict))) in findings.iter_mut().zip(made.3).enumerate() {
        let own = cell(known.3[i].1);
        finding.evidence = proof(i, &support(cell(ends)), &own, &[Pass, Pass, verdict.clone()]).evidence;
    }
    let j = valid(&c, &out, &findings, target);
    let Conclusion::Valid {
        ledger: books,
        standing: rates,
        ..
    } = &j.conclusion
    else {
        unreachable!()
    };
    assert_eq!((&**books, rates), (&answer.ledger, &sol.standing));
    assert_eq!(matches!(out.image, Image::ZeroAnchor(_)), strength == "0");
    // The point is free, and Check has tested the image. Everything else is fixed (´alg:pnwidth:write´).
    let mut want = record(&c);
    want.attempts = attempts;
    want.image = sol.image.clone();
    assert_eq!(*out, want);
}

/// Claim: One strength runs through the image, its corrections, the recovery and the certificate, and the price keeps to
/// full strength (´alg:pnwidth:selected´).
/// Evidence: `LastCaps` has a fence below one, and `ZeroAfterThree` none that passes. Only `HalfWeight` has a weight that a
/// strength could change. Only `NoQuickStart` needs corrections, and there each of the two is reached by the other.
/// `NeverNarrow` stays too wide at every precision, so each call ends at the fence with its own last one.
/// ´test:unit:prefix-epochs´
#[test]
fn prefix_epochs() {
    let mut runs = Runs::default();
    for row in EPOCHS {
        runs.row(row[0], || delivered(row));
    }
    runs.row("NeverNarrow", never_narrow);
    runs.finish();
}

// Two charges for A and one for B leave rates 1 + 2¹⁶⁸/75 and 1, the width of NeverNarrow in prefix_stops.
fn never_narrow() {
    let wall = base::power(90);
    let mut c = epoch(GRID);
    c.present.capacity.number = fraction("4");
    c.present.numeraire.number = fraction("1");
    c.present.wall.number = fraction(&wall);
    supplied(&mut c).number = fraction(&wall);
    c.present.policy.number = fraction(&wall);
    let gross_b = op(&wall, '+', "1");
    let gross_a = op(&op("2", '*', &gross_b), '+', &format!("{}/75", base::power(169)));
    c.entering.gross = vec![gross("A", &gross_a), gross("B", &gross_b)];

    let made = evaluate::run(&c, AMPLE);
    assert_eq!(made.receipt.phase, crate::epoch::account::Phase::Production);
    verdict::receipt(&c, &made.receipt, Evaluate);
    assert_eq!(
        made.result,
        Evaluation::Stopped {
            fault: exhausted(&made.receipt, FENCE),
            findings: vec![],
        }
    );

    let mut r = record(&c);
    r.attempts = vec![claim("1 0 1")];
    let reply = check::run(&c, &r, AMPLE);
    verdict::receipt(&c, &reply.receipt, Check);
    let j = reply.result;
    let fault = exhausted(&reply.receipt, FENCE);
    let open = [4, 8, 12, 16].map(|high| {
        let evidence = comparisons(&r.attempts[0].support, &grid(0, 0, high), &[Pass, Indecisive]);
        finding(FENCE, Unresolved, Some(fault.reason), evidence)
    });
    assert!(open.contains(j.findings.last().unwrap()), "{j:?}");
    assert_eq!(
        (j.reached, j.conclusion),
        (Part::Attempts, Conclusion::NotEstablished { fault })
    );
}

/// Claim: Check proves and recovers at the strength and the end that the record publishes (´alg:pnwidth:selected´),
/// (´conv:pnwidth:trial-join´).
/// Evidence: `LooseMiddle` and `MiddleCaps` have the same causes and other strengths, and their standings differ.
/// `FineClaim` needs the finer digits.
/// ´test:unit:prefix-hands´
#[test]
fn prefix_hands() {
    let mut runs = Runs::default();
    for row in HANDS {
        runs.row(row[0], || by_hand(row));
    }
    runs.finish();
}

/// Claim: A claim that only touches the image is no proof, and the finer look refutes it (´req:pninside:hint´).
/// Evidence: The claim v is the number of binary64 above the image. The own range contains it at 48 and lies below it at 80.
/// ´test:unit:guess-as-proof´
#[test]
fn guess_as_proof() {
    let c = causes("GuessAsProof", "163/185");
    let known = walk("MiddleWins");
    let v = "1010786576791913/1125899906842624";
    let first = row("A", "9/10", v);
    let mut r = record(&c);
    r.attempts = claims(known, "P,Q");
    r.image = Image::Trial(vec![first.clone(), row("B", "1", "1")]);
    let j = check::run(&c, &r, AMPLE).result;
    let own = whole::own(&j.findings);
    let [low, high] = [own.lower.0.as_str(), own.upper.0.as_str()];
    holds([low, high], "897758824429140485836284895487");
    let [from, to] = ["89775882442914048", "89775882442914049"].map(|n| op(n, '/', "100000000000000000"));
    ascending(&[&from, low, high, &to]);
    assert!(less(high, v));
    let mut last = rows::finding(Part::Equilibrium, ("record.image", Some(0), "A", "support", ""));
    last.state = Contradicted;
    last.evidence = whole::within(&first, &own);
    assert_eq!(j.findings.last(), Some(&last));
    assert_eq!(found(&j, Part::Attempts), established(known, 2));
    assert_eq!((j.reached, j.conclusion), (Part::Equilibrium, Conclusion::Invalid));
}

/// Claim: At zero width Evaluate ends with one exact attempt, and Check follows a record that goes on behind a wider one
/// (´verif:pnwidth:prefix´).
/// Evidence: `NoWidth` selects one on the delivered record and two thirds on the hand record.
/// ´test:unit:prefix-no-width´
#[test]
fn prefix_no_width() {
    no_width(GRID);
}

pub(super) fn no_width(list: &str) {
    let c = epoch(list);
    let at_one = |rates: &[Standing]| {
        let people: Vec<_> = rates.iter().map(|rate| (&rate.actor, &rate.reduced)).collect();
        assert_eq!(people, [(&actor("A"), &point("1")), (&actor("B"), &point("1"))]);
    };
    let mut published = record(&c);
    published.attempts = vec![claim("1 0 0")];
    let reply = evaluate::run(&c, AMPLE);
    verdict::receipt(&c, &reply.receipt, Evaluate);
    let Evaluation::Delivered {
        assessment: answer,
        schedule: plan,
        record: out,
    } = reply.result
    else {
        panic!("{:?}", reply.result)
    };
    assert_eq!((&*out, *plan), (&published, schedule(HOLDS)));
    let AfterSolvency::Judged(judged) = &answer.admission else {
        unreachable!()
    };
    let sol = &judged.solution;
    assert_eq!((&sol.attempts, &sol.image), (&published.attempts, &Image::Unique));
    assert_eq!((&sol.rung, &sol.width), (&q("1"), &point("0")));
    let certificate = test(None, q("0"), LessEqual, q("1"), true);
    assert_eq!(judged.certificate, certificate);
    at_one(&sol.standing);

    let known = walk("NoWidth");
    let mut first = proof(0, &published.attempts[0].support, &cell("0 0+0"), &[Pass, Pass, Pass]);
    first.detail = Some(Detail::Selected(q("1")));
    let mut hand = record(&c);
    hand.attempts = claims(known, "P,Q");
    for (copy, want) in [(&published, vec![first]), (&hand, established(known, 2))] {
        let reply = check::run(&c, copy, AMPLE);
        verdict::receipt(&c, &reply.receipt, Check);
        let j = reply.result;
        let Conclusion::Valid {
            standing: rates,
            schedule: plan,
            ..
        } = &j.conclusion
        else {
            panic!("{j:?}")
        };
        assert_eq!(**plan, schedule(HOLDS));
        at_one(rates);
        assert_eq!(found(&j, Part::Attempts), want);
        assert_eq!(found(&j, Part::Certificate)[0].evidence, std::slice::from_ref(&certificate));
    }
}
