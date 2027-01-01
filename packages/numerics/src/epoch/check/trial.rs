//! Association reads the keys of an image with rows, even of a misplaced one (´alg:pnwidth:trial-keys´). Equilibrium reads
//! its claim after the selection (´alg:pnwidth:constant-form´), (´alg:pnwidth:trial-form´), (´alg:pnwidth:trial-values´).

use super::super::values::{Hull, ImageTag, TrialRow, ZeroRow};
use super::{
    Account, Checked, Comparison, FindingState, Image, Key, Magnitude, Number, Operand, Pending, Place, RangeSupport, Relation,
    Shown, Tested, Value, Verdict, Witness, at, compare, computed, holds, invalid, judge_subject, one, range_subject, record,
    refusal, sorted, subject, unrepeated, value_kinds, verifier, witness,
};
use crate::epoch::reason::Reason;
use std::cmp::Ordering;

const DEFECT: FindingState = FindingState::Defective;

fn actor(i: usize) -> Place {
    at(record("record.image.actor"), i)
}

fn point(i: usize) -> Place {
    at(record("record.image.point"), i)
}

fn range(i: usize) -> Place {
    at(record("record.image.range"), i)
}

/// The uniqueness of the causes comes between the kinds and a repeated Actor, so the call lends that test. The index
/// serves only the last test, because the claim is read in supplied order.
pub(super) fn keys(
    account: &mut Account,
    image: &Image,
    pending: &mut Pending,
    causes: impl FnOnce(&mut Account) -> Checked,
) -> Checked {
    match image {
        Image::Unique => causes(account),
        Image::Trial(rows) => row_keys(account, rows, pending, causes),
        Image::ZeroAnchor(rows) => row_keys(account, rows, pending, causes),
    }
}

/// A row of either list. Only a Trial states a point (´arg:pnwidth:constant-path´).
pub(super) trait Row {
    fn actor(&self) -> &Key;
    fn range(&self) -> &RangeSupport;
    fn point(&self) -> Option<&Value> {
        None
    }
}

impl Row for TrialRow {
    fn actor(&self) -> &Key {
        &self.actor
    }

    fn range(&self) -> &RangeSupport {
        &self.range
    }

    fn point(&self) -> Option<&Value> {
        Some(&self.point)
    }
}

impl Row for ZeroRow {
    fn actor(&self) -> &Key {
        &self.actor
    }

    fn range(&self) -> &RangeSupport {
        &self.range
    }
}

fn row_keys(
    account: &mut Account,
    rows: &[impl Row],
    pending: &mut Pending,
    causes: impl FnOnce(&mut Account) -> Checked,
) -> Checked {
    for (i, row) in rows.iter().enumerate() {
        account.visit()?;
        pending.kind(account, actor(i), row.actor(), Key::ACTOR)?;
        if let Some(value) = row.point() {
            value_kinds(pending, account, point(i), subject(value))?;
        }
        value_kinds(pending, account, range(i), range_subject(row.range()))?;
    }
    causes(account)?;
    let index = sorted(account, rows, |row| (row.actor(), None))?;
    unrepeated(account, &index, |_, (i, _)| Ok(actor(i)))
}

/// The call has begun Equilibrium and lends the hulls in Actor order. The person and the comparison of a refusal go
/// into its finding (´conv:pnwidth:trial-faults´).
pub(super) fn read<'a>(
    account: &mut Account,
    person: &mut Option<Key>,
    evidence: &mut Vec<Comparison>,
    image: &Image,
    required: ImageTag,
    now: &Key,
    hulls: impl Iterator<Item = &'a Hull> + Clone,
) -> Checked {
    let actual = match image {
        Image::Unique if required == ImageTag::Unique => return Ok(()),
        Image::Unique => ImageTag::Unique,
        Image::Trial(rows) if required == ImageTag::Trial => {
            return read_rows(account, person, evidence, rows, now, hulls);
        }
        Image::ZeroAnchor(rows) if required == ImageTag::ZeroAnchor => {
            return read_rows(account, person, evidence, rows, now, hulls);
        }
        Image::Trial(_) => ImageTag::Trial,
        Image::ZeroAnchor(_) => ImageTag::ZeroAnchor,
    };
    // Unique in place of a ZeroAnchor claims an exact recovery that this reader lacks, which proves no defect
    // (´alg:pnwidth:constant-form´).
    let (why, state) = match required {
        ImageTag::ZeroAnchor if actual == ImageTag::Unique => (Reason::EXACT, FindingState::Unresolved),
        ImageTag::Trial => (Reason::MISSING, DEFECT),
        _ => (Reason::EXTRA, DEFECT),
    };
    account.row::<Witness>()?;
    let shown = Shown::Both {
        expected: Some(Operand::Image(required)),
        actual: Some(Operand::Image(actual)),
    };
    Err(refusal(account, record("record.image"), why, state, None, shown))
}

