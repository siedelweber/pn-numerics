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
