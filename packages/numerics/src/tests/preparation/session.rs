//! Direct controls for the prepared scalar session's retained accounting.
//! (´tab:pnprep:projected-tests´)

use super::{activation_policy, activation_request};
use crate::preparation::activation::{Quantity, sharing::Session};

/// Claim: Prepared activation charges setup once, reuses only identical retained evidence with lookup Work, preserves the prefix across passes and cannot refund spent Work by narrowing a cap.
/// ´claim:pnprep:prepared-session-accounting´
/// ´test:crate:prepared-session-accounting´
#[test]
fn prepared_session_accounting() {
    let p = activation_policy();
    let input = activation_request("1", Quantity::Responsive);
    let mut fresh = Session::new(&p, "1/400").unwrap();
    let fresh_index = fresh.evaluate(&input).unwrap();
    let fresh_evidence = fresh.evidence(fresh_index).unwrap().clone();
    let mut fresh_replay = Session::from_evidence(&p, "1/400", fresh.premises()).unwrap();
    fresh_replay.replay(&fresh_evidence).unwrap();

    let mut prepared = Session::prepared(&p, "1/400", None).unwrap();
    let setup = prepared.setup_work();
    assert!(setup > 0);
    assert!(prepared.work() >= setup);
    let index = prepared.evaluate(&input).unwrap();
    let evidence = prepared.evidence(index).unwrap().clone();
    let once = prepared.work();
    let setup_after_first = prepared.setup_work();
    assert!(once >= setup);
    let again = prepared.evaluate(&input).unwrap();
    assert_eq!(again, index);
    assert!(prepared.work() > once);
    let lookup = prepared.work() - once;
    assert_eq!(prepared.setup_work(), setup_after_first);
    let mut replay = Session::from_evidence(&p, "1/400", prepared.premises()).unwrap();
    replay.replay(&evidence).unwrap();
    let mut changed = evidence.clone();
    changed.primitive.evidence.attachment = None;
    assert!(
        Session::from_evidence(&p, "1/400", prepared.premises())
            .unwrap()
            .replay(&changed)
            .is_err()
    );
    let mut prepared_replay = Session::prepared(&p, "1/400", Some(prepared.premises())).unwrap();
    prepared_replay.replay(&evidence).unwrap();
    prepared_replay.replay(&evidence).unwrap();
    assert!(prepared_replay.replay(&changed).is_err());

    let before_pass = prepared.work();
    prepared.begin_pass().unwrap();
    assert_eq!(prepared.work(), before_pass);
    assert!(prepared.evidence(index).is_none());
    let next = prepared.evaluate(&input).unwrap();
    assert!(prepared.work() - before_pass > lookup);
    assert_eq!(prepared.setup_work(), setup_after_first);
    assert_eq!(next, 0);
    let spent = prepared.work();
    prepared.cap_remaining(0).unwrap();
    assert_eq!(prepared.work(), spent);
    assert!(prepared.evaluate(&input).is_err());

    for (remaining, completes) in [(lookup - 1, false), (lookup, true)] {
        let mut receiver = Session::prepared(&p, "1/400", None).unwrap();
        receiver.evaluate(&input).unwrap();
        receiver.cap_remaining(remaining).unwrap();
        assert_eq!(receiver.evaluate(&input).is_ok(), completes);
    }
}
