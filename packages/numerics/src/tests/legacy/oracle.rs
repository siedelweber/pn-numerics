//! Independent dense rational oracle over selected transport operands.
//! (´tab:pnlegacy:tests´)

use crate::{evidence::transport, preparation::transport::exact_transport};

// A restricted dense rational oracle: fixed small i128 inputs, no production
// normalization, transport, support or arbitrary-precision arithmetic calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Fraction(pub(super) i128, pub(super) i128);
impl Fraction {
    fn new(n: i128, d: i128) -> Self {
        assert_ne!(d, 0);
        let (mut a, mut b) = (n.abs(), d.abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let sign = if d < 0 { -1 } else { 1 };
        Self(sign * n / a, d.abs() / a)
    }
    pub(super) fn parse(s: &str) -> Self {
        let parts: Vec<_> = s.split('/').collect();
        Self::new(
            parts[0].parse().unwrap(),
            if parts.len() == 2 { parts[1].parse().unwrap() } else { 1 },
        )
    }
    pub(super) fn plus(self, b: Self) -> Self {
        Self::new(self.0 * b.1 + b.0 * self.1, self.1 * b.1)
    }
    pub(super) fn minus(self, b: Self) -> Self {
        Self::new(self.0 * b.1 - b.0 * self.1, self.1 * b.1)
    }
    pub(super) fn times(self, b: Self) -> Self {
        Self::new(self.0 * b.0, self.1 * b.1)
    }
    pub(super) fn over(self, b: Self) -> Self {
        Self::new(self.0 * b.1, self.1 * b.0)
    }
    pub(super) fn order(self, b: Self) -> std::cmp::Ordering {
        (self.0 * b.1).cmp(&(b.0 * self.1))
    }
}
#[derive(Debug)]
struct FixtureArithmetic;
impl transport::ExactArithmetic for FixtureArithmetic {
    type Number = Fraction;
    fn zero(&self) -> Fraction {
        Fraction(0, 1)
    }
    fn one(&self) -> Fraction {
        Fraction(1, 1)
    }
    fn add(&mut self, a: &Fraction, b: &Fraction) -> Result<Fraction, transport::KernelError> {
        Ok(a.plus(*b))
    }
    fn sub(&mut self, a: &Fraction, b: &Fraction) -> Result<Fraction, transport::KernelError> {
        Ok(a.minus(*b))
    }
    fn mul(&mut self, a: &Fraction, b: &Fraction) -> Result<Fraction, transport::KernelError> {
        Ok(a.times(*b))
    }
    fn div(&mut self, a: &Fraction, b: &Fraction) -> Result<Fraction, transport::KernelError> {
        Ok(a.over(*b))
    }
    fn compare(&mut self, a: &Fraction, b: &Fraction) -> Result<std::cmp::Ordering, transport::KernelError> {
        Ok(a.order(*b))
    }
}

pub(super) trait DenseNumber: Copy {
    fn zero() -> Self;
    fn one() -> Self;
    fn plus(self, other: Self) -> Self;
    fn minus(self, other: Self) -> Self;
    fn times(self, other: Self) -> Self;
    fn over(self, other: Self) -> Self;
}
impl DenseNumber for Fraction {
    fn zero() -> Self {
        Self(0, 1)
    }
    fn one() -> Self {
        Self(1, 1)
    }
    fn plus(self, b: Self) -> Self {
        self.plus(b)
    }
    fn minus(self, b: Self) -> Self {
        self.minus(b)
    }
    fn times(self, b: Self) -> Self {
        self.times(b)
    }
    fn over(self, b: Self) -> Self {
        self.over(b)
    }
}
pub(super) fn dense_operator<T: DenseNumber>(hops: &[Vec<Vec<T>>], mass: &[T], emission: &[T]) -> Vec<Vec<T>> {
    let n = emission.len();
    let z = T::zero();
    let one = T::one();
    let mut current: Vec<Vec<_>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { one } else { z }).collect())
        .collect();
    let mut answer = vec![vec![z; n]; n];
    for (hop, mass) in hops.iter().zip(mass) {
        let normalized: Vec<Vec<_>> = hop
            .iter()
            .map(|row| {
                let sum = row.iter().copied().fold(z, T::plus);
                row.iter().map(|v| v.over(sum)).collect()
            })
            .collect();
        current = current
            .iter()
            .map(|row| {
                (0..n)
                    .map(|target| {
                        row.iter()
                            .zip(&normalized)
                            .map(|(left, right)| left.times(right[target]))
                            .fold(z, T::plus)
                    })
                    .collect()
            })
            .collect();
        for (result, row) in answer.iter_mut().zip(&current) {
            for (value, path) in result.iter_mut().zip(row) {
                *value = value.plus(mass.times(*path));
            }
        }
    }
    for (i, row) in answer.iter_mut().enumerate() {
        for value in row.iter_mut() {
            *value = emission[i].times(*value);
        }
        row[i] = row[i].plus(one.minus(emission[i]));
    }
    answer
}
fn sparse(rows: &[Vec<Fraction>]) -> transport::Matrix<Fraction> {
    rows.iter().map(|row| row.iter().copied().enumerate().collect()).collect()
}

