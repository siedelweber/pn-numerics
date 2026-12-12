//! Endpoint transport against the independent dense rational oracle.
//! (´tab:pnlegacy:tests´)

use super::oracle::{Fraction, dense_operator};
use crate::{evidence::transport::TransportInput, preparation::transport::enclosed};
use nrz_cas::limits::Limits;
use std::collections::BTreeSet;

fn endpoint_pair(a: Fraction, b: Fraction, budget: &mut nrz_cas::limits::Budget) -> nrz_cas::enclosure::Interval {
    nrz_cas::enclosure::Interval::new(
        nrz_cas::Rational::parse(&format!("{}/{}", a.0, a.1), budget).unwrap(),
        nrz_cas::Rational::parse(&format!("{}/{}", b.0, b.1), budget).unwrap(),
        budget,
    )
    .unwrap()
}

fn contains_fraction(value: &nrz_cas::enclosure::Interval, expected: Fraction, budget: &mut nrz_cas::limits::Budget) {
    let expected = nrz_cas::Rational::parse(&format!("{}/{}", expected.0, expected.1), budget).unwrap();
    assert!(!value.lower().compare(&expected, budget).unwrap().is_gt());
    assert!(!value.upper().compare(&expected, budget).unwrap().is_lt());
}

/// Claim: Twelve unsorted positive endpoint transports and a three-Actor, three-hop case with missing entries and a zero-emission source contain an independent dense rational operator and its pair mediants, including exact singleton inputs; factor order, emission and source counts are retained rather than inferred from interval row sums.
/// ´claim:pnlegacy:legacy-endpoint-transport´
/// ´test:crate:legacy-endpoint-transport´
#[test]
fn legacy_endpoint_transport() {
    check_sparse_three_actor_oracle();
    let z = Fraction(0, 1);
    let one = Fraction(1, 1);
    let counts = [Fraction(3, 1), Fraction(5, 1)];
    let rates = [Fraction(1, 1), Fraction(7, 4)];
    let mass = [Fraction(3, 4), Fraction(1, 4)];
    let emission = [Fraction(1, 2), Fraction(2, 3)];
    let mut distinct = BTreeSet::new();
    for seed in [5, 1, 4, 2, 6, 3] {
        for width in [Fraction(1, 16), z] {
            distinct.insert((seed, width.0));
            let hops = vec![
                vec![vec![one, Fraction(seed, 3)], vec![Fraction(2, 3), one]],
                vec![vec![one, Fraction(1, 3)], vec![Fraction(seed, 5), one]],
            ];
            let expected = dense_operator(&hops, &mass, &emission);
            let mut budget = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
            let input = TransportInput {
                hops: hops
                    .iter()
                    .map(|h| {
                        h.iter()
                            .map(|row| {
                                row.iter()
                                    .enumerate()
                                    .map(|(j, v)| (j, endpoint_pair(v.minus(width), v.plus(width), &mut budget)))
                                    .collect()
                            })
                            .collect()
                    })
                    .collect(),
                depth_mass: mass.iter().map(|v| endpoint_pair(*v, *v, &mut budget)).collect(),
                emission: emission.iter().map(|v| endpoint_pair(*v, *v, &mut budget)).collect(),
                counts: counts.iter().map(|v| endpoint_pair(*v, *v, &mut budget)).collect(),
                rates: rates.iter().map(|v| endpoint_pair(*v, *v, &mut budget)).collect(),
            };
            let result = enclosed::evaluate(&input, &mut budget, 100).unwrap();
            for (row, oracle) in result.emitted.iter().zip(&expected) {
                for (j, value) in oracle.iter().enumerate() {
                    contains_fraction(&row[&j], *value, &mut budget);
                }
            }
            for (target, value) in result.standing.iter().enumerate() {
                let denominator = expected
                    .iter()
                    .zip(counts)
                    .map(|(row, count)| row[target].times(count))
                    .fold(z, Fraction::plus);
                let numerator = expected
                    .iter()
                    .zip(counts)
                    .zip(rates)
                    .map(|((row, count), rate)| row[target].times(count).times(rate))
                    .fold(z, Fraction::plus);
                contains_fraction(value, numerator.over(denominator), &mut budget);
                if width == z {
                    assert_eq!(value.lower(), value.upper());
                }
            }
        }
    }
    assert_eq!(distinct.len(), 12);
}

fn check_sparse_three_actor_oracle() {
    let z = Fraction(0, 1);
    let o = Fraction(1, 1);
    let hops = vec![
        vec![vec![o, z, o], vec![o, o, z], vec![z, o, o]],
        vec![vec![o, o, z], vec![z, o, o], vec![o, z, o]],
        vec![vec![o, z, o], vec![z, o, z], vec![o, o, o]],
    ];
    let mass = [Fraction(1, 2), Fraction(1, 3), Fraction(1, 6)];
    let emission = [o, z, Fraction(2, 3)];
    let counts = [Fraction(3, 1), Fraction(2, 1), o];
    let rates = [Fraction(7, 1), o, Fraction(3, 1)];
    let expected = dense_operator(&hops, &mass, &emission);
    let mut b = nrz_cas::limits::Budget::new(Limits::default()).unwrap();
    let input = TransportInput {
        hops: hops
            .iter()
            .map(|h| {
                h.iter()
                    .map(|row| {
                        row.iter()
                            .enumerate()
                            .filter(|(_, v)| **v != z)
                            .map(|(i, v)| (i, endpoint_pair(*v, *v, &mut b)))
                            .collect()
                    })
                    .collect()
            })
            .collect(),
        depth_mass: mass.iter().map(|v| endpoint_pair(*v, *v, &mut b)).collect(),
        emission: emission.iter().map(|v| endpoint_pair(*v, *v, &mut b)).collect(),
        counts: counts.iter().map(|v| endpoint_pair(*v, *v, &mut b)).collect(),
        rates: rates.iter().map(|v| endpoint_pair(*v, *v, &mut b)).collect(),
    };
    let result = enclosed::evaluate(&input, &mut b, 100).unwrap();
    for (i, row) in expected.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            if let Some(got) = result.emitted[i].get(&j) {
                contains_fraction(got, *value, &mut b);
            } else {
                assert_eq!(*value, z);
            }
        }
    }
    for (target, got) in result.standing.iter().enumerate() {
        let denominator = expected
            .iter()
            .zip(counts)
            .map(|(row, n)| row[target].times(n))
            .fold(z, Fraction::plus);
        let numerator = expected
            .iter()
            .zip(counts)
            .zip(rates)
            .map(|((row, n), r)| row[target].times(n).times(r))
            .fold(z, Fraction::plus);
        contains_fraction(got, numerator.over(denominator), &mut b);
        assert_eq!(got.lower(), got.upper());
    }
}
