//! Controls across the two lists (´tab:pnsecond:variants´).
use super::*;
use crate::epoch::fixtures::{fraction, key};
use crate::epoch::values::PriorAmounts;

fn history() -> Causes {
    let mut c = writers();
    c.entering.prior = std::mem::take(&mut c.entering.current);
    for row in &c.entering.completed {
        let mut debit = row.amount.clone();
        debit.number = fraction("3/37");
        c.entering.prior_amounts.push(PriorAmounts {
            actor: row.actor.clone(),
            gross: row.amount.clone(),
            debit,
        });
    }
    c
}

fn invalid(c: &Causes) -> Fault {
    let mut a = Account::new(Operation::Evaluate, wide());
    a.open().unwrap();
    request::settings(&mut a, c).unwrap_err()
}

/// Claim: Repetition across lists shows the supplied offsets in list order (´conv:pnsecond:defects´).
/// Evidence: The larger offset belongs to the prior act. A delayed kind and an invalid debit each lose. At last the
/// first row lacks B's debit and the second A's gross, and A comes before B (´tab:pnsecond:order´).
/// ´claim:pnsecond:evaluate-offsets´
/// ´test:unit:evaluate-offsets´
#[test]
fn evaluate_offsets() {
    let mut c = history();
    c.entering.current.push(c.entering.prior[1].clone());
    c.entering.prior_amounts[0].debit.number = fraction("0");
    c.entering.prior[0].author.tag = u8::MAX;
    let stop = invalid(&c);
    assert_eq!(stop.place.field, "Entering.current");
    assert_eq!(stop.place.row, Some(0));
    assert_eq!(stop.witness.unwrap().shown, Shown::Positions(1, 0));
    c.entering.current.clear();
    assert_eq!(invalid(&c).predicate, "kind");
    c.entering.prior[0].author.tag = Key::ACTOR;
    assert_eq!(invalid(&c).predicate, "positive");
    c.entering.prior_amounts[0].debit.number = fraction("3/37");
    c.entering.prior_amounts[0].gross.number = fraction("0");
    assert_eq!(invalid(&c).predicate, "order");
    c.entering.prior_amounts[0].debit.number = fraction("0");
    c.entering.prior_amounts[1].gross.number = fraction("0");
    let stop = invalid(&c);
    assert_eq!((stop.predicate, stop.place.row), ("order", Some(1)));
}

/// Claim: Coverage reports the least missing Actor before an extra (´conv:pnsecond:defects´).
/// Evidence: B wrote the least act, A the second. The sole surplus C cannot hide either omission. Then A registers
/// only now, so that a reader who takes list after list meets the earlier author B first.
/// ´claim:pnsecond:evaluate-people´
/// ´test:unit:evaluate-people´
#[test]
fn evaluate_people() {
    let mut c = history();
    c.entering.prior_amounts.truncate(1);
    c.entering.prior_amounts[0].actor = key(Key::ACTOR, "C");
    let stop = invalid(&c);
    assert_eq!(stop.place.field, "Entering.prior-amounts");
    assert_eq!(stop.place.row, None);
    assert_eq!(stop.witness.unwrap().shown, Shown::One(Operand::Key(key(Key::ACTOR, "A"))));
    c.entering.prior_amounts = history().entering.prior_amounts;
    c.entering.completed.clear();
    assert_eq!(
        invalid(&c).witness.unwrap().shown,
        Shown::One(Operand::Key(key(Key::ACTOR, "A")))
    );
    let newcomer = c.entering.prior.remove(1);
    c.entering.current.push(newcomer);
    c.entering.prior_amounts.truncate(1);
    let stop = invalid(&c);
    assert_eq!((stop.predicate, stop.place.field), ("missing", "Entering.F"));
    assert_eq!(stop.witness.unwrap().shown, Shown::One(Operand::Key(key(Key::ACTOR, "A"))));
}

fn books(c: &Causes) -> Result<accounts::Books, Fault> {
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, c)?;
    accounts::account(&mut a, &subject)
}

