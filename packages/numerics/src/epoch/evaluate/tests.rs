//! Producer controls for refusal priority and exact-operation fault places.

use super::super::values::{Act, ActField, Anchor, Completion, Gross, Incidence, Named, Origin, PriceForm, Shown, Tested};
use super::*;
use crate::epoch::fixtures::empty_causes;

fn aggregate(c: &Causes, number: &str) -> Support {
    Support::Exact(Box::new(crate::epoch::fixtures::ratio(number, &c.frame.current)))
}

// Less storage than the door reserves. An epoch without acts or without solvency that took a permit would stop here
// (´alg:pnwidth:start´).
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
        Evaluation::Stopped { fault, .. } => fault,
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
    causes
        .standing_rules
        .families
        .retain(|family| family.bytes != b"Registration");
    causes.present.wall.number.0 = "2/2".into();
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!((stopped.reason.code(), stopped.place.field), ("spelling", "present.wall"));

    causes.present.wall.number.0 = "1".repeat(2471);
    let stopped = fault(&causes);
    assert_eq!(stopped.kind, FaultKind::Unsupported);
    assert_eq!((stopped.reason.code(), stopped.place.field), ("size", "present.wall"));

    causes.present.wall.number.0 = "3/37".into();
    causes.controller.rules.retain(|rule| rule.name.bytes != b"deadband");
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.reason.code(), stopped.place.field),
        ("missing", "controller.rules[deadband]")
    );

    causes.controller.rules = empty_causes().controller.rules;
    let stopped = fault(&causes);
    assert!(matches!(stopped.kind, FaultKind::InvalidRequest));
    assert_eq!(
        (stopped.reason.code(), stopped.place.field),
        ("missing", "standing_rules.families[Registration]")
    );
}

/// Claim: The supplied order of maps does not change an admitted empty epoch.
/// Evidence: Distinct domain rows and all six map lists are reversed independently of the fixture.
/// ´claim:pnfirst:evaluate-map-order´
/// ´test:unit:evaluate-map-order´
#[test]
fn evaluate_map_order() {
    let mut causes = empty_causes();
    let mut second_weight = causes.standing_rules.weights[0].clone();
    second_weight.name.bytes = b"Y".to_vec();
    causes.standing_rules.weights.push(second_weight);
    causes.standing_rules.masses[1].domain.bytes = b"Y".to_vec();
    causes.standing_rules.families.reverse();
    causes.standing_rules.coordinates.reverse();
    causes.standing_rules.masses.reverse();
    causes.standing_rules.weights.reverse();
    causes.controller.rules.reverse();
    causes.standing_rules.thresholds.reverse();
    assert!(matches!(run(&causes, limits()).result, Evaluation::Delivered { .. }));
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
    assert_eq!((stopped.reason.code(), stopped.place.field), ("size", "present.wall"));
    assert_eq!(stopped.phase, Phase::Production);

    let mut causes = empty_causes();
    causes.controller.next_numeraire.number.0 = format!("1/1{}1", "0".repeat(1232));
    let stopped = fault_with_limits(&causes, budget);
    assert!(matches!(stopped.kind, FaultKind::Unsupported));
    assert_eq!(
        (stopped.reason.code(), stopped.place.field),
        ("size", "controller.next_numeraire")
    );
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
        (stopped.reason.code(), stopped.place.field),
        ("zero limit", "present.representation.limit")
    );

    causes.present.representation.limit.number.0 = "0".into();
    causes.controller.next_representation.limit.number.0 = "1".into();
    let stopped = fault_with_limits(&causes, budget);
    assert_eq!(stopped.kind, FaultKind::InvalidRequest);
    assert_eq!(
        (stopped.reason.code(), stopped.place.field),
        ("zero limit", "controller.next_representation.limit")
    );
}

