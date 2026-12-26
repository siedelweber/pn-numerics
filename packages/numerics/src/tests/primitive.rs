//! Source primitive controls and independent small-integer oracles.
//! (´tab:pnextract:source´)

use crate::backend::{Error, evaluate, preflight, replay};
use crate::evidence::primitive::{EnclosurePolicy, Goal, Node, Outcome, Query, Range, Schema};
use crate::evidence::procedure::{Precision, Primitive, Procedure};
use nrz_cas::{enclosure::RefinementPolicy, limits::Limits};
use std::collections::BTreeSet;

fn procedure() -> Procedure {
    let limits = Limits {
        work: 20_000_000,
        ..Limits::default()
    };
    Procedure {
        backend: "nrz-cas".into(),
        primitives: BTreeSet::from([
            Primitive::Rational,
            Primitive::Root,
            Primitive::Logarithm,
            Primitive::Exponential,
            Primitive::Sigmoid,
            Primitive::Tanh,
            Primitive::Power,
            Primitive::SmoothDerivative,
            Primitive::ClampGeneralized,
        ]),
        precision: Precision::AbsoluteWidthBits(vec![4]),
        maximum_work: limits.work,
        maximum_iterations: 2,
        enclosure: Some(EnclosurePolicy {
            store: limits.clone(),
            operation: limits,
            refinement: RefinementPolicy {
                version: 1,
                precision: 4,
                grid_ceiling: 96,
                rounds: 2,
                reduction_ceiling: 4,
                term_ceiling: 64,
                checking_work: 1_000_000,
            },
        }),
    }
}

fn query(nodes: Vec<Node>) -> Query {
    Query {
        target: nodes.len() - 1,
        nodes,
        coordinates: Vec::new(),
        goal: Goal::Width,
    }
}
pub(super) fn range(a: &str, b: &str) -> Range {
    Range {
        lower: a.into(),
        upper: b.into(),
    }
}

