//! Recover the ranges of the standings from a proved image (´alg:pninside:recover´).
//! The reading of a trial calls this once it has proved every image interval (´alg:pnwidth:recover´).

use super::super::values::Pair;
use super::books::keep_list;
use super::verifier::{difference, order, product, quotient, sum};
use super::{Account, Checked, Fault, Fraction, Number, epoch, mistake};

/// A single extreme governs every coordinate. Even an end outside its hull contributes before clipping
/// (´alg:pnwidth:radii´). The caller has proved every operand, so a paid copy is enough and no loan tests it again.
pub(super) fn recover(
    account: &mut Account,
    q: &Fraction,
    margin: &Fraction,
    rows: &[(&Pair, &Fraction, &Pair)],
) -> Checked<([Fraction; 3], Vec<Pair>)> {
    let place = epoch("Epoch.trial");
    let q = Number::paid(&q.0, account)?;
    let margin = Number::paid(&margin.0, account)?;
    let c = quotient(place, &q, &margin, account)?;
    let one = Number::paid("1", account)?;
    let d = difference(place, &one, &c, account)?;
    let mut r = Number::paid("0", account)?;
    for &(_, point, image) in rows {
        account.visit()?;
        let point = Number::paid(&point.0, account)?;
        for end in [&image.lower, &image.upper] {
            let end = Number::paid(&end.0, account)?;
            let distance = if order(place, &end, &point, account)?.is_lt() {
                difference(place, &point, &end, account)?
            } else {
                difference(place, &end, &point, account)?
            };
            if order(place, &distance, &r, account)?.is_gt() {
                r = distance;
            }
        }
    }
    let radius = quotient(place, &r, &d, account)?;
    let expansion = product(place, &c, &radius, account)?;

    // All slots precede even the first visit of the second scan (´conv:pnwidth:radii´).
    let mut reduced = keep_list(account, rows.len())?;
    for &(hull, _, image) in rows {
        account.visit()?;
        let low = Number::paid(&image.lower.0, account)?;
        let lower = difference(place, &low, &expansion, account)?;
        let high = Number::paid(&image.upper.0, account)?;
        let upper = sum(place, &high, &expansion, account)?;
        reduced.push(intersect(account, hull, (lower, upper))?);
    }
    Ok(([c.into_fraction(), r.into_fraction(), radius.into_fraction()], reduced))
}

/// The greater lower and then the lesser upper end (´alg:pnwidth:intersect´). Hull and range hold one common value, the
/// image itself or the standing, so only a mistake of Check can cross them (´arg:pnwidth:image´).
pub(super) fn intersect(account: &mut Account, hull: &Pair, (mut lower, mut upper): (Number, Number)) -> Result<Pair, Fault> {
    let place = epoch("Epoch.trial");
    let left = Number::paid(&hull.lower.0, account)?;
    if order(place, &left, &lower, account)?.is_gt() {
        lower = left;
    }
    let right = Number::paid(&hull.upper.0, account)?;
    if order(place, &right, &upper, account)?.is_lt() {
        upper = right;
    }
    if order(place, &lower, &upper, account)?.is_gt() {
        return Err(*mistake(account, place).fault);
    }
    Ok(Pair {
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Limits, check::probe, values::Operation};

    /// Claim: Every row is visited once in each scan, and the last result slot is paid between the two
    /// (´conv:pnwidth:radii´).
    /// Evidence: With q zero two unit points give only single digits except for the margin. Eight bytes start the scan,
    /// five per point cover the point, ends and distances, then two zeros finish the expansion.
    /// Beside the work of nrz each visit and each slot costs one, hence 3, 5 and 6. Delaying a slot until its row would
    /// spend on the first intersection before refusing the second slot. A free or repeated visit changes a count, and a
    /// constant that is paid twice changes the bytes.
    /// ´claim:pnwidth:check-recovery-slots´
    /// ´test:unit:check-recovery-slots´
    #[test]
    fn check_recovery_slots() {
        let one = Fraction("1".into());
        let unit = Pair {
            lower: one.clone(),
            upper: one.clone(),
        };
        let rows = [(&unit, &one, &unit); 2];
        let q = Fraction("0".into());
        let slot = size_of::<Pair>() as u64;
        let run = |storage| {
            let limits = Limits {
                storage,
                work: 1 << 30,
                read: 0,
            };
            let mut account = Account::new(Operation::Check, limits);
            let answer = probe::recover(
                &mut account,
                &q,
                &crate::epoch::fixtures::empty_causes().standing_rules.margin.number,
                &rows,
            );
            let receipt = account.reply(()).receipt;
            (answer, receipt.usage.storage, receipt.usage.work - receipt.child_work)
        };
        let (refusal, storage, own) = run(20 + 2 * slot - 1);
        assert_eq!((refusal.unwrap_err().reason.code(), storage, own), ("limit", 20 + slot, 3));
        let (refusal, storage, own) = run(20 + 2 * slot);
        assert_eq!(
            (refusal.unwrap_err().reason.code(), storage, own),
            ("limit", 20 + 2 * slot, 5)
        );
        let (answer, storage, own) = run(20 + 2 * slot + 12);
        assert_eq!(answer.unwrap(), ([q.clone(), q.clone(), q], vec![unit.clone(), unit]));
        assert_eq!((storage, own), (20 + 2 * slot + 12, 6));
    }
}