pub(super) fn writers() -> Causes {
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
        c.entering.gross.push(Gross {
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
    let Evaluation::Delivered { assessment: answer, .. } = run(&c, wide()).result else {
        panic!("two funded authors")
    };
    let AfterSolvency::Judged(admission) = answer.admission else {
        panic!("both are solvent")
    };
    assert_eq!(answer.ledger.authors[0].columns.balance.number.0, "77/37");
    assert_eq!(answer.ledger.authors[1].columns.balance.number.0, "1");
    assert_eq!(admission.stamp_sum, aggregate(&c, "114/37"));
    assert_eq!(admission.mean, Some(aggregate(&c, "57/37")));
    assert_eq!(admission.headroom, aggregate(&c, "77/37"));
    assert_eq!(answer.benchmarks[0].door.number.0, "43/74");
    let mut update = c.entering.current[1].clone();
    update.act_references.push(update.identity.clone());
    update.identity = key(Key::ACT, "c");
    c.entering.current.push(update);
    let Evaluation::Delivered { assessment: answer, .. } = run(&c, wide()).result else {
        panic!("funded update")
    };
    let AfterSolvency::Judged(admission) = answer.admission else {
        panic!("both are solvent")
    };
    assert_eq!(admission.stamp_sum, aggregate(&c, "3"));
    assert_eq!(admission.solution.cells.len(), 3);
    let ids = admission
        .solution
        .cells
        .iter()
        .map(|cell| cell.acts[0].bytes.as_slice())
        .collect::<Vec<_>>();
    assert_eq!(ids, [b"a", b"b", b"c"]);

    c.entering.gross[1].amount.number = fraction("2/37");
    let Evaluation::Rejected { assessment: answer } = run(&c, limits()).result else {
        panic!("the update overdraws A")
    };
    assert_eq!(answer.admission, AfterSolvency::Insolvent);
    assert_eq!(answer.ledger.total.new_count.number.0, "3");
    assert_eq!(answer.benchmarks.len(), 2);
    assert_eq!(answer.slack.number.0, "1");
}

pub(super) fn wide() -> Limits {
    Limits {
        storage: 32_000_000,
        work: 2_000_000_000,
        ..limits()
    }
}

/// Claim: A rate reaches its recipient alone and moves either end, and a silent writer retains its own point.
/// Evidence: Only the middle hull grows on the chain. Closing the ring with C also sending to B tests both ends
/// of all three hulls (´alg:pnfirst:width´).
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
    });
    let links = || [(0, 1), (1, 2)].map(|(from, to)| accounts::Edge { from, to });
    let edges = links();
    let ends = |h: &[super::super::values::Hull]| {
        h.iter()
            .map(|r| (r.lower.number.clone(), r.upper.number.clone()))
            .collect::<Vec<_>>()
    };
    let hulls = standing::reach(&mut a, 1, &sources, &edges)?;
    assert_eq!(
        ends(&hulls),
        [("2", "2"), ("1", "2"), ("1", "1")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    assert_eq!(standing::width(&mut a, &hulls)?.unwrap().text(), "1");
    let unchanged = standing::reach(&mut a, 1, &sources, &edges[1..])?;
    assert_eq!(unchanged[1].upper.number, fraction("1"));
    sources[0].rate = ratio("0");
    sources[0].emission = ratio("0");
    assert_eq!(
        ends(&standing::reach(&mut a, 1, &sources, &edges)?),
        [("0", "0"), ("1", "1"), ("1", "1")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    for (source, rate) in sources.iter_mut().zip(["1", "2", "3"]) {
        source.rate = ratio(rate);
        source.emission = ratio("1");
    }
    let ring = [(0, 1), (1, 2), (2, 0), (2, 1)].map(|(from, to)| accounts::Edge { from, to });
    let mut ring_hulls = standing::reach(&mut a, 1, &sources, &ring)?;
    assert_eq!(
        ends(&ring_hulls),
        [("1", "3"), ("1", "3"), ("2", "3")].map(|(l, r)| (fraction(l), fraction(r)))
    );
    // The widest row is neither the first nor the last (´alg:pnwidth:join´).
    ring_hulls[0].upper = ratio("3/2");
    assert_eq!(standing::width(&mut a, &ring_hulls)?.unwrap().text(), "2");
    Ok(())
}

/// Claim: Every binding component splits a group. All cells from one person to another make one edge
/// (´alg:pnfirst:cells´).
/// Evidence: Seven changes split equal Opinions. A cell at home makes no edge. Two cells of one pair with others
/// between them make one, and equal authors or recipients alone do not merge pairs.
/// ´claim:pnfirst:evaluate-cells´
/// ´test:unit:evaluate-cells´
#[test]
fn evaluate_cells() -> Result<(), Fault> {
    use super::super::values::{AuthorColumns, Cell};
    use crate::epoch::fixtures::key;
    let c = writers();
    let mut a = Account::new(Operation::Evaluate, limits());
    let subject = prepare(&mut a, &c)?;
    let mut first = c.entering.current[0].clone();
    first.family = key(Key::DECLARATION, "Opinion");
    let mut second = first.clone();
    second.identity = key(Key::ACT, "z");
    let equal = [second.clone(), first.clone()];
    let runs = accounts::groups(&mut a, &[], &equal)?;
    assert_eq!(runs.len(), 1);
    assert_eq!(
        runs[0].iter().map(|m| (m.row, m.act)).collect::<Vec<_>>(),
        [(1, &first), (0, &second)]
    );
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
        assert_eq!(
            accounts::groups(&mut a, &[], &[first.clone(), other])?.len(),
            2,
            "part {part}"
        );
    }
    let books = accounts::account(&mut a, &subject)?;
    let mut authors = books.ledger.authors;
    authors.push(AuthorColumns {
        actor: key(Key::ACTOR, "C"),
        columns: authors[1].columns.clone(),
    });
    let routes = [("u", 1, 2), ("v", 0, 1), ("w", 0, 2), ("x", 0, 1), ("y", 0, 0)];
    let cells = routes.map(|(id, from, to): (_, usize, usize)| Cell {
        author: authors[from].actor.clone(),
        acts: vec![key(Key::ACT, id)],
        recipient: authors[to].actor.clone(),
        coordinates: vec![],
    });
    let factors = [Fraction("1".into()), Fraction("0".into())];
    let sparse = accounts::accumulate(&mut a, &authors, &cells, &[0, 1, 0, 1, 0], &factors)?;
    assert_eq!(sparse.iter().map(|e| (e.from, e.to)).collect::<Vec<_>>(), [(0, 2), (1, 2)]);
    let edges = accounts::accumulate(&mut a, &authors, &cells, &[0; 5], &factors)?;
    let pairs = edges.iter().map(|e| (e.from, e.to)).collect::<Vec<_>>();
    assert_eq!(pairs, [(0, 1), (0, 2), (1, 2)]);
    Ok(())
}

/// Claim: Verification compares every attempt, the selection and ordered rows with their evidence
/// (´alg:pnwidth:release´).
/// Evidence: Of two failed attempts the first changes one end or its strength while the last stays right, and no gate at
/// rung zero reads them. Without the last attempt every remaining row still agrees, so only the count can show the loss.
/// Zero has to stop beside a last verdict that passed, and one beside verdicts that failed. Exchanged actors keep the same
/// set of points. Each must fail verification at its own calculation (´tab:pnwidth:stops´).
/// ´claim:pnwidth:evaluate-binding´
/// ´test:unit:evaluate-binding´
#[test]
fn evaluate_binding() -> Result<(), Fault> {
    use crate::epoch::fixtures::fraction;
    let c = writers();
    let mut a = Account::new(Operation::Evaluate, wide());
    let s = prepare(&mut a, &c)?;
    let books = accounts::account(&mut a, &s)?;
    let mut solution = standing::solve(&mut a, &s, books.frozen.unwrap(), &books.ledger)?;
    let pair = super::super::values::Pair {
        lower: fraction("2"),
        upper: fraction("3"),
    };
    let mut rungs = c.standing_rules.rungs.clone();
    rungs.insert(1, crate::epoch::fixtures::ratio("1/2", &c.frame.current));
    solution.rung.number = fraction("0");
    let Support::Range(bounds) = &mut solution.attempts[0].support else {
        panic!("range")
    };
    bounds.lower = fraction("2");
    bounds.upper = fraction("3");
    let mut second = solution.attempts[0].clone();
    second.rung = rungs[1].clone();
    solution.attempts.push(second);
    let prefix = [(pair.clone(), Verdict::Fail), (pair, Verdict::Fail)];
    standing::verify_attempt(&mut a, &rungs, &solution, &prefix)?;
    let mut pass = prefix.clone();
    pass[1].1 = Verdict::Pass;
    let stop = standing::verify_attempt(&mut a, &rungs, &solution, &pass).unwrap_err();
    assert_eq!((stop.place.field, stop.reason.code()), ("Epoch.fence", "identity"));
    let mut mismatch = |candidate: &Solution, field| {
        let stop = standing::verify_attempt(&mut a, &rungs, candidate, &prefix).unwrap_err();
        assert_eq!(
            (stop.phase, stop.place.field, stop.reason.code()),
            (Phase::Verification, field, "identity")
        );
    };
    for (lower, upper) in [("1", "3"), ("2", "4")] {
        let mut changed = solution.clone();
        if let Support::Range(bounds) = &mut changed.attempts[0].support {
            bounds.lower = fraction(lower);
            bounds.upper = fraction(upper);
        }
        mismatch(&changed, "Epoch.fence");
    }
    let mut changed = solution.clone();
    changed.attempts[0].rung.number = fraction("1/2");
    mismatch(&changed, "Epoch.fence");
    let mut changed = solution.clone();
    changed.attempts.truncate(1);
    mismatch(&changed, "Epoch.fence");
    let mut changed = solution.clone();
    changed.rung.number = fraction("1");
    mismatch(&changed, "Epoch.fence");
    let mut sent = solution.standing.clone();
    if let Support::Exact(value) = &mut sent[0].full {
        value.number = fraction("9");
    }
    let fault = standing::compare_rows(&mut a, &sent, solution.standing.iter()).unwrap_err();
    assert_eq!((fault.place.field, fault.reason.code()), ("Epoch.anchor", "identity"));
    sent = solution.standing.clone();
    sent.swap(0, 1);
    let fault = standing::compare_rows(&mut a, &sent, solution.standing.iter()).unwrap_err();
    assert_eq!((fault.place.field, fault.reason.code()), ("Epoch.anchor", "identity"));
    Ok(())
}

/// Claim: The point supplies both standings, the gates read the standing, and the chosen bound decides admission.
/// Evidence: A replacement point differs from the rate and reaches the stamps, their sum and safety. Only the upper
/// endpoint moves across one, between two attempts that are not selected (´alg:pnfirst:gates´). Each small call
/// spends a full door reservation even after the first has paid its own (´alg:pnwidth:start´).
/// ´claim:pnfirst:evaluate-point-fence´
/// ´test:unit:evaluate-point-fence´
#[test]
fn evaluate_point_fence() -> Result<(), Fault> {
    use crate::epoch::fixtures::fraction;
    const SCRATCH: u64 = 1_048_576;
    let c = writers();
    let mut a = Account::new(Operation::Evaluate, wide());
    let s = prepare(&mut a, &c)?;
    let books = accounts::account(&mut a, &s)?;
    let mut solution = standing::solve(&mut a, &s, books.frozen.unwrap(), &books.ledger)?;
    let first = &mut solution.hulls[0];
    first.lower.number = fraction("4");
    first.upper.number = fraction("4");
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
    // The mean of the source rates falls below two. The mean of the substituted points clears it.
    let mut threshold = c.present.wall.clone();
    threshold.number = fraction("2");
    for (end, expected, verdict) in [("1", true, Verdict::Pass), ("2", false, Verdict::Fail)] {
        let Support::Range(range) = &mut solution.attempts[1].support else {
            panic!("range")
        };
        range.upper = fraction(end);
        let before = a.usage().storage;
        let (answer, pass) = gates(&mut a, &s, solution, &threshold, &count, &books.ledger)?;
        assert!((SCRATCH..2 * SCRATCH).contains(&(a.usage().storage - before)));
        // A wrote the second act. Its point four and the one of B make five.
        assert_eq!(answer.stamp_sum, aggregate(&c, "5"));
        let point = &answer.solution.standing[0].reduced;
        assert_eq!(&answer.stamps[1].reduced, point);
        let Comparison::Tested(safety) = &answer.safety[0].comparison else {
            panic!("missing safety")
        };
        assert_eq!(&safety.left, point);
        let Comparison::Tested(door) = &answer.thresholds[0].door else {
            panic!("missing personal door")
        };
        assert_eq!(&door.left, point);
        let Comparison::Tested(mean) = &answer.door else {
            panic!("missing overall door")
        };
        let Support::Exact(left) = &mean.left else {
            panic!("missing mean")
        };
        assert_eq!(left.number, fraction("5/2"));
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
        c.entering.gross[0].amount.number = fraction(&amount);
        c.entering.gross[1].amount.number = fraction(if c.entering.current.len() == 2 { price } else { "3/37" });
        let stopped = fault_with_limits(c, budget);
        assert_eq!(stopped.kind, FaultKind::Unsupported);
        assert_eq!((stopped.place, stopped.reason.code()), (at(place(Input, FUNDS), 0), "size"));
        assert_eq!(
            stopped.witness.unwrap().shown,
            Shown::Calculation {
                step: op,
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

// Polarity and reaction as a cell shows them.
fn pair(c: &Causes, x: &str, y: &str) -> Vec<Named> {
    use crate::epoch::fixtures::{key, ratio};
    [("polarity", x), ("reaction", y)]
        .map(|(name, n)| Named {
            name: key(Key::DECLARATION, name),
            value: ratio(n, &c.frame.current),
        })
        .to_vec()
}

// An Opinion of A. It lists its coordinates against the order of their names.
fn opinion(c: &Causes, id: &str, profile: &str, x: &str, y: &str) -> Act {
    use crate::epoch::fixtures::key;
    let mut act = c.entering.current[1].clone();
    act.identity = key(Key::ACT, id);
    act.family = key(Key::DECLARATION, "Opinion");
    act.target = key(Key::PROFILE, profile);
    act.incidence[0].endpoint = act.target.clone();
    act.mandatory = pair(c, x, y);
    act.mandatory.reverse();
    act
}

/// Claim: Fold a complete run in identity order and clip just the result (´alg:pnfirst:cells´).
/// Evidence: Supplied order separates the acts. Clipping partial sums loses one, and early routing sends the cell
/// to B. The second bundle sums to two and minus two and stands before the Registrations.
/// ´claim:pnfirst:evaluate-opinion-fold´
/// ´test:unit:evaluate-opinion-fold´
#[test]
fn evaluate_opinion_fold() {
    use crate::epoch::fixtures::{fraction, key};
    let mut c = writers();
    c.present.capacity.number = fraction("5");
    c.entering.gross[1].amount.number = fraction("160/37");
    for (id, x, y) in [("e", "-1", "-1"), ("c", "1", "1"), ("d", "1", "-1")] {
        let act = opinion(&c, id, "PB", x, y);
        c.entering.current.push(act);
    }
    c.entering.current.swap(0, 3);
    let Evaluation::Delivered { assessment: answer, .. } = run(&c, wide()).result else {
        panic!("one home row")
    };
    let AfterSolvency::Judged(result) = answer.admission else {
        panic!("funded")
    };
    let cell = &result.solution.cells[2];
    assert_eq!(cell.acts, ["c", "d", "e"].map(|id| key(Key::ACT, id)));
    assert_eq!(cell.recipient, key(Key::ACTOR, "A"));
    assert_eq!(cell.coordinates, pair(&c, "1", "-1"));
    assert_eq!(result.stamp_sum, aggregate(&c, "5"));
    assert_eq!(result.stamps.len(), 5);
    assert_eq!(answer.ledger.acts.len(), 5);
    assert_eq!(answer.benchmarks[0].payment.number, fraction("12/37"));
    let mut early = writers();
    early.entering.gross[1].amount.number = fraction("117/37");
    early.entering.current[0].identity = key(Key::ACT, "d");
    early.frame.anchors[1].registration = key(Key::ACT, "d");
    early.entering.current.push(opinion(&early, "c", "PB", "1", "-1"));
    early.entering.current.push(opinion(&early, "a", "PB", "1", "-1"));
    let Evaluation::Delivered { assessment: answer, .. } = run(&early, wide()).result else {
        panic!("negative reaction")
    };
    let AfterSolvency::Judged(home) = answer.admission else {
        panic!("solvent")
    };
    let ids = home.solution.cells.iter().map(|cell| &cell.acts).collect::<Vec<_>>();
    let id = |name| key(Key::ACT, name);
    assert_eq!(ids, [&vec![id("a"), id("c")], &vec![id("b")], &vec![id("d")]]);
    assert_eq!(home.solution.cells[0].coordinates, pair(&early, "1", "-1"));
}

/// Claim: The recipient survives silence, but only a positive emission changes another hull (´alg:pnfirst:recipient´).
/// Evidence: Neither act sends alone. The author is successively insolvent, silent and active. A failed gate does
/// not hide the hop, and a missing name precedes both. Only an answer from the hop is compared with it and charges
/// verification (´alg:pnwidth:verdict´). Own and absent Profiles and nonpositive ends stay at home.
/// ´claim:pnfirst:evaluate-opinion-recipient´
/// ´test:unit:evaluate-opinion-recipient´
#[test]
fn evaluate_opinion_recipient() {
    use crate::epoch::fixtures::{fraction, key};
    let bundle = |c: &mut Causes, profile: &str, pairs: [(&str, &str); 2]| {
        c.entering.current.truncate(2);
        for (id, (x, y)) in ["d", "c"].into_iter().zip(pairs) {
            let act = opinion(c, id, profile, x, y);
            c.entering.current.push(act);
        }
    };
    let mut c = writers();
    bundle(&mut c, "PB", [("0", "1"), ("1", "0")]);
    c.entering.gross[1].amount.number = fraction("8/37");
    let Evaluation::Rejected { assessment: answer } = run(&c, limits()).result else {
        panic!("three acts cost 9/37")
    };
    assert_eq!(answer.admission, AfterSolvency::Insolvent);
    c.entering.gross[1].amount.number = fraction("9/37");
    let Evaluation::Rejected { assessment: answer } = run(&c, wide()).result else {
        panic!("zero balance fails safety")
    };
    let AfterSolvency::Judged(silent) = answer.admission else {
        panic!("zero balance is solvent")
    };
    let cell = &silent.solution.cells[2];
    assert_eq!(cell.acts, ["c", "d"].map(|id| key(Key::ACT, id)));
    assert_eq!(cell.recipient, key(Key::ACTOR, "B"));
    assert_eq!(cell.coordinates, pair(&c, "1", "1"));
    assert_eq!(silent.solution.sources[0].emission.number, fraction("0"));
    assert_eq!(silent.solution.hulls[1].lower.number, fraction("1"));
    assert_eq!(silent.mean, Some(aggregate(&c, "1/4")));
    let mut active = c.clone();
    active.entering.gross[1].amount.number = fraction("120/37");
    let Evaluation::Delivered { assessment: answer, .. } = run(&active, wide()).result else {
        panic!("equal rates")
    };
    let AfterSolvency::Judged(one) = answer.admission else {
        panic!("funded")
    };
    assert_eq!(one.solution.cells[2].recipient, key(Key::ACTOR, "B"));
    assert_eq!(one.stamp_sum, aggregate(&active, "4"));
    active.entering.gross[1].amount.number = fraction("80/37");
    // Rates 1 and 2/3 give width 1/3. Gain at 33/370 exceeds 6/5 (´calc:pnwidth:prices´).
    let Evaluation::Delivered { schedule: next, .. } = run(&active, wide()).result else {
        panic!("opinion on B")
    };
    assert_eq!(next.branch.bytes, b"cap");
    assert_eq!(next.wall.number, fraction("33/370"));
    let verified = |c: &Causes| {
        let reply = run(c, wide());
        assert!(matches!(reply.result, Evaluation::Rejected { .. }));
        reply.receipt.phases[Phase::Verification as usize].work > 0
    };
    active.present.capacity.number = fraction("3");
    assert!(verified(&active));
    active.present.capacity.number = fraction("4");
    active.present.policy.number = fraction("0");
    assert!(verified(&active));
    assert!(!verified(&c));
    c.entering.current[2].mandatory.remove(0);
    assert_eq!(fault(&c).reason.code(), "missing");
    for (profile, x, y) in [
        ("PA", "1", "1"),
        ("absent", "1", "1"),
        ("PB", "1", "0"),
        ("PB", "0", "1"),
        ("PB", "-1", "-1/2"),
    ] {
        bundle(&mut c, profile, [("0", "0"), (x, y)]);
        let Evaluation::Rejected { assessment: answer } = run(&c, wide()).result else {
            panic!("home despite zero emission")
        };
        let AfterSolvency::Judged(home) = answer.admission else {
            panic!("balance zero is solvent")
        };
        let cell = &home.solution.cells[2];
        assert_eq!(cell.recipient, key(Key::ACTOR, "A"));
        assert_eq!(cell.coordinates, pair(&c, x, y));
    }
}

/// Claim: An anchor names a Registration, and each family has coordinates of its own (´tab:pnfirst:places´).
/// Evidence: The Opinion has the person and the Profile of the anchor, so its family alone contradicts it. A
/// Registration with polarity and an Opinion with a third name have one coordinate too many.
/// ´claim:pnfirst:evaluate-opinion-families´
/// ´test:unit:evaluate-opinion-families´
#[test]
fn evaluate_opinion_families() {
    use crate::epoch::fixtures::key;
    let mut c = writers();
    let act = opinion(&c, "c", "PA", "1", "1");
    c.entering.current.push(act);
    let mut anchored = c.clone();
    anchored.frame.anchors[0].registration = key(Key::ACT, "c");
    let stop = fault(&anchored);
    assert_eq!(stop.place, at(place(Input, "frame.anchors"), 0));
    assert_eq!(stop.reason.code(), "anchor");
    assert_eq!(stop.witness.unwrap().shown, Shown::One(Operand::Key(key(Key::ACT, "c"))));
    for (i, name) in [(1, "polarity"), (2, "weight")] {
        let mut surplus = c.clone();
        let mut row = pair(&c, "1", "1").remove(0);
        row.name = key(Key::DECLARATION, name);
        let act = &mut surplus.entering.current[i];
        act.mandatory.push(row);
        let within = ActField::Coordinate {
            family: act.family.clone(),
            name: key(Key::DECLARATION, name),
        };
        let stop = fault(&surplus);
        assert_eq!(
            (stop.place, stop.reason.code()),
            (at(place(Input, "entering.current.mandatory"), i), "extra")
        );
        assert_eq!(stop.witness.unwrap().within, Some(within));
    }
}

/// Claim: A bound applies before cancellation and a sum must fit at every prefix (´tab:pnfirst:stops´).
/// Evidence: Each bound fails once with its own operands. Reversed supply makes the addend that exhausts the
/// component the first supplied Opinion, and there polarity stops before the equal reaction. B repeats the sum in
/// earlier acts, but by their keys the cell of A comes first.
/// ´claim:pnfirst:evaluate-opinion-bounds´
/// ´test:unit:evaluate-opinion-bounds´
#[test]
fn evaluate_opinion_bounds() {
    use crate::epoch::fixtures::{fraction, key};
    let mut c = writers();
    for (other, x, ends) in [("-1/2", "3/2", ["3/2", "1"]), ("1/2", "-3/2", ["-1", "-3/2"])] {
        c.entering.current.truncate(2);
        for (id, x) in [("d", other), ("c", x)] {
            let act = opinion(&c, id, "PB", x, "0");
            c.entering.current.push(act);
        }
        let stop = fault(&c);
        assert_eq!((stop.place.row, stop.reason.code()), (Some(3), "range"));
        let Shown::Compared(tests) = stop.witness.unwrap().shown else {
            panic!("missing evidence")
        };
        let [Comparison::Tested(bound)] = tests.as_slice() else {
            panic!("only the failed bound")
        };
        assert_eq!(
            (bound.subject.as_ref(), &bound.relation, &bound.verdict),
            (None, &Relation::LessEqual, &Verdict::Fail)
        );
        for (support, end) in [&bound.left, &bound.right].into_iter().zip(ends) {
            let Support::Exact(actual) = support else {
                panic!("a supplied value and a bound are exact")
            };
            assert_eq!(actual.number, fraction(end));
        }
    }
    let zeros = "0".repeat(631);
    for (i, last) in [(3, "0"), (2, "1")] {
        for row in &mut c.entering.current[i].mandatory {
            row.value.number = fraction(&format!("1/1{zeros}{last}"));
        }
    }
    c.present.capacity.number = fraction("5");
    let undo = opinion(&c, "e", "PB", &format!("-1/1{zeros}0"), "0");
    c.entering.current.push(undo);
    for (i, id) in [(2, "a1"), (3, "a0")] {
        let mut act = c.entering.current[i].clone();
        act.identity = key(Key::ACT, id);
        act.author = key(Key::ACTOR, "B");
        act.source = act.author.clone();
        c.entering.current.push(act);
    }
    let mut budget = limits();
    budget.work = 2_000_000_000;
    let stop = fault_with_limits(&c, budget);
    assert_eq!((stop.place.row, stop.reason.code()), (Some(2), "size"));
    assert_eq!(
        stop.witness.unwrap().shown,
        Shown::Calculation {
            step: "add",
            column: Some("polarity"),
            term: None
        }
    );
}

/// Claim: A silent recipient can forward another person's rate (´verif:pnwidth:relay´).
/// Evidence: The last actor sees the first through B in both key orders. Removing B's emission keeps
/// that path but excludes B's own rate from the last hull. Reading the hulls isolates reach from rounding.
/// ´claim:pnfirst:evaluate-outward-hop´
/// ´test:unit:evaluate-outward-hop´
#[test]
fn evaluate_outward_hop() {
    use crate::epoch::fixtures::{fraction, key};
    // Each person has a Registration. The first sends to B, and a second one to B or, if it is B, to the last.
    let chain = |first: &str, last: &str, second: &str, funds: [&str; 3]| {
        let mut c = writers();
        c.present.capacity.number = fraction("5");
        let mut registration = c.entering.current[1].clone();
        registration.identity = key(Key::ACT, "e");
        registration.target = key(Key::PROFILE, "PC");
        registration.incidence[0].endpoint = registration.target.clone();
        c.frame.anchors.push(Anchor {
            actor: registration.author.clone(),
            profile: registration.target.clone(),
            registration: registration.identity.clone(),
        });
        c.entering.gross.push(c.entering.gross[1].clone());
        c.entering.current.push(registration);
        c.frame.anchors.swap(0, 1);
        for (i, writer, amount) in [(1, first, funds[0]), (0, "B", funds[1]), (2, last, funds[2])] {
            let actor = key(Key::ACTOR, writer);
            c.frame.anchors[i].actor = actor.clone();
            c.entering.gross[i].actor = actor.clone();
            c.entering.gross[i].amount.number = fraction(amount);
            c.entering.current[i].author = actor.clone();
            c.entering.current[i].source = actor;
        }
        for (id, actor, profile) in [("c", first, "PB"), ("d", second, if second == "B" { "PC" } else { "PB" })] {
            let mut act = opinion(&c, id, profile, "1", "1");
            act.author = key(Key::ACTOR, actor);
            act.source = act.author.clone();
            c.entering.current.push(act);
        }
        c.entering.current.reverse();
        let mut a = Account::new(Operation::Evaluate, wide());
        let s = prepare(&mut a, &c).unwrap();
        let books = accounts::account(&mut a, &s).unwrap();
        let solution = standing::solve(&mut a, &s, books.frozen.unwrap(), &books.ledger).unwrap();
        solution
            .hulls
            .iter()
            .map(|h| (h.lower.number.clone(), h.upper.number.clone()))
            .collect::<Vec<_>>()
    };
    let ends = |pairs: [[&str; 2]; 3]| pairs.map(|[x, y]| (fraction(x), fraction(y)));
    let funds = ["154/37", "80/37", "40/37"];
    assert_eq!(chain("A", "C", "B", funds), ends([["2", "2"], ["1", "2"], ["1", "2"]]));
    assert_eq!(chain("C", "A", "B", funds), ends([["1", "2"], ["1", "2"], ["2", "2"]]));
    let silent = chain("A", "C", "B", ["154/37", "6/37", "40/37"]);
    assert_eq!(silent, ends([["2", "2"], ["0", "2"], ["1", "2"]]));
}

/// The refusal of a copy whose branch, ideal and dated wall ought to be those of `expected`.
pub(in crate::epoch) fn certify_copy(c: &Causes, expected: &Schedule, copy: &Schedule) -> Fault {
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, c).unwrap();
    let proof = Proof {
        branch: expected.branch.clone(),
        ideal: expected.ideal.clone(),
        wall: expected.wall.clone(),
        // Every copy is refused before the direction of a step is asked for.
        side: if expected.branch.bytes == b"hold" {
            Ordering::Equal
        } else {
            Ordering::Greater
        },
    };
    a.phase(Phase::Verification);
    certify(&mut a, &subject, &proof, copy).unwrap_err()
}

// The old wall is 10/111, so a step in either direction stays above the floor.
fn above_floor() -> Causes {
    let mut c = empty_causes();
    c.present.wall.number = Fraction("10/111".into());
    c.present.price = PriceForm::RecoverFromProduct;
    c
}

/// Claim: Certification binds the declared numeraire and floor even when the arithmetic still works (´conv:pnwidth:schedule´).
/// Evidence: Doubling both the unit and the price preserves the product. A lowered floor still passes the inequality.
/// ´claim:pnwidth:evaluate-schedule´
/// ´test:unit:evaluate-schedule´
#[test]
fn evaluate_schedule() -> Result<(), Fault> {
    use crate::epoch::fixtures::{fraction, key, ratio};
    let c = above_floor();
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, &c)?;
    let proof = Proof {
        branch: key(Key::DECLARATION, "floor"),
        ideal: Ideal::Rational(ratio("3/37", &c.frame.successor)),
        wall: ratio("3/37", &c.frame.successor),
        side: Ordering::Less,
    };
    a.phase(Phase::Production);
    let valid = schedule(&mut a, &subject, &proof, None)?;
    a.phase(Phase::Verification);
    assert!(certify(&mut a, &subject, &proof, &valid)?);
    let mut reject = |copy: &Schedule, field| {
        let stop = certify(&mut a, &subject, &proof, copy).unwrap_err();
        assert_eq!(stop.kind, FaultKind::BackendFailure);
        assert_eq!(
            (stop.phase, stop.place.field, stop.reason.code()),
            (Phase::Verification, field, "identity")
        );
    };
    let mut changed = valid.clone();
    changed.numeraire.number = fraction("2");
    changed.price.number = fraction("6/37");
    reject(&changed, "Epoch.schedule");
    let mut changed = valid.clone();
    changed.floor.number = fraction("1/20");
    reject(&changed, "Epoch.schedule");
    Ok(())
}

/// Claim: A Schedule that repeats a wrong choice stops at the floor or at a cap from the old wall
/// (´conv:pnwidth:schedule´).
/// Evidence: Every field agrees with the given proof, so only the inequalities are left. No answer shows them, because
/// only a mistake of this call fails them. The first wall lies below the floor. The second exceeds both caps, and the
/// absolute one comes first. The third rises by exactly 1/100, more than a tenth of 3/37. A tenth of the new wall
/// would be another bound.
/// ´claim:pnwidth:evaluate-schedule-bounds´
/// ´test:unit:evaluate-schedule-bounds´
#[test]
fn evaluate_schedule_bounds() -> Result<(), Fault> {
    use crate::epoch::fixtures::{key, ratio};
    let c = empty_causes();
    let now = &c.frame.current;
    let next = &c.frame.successor;
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, &c)?;
    for (wall, field, reason, date, left, right) in [
        ("1/20", "Epoch.schedule.floor", "identity", next, "3/37", "1/20"),
        ("1/2", "Epoch.schedule.wall", "cap", now, "31/74", "1/100"),
        ("337/3700", "Epoch.schedule.wall", "cap", now, "1/100", "3/370"),
    ] {
        let proof = Proof {
            branch: key(Key::DECLARATION, "cap"),
            ideal: Ideal::Rational(ratio(wall, next)),
            wall: ratio(wall, next),
            side: Ordering::Greater,
        };
        let wrong = schedule(&mut a, &subject, &proof, None)?;
        let stop = certify(&mut a, &subject, &proof, &wrong).unwrap_err();
        assert_eq!(stop.kind, FaultKind::BackendFailure);
        assert_eq!((stop.place, stop.reason.code()), (place(Epoch, field), reason));
        let failed = Comparison::Tested(Tested {
            subject: None,
            left: Support::Exact(Box::new(ratio(left, date))),
            relation: Relation::LessEqual,
            right: Support::Exact(Box::new(ratio(right, date))),
            verdict: Verdict::Fail,
        });
        assert_eq!(stop.witness.unwrap().shown, Shown::Compared(vec![failed]));
    }
    Ok(())
}

/// Claim: A selected wall never moves against the ideal (´alg:pnwidth:certify´).
/// Evidence: Every field agrees with the given proof, and the floor and both caps admit each wall. Only its side of the old
/// wall 10/111 is wrong. An inverse has no number to compare, so there the proved direction alone tells.
/// ´claim:pnwidth:evaluate-schedule-direction´
/// ´test:unit:evaluate-schedule-direction´
#[test]
fn evaluate_schedule_direction() -> Result<(), Fault> {
    use crate::epoch::fixtures::{key, ratio};
    let c = above_floor();
    let next = &c.frame.successor;
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, &c)?;
    let rational = |n| Ideal::Rational(ratio(n, next));
    let inverse = equation(&mut a, &c, Fraction("40/27".into()))?;
    for (branch, ideal, side, wall, required) in [
        ("floor", rational("3/37"), Ordering::Less, "1/11", Relation::LessEqual),
        ("cap", rational("11/111"), Ordering::Greater, "1/12", Relation::GreaterEqual),
        ("inverse", inverse, Ordering::Greater, "1/12", Relation::GreaterEqual),
    ] {
        let proof = Proof {
            branch: key(Key::DECLARATION, branch),
            ideal,
            wall: ratio(wall, next),
            side,
        };
        let wrong = schedule(&mut a, &subject, &proof, None)?;
        let stop = certify(&mut a, &subject, &proof, &wrong).unwrap_err();
        assert_eq!((stop.kind, stop.origin), (FaultKind::BackendFailure, Origin::Backend));
        assert_eq!(
            (stop.place, stop.reason.code()),
            (place(Epoch, "Epoch.schedule.wall"), "identity")
        );
        let failed = Comparison::Tested(Tested {
            subject: None,
            left: Support::Exact(Box::new(ratio(wall, next))),
            relation: required,
            right: Support::Exact(Box::new(c.present.wall.clone())),
            verdict: Verdict::Fail,
        });
        assert_eq!(stop.witness.unwrap().shown, Shown::Compared(vec![failed]), "{branch}");
    }
    Ok(())
}

/// Claim: On hold only a wrong boundary or wall earns the hold diagnosis (´conv:pnwidth:schedule´).
/// Evidence: `OldHold` changes the wall vintage. Here the same change on the ideal has a different reason.
/// ´claim:pnwidth:evaluate-hold-copy´
/// ´test:unit:evaluate-hold-copy´
#[test]
fn evaluate_hold_copy() -> Result<(), Fault> {
    use crate::epoch::fixtures::{key, value};
    let c = empty_causes();
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, &c)?;
    let proof = Proof {
        branch: key(Key::DECLARATION, "hold"),
        ideal: Ideal::Rational(value(Quantity::Ratio, "3/37", &c.frame.successor, &c.frame.current)),
        wall: value(Quantity::Ratio, "3/37", &c.frame.successor, &c.frame.current),
        side: Ordering::Equal,
    };
    a.phase(Phase::Production);
    let valid = schedule(&mut a, &subject, &proof, None)?;
    a.phase(Phase::Verification);
    assert!(certify(&mut a, &subject, &proof, &valid)?);
    let mut changed = valid;
    let mut ideal = proof.wall.clone();
    ideal.vintage = c.frame.successor.clone();
    changed.ideal = Ideal::Rational(ideal);
    let stop = certify(&mut a, &subject, &proof, &changed).unwrap_err();
    assert_eq!(stop.reason.code(), "identity");
    Ok(())
}

/// Claim: Certification compares the complete inverse before the selected wall (´conv:pnwidth:schedule´).
/// Evidence: A changed target leaves the selected pair intact. A second defect in the wall would hide a skipped target
/// if the test looked only at the reason. The supplied proof tests the copy alone.
/// ´claim:pnwidth:evaluate-inverse-copy´
/// ´test:unit:evaluate-inverse-copy´
#[test]
fn evaluate_inverse_copy() -> Result<(), Fault> {
    use crate::epoch::fixtures::{fraction, key, ratio};
    let c = empty_causes();
    let next = &c.frame.successor;
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, &c)?;
    let proof = Proof {
        branch: key(Key::DECLARATION, "inverse"),
        ideal: Ideal::Inverse(Box::new(InverseIdeal {
            quantity: Quantity::Ratio,
            boundary: next.clone(),
            vintage: next.clone(),
            gain: c.standing_rules.gain.clone(),
            bleed: fraction("1/400"),
            target: fraction("40/27"),
        })),
        wall: ratio("79/925", next),
        side: Ordering::Greater,
    };
    a.phase(Phase::Production);
    let mut copy = schedule(&mut a, &subject, &proof, Some(fraction("79/925")))?;
    a.phase(Phase::Verification);
    assert!(certify(&mut a, &subject, &proof, &copy)?);
    assert_eq!(copy.ideal, proof.ideal);
    let Ideal::Inverse(inverse) = &mut copy.ideal else {
        panic!("lost inverse")
    };
    inverse.target = fraction("3/2");
    copy.wall.number = fraction("3/37");
    let stop = certify(&mut a, &subject, &proof, &copy).unwrap_err();
    assert_eq!(stop.reason.code(), "identity");
    assert_eq!(stop.place, place(Epoch, "Epoch.schedule"));
    assert_eq!(
        stop.witness.unwrap().shown,
        Shown::Both {
            expected: Some(Operand::Ideal(proof.ideal)),
            actual: Some(Operand::Ideal(copy.ideal)),
        }
    );
    Ok(())
}