/// Claim: A silent participant can lose gross and fail solvency (´alg:pnsecond:books´).
/// Evidence: One unit below the old debit gives a negative balance despite zero charges. An author
/// traversal over writers alone would freeze the network, or lose the negative increment. With exactly the old debit
/// left B emits nothing, because an emission asks for every act again and not only for new ones.
/// ´claim:pnsecond:evaluate-residual´
/// ´test:unit:evaluate-residual´
#[test]
fn evaluate_residual() -> Result<(), Fault> {
    let mut c = history();
    c.entering.completed[0].amount.number = fraction("2/37");
    let result = books(&c)?;
    assert!(result.frozen.is_none());
    assert_eq!(result.solvency.len(), 2);
    assert_eq!(result.ledger.acts.len(), 0);
    let row = &result.ledger.authors[1].columns;
    assert_eq!(row.balance.number, fraction("-1/37"));
    assert_eq!(row.increment.number, fraction("-38/37"));
    assert_eq!(row.residual.number, fraction("1"));
    assert_eq!(row.count.number, fraction("1"));
    assert_eq!(row.added.number, fraction("0"));
    assert_eq!(result.ledger.total.prior_gross.number, fraction("120/37"));
    assert_eq!(result.ledger.total.debit.number, fraction("6/37"));
    assert_eq!(result.ledger.total.balance.number, fraction("76/37"));
    c.entering.completed[0].amount.number = fraction("3/37");
    let frozen = books(&c)?.frozen.unwrap();
    assert_eq!(frozen.sources[1].emission.number, fraction("0"));
    Ok(())
}

/// Claim: A cell keeps list and supplied offset through one identity ordering (´alg:pnsecond:cells´).
/// Evidence: Equal offsets and the opposite identity order expose both concatenation and a lost list.
/// ´claim:pnsecond:evaluate-member´
/// ´test:unit:evaluate-member´
#[test]
fn evaluate_member() -> Result<(), Fault> {
    let mut a = Account::new(Operation::Evaluate, limits());
    a.open()?;
    let c = writers();
    let mut old = opinion(&c, "z", "PB", "1", "1");
    let mut new = opinion(&c, "d", "PB", "-1", "-1");
    old.mandatory.reverse();
    new.mandatory.reverse();
    let prior = [old];
    let current = [new];
    let runs = accounts::groups(&mut a, &prior, &current)?;
    assert_eq!(runs.len(), 1);
    let members = &runs[0];
    assert_eq!(members.len(), 2);
    assert_eq!((members[0].prior, members[0].row, members[0].act), (false, 0, &current[0]));
    assert_eq!((members[1].prior, members[1].row, members[1].act), (true, 0, &prior[0]));
    Ok(())
}

/// Claim: A sum is clipped once and with both lists in it (´alg:pnsecond:cells´).
/// Evidence: Two earlier Opinions of one and a later one of minus one leave one, which reaches B. If the earlier
/// list were clipped by itself, nothing would be left and the cell would stay with A.
/// ´claim:pnsecond:evaluate-clip´
/// ´test:unit:evaluate-clip´
#[test]
fn evaluate_clip() -> Result<(), Fault> {
    let today = writers();
    let mut c = history();
    for id in ["c", "d"] {
        let mut act = opinion(&today, id, "PB", "1", "1");
        for row in &mut act.mandatory {
            row.value.vintage = key(Key::BOUNDARY, "past");
        }
        c.entering.prior.push(act);
    }
    c.entering.current.push(opinion(&today, "e", "PB", "-1", "-1"));
    let frozen = books(&c)?.frozen.unwrap();
    let cell = &frozen.cells[2];
    assert_eq!(cell.acts, ["c", "d", "e"].map(|id| key(Key::ACT, id)));
    assert_eq!(cell.recipient, key(Key::ACTOR, "B"));
    assert_eq!(cell.coordinates, pair(&c, "1", "1"));
    Ok(())
}

fn judged(c: &Causes) -> Result<(Assessment, bool), Fault> {
    let mut a = Account::new(Operation::Evaluate, wide());
    let subject = prepare(&mut a, c)?;
    assess(&mut a, &subject, standing::solve)
}

