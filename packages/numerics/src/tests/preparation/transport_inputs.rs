//! Selected transport construction and independent oracle helpers.
//! (´tab:pnprep:test-source´)

use crate::evidence::transport::{ExactArithmetic, KernelError, TransportInput};
use nrz_cas::{
    Rational,
    enclosure::Interval,
    limits::{Budget, Limits},
};
use std::collections::BTreeMap;

pub const SEED: u64 = 0;
pub const CELLS: usize = 1_000_000;
// Twice the largest measured construction usage, rounded up independently.
pub const CONSTRUCTION_WORK: u64 = 140_000_000;
pub fn construction_limits() -> Limits {
    Limits {
        work: CONSTRUCTION_WORK,
        arithmetic_steps: 5_000_000,
        ..Limits::default()
    }
}
// Oracle is independently bounded and excluded from operation measurements.
pub fn operation_limits() -> Limits {
    Limits {
        work: 2_000_000_000,
        arithmetic_steps: 100_000_000,
        ..Limits::default()
    }
}
pub const ORACLE_WORK: u64 = 20_000_000_000;
pub fn oracle_limits() -> Limits {
    Limits {
        work: ORACLE_WORK,
        arithmetic_steps: 1_000_000_000,
        ..Limits::default()
    }
}
#[derive(Debug)]
pub struct Arithmetic {
    pub budget: Budget,
    zero: Rational,
    one: Rational,
}
impl Arithmetic {
    pub fn new() -> Self {
        Self::with_limits(operation_limits())
    }
    pub fn with_limits(limits: Limits) -> Self {
        let mut budget = Budget::new(limits).unwrap();
        let zero = Rational::parse("0", &mut budget).unwrap();
        let one = Rational::parse("1", &mut budget).unwrap();
        Self { budget, zero, one }
    }
}
fn fault(e: nrz_cas::Fault) -> KernelError {
    KernelError::Arithmetic(e.to_string())
}
impl ExactArithmetic for Arithmetic {
    type Number = Rational;
    fn zero(&self) -> Rational {
        self.zero.clone()
    }
    fn one(&self) -> Rational {
        self.one.clone()
    }
    fn add(&mut self, a: &Rational, b: &Rational) -> Result<Rational, KernelError> {
        a.add(b, &mut self.budget).map_err(fault)
    }
    fn sub(&mut self, a: &Rational, b: &Rational) -> Result<Rational, KernelError> {
        a.sub(b, &mut self.budget).map_err(fault)
    }
    fn mul(&mut self, a: &Rational, b: &Rational) -> Result<Rational, KernelError> {
        a.mul(b, &mut self.budget).map_err(fault)
    }
    fn div(&mut self, a: &Rational, b: &Rational) -> Result<Rational, KernelError> {
        a.div(b, &mut self.budget).map_err(fault)
    }
    fn compare(&mut self, a: &Rational, b: &Rational) -> Result<std::cmp::Ordering, KernelError> {
        a.compare(b, &mut self.budget).map_err(fault)
    }
}
pub fn transport(seed: u64, n: usize, dense: bool) -> Result<TransportInput<Rational>, nrz_cas::Fault> {
    let mut b = Budget::new(construction_limits())?;
    transport_in(seed, n, dense, &mut b)
}
pub fn transport_in(seed: u64, n: usize, dense: bool, b: &mut Budget) -> Result<TransportInput<Rational>, nrz_cas::Fault> {
    let mut number = |v: u64| Rational::parse(&v.to_string(), b);
    let mut rows = Vec::new();
    for i in 0..n {
        let mut row = BTreeMap::new();
        for j in 0..n {
            if dense || j == i || j == (i + 1) % n {
                row.insert(j, number(1)?);
            }
        }
        rows.push(row);
    }
    Ok(TransportInput {
        hops: vec![rows],
        depth_mass: vec![number(1)?],
        emission: vec![number(1)?; n],
        counts: vec![number(1)?; n],
        rates: (0..n)
            .map(|i| number(2 + ((u64::try_from(i).unwrap() + seed) % n as u64)))
            .collect::<Result<_, _>>()?,
    })
}
pub fn enclosed(input: &TransportInput<Rational>) -> Result<TransportInput<Interval>, nrz_cas::Fault> {
    let mut b = Budget::new(construction_limits())?;
    enclosed_in(input, &mut b)
}
pub fn enclosed_in(input: &TransportInput<Rational>, b: &mut Budget) -> Result<TransportInput<Interval>, nrz_cas::Fault> {
    let mut singleton = |v: &Rational| Interval::singleton(v, b);
    Ok(TransportInput {
        hops: input
            .hops
            .iter()
            .map(|hop| {
                hop.iter()
                    .map(|row| {
                        row.iter()
                            .map(|(k, v)| Ok((*k, singleton(v)?)))
                            .collect::<Result<_, nrz_cas::Fault>>()
                    })
                    .collect::<Result<_, _>>()
            })
            .collect::<Result<_, _>>()?,
        depth_mass: input.depth_mass.iter().map(&mut singleton).collect::<Result<_, _>>()?,
        emission: input.emission.iter().map(&mut singleton).collect::<Result<_, _>>()?,
        counts: input.counts.iter().map(&mut singleton).collect::<Result<_, _>>()?,
        rates: input.rates.iter().map(&mut singleton).collect::<Result<_, _>>()?,
    })
}
pub fn check_transport(seed: u64, n: usize, dense: bool) -> Result<(), KernelError> {
    let input = transport(seed, n, dense).map_err(fault)?;
    let exact = crate::preparation::transport::exact_transport(&input, &mut Arithmetic::with_limits(oracle_limits()), CELLS)?;
    let range = crate::preparation::transport::enclosed::evaluate(
        &enclosed(&input).map_err(fault)?,
        &mut Budget::new(oracle_limits()).unwrap(),
        CELLS,
    )?;
    let mut b = Budget::new(oracle_limits()).map_err(fault)?;
    for (i, (v, r)) in exact.standing.iter().zip(&range.standing).enumerate() {
        assert_eq!(
            v.exact_string(&mut b).map_err(fault)?,
            r.lower().exact_string(&mut b).map_err(fault)?
        );
        assert_eq!(
            v.exact_string(&mut b).map_err(fault)?,
            r.upper().exact_string(&mut b).map_err(fault)?
        );
        // Independent one-hop regular-graph oracle: each column has the same degree.
        let sources: Vec<_> = (0..n).filter(|j| dense || *j == i || (*j + 1) % n == i).collect();
        let sum: u64 = sources
            .iter()
            .map(|j| 2 + ((u64::try_from(*j).unwrap() + seed) % n as u64))
            .sum();
        let oracle = Rational::parse(&format!("{sum}/{}", sources.len()), &mut b).map_err(fault)?;
        assert_eq!(v.compare(&oracle, &mut b).map_err(fault)?, std::cmp::Ordering::Equal);
    }
    assert_eq!(
        input.hops[0].iter().map(BTreeMap::len).sum::<usize>(),
        if dense { n * n } else { 2 * n }
    );
    assert_eq!(
        crate::preparation::transport::exact_transport(&input, &mut Arithmetic::new(), 0),
        Err(KernelError::Limit)
    );
    Ok(())
}
