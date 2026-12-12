//! Selected transport correctness controls.
//! (´tab:pnprep:test-source´)

use super::transport_inputs as inputs;

/// Claim: Singleton endpoint transport agrees with exact transport and an independent regular-column mean, while a zero cell ceiling refuses.
/// ´claim:pnprep:transport-inputs´
/// Source provenance: `packages/graph/tests/workload_correctness.rs` at 62a35947, ´´claim:numerics:workload-transport-inputs-agree-with-column-oracle´´ and ´´test:integration:transport-inputs´´.
/// ´test:crate:transport-inputs´
#[test]
fn transport_inputs() {
    for seed in [inputs::SEED, 1, 2] {
        for dense in [false, true] {
            inputs::check_transport(seed, 2, dense).unwrap();
        }
    }
}

/// Claim: The separately bounded dense sixteen-Actor oracle agrees with the exact operation; the former oracle allowance still refuses with its exhausted Work cause.
/// ´claim:pnprep:scaling-transport-oracle´
/// Source provenance: `packages/graph/tests/workload_correctness.rs` at 62a35947, ´´claim:numerics:scaling-transport-oracle-retains-limit-control´´ and ´´test:integration:scaling-transport-oracle´´.
/// ´test:crate:scaling-transport-oracle´
#[test]
fn scaling_transport_oracle() {
    inputs::check_transport(0, 16, true).unwrap();
    let input = inputs::enclosed(&inputs::transport(0, 16, true).unwrap()).unwrap();
    let mut b = nrz_cas::limits::Budget::new(nrz_cas::limits::Limits::default()).unwrap();
    let error = crate::preparation::transport::enclosed::evaluate(&input, &mut b, inputs::CELLS).unwrap_err();
    let crate::evidence::transport::KernelError::Arithmetic(message) = error else {
        panic!("unexpected refusal: {error:?}");
    };
    assert!(message.contains("Work"));
    assert!(message.contains("2000000"));
    assert!(message.contains("2000021"));
}

/// Claim: The dense transport fixture builders return the original typed Work exhaustion instead of panicking at construction or interval conversion.
/// ´claim:pnprep:transport-construction-refusals´
/// Source provenance: `packages/graph/tests/workload_correctness.rs` at 62a35947, ´´claim:numerics:workload-transport-builders-retain-resource-causes´´ and ´´test:integration:transport-construction-refusals´´.
/// ´test:crate:transport-construction-refusals´
#[test]
fn transport_construction_refusals() {
    let mut budget = nrz_cas::limits::Budget::new(nrz_cas::limits::Limits::default()).unwrap();
    let large = inputs::transport_in(0, 128, true, &mut budget).unwrap_err();
    assert!(matches!(
        large.kind,
        nrz_cas::FaultKind::Exhausted {
            budget: nrz_cas::limits::BudgetKind::Work,
            ..
        }
    ));
    let input = inputs::transport(0, 64, true).unwrap();
    let mut budget = nrz_cas::limits::Budget::new(nrz_cas::limits::Limits::default()).unwrap();
    let convert = inputs::enclosed_in(&input, &mut budget).unwrap_err();
    assert!(matches!(
        convert.kind,
        nrz_cas::FaultKind::Exhausted {
            budget: nrz_cas::limits::BudgetKind::Work,
            ..
        }
    ));
    inputs::enclosed(&inputs::transport(0, 2, true).unwrap()).unwrap();
    let largest = inputs::transport(0, 256, true).unwrap();
    assert_eq!(inputs::enclosed(&largest).unwrap().hops[0].len(), 256);
    assert_eq!(inputs::operation_limits().work, 2_000_000_000);
    assert_eq!(inputs::oracle_limits().work, 20_000_000_000);
}