// Independent small-integer oracle. No nrz numbers, producer, interval or checker calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Q(pub(super) i128, pub(super) i128);
impl Q {
    pub(super) fn new(n: i128, d: i128) -> Self {
        assert_ne!(d, 0);
        let (mut a, mut b) = (n.abs(), d.abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Self(n / a * d.signum(), d.abs() / a)
    }
    pub(super) fn parse(s: &str) -> Self {
        let (n, d) = s.split_once('/').unwrap_or((s, "1"));
        Self::new(n.parse().unwrap(), d.parse().unwrap())
    }
    pub(super) fn add(self, b: Self) -> Self {
        Self::new(self.0 * b.1 + b.0 * self.1, self.1 * b.1)
    }
    pub(super) fn neg(self) -> Self {
        Self(-self.0, self.1)
    }
    pub(super) fn mul(self, b: Self) -> Self {
        Self::new(self.0 * b.0, self.1 * b.1)
    }
    pub(super) fn div(self, b: Self) -> Self {
        Self::new(self.0 * b.1, self.1 * b.0)
    }
    fn pow(self, n: u32) -> Self {
        Self::new(self.0.pow(n), self.1.pow(n))
    }
    pub(super) fn le(self, b: Self) -> bool {
        self.0 * b.1 <= b.0 * self.1
    }
    fn grid(self, upper: bool) -> Self {
        self.round(6, upper)
    }
    pub(super) fn round(self, bits: u32, upper: bool) -> Self {
        let scale = 1_i128 << bits;
        let n = self.0 * scale;
        Self::new(n.div_euclid(self.1) + i128::from(upper && n.rem_euclid(self.1) != 0), scale)
    }
}
pub(super) fn endpoints(result: &crate::evidence::primitive::PrimitiveEvidence) -> (Q, Q) {
    let bounds = text_bounds(result);
    (Q::parse(&bounds.lower), Q::parse(&bounds.upper))
}
fn text_bounds(result: &crate::evidence::primitive::PrimitiveEvidence) -> Range {
    let bounds = result.bounds.as_ref().unwrap();
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    range(
        &bounds.lower().exact_string(&mut budget).unwrap(),
        &bounds.upper().exact_string(&mut budget).unwrap(),
    )
}
fn checked(input: &Query) -> crate::evidence::primitive::PrimitiveEvidence {
    let result = evaluate(&procedure(), input, None).unwrap();
    assert!(
        matches!(result.outcome, Outcome::Bound | Outcome::Indecisive(_)),
        "{input:?}: {result:?}"
    );
    let replayed = replay(&procedure(), input, result.attachment.as_ref().unwrap(), None).unwrap();
    assert_eq!(result.bounds, replayed.bounds);
    assert_eq!(result.outcome, replayed.outcome);
    result
}
fn oracle_contains(input: &Query, lower: Q, upper: Q) {
    let (a, b) = endpoints(&checked(input));
    assert!(
        lower.grid(false).le(a) && b.le(upper.grid(true)),
        "{lower:?} <= {a:?} <= {b:?} <= {upper:?}"
    );
}
fn contains_oracle(input: &Query, lower: Q, upper: Q) {
    let (a, b) = endpoints(&checked(input));
    assert!(
        a.le(lower) && lower.le(upper) && upper.le(b),
        "{a:?} <= {lower:?} <= {upper:?} <= {b:?}"
    );
}

// Directed integer rounding on a fixed grid bounds every product in the
// independent binomial oracle; it shares no analytic series with the backend.
fn rounded_power(mut base: Q, mut exponent: u32, upper: bool) -> Q {
    let mut result = Q(1, 1);
    while exponent != 0 {
        if exponent % 2 == 1 {
            result = result.mul(base).round(32, upper);
        }
        exponent /= 2;
        if exponent != 0 {
            base = base.mul(base).round(32, upper);
        }
    }
    result
}

pub(super) fn tight_exp(x: Q) -> (Q, Q) {
    let one = Q(1, 1);
    if x.0 < 0 {
        let (a, b) = tight_exp(x.neg());
        return (one.div(b), one.div(a));
    }
    let h = x.div(Q(4096, 1));
    (
        rounded_power(one.add(h), 4096, false),
        one.div(rounded_power(one.add(h.neg()), 4096, false)),
    )
}

pub(super) fn tight_log(x: Q) -> (Q, Q) {
    if x.le(Q(1, 1)) {
        if x == Q(1, 1) {
            return (Q(0, 1), Q(0, 1));
        }
        let (a, b) = tight_log(Q(1, 1).div(x));
        return (b.neg(), a.neg());
    }
    let h = x.add(Q(-1, 1)).div(Q(4096, 1));
    let (mut lower, mut upper) = (Q(0, 1), Q(0, 1));
    for i in 0..4096 {
        lower = lower.add(h.div(Q(1, 1).add(h.mul(Q(i + 1, 1)))).round(32, false));
        upper = upper.add(h.div(Q(1, 1).add(h.mul(Q(i, 1)))).round(32, true));
    }
    (lower, upper)
}
fn exp_bracket(x: Q) -> (Q, Q) {
    let one = Q(1, 1);
    if x.0 < 0 {
        let (a, b) = exp_bracket(x.neg());
        return (one.div(b), one.div(a));
    }
    let h = x.div(Q(4, 1));
    (one.add(h).pow(4), one.div(one.add(h.neg()).pow(4)))
}
fn log_bracket(x: Q) -> (Q, Q) {
    if x.le(Q(1, 1)) {
        if x == Q(1, 1) {
            return (Q(0, 1), Q(0, 1));
        }
        let (a, b) = log_bracket(Q(1, 1).div(x));
        return (b.neg(), a.neg());
    }
    let h = x.add(Q(-1, 1)).div(Q(8, 1));
    let (mut lower, mut upper) = (Q(0, 1), Q(0, 1));
    for i in 0..8 {
        lower = lower.add(h.div(Q(1, 1).add(h.mul(Q(i + 1, 1)))));
        upper = upper.add(h.div(Q(1, 1).add(h.mul(Q(i, 1)))));
    }
    (lower, upper)
}

/// Claim: Shuffled exact inputs exercise roots and all analytic primitive adapters against independent integer squaring, cubing, integral logarithm and binomial exponential brackets, with fresh expected-scope replay; these finite checks support the admitted subset and assert no solver result.
/// Source provenance: ´´claim:numerics:primitive-bounds-agree-with-independent-oracles´´; ´´test:integration:primitive-oracles´´.
/// ´claim:pnextract:primitive-oracles´
/// ´test:crate:primitive-oracles´
#[test]
fn primitive_oracles() {
    for text in ["2", "0", "1/4", "9", "1", "1/1024"] {
        let input = query(vec![Node::Rational(text.into()), Node::SquareRoot(0)]);
        let (a, b) = endpoints(&checked(&input));
        let x = Q::parse(text);
        assert!(a.pow(2).le(x) && x.le(b.pow(2)));
    }
    for text in ["2", "1/2", "1", "3/2"] {
        let (a, b) = log_bracket(Q::parse(text));
        oracle_contains(&query(vec![Node::Rational(text.into()), Node::Logarithm(0)]), a, b);
        let (a, b) = tight_log(Q::parse(text));
        contains_oracle(&query(vec![Node::Rational(text.into()), Node::Logarithm(0)]), a, b);
    }
    for text in ["1/2", "-1/4", "0", "-1/2", "1/4"] {
        let x = Q::parse(text);
        let (a, b) = exp_bracket(x);
        oracle_contains(&query(vec![Node::Rational(text.into()), Node::Exponential(0)]), a, b);
        let (tight_a, tight_b) = tight_exp(x);
        contains_oracle(
            &query(vec![Node::Rational(text.into()), Node::Exponential(0)]),
            tight_a,
            tight_b,
        );
        let one = Q(1, 1);
        oracle_contains(
            &query(vec![Node::Rational(text.into()), Node::Sigmoid(0)]),
            a.div(one.add(a)),
            b.div(one.add(b)),
        );
        contains_oracle(
            &query(vec![Node::Rational(text.into()), Node::Sigmoid(0)]),
            tight_a.div(one.add(tight_a)),
            tight_b.div(one.add(tight_b)),
        );
        let (a, b) = exp_bracket(x.mul(Q(2, 1)));
        oracle_contains(
            &query(vec![Node::Rational(text.into()), Node::Tanh(0)]),
            a.add(Q(-1, 1)).div(a.add(one)),
            b.add(Q(-1, 1)).div(b.add(one)),
        );
        let (a, b) = tight_exp(x.mul(Q(2, 1)));
        contains_oracle(
            &query(vec![Node::Rational(text.into()), Node::Tanh(0)]),
            a.add(Q(-1, 1)).div(a.add(one)),
            b.add(Q(-1, 1)).div(b.add(one)),
        );
    }
    for text in ["2", "1/2", "8", "1/8"] {
        let (a, b) = endpoints(&checked(&query(vec![
            Node::Rational(text.into()),
            Node::PositivePower(0, "1/3".into()),
        ])));
        assert!(a.pow(3).le(Q::parse(text)) && Q::parse(text).le(b.pow(3)));
    }
}

/// Claim: Full-box polynomial derivatives and four wall placements retain exact branch bounds and generalized slopes, while a zero-root derivative and a smooth derivative across a kink refuse without a mathematical verdict.
/// Source provenance: ´´claim:numerics:primitive-domains-keep-generalized-slopes-distinct´´; ´´test:integration:primitive-domains´´.
/// ´claim:pnextract:primitive-domains´
/// ´test:crate:primitive-domains´
#[test]
fn primitive_domains() {
    let mut derivative = query(vec![Node::Coordinate(0), Node::Multiply(0, 0), Node::Derivative(1, 0)]);
    derivative.coordinates = vec![range("-2", "3")];
    assert_eq!(text_bounds(&checked(&derivative)), range("-4", "6"));
    for (a, b, value, slope) in [
        ("-2", "-1", range("0", "0"), range("0", "0")),
        ("1", "2", range("1", "2"), range("1", "1")),
        ("-1", "0", range("0", "0"), range("0", "1")),
        ("-1", "1", range("0", "1"), range("0", "1")),
    ] {
        let mut input = query(vec![Node::Coordinate(0), Node::Rational("0".into()), Node::Clamp(0, 1)]);
        input.coordinates = vec![range(a, b)];
        assert_eq!(text_bounds(&checked(&input)), value);
        input.nodes.push(Node::GeneralizedDerivative(2, 0));
        input.target = 3;
        assert_eq!(text_bounds(&checked(&input)), slope);
        if a == "-1" && b == "1" {
            input.nodes[3] = Node::Derivative(2, 0);
            let refused = evaluate(&procedure(), &input, None);
            assert!(refused.is_err() || refused.unwrap().outcome == Outcome::Unsupported);
        }
    }
    derivative.nodes = vec![Node::Coordinate(0), Node::SquareRoot(0), Node::Derivative(1, 0)];
    derivative.coordinates = vec![range("0", "1")];
    assert!(evaluate(&procedure(), &derivative, None).is_err());
    for input in [
        query(vec![Node::Rational("-1".into()), Node::SquareRoot(0)]),
        query(vec![Node::Rational("0".into()), Node::Logarithm(0)]),
        query(vec![Node::Rational("0".into()), Node::PositivePower(0, "0".into())]),
        query(vec![
            Node::Rational("1".into()),
            Node::Rational("0".into()),
            Node::Divide(0, 1),
        ]),
    ] {
        let refused = evaluate(&procedure(), &input, None);
        assert!(refused.is_err() || refused.unwrap().outcome == Outcome::Unsupported);
    }
}

/// Claim: The primitive boundary preserves original comparison outcomes, distinguishes width-only bounds and interruption, refuses altered certificates and scopes, and admits no unknown schema or held composition through a backend name.
/// Source provenance: ´´claim:numerics:primitive-replay-binds-scope-and-outcome´´; ´´test:integration:primitive-replay´´.
/// ´claim:pnextract:primitive-replay´
/// ´test:crate:primitive-replay´
#[test]
fn primitive_replay() {
    let fault = nrz_cas::Fault {
        kind: nrz_cas::FaultKind::Invalid(nrz_cas::InvalidCode::UnsupportedCertificate),
        location: nrz_cas::Location {
            operation: "retained diagnostic projection",
            logical_id: Some(7),
        },
    };
    let assertion = crate::evidence::primitive::FaultAssertion::from(fault);
    assert_eq!(assertion.kind, fault.kind);
    assert_eq!(assertion.operation, fault.location.operation);
    assert_eq!(assertion.logical_id, fault.location.logical_id);
    assert_eq!(
        nrz_cas::enclosure::ENCLOSURE_SCHEMAS.map(|schema| (schema.name, schema.version)),
        crate::backend::SCHEMAS.map(|name| (name, 1))
    );
    let mut input = query(vec![Node::Rational("1/2".into())]);
    for (goal, expected) in [
        (Goal::Equal("1/2".into()), Outcome::Pass),
        (Goal::LessThan("0".into()), Outcome::Fail),
        (Goal::Width, Outcome::Bound),
    ] {
        input.goal = goal;
        assert_eq!(evaluate(&procedure(), &input, None).unwrap().outcome, expected);
    }
    input.goal = Goal::Width;
    let result = checked(&input);
    let original = result.attachment.unwrap();
    for case in 0..5 {
        let mut attachment = original.clone();
        match case {
            0 => attachment.certificate.version += 1,
            1 => attachment.certificate.scope.push(0),
            2 => attachment.certificate.records.clear(),
            3 => attachment.schemas[0].version += 1,
            _ => attachment.schemas[0].name.push_str("-unknown"),
        }
        assert!(replay(&procedure(), &input, &attachment, None).is_err());
    }
    input.goal = Goal::Equal("1/2".into());
    assert!(replay(&procedure(), &input, &original, None).is_err());
    assert_eq!(evaluate(&procedure(), &input, Some(0)).unwrap().outcome, Outcome::Interrupted);
    let mut interval = query(vec![Node::Coordinate(0)]);
    interval.coordinates = vec![range("-1", "1")];
    interval.goal = Goal::Equal("0".into());
    assert!(matches!(
        evaluate(&procedure(), &interval, None).unwrap().outcome,
        Outcome::Indecisive(_)
    ));
    for primitive in [Primitive::Matrix, Primitive::Krawczyk, Primitive::InverseGain] {
        let mut bad = procedure();
        bad.primitives.insert(primitive);
        assert!(preflight(&bad).is_err());
    }
    let mut bad = procedure();
    bad.precision = Precision::BinaryBits(vec![4]);
    assert_eq!(preflight(&bad), Err(Error::Unsupported));
}

/// Claim: Declared cold-store Work caps bound complete requests without padding consumption, with a one-unit-short refusal and exact-boundary success; tiny exact inputs, zero cancellation and finite size refusal preserve operational categories rather than fabricating a verdict.
/// Source provenance: ´´claim:numerics:primitive-limits-retain-actual-work´´; ´´test:integration:primitive-limits´´.
/// ´claim:pnextract:primitive-limits´
/// ´test:crate:primitive-limits´
#[test]
fn primitive_limits() {
    let input = query(vec![
        Node::Rational("2/3".into()),
        Node::Rational("3/5".into()),
        Node::Multiply(0, 1),
    ]);
    let mut p = procedure();
    p.enclosure.as_mut().unwrap().refinement.checking_work = 0;
    let measured = evaluate(&p, &input, None).unwrap();
    assert_eq!(measured.outcome, Outcome::Bound);
    assert_eq!((measured.work, measured.evaluation_work), (82_289, 76_872));
    for (limit, success) in [(measured.work - 1, false), (measured.work, true)] {
        let mut bounded = p.clone();
        let policy = bounded.enclosure.as_mut().unwrap();
        policy.store.work = limit;
        policy.operation.work = limit;
        let result = evaluate(&bounded, &input, None);
        assert_eq!(
            result.as_ref().is_ok_and(|value| value.outcome == Outcome::Bound),
            success,
            "{result:?}"
        );
        if let Ok(result) = result {
            assert!(result.work <= limit);
        }
    }
    assert_eq!(evaluate(&p, &input, None).unwrap(), measured);
    let mut bounded = p.clone();
    bounded.enclosure.as_mut().unwrap().store.work = 1;
    bounded.enclosure.as_mut().unwrap().operation.work = 1;
    let construction_stop = evaluate(&bounded, &input, None).unwrap();
    assert_eq!(construction_stop.outcome, Outcome::Exhausted);
    assert!(construction_stop.work <= 1 && construction_stop.bounds.is_none());
    assert!(construction_stop.resource_fault.is_some());
    bounded.enclosure.as_mut().unwrap().store.work = 10_000;
    bounded.enclosure.as_mut().unwrap().operation.work = 10_000;
    let exhausted = evaluate(&bounded, &input, None).unwrap();
    assert_eq!(exhausted.outcome, Outcome::Exhausted);
    assert!(exhausted.bounds.is_none());
    assert!(exhausted.attachment.is_none());
    for text in ["1/1048576", "-1/1048576", "0"] {
        let input = query(vec![Node::Rational(text.into()), Node::Subtract(0, 0), Node::Exponential(1)]);
        assert_eq!(text_bounds(&checked(&input)), range("1", "1"));
        let input = query(vec![Node::Rational(text.into()), Node::Tanh(0)]);
        let (lower, upper) = endpoints(&checked(&input));
        if text != "0" {
            assert_ne!(lower, upper);
            assert!(lower.le(Q::parse(text)) && Q::parse(text).le(upper));
        }
    }
    let huge = query(vec![Node::Rational("1".repeat(5000))]);
    assert!(evaluate(&p, &huge, None).is_err());
    let fourth = query(vec![Node::Rational("2".into()), Node::SquareRoot(0), Node::SquareRoot(1)]);
    let (a, b) = endpoints(&checked(&fourth));
    assert!(a.pow(4).le(Q(2, 1)) && Q(2, 1).le(b.pow(4)));
    let beta = query(vec![Node::Rational("2".into()), Node::Logarithm(0), Node::Multiply(0, 1)]);
    let (a, b) = log_bracket(Q(2, 1));
    oracle_contains(&beta, a.mul(Q(2, 1)), b.mul(Q(2, 1)));
    let (a, b) = tight_log(Q(2, 1));
    contains_oracle(&beta, a.mul(Q(2, 1)), b.mul(Q(2, 1)));
}
/// Claim: A prepared original square-root form admits its descriptors once across changed boxes; fresh replay certifies each exact root, and a certificate from the other box refuses.
/// Source provenance: ´´claim:numerics:prepared-forms-bind-current-operands´´; ´´test:integration:prepared-form-operands´´.
/// ´claim:pnextract:prepared-form-operands´
/// ´test:crate:prepared-form-operands´
#[test]
fn prepared_form_operands() {
    let p = procedure();
    let mut owner = crate::backend::Prepared::new(&p);
    let mut verifier = crate::backend::Prepared::new(&p);
    let mut input = Query {
        coordinates: vec![Range {
            lower: "4".into(),
            upper: "4".into(),
        }],
        nodes: vec![Node::Coordinate(0), Node::SquareRoot(0)],
        target: 1,
        goal: Goal::Width,
    };
    let first = owner.run(&input, None, p.maximum_work).unwrap();
    let setup = owner.setup_work();
    assert!(setup > 0);
    assert_eq!(
        first.bounds,
        verifier
            .run(&input, first.attachment.as_ref(), p.maximum_work)
            .unwrap()
            .bounds
    );
    input.coordinates[0] = Range {
        lower: "9".into(),
        upper: "9".into(),
    };
    let next = owner.run(&input, None, p.maximum_work).unwrap();
    assert_eq!(owner.setup_work(), setup);
    assert_eq!(
        next.bounds,
        verifier.run(&input, next.attachment.as_ref(), p.maximum_work).unwrap().bounds
    );
    let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    for (e, root) in [(&first, "2"), (&next, "3")] {
        let expected = nrz_cas::Rational::parse(root, &mut b).unwrap();
        let bounds = e.bounds.as_ref().unwrap();
        assert_eq!(bounds.lower(), &expected);
        assert_eq!(bounds.upper(), &expected);
    }
    assert!(verifier.run(&input, first.attachment.as_ref(), p.maximum_work).is_err());
    let mut limited = crate::backend::Prepared::new(&p);
    assert!(matches!(
        limited.run(&input, None, 1),
        Err(Error::Backend(nrz_cas::Fault {
            kind: nrz_cas::FaultKind::Exhausted { .. },
            ..
        }))
    ));
}
/// Claim: Genuine checked comparison certificates retain upper equality as PASS and a strictly greater lower endpoint as FAIL; a final-precision straddle with its exact width met supplies neither verdict.
/// Source provenance: ´´claim:numerics:proof-endpoints-separate-only-checked-comparisons´´; ´´test:integration:proof-endpoints´´.
/// ´claim:pnextract:proof-endpoints´
/// ´test:crate:proof-endpoints´
#[test]
fn proof_endpoints() {
    let p = procedure();
    for (lower, upper, expected) in [
        ("17/16", "9/8", Some(Outcome::Fail)),
        ("15/16", "1", Some(Outcome::Pass)),
        ("1", "33/32", None),
    ] {
        let mut q = query(vec![Node::Coordinate(0)]);
        q.coordinates = vec![range(lower, upper)];
        q.goal = Goal::AtMost("1".into());
        let made = evaluate(&p, &q, None).unwrap();
        let checked = replay(&p, &q, made.attachment.as_ref().unwrap(), None).unwrap();
        let bounds = checked.bounds.as_ref().unwrap();
        let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
        assert_eq!(bounds.lower().exact_string(&mut b).unwrap(), lower);
        assert_eq!(bounds.upper().exact_string(&mut b).unwrap(), upper);
        if let Some(outcome) = expected {
            assert_eq!(checked.outcome, outcome, "checked endpoint verdict");
        } else {
            let Precision::AbsoluteWidthBits(sequence) = &p.precision else {
                panic!("absolute width fixture")
            };
            let precision = p.enclosure.as_ref().unwrap().refinement.precision;
            assert_eq!(Some(&precision), sequence.last());
            let width = bounds.upper().sub(bounds.lower(), &mut b).unwrap();
            let target = nrz_cas::Rational::parse(&format!("1/{}", 1_u64 << precision), &mut b).unwrap();
            assert!(!width.compare(&target, &mut b).unwrap().is_gt());
            assert!(
                !matches!(checked.outcome, Outcome::Pass | Outcome::Fail),
                "straddle supplies no proof"
            );
        }
    }
}

/// Claim: Independent certificate replay refuses changed original expressions, coordinate domains, law names and law versions separately, while accepting the numerics producer's unchanged evidence.
/// Source provenance: ´´claim:numerics:proof-replay-refuses-scope-substitution´´; ´´test:integration:proof-scope´´.
/// ´claim:pnextract:proof-scope´
/// ´test:crate:proof-scope´
#[test]
fn proof_scope() {
    let p = procedure();
    let mut q = query(vec![Node::Coordinate(0)]);
    q.coordinates = vec![range("1", "33/32")];
    q.goal = Goal::AtMost("1".into());
    let made = evaluate(&p, &q, None).unwrap();
    let attachment = made.attachment.unwrap();
    replay(&p, &q, &attachment, None).unwrap();
    let mut expression = q.clone();
    expression.nodes.push(Node::Negate(0));
    expression.target = 1;
    assert!(
        matches!(replay(&p, &expression, &attachment, None), Err(Error::InvalidCertificate(_))),
        "changed original question"
    );
    let mut domain = q.clone();
    domain.coordinates[0].lower = "31/32".into();
    assert!(
        matches!(replay(&p, &domain, &attachment, None), Err(Error::InvalidCertificate(_))),
        "changed domain"
    );
    let mut law = attachment.clone();
    law.schemas[0].name.push_str("-unknown");
    assert_eq!(replay(&p, &q, &law, None), Err(Error::Schema), "changed law");
    let mut version = attachment;
    version.schemas[0].version += 1;
    assert_eq!(replay(&p, &q, &version, None), Err(Error::Schema), "changed law version");
}

/// Claim: A genuine certificate cannot turn local replay exhaustion into a mathematical verdict; an exhausted fresh-scope construction retains no bounds or attachment.
/// Source provenance: ´´claim:numerics:proof-replay-exhaustion-is-operational´´; ´´test:integration:proof-exhaustion´´.
/// ´claim:pnextract:proof-exhaustion´
/// ´test:crate:proof-exhaustion´
#[test]
fn proof_exhaustion() {
    let mut p = procedure();
    let mut q = query(vec![Node::Rational("1".into())]);
    q.goal = Goal::AtMost("1".into());
    let made = evaluate(&p, &q, None).unwrap();
    let attachment = made.attachment.unwrap();
    assert_eq!(replay(&p, &q, &attachment, None).unwrap().outcome, Outcome::Pass);
    p.enclosure.as_mut().unwrap().operation.work = 1;
    let refused = replay(&p, &q, &attachment, None).unwrap();
    assert_eq!(refused.outcome, Outcome::Exhausted, "local exhaustion is operational");
    assert!(refused.bounds.is_none());
    assert!(refused.attachment.is_none());
    assert!(refused.resource_fault.is_some());
}

/// Claim: Signed arithmetic includes independently computed rational endpoint results after coarsening and refuses malformed intervals and nonpositive divisors.
/// ´claim:pnextract:arithmetic-seam´
/// ´test:crate:arithmetic-seam´
#[test]
fn arithmetic_seam() {
    use crate::exact::Arithmetic;
    use nrz_cas::limits::Budget;

    let mut arithmetic = Arithmetic {
        budget: Budget::new(Limits::default()).unwrap(),
        bits: 6,
    };
    let a = arithmetic.range(&range("-2", "3")).unwrap();
    let b = arithmetic.range(&range("1", "2")).unwrap();
    for (actual, expected_lower, expected_upper) in [
        (arithmetic.add(&a, &b).unwrap(), Q(-1, 1), Q(5, 1)),
        (arithmetic.sub(&a, &b).unwrap(), Q(-4, 1), Q(2, 1)),
        (arithmetic.mul(&a, &b).unwrap(), Q(-4, 1), Q(6, 1)),
        (arithmetic.div(&a, &b).unwrap(), Q(-2, 1), Q(3, 1)),
    ] {
        let text = arithmetic.encode(&actual).unwrap();
        assert!(Q::parse(&text.lower).le(expected_lower));
        assert!(expected_upper.le(Q::parse(&text.upper)));
        assert_eq!(Q::parse(&text.lower).round(6, false), Q::parse(&text.lower));
        assert_eq!(Q::parse(&text.upper).round(6, true), Q::parse(&text.upper));
    }
    let one = arithmetic.range(&range("1", "1")).unwrap();
    let three = arithmetic.range(&range("3", "3")).unwrap();
    let third_interval = arithmetic.div(&one, &three).unwrap();
    let third = arithmetic.encode(&third_interval).unwrap();
    let exact = Q::new(1, 1).div(Q::new(3, 1));
    assert_eq!(Q::parse(&third.lower), exact.round(6, false));
    assert_eq!(Q::parse(&third.upper), exact.round(6, true));
    let nonpositive = arithmetic.range(&range("-1", "2")).unwrap();
    assert!(matches!(arithmetic.div(&a, &nonpositive), Err(Error::Declaration)));
    let zero_lower = arithmetic.range(&range("0", "2")).unwrap();
    assert!(matches!(arithmetic.div(&a, &zero_lower), Err(Error::Declaration)));
    let negative_dominant = arithmetic.range(&range("-5", "1")).unwrap();
    let magnitude = crate::exact::magnitude(&negative_dominant, &mut arithmetic.budget).unwrap();
    assert_eq!(magnitude.exact_string(&mut arithmetic.budget).unwrap(), "5");
    let scalar = arithmetic.scalar("1/3").unwrap();
    let scalar_text = arithmetic.encode(&scalar).unwrap();
    assert_eq!(Q::parse(&scalar_text.lower), Q::new(1, 3));
    assert_eq!(Q::parse(&scalar_text.upper), Q::new(1, 3));
    assert!(arithmetic.range(&range("3", "2")).is_err());
    assert!(arithmetic.range(&range("not-a-rational", "2")).is_err());
}

/// Claim: The nine checked scalar queries retain their named laws and version-one schemas. Construction, fresh checking, prepared checking and schema comparison retain their distinct failure classes and operational exhaustion records.
/// ´claim:pnextract:operation-failures´
/// ´test:crate:operation-failures´
#[test]
fn operation_failures() {
    use nrz_cas::enclosure::EnclosureLaw;

    // Exercise each family through the local expression builder and independent replay.
    let mut smooth = query(vec![Node::Coordinate(0), Node::Multiply(0, 0), Node::Derivative(1, 0)]);
    smooth.coordinates = vec![range("-2", "3")];
    let mut clamp = query(vec![
        Node::Coordinate(0),
        Node::Rational("0".into()),
        Node::Clamp(0, 1),
        Node::GeneralizedDerivative(2, 0),
    ]);
    clamp.coordinates = vec![range("-1", "1")];
    let argument = Node::Rational("2".into());
    let unary = |node| query(vec![argument.clone(), node]);
    let cases: [_; crate::backend::SCHEMAS.len()] = [
        (EnclosureLaw::RationalInclusion, query(vec![argument.clone()])),
        (EnclosureLaw::RootGrid, unary(Node::SquareRoot(0))),
        (EnclosureLaw::LogAtanh, unary(Node::Logarithm(0))),
        (EnclosureLaw::ExpTaylor, unary(Node::Exponential(0))),
        (EnclosureLaw::SigmoidCompose, unary(Node::Sigmoid(0))),
        (EnclosureLaw::TanhCompose, unary(Node::Tanh(0))),
        (EnclosureLaw::PositivePower, unary(Node::PositivePower(0, "1/3".into()))),
        (EnclosureLaw::SmoothDerivative, smooth),
        (EnclosureLaw::ClampGeneralized, clamp),
    ];
    for ((law, input), name) in cases.into_iter().zip(crate::backend::SCHEMAS) {
        let schema = law.formal_schema();
        assert_eq!((schema.name, schema.version), (name, 1));
        let attachment = checked(&input).attachment.unwrap();
        assert_eq!(attachment.certificate.law, law);
        assert_eq!(attachment.certificate.version, 1);
        assert_eq!(
            attachment.schemas.last(),
            Some(&Schema {
                name: name.into(),
                version: 1
            })
        );
    }

    let p = procedure();
    let malformed = query(vec![Node::Rational("not-a-rational".into())]);
    assert!(matches!(evaluate(&p, &malformed, None), Err(Error::Backend(_))));

    let original = query(vec![Node::Rational("1".into())]);
    let made = evaluate(&p, &original, None).unwrap();
    let attachment = made.attachment.unwrap();
    let changed = query(vec![Node::Rational("2".into())]);
    assert!(matches!(
        replay(&p, &changed, &attachment, None),
        Err(Error::InvalidCertificate(_))
    ));
    let mut prepared = crate::backend::Prepared::new(&p);
    assert!(matches!(
        prepared.run(&changed, Some(&attachment), p.maximum_work),
        Err(Error::Backend(_))
    ));

    // Change only the inner presentation. The same complete checker fault has two retained owners.
    let mut broken = attachment.clone();
    broken.certificate.presentation = 0;
    let fault = nrz_cas::Fault::invalid(
        nrz_cas::InvalidCode::Policy,
        nrz_cas::Location::new("rational enclosure evaluator"),
    );
    assert_eq!(replay(&p, &original, &broken, None), Err(Error::InvalidCertificate(fault)));
    assert_eq!(
        prepared.run(&original, Some(&broken), p.maximum_work),
        Err(Error::Backend(fault))
    );

    broken = attachment.clone();
    broken.certificate.version += 1;
    let fault = nrz_cas::Fault::invalid(
        nrz_cas::InvalidCode::UnsupportedVersion,
        nrz_cas::Location::new("rational enclosure evaluator"),
    );
    assert_eq!(replay(&p, &original, &broken, None), Err(Error::InvalidCertificate(fault)));
    assert_eq!(
        prepared.run(&original, Some(&broken), p.maximum_work),
        Err(Error::Backend(fault))
    );

    let mut unknown = attachment.clone();
    unknown.schemas[0].version += 1;
    assert_eq!(replay(&p, &original, &unknown, None), Err(Error::Schema));
    assert_eq!(prepared.run(&original, Some(&unknown), p.maximum_work), Err(Error::Schema));

    let mut extra_schema = attachment.clone();
    assert_eq!(extra_schema.schemas.len(), 1);
    assert_eq!(extra_schema.schemas[0].name, crate::backend::SCHEMAS[0]);
    extra_schema.schemas.push(Schema {
        name: crate::backend::SCHEMAS[1].into(),
        version: 1,
    });
    assert_eq!(replay(&p, &original, &extra_schema, None), Err(Error::Schema));

    let mut policy = p.clone();
    policy.enclosure.as_mut().unwrap().refinement.version += 1;
    assert_eq!(preflight(&policy), Err(Error::Declaration));

    let mut limited = p;
    limited.enclosure.as_mut().unwrap().operation.work = 1;
    let exhausted = evaluate(&limited, &original, None).unwrap();
    assert_eq!(exhausted.outcome, Outcome::Exhausted);
    assert!(exhausted.bounds.is_none());
    assert!(exhausted.resource_fault.is_some());
}
