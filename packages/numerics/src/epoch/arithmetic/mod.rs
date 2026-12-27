//! Two direct exact routes with one budget loan (´dec:pninside:arithmetic´).

pub(crate) mod producer;
pub(crate) mod verifier;

use super::{account::Account, values::Fault};
use nrz_cas::{
    Fault as NrzFault,
    limits::{Budget, Limits},
};

struct Lent<T> {
    answer: Result<T, NrzFault>,
    used: u64,
}

/// No operation is dispatched here. The selected route supplies it unchanged and reads every
/// refusal of nrz for itself, a refused budget included.
fn lend<T>(account: &mut Account, call: impl FnOnce(&mut Budget) -> Result<T, NrzFault>) -> Result<Lent<T>, Fault> {
    let limits = Limits {
        work: account.remaining_work(),
        component_bits: 4096,
        intermediate_bits: 8192,
        literal_bytes: 2470,
        ..Limits::default()
    };
    let mut budget = match Budget::new(limits) {
        Ok(budget) => budget,
        Err(fault) => {
            return Ok(Lent {
                answer: Err(fault),
                used: 0,
            });
        }
    };
    let answer = call(&mut budget);
    let used = budget.usage().work;
    account.child_work(used)?;
    Ok(Lent { answer, used })
}
