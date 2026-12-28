//! Producer controls for refusal priority and exact-operation fault places.

use super::super::values::{Act, Anchor, Completed, Completion, Incidence, PriceForm};
use super::*;
use crate::epoch::fixtures::empty_causes;

pub(super) fn limits() -> Limits {
    Limits {
        read: 1_000_000,
        storage: 1_000_000,
        work: 1_000_000,
    }
}

fn fault(causes: &Causes) -> Fault {
    fault_with_limits(causes, limits())
}

fn fault_with_limits(causes: &Causes, budget: Limits) -> Fault {
    match run(causes, budget).result {
        Evaluation::Stopped(fault, _) => fault,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Claim: Value faults and missing rule rows precede a missing family in their own steps.
/// Evidence: Repairing each earlier defect exposes the missing Registration row.
/// ´claim:pnfirst:evaluate-family-order´
/// ´test:unit:evaluate-family-order´
#[test]
fn evaluate_family_order() {
    let mut causes = empty_causes();
    causes.standing.families.retain(|family| family.bytes != b"Registration");
    causes.present.wall.number.0 = "2/2".into();
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!((stopped.predicate, stopped.place.field), ("spelling", "Present.w"));

    causes.present.wall.number.0 = "1".repeat(2471);
    let stopped = fault(&causes);
    assert_eq!(stopped.kind, FaultKind::Unsupported);
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Present.w"));

    causes.present.wall.number.0 = "3/37".into();
    causes.controller.rules.retain(|rule| rule.name.bytes != b"deadband");
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("missing", "Controller.rules[deadband]")
    );

    causes.controller.rules = empty_causes().controller.rules;
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("missing", "Profile.clips[Registration]")
    );
}

/// Claim: The supplied order of maps does not change an admitted empty epoch.
/// Evidence: Distinct domain rows and all six map lists are reversed independently of the fixture.
/// ´claim:pnfirst:evaluate-map-order´
/// ´test:unit:evaluate-map-order´
#[test]
fn evaluate_map_order() {
    let mut causes = empty_causes();
    let mut second_weight = causes.standing.weights[0].clone();
    second_weight.name.bytes = b"Y".to_vec();
    causes.standing.weights.push(second_weight);
    causes.standing.masses[1].domain.bytes = b"Y".to_vec();
    causes.standing.families.reverse();
    causes.standing.coordinates.reverse();
    causes.standing.masses.reverse();
    causes.standing.weights.reverse();
    causes.controller.rules.reverse();
    causes.standing.thresholds.reverse();
    assert!(matches!(run(&causes, limits()).result, Evaluation::Delivered(..)));
}

/// Claim: A held-wall size stop names the wall and a next-price stop names its numeraire.
/// Evidence: The wall's exact difference and the next price's exact product exceed a component bound.
/// ´claim:pnfirst:evaluate-size-places´
/// ´test:unit:evaluate-size-places´
#[test]
fn evaluate_size_places() {
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let wall = format!("{}09/1{}1", &"081".repeat(410)[1..], "0".repeat(1231));
    let mut causes = empty_causes();
    causes.present.wall.number.0 = wall.clone();
    let PriceForm::Supplied(price) = &mut causes.present.price else {
        panic!("the fixture has a price")
    };
    price.number.0 = wall;
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::Unsupported);
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Present.w"));
    assert_eq!(stopped.phase, Phase::Production);

    let mut causes = empty_causes();
    causes.controller.next_numeraire.number.0 = format!("1/1{}1", "0".repeat(1232));
    let stopped = fault_with_limits(&causes, budget);
    assert!(matches!(stopped.kind, FaultKind::Unsupported));
    assert_eq!((stopped.predicate, stopped.place.field), ("size", "Controller.next-u"));
    assert_eq!(stopped.phase, Phase::Production);
}

/// Claim: A proved representation defect precedes a present-price product that cannot fit.
/// Evidence: Each representation's nonzero limit refuses before the oversized product.
/// ´claim:pnfirst:evaluate-representation-priority´
/// ´test:unit:evaluate-representation-priority´
#[test]
fn evaluate_representation_priority() {
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let mut causes = empty_causes();
    causes.present.numeraire.number.0 = format!("1/1{}1", "0".repeat(1232));
    causes.present.representation.limit.number.0 = "1".into();
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::InvalidRequest);
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("zero limit", "Present.representation.limit")
    );

    causes.present.representation.limit.number.0 = "0".into();
    causes.controller.next_representation.limit.number.0 = "1".into();
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::InvalidRequest);
    assert_eq!(
        (stopped.predicate, stopped.place.field),
        ("zero limit", "Controller.next-representation.limit")
    );
}