// The balance against the price, then the standing against wall and door, of the person in this row.
fn shown(answer: &Assessment, row: usize) -> [Verdict; 3] {
    let AfterSolvency::Judged(result) = &answer.after else {
        panic!("without solvency there is no standing")
    };
    let balance = &answer.balances[row];
    let standing = &result.thresholds[row];
    assert_eq!(standing.actor, balance.actor);
    [&balance.comparison, &standing.wall, &standing.door].map(|display| {
        let Comparison::Tested(test) = display else {
            panic!("a display compares two numbers")
        };
        test.verdict.clone()
    })
}

/// Claim: A prior-only epoch still proves the chosen rung and still shows everybody (´alg:pnsecond:gates´).
/// Evidence: Two singleton hulls make the certificate exact. The same empty current list leaves
/// no stamps, no mean and no door test. An empty participant list alone excuses the certificate.
/// Both silent persons keep their three displays (´tab:pnsecond:who´).
/// ´claim:pnsecond:evaluate-silence´
/// ´test:unit:evaluate-silence´
#[test]
fn evaluate_silence() -> Result<(), Fault> {
    let c = history();
    let (answer, pass) = judged(&c)?;
    assert!(pass);
    assert_eq!(answer.balances.len(), 2);
    for row in 0..2 {
        assert_eq!(shown(&answer, row), [Verdict::Pass, Verdict::Pass, Verdict::Pass]);
    }
    assert_eq!(answer.benchmarks.len(), 0);
    assert_eq!(answer.slack.number, fraction("4"));
    let AfterSolvency::Judged(result) = answer.after else {
        panic!("both opening balances are solvent")
    };
    assert_eq!(result.solution.standing.len(), 2);
    assert_eq!(result.solution.rung.number, fraction("1"));
    assert_eq!(result.solution.width, aggregate(&c, "0"));
    assert!(matches!(result.certificate, Comparison::Tested(_)));
    assert_eq!(result.safety.len(), 0);
    assert_eq!(result.thresholds.len(), 2);
    assert_eq!(result.stamps.len(), 0);
    assert_eq!(result.stamp_sum, aggregate(&c, "0"));
    assert_eq!(result.headroom, aggregate(&c, "0"));
    assert_eq!(result.mean, None);
    assert_eq!(result.door, Comparison::Empty("no acts"));
    Ok(())
}

/// Claim: Only the writer needs safety, even when the silent actor fails the wall (´tab:pnsecond:who´).
/// Evidence: B retains standing zero. An unconditional personal test or an unweighted mean would
/// include B, and charging either old registration would change the expected benchmark. All three displays show
/// that B fails, and the epoch passes all the same.
/// ´claim:pnsecond:evaluate-writer´
/// ´test:unit:evaluate-writer´
#[test]
fn evaluate_writer() -> Result<(), Fault> {
    let mut c = history();
    c.entering.completed[0].amount.number = fraction("3/37");
    let mut update = c.entering.prior[1].clone();
    update.identity = key(Key::ACT, "c");
    c.entering.current.push(update);
    let (answer, pass) = judged(&c)?;
    assert!(pass);
    assert_eq!(answer.balances.len(), 2);
    assert_eq!(shown(&answer, 0), [Verdict::Pass, Verdict::Pass, Verdict::Pass]);
    assert_eq!(shown(&answer, 1), [Verdict::Fail, Verdict::Fail, Verdict::Fail]);
    assert_eq!(answer.benchmarks.len(), 1);
    assert_eq!(answer.benchmarks[0].actor, key(Key::ACTOR, "A"));
    assert_eq!(answer.benchmarks[0].payment.number, fraction("6/37"));
    assert_eq!(answer.benchmarks[0].wall.number, fraction("12/37"));
    assert_eq!(answer.benchmarks[0].door.number, fraction("43/37"));
    let AfterSolvency::Judged(result) = answer.after else {
        panic!("both balances are nonnegative")
    };
    assert_eq!(result.solution.standing[1].reduced, aggregate(&c, "0"));
    assert_eq!(result.safety.len(), 1);
    assert_eq!(result.safety[0].actor, key(Key::ACTOR, "A"));
    assert_eq!(result.thresholds.len(), 2);
    assert_eq!(result.stamps.len(), 1);
    assert_eq!(result.stamp_sum, aggregate(&c, "1"));
    assert_eq!(result.mean, Some(aggregate(&c, "1")));
    Ok(())
}