/// Claim: Delivery compares both copies of the record with the proved originals (´alg:pnwidth:release´).
/// Evidence: No answer shows a copy apart from its original, so the pair is given. An empty Trial in both passes. The upper
/// end of the attempt changes alone, then Unique replaces only the Trial of the record (´verif:pnwidth:standing´).
/// ´claim:pnwidth:evaluate-record-copy´
/// ´test:unit:evaluate-record-copy´
#[test]
fn evaluate_record_copy() -> Result<(), Fault> {
    use crate::epoch::fixtures::fraction;
    let Evaluation::Delivered {
        assessment: answer,
        mut record,
        ..
    } = run(&writers(), wide()).result
    else {
        panic!("two funded authors")
    };
    let AfterSolvency::Judged(mut judged) = answer.admission else {
        panic!("both are solvent")
    };
    judged.solution.image = Image::Trial(Vec::new());
    record.image = Image::Trial(Vec::new());
    let mut a = Account::new(Operation::Evaluate, wide());
    a.phase(Phase::Verification);
    check_record(&mut a, &judged.solution, &record)?;
    let mut wider = record.clone();
    let Support::Range(ends) = &mut wider.attempts[0].support else {
        panic!("range")
    };
    ends.upper = fraction("1");
    record.image = Image::Unique;
    for (copy, field) in [(&wider, "Epoch.fence"), (&record, "Epoch.trial")] {
        let stop = check_record(&mut a, &judged.solution, copy).unwrap_err();
        assert_eq!((stop.place, stop.reason.code()), (place(Epoch, field), "identity"));
    }
    Ok(())
}