fn writers() -> Causes {
    use crate::epoch::fixtures::{key, value};
    let mut c = empty_causes();
    let now = &c.frame.current;
    for (writer, id, target, number) in [("B", "a", "PB", "40/37"), ("A", "b", "PA", "80/37")] {
        let author = key(Key::ACTOR, writer);
        let profile = key(Key::PROFILE, target);
        let identity = key(Key::ACT, id);
        c.frame.anchors.push(Anchor {
            actor: author.clone(),
            profile: profile.clone(),
            registration: identity.clone(),
        });
        c.entering.completed.push(Completed {
            actor: author.clone(),
            amount: value(Quantity::Amount(c.frame.unit.clone()), number, now, now),
        });
        c.entering.current.push(Act {
            identity,
            source: author.clone(),
            author,
            family: key(Key::DECLARATION, "Registration"),
            target: profile.clone(),
            incidence: vec![Incidence {
                role: key(Key::ROLE, "Binary"),
                endpoint: profile,
                position: 0,
            }],
            mandatory: vec![],
            contextual: vec![],
            act_references: vec![],
            profile_references: vec![],
            completion: Completion::Complete(now.clone()),
        });
    }
    c.frame.anchors.reverse();
    c
}

/// Claim: Ledger rows and stamps follow their own keys through a profile update.
/// Evidence: The first act belongs to B. Only A writes again, with and without funds.
/// ´claim:pnfirst:evaluate-registration-joins´
/// ´test:unit:evaluate-registration-joins´
#[test]
fn evaluate_registration_joins() {
    use crate::epoch::fixtures::{fraction, key};
    let mut c = writers();
    let Evaluation::Delivered(answer, _, _) = run(&c, limits()).result else {
        panic!("two funded authors")
    };
    let AfterSolvency::Judged(admission) = answer.after else {
        panic!("both are solvent")
    };
    assert_eq!(answer.ledger.authors[0].columns.balance.number.0, "77/37");
    assert_eq!(answer.ledger.authors[1].columns.balance.number.0, "1");
    assert_eq!(admission.stamp_sum.number.0, "114/37");
    assert_eq!(admission.mean.unwrap().number.0, "57/37");
    assert_eq!(admission.headroom.number.0, "77/37");
    assert_eq!(answer.benchmarks[0].door.number.0, "43/74");
    let mut update = c.entering.current[1].clone();
    update.act_references.push(update.identity.clone());
    update.identity = key(Key::ACT, "c");
    c.entering.current.push(update);
    let Evaluation::Delivered(answer, _, _) = run(&c, limits()).result else {
        panic!("funded update")
    };
    let AfterSolvency::Judged(admission) = answer.after else {
        panic!("both are solvent")
    };
    assert_eq!(admission.solution.sources[0].home.number.0, "3");
    assert_eq!(admission.stamp_sum.number.0, "3");
    assert_eq!(admission.solution.cells.len(), 3);
    let ids = admission
        .solution
        .cells
        .iter()
        .map(|cell| cell.act.bytes.as_slice())
        .collect::<Vec<_>>();
    assert_eq!(ids, [b"a", b"b", b"c"]);

    c.entering.completed[1].amount.number = fraction("2/37");
    let Evaluation::Rejected(answer) = run(&c, limits()).result else {
        panic!("the update overdraws A")
    };
    assert_eq!(answer.after, AfterSolvency::Inapplicable);
    assert_eq!(answer.ledger.total.added.number.0, "3");
    assert_eq!(answer.benchmarks.len(), 2);
    assert_eq!(answer.slack.number.0, "1");
}

