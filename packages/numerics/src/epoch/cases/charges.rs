//! Row charges on independent accounts (´tab:pnfirst:charges´).
use super::super::{
    account::{Account, Measure},
    leaves, ordering,
};
use super::*;
use Category::{Read, Storage, Work};

fn fresh(op: Operation) -> Account {
    Account::new(op, AMPLE)
}

fn usage(read: u64, storage: u64, work: u64) -> Usage {
    Usage { read, storage, work }
}

fn one<T: Measure>(op: Operation, x: &T, want: Usage) {
    let mut account = fresh(op);
    account.import(x).unwrap();
    assert_eq!(account.usage(), want);
}

pub(super) fn short(used: Usage) -> [(Category, Limits); 3] {
    let u = Limits::from(used);
    [
        (Read, Limits { read: u.read - 1, ..u }),
        (
            Storage,
            Limits {
                storage: u.storage - 1,
                ..u
            },
        ),
        (Work, Limits { work: u.work - 1, ..u }),
    ]
}

fn boundaries<T: Measure>(op: Operation, x: &T, want: Usage) {
    let mut exact = Account::new(op, want.into());
    exact.import(x).unwrap();
    assert_eq!(exact.usage(), want);
    for (category, limit) in short(want) {
        let mut a = Account::new(op, limit);
        let f = a.import(x).unwrap_err();
        assert_eq!(f.spent, a.usage());
        assert_eq!(f.predicate.code(), "limit");
        assert_eq!((f.place.field, f.place.row), ("account", None));
        let FaultKind::ResourceExhausted(event) = f.kind else {
            panic!("{f:?}")
        };
        assert_eq!(event.category, category);
        let (prior, cap) = match category {
            Read => (f.spent.read, limit.read),
            Storage => (f.spent.storage, limit.storage),
            Work => (f.spent.work, limit.work),
        };
        assert_eq!(event.limit, cap);
        assert!(prior <= cap && cap - prior < event.requested);
    }
}

/// Claim: Even an empty Trial pays its header (´verif:pnwidth:trial-entry´).
/// Evidence: A short read exposes any skipped field (´tab:pnfirst:charges´).
/// ´claim:pnwidth:trial-import´
/// ´test:unit:trial-import´
#[test]
fn trial_import() {
    use crate::epoch::fixtures::{fraction, key, ratio};
    let date = key(0, "t");
    let row = TrialRow {
        actor: key(Key::ACTOR, "A"),
        point: ratio("1", &date),
        range: RangeSupport {
            quantity: Quantity::Ratio,
            boundary: date.clone(),
            vintage: date,
            lower: fraction("1"),
            upper: fraction("1"),
        },
    };
    let root = size_of::<Image>() as u64;
    one(Operation::Check, &Image::Unique, usage(16, root, 1));
    one(Operation::Check, &Image::Trial(vec![]), usage(32, root, 2));
    let full = usage(200, root + size_of::<TrialRow>() as u64 + 8, 12);
    let empty = usage(32, root, 2);
    boundaries(Operation::Check, &Image::ZeroAnchor(vec![]), empty);
    let anchor = ZeroRow {
        actor: row.actor.clone(),
        range: row.range.clone(),
    };
    boundaries(
        Operation::Check,
        &Image::ZeroAnchor(vec![anchor]),
        usage(133, root + size_of::<ZeroRow>() as u64 + 5, 8),
    );
    boundaries(Operation::Check, &Image::Trial(vec![row]), full);
}

fn imports(runs: &mut Runs, op: Operation) {
    let (c, _) = inputs::input("R");
    let a = &c.entering.current[0];
    let leg = &a.incidence[0];
    let mut parent_only = a.clone();
    parent_only.incidence.clear();
    let parent = usage(210, size_of::<Act>() as u64 + 18, 12);
    let child = usage(56, size_of::<Incidence>() as u64 + 8, 3);
    runs.row(&format!("L1 {op:?}"), || {
        one(op, &c.frame.anchors[0], usage(52, size_of::<Anchor>() as u64 + 4, 3));
    });
    runs.row(&format!("L2 {op:?}"), || {
        one(op, &c.entering.gross[0], usage(105, size_of::<Gross>() as u64 + 9, 6));
    });
    runs.row(&format!("L4 {op:?}"), || {
        one(op, &parent_only, parent);
        one(op, leg, child);
    });
    runs.row(&format!("L13 {op:?} parent"), || boundaries(op, &parent_only, parent));
    runs.row(&format!("L13 {op:?} leg"), || boundaries(op, leg, child));
    runs.row(&format!("L6 {op:?}"), || {
        let mut account = fresh(op);
        account.row::<AuthorColumns>().unwrap();
        account.row::<AuthorColumns>().unwrap();
        assert_eq!(account.usage(), usage(0, 2 * size_of::<AuthorColumns>() as u64, 2));
    });
    runs.row(&format!("L11 {op:?}"), || {
        let (scaled, _) = inputs::input("V20");
        for x in &scaled.entering.gross {
            one(op, x, usage(102, size_of::<Gross>() as u64 + 6, 6));
        }
    });
    runs.row(&format!("L19 {op:?}"), || {
        let (form, _) = inputs::input("U8");
        one(op, &form.frame.overrides[0], usage(84, size_of::<Named>() as u64 + 4, 5));
        assert_eq!(
            leaves::count(&mut fresh(op), &form).unwrap(),
            leaves::count(&mut fresh(op), &c).unwrap() + 1
        );
    });
}

