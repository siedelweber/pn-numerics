//! Recover both ends of Check's stamp sum (´alg:pnwidth:side´) and judge the door by them (´alg:pnwidth:door-test´).

use super::super::arithmetic::{
    Permit,
    verifier::{fits, read, wide_order, wide_product, wide_sum},
};
use super::books::keep_list;
use super::fence::round_end;
use super::{
    Account, Check, Checked, Comparison, Fraction, Key, Number, Relation, Support, Tested, Value, Verdict, computed,
    computed_range, field, literal, mistake, number, prove,
};
use crate::epoch::reason::Reason;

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

/// The rows arrive in Actor order and the merge takes the left one on a tie, so that no key has to be compared
/// (´alg:pninside:stamp-size´).
fn by_product<'a>(
    account: &mut Account,
    permit: &Permit,
    products: &'a [(Number, &'a Key)],
) -> Checked<Vec<&'a (Number, &'a Key)>> {
    let place = field("entering.current");
    let mut order: Vec<&(Number, &Key)> = keep_list(account, products.len())?;
    order.extend(products);
    let mut buffer = keep_list(account, products.len())?;
    let mut width = 1;
    while width < order.len() {
        for run in order.chunks(2 * width) {
            let (mut left, mut right) = run.split_at(width.min(run.len()));
            while let (Some((&x, after_x)), Some((&y, after_y))) = (left.split_first(), right.split_first()) {
                account.visit()?;
                if wide_order(place, &x.0, &y.0, permit, account)?.is_gt() {
                    buffer.push(y);
                    right = after_y;
                } else {
                    buffer.push(x);
                    left = after_x;
                }
            }
            buffer.extend_from_slice(left);
            buffer.extend_from_slice(right);
        }
        std::mem::swap(&mut order, &mut buffer);
        buffer.clear();
        width *= 2;
    }
    Ok(order)
}

/// Only a completed size test on a reduced answer can discard the prefix (´tab:pnwidth:side´).
fn first_pass(account: &mut Account, permit: &Permit, rows: &[Row<'_>], side: Side) -> Checked<Option<Number>> {
    let place = field("entering.current");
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
    let order = by_product(account, permit, &products)?;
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
    let place = field("entering.current");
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
    let place = field("entering.current");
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

impl Check {
    /// The upper end is asked only after the lower one misses. If both are one number, that miss is a failure already
    /// (´tab:pnwidth:door´). Whether they are one also gives the sum its form (´def:pnwidth:aggregates´).
    pub(super) fn door(&mut self, permit: &Permit, now: &Key, (low, high): (Number, Number), limit: Number) -> Checked {
        let place = field("present.policy");
        let account = &mut self.account;
        let single = account.equal(low.text().as_bytes(), high.text().as_bytes())?;
        let verdict = if wide_order(place, &low, &limit, permit, account)?.is_ge() {
            Verdict::Pass
        } else if single || wide_order(place, &high, &limit, permit, account)?.is_lt() {
            Verdict::Fail
        } else {
            Verdict::Indecisive
        };
        let left = if single {
            computed(account, now, low)?
        } else {
            computed_range(account, now, low, high)?
        };
        let right = computed(account, now, limit)?;
        let passes = verdict == Verdict::Pass;
        self.witness(Comparison::Tested(Tested {
            subject: None,
            left,
            relation: Relation::GreaterEqual,
            right,
            verdict,
        }))?;
        prove(&self.account, passes, place, Reason::DOOR)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{probe, verifier::reserve_wide};
    use super::*;
    use crate::epoch::{
        account::Limits,
        fixtures::{key, power, ratio, value},
        values::{Operation, Quantity, RangeSupport},
    };

    /// Claim: The door asks for the upper end only where it can change the verdict, and pays once for all that it shows
    /// (´alg:pnwidth:door-test´), (´tab:pnfirst:charges´).
    /// Evidence: The comparisons that are due are measured alone on another account. An upper end that is asked in
    /// advance, or asked although it is the lower one, adds to them, and one that is left out is missing. Beside them one
    /// work reads whether both ends are one number, and one each builds the two operands and the comparison. The storage
    /// is that of these three rows and of four boundary names, because the numbers were paid before.
    /// ´claim:pnwidth:check-door-orders´
    /// ´test:unit:check-door-orders´
    #[test]
    fn check_door_orders() {
        let now = key(Key::BOUNDARY, "now");
        let place = field("present.policy");
        let limits = Limits {
            storage: 2_000_000,
            work: 1_000_000,
            read: 0,
        };
        for (high, d, expected, due) in [
            ("2", "1", Verdict::Pass, 1),
            ("2", "2", Verdict::Indecisive, 2),
            ("2", "3", Verdict::Fail, 2),
            ("1", "2", Verdict::Fail, 1),
        ] {
            let sum = if high == "1" {
                size_of::<Value>()
            } else {
                size_of::<RangeSupport>()
            };
            let mut meter = Account::new(Operation::Check, limits);
            let loan = reserve_wide(&mut meter).unwrap();
            let [low, high, limit] = ["1", high, d].map(|n| literal(&mut meter, place, n).unwrap());
            let start = meter.usage().work;
            for end in [&low, &high].into_iter().take(due) {
                let _ = wide_order(place, end, &limit, &loan, &mut meter).unwrap();
            }
            let orders = meter.usage().work - start;
            let mut check = Check::new(limits);
            let permit = reserve_wide(&mut check.account).unwrap();
            let reserved = check.account.usage().storage;
            let result = check.door(&permit, &now, (low, high), limit);
            assert_eq!(result.is_ok(), expected == Verdict::Pass);
            let [Comparison::Tested(test)] = check.evidence.as_slice() else {
                panic!("expected one door comparison");
            };
            assert_eq!(test.verdict, expected);
            let receipt = check.account.reply(()).receipt;
            assert_eq!(receipt.child_work, orders, "threshold {d}");
            assert_eq!(receipt.usage.work - orders, 4);
            let rows = sum + size_of::<Value>() + size_of::<Comparison>();
            assert_eq!(receipt.usage.storage - reserved, (rows + 4 * "now".len()) as u64);
        }
    }

    /// Claim: Equal products keep Actor order across merge runs (´tab:pnwidth:side´).
    /// Evidence: The two ones meet at the last merge. Choosing the right one first leaves every sum as it is but puts the
    /// third Actor ahead of the second.
    /// ´claim:pnwidth:check-product-ties´
    /// ´test:unit:check-product-ties´
    #[test]
    fn check_product_ties() {
        let mut account = Account::new(
            Operation::Check,
            Limits {
                storage: 2_000_000,
                work: 1_000_000,
                read: 0,
            },
        );
        let permit = reserve_wide(&mut account).unwrap();
        let place = field("entering.current");
        let actors = ["A", "B", "C"].map(|name| key(Key::ACTOR, name));
        let products = [("2", &actors[0]), ("1", &actors[1]), ("1", &actors[2])]
            .map(|(text, actor)| (literal(&mut account, place, text).unwrap(), actor));
        let Ok(order) = by_product(&mut account, &permit, &products) else {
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
            Limits {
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
