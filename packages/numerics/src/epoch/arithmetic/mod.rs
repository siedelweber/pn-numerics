//! Each half supplies its operation and reads its own result (´dec:pninside:arithmetic´).
//!
//! For a question both halves offer the same four functions, so that one control can run on either.
//!
//! ```text
//! pub(super) fn ask(question: &Question, account: &mut Account) -> Result<(Pair, Option<bool>), Fault>
//!
//! pub(crate) fn ask_width(question: &Question, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
//!
//! pub(crate) fn gain(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
//!
//! pub(super) fn admit<T>(
//!     question: &Question,
//!     account: &mut Account,
//!     inside: impl FnOnce(&mut Cas, &EnclosureRequest, &[RefinementPolicy; 3], &mut Budget) -> Result<T, Stop>,
//! ) -> Result<T, Fault>
//! ```
//!
//! `ask` tries up to three precisions. It gives back both ends and, for a comparison, whether it holds.
//!
//! `ask_width` asks for the width at one precision, so that a route sees the range before it pays for a finer
//! one (´alg:pnwidth:once´). `gain` builds the question for the gain at the wall `s`
//! (´arg:pnderiv:gain-formula´) and asks it through `ask_width`. Each half accepts the precisions of both
//! routes, and any other stops either function before the first payment. A range that is missing or too wide
//! is no stop, and both give `None` for it (´tab:pnwidth:answer´). The routes call these two, so they are as
//! visible as the exact calls.
//!
//! `s` has been read and found positive before. `Number` is a type of the half, so a case keeps `s` as a
//! fraction, and each half reads it with its own `read` on another account. The case then sees only what
//! `gain` spends.
//!
//! In `admit` the function `inside` runs once, when the request is complete and the loan still open, because
//! nothing of nrz outlives a loan (´req:pnfirst:reserve´). There a control looks at box, operations, goal and
//! policies, and there `ask` tries the policies one after the other (´alg:pnfirst:questions´). `ask_width`
//! leaves them aside and brings the one policy of its precision, so that `admit` keeps the form that the cases
//! use. `Stop` is a type of the half, as visible as `admit`. It holds a fault of nrz or names a stop of the
//! half's own.
//!
//! Each half reads with two more functions of its own (´alg:pnfirst:questions´). `read_report` takes what nrz
//! gave back at one precision, a report or a fault. It ends in an answer, a stop or the call for the next
//! precision, which `ask_width` gives back as `None`. `judge_certificate` says whether a certificate and its
//! schemas fit the question and the policy. A report is read while the account is lent. So `read_report`
//! returns `Stop`, and a control calls it inside `admit`, which turns that stop into a `Fault`.
//!
//! The exact form of these two stays with each half. One case can still run on both if they are as visible as
//! `admit` and ask for nothing that a control lacks there, such as handles that the half keeps to itself.

pub(crate) mod producer;
pub(crate) mod verifier;

use super::{account::Account, values::Fault};
use nrz_cas::{
    Cas, Fault as NrzFault,
    limits::{Budget, Limits},
};

struct Lent<T, E = NrzFault> {
    answer: Result<T, E>,
    used: u64,
}

/// No operation is dispatched here. The selected route supplies it unchanged and reads every
/// refusal of nrz for itself, a refused budget included.
fn lend<T>(account: &mut Account, call: impl FnOnce(&mut Budget) -> Result<T, NrzFault>) -> Result<Lent<T>, Fault> {
    let limits = exact_limits(account.remaining_work());
    lend_within(account, limits, call)
}

/// The store takes the limits of the budget, because nrz applies the smaller of the two.
/// Its memory is not charged here (´dec:pnfirst:finite´). The fence reserves it once for all gains of a call
/// (´alg:pnwidth:reserve´).
/// A root needs an exponent of twice its grid. At the finest precision that is more than the default of 256
/// (´tab:pnwidth:settings´).
fn lend_question<T, E: From<NrzFault>>(
    account: &mut Account,
    call: impl FnOnce(&mut Cas, &mut Budget) -> Result<T, E>,
) -> Result<Lent<T, E>, Fault> {
    let work = account.remaining_work();
    let limits = Limits {
        arithmetic_steps: work,
        integer_exponent: 4096,
        output_bytes: 16 * 1024 * 1024,
        ..exact_limits(work)
    };
    lend_within(account, limits, |budget| {
        let mut store = Cas::new(budget.limits().clone())?;
        call(&mut store, budget)
    })
}

fn exact_limits(work: u64) -> Limits {
    Limits {
        work,
        component_bits: 4096,
        intermediate_bits: 8192,
        literal_bytes: 2470,
        ..Limits::default()
    }
}