// Use one-byte tags throughout. The earlier Opinion retains its declaration even though its use moves.
fn first() -> Causes {
    let mut c = writers();
    c.entering.current[0].identity = key(Key::ACT, "b");
    c.entering.current[1].identity = key(Key::ACT, "a");
    c.frame.anchors[0].registration = key(Key::ACT, "a");
    c.frame.anchors[1].registration = key(Key::ACT, "b");
    c.entering.completed[0].amount.number = fraction("80/37");
    c.entering.completed[1].amount.number = fraction("3/37");
    let mut act = opinion(&c, "c", "PA", "1", "1");
    act.author = key(Key::ACTOR, "B");
    act.source.clone_from(&act.author);
    c.entering.current.push(act);
    c
}

fn second(c: &Causes) -> Causes {
    let mut next = c.clone();
    let now = &c.frame.successor;
    let then = key(Key::BOUNDARY, "2");
    next.frame.current.clone_from(now);
    next.frame.successor.clone_from(&then);
    let present = &mut next.present;
    present.boundary.clone_from(now);
    present.representation.boundary.clone_from(now);
    let PriceForm::Supplied(price) = &mut present.price else {
        panic!("the price is supplied")
    };
    price.number = fraction("33/370");
    present.wall.number = fraction("33/370");
    for amount in [
        &mut present.numeraire,
        &mut present.wall,
        &mut present.policy,
        &mut present.capacity,
        &mut present.representation.limit,
        price,
    ] {
        amount.boundary.clone_from(now);
        amount.vintage.clone_from(now);
    }
    let controller = &mut next.controller;
    controller.next_boundary.clone_from(&then);
    controller.next_representation.boundary.clone_from(&then);
    for amount in [&mut controller.next_numeraire, &mut controller.next_representation.limit] {
        amount.boundary.clone_from(&then);
        amount.vintage.clone_from(&then);
    }
    // Move the remaining exact declarations with their common date.
    for amount in [
        &mut controller.floor,
        &mut controller.full_strength,
        &mut controller.deadband,
        &mut controller.absolute_cap,
        &mut controller.relative_cap,
    ] {
        amount.boundary.clone_from(now);
        amount.vintage.clone_from(now);
    }
    let profile = &mut next.standing;
    let fixed = [&mut profile.self_base, &mut profile.depth, &mut profile.margin];
    for amount in fixed
        .into_iter()
        .chain(&mut profile.depth_masses)
        .chain(&mut profile.hop_shape)
        .chain(&mut profile.rungs)
        .chain(profile.masses.iter_mut().map(|r| &mut r.value))
        .chain(profile.weights.iter_mut().map(|r| &mut r.value))
        .chain(profile.parameters.iter_mut().map(|r| &mut r.value))
        .chain(profile.coordinates.iter_mut().flat_map(|r| [&mut r.lower, &mut r.upper]))
    {
        amount.boundary.clone_from(now);
        amount.vintage.clone_from(now);
    }
    let mut update = c.entering.current[2].clone();
    update.identity = key(Key::ACT, "d");
    update.completion = Completion::Complete(now.clone());
    update.mandatory = pair(&next, "-1", "-1");
    next.entering.prior = std::mem::replace(&mut next.entering.current, vec![update]);
    for row in &mut next.entering.prior[2].mandatory {
        row.value.boundary.clone_from(now);
    }
    for (row, old) in next.entering.completed.iter_mut().zip(["6/37", "3/37"]) {
        row.amount.boundary.clone_from(now);
        row.amount.vintage.clone_from(now);
        let mut debit = row.amount.clone();
        debit.number = fraction(old);
        next.entering.prior_amounts.push(PriorAmounts {
            actor: row.actor.clone(),
            gross: row.amount.clone(),
            debit,
        });
    }
    next
}