/// Claim: Applied sparse chains and hubs enclose the independent exact matrix oracle with H times Z support visits and linear scratch, including unsorted rates and partial emission; insufficient denominator precision refuses.
/// ´claim:pnprep:applied-transport-agreement´
/// Source provenance: `packages/graph/tests/workload_correctness.rs` at 62a35947, ´´claim:numerics:applied-transport-retains-sparse-certified-scope´´ and ´´test:integration:applied-transport-agreement´´.
/// ´test:crate:applied-transport-agreement´
#[test]
fn applied_transport_agreement() {
    use crate::evidence::transport::TransportInput;
    use nrz_cas::{
        Rational,
        enclosure::Interval,
        limits::{Budget, Limits},
    };
    use std::collections::BTreeMap;
    let limits = Limits {
        work: 2_000_000_000,
        arithmetic_steps: 100_000_000,
        ..Limits::default()
    };
    let mut b = Budget::new(limits).unwrap();
    let one = Interval::singleton(&Rational::parse("1", &mut b).unwrap(), &mut b).unwrap();
    let zero = Interval::singleton(&Rational::parse("0", &mut b).unwrap(), &mut b).unwrap();
    for n in [4usize, 16] {
        for hub in [false, true] {
            let h = if hub { 2 } else { n };
            let rows: Vec<_> = (0..n)
                .map(|i| {
                    let mut row = BTreeMap::from([(i, one.clone())]);
                    if hub {
                        if i == 0 {
                            row.extend((0..n).map(|j| (j, one.clone())));
                        } else {
                            row.insert(0, one.clone());
                        }
                    } else if i + 1 < n {
                        row.insert(i + 1, one.clone());
                    }
                    row
                })
                .collect();
            let z = rows.iter().map(BTreeMap::len).sum::<usize>();
            let mut masses = vec![zero.clone(); h];
            masses[h - 1] = one.clone();
            let counts = vec![one.clone(); n];
            let rates: Vec<_> = (1..=n)
                .map(|i| Interval::singleton(&Rational::parse(&i.to_string(), &mut b).unwrap(), &mut b).unwrap())
                .collect();
            for partial in [false, true] {
                let mut rates = rates.clone();
                let emission = if partial {
                    rates.rotate_left(1);
                    assert!(rates[0].lower().compare(rates[n - 1].lower(), &mut b).unwrap().is_gt());
                    partial_emissions(n, &mut b)
                } else {
                    counts.clone()
                };
                let input = TransportInput {
                    hops: vec![rows.clone(); h],
                    depth_mass: masses.clone(),
                    emission: emission.clone(),
                    counts: counts.clone(),
                    rates: rates.clone(),
                };
                let old = crate::preparation::transport::enclosed::evaluate(&input, &mut b, n * n * (h + 3)).unwrap();
                let fresh = crate::preparation::transport::applied::evaluate(
                    &crate::preparation::transport::applied::Input {
                        rows: &rows,
                        depth_mass: &masses,
                        emission: &emission,
                        counts: &counts,
                        rates: &rates,
                    },
                    32,
                    z + 10 * n,
                    &mut b,
                    &mut UnitFactors(one.clone(), n),
                )
                .unwrap();
                assert_eq!(fresh.support_visits, h * z);
                assert_eq!(fresh.vector_slots, 10 * n);
                assert!(fresh.row_slots <= n);
                assert!(old.raw.iter().map(BTreeMap::len).sum::<usize>() > z);
                for (a, c) in old.standing.iter().zip(&fresh.standing) {
                    assert!(!c.lower().compare(a.lower(), &mut b).unwrap().is_gt());
                    assert!(!c.upper().compare(a.upper(), &mut b).unwrap().is_lt());
                }
                assert!(
                    crate::preparation::transport::applied::evaluate(
                        &crate::preparation::transport::applied::Input {
                            rows: &rows,
                            depth_mass: &masses,
                            emission: &emission,
                            counts: &counts,
                            rates: &rates
                        },
                        32,
                        z + 10 * n - 1,
                        &mut b,
                        &mut UnitFactors(one.clone(), n)
                    )
                    .is_err()
                );
            }
        }
    }
    applied_denominator_control(&one, &mut b);
}
fn applied_denominator_control(one: &nrz_cas::enclosure::Interval, b: &mut nrz_cas::limits::Budget) {
    use nrz_cas::{Rational, enclosure::Interval};
    use std::collections::BTreeMap;
    let tiny = Interval::singleton(&Rational::parse("1/1000", b).unwrap(), b).unwrap();
    let rows = vec![BTreeMap::from([(0, one.clone())])];
    assert!(matches!(
        crate::preparation::transport::applied::evaluate(
            &crate::preparation::transport::applied::Input {
                rows: &rows,
                depth_mass: std::slice::from_ref(one),
                emission: std::slice::from_ref(one),
                counts: &[tiny],
                rates: std::slice::from_ref(one)
            },
            0,
            11,
            b,
            &mut UnitFactors(one.clone(), 1)
        ),
        Err(crate::preparation::transport::applied::Error::Indecisive)
    ));
}

#[derive(Debug)]
struct UnitFactors(nrz_cas::enclosure::Interval, usize);
impl crate::preparation::transport::applied::HopFactors for UnitFactors {
    fn at(
        &mut self,
        _: usize,
        _: &mut nrz_cas::limits::Budget,
    ) -> Result<Vec<nrz_cas::enclosure::Interval>, crate::preparation::transport::applied::Error> {
        Ok(vec![self.0.clone(); self.1])
    }
}

fn partial_emissions(n: usize, b: &mut nrz_cas::limits::Budget) -> Vec<nrz_cas::enclosure::Interval> {
    (1..=n)
        .map(|i| {
            nrz_cas::enclosure::Interval::singleton(&nrz_cas::Rational::parse(&format!("{i}/{}", 2 * n + 1), b).unwrap(), b)
                .unwrap()
        })
        .collect()
}