/// A half may also stop for a reason of its own. Whatever the end, the account takes the work first,
/// so its refusal comes before any answer or stop (´alg:pnfirst:admission-stop´).
fn lend_within<T, E: From<NrzFault>>(
    account: &mut Account,
    limits: Limits,
    call: impl FnOnce(&mut Budget) -> Result<T, E>,
) -> Result<Lent<T, E>, Fault> {
    let mut budget = match Budget::new(limits) {
        Ok(budget) => budget,
        Err(fault) => {
            return Ok(Lent {
                answer: Err(fault.into()),
                used: 0,
            });
        }
    };
    let answer = call(&mut budget);
    let used = budget.usage().work;
    account.child_work(used)?;
    Ok(Lent { answer, used })
}

#[cfg(test)]
pub(super) mod questions;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Usage, values::Operation};
    use nrz_cas::{
        FaultKind, Location,
        domain::HeaderDraft,
        limits::BudgetKind,
        syntax::{Draft, Environment},
    };

    const HERE: Location = Location::new("question");

    #[derive(Debug)]
    enum Stop {
        Own,
        Nrz(NrzFault),
    }

    impl From<NrzFault> for Stop {
        fn from(fault: NrzFault) -> Self {
            Self::Nrz(fault)
        }
    }

    /// Two of 21 units are spent, so that 19 are left to lend.
    fn started() -> Account {
        let mut account = Account::new(
            Operation::Check,
            Usage {
                work: 21,
                ..Usage::default()
            },
        );
        account.debit(0, 0, 2).unwrap();
        account
    }

    /// Claim: An exact call keeps its limits, and a question has its own in budget and store alike.
    /// Evidence: Both limits written out by hand with 19 units left. A store at the defaults would pass
    /// small questions and refuse larger ones. So a second budget with ample work asks the store, which has to
    /// stop it at 19.
    /// (´req:pnfirst:reserve´) (´dec:pnfirst:finite´) ´claim:pnfirst:question-limits´
    /// ´test:unit:question-limits´
    #[test]
    fn question_limits() {
        let mut account = started();
        let exact = Limits {
            work: 19,
            component_bits: 4096,
            intermediate_bits: 8192,
            literal_bytes: 2470,
            ..Limits::default()
        };
        let lent = lend(&mut account, |budget| {
            assert_eq!(budget.limits(), &exact);
            Ok(())
        })
        .unwrap();
        lent.answer.unwrap();
        let question = Limits {
            arithmetic_steps: 19,
            integer_exponent: 4096,
            output_bytes: 16_777_216,
            ..exact
        };
        let lent = lend_question::<(), NrzFault>(&mut account, |store, budget| {
            assert_eq!(budget.limits(), &question);
            let header = [Draft::Header(HeaderDraft::Core(Environment::default()))];
            let mut ample = Budget::new(Limits::default())?;
            let fault = store.admit(&header, &mut ample).unwrap_err();
            assert!(matches!(
                fault.kind,
                FaultKind::Exhausted {
                    budget: BudgetKind::Work,
                    limit: 19,
                    ..
                }
            ));
            Ok(())
        })
        .unwrap();
        lent.answer.unwrap();
    }

    /// Claim: However a question ends, its work is paid once, and a refusal by the account comes first.
    /// Evidence: An answer, a stop of the half and a refusal by nrz spend 3, 5 and 7 units. A limit that is
    /// not lowered, a stop that leaves before it is paid and a lost prefix each give another sum.
    /// (´alg:pnfirst:admission-stop´) ´claim:pnfirst:question-work´
    /// ´test:unit:question-work´
    #[test]
    fn question_work() {
        let mut account = started();
        let answered = lend_question::<_, Stop>(&mut account, |_, budget| {
            budget.work(3, HERE)?;
            Ok(17)
        })
        .unwrap();
        assert!(matches!(answered.answer, Ok(17)));
        assert_eq!((answered.used, account.usage().work), (3, 5));

        let own = lend_question::<(), Stop>(&mut account, |_, budget| {
            budget.work(5, HERE)?;
            Err(Stop::Own)
        })
        .unwrap();
        assert!(matches!(own.answer, Err(Stop::Own)));
        assert_eq!((own.used, account.usage().work), (5, 10));

        let refused = lend_question::<(), Stop>(&mut account, |_, budget| {
            budget.work(7, HERE)?;
            budget.work(5, HERE)?;
            Ok(())
        })
        .unwrap();
        let Err(Stop::Nrz(fault)) = refused.answer else {
            panic!("expected the refusal by nrz");
        };
        assert_eq!(fault.location, HERE);
        assert!(matches!(
            fault.kind,
            FaultKind::Exhausted {
                budget: BudgetKind::Work,
                limit: 11,
                needed: 12,
                ..
            }
        ));
        assert_eq!((refused.used, account.usage().work), (7, 17));

        // A right loan cannot exceed the four units left. One of five shows which refusal comes first.
        let refused = lend_within::<(), Stop>(&mut account, exact_limits(5), |budget| {
            budget.work(5, HERE)?;
            Err(Stop::Own)
        });
        let Err(fault) = refused else {
            panic!("expected the refusal by the account");
        };
        assert_eq!(fault.predicate, "limit");
        assert_eq!((fault.spent.work, fault.child_work), (17, 15));
    }
}