fn projections(c: &Causes, a: &mut Account) {
    for row in &c.frame.anchors {
        a.import(row).unwrap();
    }
    for row in &c.entering.gross {
        a.import(row).unwrap();
    }
    for row in &c.entering.current {
        a.import(row).unwrap();
    }
}

fn tariff(runs: &mut Runs, op: Operation) {
    let (c, _) = inputs::input("R");
    runs.row(&format!("L5 {op:?}"), || {
        let mut a = fresh(op);
        projections(&c, &mut a);
        let storage = 2 * (size_of::<Anchor>() + size_of::<Gross>() + size_of::<Act>() + size_of::<Incidence>()) as u64 + 78;
        assert_eq!(a.usage(), usage(846, storage, 48));
        if op == Operation::Check {
            projections(&c, &mut a);
            assert_eq!(a.usage(), usage(1692, storage * 2, 96));
        }
    });
    runs.row(&format!("L10 {op:?}"), || {
        let mut changed = c.clone();
        let long = inputs::act(&"a".repeat(65));
        changed.entering.current[0].identity = long.clone();
        changed.frame.anchors[0].registration = long;
        let mut a = fresh(op);
        projections(&changed, &mut a);
        assert_eq!(a.usage().read, 974);
        a.order(2, 65).unwrap();
        a.order(2, 1).unwrap();
        assert_eq!(a.usage().work, 60);
    });
    runs.row(&format!("L12 {op:?}"), || {
        let mut a = fresh(op);
        for _ in 0..3 {
            a.visit().unwrap();
        }
        assert_eq!(a.usage(), usage(0, 0, 3));
        for _ in 0..3 {
            a.visit().unwrap();
        }
        assert_eq!(a.usage(), usage(0, 0, 6));
    });
}

// An act compares five Keys, tag and boundary and the three fields of its leg, never a list header.
fn maps(runs: &mut Runs) {
    for (id, count, width, work) in [("L7", 2, 3, 14), ("L8", 2, 10, 28), ("L9", 3, 6, 30)] {
        runs.row(id, || {
            let mut a = fresh(Operation::Check);
            let name = inputs::actor("A");
            a.order(count, 1).unwrap();
            a.order(count, 1).unwrap();
            for _ in 0..count {
                for _ in 0..width {
                    assert!(ordering::compare(&mut a, (&name, None), (&name, None)).unwrap().is_eq());
                }
            }
            assert_eq!(a.usage(), usage(0, 0, work));
            if id == "L8" {
                for _ in 0..4 {
                    a.order(1, 1).unwrap();
                }
                assert_eq!(a.usage(), usage(0, 0, 32));
            }
        });
    }
}

/// Claim: List headers and the separate leg incur distinct import charges.
/// Evidence: Exact and short projections at the row boundary (´dec:pnfirst:charges´).
/// ´test:unit:registration-charges´
#[test]
fn registration_charges() {
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        imports(&mut runs, op);
        runs.row(&format!("H1 import {op:?}"), || {
            let (c, _) = inputs::input("H1");
            let mut account = fresh(op);
            projections(&c, &mut account);
            let bytes = 2 * size_of::<Anchor>()
                + 2 * size_of::<Gross>()
                + 3 * size_of::<Act>()
                + 3 * size_of::<Incidence>()
                + 2 * size_of::<Named>()
                + 4 * size_of::<Key>();
            assert_eq!(account.usage(), usage(1359, bytes as u64 + 127, 77));
        });
        tariff(&mut runs, op);
    }
    maps(&mut runs);
    runs.row("L17", || {
        let (mut c, _) = inputs::input("P1");
        c.entering.current[2].act_references = vec![inputs::act("a"), inputs::act("b")];
        let mut r = record(&c);
        r.causes.0.entering.current[2].act_references.reverse();
        let mut account = fresh(Operation::Check);
        let mut left = c.entering.current[2].act_references.clone();
        let mut right = r.causes.0.entering.current[2].act_references.clone();
        for list in [&mut left, &mut right] {
            account.order(list.len(), 1).unwrap();
            list.sort_unstable();
        }
        for (x, y) in left.iter().zip(&right) {
            assert!(ordering::compare(&mut account, (x, None), (y, None)).unwrap().is_eq());
        }
        assert_eq!(account.usage(), usage(0, 0, 10));
        assert_eq!(left, [inputs::act("a"), inputs::act("b")]);
    });
    runs.finish();
}

/// Claim: Reversing reference order on the record keeps the same projection.
/// Evidence: The display comparison and both calls cover the two sorted keys (´dec:pnfirst:order´).
/// ´test:unit:reference-order´
#[test]
fn reference_order() {
    let (mut c, _) = inputs::input("P1");
    c.entering.current[2].act_references = vec![inputs::act("a"), inputs::act("b")];
    let mut r = record(&c);
    r.causes.0.entering.current[2].act_references.reverse();
    let mut runs = Runs::default();
    let row = registrations::Row::new("L17", "as P1", "OK", "", &[None], "–", "");
    registrations::pair_row(&mut runs, &row, &c, &r);
    runs.finish();
}
