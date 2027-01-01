//! Each half supplies its operation and reads its own result (´dec:pninside:arithmetic´).
//!
//! Both halves offer the same seven calls for wide arithmetic, so that one case can run on either
//! (´alg:pnwidth:wide´), (´alg:pnwidth:door-cost´).
//!
//! ```text
//! pub(crate) fn reserve_wide(account: &mut Account) -> Result<Permit, Fault>
//!
//! pub(crate) fn wide_sum(place: Place, a: &Number, b: &Number, permit: &Permit, account: &mut Account) -> Result<Number, Fault>
//!
//! pub(crate) fn wide_order(place: Place, a: &Number, b: &Number, permit: &Permit, account: &mut Account)
//!     -> Result<Ordering, Fault>
//!
//! pub(crate) fn fits(number: &Number, account: &mut Account) -> Result<bool, Fault>
//! ```
//!
//! `wide_difference`, `wide_product` and `wide_quotient` have the signature of `wide_sum`. In all of them `a` stands
//! on the left, so it is the minuend or the dividend.
//!
//! `reserve_wide` pays once, before the first wide loan of a call. Each half names the amount itself, so that one
//! wrong figure cannot reach both (´tab:pnwidth:wide´). Every call that opens a loan asks for the permit. The
//! permit does not know its account, because a route has only one and keeps both for the whole call. A case takes
//! a permit of its own for each account.
//!
//! `Number` is the type of the half, so an operand is canonical and paid, and a result can be an operand again.
//! Only the wide calls and `fits` take a wide result, because the ordinary limits can refuse it. A printed text can
//! stand in a block of up to twice its length, so each half cuts it to its length inside the loan and only then
//! pays for it (´dec:pnfirst:charges´).
//!
//! `place` is where a stop inside the loan stands, because the last comparison of Check has a place of its own
//! (´alg:pnwidth:door-stop´). A payment outside the loan stops at `account`. `fits` opens no loan. It says whether
//! the magnitudes of both components are below 2⁴⁰⁹⁶, and only this answer can choose a restart
//! (´alg:pnwidth:fits´).
//!
//! A case reads its literals with the `read` of the half on another account and forms longer numbers there by wide
//! calls. It then sees only what the call under test spends (´verif:pnwidth:wide´).
//!
//! For a question both halves offer the same six functions, so that one control can run on either.
//!
//! ```text
//! pub(super) fn ask(question: &Question, account: &mut Account) -> Result<(Pair, Option<bool>), Fault>
//!
//! pub(crate) fn ask_width(question: &Question, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
//!
//! pub(crate) fn gain(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
//!
//! pub(crate) fn activation(s: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
//!
//! pub(crate) fn root(x: &Number, y: &Number, precision: u32, account: &mut Account) -> Result<Option<Pair>, Fault>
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
//! (´arg:pnderiv:gain-formula´), `activation` the one for the influence of the clamped standing `s`
//! (´alg:pnwidth:one-activation´) and `root` the one for the weight √x·√y of two magnitudes
//! (´alg:pnwidth:bases´). All three ask through `ask_width`. Each half accepts the precisions of both
//! routes, and any other stops each of the four before the first payment. A range that is missing or too wide
//! is no stop, and all four give `None` for it (´tab:pnwidth:answer´). They are for the routes and so as
//! visible as the exact calls.
//!
//! `s`, `x` and `y` have been read and found positive before. `Number` is a type of the half, so a case keeps
//! `s` as a fraction, and each half reads it with its own `read` on another account. The case then sees only
//! what the call spends.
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

/// Distinguish the two canonical pair errors before any receiver merges causes.
/// (´tab:pnextract:lost-causes´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaultClass {
    /// Literal syntax or a zero denominator.
    InvalidPair,
    /// Another pinned invalid code.
    Invalid,
    /// An admitted exhaustion reason, independent of the budget charged.
    Exhausted,
}

