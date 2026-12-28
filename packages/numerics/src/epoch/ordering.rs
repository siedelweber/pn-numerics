//! After import, pass the call's own key projection to sorted. Scan `rows()`
//! for duplicates in the call before using find with that same key shape.
//! Input offsets break ties and remain available for refusals (´tab:pnfirst:charges´).

use super::{
    account::Account,
    values::{Fault, Key},
};

type Parts<'a> = (&'a Key, Option<&'a Key>);

pub(super) struct Index<'a, T> {
    rows: Vec<(usize, &'a T)>,
    key: fn(&T) -> Parts<'_>,
}

pub(super) fn sorted<'a, T>(account: &mut Account, rows: &'a [T], key: fn(&T) -> Parts<'_>) -> Result<Index<'a, T>, Fault> {
    account.row::<Index<'_, T>>()?;
    let mut longest = 0;
    for row in rows {
        account.visit()?;
        account.row::<(usize, &T)>()?;
        let (first, second) = key(row);
        longest = longest.max(first.bytes.len().saturating_add(second.map_or(0, |k| k.bytes.len())));
    }
    account.order(rows.len(), longest)?;
    let mut ordered: Vec<_> = rows.iter().enumerate().collect();
    ordered.sort_unstable_by_key(|(index, row)| (key(row), *index));
    Ok(Index { rows: ordered, key })
}

impl<'a, T> Index<'a, T> {
    /// The key of a row by the call's own projection.
    pub fn key(&self, row: &'a T) -> Parts<'a> {
        (self.key)(row)
    }

    pub fn rows(&self) -> &[(usize, &'a T)] {
        &self.rows
    }

    /// Return an equal row, with no promise about which duplicate.
    /// A row with two keys is found by both of them or not at all.
    pub fn find(&self, account: &mut Account, wanted: Parts<'_>) -> Result<Option<(usize, &'a T)>, Fault> {
        let mut rest = self.rows();
        while !rest.is_empty() {
            account.visit()?;
            let mid = rest.len() / 2;
            let (index, row) = rest[mid];
            let order = compare(account, self.key(row), wanted)?;
            match order {
                std::cmp::Ordering::Equal => return Ok(Some((index, row))),
                std::cmp::Ordering::Less => rest = &rest[mid + 1..],
                std::cmp::Ordering::Greater => rest = &rest[..mid],
            }
        }
        Ok(None)
    }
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