/// The assessment of an epoch whose standings are given and not searched, and whether every gate passes
/// (´verif:pnwidth:safety´).
pub(in crate::epoch) fn on_standings(c: &Causes, solution: Solution) -> Result<(Assessment, bool), Fault> {
    let a = &mut Account::new(Operation::Evaluate, wide());
    let s = prepare(a, c)?;
    assess(a, &s, |_, _, _, _| Ok(solution))
}

/// Claim: Private settings start after the opening (´alg:pnwidth:settings´).
/// Evidence: A second opening would exceed the storage limit before even the first setting.
/// ´claim:pnwidth:evaluate-open-settings´
/// ´test:unit:evaluate-open-settings´
#[test]
fn evaluate_open_settings() {
    let mut budget = limits();
    budget.storage = 262_143;
    let mut a = Account::new(Operation::Evaluate, budget);
    a.open().unwrap();
    let mut c = empty_causes();
    c.standing_rules.depth_masses.truncate(1);
    let stop = request::settings(&mut a, &c).unwrap_err();
    assert_eq!(
        (stop.place.field, stop.reason.code()),
        ("standing_rules.depth_masses", "setting")
    );
}

/// Claim: The entry uses the first passing strength for the trial and the full target for price (´alg:pnwidth:selected´).
/// Evidence: Both epochs have to cap, and a target that took in the strength would hold in either. A map at one, a strength
/// that comes one hop late, stays with the first hop or counts again at every later one moves B by a hundred cells or more
/// (´tab:pnwidth:strengths´). A certificate scaled twice does not show, because the narrower range still holds the image,
/// which lies in the cell.
/// ´claim:pnwidth:evaluate-rung-entry´
/// ´test:unit:evaluate-rung-entry´
#[test]
fn evaluate_rung_entry() -> Result<(), Fault> {
    use crate::epoch::fixtures::{fraction, ratio};

    let mut c = writers();
    let act = opinion(&c, "c", "PB", "1", "1");
    c.entering.current.push(act);
    c.present.price = PriceForm::RecoverFromProduct;
    c.standing_rules.rungs = ["1", "2/3", "1/3", "0"].map(|r| ratio(r, &c.frame.current)).into();
    for (gross, selected, cell) in [("163/185", "2/3", 897_755), ("209/296", "1/3", 809_701)] {
        c.entering.gross[0].amount.number = fraction(gross);
        let reply = run(&c, wide());
        let Evaluation::Delivered {
            assessment: answer,
            schedule,
            ..
        } = reply.result
        else {
            panic!("expected delivery at {selected}, got {:?}", reply.result);
        };
        assert_eq!(schedule.wall.number, fraction("33/370"));
        let AfterSolvency::Judged(judged) = answer.admission else {
            panic!("expected a funded trial at {selected}");
        };
        assert_eq!(judged.solution.rung.number, fraction(selected));
        let Support::Range(b) = &judged.solution.standing[1].reduced else {
            panic!("expected a range for B");
        };
        let mut a = Account::new(Operation::Evaluate, wide());
        let loc = place(Epoch, "Epoch.trial");
        let low = producer::Number::paid(&b.lower.0, &mut a)?;
        let high = producer::Number::paid(&b.upper.0, &mut a)?;
        let left = producer::Number::paid(&format!("{cell}/1000000"), &mut a)?;
        let right = producer::Number::paid(&format!("{}/1000000", cell + 1), &mut a)?;
        assert!(!producer::order(loc, &high, &left, &mut a)?.is_lt(), "{b:?}");
        assert!(!producer::order(loc, &low, &right, &mut a)?.is_gt(), "{b:?}");
        let span = producer::difference(loc, &high, &low, &mut a)?;
        let limit = producer::Number::paid("1/1048576", &mut a)?;
        assert!(!producer::order(loc, &span, &limit, &mut a)?.is_gt(), "{b:?}");
    }
    Ok(())
}

