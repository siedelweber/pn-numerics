//! The same fixed questions enter each route separately (´verif:pninside:exchange´).
//! Only the account and loan are common to both calculations.

use crate::epoch::reason::Reason;
mod adapters;
pub(in crate::epoch) mod gain;
mod reports;
mod requests;
mod rows;

use crate::epoch::{
    account::{Account, Limits as CallLimits, Receipt, Usage},
    leaves::place,
    values::*,
};
use nrz_cas::{
    Cas, Fault as NrzFault, Rational,
    enclosure::*,
    limits::{Budget, Limits},
};
use std::cmp::Ordering::Greater;
use std::panic::{AssertUnwindSafe, catch_unwind};

type Answer = (Pair, Option<bool>);
type Reading = Option<Answer>;

/// The request alone, the whole half, one width at this precision, one changed report or one entry of `rows::CHANGES`.
#[derive(Clone, Copy, Debug)]
enum Entry {
    Q,
    H,
    W(u32),
    R(reports::Change),
    C(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Expect {
    Request,
    /// The range inside the answer, the least and the greatest width, and the comparison.
    Contains([&'static str; 2], [&'static str; 2], Option<bool>),
    Box,
    Negative,
    Equal,
    /// Both ends exactly, without a comparison.
    Ends(&'static str, &'static str),
    Next,
    Certificate(bool),
    Identity,
    Refusal,
    Size,
    Unsupported,
    Interrupted,
    Precision,
    /// The refused debit for the visits, then the one for both texts.
    Visits(u64),
    Storage,
    /// Work spent inside the loan: a debit written out, one unit above what is left, any above it.
    Debit(u64),
    Spent,
    Loan,
}

struct Row {
    name: &'static str,
    question: Question,
    visits: u64,
    entry: Entry,
    expect: Expect,
    work: u64,
}

const AMPLE: u64 = 1_000_000_000;

fn reader() -> Budget {
    Budget::new(Limits::default()).unwrap()
}

fn rational(s: &str, b: &mut Budget) -> Rational {
    Rational::parse(s, b).unwrap()
}

/// Equal neighbours count as ascending.
pub(in crate::epoch) fn ascending(numbers: &[&str]) {
    // The tiny weight still has its original 2049-bit denominator (´verif:pnwidth:score-stop´).
    let b = &mut Budget::new(super::exact_limits(AMPLE)).unwrap();
    for pair in numbers.windows(2) {
        let order = rational(pair[0], b).compare(&rational(pair[1], b), b).unwrap();
        assert_ne!(order, Greater, "{} is above {}", pair[0], pair[1]);
    }
}

/// The contained range and the width are fixed before the call. A wrong sign, exchanged ends
/// or a false comparison panics inside this row.
fn check_answer(expect: Expect, (ends, holds): &Answer) {
    use Expect::*;
    let (l, h) = (ends.lower.0.as_str(), ends.upper.0.as_str());
    let truth = match expect {
        Contains([lo, hi], [least, most], truth) => {
            ascending(&[l, lo, hi, h]);
            let b = &mut reader();
            let width = rational(h, b).sub(&rational(l, b), b).unwrap();
            ascending(&[least, &width.exact_string(b).unwrap(), most]);
            truth
        }
        Box => {
            ascending(&["-775/1792", l, "-3/7"]);
            ascending(&["1/5", h, "261/1280"]);
            Some(true)
        }
        Negative => {
            ascending(&[l, "-6"]);
            ascending(&["-3", h]);
            assert!(h.starts_with('-'), "{h} is not below zero");
            Some(true)
        }
        Equal => {
            assert_eq!(l, "0");
            ascending(&["2", h]);
            Some(false)
        }
        Ends(lower, upper) => {
            assert_eq!((l, h), (lower, upper));
            None
        }
        _ => panic!("unexpected answer {ends:?} {holds:?}"),
    };
    assert_eq!(*holds, truth, "comparison");
}

/// One comparison covers the whole stop, so that no field can differ unseen. No stop here shows evidence.
pub(in crate::epoch) fn stop(receipt: &Receipt, kind: FaultKind, place: Place, reason: Reason, origin: Origin) -> Fault {
    Fault {
        witness: None,
        kind,
        operation: receipt.operation,
        place,
        reason,
        phase: receipt.phase,
        origin,
        spent: receipt.usage,
        child_work: receipt.child_work,
    }
}

/// The half builds the question itself, hence only a limit of the caller or of the plan is not nrz's
/// (´alg:pnfirst:admission-stop´).
fn check_fault(row: &Row, f: &Fault, receipt: &Receipt) {
    use Expect::*;
    use FaultKind::{BackendFailure, PrecisionExhausted, ResourceExhausted};
    let left = 1 + row.work - receipt.usage.work;
    let refused = |category, limit, requested| {
        ResourceExhausted(Exhausted {
            category,
            limit,
            requested,
        })
    };
    let work = |requested| refused(Category::Work, 1 + row.work, requested);
    let (kind, reason) = match row.expect {
        Identity => (BackendFailure, Reason::IDENTITY),
        Refusal => (BackendFailure, Reason::BACKEND_REFUSAL),
        Size => (FaultKind::Unsupported, Reason::SIZE),
        Unsupported => (FaultKind::Unsupported, Reason::BACKEND_REFUSAL),
        Interrupted => (FaultKind::Interrupted, Reason::BACKEND_REFUSAL),
        Precision => (PrecisionExhausted(64), Reason::PRECISION),
        Storage => (refused(Category::Storage, 131_073, 2), Reason::LIMIT),
        Visits(debit) | Debit(debit) => (work(debit), Reason::LIMIT),
        Spent => (work(left + 1), Reason::LIMIT),
        Loan => match f.kind {
            ResourceExhausted(e) if e.requested > left => (work(e.requested), Reason::LIMIT),
            _ => panic!("expected a debit above {left}, got {f:?}"),
        },
        _ => panic!("unexpected stop {f:?}"),
    };
    let (field, origin) = match row.expect {
        Visits(_) | Storage => ("account", Origin::Limit),
        Precision => ("Epoch.expression", Origin::Limit),
        _ => ("Epoch.expression", Origin::Backend),
    };
    assert_eq!(*f, stop(receipt, kind, place(Projection::Epoch, field), reason, origin));
}

/// The opening costs one unit of work and 131,072 bytes, and the row's allowance begins after it.
/// The answer is the work charged since. The visits stand in the row, apart from what nrz used.
fn run(half: Operation, row: &Row) -> u64 {
    let storage = if row.expect == Expect::Storage { 131_073 } else { AMPLE };
    let mut account = Account::new(
        half,
        CallLimits {
            work: 1 + row.work,
            storage,
            read: 0,
        },
    );
    account.open().unwrap();
    let result = match row.entry {
        Entry::H => adapters::ask(half, &row.question, &mut account).map(Some),
        Entry::W(precision) => adapters::ask_width(half, &row.question, precision, &mut account),
        _ => adapters::admit(half, row, &mut account),
    };
    let receipt = account.reply(()).receipt;
    let mut bytes = 0;
    match &result {
        Ok(Some(answer)) => {
            check_answer(row.expect, answer);
            bytes = u64::try_from(answer.0.lower.0.len() + answer.0.upper.0.len()).unwrap();
        }
        Ok(None) => assert!(
            matches!(row.expect, Expect::Next | Expect::Request | Expect::Certificate(_)),
            "neither answer nor stop"
        ),
        Err(f) => check_fault(row, f, &receipt),
    }
    let used = receipt.child_work;
    let charged = Usage {
        work: 1 + row.visits + used,
        storage: 131_072 + bytes,
        read: 0,
    };
    assert_eq!(receipt.usage, charged, "visits, the work of nrz and both texts");
    let lent = row.visits > 0 && row.work > row.visits;
    assert_eq!(used > 0, lent, "nrz works exactly where work is lent");
    row.visits + used
}

// A failed postcondition must leave the later rows and the other route observable.
fn observe(half: Operation, row: &Row) -> Result<u64, String> {
    catch_unwind(AssertUnwindSafe(|| run(half, row))).map_err(|why| {
        let reason = why
            .downcast_ref::<String>()
            .map_or_else(|| why.downcast_ref::<&str>().copied().unwrap_or("panic"), String::as_str);
        format!("{half:?} {} {:?} expected {:?}: {reason}", row.name, row.entry, row.expect)
    })
}

/// Claim: Each route must meet the independent rows even if its peer repeats its error (´verif:pninside:exchange´).
/// Evidence: Read ordered requests, literal ranges, charges and competing stops separately. A swapped
/// product spoils the sum even if both routes swap it. All failures retain their route and row.
/// ´claim:pnfirst:question-rows´
/// ´test:unit:question-rows´
#[test]
fn question_rows() {
    let mut failures = Vec::new();
    for half in [Operation::Evaluate, Operation::Check] {
        let (mut chain, mut leaf) = (AMPLE, AMPLE);
        for mut row in rows::table() {
            // Two allowances are what this half itself charged for an earlier row.
            match row.name {
                "AskSpent" => row.work = chain - 1,
                "StopLoan" => row.work = leaf,
                _ => {}
            }
            match (row.name, observe(half, &row)) {
                ("AskChain", Ok(work)) => chain = work,
                ("LeafBox", Ok(work)) => leaf = work,
                (_, Ok(_)) => {}
                (_, Err(message)) => failures.push(message),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
