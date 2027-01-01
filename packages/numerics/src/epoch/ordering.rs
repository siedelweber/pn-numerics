//! After import, pass the call's own key projection to sorted. Scan `rows()`
//! for duplicates in the call before using find with that same key shape.
//! Input offsets break ties and remain available for refusals (´tab:pnfirst:charges´).

use super::{
    account::Account,
    values::{Fault, Incidence, Key},
};

type Parts<'a> = (&'a Key, Option<&'a Key>);

// A leg always has all three parts. A distinct projection makes omitting its
// endpoint or position a type error and keeps ordinary paired indices unchanged.
type Triple<'a> = (&'a Key, &'a Key, u32);

fn leg_length((role, endpoint, _): Triple<'_>) -> usize {
    role.bytes
        .len()
        .saturating_add(endpoint.bytes.len())
        .saturating_add(size_of::<u32>())
}

pub(super) struct Index<'a, T, F = fn(&T) -> Parts<'_>> {
    rows: Vec<(usize, &'a T)>,
    key: F,
}

pub(super) fn sorted<'a, T>(account: &mut Account, rows: &'a [T], key: fn(&T) -> Parts<'_>) -> Result<Index<'a, T>, Fault> {
    let rows = build(account, rows, key, |row| {
        let (first, second) = key(row);
        first.bytes.len().saturating_add(second.map_or(0, |k| k.bytes.len()))
    })?;
    Ok(Index { rows, key })
}

pub(super) type LegIndex<'a> = Index<'a, Incidence, fn(&Incidence) -> Triple<'_>>;

pub(super) fn legs<'a>(
    account: &mut Account,
    rows: &'a [Incidence],
    key: fn(&Incidence) -> Triple<'_>,
) -> Result<LegIndex<'a>, Fault> {
    let rows = build(account, rows, key, |row| leg_length(key(row)))?;
    Ok(Index { rows, key })
}

// Author, family, source and target precede the legs (´alg:pnfirst:cells´). Only a paired act has a second one
// (´conv:pnacts:legs´), and the two may stand here as the act stores them. A projection cannot refuse, so a call proves
// before that no act has fewer legs or more.
pub(super) type CellKey<'a> = ([&'a Key; 4], Triple<'a>, Option<Triple<'a>>);