mod history;
mod settings;

pub(in crate::epoch) fn history_groups(a: &mut Account, c: &Causes) -> Vec<Vec<(Key, bool, usize)>> {
    accounts::groups(a, &c.entering.prior, &c.entering.current)
        .unwrap()
        .iter()
        .map(|run| run.iter().map(|m| (m.act.identity.clone(), m.prior, m.row)).collect())
        .collect()
}

pub(in crate::epoch) fn history_books(a: &mut Account, c: &Causes) -> Result<Vec<super::super::values::Cell>, Fault> {
    let subject = prepare(a, c)?;
    Ok(accounts::account(a, &subject)?.frozen.unwrap().cells)
}

/// The paid columns alone (´ex:pnacts:two´).
pub(in crate::epoch) fn family_ledger(a: &mut Account, c: &Causes) -> super::super::values::Ledger {
    let subject = prepare(a, c).unwrap();
    accounts::account(a, &subject).unwrap().ledger
}

/// Claim: The lower edge must be tested after a straddle for a tiny band (´verif:pnset:tiny´).
/// Evidence: At the two edges the gain is below the target. An unconditional hold on the upper pass loses the inverse.
/// ´claim:pnset:evaluate-tiny-band´
/// ´test:unit:evaluate-tiny-band´
#[test]
fn evaluate_tiny_band() -> Result<(), Fault> {
    let mut c = empty_causes();
    c.controller.deadband.number = Fraction("1/1152921504606846976".into());
    c.controller.absolute_cap.number = Fraction("1/10".into());
    c.controller.relative_cap.number = Fraction("1/200".into());
    let mut budget = limits();
    budget.storage = 100_000_000;
    budget.work = 3_000_000_000;
    let mut a = Account::new(Operation::Evaluate, budget);
    let steps = request::bounds(&mut a, &c)?;
    let width = Fraction("1600000000/11575998273".into());
    c.present.wall.number = Fraction("41/500".into());
    let w = &c.present.wall;
    let answer = price::decide(&mut a, 4, &width, w, false, Direction::Up, &steps)?;
    let down = Direction::Down;
    assert!(
        matches!(answer, Choice::Inverse { direction, .. } if direction == down),
        "{answer:?}"
    );
    Ok(())
}

