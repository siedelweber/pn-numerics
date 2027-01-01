//! The first tariff and a monotone account (´tab:pnfirst:charges´).
//!

use std::mem::{size_of, size_of_val};

use super::values::{
    Category, Exhausted, Fault, FaultKind, Fraction, Key, Operation, Origin, Place, Projection, Quantity, Subject, Value,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Usage {
    pub read: u64,
    pub storage: u64,
    pub work: u64,
}

impl Usage {
    fn plus(self, more: Self) -> Option<Self> {
        Some(Self {
            read: self.read.checked_add(more.read)?,
            storage: self.storage.checked_add(more.storage)?,
            work: self.work.checked_add(more.work)?,
        })
    }
}

pub(crate) type Limits = Usage;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Phase {
    Preparation,
    Production,
    Verification,
}

pub(crate) trait Measure {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault>;
    fn equal_paid(&self, other: &Self, account: &mut Account) -> Result<bool, Fault>;
}

#[derive(Clone, Copy)]
enum Price {
    Import,
    Keep,
}

/// Pays for a row while walking it: a field before its length, a payload before its data.
pub(crate) struct Walk<'a> {
    account: &'a mut Account,
    price: Price,
    root_storage: u64,
}

impl Walk<'_> {
    pub fn field(&mut self) -> Result<(), Fault> {
        match self.price {
            Price::Import => self.account.debit(16, std::mem::take(&mut self.root_storage), 1),
            Price::Keep => Ok(()),
        }
    }

    pub fn text(&mut self, len: usize) -> Result<(), Fault> {
        let len = as_u64(len);
        match self.price {
            Price::Import => self.account.debit(len, len, 0),
            Price::Keep => self.account.debit(0, len, 0),
        }
    }

    /// Each kept element is a built row and costs one work, as a root does.
    pub fn list(&mut self, rows: usize, bytes: usize) -> Result<(), Fault> {
        match self.price {
            Price::Import => {
                // A place holds its row, counted from zero, in u32. After this test every later place can.
                if u32::try_from(rows.saturating_sub(1)).is_err() {
                    return Err(self.account.fault(FaultKind::Unsupported, ACCOUNT, "row position"));
                }
                self.account.debit(0, as_u64(bytes), 0)
            }
            Price::Keep => self.account.debit(0, as_u64(bytes), as_u64(rows)),
        }
    }
}

impl<T: Measure> Measure for Vec<T> {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.field()?;
        walk.list(self.len(), size_of_val(self.as_slice()))?;
        self.iter().try_for_each(|item| item.walk(walk))
    }
    fn equal_paid(&self, other: &Self, account: &mut Account) -> Result<bool, Fault> {
        account.debit(0, 0, 1)?;
        if self.len() != other.len() {
            return Ok(false);
        }
        let mut equal = true;
        for (left, right) in self.iter().zip(other) {
            equal &= account.same(left, right)?;
        }
        Ok(equal)
    }
}

impl<T: Measure> Measure for Option<T> {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        self.iter().try_for_each(|value| value.walk(walk))
    }
    fn equal_paid(&self, other: &Self, account: &mut Account) -> Result<bool, Fault> {
        match (self, other) {
            (Some(left), Some(right)) => account.same(left, right),
            (None, None) => Ok(true),
            _ => {
                account.debit(0, 0, 1)?;
                Ok(false)
            }
        }
    }
}

impl<T: Measure> Measure for Box<T> {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.list(0, size_of::<T>())?;
        self.as_ref().walk(walk)
    }
    fn equal_paid(&self, other: &Self, account: &mut Account) -> Result<bool, Fault> {
        account.same(self.as_ref(), other.as_ref())
    }
}

