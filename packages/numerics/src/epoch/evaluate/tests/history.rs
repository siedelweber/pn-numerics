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
    a.open()?;
    let subject = request::prepared(&mut a, c, false)?;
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
    a.open()?;
    let subject = request::prepared(&mut a, c, false)?;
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