/// Claim: Both full scales see the margin exactly once (´alg:pnset:margin´).
/// Evidence: Doubling the reference margin doubles the factor and halves the target. For a unit residual the old
/// divisor gives radius five, whereas the new one gives five thirds (´alg:pnwidth:radii´).
/// ´claim:pnset:evaluate-full-margin´
/// ´test:unit:evaluate-full-margin´
#[test]
fn evaluate_full_margin() -> Result<(), Fault> {
    let mut a = Account::new(Operation::Evaluate, limits());
    let width = producer::Number::paid("1/10", &mut a)?;
    let margin = producer::Number::paid("5/2", &mut a)?;
    assert_eq!(fence::factor(&mut a, 4, &margin, &width)?.text(), "15/16");
    assert_eq!(price::target(&mut a, 4, &margin, &width)?.text(), "16/15");
    let pair = super::super::values::Pair {
        lower: Fraction("1".into()),
        upper: Fraction("1".into()),
    };
    let point = Fraction("0".into());
    let proof = recover(&mut a, &Fraction("1".into()), &margin, &[(&pair, &point, &pair)])?;
    assert_eq!(proof.0, ["2/5", "1", "5/3"].map(crate::epoch::fixtures::fraction));
    Ok(())
}

/// Claim: The own base stands once in every diagonal and never for a cell (´alg:pnset:bases´).
/// Evidence: A cell with coefficient one asks for no root. If it took the slot of the own base, it would give one half.
/// ´claim:pnset:evaluate-own-base´
/// ´test:unit:evaluate-own-base´
#[test]
fn evaluate_own_base() -> Result<(), Fault> {
    use crate::epoch::fixtures::{fraction, key};
    use crate::epoch::values::Cell;
    let mut a = Account::new(Operation::Evaluate, wide());
    let [x, y] = ["A", "B"].map(|name| key(Key::ACTOR, name));
    let one = fraction("1");
    let cells = [(&x, &x), (&x, &y)].map(|(from, to)| Cell {
        author: from.clone(),
        acts: vec![],
        recipient: to.clone(),
        coordinates: vec![],
    });
    let map = propose::Map {
        actors: &[&x, &y],
        cells: &cells.each_ref(),
        masses: &[],
        u: &one,
        hops: &[],
        own: &producer::Number::paid("1/2", &mut a)?,
        factors: &[fraction("3")],
        indices: &[0, 0],
        margin: &producer::Number::ONE,
        strength: &producer::Number::ONE,
        wall: &one,
    };
    let scores = scores::bases(&mut a, &mut digits::Powers::new(4), 4, &map)?.unwrap();
    let expected = [(0, 0, "7/2"), (0, 1, "3"), (1, 1, "1/2")];
    assert_eq!(scores.len(), expected.len());
    for (score, (from, to, text)) in scores.into_iter().zip(expected) {
        assert_eq!((score.from, score.to), (from, to));
        let ends = score.weight.into_pair();
        assert_eq!((ends.lower, ends.upper), (fraction(text), fraction(text)));
    }
    Ok(())
}

