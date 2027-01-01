//! Both ends of the stamp sum in wide arithmetic, before anything is compared with the threshold (´alg:pnwidth:start´).
//! Each side reads the size of every product and partial sum in its first pass. Only an excess leads to the second one on
//! the grid (´alg:pnwidth:side´). The gates ask for both ends once in every epoch that has acts and is solvent.

use crate::epoch::reason::Reason;
use std::cmp::Ordering::{self, Greater, Less};

use super::super::arithmetic::Permit;
use super::super::ordering;
use super::fence::Calls;
use super::producer::{Number, fits};
use super::{Account, CURRENT, Fault, FaultKind, Input, Key, Place, Support, Value, place, rows};

const DOOR: Place = place(Input, CURRENT);

/// 2⁻¹²⁸, the grid of the edition (´alg:pninside:stamp-size´).
const STEP: &str = "1/340282366920938463463374607431768211456";

/// Actor, reduced standing and current count.
type Writer<'a> = (&'a Key, &'a Support, &'a Value);

#[derive(Clone, Copy)]
enum Side {
    Lower,
    Upper,
}

impl Side {
    /// A paid copy of the original end.
    fn end(self, stamp: &Support, a: &mut Account) -> Result<Number, Fault> {
        let text = match (self, stamp) {
            (_, Support::Exact(value)) => &value.number,
            (Self::Lower, Support::Range(range)) => &range.lower,
            (Self::Upper, Support::Range(range)) => &range.upper,
        };
        Number::paid(&text.0, a)
    }

    /// Whether a number in this order to another one lies further out than that one. Equality does not.
    fn extends(self, order: Ordering) -> bool {
        matches!((self, order), (Self::Lower, Less) | (Self::Upper, Greater))
    }
}

