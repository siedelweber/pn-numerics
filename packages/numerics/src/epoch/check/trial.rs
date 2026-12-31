//! Association reads the keys of a Trial, even of a misplaced one (´alg:pnwidth:trial-keys´). Equilibrium reads its
//! claim after the selection (´alg:pnwidth:trial-form´), (´alg:pnwidth:trial-values´).

use super::super::values::{Hull, ImageTag, TrialRow};
use super::{
    Account, Checked, Comparison, FindingState, Image, Key, Magnitude, Number, Operand, Pending, Place, Relation, Shown, Tested,
    Verdict, Witness, at, compare, computed, holds, invalid, judge_subject, one, range_subject, record, refusal, sorted, subject,
    unrepeated, value_kinds, verifier, witness,
};
use std::cmp::Ordering;

const DEFECT: FindingState = FindingState::Defective;

fn actor(i: usize) -> Place {
    at(record("Record.image.actor"), i)
}

fn point(i: usize) -> Place {
    at(record("Record.image.point"), i)
}

fn range(i: usize) -> Place {
    at(record("Record.image.range"), i)
}

/// The uniqueness of the causes comes between the kinds and a repeated Actor, so the call lends that test. The index
/// serves only the last test, because the claim is read in supplied order.
pub(super) fn keys(
    account: &mut Account,
    image: &Image,
    pending: &mut Pending,
    causes: impl FnOnce(&mut Account) -> Checked,
) -> Checked {
    let Image::Trial(rows) = image else {
        return causes(account);
    };
    for (i, row) in rows.iter().enumerate() {
        account.visit()?;
        pending.kind(account, actor(i), &row.actor, Key::ACTOR)?;
        value_kinds(pending, account, point(i), subject(&row.point))?;
        value_kinds(pending, account, range(i), range_subject(&row.range))?;
    }
    causes(account)?;
    let index = sorted(account, rows, |row| (&row.actor, None))?;
    unrepeated(account, &index, |_, (i, _)| Ok(actor(i)))
}

/// The call has begun Equilibrium and lends the hulls in Actor order. The person and the comparison of a refusal go
/// into its finding (´conv:pnwidth:trial-faults´).
pub(super) fn read<'a>(
    account: &mut Account,
    person: &mut Option<Key>,
    evidence: &mut Vec<Comparison>,
    image: &Image,
    positive: bool,
    now: &Key,
    hulls: impl Iterator<Item = &'a Hull> + Clone,
) -> Checked {
    let (expected, actual, why) = match (positive, image) {
        (true, Image::Trial(rows)) => {
            actors(account, rows, hulls.clone())?;
            values(account, person, rows, now)?;
            return comparisons(account, person, evidence, rows, now, hulls);
        }
        (false, Image::Unique) => return Ok(()),
        (true, Image::Unique) => (ImageTag::Trial, ImageTag::Unique, "missing"),
        (true, Image::ZeroAnchor(_)) => (ImageTag::Trial, ImageTag::ZeroAnchor, "missing"),
        (false, Image::ZeroAnchor(_)) => (ImageTag::Unique, ImageTag::ZeroAnchor, "extra"),
        (false, Image::Trial(_)) => (ImageTag::Unique, ImageTag::Trial, "extra"),
    };
    account.row::<Witness>()?;
    let shown = Shown::Both {
        expected: Some(Operand::Image(expected)),
        actual: Some(Operand::Image(actual)),
    };
    Err(refusal(account, record("Record.image"), why, DEFECT, None, shown))
}

fn actors<'a>(account: &mut Account, rows: &[TrialRow], mut hulls: impl Iterator<Item = &'a Hull>) -> Checked {
    for (i, row) in rows.iter().enumerate() {
        account.visit()?;
        let Some(hull) = hulls.next() else {
            return one(account, actor(i), "extra", DEFECT, &row.actor);
        };
        match compare(account, (&row.actor, None), (&hull.actor, None))? {
            Ordering::Equal => {}
            Ordering::Less => return one(account, actor(i), "extra", DEFECT, &row.actor),
            Ordering::Greater => return one(account, actor(i), "missing", DEFECT, &hull.actor),
        }
    }
    if let Some(hull) = hulls.next() {
        return one(account, actor(rows.len()), "missing", DEFECT, &hull.actor);
    }
    Ok(())
}

// Each row pays for its Key before its visit, so that a limit on work names the Actor who is next
// (´conv:pnfirst:witness´). The Actor of the first oversized number waits with it, because a later row can still show a
// defect (´rule:pnfirst:competing´).
fn values(account: &mut Account, person: &mut Option<Key>, rows: &[TrialRow], now: &Key) -> Checked {
    let mut pending = Pending::default();
    let mut first = None;
    for (i, row) in rows.iter().enumerate() {
        *person = Some(account.keep(&row.actor)?);
        account.visit()?;
        let (value, image) = (&row.point, &row.range);
        judge_subject(account, point(i), subject(value), Magnitude::Ratio, DEFECT, now)?;
        pending.parse(account, point(i), &value.number)?;
        judge_subject(account, range(i), range_subject(image), Magnitude::Ratio, DEFECT, now)?;
        pending.parse(account, at(record("Record.image.range.low"), i), &image.lower)?;
        pending.parse(account, at(record("Record.image.range.high"), i), &image.upper)?;
        let own = person.take();
        if first.is_none() && pending.0.is_some() {
            first = own;
        }
    }
    *person = first;
    pending.finish(account)
}

// The numbers are proved, so a paid copy is enough. Only a failed test names its Actor. A stop inside one names
// nobody (´conv:pnwidth:trial-faults´).
fn comparisons<'a>(
    account: &mut Account,
    person: &mut Option<Key>,
    evidence: &mut Vec<Comparison>,
    rows: &[TrialRow],
    now: &Key,
    hulls: impl Iterator<Item = &'a Hull>,
) -> Checked {
    use Relation::{GreaterEqual, LessEqual};
    for (i, (row, hull)) in rows.iter().zip(hulls).enumerate() {
        account.visit()?;
        for (place, left, relation, right, why) in [
            (range(i), &row.range.lower, LessEqual, &row.range.upper, "order"),
            (point(i), &row.point.number, GreaterEqual, &hull.least.number, "hull"),
            (point(i), &row.point.number, LessEqual, &hull.greatest.number, "hull"),
        ] {
            let a = Number::paid(&left.0, account)?;
            let b = Number::paid(&right.0, account)?;
            let order = verifier::order(place, &a, &b, account)?;
            if holds(&relation, order) {
                continue;
            }
            *person = Some(account.keep(&row.actor)?);
            // The comparison names the person too (´conv:pnfirst:comparisons´).
            let test = Tested {
                subject: Some(account.keep(&row.actor)?),
                left: computed(account, now, a)?,
                relation,
                right: computed(account, now, b)?,
                verdict: Verdict::Fail,
            };
            witness(account, evidence, Comparison::Tested(test))?;
            return Err(invalid(account, place, why, DEFECT));
        }
    }
    Ok(())
}
