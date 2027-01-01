use super::sorted;
use crate::epoch::{
    account::{Account, Limits},
    fixtures::key,
    tests::AMPLE,
    values::{FaultKind, Incidence, Key, Operation},
};

fn budget(work: u64) -> Account {
    Account::new(Operation::Check, Limits { work, ..AMPLE })
}

/// Claim: Ordering and lookup prepay each comparison (´tab:pnfirst:charges´).
/// Evidence: A 65-byte pair crosses a block. One unit short catches free sorting
/// or a free second comparison. A gap between equal prefixes exposes a neighbour,
/// and a key without its second part exposes a match by prefix.
/// ´claim:pnfirst:ordered-lookup-pays-for-both-parts´
/// ´test:unit:ordered-lookup-pays-for-both-parts´
#[test]
fn ordered_lookup_pays_for_both_parts() {
    fn parts<'a>(pair: &'a (&Key, &Key)) -> (&'a Key, Option<&'a Key>) {
        (pair.0, Some(pair.1))
    }
    let prefix = key(1, &"a".repeat(64));
    let low = key(2, "a");
    let high = key(2, "c");
    let rows = [(&prefix, &high), (&prefix, &low), (&prefix, &low)];
    // One index, three visits and three built rows, then 3 * 2 * 2.
    let mut short = budget(18);
    let Err(fault) = sorted(&mut short, &rows, parts) else {
        panic!("ordering succeeded with only 11 of 12 comparison units");
    };
    assert!(matches!(fault.kind, FaultKind::ResourceExhausted(_)), "{fault:?}");
    assert_eq!(short.usage().work, 7);
    let mut exact = budget(19);
    let index: super::Index<'_, (&Key, &Key)> = sorted(&mut exact, &rows, parts).unwrap();
    assert_eq!(exact.usage().work, 19);
    assert_eq!(index.rows(), &[(1, &rows[1]), (2, &rows[2]), (0, &rows[0])]);
    let wanted = (&prefix, Some(&high));
    let mut lookup = budget(5);
    assert!(index.find(&mut lookup, wanted).is_err(), "{:?}", lookup.usage());
    assert_eq!(lookup.usage().work, 5);
    assert_eq!(index.find(&mut budget(6), wanted), Ok(Some((0, &rows[0]))));
    let mut ample = budget(u64::MAX);
    for gap in ["", "b", "d"] {
        assert_eq!(index.find(&mut ample, (&prefix, Some(&key(2, gap)))), Ok(None), "{gap}");
    }
    assert_eq!(index.find(&mut ample, (&prefix, None)), Ok(None));
    let bytes = size_of::<super::Index<'_, (&Key, &Key)>>() as u64;
    let mut short_index = Account::new(
        Operation::Check,
        Limits {
            storage: bytes - 1,
            ..AMPLE
        },
    );
    assert!(sorted(&mut short_index, &rows[..0], parts).is_err(), "free index");
    assert_eq!(short_index.usage().work, 0);
    let mut one = budget(1);
    let empty = sorted(&mut one, &rows[..0], parts).unwrap();
    assert_eq!(one.usage().storage, bytes);
    assert_eq!(one.usage().work, 1);
    assert_eq!(empty.find(&mut budget(0), wanted), Ok(None));
    let keys = [&high, &low];
    let single = sorted(&mut ample, &keys, |k| (*k, None)).unwrap();
    assert_eq!(single.find(&mut budget(4), (&low, None)), Ok(Some((1, &&low))));
    assert_eq!(single.find(&mut ample, (&low, Some(&high))), Ok(None));
}

/// Claim: The third comparison is numeric and paid (´dec:pnfirst:order´).
/// Evidence: Exchanging 1 and 256 exposes byte ordering. Skipping the last
/// debit admits a short search and omitting the position accepts the gap.
/// ´claim:pnfirst:leg-position-orders-numerically´
/// ´test:unit:leg-position-orders-numerically´
#[test]
fn leg_position_orders_numerically() {
    let role = key(6, &"r".repeat(63));
    let endpoint = key(2, "p");
    let rows = [256, 1].map(|position| Incidence {
        role: role.clone(),
        endpoint: endpoint.clone(),
        position,
    });
    let mut a = budget(13);
    let index = super::legs(&mut a, &rows, |r| (&r.role, &r.endpoint, r.position)).unwrap();
    assert_eq!(a.usage().work, 13);
    assert_eq!(index.rows()[0].0, 1);
    assert_eq!(index.find(&mut budget(8), (&role, &endpoint, 1)), Ok(Some((1, &rows[1]))));
    let wanted = (&role, &endpoint, 256);
    assert!(index.find(&mut budget(3), wanted).is_err(), "free position");
    assert_eq!(index.find(&mut budget(4), wanted), Ok(Some((0, &rows[0]))));
    assert_eq!(index.find(&mut budget(8), (&role, &endpoint, 2)), Ok(None));
}