// A range with equal ends is a point too. The texts are canonical, so equal numbers have equal bytes (´alg:pnwidth:side´).
fn all_points(a: &mut Account, writers: &[Writer<'_>]) -> Result<bool, Fault> {
    for &(_, stamp, _) in writers {
        a.visit()?;
        if let Support::Range(range) = stamp
            && !a.equal(range.lower.0.as_bytes(), range.upper.0.as_bytes())?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

struct Term<'a> {
    actor: &'a Key,
    product: Number,
}

fn term_order(a: &mut Account, left: &Term<'_>, right: &Term<'_>, calls: Calls<'_>) -> Result<Ordering, Fault> {
    match calls.order(&left.product, &right.product, a)? {
        Ordering::Equal => ordering::compare(a, (left.actor, None), (right.actor, None)),
        order => Ok(order),
    }
}

// Exact comparisons can stop the call. Keep a max heap so each comparison can return its own fault. Inserting each
// term into an ordered list would be shorter, but moves a number of rows that grows with the square and is not paid.
fn sift(a: &mut Account, terms: &mut [Term<'_>], mut root: usize, calls: Calls<'_>) -> Result<(), Fault> {
    while root < terms.len() / 2 {
        a.visit()?;
        let mut child = 2 * root + 1;
        if child + 1 < terms.len() && term_order(a, &terms[child], &terms[child + 1], calls)? == Ordering::Less {
            child += 1;
        }
        if term_order(a, &terms[root], &terms[child], calls)? != Ordering::Less {
            break;
        }
        terms.swap(root, child);
        root = child;
    }
    Ok(())
}

// Weight first, then add by product and break ties by Actor key (´alg:pninside:stamp-size´).
fn sort_terms(a: &mut Account, terms: &mut [Term<'_>], calls: Calls<'_>) -> Result<(), Fault> {
    let mut longest = 0;
    for term in terms.iter() {
        a.visit()?;
        longest = longest.max(term.product.text().len());
    }
    a.order(terms.len(), longest)?;
    for root in (0..terms.len() / 2).rev() {
        sift(a, terms, root, calls)?;
    }
    for end in (1..terms.len()).rev() {
        terms.swap(0, end);
        sift(a, &mut terms[..end], 0, calls)?;
    }
    Ok(())
}

// None is a completed excess and nothing else, so no refusal can choose the second pass (´alg:pnwidth:fits´). The first
// excess decides, even if a later term would cancel it (´alg:pninside:stamp-size´).
fn exact(a: &mut Account, calls: Calls<'_>, writers: &[Writer<'_>], side: Side) -> Result<Option<Number>, Fault> {
    let mut terms = rows::<Term<'_>>(a, writers.len())?;
    for &(actor, stamp, count) in writers {
        a.visit()?;
        let end = side.end(stamp, a)?;
        let n = Number::paid(&count.number.0, a)?;
        let product = calls.product(&end, &n, a)?;
        if !fits(&product, a)? {
            return Ok(None);
        }
        terms.push(Term { actor, product });
    }
    sort_terms(a, &mut terms, calls)?;
    let mut total = calls.literal(a, "0")?;
    for term in &terms {
        a.visit()?;
        total = calls.sum(&total, &term.product, a)?;
        if !fits(&total, a)? {
            return Ok(None);
        }
    }
    Ok(Some(total))
}

// Each end is rounded before its weight. Rounding the product instead would give a narrower sum than the edition fixes
// (´alg:pninside:stamp-size´). All terms are multiples of 2⁻¹²⁸, so their order is free and no size is read any more.
fn restart(a: &mut Account, calls: Calls<'_>, writers: &[Writer<'_>], k: &Number, side: Side) -> Result<Number, Fault> {
    let mut total = calls.literal(a, "0")?;
    let step = calls.literal(a, STEP)?;
    for &(_, stamp, count) in writers {
        a.visit()?;
        let end = side.end(stamp, a)?;
        let rounded = calls.outward(a, &end, &step, matches!(side, Side::Upper))?;
        let n = Number::paid(&count.number.0, a)?;
        let term = calls.product(&rounded, &n, a)?;
        total = calls.sum(&total, &term, a)?;
    }
    // The mean of the original ends lies between them, that of the rounded ones need not (´arg:pninside:door-grid´).
    let mut extreme = None;
    for &(_, stamp, _) in writers {
        a.visit()?;
        let end = side.end(stamp, a)?;
        let further = match &extreme {
            Some(previous) => side.extends(calls.order(&end, previous, a)?),
            None => true,
        };
        if further {
            extreme = Some(end);
        }
    }
    let extreme = extreme.ok_or_else(|| a.fault(FaultKind::BackendFailure, DOOR, Reason::IDENTITY))?;
    let limit = calls.product(&extreme, k, a)?;
    let outside = side.extends(calls.order(&total, &limit, a)?);
    Ok(if outside { limit } else { total })
}

/// The lower and the upper end, or the stop. The rows stand in Actor order, and k is the sum of their counts.
///
/// If every stamp is a point, both sides share the first pass and also its excess. A second pass has a direction and a
/// limit of its own (´alg:pnwidth:side´). Inverted ends are a stop of this sum, so it compares them itself
/// (´alg:pnwidth:door-stop´). Two copies of one total need no comparison.
pub(in crate::epoch) fn sum_ends(
    account: &mut Account,
    permit: &Permit,
    rows: &[(&Key, &Support, &Value)],
    k: &Value,
) -> Result<(Number, Number), Fault> {
    let calls = Calls {
        at: DOOR,
        permit: Some(permit),
    };
    let k = Number::paid(&k.number.0, account)?;
    let zero = calls.literal(account, "0")?;
    if calls.order(&k, &zero, account)? != Greater || rows.is_empty() {
        return Err(account.fault(FaultKind::BackendFailure, DOOR, Reason::IDENTITY));
    }
    let points = all_points(account, rows)?;
    let lower = match exact(account, calls, rows, Side::Lower)? {
        Some(total) if points => {
            let copy = Number::paid(total.text(), account)?;
            return Ok((total, copy));
        }
        Some(total) => total,
        None => restart(account, calls, rows, &k, Side::Lower)?,
    };
    let kept = if points {
        None
    } else {
        exact(account, calls, rows, Side::Upper)?
    };
    let upper = match kept {
        Some(total) => total,
        None => restart(account, calls, rows, &k, Side::Upper)?,
    };
    if calls.order(&lower, &upper, account)? == Greater {
        return Err(account.fault(FaultKind::BackendFailure, DOOR, Reason::IDENTITY));
    }
    Ok((lower, upper))
}

#[cfg(test)]
mod tests {
    use super::super::tests::limits;
    use super::super::{Limits, Operation, Quantity, producer};
    use super::*;
    use crate::epoch::fixtures::{key, ratio, value};

    /// Claim: Equal weighted rates enter the sum in Actor key order.
    /// Evidence: The three products include two equal fractions on either side of a smaller one.
    /// ´claim:pnfirst:evaluate-stamp-ties´
    /// ´test:unit:evaluate-stamp-ties´
    #[test]
    fn evaluate_stamp_ties() -> Result<(), Fault> {
        let mut account = Account::new(Operation::Evaluate, limits());
        let calls = Calls { at: DOOR, permit: None };
        let actors = ["A", "B", "C"].map(|name| key(Key::ACTOR, name));
        let mut terms = [(0, "2"), (2, "1"), (1, "2")].map(|(i, text)| Term {
            actor: &actors[i],
            product: calls.literal(&mut account, text).unwrap(),
        });
        sort_terms(&mut account, &mut terms, calls)?;
        assert_eq!(terms.map(|term| term.actor), [&actors[2], &actors[0], &actors[1]]);
        Ok(())
    }

    /// Claim: Both passes pay once for every row, visit, text, size reading and proposal, and the shared end as a copy.
    /// Evidence: Counted by hand from the tariff, beside the reservation and outside the loans. One half and one third
    /// share their pass. Their texts take 26 bytes, namely k and two zeros, two ends, two counts, two products, two partial
    /// sums and the copy. The work is two visits for the points, two rows, two products and two additions at one visit and
    /// 1+20+20 for the size each, and for the sort two visits, 2·2 and one step of the heap, together 179. Then three halves
    /// restart. The end lies on the grid, so the search ends at its first midpoint after 0, 1, 2, a gap of 1 and twice 1/2.
    /// With k, zero, the step, the end twice, the count, term, sum and limit that makes 69 bytes and four visits. A second
    /// reservation, a repeated pass or anything that is free changes a sum, although every end stays right.
    /// (´alg:pnwidth:door-cost´) (´tab:pnfirst:charges´) ´claim:pnwidth:evaluate-door-payments´
    /// ´test:unit:door-payments´
    #[test]
    fn door_payments() {
        let date = key(Key::BOUNDARY, "now");
        let count = |n| value(Quantity::Count, n, &date, &date);
        let stamp = |n| Support::Exact(Box::new(ratio(n, &date)));
        let (first, second) = (key(Key::ACTOR, "A"), key(Key::ACTOR, "B"));
        let (half, third) = (stamp("1/2"), stamp("1/3"));
        let (one, two, three) = (count("1"), count("2"), count("3"));
        let open = || {
            let limits = Limits {
                storage: 1 << 21,
                work: 1_000_000_000,
                ..Limits::default()
            };
            let mut a = Account::new(Operation::Evaluate, limits);
            let permit = producer::reserve_wide(&mut a).unwrap();
            (a, permit)
        };
        let spent = |a: Account| {
            let receipt = a.reply(()).receipt;
            (receipt.usage.storage - 1_048_576, receipt.usage.work - receipt.child_work)
        };

        let (mut a, permit) = open();
        let writers = [(&first, &half, &one), (&second, &third, &one)];
        let (lower, upper) = sum_ends(&mut a, &permit, &writers, &two).unwrap();
        assert_eq!((lower.text(), upper.text()), ("5/6", "5/6"));
        let terms = u64::try_from(2 * size_of::<Term<'_>>()).unwrap();
        assert_eq!(spent(a), (terms + 26, 179));

        let (mut a, permit) = open();
        let calls = Calls {
            at: DOOR,
            permit: Some(&permit),
        };
        let k = Number::paid("3", &mut a).unwrap();
        let end = restart(&mut a, calls, &[(&first, &half, &three)], &k, Side::Lower).unwrap();
        assert_eq!(end.text(), "3/2");
        assert_eq!(spent(a), (69, 4));
    }
}
