//! Frozen real-base projection of the source solve control.
//! Source: `packages/epoch/tests/solve.rs` at 69badaa8, blob 9a49cb6ddf50bd8801711a5df0e49bcb4b445a63, AGPL-3.0-only.
//! (´tab:pnmap:additional-controls´)

use super::fixtures;
use crate::{
    evidence::{legacy_input::BaseScore, primitive::Node},
    legacy::bound::{BoundProcedure, ProcedureError},
    preparation::real_base,
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

/// Claim: Exact entries retain their frozen value; a held entry keeps its original association and replay binds to its rebuilt query.
/// Changed attachments and absent or exact replay entries refuse.
/// A dropped root, a trusted attachment or an invented entry fails this test.
/// (´tab:pnmap:additional-controls´)
/// ´claim:pnmap:real-base´
/// ´test:crate:real-base´
#[test]
fn real_base() {
    let state = fixtures::case("anchor-held");
    let procedure = fixtures::proof_procedure(&state);
    let bound = BoundProcedure::new(&state, procedure, Limits::default()).unwrap();
    let before = state.view().clone();
    let exact = real_base::evaluate(&bound, "buyer", "buyer", None).unwrap();
    assert_eq!(exact.original.score, BaseScore::Exact("2".into()));
    assert!(exact.primitive.is_none());
    let held = real_base::evaluate(&bound, "seller", "buyer", None).unwrap();
    assert_eq!(held.original, before.base.rows["seller"]["buyer"]);
    let record = held.primitive.as_ref().unwrap();
    assert_eq!(record.query.coordinates, []);
    assert_eq!(record.query.target, 5);
    assert_eq!(
        record.query.nodes,
        [
            Node::Rational("0".into()),
            Node::Rational("1/2".into()),
            Node::SquareRoot(1),
            Node::Rational("1".into()),
            Node::Multiply(2, 3),
            Node::Add(0, 4),
        ]
    );
    let attachment = record.evidence.attachment.as_ref().unwrap();
    let replayed = real_base::replay(&bound, "seller", "buyer", attachment, None).unwrap();
    assert_eq!(replayed.original, held.original);
    assert_eq!(replayed.primitive.unwrap().evidence.bounds, record.evidence.bounds);
    for index in [1, 3] {
        let mut changed_query = record.query.clone();
        changed_query.nodes[index] = Node::Rational("2".into());
        let changed = crate::preparation::evaluate(bound.inputs().1, &changed_query, None).unwrap();
        assert!(real_base::replay(&bound, "seller", "buyer", changed.attachment.as_ref().unwrap(), None).is_err());
    }
    assert_eq!(
        real_base::replay(&bound, "buyer", "buyer", attachment, None),
        Err(ProcedureError::BaseEntry)
    );
    assert_eq!(
        real_base::evaluate(&bound, "absent", "buyer", None),
        Err(ProcedureError::BaseEntry)
    );
    assert_eq!(state.view(), &before);
    let mut two = state.clone();
    let BaseScore::Held { exact_part, terms } =
        &mut two.view.base.rows.get_mut("seller").unwrap().get_mut("buyer").unwrap().score
    else {
        panic!("held fixture changed kind");
    };
    let mut second = terms[0].clone();
    *exact_part = "1/5".into();
    (terms[0].radicand, terms[0].domain_factor) = ("1/4".into(), "2".into());
    (second.radicand, second.domain_factor) = ("1/9".into(), "3".into());
    terms.push(second);
    let bound = BoundProcedure::new(&two, fixtures::proof_procedure(&two), Limits::default()).unwrap();
    let record = real_base::evaluate(&bound, "seller", "buyer", None)
        .unwrap()
        .primitive
        .unwrap();
    assert_eq!(
        record.query.nodes[6..],
        [
            Node::Rational("1/9".into()),
            Node::SquareRoot(6),
            Node::Rational("3".into()),
            Node::Multiply(7, 8),
            Node::Add(5, 9)
        ]
    );
    assert_eq!(record.query.target, 10);
    let bounds = record.evidence.bounds.unwrap();
    let mut budget = Budget::new(Limits::default()).unwrap();
    let sum = Rational::parse("11/5", &mut budget).unwrap();
    assert!(!bounds.lower().compare(&sum, &mut budget).unwrap().is_gt());
    assert!(!bounds.upper().compare(&sum, &mut budget).unwrap().is_lt());
}