impl Measure for &'static str {
    fn walk(&self, walk: &mut Walk<'_>) -> Result<(), Fault> {
        walk.field()
    }
    fn equal_paid(&self, other: &Self, account: &mut Account) -> Result<bool, Fault> {
        account.equal(self.as_bytes(), other.as_bytes())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Receipt {
    pub operation: Operation,
    pub subject: Option<Subject>,
    pub phase: Phase,
    pub implementation: &'static str,
    pub dependency: &'static str,
    pub toolchain: Option<&'static str>,
    pub usage: Usage,
    pub phases: [Usage; 3],
    pub child_work: u64,
    pub fresh: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Reply<T> {
    pub result: T,
    pub receipt: Receipt,
}

const ACCOUNT: Place = Place {
    projection: Projection::Epoch,
    field: "account",
    row: None,
};

pub(crate) struct Account {
    operation: Operation,
    limits: Limits,
    total: Usage,
    phases: [Usage; 3],
    phase: Phase,
    child_work: u64,
    subject: Option<Subject>,
}

impl Account {
    pub fn new(operation: Operation, limits: Limits) -> Self {
        Self {
            operation,
            limits,
            total: Usage::default(),
            phases: [Usage::default(); 3],
            phase: Phase::Preparation,
            child_work: 0,
            subject: None,
        }
    }

    pub fn open(&mut self) -> Result<(), Fault> {
        self.debit(0, 131_072, 1)
    }

    pub fn phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    pub const fn usage(&self) -> Usage {
        self.total
    }

    /// Name the question once the caller's causes are imported and before any of them is tested.
    /// Every later refusal then carries it, and an earlier stop has none (´alg:pnfirst:account´).
    pub fn subject(&mut self, interpretation: &Key, standing_rules: &Key, current: &Key) -> Result<(), Fault> {
        self.row::<Subject>()?;
        self.subject = Some(Subject {
            interpretation: self.keep(interpretation)?,
            standing_rules: self.keep(standing_rules)?,
            current: self.keep(current)?,
        });
        Ok(())
    }

    pub fn remaining_work(&self) -> u64 {
        self.limits.work - self.total.work
    }

    /// Check all categories before changing any of them. A refused debit spends nothing.
    pub fn debit(&mut self, read: u64, storage: u64, work: u64) -> Result<(), Fault> {
        let more = Usage { read, storage, work };
        let next = self
            .total
            .plus(more)
            .ok_or_else(|| self.fault(FaultKind::Unsupported, ACCOUNT, "u64 overflow"))?;
        for (category, limit, after, requested) in [
            (Category::Read, self.limits.read, next.read, read),
            (Category::Storage, self.limits.storage, next.storage, storage),
            (Category::Work, self.limits.work, next.work, work),
        ] {
            if after > limit {
                let kind = FaultKind::ResourceExhausted(Exhausted {
                    category,
                    limit,
                    requested,
                });
                return Err(self.fault(kind, ACCOUNT, "limit"));
            }
        }
        let index = self.phase as usize;
        let phase = self.phases[index]
            .plus(more)
            .ok_or_else(|| self.fault(FaultKind::Unsupported, ACCOUNT, "u64 overflow"))?;
        self.total = next;
        self.phases[index] = phase;
        Ok(())
    }

    pub fn fault(&self, kind: FaultKind, place: Place, predicate: &'static str) -> Fault {
        let origin = match kind {
            FaultKind::ResourceExhausted(_) | FaultKind::PrecisionExhausted(_) => Origin::Limit,
            FaultKind::Interrupted | FaultKind::BackendFailure => Origin::Backend,
            FaultKind::InvalidRequest | FaultKind::Unsupported | FaultKind::PremiseNotEstablished => Origin::Input,
        };
        Fault {
            witness: None,
            kind,
            operation: self.operation,
            place,
            predicate,
            phase: self.phase,
            origin,
            spent: self.total,
            child_work: self.child_work,
        }
    }

    /// A deferred fault keeps its origin and reports the spend when the pass stops (´rule:pnfirst:competing´).
    pub(super) fn at_stop(&self, fault: Fault) -> Fault {
        Fault {
            spent: self.total,
            child_work: self.child_work,
            ..fault
        }
    }

    /// The first field pays the root size with its read, so read is tested first.
    pub fn import<T: Measure>(&mut self, row: &T) -> Result<(), Fault> {
        let mut walk = Walk {
            account: self,
            price: Price::Import,
            root_storage: as_u64(size_of::<T>()),
        };
        row.walk(&mut walk)?;
        if walk.root_storage != 0 {
            walk.account.debit(0, walk.root_storage, 0)?;
        }
        Ok(())
    }

    pub fn copy<T: Measure + Clone>(&mut self, row: &T) -> Result<T, Fault> {
        self.row::<T>()?;
        self.keep(row)
    }

    /// Pay for the texts of a field and clone it into a row that is paid as a whole.
    pub fn keep<T: Measure + Clone>(&mut self, field: &T) -> Result<T, Fault> {
        self.walk(field, Price::Keep)?;
        Ok(field.clone())
    }

    /// Each corresponding field pays for its longer side before it is compared.
    pub fn same<T: Measure>(&mut self, left: &T, right: &T) -> Result<bool, Fault> {
        left.equal_paid(right, self)
    }

    pub fn equal(&mut self, left: &[u8], right: &[u8]) -> Result<bool, Fault> {
        self.order(1, left.len().max(right.len()))?;
        Ok(left == right)
    }

    fn walk<T: Measure>(&mut self, row: &T, price: Price) -> Result<(), Fault> {
        row.walk(&mut Walk {
            account: self,
            price,
            root_storage: 0,
        })
    }

    pub fn row<T>(&mut self) -> Result<(), Fault> {
        self.debit(0, as_u64(size_of::<T>()), 1)
    }

    /// A value inside a row pays only for its keys. Its number was paid when it was calculated.
    pub fn value(&mut self, quantity: &Quantity, boundary: &Key, vintage: &Key, number: Fraction) -> Result<Value, Fault> {
        Ok(Value {
            quantity: self.keep(quantity)?,
            boundary: self.keep(boundary)?,
            vintage: self.keep(vintage)?,
            number,
        })
    }

    pub fn visit(&mut self) -> Result<(), Fault> {
        self.debit(0, 0, 1)
    }

    /// Sorting prepays n times the bit length of n comparisons at the longest key.
    pub fn order(&mut self, rows: usize, longest: usize) -> Result<(), Fault> {
        let n = as_u64(rows);
        let blocks = as_u64(longest).div_ceil(64).max(1);
        let work = n
            .checked_mul(u64::from(n.bit_width()))
            .and_then(|comparisons| comparisons.checked_mul(blocks))
            .ok_or_else(|| self.fault(FaultKind::Unsupported, ACCOUNT, "u64 overflow"))?;
        self.debit(0, 0, work)
    }

    /// Pay for the text of a calculated number.
    pub fn text(&mut self, len: usize) -> Result<(), Fault> {
        self.debit(0, as_u64(len), 0)
    }

    pub fn child_work(&mut self, used: u64) -> Result<(), Fault> {
        self.debit(0, 0, used)?;
        self.child_work += used;
        Ok(())
    }

    /// nrz names the work it would have needed in all, the part already used included.
    pub fn out_of_work(&self, place: Place, needed: u64, child_used: u64) -> Fault {
        let kind = FaultKind::ResourceExhausted(Exhausted {
            category: Category::Work,
            limit: self.limits.work,
            requested: needed.saturating_sub(child_used),
        });
        Fault {
            origin: Origin::Backend,
            ..self.fault(kind, place, "limit")
        }
    }

    pub fn reply<T>(self, result: T) -> Reply<T> {
        Reply {
            result,
            receipt: Receipt {
                operation: self.operation,
                subject: self.subject,
                phase: self.phase,
                implementation: concat!(env!("CARGO_PKG_VERSION"), "/first-epoch/tariff-1"),
                dependency: "nrz 2628abd36f8b700c60a35e5a9134b7f7c8ed2367",
                toolchain: None,
                usage: self.total,
                phases: self.phases,
                child_work: self.child_work,
                fresh: true,
            },
        }
    }
}

/// A length that exceeds u64 reaches the overflow check of the next debit.
fn as_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

/// Claim: Import refuses an unrepresentable position before paying for the list (´alg:pnfirst:account´).
/// Evidence: Give the paid header the last legal count with zero-sized rows, then one more
/// with a one-byte storage request. Charging first would hit the storage limit.
/// ´claim:pnfirst:import-bounds-row-positions´
/// ´test:unit:import-bounds-row-positions´
#[test]
fn import_bounds_row_positions() {
    let mut account = Account::new(
        Operation::Check,
        Limits {
            read: 16,
            storage: 0,
            work: 1,
        },
    );
    let mut walk = Walk {
        account: &mut account,
        price: Price::Import,
        root_storage: 0,
    };
    walk.field().unwrap();
    walk.list(0, 0).unwrap();
    let Some(last_count) = (u32::MAX as usize).checked_add(1) else {
        return;
    };
    walk.list(last_count, 0).unwrap();
    let before = walk.account.usage();
    let fault = walk.list(last_count + 1, 1).unwrap_err();
    assert_eq!(fault.kind, FaultKind::Unsupported);
    assert_eq!(fault.place, ACCOUNT);
    assert_eq!(fault.predicate, "row position");
    assert_eq!(walk.account.usage(), before);
}
