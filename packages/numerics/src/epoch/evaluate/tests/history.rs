//! Controls across the two lists (´tab:pnsecond:variants´).
use super::*;
use crate::epoch::fixtures::{fraction, key};
use crate::epoch::reason::Reason;
use crate::epoch::values::PriorAmounts;

fn history() -> Causes {
    let mut c = writers();
    c.entering.prior = std::mem::take(&mut c.entering.current);
    for row in &c.entering.gross {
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
    assert_eq!(stop.place.field, "entering.current");
    assert_eq!(stop.place.row, Some(0));
    assert_eq!(stop.witness.unwrap().shown, Shown::Positions(1, 0));
    c.entering.current.clear();
    assert_eq!(invalid(&c).reason.code(), "kind");
    c.entering.prior[0].author.tag = Key::ACTOR;
    assert_eq!(invalid(&c).reason.code(), "positive");
    c.entering.prior_amounts[0].debit.number = fraction("3/37");
    c.entering.prior_amounts[0].gross.number = fraction("0");
    assert_eq!(invalid(&c).reason.code(), "order");
    c.entering.prior_amounts[0].debit.number = fraction("0");
    c.entering.prior_amounts[1].gross.number = fraction("0");
    let stop = invalid(&c);
    assert_eq!((stop.reason.code(), stop.place.row), ("order", Some(1)));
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
    assert_eq!(stop.place.field, "entering.prior_amounts");
    assert_eq!(stop.place.row, None);
    assert_eq!(stop.witness.unwrap().shown, Shown::One(Operand::Key(key(Key::ACTOR, "A"))));
    c.entering.prior_amounts = history().entering.prior_amounts;
    c.entering.gross.clear();
    assert_eq!(
        invalid(&c).witness.unwrap().shown,
        Shown::One(Operand::Key(key(Key::ACTOR, "A")))
    );
    let newcomer = c.entering.prior.remove(1);
    c.entering.current.push(newcomer);
    c.entering.prior_amounts.truncate(1);
    let stop = invalid(&c);
    assert_eq!((stop.reason.code(), stop.place.field), ("missing", "entering.gross"));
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
    c.entering.gross[0].amount.number = fraction("2/37");
    let result = books(&c)?;
    assert!(result.frozen.is_none());
    assert_eq!(result.solvency.len(), 2);
    assert_eq!(result.ledger.acts.len(), 0);
    let row = &result.ledger.authors[1].columns;
    assert_eq!(row.balance.number, fraction("-1/37"));
    assert_eq!(row.increment.number, fraction("-38/37"));
    assert_eq!(row.residual.number, fraction("1"));
    assert_eq!(row.count.number, fraction("1"));
    assert_eq!(row.new_count.number, fraction("0"));
    assert_eq!(result.ledger.total.prior_gross.number, fraction("120/37"));
    assert_eq!(result.ledger.total.debit.number, fraction("6/37"));
    assert_eq!(result.ledger.total.balance.number, fraction("76/37"));
    c.entering.gross[0].amount.number = fraction("3/37");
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
    let AfterSolvency::Judged(result) = &answer.admission else {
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
    let AfterSolvency::Judged(result) = answer.admission else {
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
    assert_eq!(result.door, Comparison::Empty(Reason::NO_ACTS));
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
    c.entering.gross[0].amount.number = fraction("3/37");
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
    let AfterSolvency::Judged(result) = answer.admission else {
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
    c.entering.gross[0].amount.number = fraction("80/37");
    c.entering.gross[1].amount.number = fraction("3/37");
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
    let profile = &mut next.standing_rules;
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
    for (row, old) in next.entering.gross.iter_mut().zip(["6/37", "3/37"]) {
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
    let Evaluation::Delivered {
        assessment: open,
        schedule: up,
        record: old,
    } = initial.result
    else {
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
    let AfterSolvency::Judged(one) = open.admission else {
        panic!("both funded")
    };
    assert_eq!(one.solution.width, aggregate(&t, "1"));
    assert_eq!(one.solution.rung.number, fraction("0"));
    assert_eq!(old.attempts.len(), 1);
    let Evaluation::Delivered {
        assessment: answer,
        schedule: down,
        record,
    } = following.result
    else {
        panic!("second delivery: {:?}", following.result)
    };
    assert_eq!(down.branch.bytes, b"floor");
    assert_eq!(down.wall.number, fraction("3/37"));
    assert_eq!(down.price.number, fraction("3/37"));
    assert_eq!(record.causes.0, v);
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
    let AfterSolvency::Judged(two) = answer.admission else {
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
    let Evaluation::Delivered {
        assessment: same,
        schedule,
        ..
    } = run(&reversed, wide()).result
    else {
        panic!("reversal must deliver")
    };
    assert_eq!(schedule, down);
    assert_eq!(same.ledger, answer.ledger);
    assert_eq!(same.admission, AfterSolvency::Judged(two));
}

// Declare one domain for every row, including those absent from both lists (´dec:pnacts:declared´).
fn full_profile(c: &mut Causes) {
    let profile = &mut c.standing_rules;
    for (name, columns) in [
        ("Reference", "enthusiasm effort"),
        ("Invitation", "urgency formality"),
        ("Publish", "attachment"),
        ("Owner", "attachment"),
        ("Affinity", "association attraction"),
        ("Join Request", "urgency formality"),
        ("Tag", "relevance confidence"),
        ("Review", "enthusiasm effort"),
        ("Send", "importance"),
        ("Bid", "generosity urgency"),
        ("Participant", "interactivity responsibility"),
        ("Withdraw", ""),
        ("Rescind", ""),
        ("Leave", ""),
        ("De-invite", ""),
        ("Accept", "comfort equity"),
        ("Ratify", "comfort equity"),
    ] {
        let family = key(Key::DECLARATION, name);
        let mut mass = profile.masses[0].clone();
        mass.family.clone_from(&family);
        profile.masses.push(mass);
        for column in columns.split_whitespace() {
            let mut row = profile.coordinates[0].clone();
            row.family.clone_from(&family);
            row.name = key(Key::DECLARATION, column);
            profile.coordinates.push(row);
        }
        profile.families.push(family);
    }
    profile.coordinates.reverse();
    profile.families.reverse();
}

/// Claim: Each declared family gets its own factor by name (´verif:pnset:nineteen´).
/// Evidence: Masses follow the table while the families run backwards and the weights by domain sort differently.
/// Position joins and a shortcut for families without an act both misplace the nineteen distinct factors.
/// ´claim:pnset:evaluate-nineteen´
/// ´test:unit:evaluate-nineteen´
#[test]
fn evaluate_nineteen() -> Result<(), Fault> {
    let mut c = first();
    full_profile(&mut c);
    let p = &mut c.standing_rules;
    let mut expected = Vec::new();
    for (i, row) in p.masses.iter_mut().enumerate() {
        let mut weight = p.weights[0].clone();
        weight.name.bytes = format!("D{i}").into_bytes();
        weight.value.number = Fraction((i + 1).to_string());
        expected.push((row.family.clone(), weight.value.number.clone()));
        row.domain.clone_from(&weight.name);
        p.weights.push(weight);
    }
    p.weights.reverse();
    expected.sort_by(|x, y| x.0.cmp(&y.0));
    let mut a = Account::new(Operation::Evaluate, wide());
    a.open()?;
    let (_, factors) = request::factors(&mut a, &c)?;
    assert_eq!(factors.len(), 19);
    assert_eq!(factors, expected.into_iter().map(|(_, f)| f).collect::<Vec<_>>());
    Ok(())
}

fn contains_value(s: &Support, text: &str) -> Result<(), Fault> {
    let (low, high) = match s {
        Support::Exact(value) => (&value.number, &value.number),
        Support::Range(range) => (&range.lower, &range.upper),
    };
    let mut a = Account::new(Operation::Evaluate, wide());
    let loc = place(Epoch, "Epoch.trial");
    let left = producer::Number::paid(&low.0, &mut a)?;
    let right = producer::Number::paid(&high.0, &mut a)?;
    let expected = producer::Number::paid(text, &mut a)?;
    assert!(!producer::order(loc, &left, &expected, &mut a)?.is_gt(), "{s:?} above {text}");
    assert!(
        !producer::order(loc, &right, &expected, &mut a)?.is_lt(),
        "{s:?} below {text}"
    );
    Ok(())
}

fn invitation(act: &mut Act) {
    act.family = key(Key::DECLARATION, "Invitation");
    act.incidence[0].role = key(Key::ROLE, "T");
    act.incidence[0].position = 1;
    act.incidence.push(Incidence {
        role: key(Key::ROLE, "A"),
        endpoint: key(Key::CHAT, "C"),
        position: 0,
    });
    for (row, name) in act.mandatory.iter_mut().zip(["urgency", "formality"]) {
        row.name = key(Key::DECLARATION, name);
    }
    act.mandatory.reverse();
    let mut relevance = act.mandatory[0].clone();
    relevance.name = key(Key::DECLARATION, "relevance");
    relevance.value.number = fraction("0");
    act.contextual.push(relevance);
}

// The seller A answers the Bid d of B with the Accept e, and B completes the sale with the Ratify f, all in one epoch.
fn handshake() -> Causes {
    use crate::epoch::values::Settlement;
    let mut c = first();
    full_profile(&mut c);
    let mut bid = c.entering.current.pop().unwrap();
    bid.identity = key(Key::ACT, "d");
    invitation(&mut bid);
    bid.family = key(Key::DECLARATION, "Bid");
    bid.contextual.clear();
    for (row, name) in bid.mandatory.iter_mut().zip(["generosity", "urgency"]) {
        row.name = key(Key::DECLARATION, name);
    }
    bid.target = key(Key::OFFER, "O");
    bid.incidence[0].endpoint.clone_from(&bid.target);
    let item = key(Key::ITEM, "I");
    bid.incidence[1].endpoint.clone_from(&item);
    let mut accept = opinion(&c, "e", "PB", "1/4", "1/4");
    let mut ratify = opinion(&c, "f", "PA", "1", "1");
    ratify.author.clone_from(&bid.author);
    ratify.source.clone_from(&bid.author);
    let row = Settlement {
        accept: accept.identity.clone(),
        ratify: ratify.identity.clone(),
        seller: accept.author.clone(),
        buyer: bid.author.clone(),
        item,
        boundary: c.frame.current.clone(),
    };
    accept.target.clone_from(&row.buyer);
    ratify.target.clone_from(&row.seller);
    for (act, family) in [(&mut accept, "Accept"), (&mut ratify, "Ratify")] {
        act.family = key(Key::DECLARATION, family);
        for (row, name) in act.mandatory.iter_mut().zip(["comfort", "equity"]) {
            row.name = key(Key::DECLARATION, name);
        }
        act.incidence[0].endpoint.clone_from(&act.target);
        act.act_references.push(bid.identity.clone());
    }
    ratify.act_references.push(row.accept.clone());
    c.entering.current.extend([bid, accept, ratify]);
    c.entering.new_settlements.push(row);
    c
}

/// Claim: All six kinds of either event precede a repeated act (´tab:pntrade:tests´).
/// Evidence: Each wrong key competes with the same repeated registration and the first row of the other list.
/// ´claim:pntrade:evaluate-event-kinds´
/// ´test:unit:evaluate-event-kinds´
#[test]
fn evaluate_event_kinds() {
    let mut c = handshake();
    let repeated = c.entering.current[0].clone();
    c.entering.current.push(repeated);
    for old in [false, true] {
        for field in ["accept", "ratify", "item", "seller", "buyer", "boundary"] {
            let mut sample = c.clone();
            let list = if old {
                &mut sample.entering.persistent_settlements
            } else {
                &mut sample.entering.new_settlements
            };
            let mut wrong = c.entering.new_settlements[0].clone();
            match field {
                "accept" => wrong.accept.tag = Key::PROFILE,
                "ratify" => wrong.ratify.tag = Key::PROFILE,
                "item" => wrong.item.tag = Key::PROFILE,
                "seller" => wrong.seller.tag = Key::PROFILE,
                "buyer" => wrong.buyer.tag = Key::PROFILE,
                _ => wrong.boundary.tag = Key::PROFILE,
            }
            list.push(wrong);
            let fault = invalid(&sample);
            assert_eq!(fault.reason.code(), "kind");
            let name = if old { "persistent" } else { "new" };
            assert_eq!(fault.place.field, format!("entering.{name}_settlements.{field}"));
        }
    }
}

/// Claim: Repeated Accept and Ratify keys are independent within and across lists (´tab:pntrade:tests´).
/// Evidence: Changing one key leaves the other repeated. A cross-list collision always belongs to the new row and shows
/// the persistent position first, even if it is the larger. A Ratify repeated in one list comes before an Accept in both.
/// ´claim:pntrade:evaluate-event-duplicates´
/// ´test:unit:evaluate-event-duplicates´
#[test]
fn evaluate_event_duplicates() {
    let mut c = handshake();
    for (old, new) in [(true, false), (false, true), (true, true)] {
        for accept in [true, false] {
            let mut sample = c.clone();
            let e = &mut sample.entering;
            let mut row = e.new_settlements[0].clone();
            if !new {
                e.persistent_settlements.append(&mut e.new_settlements);
            }
            if accept {
                row.ratify = key(Key::ACT, "x");
            } else {
                row.accept = key(Key::ACT, "x");
            }
            if old {
                e.persistent_settlements.push(row);
            } else {
                e.new_settlements.push(row);
            }
            let fault = invalid(&sample);
            assert_eq!(fault.reason.code(), "duplicate");
            let list = if new { "new" } else { "persistent" };
            let field = if accept { "accept" } else { "ratify" };
            assert_eq!(fault.place.field, format!("entering.{list}_settlements.{field}"));
        }
    }
    let e = &mut c.entering;
    let row = e.new_settlements[0].clone();
    let mut other = row.clone();
    other.accept = key(Key::ACT, "x");
    other.ratify = key(Key::ACT, "y");
    e.persistent_settlements.extend([other, row.clone()]);
    let fault = invalid(&c);
    assert_eq!(fault.place.field, "entering.new_settlements.accept");
    assert_eq!(fault.witness.unwrap().shown, Shown::Positions(1, 0));
    let mut reply = row;
    reply.accept = key(Key::ACT, "z");
    c.entering.new_settlements.push(reply);
    let fault = invalid(&c);
    assert_eq!(fault.place.field, "entering.new_settlements.ratify");
    assert_eq!(fault.witness.unwrap().shown, Shown::Positions(0, 1));
}

/// Claim: Either list can route a prior Accept and only its recorded reply (´alg:pntrade:later´).
/// Evidence: A second Ratify has a smaller key. Replacing the event changes both replies while the Accept still travels.
/// ´claim:pntrade:evaluate-event-search´
/// ´test:unit:evaluate-event-search´
#[test]
fn evaluate_event_search() -> Result<(), Fault> {
    let mut c = handshake();
    let mut other = c.entering.current[4].clone();
    other.identity = key(Key::ACT, "c");
    c.entering.current.push(other);
    let mut a = Account::new(Operation::Evaluate, wide());
    a.open()?;
    for old in [false, true] {
        let mut sample = c.clone();
        let e = &mut sample.entering;
        if old {
            e.persistent_settlements.append(&mut e.new_settlements);
        }
        let mut acts = e.current.split_off(3);
        if old {
            e.prior.append(&mut acts);
        } else {
            e.prior.push(acts.remove(0));
            e.current.extend(acts);
        }
        for chosen in ["c", "f"] {
            let e = &mut sample.entering;
            let row = if old {
                &mut e.persistent_settlements[0]
            } else {
                &mut e.new_settlements[0]
            };
            row.ratify = key(Key::ACT, chosen);
            let sales = request::event_keys(&mut a, &sample)?;
            let accept = &sample.entering.prior[0];
            assert_eq!(accounts::sale_recipient(&mut a, &sales, accept, true)?, key(Key::ACTOR, "B"));
            let replies = if old {
                &sample.entering.prior[1..]
            } else {
                &sample.entering.current[3..]
            };
            for act in replies {
                let expected = if act.identity == key(Key::ACT, chosen) { "A" } else { "B" };
                assert_eq!(
                    accounts::sale_recipient(&mut a, &sales, act, false)?,
                    key(Key::ACTOR, expected)
                );
            }
        }
    }
    Ok(())
}

fn checked_events(c: &Causes) -> Result<(), Fault> {
    let mut a = Account::new(Operation::Evaluate, wide());
    prepare(&mut a, c).map(drop)
}

/// Claim: The shared Bid need not be the first reference of either act (´conv:pntrade:links´).
/// Evidence: A second Bid names another Item. Losing just one shared reference rules out only its own Item.
/// ´claim:pntrade:evaluate-links´
/// ´test:unit:evaluate-links´
#[test]
fn evaluate_links() {
    let mut c = handshake();
    let mut other = c.entering.current[2].clone();
    other.identity = key(Key::ACT, "g");
    other.incidence[1].endpoint = key(Key::ITEM, "J");
    for act in &mut c.entering.current[3..] {
        act.act_references.insert(0, other.identity.clone());
    }
    c.entering.current.push(other);
    checked_events(&c).unwrap();
    c.entering.new_settlements[0].item = key(Key::ITEM, "J");
    checked_events(&c).unwrap();
    c.entering.current[4].act_references.remove(0);
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "bid");
    assert_eq!(fault.place.field, "entering.new_settlements.item");
    c.entering.current[4].act_references.pop();
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "missing");
    assert_eq!(fault.place.field, "entering.current.act_references");
}

/// Claim: A new event can have a Ratify of an earlier epoch, which completes only now (´alg:pnsecond:completion´).
/// Evidence: The sale passes. Without the Accept among its references the Ratify is named in its own list. Taking the
/// list from the event would name another act there, or none (´tab:pntrade:tests´).
/// ´claim:pntrade:evaluate-late-ratify´
/// ´test:unit:evaluate-late-ratify´
#[test]
fn evaluate_late_ratify() {
    let mut c = handshake();
    let mut ratify = c.entering.current.pop().unwrap();
    for row in &mut ratify.mandatory {
        row.value.vintage = key(Key::BOUNDARY, "past");
    }
    c.entering.prior.push(ratify);
    let funds = &c.entering.gross[0];
    let mut debit = funds.amount.clone();
    debit.number = fraction("3/37");
    c.entering.prior_amounts.push(PriorAmounts {
        actor: funds.actor.clone(),
        gross: funds.amount.clone(),
        debit,
    });
    checked_events(&c).unwrap();
    c.entering.prior[0].act_references.pop();
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "missing");
    assert_eq!(fault.place.field, "entering.prior.act_references");
    assert_eq!(fault.place.row, Some(0));
    assert_eq!(fault.witness.unwrap().shown, Shown::One(Operand::Key(key(Key::ACT, "e"))));
}

/// Claim: The list boundary precedes completion and follows both parties (´tab:pntrade:tests´).
/// Evidence: Moving the same row changes its place. A persistent event of now shows its boundary alone, and with an earlier
/// one the completion of its Ratify stands before it. An act of another family comes before both parties and dates.
/// ´claim:pntrade:evaluate-event-order´
/// ´test:unit:evaluate-event-order´
#[test]
fn evaluate_event_order() {
    let mut c = handshake();
    let mut row = c.entering.new_settlements.pop().unwrap();
    std::mem::swap(&mut row.seller, &mut row.buyer);
    c.entering.persistent_settlements.push(row);
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "party");
    assert_eq!(fault.place.field, "entering.persistent_settlements.seller");
    let row = &mut c.entering.persistent_settlements[0];
    std::mem::swap(&mut row.seller, &mut row.buyer);
    let now = Operand::Key(c.frame.current.clone());
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "boundary");
    assert_eq!(fault.witness.unwrap().shown, Shown::One(now.clone()));
    let before = key(Key::BOUNDARY, "old");
    c.entering.persistent_settlements[0].boundary.clone_from(&before);
    let fault = checked_events(&c).unwrap_err();
    assert_eq!(fault.reason.code(), "boundary");
    assert_eq!(
        fault.witness.unwrap().shown,
        Shown::Both {
            expected: Some(now),
            actual: Some(Operand::Key(before)),
        }
    );
    c.entering.persistent_settlements[0].ratify = c.entering.current[2].identity.clone();
    assert_eq!(checked_events(&c).unwrap_err().reason.code(), "family");
}

// The first epoch of (´ex:pntrade:wait´), where nobody has ratified the Accept yet.
fn pending() -> Causes {
    let mut c = handshake();
    c.entering.new_settlements.clear();
    c.entering.current.pop();
    c.entering.gross[1].amount.number = fraction("43/37");
    c
}

// The second epoch of (´ex:pntrade:reply´). B writes the Ratifies f and g, and the event names f.
fn gross(t: &Causes) -> Causes {
    let mut v = second(t);
    let now = &v.frame.current;
    let present = &mut v.present;
    let PriceForm::Supplied(price) = &mut present.price else {
        panic!("supplied price")
    };
    price.number = fraction("3/37");
    present.wall.number = fraction("3/37");
    for row in &mut v.entering.prior[3].mandatory {
        row.value.boundary.clone_from(now);
    }
    let sample = handshake();
    let mut row = sample.entering.new_settlements[0].clone();
    row.boundary.clone_from(now);
    v.entering.new_settlements.push(row);
    v.entering.current.clear();
    for (id, number) in [("f", "1"), ("g", "1/2")] {
        let mut reply = sample.entering.current[4].clone();
        reply.identity = key(Key::ACT, id);
        reply.completion = Completion::Complete(now.clone());
        for column in &mut reply.mandatory {
            column.value.number = fraction(number);
            column.value.boundary.clone_from(now);
            column.value.vintage.clone_from(now);
        }
        v.entering.current.push(reply);
    }
    v.entering.prior_amounts[1].debit.number = fraction("6/37");
    for (row, gross) in v.entering.gross.iter_mut().zip(["160/37", "43/37"]) {
        row.amount.number = fraction(gross);
    }
    v
}

/// Claim: A prior Accept changes direction once without another charge (´ex:pntrade:reply´).
/// Evidence: The two whole calls distinguish waiting from completion. The individual cells disambiguate exchanges
/// and the two independent standings expose a wrong weight even with the right recipient (´calc:pntrade:reply´).
/// ´claim:pntrade:evaluate-sale´
/// ´test:unit:evaluate-sale´
#[test]
fn evaluate_sale() -> Result<(), Fault> {
    let t = pending();
    let v = gross(&t);
    for (input, charge, price, recipients, standings) in [
        (&t, "12/37", "3/37", "ABBA", ["1/2", "1"]),
        (&v, "6/37", "33/370", "ABBBAB", ["523/726", "173/183"]),
    ] {
        let reply = run(input, wide());
        let Evaluation::Delivered {
            assessment: answer,
            schedule: next,
            record,
        } = reply.result
        else {
            panic!("sale: {:?}", reply.result)
        };
        assert_eq!(&record.causes.0, input);
        assert_eq!(answer.ledger.total.charge.number, fraction(charge));
        assert_eq!(next.price.number, fraction(price));
        let AfterSolvency::Judged(judged) = answer.admission else {
            panic!("funded")
        };
        let solution = judged.solution;
        assert_eq!(solution.cells.len(), recipients.len());
        for (cell, actor) in solution.cells.iter().zip(recipients.as_bytes()) {
            assert_eq!(cell.recipient.bytes, [*actor]);
        }
        for (row, value) in solution.standing.iter().zip(standings) {
            contains_value(&row.reduced, value)?;
            contains_value(&row.full, value)?;
        }
    }
    Ok(())
}

/// Claim: A nonpositive coordinate stops only its own cell (´tab:pntrade:variants´).
/// Evidence: The waiting cell moves when its event arrives. With either sign changed, the opposite act still travels.
/// ´claim:pntrade:evaluate-sale-signs´
/// ´test:unit:evaluate-sale-signs´
#[test]
fn evaluate_sale_signs() -> Result<(), Fault> {
    let v = gross(&pending());
    for (side, expected) in [(0, "AAB"), (1, "BBB"), (2, "BBA")] {
        for column in 0..2 {
            let mut c = v.clone();
            match side {
                0 => c.entering.prior[3].mandatory[column].value.number = fraction("-1/4"),
                1 => c.entering.current[0].mandatory[column].value.number = fraction("0"),
                _ => c.entering.new_settlements[0].ratify = key(Key::ACT, "g"),
            }
            let frozen = books(&c)?.frozen.unwrap();
            for (cell, actor) in frozen.cells[3..].iter().zip(expected.as_bytes()) {
                assert_eq!(cell.recipient.bytes, [*actor]);
            }
        }
    }
    Ok(())
}

/// Claim: An Accept can wait for somebody without an anchor (´conv:pntrade:complete´).
/// Evidence: The Bid of this person never completed, so the Accept names none and the person stands nowhere else
/// (´alg:pnfirst:coverage´). Asking for the anchor of every target would refuse the epoch, and the target for a recipient
/// would take the cell from its author.
/// ´claim:pntrade:evaluate-stranger´
/// ´test:unit:evaluate-stranger´
#[test]
fn evaluate_stranger() -> Result<(), Fault> {
    let mut c = pending();
    let accept = &mut c.entering.current[3];
    accept.act_references.clear();
    accept.target = key(Key::ACTOR, "C");
    accept.incidence[0].endpoint.clone_from(&accept.target);
    let frozen = books(&c)?.frozen.unwrap();
    assert_eq!(frozen.cells[3].acts, [key(Key::ACT, "e")]);
    assert_eq!(frozen.cells[3].recipient, key(Key::ACTOR, "A"));
    Ok(())
}

/// Claim: Both sale rows are required before the first sale (´dec:pnacts:declared´).
/// Evidence: Removing both last rows isolates the old declaration. Removing only masses leaves all clips present.
/// ´claim:pntrade:evaluate-sale-profile´
/// ´test:unit:evaluate-sale-profile´
#[test]
fn evaluate_sale_profile() {
    let c = pending();
    let mut missing = c.clone();
    let p = &mut missing.standing_rules;
    p.masses.truncate(17);
    p.families.drain(..2);
    p.coordinates.drain(..4);
    missing.entering.current.pop();
    assert_eq!(invalid(&missing).place.field, "standing_rules.families[Accept]");
    let mut unpriced = c;
    unpriced.standing_rules.masses.truncate(17);
    assert_eq!(invalid(&unpriced).place.field, "standing_rules.masses[Accept]");
}