type Row = ([Key; 6], u32, Key);

fn project(row: &Row) -> (super::CellKey<'_>, &Key) {
    let ([author, family, source, target, role, endpoint], position, identity) = row;
    let cell = ([author, family, source, target], (role, endpoint, *position), None);
    (cell, identity)
}

/// Claim: Each cell part precedes identity (´alg:pnfirst:cells´) and costs
/// work only through the first difference (´tab:pnfirst:charges´).
/// Evidence: An opposing identity exposes a missing sort part. Exact and
/// short budgets expose a skipped debit or a comparison past the difference.
/// ´claim:pnfirst:cell-parts-precede-identity´
/// ´test:unit:cell-parts-precede-identity´
#[test]
fn cell_parts_precede_identity() {
    use std::cmp::Ordering::{Equal, Less};

    let low = ([1, 2, 3, 4, 5, 6].map(|tag| key(tag, "a")), 1, key(3, "z"));
    for part in 0..=7 {
        let mut high = low.clone();
        high.2 = key(3, "a");
        match part {
            0..=5 => high.0[part] = key(low.0[part].tag, "b"),
            6 => high.1 = 256,
            _ => {}
        }
        let rows = [high, low.clone()];
        let index = super::cells(&mut budget(9), &rows, project).unwrap();
        let offsets = if part == 7 { [0, 1] } else { [1, 0] };
        assert_eq!(index.rows()[0], (offsets[0], &rows[offsets[0]]), "part {part}");
        assert_eq!(index.rows()[1], (offsets[1], &rows[offsets[1]]), "part {part}");
        let left = index.group(&rows[1]);
        let right = index.group(&rows[0]);
        let work = u64::try_from((part + 1).min(7)).unwrap();
        let mut exact = budget(work);
        let expected = if part == 7 { Equal } else { Less };
        assert_eq!(super::compare_cell(&mut exact, left, right), Ok(expected), "part {part}");
        assert_eq!(exact.usage().work, work, "part {part}");
        let mut short = budget(work - 1);
        assert!(super::compare_cell(&mut short, left, right).is_err(), "free part {part}");
        assert_eq!(short.usage().work, work - 1, "part {part}");
        let reverse = expected.reverse();
        assert_eq!(
            super::compare_cell(&mut budget(work), right, left),
            Ok(reverse),
            "part {part}"
        );
    }
}

/// Claim: Earlier parts dominate every later difference (´alg:pnfirst:cells´).
/// Evidence: Each pair of neighbours disagrees in opposite directions.
/// A longer author, once on each side, also exposes charging only one payload.
/// ´claim:pnfirst:cell-order-follows-projection´
/// ´test:unit:cell-order-follows-projection´
#[test]
fn cell_order_follows_projection() {
    let base = ([1, 2, 3, 4, 5, 6].map(|tag| key(tag, "a")), 1, key(3, "a"));
    let mut rows = [0, 1, 2, 3, 4, 5, 6].map(|part| {
        let mut row = base.clone();
        if part == 6 {
            row.1 = 2;
        } else {
            row.0[part] = key(row.0[part].tag, "b");
        }
        row
    });
    rows[0].0[0] = key(1, &"b".repeat(65));
    let index = super::cells(&mut budget(u64::MAX), &rows, project).unwrap();
    let offsets: Vec<_> = index.rows().iter().map(|pair| pair.0).collect();
    assert_eq!(offsets, [6, 5, 4, 3, 2, 1, 0]);
    for pair in rows.windows(2) {
        let left = index.group(&pair[1]);
        let right = index.group(&pair[0]);
        assert!(
            super::compare_cell(&mut budget(u64::MAX), left, right).unwrap().is_lt(),
            "{pair:?}"
        );
    }
    assert!(super::compare_cell(&mut budget(1), index.group(&rows[1]), index.group(&rows[0])).is_err());
    assert!(super::compare_cell(&mut budget(1), index.group(&rows[0]), index.group(&rows[1])).is_err());
}