/// Claim: Exact sparse transport agrees with an independent dense rational operator on noncommuting source-adjacent hops, applies emission once, retains zero-balance identity rows and conserves each closed cluster's paired sums and equal rates; malformed premises and finite cell exhaustion refuse without a mathematical verdict.
/// ´claim:pnlegacy:legacy-transport-oracle´
/// ´test:crate:legacy-transport-oracle´
#[test]
fn legacy_transport_oracle() {
    use transport::{KernelError, TransportInput};
    let z = Fraction(0, 1);
    let o = Fraction(1, 1);
    let half = Fraction(1, 2);
    let h1 = vec![vec![o, o, z], vec![z, o, z], vec![z, z, o]];
    let h2 = vec![vec![o, z, z], vec![o, o, z], vec![z, z, o]];
    let hops = vec![h1, h2];
    let mass = vec![half, half];
    let emission = vec![half, Fraction(0, 1), o];
    let expected = dense_operator(&hops, &mass, &emission);
    assert_ne!(
        expected,
        dense_operator(&[hops[1].clone(), hops[0].clone()], &mass, &emission)
    );
    let input = TransportInput {
        hops: hops.iter().map(|h| sparse(h)).collect(),
        depth_mass: mass,
        emission,
        counts: vec![o, Fraction(2, 1), Fraction(3, 1)],
        rates: vec![Fraction(4, 1); 3],
    };
    let result = exact_transport(&input, &mut FixtureArithmetic, 100).unwrap();
    for (row, expected) in result.emitted.iter().zip(&expected) {
        for (j, value) in expected.iter().enumerate() {
            assert_eq!(row.get(&j).copied().unwrap_or(z), *value);
        }
    }
    assert_eq!(result.emitted[1].get(&0).copied().unwrap_or(z), z);
    assert_eq!(result.emitted[1][&1], o);
    assert_eq!(result.standing, vec![Fraction(4, 1); 3]);
    for cluster in [vec![0, 1], vec![2]] {
        let counts = cluster.iter().map(|i| input.counts[*i]).fold(z, Fraction::plus);
        let after = cluster.iter().map(|i| result.denominator[*i]).fold(z, Fraction::plus);
        let amount = cluster.iter().map(|i| result.numerator[*i]).fold(z, Fraction::plus);
        assert_eq!(counts, after);
        assert_eq!(amount, counts.times(Fraction(4, 1)));
    }
    for case in 0..7 {
        let mut bad = input.clone();
        match case {
            0 => {
                bad.hops[0][0].insert(3, o);
            }
            1 => {
                bad.hops[0][0].insert(0, z);
            }
            2 => {
                bad.hops[0][0].insert(1, Fraction(-1, 1));
            }
            3 => bad.depth_mass[0] = o,
            4 => bad.emission[0] = Fraction(2, 1),
            5 => bad.counts[0] = z,
            _ => {
                bad.rates.pop();
            }
        }
        assert!(matches!(
            exact_transport(&bad, &mut FixtureArithmetic, 100),
            Err(KernelError::Input)
        ));
    }
    assert!(matches!(
        exact_transport(&input, &mut FixtureArithmetic, 1),
        Err(KernelError::Limit)
    ));
}
