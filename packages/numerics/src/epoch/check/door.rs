//! Recover Check's two stamp totals before comparing with the scaled threshold (´alg:pnwidth:side´).
//! The entry still takes its ordinary sum from books.rs (´tab:pnwidth:controls´).

use super::super::arithmetic::{
    Permit,
    verifier::{fits, read, wide_order, wide_product, wide_sum},
};
use super::{
    Account, Checked, Fraction, Key, Number, Support, Value,
    books::{by_product, keep_list},
    fence::round_end,
    field, literal, mistake, number,
};

type Row<'a> = (&'a Key, &'a Support, &'a Value);

#[derive(Clone, Copy)]
enum Side {
    Lower,
    Upper,
}

impl Side {
    fn end(self, support: &Support) -> &Fraction {
        match (self, support) {
            (_, Support::Exact(value)) => &value.number,
            (Self::Lower, Support::Range(range)) => &range.lower,
            (Self::Upper, Support::Range(range)) => &range.upper,
        }
    }

    fn improves(self, order: std::cmp::Ordering) -> bool {
        match self {
            Self::Lower => order.is_lt(),
            Self::Upper => order.is_gt(),
        }
    }
}

// A range can also have equal canonical ends (´alg:pnwidth:side´). Pay for looking before sharing either pass.
fn all_points(account: &mut Account, rows: &[Row<'_>]) -> Checked<bool> {
    for &(_, support, _) in rows {
        account.visit()?;
        if let Support::Range(range) = support
            && !account.equal(range.lower.0.as_bytes(), range.upper.0.as_bytes())?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Only a completed size test on a reduced answer can discard the prefix (´tab:pnwidth:side´).
fn first_pass(account: &mut Account, permit: &Permit, rows: &[Row<'_>], side: Side) -> Checked<Option<Number>> {
    let place = field("Entering.current");
    let mut products = keep_list(account, rows.len())?;
    let mut longest = 0;
    for &(actor, support, count) in rows {
        account.visit()?;
        let end = read(place, side.end(support), account)?;
        let weight = number(account, place, count)?;
        let product = wide_product(place, &end, &weight, permit, account)?;
        if !fits(&product, account)? {
            return Ok(None);
        }
        longest = longest.max(product.text().len());
        products.push((product, actor));
    }
    account.order(products.len(), longest)?;
    let order = by_product(account, &products, |account, x, y| wide_order(place, x, y, permit, account))?;
    let mut total = literal(account, place, "0")?;
    for (product, _) in order {
        account.visit()?;
        total = wide_sum(place, &total, product, permit, account)?;
        if !fits(&total, account)? {
            return Ok(None);
        }
    }
    Ok(Some(total))
}

/// Start afresh in Actor order. Only the original ends bound the mean (´arg:pninside:door-grid´).
fn restart(account: &mut Account, permit: &Permit, rows: &[Row<'_>], k: &Number, side: Side) -> Checked<Number> {
    let place = field("Entering.current");
    let mut total = literal(account, place, "0")?;
    let step = literal(account, place, "1/340282366920938463463374607431768211456")?;
    for &(_, support, count) in rows {
        account.visit()?;
        let end = read(place, side.end(support), account)?;
        let rounded = round_end(account, place, &end, &step, matches!(side, Side::Upper), Some(permit))?;
        let weight = number(account, place, count)?;
        let product = wide_product(place, &rounded, &weight, permit, account)?;
        total = wide_sum(place, &total, &product, permit, account)?;
    }
    let mut extreme = None;
    for &(_, support, _) in rows {
        account.visit()?;
        let end = read(place, side.end(support), account)?;
        if let Some(first) = &extreme
            && !side.improves(wide_order(place, &end, first, permit, account)?)
        {
            continue;
        }
        extreme = Some(end);
    }
    let original = extreme.ok_or_else(|| mistake(account, place))?;
    let limit = wide_product(place, k, &original, permit, account)?;
    Ok(if side.improves(wide_order(place, &total, &limit, permit, account)?) {
        limit
    } else {
        total
    })
}

/// The caller has established the standing and supplied positive counts in Actor order (´alg:pnwidth:start´).
pub(in crate::epoch) fn sum_ends(
    account: &mut Account,
    permit: &Permit,
    rows: &[Row<'_>],
    k: &Value,
) -> Checked<(Number, Number)> {
    let place = field("Entering.current");
    let count = number(account, place, k)?;
    let zero = literal(account, place, "0")?;
    if wide_order(place, &count, &zero, permit, account)?.is_le() || rows.is_empty() {
        return Err(mistake(account, place));
    }
    let points = all_points(account, rows)?;
    let lower = match first_pass(account, permit, rows, Side::Lower)? {
        Some(total) if points => {
            account.text(total.text().len())?;
            return Ok((total.clone(), total));
        }
        Some(total) => total,
        None => restart(account, permit, rows, &count, Side::Lower)?,
    };
    // For points the failed lower pass proved excess for both. Only the rounding direction changes.
    let upper = if points {
        restart(account, permit, rows, &count, Side::Upper)?
    } else if let Some(total) = first_pass(account, permit, rows, Side::Upper)? {
        total
    } else {
        restart(account, permit, rows, &count, Side::Upper)?
    };
    // Read inversion here so a private call also reports the stop (´alg:pnwidth:door-stop´).
    if wide_order(place, &lower, &upper, permit, account)?.is_gt() {
        return Err(mistake(account, place));
    }
    Ok((lower, upper))
}

#[cfg(test)]
mod tests {
    use super::super::{probe, verifier::reserve_wide};
    use super::*;
    use crate::epoch::{
        account::Usage,
        fixtures::{key, power, ratio, value},
        values::{Operation, Quantity},
    };

    /// Claim: Equal products keep Actor order across merge runs (´tab:pnwidth:side´).
    /// Evidence: The two ones meet at the last merge. Choosing the right one first leaves every sum as it is but puts the
    /// third Actor ahead of the second. The ordinary sum names the Actor at which it stops (´tab:pnfirst:stops´).
    /// ´claim:pnwidth:check-product-ties´
    /// ´test:unit:check-product-ties´
    #[test]
    fn check_product_ties() {
        let mut account = Account::new(
            Operation::Check,
            Usage {
                storage: 2_000_000,
                work: 1_000_000,
                read: 0,
            },
        );
        let permit = reserve_wide(&mut account).unwrap();
        let place = field("Entering.current");
        let actors = ["A", "B", "C"].map(|name| key(Key::ACTOR, name));
        let products = [("2", &actors[0]), ("1", &actors[1]), ("1", &actors[2])]
            .map(|(text, actor)| (literal(&mut account, place, text).unwrap(), actor));
        let Ok(order) = by_product(&mut account, &products, |account, x, y| {
            wide_order(place, x, y, &permit, account)
        }) else {
            panic!("ordering three small products stopped");
        };
        let observed: Vec<_> = order.iter().map(|row| row.1).collect();
        assert_eq!(observed, [&actors[1], &actors[2], &actors[0]]);
    }

    /// Claim: A pass that is thrown away and both restarts pay for every row, size reading, sort and proposal
    /// (´alg:pnwidth:door-cost´).
    /// Evidence: Take only A and C of (´calc:pnwidth:crossing´). Both products fit, their sum does not. Looking for points
    /// costs 2. The list and the visits of the products cost 4 and their sizes 60 each, the sort 80 in advance and 5 for
    /// its lists and one merge, the two additions 2 and their sizes 60 and 79. Then each side visits both rows twice, and
    /// for each end it proposes one as the upper point and halves 128 times. That is 352 and twice 262, beside the work
    /// of nrz.
    /// ´claim:pnwidth:check-restart-visits´
    /// ´test:unit:check-restart-visits´
    #[test]
    fn check_restart_visits() {
        let mut account = Account::new(
            Operation::Check,
            Usage {
                storage: u64::MAX,
                work: u64::MAX,
                read: 0,
            },
        );
        let permit = reserve_wide(&mut account).unwrap();
        let now = key(Key::BOUNDARY, "now");
        let actors = ["A", "C"].map(|name| key(Key::ACTOR, name));
        // 2²⁰⁴⁸ ends in 6, so q ends in 5 and t in 7.
        let digits = power(2048);
        let head = digits.strip_suffix('6').unwrap();
        let texts = [(4, 5), (6, 7)].map(|(top, bottom)| format!("{head}{top}/{head}{bottom}"));
        let stamps = texts.map(|text| Support::Exact(Box::new(ratio(&text, &now))));
        let [one, two] = ["1", "2"].map(|count| value(Quantity::Count, count, &now, &now));
        let rows = [(&actors[0], &stamps[0], &one), (&actors[1], &stamps[1], &one)];
        probe::sum_ends(&mut account, &permit, &rows, &two).unwrap();
        let receipt = account.reply(()).receipt;
        assert_eq!(receipt.usage.work - receipt.child_work, 876);
    }
}
