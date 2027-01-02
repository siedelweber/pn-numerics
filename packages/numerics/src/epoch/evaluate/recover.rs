//! A proposal reduces its image here, and once more what goes out in the Trial (´alg:pnwidth:radii´).

use super::super::values::Pair;
use super::producer::{Number, difference, order, product, quotient, sum};
use super::{Account, Epoch, Fault, FaultKind, Fraction, Place, place, rows};
use crate::epoch::reason::Reason;

const TRIAL: Place = place(Epoch, "Epoch.trial");
type Recovery = ([Fraction; 3], Vec<Pair>);

/// One radius for every coordinate. Each person brings hull, point and image, and the answer is c, r and R with the
/// reduced ranges in the same order. The caller has proved the associations and enclosure and selected the phase
/// (´alg:pnwidth:radii´), (´conv:pnwidth:radii´). A paid copy lets the caller keep each established fraction without
/// another validation loan (´tab:pnfirst:charges´).
pub(in crate::epoch) fn recover(
    a: &mut Account,
    q: &Fraction,
    margin: &Number,
    people: &[(&Pair, &Fraction, &Pair)],
) -> Result<Recovery, Fault> {
    let fence = Number::paid(&q.0, a)?;
    let c = quotient(TRIAL, &fence, margin, a)?;
    let gap = difference(TRIAL, &Number::paid("1", a)?, &c, a)?;
    let mut r = Number::paid("0", a)?;
    for &(_, point, image) in people {
        a.visit()?;
        let coordinate = Number::paid(&point.0, a)?;
        for end in [&image.lower, &image.upper] {
            let endpoint = Number::paid(&end.0, a)?;
            let distance = if order(TRIAL, &endpoint, &coordinate, a)?.is_lt() {
                difference(TRIAL, &coordinate, &endpoint, a)?
            } else {
                difference(TRIAL, &endpoint, &coordinate, a)?
            };
            if order(TRIAL, &distance, &r, a)?.is_gt() {
                r = distance;
            }
        }
    }
    let radius = quotient(TRIAL, &r, &gap, a)?;
    let expansion = product(TRIAL, &c, &radius, a)?;
    let mut reduced = rows::<Pair>(a, people.len())?;
    for &(hull, _, image) in people {
        a.visit()?;
        reduced.push(intersect(a, hull, image, &expansion)?);
    }
    Ok(([c.into_fraction(), r.into_fraction(), radius.into_fraction()], reduced))
}

// Keep both expanded ends until the last intersection, even for an image outside its hull (´alg:pnwidth:intersect´). With
// an expansion of zero this lays the hull over a raw image (´alg:pnwidth:clip´).
pub(super) fn intersect(a: &mut Account, hull: &Pair, image: &Pair, expansion: &Number) -> Result<Pair, Fault> {
    let mut lower = difference(TRIAL, &Number::paid(&image.lower.0, a)?, expansion, a)?;
    let mut upper = sum(TRIAL, &Number::paid(&image.upper.0, a)?, expansion, a)?;
    let floor = Number::paid(&hull.lower.0, a)?;
    if order(TRIAL, &lower, &floor, a)?.is_lt() {
        lower = floor;
    }
    let ceiling = Number::paid(&hull.upper.0, a)?;
    if order(TRIAL, &upper, &ceiling, a)?.is_gt() {
        upper = ceiling;
    }
    if order(TRIAL, &lower, &upper, a)?.is_gt() {
        return Err(a.fault(FaultKind::BackendFailure, TRIAL, Reason::IDENTITY));
    }
    Ok(Pair {
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Limits, values::Operation};

    fn budget(storage: u64) -> Account {
        Account::new(
            Operation::Evaluate,
            Limits {
                storage,
                work: 1_000_000,
                ..Limits::default()
            },
        )
    }

    /// Claim: Each scan pays a visit and the whole result is reserved between scans.
    /// Evidence: At zero each scan spends only single digits. Through expansion the seven texts are q,
    /// c, one, d, zero, R and cR. Each row adds three copies and two distances, then four copies and two sums.
    /// A slot short must leave the second scan untouched. (´conv:pnwidth:radii´) ´claim:pnwidth:producer-recovery-cost´
    /// ´test:unit:recovery-slot-boundary´
    #[test]
    fn recovery_slot_boundary() {
        let zero = Fraction("0".into());
        let point = Pair {
            lower: zero.clone(),
            upper: zero.clone(),
        };
        let margin = Number::paid("5/4", &mut budget(3)).unwrap();
        let rows = [(&point, &zero, &point); 2];
        let slot = u64::try_from(size_of::<Pair>()).unwrap();
        let mut a = budget(29 + 2 * slot);
        let (radii, result) = recover(&mut a, &zero, &margin, &rows).unwrap();
        assert_eq!(radii, [zero.clone(), zero.clone(), zero.clone()]);
        assert_eq!(result, [point.clone(), point.clone()]);
        let receipt = a.reply(()).receipt;
        assert_eq!(receipt.usage.storage, 29 + 2 * slot);
        assert_eq!(receipt.usage.work - receipt.child_work, 6);
        let fault = recover(&mut budget(17 + 2 * slot - 1), &zero, &margin, &rows).unwrap_err();
        assert_eq!((fault.place.field, fault.reason.code()), ("account", "limit"));
        assert_eq!((fault.spent.storage, fault.spent.work - fault.child_work), (17 + slot, 3));
    }
}