/// Claim: Both complete deliveries implement the cancellation (´ex:pnsecond:causes´), (´tab:pnsecond:ledger´).
/// Evidence: First the unresolved edge makes the stronger certificate fail. Refolding the old Opinion
/// with its withdrawal makes the width vanish. Repricing history or dropping the silent recipient
/// changes at least one of the emitted totals, the selected image or the wall. Silent A fails all three displays
/// of a delivered epoch.
/// ´claim:pnsecond:evaluate-carry´
/// ´test:unit:evaluate-carry´
#[test]
fn evaluate_carry() {
    let t = first();
    let v = second(&t);
    let initial = run(&t, wide());
    let following = run(&v, wide());
    let Evaluation::Delivered(open, up, old) = initial.result else {
        panic!("first delivery: {:?}", initial.result)
    };
    assert_eq!(up.branch.bytes, b"cap");
    assert_eq!(up.wall.number, fraction("33/370"));
    assert_eq!(up.price.number, fraction("33/370"));
    assert_eq!(up.policy.boundary, v.frame.current);
    assert_eq!(up.policy.vintage, t.frame.current);
    assert_eq!(open.ledger.acts.len(), 3);
    assert_eq!(open.ledger.total.charge.number, fraction("9/37"));
    assert_eq!(open.ledger.total.balance.number, fraction("2"));
    assert_eq!(open.slack.number, fraction("1"));
    let AfterSolvency::Judged(one) = open.after else {
        panic!("both funded")
    };
    assert_eq!(one.solution.width, aggregate(&t, "1"));
    assert_eq!(one.solution.rung.number, fraction("0"));
    assert_eq!(old.attempts.len(), 1);
    let Evaluation::Delivered(answer, down, record) = following.result else {
        panic!("second delivery: {:?}", following.result)
    };
    assert_eq!(down.branch.bytes, b"floor");
    assert_eq!(down.wall.number, fraction("3/37"));
    assert_eq!(down.price.number, fraction("3/37"));
    assert_eq!(record.causes, v);
    assert_eq!(record.attempts.len(), 1);
    assert_eq!(record.image, Image::Unique);
    assert_eq!(answer.ledger.acts.len(), 1);
    assert_eq!(answer.ledger.acts[0].act, key(Key::ACT, "d"));
    assert_eq!(answer.ledger.total.prior_count.number, fraction("3"));
    assert_eq!(answer.ledger.total.count.number, fraction("4"));
    assert_eq!(answer.ledger.total.balance.number, fraction("707/370"));
    assert_eq!(answer.ledger.total.charge.number, fraction("33/370"));
    assert_eq!(answer.ledger.total.debit.number, fraction("123/370"));
    assert_eq!(answer.slack.number, fraction("3"));
    assert_eq!(answer.benchmarks.len(), 1);
    assert_eq!(answer.benchmarks[0].payment.number, fraction("93/370"));
    assert_eq!(answer.benchmarks[0].wall.number, fraction("96/185"));
    assert_eq!(answer.benchmarks[0].door.number, fraction("324/185"));
    assert_eq!(shown(&answer, 0), [Verdict::Fail, Verdict::Fail, Verdict::Fail]);
    assert_eq!(shown(&answer, 1), [Verdict::Pass, Verdict::Pass, Verdict::Pass]);
    let AfterSolvency::Judged(two) = answer.after else {
        panic!("the withdrawal is funded")
    };
    let cell = &two.solution.cells[2];
    assert_eq!(cell.acts, ["c", "d"].map(|id| key(Key::ACT, id)));
    assert_eq!(cell.recipient, key(Key::ACTOR, "B"));
    assert_eq!(cell.coordinates, pair(&v, "0", "0"));
    assert_eq!(two.solution.width, aggregate(&v, "0"));
    assert_eq!(two.solution.rung.number, fraction("1"));
    assert_eq!(two.solution.standing[0].reduced, aggregate(&v, "0"));
    assert_eq!(two.solution.standing[1].reduced, aggregate(&v, "707/1110"));
    assert_eq!(two.stamps.len(), 1);
    assert_eq!(two.stamp_sum, aggregate(&v, "707/1110"));
    assert_eq!(two.mean, Some(aggregate(&v, "707/1110")));
    assert_eq!(two.headroom, aggregate(&v, "76/555"));
    let mut reversed = v.clone();
    reversed.entering.prior.reverse();
    let Evaluation::Delivered(same, schedule, _) = run(&reversed, wide()).result else {
        panic!("reversal must deliver")
    };
    assert_eq!(schedule, down);
    assert_eq!(same.ledger, answer.ledger);
    assert_eq!(same.after, AfterSolvency::Judged(two));
}