/// Claim: A rate reaches its recipient alone and moves either end, and a silent writer retains its own point.
/// Evidence: The middle hull alone widens. Turned edges lower the least end of A and leave C (´alg:pnfirst:width´).
/// ´claim:pnfirst:evaluate-hop´
/// ´test:unit:evaluate-hop´
#[test]
fn evaluate_hop() -> Result<(), Fault> {
    use super::super::values::Source;
    use crate::epoch::fixtures::{fraction, key, value};
    let mut a = Account::new(Operation::Evaluate, limits());
    a.open()?;
    let now = empty_causes().frame.current;
    let ratio = |n| value(Quantity::Ratio, n, &now, &now);
    let mut sources = [("A", "2"), ("B", "1"), ("C", "1")].map(|(actor, rate)| Source {
        actor: key(Key::ACTOR, actor),
        rate: ratio(rate),
        emission: ratio("1"),
        home: ratio("1"),
    });
    let loc = place(Epoch, "Epoch.width");
    let links = |a: &mut Account| -> Result<_, Fault> {
        Ok([
            accounts::Edge {
                from: 0,
                to: 1,
                weight: literal(a, loc, "1")?,
            },
            accounts::Edge {
                from: 1,
                to: 2,
                weight: literal(a, loc, "1")?,
            },
        ])
    };
    let mut edges = links(&mut a)?;
    let ends = |h: &[super::super::values::Hull]| {
        h.iter()
            .map(|r| (r.least.number.clone(), r.greatest.number.clone()))
            .collect::<Vec<_>>()
    };
    let hulls = standing::hop(&mut a, &sources, &edges)?;
    assert_eq!(
        ends(&hulls),
        [("2", "2"), ("1", "2"), ("1", "1")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    let causes = writers();
    let mut account = Account::new(Operation::Evaluate, limits());
    let subject = prepare(&mut account, &causes)?;
    let frozen = accounts::Frozen {
        edges: Vec::from(links(&mut a)?),
        cells: vec![],
        sources: sources.to_vec(),
    };
    let stop = standing::solve(&mut account, &subject, frozen).unwrap_err();
    assert_eq!(stop.kind, FaultKind::Unsupported);
    assert_eq!((stop.place, stop.predicate, stop.witness), (loc, "width", None));
    edges[0].weight = literal(&mut a, loc, "0")?;
    let unchanged = standing::hop(&mut a, &sources, &edges)?;
    assert_eq!(unchanged[1].greatest.number, fraction("1"));
    edges[0].weight = literal(&mut a, loc, "1")?;
    sources[0].rate = ratio("0");
    sources[0].emission = ratio("0");
    assert_eq!(
        ends(&standing::hop(&mut a, &sources, &edges)?),
        [("0", "0"), ("1", "1"), ("1", "1")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    // Now B lowers A, the last edge raises B, and C hears nobody.
    for (source, rate) in sources.iter_mut().zip(["2", "1", "3"]) {
        source.rate = ratio(rate);
        source.emission = ratio("1");
    }
    for edge in &mut edges {
        std::mem::swap(&mut edge.from, &mut edge.to);
    }
    assert_eq!(
        ends(&standing::hop(&mut a, &sources, &edges)?),
        [("1", "2"), ("1", "3"), ("3", "3")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    Ok(())
}

/// Claim: Every binding component splits a group. Terms add at home and along each directed pair of persons.
/// Evidence: Equal Opinions fold in identity order, seven single changes split them, and half plus zero adds half
/// to the base at home and to nothing from A to B. An equal author or recipient alone joins no edges.
/// ´claim:pnfirst:evaluate-cells´
/// ´test:unit:evaluate-cells´
#[test]
fn evaluate_cells() -> Result<(), Fault> {
    use super::super::values::{AuthorColumns, Cell, Source};
    use crate::epoch::fixtures::{fraction, key};
    let c = writers();
    let mut a = Account::new(Operation::Evaluate, limits());
    let subject = prepare(&mut a, &c)?;
    let mut first = c.entering.current[0].clone();
    first.family = key(Key::DECLARATION, "Opinion");
    let mut second = first.clone();
    second.identity = key(Key::ACT, "z");
    let equal = [second.clone(), first.clone()];
    let heads = accounts::groups(&mut a, &equal)?;
    assert_eq!(heads, [&first]);
    for part in 0..7 {
        let mut other = second.clone();
        let leg = &mut other.incidence[0];
        match part {
            0 => other.author.bytes.push(1),
            1 => other.family.bytes.push(1),
            2 => other.source.bytes.push(1),
            3 => other.target.bytes.push(1),
            4 => leg.role.bytes.push(1),
            5 => leg.endpoint.bytes.push(1),
            _ => leg.position = 1,
        }
        assert_eq!(accounts::groups(&mut a, &[first.clone(), other])?.len(), 2, "part {part}");
    }
    let books = accounts::account(&mut a, &subject)?;
    let mut sources = books.frozen.unwrap().sources;
    let mut authors = books.ledger.authors;
    let third = key(Key::ACTOR, "C");
    authors.push(AuthorColumns {
        actor: third.clone(),
        columns: authors[1].columns.clone(),
    });
    sources.push(Source {
        actor: third,
        ..sources[1].clone()
    });
    let terms = [
        ("u", 0, 0, "1/2"),
        ("v", 0, 0, "0"),
        ("w", 0, 1, "1/2"),
        ("x", 0, 1, "0"),
        ("y", 0, 2, "1"),
        ("z", 1, 2, "1"),
    ]
    .map(|(id, from, to, n): (_, usize, usize, _)| {
        let mut term = sources[0].home.clone();
        term.number = fraction(n);
        Cell {
            act: key(Key::ACT, id),
            author: sources[from].actor.clone(),
            recipient: sources[to].actor.clone(),
            term,
        }
    });
    sources[0].home.number = fraction("1");
    let edges = accounts::accumulate(&mut a, &authors, &mut sources, &terms)?;
    assert_eq!(sources[0].home.number, fraction("3/2"));
    let pairs = edges.iter().map(|e| (e.from, e.to, e.weight.text())).collect::<Vec<_>>();
    assert_eq!(pairs, [(0, 1, "1/2"), (0, 2, "1"), (1, 2, "1")]);
    Ok(())
}

/// Claim: The point supplies both standings, the gates read the standing, and the chosen bound decides admission.
/// Evidence: A replacement point differs from the rate and reaches the stamps, their sum and safety. Only the upper
/// endpoint moves across one, between two attempts that are not selected (´alg:pnfirst:gates´).
/// ´claim:pnfirst:evaluate-point-fence´
/// ´test:unit:evaluate-point-fence´
#[test]
fn evaluate_point_fence() -> Result<(), Fault> {
    use crate::epoch::fixtures::fraction;
    let c = writers();
    let mut a = Account::new(Operation::Evaluate, limits());
    let s = prepare(&mut a, &c)?;
    let books = accounts::account(&mut a, &s)?;
    let mut solution = standing::solve(&mut a, &s, books.frozen.unwrap())?;
    let first = &mut solution.hulls[0];
    first.least.number = fraction("4");
    first.greatest.number = fraction("4");
    let answer = standing::image(&mut a, &s, &solution.hulls)?;
    for v in [&answer[0].reduced, &answer[0].full] {
        let Support::Exact(point) = v else {
            panic!("expected a point")
        };
        assert_eq!(point.number, fraction("4"));
    }
    solution.standing = answer;
    let mut decoy = solution.attempts[0].clone();
    decoy.rung.number = fraction("0");
    solution.attempts.insert(0, decoy.clone());
    solution.attempts.push(decoy);
    let count = integer(&mut a, place(Input, CURRENT), 2)?;
    for (end, expected, verdict) in [("1", true, Verdict::Pass), ("2", false, Verdict::Fail)] {
        let Support::Range(range) = &mut solution.attempts[1].mc else {
            panic!("range")
        };
        range.upper = fraction(end);
        let (answer, pass) = gates(&mut a, &s, solution, &c.present.wall, &count, &books.ledger)?;
        // A wrote the second act. Its point four and the one of B make five.
        assert_eq!(answer.stamp_sum.number, fraction("5"));
        let point = &answer.solution.standing[0].reduced;
        assert_eq!(&answer.stamps[1].reduced, point);
        let Comparison::Tested(safety) = &answer.safety[0].comparison else {
            panic!("missing safety")
        };
        assert_eq!(&safety.left, point);
        let Comparison::Tested(test) = answer.certificate else {
            panic!("missing test")
        };
        let Support::Exact(left) = test.left else {
            panic!("missing operand")
        };
        assert_eq!((left.number, test.verdict, pass), (fraction(end), verdict, expected));
        solution = answer.solution;
    }
    Ok(())
}

/// Claim: Width and image report distinct component overflows (´tab:pnfirst:stops´).
/// Evidence: A retains zero. B has balance 1/D where 37D first overflows, then after an update only 2D overflows.
/// ´claim:pnfirst:evaluate-transport-size´
/// ´test:unit:evaluate-transport-size´
#[test]
fn evaluate_transport_size() {
    use crate::epoch::fixtures::{fraction, key};
    let mut c = writers();
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let zeros = "0".repeat(1231);
    let check = |c: &mut Causes, u, price, amount: String, op, column| {
        c.present.numeraire.number = fraction(u);
        let PriceForm::Supplied(p) = &mut c.present.price else {
            panic!("price")
        };
        p.number = fraction(price);
        c.entering.completed[0].amount.number = fraction(&amount);
        c.entering.completed[1].amount.number = fraction(if c.entering.current.len() == 2 { price } else { "3/37" });
        let stopped = fault_with_limits(c, budget);
        assert_eq!(stopped.kind, FaultKind::Unsupported);
        assert_eq!((stopped.place, stopped.predicate), (at(place(Input, FUNDS), 0), "size"));
        assert_eq!(
            stopped.witness.unwrap().shown,
            Shown::Calculation {
                operation: op,
                column: Some(column),
                term: None
            }
        );
    };
    check(&mut c, "37", "3", format!("3{zeros}4/1{zeros}1"), "divide", "rate");
    for (i, id) in [(0, "c"), (1, "d")] {
        let mut update = c.entering.current[i].clone();
        update.act_references.push(update.identity.clone());
        update.identity = key(Key::ACT, id);
        c.entering.current.push(update);
    }
    check(
        &mut c,
        "1/2",
        "3/74",
        format!("6{}4/74{}37", "0".repeat(1230), "0".repeat(1229)),
        "multiply",
        "full",
    );
}
