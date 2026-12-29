//! Check's private grid search (´cond:pnwidth:halve´).

use super::super::arithmetic::verifier::{difference, order, product, quotient, read, sum};
use super::super::grid::{Cuts, Direction, Halving, Search};
use super::{Account, Check, Checked, Comparison, Fraction, Number, Relation, Verdict, field, literal, mistake};

/// Even a bad offset must leave no way to repeat a split (´alg:pnwidth:halve´).
fn guarded(account: &mut Account, low: &Number, high: &Number, offset: &Number) -> Checked<Number> {
    let place = field("Present.w");
    if offset.text().contains('/') {
        return Err(mistake(account, place));
    }
    let j = sum(place, low, offset, account)?;
    if order(place, low, &j, account)?.is_gt() || order(place, &j, high, account)?.is_ge() {
        return Err(mistake(account, place));
    }
    Ok(j)
}

/// Split the distance, which stays nonnegative even across the origin (´alg:pnwidth:halve´).
fn split(account: &mut Account, low: &Number, high: &Number) -> Checked<(Number, Number, Number)> {
    let place = field("Present.w");
    account.visit()?;
    let gap = difference(place, high, low, account)?;
    let two = literal(account, place, "2")?;
    let radius = quotient(place, &gap, &two, account)?;
    let half = literal(account, place, "1/2")?;
    let offset = if radius.text().ends_with("/2") {
        difference(place, &radius, &half, account)?
    } else {
        radius
    };
    let j = guarded(account, low, high, &offset)?;
    let one = literal(account, place, "1")?;
    let next = sum(place, &j, &one, account)?;
    let middle = sum(place, &j, &half, account)?;
    Ok((j, next, middle))
}

impl Check {
    /// Keep the proofs local until the price and wall can both be recovered (´conv:pnwidth:cuts´).
    pub(in crate::epoch) fn halve(&mut self, question: &Halving<'_>) -> Checked<Search<(Fraction, Cuts)>> {
        let place = field("Present.w");
        let account = &mut self.account;
        let mut low = read(place, &question.indices.lower, account)?;
        let mut high = read(place, &question.indices.upper, account)?;
        let mut cuts = Cuts::default();
        if order(place, &low, &high, account)?.is_eq() {
            return Ok(Search::Chosen((low.into_fraction(), cuts)));
        }

        let origin = read(place, question.origin, account)?;
        let quantum = read(place, question.quantum, account)?;
        let unit = read(place, question.numeraire, account)?;
        let target = read(place, question.inverse.target, account)?;
        loop {
            let account = &mut self.account;
            let (j, next, middle) = split(account, &low, &high)?;
            let shift = product(place, &quantum, &middle, account)?;
            let price = sum(place, &origin, &shift, account)?;
            let wall = quotient(place, &price, &unit, account)?;

            // A pass keeps the side toward the old wall, including contact (´tab:pnwidth:halve´).
            let up = question.inverse.direction == Direction::Up;
            let relation = if up { Relation::LessEqual } else { Relation::GreaterEqual };
            let (verdict, proof) = self.gain_test(question.boundary, &wall, relation, &target)?;
            self.account.row::<Comparison>()?;
            let proof = Comparison::Gain(proof);
            if verdict == Verdict::Indecisive {
                return Ok(Search::Ended(proof));
            }
            if up == (verdict == Verdict::Pass) {
                high = j;
                cuts.upper = Some(proof);
            } else {
                low = next;
                cuts.lower = Some(proof);
            }
            if order(place, &low, &high, &mut self.account)?.is_eq() {
                return Ok(Search::Chosen((low.into_fraction(), cuts)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Check, field, guarded, literal};
    use crate::epoch::account::Limits;

    /// Claim: Each guard in (´alg:pnwidth:halve´) rejects a distinct broken split.
    /// Evidence: Only zero can split [0,1]. A half passes the bounds alone, one passes integrality alone and minus one
    /// would move the lower end backwards (´verif:pnwidth:cut-limits´).
    /// ´claim:pnwidth:guarded-offset´
    /// ´test:unit:guarded-offset´
    #[test]
    fn guarded_offset() {
        let mut check = Check::new(Limits {
            read: u64::MAX,
            storage: u64::MAX,
            work: u64::MAX,
        });
        check.account.open().unwrap();
        let account = &mut check.account;
        let place = field("Present.w");
        let low = literal(account, place, "0").unwrap();
        let high = literal(account, place, "1").unwrap();
        assert_eq!(guarded(account, &low, &high, &low).ok(), Some(low.clone()));
        for text in ["1/2", "1", "-1"] {
            let offset = literal(account, place, text).unwrap();
            let Err(stop) = guarded(account, &low, &high, &offset) else {
                panic!("accepted offset {text} in [0,1]");
            };
            assert_eq!(stop.fault.predicate, "identity", "offset {text}");
            assert_eq!(stop.fault.place, place, "offset {text}");
        }
    }
}