/// Sort every pinned code by name; no arm stands for the rest. Sorting a new code fixes its answer
/// at every receiver, so read each of them before choosing its class (´arg:pnextract:remainder´).
/// (´tab:pnextract:lost-causes´)
pub(crate) fn fault_class(kind: nrz_cas::FaultKind) -> FaultClass {
    use nrz_cas::{Exhaustion, FaultKind, InvalidCode};
    match kind {
        FaultKind::Invalid(code) => match code {
            InvalidCode::Literal | InvalidCode::ZeroDenominator => FaultClass::InvalidPair,
            InvalidCode::UnsupportedCertificate
            | InvalidCode::DecisionOptionMismatch
            | InvalidCode::DecisionBox
            | InvalidCode::DecisionBoundaryIntersection
            | InvalidCode::DecisionOutsideRegion
            | InvalidCode::DecisionIntegerRange
            | InvalidCode::DecisionMaterializationCapacity
            | InvalidCode::DecisionPartitionOverlap
            | InvalidCode::DecisionPartitionOutsideDomain
            | InvalidCode::StrictSignUnavailable
            | InvalidCode::JacobianReadingCycle
            | InvalidCode::JacobianFixedSource
            | InvalidCode::JacobianDuplicateSource
            | InvalidCode::JacobianDomain
            | InvalidCode::ReuseKeyMismatch
            | InvalidCode::ReadingSingular
            | InvalidCode::ReadingNonsingularity
            | InvalidCode::DependencyWitness
            | InvalidCode::SelectionExpected
            | InvalidCode::SelectionBase
            | InvalidCode::SelectionDeclaration
            | InvalidCode::SelectionDefinition
            | InvalidCode::SelectionShape
            | InvalidCode::SelectionOutOfRange
            | InvalidCode::SelectionDuplicate
            | InvalidCode::SelectionOrder
            | InvalidCode::ReadingShape
            | InvalidCode::ReadingDefinition
            | InvalidCode::ReadingUnrelated
            | InvalidCode::ReadingMismatch
            | InvalidCode::SpaceRegistrationUnavailable
            | InvalidCode::SpacePlacementUnavailable
            | InvalidCode::AmbientSpaceAmbiguous
            | InvalidCode::SymbolSortMismatch
            | InvalidCode::AmbientSpaceMismatch
            | InvalidCode::PullbackMultipleZero
            | InvalidCode::PullbackIncompleteZeros
            | InvalidCode::PullbackMapMismatch
            | InvalidCode::AnalyticDisagreement
            | InvalidCode::DistributionPointValue
            | InvalidCode::DistributionProductUndefined
            | InvalidCode::TestSpaceMismatch
            | InvalidCode::UnknownTotality
            | InvalidCode::PendingPremise
            | InvalidCode::OverlapConflict
            | InvalidCode::CoverageHole
            | InvalidCode::UndefinedPower
            | InvalidCode::Span
            | InvalidCode::ForeignHandle
            | InvalidCode::Reference
            | InvalidCode::Scope
            | InvalidCode::Sort
            | InvalidCode::Context
            | InvalidCode::Policy
            | InvalidCode::SourceConflict
            | InvalidCode::OccurrenceParent
            | InvalidCode::Receipt
            | InvalidCode::Encoding
            | InvalidCode::Rule
            | InvalidCode::EndpointMismatch
            | InvalidCode::ConditionMismatch
            | InvalidCode::UnsupportedVersion
            | InvalidCode::UnsupportedFragment
            | InvalidCode::PolynomialFragment
            | InvalidCode::CoefficientField
            | InvalidCode::ZeroPolynomial
            | InvalidCode::RefutedDomain
            | InvalidCode::EmptyDomain => FaultClass::Invalid,
        },
        FaultKind::Exhausted { reason, .. } => match reason {
            Exhaustion::Limit | Exhaustion::ArithmeticRange | Exhaustion::Allocation | Exhaustion::Capacity => {
                FaultClass::Exhausted
            }
        },
    }
}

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

mod permit {
    use super::{Account, Fault};

    /// Its field is private here, so that even a half gets one only by paying (´alg:pnwidth:wide´).
    #[derive(Debug)]
    pub(crate) struct Permit(());

    impl Permit {
        pub(super) fn reserve(account: &mut Account, bytes: u64) -> Result<Self, Fault> {
            account.debit(0, bytes, 0)?;
            Ok(Self(()))
        }
    }
}

pub(crate) use permit::Permit;

/// Only the three ceilings for the door differ from an ordinary loan (´req:pninside:door-space´).
fn lend_wide<T>(
    _permit: &Permit,
    account: &mut Account,
    call: impl FnOnce(&mut Budget) -> Result<T, NrzFault>,
) -> Result<Lent<T>, Fault> {
    let limits = Limits {
        component_bits: 16_384,
        intermediate_bits: 32_768,
        literal_bytes: 9868,
        ..exact_limits(account.remaining_work())
    };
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
            }
            .into(),
        );
        account.debit(0, 0, 2).unwrap();
        account
    }

    /// Claim: A half gets a permit only by paying the storage that it names (´tab:pnwidth:wide´).
    /// Evidence: With 17 bytes left a request for 18 has to end like the same debit at the account, and one for 17
    /// has to spend them all. An ignored refusal, an amount fixed here and a second or partial payment each show.
    /// ´claim:pnwidth:permit´
    /// ´test:unit:permit´
    #[test]
    fn permit() {
        let limits = Usage {
            storage: 17,
            ..Usage::default()
        };
        let mut account = Account::new(Operation::Check, limits.into());
        let refused = Permit::reserve(&mut account, 18).unwrap_err();
        assert_eq!(refused, account.debit(0, 18, 0).unwrap_err());
        Permit::reserve(&mut account, 17).unwrap();
        assert_eq!(account.usage(), limits);
    }

    /// Claim: A wide loan raises three limits for its one call and books its work once (´req:pninside:door-space´).
    /// Evidence: Both sets of limits are written out by hand. Three of 19 units are spent inside, so the ordinary loan
    /// that follows has to lend 16 under the old limits. A limit that is wrong or stays raised shows, and so does work
    /// that is lost or booked twice.
    /// (´verif:pnwidth:wide´) ´claim:pnwidth:wide-limits´
    /// ´test:unit:wide-limits´
    #[test]
    fn wide_limits() {
        let mut account = started();
        let permit = Permit::reserve(&mut account, 0).unwrap();
        let wide = Limits {
            work: 19,
            component_bits: 16_384,
            intermediate_bits: 32_768,
            literal_bytes: 9868,
            ..Limits::default()
        };
        let lent = lend_wide(&permit, &mut account, |budget| {
            assert_eq!(budget.limits(), &wide);
            budget.work(3, HERE)
        })
        .unwrap();
        lent.answer.unwrap();
        assert_eq!(lent.used, 3);
        let ordinary = Limits {
            work: 16,
            component_bits: 4096,
            intermediate_bits: 8192,
            literal_bytes: 2470,
            ..Limits::default()
        };
        let lent = lend(&mut account, |budget| {
            assert_eq!(budget.limits(), &ordinary);
            Ok(())
        })
        .unwrap();
        lent.answer.unwrap();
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
        assert_eq!(fault.predicate.code(), "limit");
        assert_eq!((fault.spent.work, fault.child_work), (17, 15));
    }
}