/// Claim: Sorting prepays the longest complete cell projection (´tab:pnfirst:charges´).
/// Evidence: Six single bytes, four position bytes and 54 identity bytes fill
/// one block. Dropping any part hides the next byte. Only one row grows, and
/// its smaller identity comes first, which a sort without identities misses.
/// ´claim:pnfirst:cell-order-pays-for-longest-projection´
/// ´test:unit:cell-order-pays-for-longest-projection´
#[test]
fn cell_order_pays_for_longest_projection() {
    let row = ([1, 2, 3, 4, 5, 6].map(|tag| key(tag, "a")), 1, key(3, &"z".repeat(54)));
    let mut rows = [row.clone(), row];
    // One index, two visits and two rows, then four comparisons per block.
    for (length, work) in [(54, 9), (55, 13)] {
        rows[1].2 = key(3, &"a".repeat(length));
        let mut short = budget(work - 1);
        let Err(fault) = super::cells(&mut short, &rows, project) else {
            panic!("sorted with only {} work for identity length {length}", work - 1);
        };
        assert!(matches!(fault.kind, FaultKind::ResourceExhausted(_)), "{fault:?}");
        assert_eq!(short.usage().work, 5, "identity length {length}");
        let mut exact = budget(work);
        let index = super::cells(&mut exact, &rows, project).unwrap();
        assert_eq!(exact.usage().work, work, "identity length {length}");
        assert_eq!(index.rows(), &[(1, &rows[1]), (0, &rows[0])]);
    }
}

/// Claim: Both legs order a cell, whichever is stored first (´alg:pnfirst:cells´),
/// and every comparison of them is paid (´tab:pnfirst:charges´).
/// Evidence: The same two legs stand in both stored orders, beside a cell with
/// the first alone, one that differs only in its second position, and one whose
/// lesser second end must not decide. Identities oppose the order of the cells. The
/// second end fills the block of the sort, leaves it, and then makes a leg of two.
/// ´claim:pnacts:both-legs-order-cells´
/// ´test:unit:both-legs-order-cells´
#[test]
fn both_legs_order_cells() {
    use std::cmp::Ordering::{Equal, Less};

    type Act = ([Key; 4], Vec<Incidence>, Key);
    fn paired((fields, legs, identity): &Act) -> (super::CellKey<'_>, &Key) {
        let mut legs = legs.iter().map(|leg| (&leg.role, &leg.endpoint, leg.position));
        let cell = (fields.each_ref(), legs.next().unwrap(), legs.next());
        (cell, identity)
    }
    let leg = |role: &str, end: &str, position| Incidence {
        role: key(6, role),
        endpoint: key(2, end),
        position,
    };
    let act = |legs, identity| ([1, 2, 3, 4].map(|tag| key(tag, "a")), legs, key(3, identity));
    for (length, sort, own) in [(48, 26, 1), (49, 41, 1), (60, 41, 2)] {
        let [low, high] = ["a", "p"].map(|end| end.repeat(length));
        let rows = [
            act(vec![leg("A", "b", 0), leg("T", &low, 1)], "a"),
            act(vec![leg("A", "a", 0), leg("T", &high, 2)], "b"),
            act(vec![leg("A", "a", 0), leg("T", &high, 1)], "y"),
            act(vec![leg("T", &high, 1), leg("A", "a", 0)], "x"),
            act(vec![leg("A", "a", 0)], "z"),
        ];
        // One index, five visits and five rows, then 5 * 3 for each block of the longest key.
        let mut short = budget(sort - 1);
        assert!(super::cells(&mut short, &rows, paired).is_err(), "{length}");
        assert_eq!(short.usage().work, 11, "{length}");
        let mut exact = budget(sort);
        let index = super::cells(&mut exact, &rows, paired).unwrap();
        assert_eq!(exact.usage().work, sort, "{length}");
        let offsets: Vec<_> = index.rows().iter().map(|pair| pair.0).collect();
        assert_eq!(offsets, [4, 3, 2, 1, 0], "{length}");
        // Four fields, the order within each act of two legs, then the parts of both legs up to a difference.
        let costs = [
            (Less, 4 + 2 * own + 2),
            (Less, 4 + 2 * own + 6),
            (Equal, 4 + 2 * own + 6),
            (Less, 4 + own + 3),
        ];
        for (pair, (expected, work)) in rows.windows(2).zip(costs) {
            let (left, right) = (index.group(&pair[1]), index.group(&pair[0]));
            let mut exact = budget(work);
            assert_eq!(super::compare_cell(&mut exact, left, right), Ok(expected), "{pair:?}");
            assert_eq!(exact.usage().work, work, "{pair:?}");
            let reverse = super::compare_cell(&mut budget(work), right, left);
            assert_eq!(reverse, Ok(expected.reverse()), "{pair:?}");
            assert!(super::compare_cell(&mut budget(work - 1), left, right).is_err(), "{pair:?}");
        }
    }
}