// The stored order of two legs means nothing (´dec:pnfirst:order´). Finding theirs compares them, so pay before: a sort
// does so at the length of its longest key, and `compare_cell` for each act.
fn in_key_order((fields, first, second): CellKey<'_>) -> CellKey<'_> {
    match second {
        Some(leg) if leg < first => (fields, leg, Some(first)),
        _ => (fields, first, second),
    }
}

pub(super) type CellIndex<'a, T> = Index<'a, T, fn(&T) -> (CellKey<'_>, &Key)>;

pub(super) fn cells<'a, T>(
    account: &mut Account,
    rows: &'a [T],
    key: fn(&T) -> (CellKey<'_>, &Key),
) -> Result<CellIndex<'a, T>, Fault> {
    let rows = build(
        account,
        rows,
        |row| {
            let (cell, identity) = key(row);
            (in_key_order(cell), identity)
        },
        |row| {
            let ((fields, first, second), identity) = key(row);
            let legs = leg_length(first).saturating_add(second.map_or(0, leg_length));
            fields
                .into_iter()
                .chain([identity])
                .fold(legs, |length, part| length.saturating_add(part.bytes.len()))
        },
    )?;
    Ok(Index { rows, key })
}

impl<'a, T> CellIndex<'a, T> {
    /// Identity orders acts within a run but does not enter its paid comparison.
    pub fn group(&self, row: &'a T) -> CellKey<'a> {
        (self.key)(row).0
    }
}

pub(super) fn compare_cell(account: &mut Account, left: CellKey<'_>, right: CellKey<'_>) -> Result<std::cmp::Ordering, Fault> {
    for (first, second) in left.0.into_iter().zip(right.0) {
        let order = compare(account, (first, None), (second, None))?;
        if !order.is_eq() {
            return Ok(order);
        }
    }
    for (_, first, second) in [left, right] {
        if let Some(second) = second {
            account.order(1, leg_length(first).max(leg_length(second)))?;
        }
    }
    let (_, first, second) = in_key_order(left);
    let (_, other, tail) = in_key_order(right);
    let order = compare_leg(account, first, other)?;
    if !order.is_eq() {
        return Ok(order);
    }
    match (second, tail) {
        (Some(second), Some(tail)) => compare_leg(account, second, tail),
        // A missing leg stands before any other, as in the sort. No key is read to see that.
        _ => Ok(second.cmp(&tail)),
    }
}

// The length is measured on the row and not on its key, because the key of a cell compares legs and waits for the
// payment of the sort.
fn build<'a, T, K: Ord>(
    account: &mut Account,
    rows: &'a [T],
    key: impl Fn(&'a T) -> K,
    length: impl Fn(&'a T) -> usize,
) -> Result<Vec<(usize, &'a T)>, Fault> {
    account.row::<Index<'_, T>>()?;
    let mut longest = 0;
    for row in rows {
        account.visit()?;
        account.row::<(usize, &T)>()?;
        longest = longest.max(length(row));
    }
    account.order(rows.len(), longest)?;
    let mut ordered: Vec<_> = rows.iter().enumerate().collect();
    ordered.sort_unstable_by_key(|(index, row)| (key(row), *index));
    Ok(ordered)
}

impl<'a, T, F> Index<'a, T, F> {
    pub fn rows(&self) -> &[(usize, &'a T)] {
        &self.rows
    }

    fn search(
        &self,
        account: &mut Account,
        mut probe: impl FnMut(&mut Account, &'a T) -> Result<std::cmp::Ordering, Fault>,
    ) -> Result<Option<(usize, &'a T)>, Fault> {
        let mut rest = self.rows();
        while !rest.is_empty() {
            account.visit()?;
            let mid = rest.len() / 2;
            let (index, row) = rest[mid];
            let order = probe(account, row)?;
            match order {
                std::cmp::Ordering::Equal => return Ok(Some((index, row))),
                std::cmp::Ordering::Less => rest = &rest[mid + 1..],
                std::cmp::Ordering::Greater => rest = &rest[..mid],
            }
        }
        Ok(None)
    }
}

impl<'a, T> Index<'a, T> {
    pub fn key(&self, row: &'a T) -> Parts<'a> {
        (self.key)(row)
    }

    /// An equal row, with no promise about which duplicate.
    pub fn find(&self, account: &mut Account, wanted: Parts<'_>) -> Result<Option<(usize, &'a T)>, Fault> {
        self.search(account, |a, row| compare(a, self.key(row), wanted))
    }
}

impl<'a> LegIndex<'a> {
    pub fn key(&self, row: &'a Incidence) -> Triple<'a> {
        (self.key)(row)
    }

    pub fn find(&self, account: &mut Account, wanted: Triple<'_>) -> Result<Option<(usize, &'a Incidence)>, Fault> {
        self.search(account, |a, row| compare_leg(a, self.key(row), wanted))
    }
}

pub(super) fn compare_leg(account: &mut Account, left: Triple<'_>, right: Triple<'_>) -> Result<std::cmp::Ordering, Fault> {
    let order = compare(account, (left.0, Some(left.1)), (right.0, Some(right.1)))?;
    if order.is_eq() {
        account.order(1, size_of::<u32>())?;
        return Ok(left.2.cmp(&right.2));
    }
    Ok(order)
}

/// Order two keys and pay for each part before reading it, for the second only if the first
/// parts are equal. Equal keys say nothing about the rest of their rows.
pub(super) fn compare(account: &mut Account, (first, second): Parts<'_>, right: Parts<'_>) -> Result<std::cmp::Ordering, Fault> {
    account.order(1, first.bytes.len().max(right.0.bytes.len()))?;
    let mut order = first.cmp(right.0);
    if order.is_eq() && (second.is_some() || right.1.is_some()) {
        let length = |part: Option<&Key>| part.map_or(0, |k| k.bytes.len());
        account.order(1, length(second).max(length(right.1)))?;
        order = second.cmp(&right.1);
    }
    Ok(order)
}

#[cfg(test)]
mod tests;
