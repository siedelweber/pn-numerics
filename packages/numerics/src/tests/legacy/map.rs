//! Independent directed interval oracle for the frozen conserved map.
//! (´tab:pnlegacy:tests´)

use super::{
    fixtures,
    oracle::{DenseNumber, dense_operator},
};
use crate::{
    evidence::{
        conserved::MapRecord,
        legacy_input::{BaseScore, FrozenState},
        primitive::FaultAssertion,
        solve::Precision,
    },
    legacy::{bound::BoundProcedure, conserved},
};
use nrz_cas::limits::Limits;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Q(pub(crate) i128, pub(crate) i128);
impl Q {
    fn new(n: i128, d: i128) -> Self {
        assert_ne!(d, 0);
        let (mut a, mut b) = (n.abs(), d.abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Self(n / a * d.signum(), d.abs() / a)
    }
    pub(crate) fn parse(s: &str) -> Self {
        let (n, d) = s.split_once('/').unwrap_or((s, "1"));
        Self::new(n.parse().unwrap(), d.parse().unwrap())
    }
    fn add(self, b: Self) -> Self {
        Self::new(self.0 * b.1 + b.0 * self.1, self.1 * b.1)
    }
    fn neg(self) -> Self {
        Self(-self.0, self.1)
    }
    fn mul(self, b: Self) -> Self {
        Self::new(self.0 * b.0, self.1 * b.1)
    }
    fn div(self, b: Self) -> Self {
        Self::new(self.0 * b.1, self.1 * b.0)
    }
    pub(crate) fn le(self, b: Self) -> bool {
        self.0 * b.1 <= b.0 * self.1
    }
    fn round(self, bits: u32, upper: bool) -> Self {
        let scale = 1_i128 << bits;
        let n = self.0 * scale;
        Self::new(n.div_euclid(self.1) + i128::from(upper && n.rem_euclid(self.1) != 0), scale)
    }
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

fn tight_exp(x: Q) -> (Q, Q) {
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

fn tight_log(x: Q) -> (Q, Q) {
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
// Independent directed fixed-grid computation, using integral/binomial brackets
// and integer root comparisons rather than the backend's analytic series.
#[derive(Clone, Copy, Debug)]
pub(crate) struct I(pub(crate) Q, pub(crate) Q);
impl I {
    pub(crate) fn point(value: Q) -> Self {
        Self(value, value)
    }
    fn rounded(a: Q, b: Q) -> Self {
        Self(a.round(24, false), b.round(24, true))
    }
    pub(crate) fn add(self, b: Self) -> Self {
        Self::rounded(self.0.add(b.0), self.1.add(b.1))
    }
    fn sub(self, b: Self) -> Self {
        Self::rounded(self.0.add(b.1.neg()), self.1.add(b.0.neg()))
    }
    pub(crate) fn mul(self, b: Self) -> Self {
        let values = [self.0.mul(b.0), self.0.mul(b.1), self.1.mul(b.0), self.1.mul(b.1)];
        let (mut low, mut high) = (values[0], values[0]);
        for value in values {
            if value.le(low) {
                low = value;
            }
            if high.le(value) {
                high = value;
            }
        }
        Self::rounded(low, high)
    }
    pub(crate) fn div(self, b: Self) -> Self {
        assert!(b.0.0 > 0);
        self.mul(Self::rounded(Q(1, 1).div(b.1), Q(1, 1).div(b.0)))
    }
    pub(crate) fn root(self, degree: u32) -> Self {
        fn endpoint(x: Q, degree: u32, upper: bool) -> Q {
            assert!(x.0 >= 0 && x.0 < 8_i128.pow(degree) * x.1);
            let scale = 1_i128 << 24;
            let target = x.0 * scale.pow(degree);
            let (mut low, mut high) = (0_i128, 8 * scale);
            while high - low > 1 {
                let middle = high.midpoint(low);
                if middle.pow(degree) * x.1 <= target {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            Q::new(low + i128::from(upper && low.pow(degree) * x.1 != target), scale)
        }
        Self(endpoint(self.0, degree, false), endpoint(self.1, degree, true))
    }
    fn sigmoid(self) -> Self {
        let one = Q(1, 1);
        let (a, _) = tight_exp(self.0);
        let (_, b) = tight_exp(self.1);
        Self::rounded(a.div(one.add(a)), b.div(one.add(b)))
    }
    fn tanh(self) -> Self {
        let one = Q(1, 1);
        let (a, _) = tight_exp(self.0.mul(Q(2, 1)));
        let (_, b) = tight_exp(self.1.mul(Q(2, 1)));
        Self::rounded(a.add(one.neg()).div(a.add(one)), b.add(one.neg()).div(b.add(one)))
    }
}

pub(crate) fn independent_activation(x: Q, clean: bool, gain: bool) -> I {
    let one = I::point(Q(1, 1));
    let (log_lower, log_upper) = tight_log(Q(2, 1));
    let beta = I::rounded(log_lower.mul(Q(2, 1)), log_upper.mul(Q(2, 1)));
    let eta = I::point(if clean { Q(0, 1) } else { Q(1, 400) });
    let denominator = I::point(Q(1, 1).add(x));
    let p = I::point(x.div(Q(1, 1).add(x)));
    let core = |p: I| {
        let t = p.tanh();
        beta.mul(p).sigmoid().mul(t.mul(one.sub(eta.mul(t))).root(2))
    };
    if gain {
        let t = p.tanh();
        let slope = one.sub(t.mul(t));
        let kernel = beta
            .mul(one.sub(beta.mul(p).sigmoid()))
            .add(slope.div(I::point(Q(2, 1)).mul(t)))
            .sub(eta.mul(slope).div(I::point(Q(2, 1)).mul(one.sub(eta.mul(t)))));
        let gain = kernel.div(denominator.mul(denominator));
        if clean { gain } else { gain.mul(I::point(Q(1, 4))) }
    } else {
        core(p).div(core(one)).root(2).root(2)
    }
}

impl DenseNumber for I {
    fn zero() -> Self {
        Self::point(Q(0, 1))
    }
    fn one() -> Self {
        Self::point(Q(1, 1))
    }
    fn plus(self, b: Self) -> Self {
        self.add(b)
    }
    fn minus(self, b: Self) -> Self {
        self.sub(b)
    }
    fn times(self, b: Self) -> Self {
        self.mul(b)
    }
    fn over(self, b: Self) -> Self {
        self.div(b)
    }
}

fn check_independent_map(state: &FrozenState, map: &MapRecord) {
    let actors: Vec<_> = map.point.keys().collect();
    let powers: Vec<_> = map
        .point
        .values()
        .map(|x| {
            let a = independent_activation(Q::parse(x), false, false);
            [a.root(2).root(2), a.root(2).root(3), a.root(2).root(2).root(3)]
        })
        .collect();
    let hops: Vec<Vec<Vec<I>>> = (0..3)
        .map(|hop| {
            actors
                .iter()
                .enumerate()
                .map(|(source, actor)| {
                    actors
                        .iter()
                        .enumerate()
                        .map(|(target, recipient)| {
                            let Some(entry) = state.view().base.rows[*actor].get(*recipient) else {
                                return I::zero();
                            };
                            let BaseScore::Exact(value) = &entry.score else {
                                panic!("rational fixture")
                            };
                            let base = I::point(Q::parse(value));
                            if source == target {
                                base
                            } else {
                                base.mul(powers[target][hop])
                            }
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let sources = &state.view().support.sources;
    let emissions: Vec<_> = actors.iter().map(|a| I::point(Q::parse(&sources[*a].emission))).collect();
    let counts: Vec<_> = actors
        .iter()
        .map(|a| I::point(Q(i128::from(state.view().ledger.counts[*a]), 1)))
        .collect();
    let rates: Vec<_> = actors.iter().map(|a| I::point(Q::parse(&sources[*a].reduced_rate))).collect();
    let operator = dense_operator(&hops, &[I::point(Q(1, 3)); 3], &emissions);
    let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    for (target, actor) in actors.iter().enumerate() {
        let denominator = operator
            .iter()
            .zip(&counts)
            .map(|(row, count)| row[target].mul(*count))
            .fold(I::zero(), I::add);
        let numerator = operator
            .iter()
            .zip(&counts)
            .zip(&rates)
            .map(|((row, count), rate)| row[target].mul(*count).mul(*rate))
            .fold(I::zero(), I::add);
        let oracle = numerator.div(denominator);
        let value = &map.image[*actor];
        let lo = nrz_cas::Rational::parse(&value.lower, &mut b).unwrap();
        let hi = nrz_cas::Rational::parse(&value.upper, &mut b).unwrap();
        let a = nrz_cas::Rational::parse(&format!("{}/{}", oracle.0.0, oracle.0.1), &mut b).unwrap();
        let z = nrz_cas::Rational::parse(&format!("{}/{}", oracle.1.0, oracle.1.1), &mut b).unwrap();
        assert!(!lo.compare(&a, &mut b).unwrap().is_gt());
        assert!(!hi.compare(&z, &mut b).unwrap().is_lt());
    }
}

/// Claim: Frozen map replay retains Actor order, hop powers and self scores against an independent directed oracle.
/// ´claim:pnlegacy:legacy-conserved-map´
/// Source provenance: `packages/epoch/tests/solve.rs` at 1f79788f, `conserved_map`.
/// ´test:crate:legacy-conserved-map´
#[test]
fn legacy_conserved_map() {
    let state = fixtures::case("conserved");
    let mut p = fixtures::fence_procedure(&state);
    p.precision = Precision::AbsoluteWidthBits(vec![4]);
    p.grid = vec!["1/4".into(), "0".into()];
    p.endpoint_grid = "1/16".into();
    p.maximum_iterations = 2;
    let limits = p.enclosure.as_mut().unwrap();
    limits.refinement.precision = 4;
    limits.refinement.reduction_ceiling = 2;
    let point = BTreeMap::from([
        ("third".into(), "3".into()),
        ("fourth".into(), "5/2".into()),
        ("seller".into(), "7/2".into()),
        ("buyer".into(), "4".into()),
    ]);
    let bound = BoundProcedure::new(&state, p, Limits::default()).unwrap();
    let result = conserved::evaluate_map(&bound, "1/4", &point, 4).unwrap();
    let checked = conserved::replay_map(&bound, &result).unwrap();
    assert_eq!(checked.image, result.image);
    check_map_joins(&state, &result);
    check_independent_map(&state, &result);
    let mut changed = result.clone();
    changed.image.values_mut().next().unwrap().upper = "100".into();
    assert!(conserved::replay_map(&bound, &changed).is_err());
    let mut fault_bearing = result.clone();
    fault_bearing.primitives[0].evidence.resource_fault = Some(FaultAssertion {
        kind: nrz_cas::FaultKind::Invalid(nrz_cas::InvalidCode::UnsupportedCertificate),
        operation: "owned map refusal".into(),
        logical_id: Some(1),
    });
    fault_bearing.primitives[0].evidence.attachment = None;
    assert!(conserved::replay_map(&bound, &fault_bearing).is_err());
}

fn check_map_joins(state: &FrozenState, map: &MapRecord) {
    let actors: Vec<_> = map.point.keys().collect();
    let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    for (i, actor) in actors.iter().enumerate() {
        let request = &map.primitives[2 + i].query;
        assert_eq!(request.coordinates[0].lower, map.point[*actor]);
        assert_eq!(request.coordinates[0].upper, map.point[*actor]);
    }
    for (h, hop) in map.transport_input.hops.iter().enumerate() {
        for (source, row) in hop.iter().enumerate() {
            for (target, score) in row {
                let entry = &state.view().base.rows[actors[source]][actors[*target]];
                let BaseScore::Exact(value) = &entry.score else {
                    panic!("literal fixture has rational bases");
                };
                let base = nrz_cas::Rational::parse(value, &mut budget).unwrap();
                if source == *target {
                    assert_eq!((score.lower(), score.upper()), (&base, &base));
                } else {
                    let index = 2 + actors.len() + 2 * (h * actors.len() + target);
                    let lower = map.primitives[index].evidence.bounds.as_ref().unwrap().lower();
                    let upper = map.primitives[index + 1].evidence.bounds.as_ref().unwrap().upper();
                    assert_eq!(score.lower(), &base.mul(lower, &mut budget).unwrap());
                    assert_eq!(score.upper(), &base.mul(upper, &mut budget).unwrap());
                }
            }
        }
    }
}