/// Claim: A split follows domain order and normalization precedes production (´alg:pnset:factors´).
/// Evidence: A mean gives three and a unit profile gives one. Removing the smaller share makes the sum fail even
/// without an Opinion. A missing weight still defeats a zero share before that sum.
/// ´claim:pnset:evaluate-split-profile´
/// ´test:unit:evaluate-split-profile´
#[test]
fn evaluate_split_profile() -> Result<(), Fault> {
    let mut c = empty_causes();
    let p = &mut c.standing_rules;
    let mut weight = p.weights[0].clone();
    weight.name.bytes = b"Y".to_vec();
    weight.value.number = Fraction("5".into());
    p.weights.push(weight);
    p.masses[1].value.number = Fraction("1/4".into());
    let mut part = p.masses[1].clone();
    part.domain = p.weights[1].name.clone();
    part.value.number = Fraction("3/4".into());
    p.masses.insert(0, part);
    let mut a = Account::new(Operation::Evaluate, limits());
    a.open()?;
    let (base, factors) = request::factors(&mut a, &c)?;
    assert_eq!(base.0, "1");
    assert_eq!(factors, ["4", "1"].map(crate::epoch::fixtures::fraction));
    c.standing_rules.masses[2].value.number = Fraction("0".into());
    assert_eq!(fault(&c).place.field, "standing_rules.masses[Opinion]");
    c.standing_rules.masses[2].domain.bytes = b"Z".to_vec();
    assert_eq!(fault(&c).reason.code(), "missing");
    Ok(())
}

