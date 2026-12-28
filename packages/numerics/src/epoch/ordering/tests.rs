use super::sorted;
use crate::epoch::{
    account::{Account, Limits},
    fixtures::key,
    tests::AMPLE,
    values::{FaultKind, Key, Operation},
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
    use crate::epoch::values::Incidence;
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