fn read_rows<'a>(
    account: &mut Account,
    person: &mut Option<Key>,
    evidence: &mut Vec<Comparison>,
    rows: &[impl Row],
    now: &Key,
    hulls: impl Iterator<Item = &'a Hull> + Clone,
) -> Checked {
    actors(account, rows, hulls.clone())?;
    values(account, person, rows, now)?;
    comparisons(account, person, evidence, rows, now, hulls)
}

fn actors<'a>(account: &mut Account, rows: &[impl Row], mut hulls: impl Iterator<Item = &'a Hull>) -> Checked {
    for (i, row) in rows.iter().enumerate() {
        account.visit()?;
        let Some(hull) = hulls.next() else {
            return one(account, actor(i), Reason::EXTRA, DEFECT, row.actor());
        };
        match compare(account, (row.actor(), None), (&hull.actor, None))? {
            Ordering::Equal => {}
            Ordering::Less => return one(account, actor(i), Reason::EXTRA, DEFECT, row.actor()),
            Ordering::Greater => return one(account, actor(i), Reason::MISSING, DEFECT, &hull.actor),
        }
    }
    if let Some(hull) = hulls.next() {
        return one(account, actor(rows.len()), Reason::MISSING, DEFECT, &hull.actor);
    }
    Ok(())
}

// Each row pays for its Key before its visit, so that a limit on work names the Actor who is next
// (´conv:pnfirst:witness´). The Actor of the first oversized number waits with it, because a later row can still show a
// defect (´rule:pnfirst:competing´).
fn values(account: &mut Account, person: &mut Option<Key>, rows: &[impl Row], now: &Key) -> Checked {
    let mut pending = Pending::default();
    let mut first = None;
    for (i, row) in rows.iter().enumerate() {
        *person = Some(account.keep(row.actor())?);
        account.visit()?;
        let image = row.range();
        if let Some(value) = row.point() {
            judge_subject(account, point(i), subject(value), Magnitude::Ratio, DEFECT, now)?;
            pending.parse(account, point(i), &value.number)?;
        }
        judge_subject(account, range(i), range_subject(image), Magnitude::Ratio, DEFECT, now)?;
        pending.parse(account, at(record("record.image.range.lower"), i), &image.lower)?;
        pending.parse(account, at(record("record.image.range.upper"), i), &image.upper)?;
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
    rows: &[impl Row],
    now: &Key,
    hulls: impl Iterator<Item = &'a Hull>,
) -> Checked {
    use Relation::{GreaterEqual, LessEqual};
    for (i, (row, hull)) in rows.iter().zip(hulls).enumerate() {
        account.visit()?;
        let order = (range(i), &row.range().lower, LessEqual, &row.range().upper, Reason::ORDER);
        let tests = row.point().map(|value| {
            [
                (point(i), &value.number, GreaterEqual, &hull.least.number, Reason::HULL),
                (point(i), &value.number, LessEqual, &hull.greatest.number, Reason::HULL),
            ]
        });
        for (place, left, relation, right, why) in std::iter::once(order).chain(tests.into_iter().flatten()) {
            let a = Number::paid(&left.0, account)?;
            let b = Number::paid(&right.0, account)?;
            let order = verifier::order(place, &a, &b, account)?;
            if holds(&relation, order) {
                continue;
            }
            *person = Some(account.keep(row.actor())?);
            // The comparison names the person too (´conv:pnfirst:comparisons´).
            let test = Tested {
                subject: Some(account.keep(row.actor())?),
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