/// Claim: Scaling rounds the product of two enclosures before addition (´verif:pnset:digits´).
/// Evidence: Direct enclosure of one ninth raises the lower end to 14/128. Adding a half can conceal the mistake.
/// ´claim:pnset:evaluate-product-grid´
/// ´test:unit:evaluate-product-grid´
#[test]
fn evaluate_product_grid() -> Result<(), Fault> {
    use crate::epoch::fixtures::{fraction, key, ratio};
    use crate::epoch::values::Cell;
    let mut a = Account::new(Operation::Evaluate, wide());
    let actor = key(Key::ACTOR, "A");
    let other = key(Key::ACTOR, "B");
    let one = fraction("1");
    let cell = Cell {
        author: actor.clone(),
        acts: vec![],
        recipient: other.clone(),
        coordinates: vec![Named {
            name: key(Key::DECLARATION, "attachment"),
            value: ratio("1/3", &key(Key::BOUNDARY, "t")),
        }],
    };
    let map = propose::Map {
        actors: &[&actor, &other],
        cells: &[&cell],
        masses: &[],
        u: &one,
        hops: &[],
        own: &producer::Number::paid("1/2", &mut a)?,
        factors: &[fraction("1/3")],
        indices: &[0],
        margin: &producer::Number::ONE,
        strength: &producer::Number::ONE,
        wall: &one,
    };
    let scores = scores::bases(&mut a, &mut digits::Powers::new(4), 4, &map)?.unwrap();
    let ends = scores.into_iter().map(|score| score.weight.into_pair()).collect::<Vec<_>>();
    assert_eq!(ends.len(), 3);
    assert_eq!(ends[0].lower, fraction("1/2"));
    assert_eq!(ends[1].lower, fraction("3/32"));
    assert_eq!(ends[1].upper, fraction("1/8"));
    Ok(())
}

type DeclaredReach = (Vec<(usize, usize)>, Vec<super::super::values::Hull>, Option<Fraction>);

/// The edges, the hulls and W from the cells of the call (´alg:pnset:cells´).
pub(in crate::epoch) fn declared_reach(a: &mut Account, c: &Causes) -> Result<DeclaredReach, Fault> {
    let s = prepare(a, c)?;
    let frozen = accounts::account(a, &s)?.frozen.unwrap();
    let hulls = standing::reach(a, s.depth(), &frozen.sources, &frozen.edges)?;
    let width = standing::width(a, &hulls)?.map(producer::Number::into_fraction);
    let edges = frozen.edges.iter().map(|edge| (edge.from, edge.to)).collect();
    Ok((edges, hulls, width))
}

/// The scores as the call forms them, each cell with the family that it has found itself (´alg:pnset:bases´).
pub(in crate::epoch) fn declared_scores(a: &mut Account, c: &Causes, b: u32) -> Result<Vec<scores::Score>, Fault> {
    let s = prepare(a, c)?;
    let frozen = accounts::account(a, &s)?.frozen.unwrap();
    let actors: Vec<_> = frozen.sources.iter().map(|source| &source.actor).collect();
    let cells: Vec<_> = frozen.cells.iter().collect();
    let present = &c.present;
    let map = propose::Map {
        actors: &actors,
        cells: &cells,
        masses: &[],
        u: &present.numeraire.number,
        hops: &[],
        own: &s.steps.own,
        factors: &frozen.factors,
        indices: &frozen.indices,
        margin: &s.steps.margin,
        strength: &producer::Number::ONE,
        wall: &present.wall.number,
    };
    Ok(scores::bases(a, &mut digits::Powers::new(32), b, &map)?.unwrap())
}
