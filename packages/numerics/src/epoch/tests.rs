//! Ground controls of (´tab:pnfirst:controls´).

use super::{
    account::{Account, Limits, Measure, Phase, Usage, Walk},
    arithmetic::{producer, verifier},
    values::{
        Attempt, Category, Comparison, Difference, Exhausted, Fault, FaultKind, Fraction, GainComparison, Goal, Key, Node,
        Operation, Origin, Pair, Place, Power, Projection, Quantity, Question, RangeSupport, Relation, Support, Value, Verdict,
        rows,
    },
};
use crate::epoch::reason::Reason;
use std::{cmp::Ordering, mem::size_of};

use super::fixtures::key as hand_key;
use super::fixtures::{empty_causes as base, empty_record as record, fraction, ratio};
use super::values::{Mass, Rule};
pub(super) const AMPLE: Limits = Usage {
    read: u64::MAX,
    storage: u64::MAX,
    work: u64::MAX,
};

/// A panic in one half must not hide another failing row.
#[derive(Default)]
pub(super) struct Runs(Vec<String>);

impl Runs {
    pub(super) fn row(&mut self, id: &str, run: impl FnOnce()) {
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
            let detail = payload
                .downcast_ref::<String>()
                .map_or_else(|| payload.downcast_ref::<&str>().copied().unwrap_or("panic"), String::as_str);
            self.0.push(format!("{id}: {detail}"));
        }
    }
    #[track_caller]
    pub(super) fn finish(self) {
        assert!(self.0.is_empty(), "{}", self.0.join("\n"));
    }
}

macro_rules! halves {
    ($runs:ident,$label:expr,$account:ident,$half:ident,$body:block) => {
        $runs.row(&format!("{} producer", $label), || {
            use producer as $half;
            let mut $account = ample(Operation::Evaluate);
            $body
        });
        $runs.row(&format!("{} verifier", $label), || {
            use verifier as $half;
            let mut $account = ample(Operation::Check);
            $body
        });
    };
}

const WALL: Place = Place {
    projection: Projection::Causes,
    field: "present.wall",
    row: None,
};
const RUNG: Place = Place {
    projection: Projection::Record,
    field: "record.attempts.rung",
    row: Some(0),
};

fn ample(operation: Operation) -> Account {
    let mut account = Account::new(operation, AMPLE);
    account.open().unwrap();
    account
}

fn byte_key(tag: u8, byte: u8) -> Key {
    Key { tag, bytes: vec![byte] }
}
fn count(number: &str) -> Value {
    Value {
        quantity: Quantity::Count,
        boundary: byte_key(Key::BOUNDARY, b'b'),
        vintage: byte_key(Key::BOUNDARY, b'b'),
        number: Fraction(number.into()),
    }
}

/// Claim: Each half calculates all six operations on independent exact expectations.
/// Evidence: Fractions with denominator 35 and exchanged comparisons.
/// (´tab:pnfirst:controls´) ´claim:pnfirst:ground-exact-halves´
/// ´test:unit:ground-exact-halves´
#[test]
fn ground_exact_halves() {
    let mut runs = Runs::default();
    halves!(runs, "N1–N9", account, half, {
        let a = half::read(WALL, &Fraction("-3/7".into()), &mut account).unwrap();
        let b = half::read(RUNG, &Fraction("1/5".into()), &mut account).unwrap();
        assert_eq!(half::sum(WALL, &a, &b, &mut account).unwrap().text(), "-8/35");
        assert_eq!(half::difference(WALL, &a, &b, &mut account).unwrap().text(), "-22/35");
        assert_eq!(half::product(WALL, &a, &b, &mut account).unwrap().text(), "-3/35");
        assert_eq!(half::quotient(WALL, &a, &b, &mut account).unwrap().text(), "-15/7");
        assert_eq!(half::negate(WALL, &a, &mut account).unwrap().text(), "3/7");
        assert_eq!(half::order(WALL, &a, &b, &mut account).unwrap(), Ordering::Less);
        assert_eq!(half::order(WALL, &b, &a, &mut account).unwrap(), Ordering::Greater);
        assert_eq!(half::order(WALL, &a, &a, &mut account).unwrap(), Ordering::Equal);
    });
    runs.finish();
}

/// Claim: Both routes refuse bad spellings before nrz and retain the row of failure.
/// Evidence: Canonical and ASCII neighbours from (´tab:pnfirst:controls´).
/// ´claim:pnfirst:ground-number-spellings´
/// ´test:unit:ground-number-spellings´
#[test]
fn ground_number_spellings() {
    for bad in ["2/2", "01", "+1", "-0", "1/0", "1e200", "١", "", "1/", "1/1", "1/2/3"] {
        let mut p = ample(Operation::Evaluate);
        let fault = producer::read(WALL, &Fraction(bad.into()), &mut p).unwrap_err();
        assert_eq!(fault.kind, FaultKind::InvalidRequest, "producer {bad}");
        assert_eq!(fault.place, WALL);
        assert_eq!(fault.predicate.code(), "spelling");
        assert_eq!(fault.operation, Operation::Evaluate);
        if bad != "2/2" {
            assert_eq!(fault.child_work, 0, "grammar precedes nrz for {bad}");
        }
        let mut v = ample(Operation::Check);
        let fault = verifier::read(RUNG, &Fraction(bad.into()), &mut v).unwrap_err();
        assert_eq!(fault.kind, FaultKind::InvalidRequest, "verifier {bad}");
        assert_eq!(fault.place, RUNG);
        assert_eq!(fault.operation, Operation::Check);
        if bad != "2/2" {
            assert_eq!(fault.child_work, 0, "grammar precedes nrz for {bad}");
        }
    }
    // A bad final byte still proves a defect beyond the limit (´rule:pnfirst:competing´).
    let bad = Fraction(format!("{}!", "9".repeat(2470)));
    let mut p = ample(Operation::Evaluate);
    let mut v = ample(Operation::Check);
    assert_eq!(producer::read(WALL, &bad, &mut p).unwrap_err().predicate.code(), "spelling");
    assert_eq!(verifier::read(RUNG, &bad, &mut v).unwrap_err().predicate.code(), "spelling");
    let oversized = Fraction("9".repeat(2471));
    let mut p = ample(Operation::Evaluate);
    let mut v = ample(Operation::Check);
    assert_eq!(producer::read(WALL, &oversized, &mut p).unwrap_err().predicate.code(), "size");
    assert_eq!(verifier::read(RUNG, &oversized, &mut v).unwrap_err().predicate.code(), "size");
    let bad = count("01");
    assert_eq!(
        producer::natural(WALL, &bad, &ample(Operation::Evaluate))
            .unwrap_err()
            .predicate,
        Reason::SPELLING
    );
    assert_eq!(
        verifier::natural(WALL, &bad, &ample(Operation::Check)).unwrap_err().predicate,
        Reason::SPELLING
    );
    assert_eq!(producer::natural(WALL, &count("0"), &ample(Operation::Evaluate)).unwrap(), 0);
    assert_eq!(verifier::natural(WALL, &count("0"), &ample(Operation::Check)).unwrap(), 0);
    let mut wrong = count("1");
    wrong.quantity = Quantity::Ratio;
    assert_eq!(
        producer::natural(WALL, &wrong, &ample(Operation::Evaluate))
            .unwrap_err()
            .predicate,
        Reason::QUANTITY
    );
}

rows! { TinyRow { first: Key, second: Key, empty: Vec<Key> } }

/// Claim: A declared row costs the literal tariff, and a failed debit changes no counter.
/// Evidence: Two one-byte keys and one empty list header cost 50 read and 3 work.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-tariff´
/// ´test:unit:ground-tariff´
#[test]
fn ground_tariff() {
    let row = TinyRow {
        first: byte_key(Key::ACTOR, b'a'),
        second: byte_key(Key::PROFILE, b'b'),
        empty: vec![],
    };
    let mut account = ample(Operation::Evaluate);
    let before = account.usage();
    account.import(&row).unwrap();
    let after = account.usage();
    assert_eq!(after.read - before.read, 50);
    assert_eq!(after.storage - before.storage, size_of::<TinyRow>() as u64 + 2);
    assert_eq!(after.work - before.work, 3);
    let before = account.usage();
    assert!(!account.same(&Fraction("a".repeat(64)), &Fraction("a".repeat(65))).unwrap());
    assert_eq!(account.usage().work - before.work, 2);
    let mut exact = Account::new(
        Operation::Evaluate,
        Limits {
            read: 50,
            storage: 131_072 + size_of::<TinyRow>() as u64 + 2,
            work: 4,
        },
    );
    exact.open().unwrap();
    exact.import(&row).unwrap();
    let before = exact.usage();
    let fault = exact.debit(1, 0, 0).unwrap_err();
    assert_eq!(
        fault.kind,
        FaultKind::ResourceExhausted(Exhausted {
            category: Category::Read,
            limit: 50,
            requested: 1
        })
    );
    assert_eq!(fault.spent, before);
    assert_eq!(exact.usage(), before);
}

/// Claim: A gain comparison leaves the charge of every other comparison alone, and its copy pays for what stands
/// behind the pointer (´alg:pnwidth:show´).
/// Evidence: Four numbers and three pairs of dates have 22 text bytes. Without the box the wall alone would widen
/// the row of every comparison. A copy that charges only the pointer costs too little (´tab:pnfirst:charges´).
/// An inverse ideal is boxed for the same reason.
/// ´claim:pnwidth:gain-tariff´
/// ´test:unit:gain-tariff´
#[test]
fn gain_tariff() {
    let now = hand_key(Key::BOUNDARY, "n");
    let gain = Comparison::Gain(Box::new(GainComparison {
        wall: ratio("63/740", &now),
        left: RangeSupport {
            quantity: Quantity::Ratio,
            boundary: now.clone(),
            vintage: now.clone(),
            lower: fraction("9/10"),
            upper: fraction("11/10"),
        },
        relation: Relation::LessEqual,
        right: ratio("1", &now),
        verdict: Verdict::Indecisive,
    }));
    assert_eq!(size_of::<Comparison>(), size_of::<super::values::Tested>());
    assert_eq!(size_of::<super::values::Ideal>(), size_of::<Value>());
    let mut account = ample(Operation::Check);
    let before = account.usage();
    assert_eq!(account.copy(&gain).unwrap(), gain);
    let after = account.usage();
    assert_eq!(
        after.storage - before.storage,
        (size_of::<Comparison>() + size_of::<GainComparison>() + 22) as u64
    );
    assert_eq!(after.work - before.work, 1);
}

/// Claim: An attempt's ten fields and seven text bytes cost 167 read.
/// Evidence: Four fields in its rung, one support tag and five range fields.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-attempt-tariff´
/// ´test:unit:ground-attempt-tariff´
#[test]
fn ground_attempt_tariff() {
    let bound = byte_key(Key::BOUNDARY, b'b');
    let attempt = Attempt {
        rung: count("1"),
        support: Support::Range(Box::new(RangeSupport {
            quantity: Quantity::Ratio,
            boundary: bound.clone(),
            vintage: bound,
            lower: Fraction("0".into()),
            upper: Fraction("0".into()),
        })),
    };
    let mut account = ample(Operation::Evaluate);
    let before = account.usage();
    account.import(&attempt).unwrap();
    assert_eq!(account.usage().read - before.read, 167);
    assert_eq!(
        account.usage().storage - before.storage,
        (size_of::<Attempt>() + size_of::<RangeSupport>() + 7) as u64
    );
    assert_eq!(account.usage().work - before.work, 10);
}

/// Claim: Whoever builds a question pays one work for it and for each pair and node, and each text once.
/// Evidence: One pair, four nodes and thirteen text bytes, of which the exponent and the threshold hold five.
/// The four links are part of their nodes. Charged as rows they would add four work.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-question-tariff´
/// ´test:unit:ground-question-tariff´
#[test]
fn ground_question_tariff() {
    let question = Question {
        pairs: vec![Pair {
            lower: Fraction("-3/7".into()),
            upper: Fraction("1/5".into()),
        }],
        nodes: vec![
            Node::Variable(0),
            Node::Literal(Fraction("8".into())),
            Node::Subtract(Difference {
                minuend: 1,
                subtrahend: 0,
            }),
            Node::PositivePower(Power {
                base: 2,
                exponent: Fraction("2/3".into()),
            }),
        ],
        goal: Goal::LessThan(Fraction("10".into())),
    };
    let mut account = ample(Operation::Evaluate);
    let before = account.usage();
    account.copy(&question).unwrap();
    assert_eq!(account.usage().read, before.read);
    assert_eq!(
        account.usage().storage - before.storage,
        (size_of::<Question>() + size_of::<Pair>() + 4 * size_of::<Node>() + 13) as u64
    );
    assert_eq!(account.usage().work - before.work, 6);
}

/// Claim: The opening refuses before input and says what was requested.
/// Evidence: A zero allowance cannot pay the 131,072-byte opening.
/// (´tab:pnfirst:controls´) ´claim:pnfirst:ground-opening´
/// ´test:unit:ground-opening´
#[test]
fn ground_opening() {
    let mut account = Account::new(Operation::Check, Limits::default());
    let fault = account.open().unwrap_err();
    assert_eq!(
        fault.kind,
        FaultKind::ResourceExhausted(Exhausted {
            category: Category::Storage,
            limit: 0,
            requested: 131_072
        })
    );
    assert_eq!(fault.spent, Limits::default());
    assert_eq!(fault.operation, Operation::Check);
    assert_eq!(account.usage(), Limits::default());
}

/// Claim: nrz work refusals report the caller's limit and work already spent.
/// Evidence: A completed parse gives the exact limit; one less refuses after some work.
/// (´req:pnfirst:reserve´) ´claim:pnfirst:ground-loan´
/// ´test:unit:ground-loan´
#[test]
fn ground_loan() {
    for operation in [Operation::Evaluate, Operation::Check] {
        let mut ample_account = ample(operation);
        match operation {
            Operation::Evaluate => {
                producer::read(WALL, &Fraction("3/37".into()), &mut ample_account).unwrap();
            }
            Operation::Check => {
                verifier::read(WALL, &Fraction("3/37".into()), &mut ample_account).unwrap();
            }
        }
        let completed = ample_account.usage();
        assert!(completed.work > 2);
        let limit = completed.work - 1;
        let mut account = Account::new(
            operation,
            Limits {
                read: 1_000,
                storage: 1_000_000,
                work: limit,
            },
        );
        account.open().unwrap();
        let fault = match operation {
            Operation::Evaluate => producer::read(WALL, &Fraction("3/37".into()), &mut account).unwrap_err(),
            Operation::Check => verifier::read(WALL, &Fraction("3/37".into()), &mut account).unwrap_err(),
        };
        assert!(
            matches!(fault.kind, FaultKind::ResourceExhausted(Exhausted { category: Category::Work, limit: found, .. }) if found == limit)
        );
        assert_eq!(fault.origin, Origin::Backend);
        assert_eq!(fault.operation, operation);
        assert_eq!(fault.place, WALL);
        assert!(fault.child_work > 0);
        assert_eq!(fault.spent, account.usage());
    }
}

rows! { KeyPair { first: Key, second: Key } }

/// Claim: Imported list rows pay their fields only; copied rows pay their row charge.
/// Evidence: Two mass rows and one retained key are costed from the literal tariff.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-list-import´
/// ´test:unit:ground-list-import´
#[test]
fn ground_list_import() {
    let at = byte_key(Key::BOUNDARY, b'b');
    let mass = super::values::Mass {
        family: Key {
            tag: Key::DECLARATION,
            bytes: b"Registration".to_vec(),
        },
        domain: byte_key(Key::DOMAIN, b'd'),
        value: Value {
            quantity: Quantity::Ratio,
            boundary: at.clone(),
            vintage: at,
            number: Fraction("1".into()),
        },
    };
    let mut account = ample(Operation::Evaluate);
    let before = account.usage();
    account.import(&mass).unwrap();
    assert_eq!(account.usage().read - before.read, 112);
    assert_eq!(
        account.usage().storage - before.storage,
        size_of::<super::values::Mass>() as u64 + 16
    );
    assert_eq!(account.usage().work - before.work, 6);
    let before = account.usage();
    account.import(&vec![mass.clone(), mass]).unwrap();
    assert_eq!(account.usage().read - before.read, 240);
    assert_eq!(
        account.usage().storage - before.storage,
        (size_of::<Vec<super::values::Mass>>() + 2 * size_of::<super::values::Mass>() + 32) as u64
    );
    assert_eq!(account.usage().work - before.work, 13);
    let before = account.usage();
    account.keep(&byte_key(Key::ACTOR, b'a')).unwrap();
    assert_eq!(account.usage().read - before.read, 0);
    assert_eq!(account.usage().storage - before.storage, 1);
    assert_eq!(account.usage().work - before.work, 0);
}

/// Claim: A comparison pays each field on its longer side, even when lengths reverse.
/// Evidence: Started blocks at 0, 64, 65, 128 and 129 bytes and crossed key lengths.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-comparison-tariff´
/// ´test:unit:ground-comparison-tariff´
#[test]
fn ground_comparison_tariff() {
    compare_fields(Operation::Check);
}

/// Claim: The first import event tests read before storage and work; overflow changes nothing.
/// Evidence: Each limit is one below the same row debit, with no partial debit.
/// (´alg:pnfirst:account´) ´claim:pnfirst:ground-debit-priority´
/// ´test:unit:ground-debit-priority´
#[test]
fn ground_debit_priority() {
    let row = TinyRow {
        first: byte_key(Key::ACTOR, b'a'),
        second: byte_key(Key::PROFILE, b'b'),
        empty: vec![],
    };
    let mut read = Account::new(
        Operation::Check,
        Limits {
            read: 0,
            storage: 131_072,
            work: 1,
        },
    );
    read.open().unwrap();
    let fault = read.import(&row).unwrap_err();
    assert!(matches!(
        fault.kind,
        FaultKind::ResourceExhausted(Exhausted {
            category: Category::Read,
            ..
        })
    ));
    assert_eq!(
        read.usage(),
        Limits {
            read: 0,
            storage: 131_072,
            work: 1
        }
    );
    let mut overflow = Account::new(
        Operation::Check,
        Limits {
            read: u64::MAX,
            storage: u64::MAX,
            work: u64::MAX,
        },
    );
    overflow.debit(0, 0, u64::MAX).unwrap();
    let before = overflow.usage();
    assert_eq!(overflow.debit(1, 0, 1).unwrap_err().predicate.code(), "u64 overflow");
    assert_eq!(overflow.usage(), before);
    for (limits, category) in [
        (
            Limits {
                read: 49,
                storage: 131_072 + size_of::<TinyRow>() as u64 + 2,
                work: 4,
            },
            Category::Read,
        ),
        (
            Limits {
                read: 50,
                storage: 131_071 + size_of::<TinyRow>() as u64 + 2,
                work: 4,
            },
            Category::Storage,
        ),
        (
            Limits {
                read: 50,
                storage: 131_072 + size_of::<TinyRow>() as u64 + 2,
                work: 3,
            },
            Category::Work,
        ),
    ] {
        let mut account = Account::new(Operation::Check, limits);
        account.open().unwrap();
        let fault = account.debit(50, size_of::<TinyRow>() as u64 + 2, 3).unwrap_err();
        assert!(matches!(fault.kind, FaultKind::ResourceExhausted(Exhausted { category: found, .. }) if found == category));
        assert_eq!(
            account.usage(),
            Limits {
                read: 0,
                storage: 131_072,
                work: 1
            }
        );
    }
}

/// Claim: Exact text admits a 1200-digit component and refuses a 1300-digit component by size.
/// Evidence: Both independent arithmetic halves apply the pinned component ceiling.
/// (´req:pnfirst:reserve´) ´claim:pnfirst:ground-component-boundary´
/// ´test:unit:ground-component-boundary´
#[test]
fn ground_component_boundary() {
    for operation in [Operation::Evaluate, Operation::Check] {
        let mut account = Account::new(
            operation,
            Limits {
                read: 1_000_000,
                storage: 1_000_000,
                work: 1_000_000_000,
            },
        );
        account.open().unwrap();
        let admitted = Fraction("9".repeat(1_200));
        let refused = Fraction("9".repeat(1_300));
        match operation {
            Operation::Evaluate => {
                assert_eq!(producer::read(WALL, &admitted, &mut account).unwrap().text(), admitted.0);
                assert_eq!(
                    producer::read(WALL, &refused, &mut account).unwrap_err().predicate.code(),
                    "size"
                );
            }
            Operation::Check => {
                assert_eq!(verifier::read(WALL, &admitted, &mut account).unwrap().text(), admitted.0);
                assert_eq!(
                    verifier::read(WALL, &refused, &mut account).unwrap_err().predicate.code(),
                    "size"
                );
            }
        }
    }
}

/// Claim: Counts beyond u64 and a zero divisor refuse with the named cause.
/// Evidence: The exact neighbour above u64 and a parsed zero are supplied to both halves.
/// (´def:pnfirst:fields´) ´claim:pnfirst:ground-number-refusals´
/// ´test:unit:ground-number-refusals´
#[test]
fn ground_number_refusals() {
    let too_large = count("18446744073709551616");
    for operation in [Operation::Evaluate, Operation::Check] {
        let mut account = ample(operation);
        let fault = match operation {
            Operation::Evaluate => producer::natural(WALL, &too_large, &account).unwrap_err(),
            Operation::Check => verifier::natural(WALL, &too_large, &account).unwrap_err(),
        };
        assert_eq!(fault.kind, FaultKind::Unsupported);
        assert_eq!(fault.predicate.code(), "size");
        let fault = match operation {
            Operation::Evaluate => {
                let one = producer::read(WALL, &Fraction("1".into()), &mut account).unwrap();
                let zero = producer::read(WALL, &Fraction("0".into()), &mut account).unwrap();
                producer::quotient(WALL, &one, &zero, &mut account).unwrap_err()
            }
            Operation::Check => {
                let one = verifier::read(WALL, &Fraction("1".into()), &mut account).unwrap();
                let zero = verifier::read(WALL, &Fraction("0".into()), &mut account).unwrap();
                verifier::quotient(WALL, &one, &zero, &mut account).unwrap_err()
            }
        };
        assert_eq!(fault.kind, FaultKind::InvalidRequest);
        assert_eq!(fault.predicate.code(), "nonzero divisor");
        assert!(fault.child_work > 0);
    }
}

/// Claim: Building a nested Value pays its copied key bytes once.
/// Evidence: Two one-byte dates cost two storage bytes and no row work.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-nested-value´
/// ´test:unit:ground-nested-value´
#[test]
fn ground_nested_value() {
    let mut account = ample(Operation::Evaluate);
    let boundary = byte_key(Key::BOUNDARY, b'b');
    let before = account.usage();
    drop(
        account
            .value(&Quantity::Ratio, &boundary, &boundary, Fraction("1".into()))
            .unwrap(),
    );
    assert_eq!(account.usage().read - before.read, 0);
    assert_eq!(account.usage().storage - before.storage, 2);
    assert_eq!(account.usage().work - before.work, 0);
}

/// Claim: Building, copying and visiting pay their rows in the phase that causes them.
/// Evidence: One row, one copied list with a one-byte key and one visit after the opening.
/// (´tab:pnfirst:charges´) ´claim:pnfirst:ground-building-and-phases´
/// ´test:unit:ground-building-and-phases´
#[test]
fn ground_building_and_phases() {
    let mut account = ample(Operation::Evaluate);
    let opening = account.usage();
    account.phase(Phase::Production);
    account.row::<KeyPair>().unwrap();
    account.copy(&vec![byte_key(Key::ACTOR, b'a')]).unwrap();
    account.phase(Phase::Verification);
    account.visit().unwrap();
    let built = Limits {
        read: 0,
        storage: (size_of::<KeyPair>() + size_of::<Vec<Key>>() + size_of::<Key>() + 1) as u64,
        work: 3,
    };
    let visited = Limits {
        read: 0,
        storage: 0,
        work: 1,
    };
    assert_eq!(account.reply(()).receipt.phases, [opening, built, visited]);
}

/// Claim: A fault after several exact calls reports all child work already spent.
/// Evidence: Two reads complete before a sum is stopped one work short.
/// (´req:pnfirst:reserve´) ´claim:pnfirst:ground-cumulative-child-work´
/// ´test:unit:ground-cumulative-child-work´
#[test]
fn ground_cumulative_child_work() {
    let left = Fraction("3/37".into());
    let right = Fraction("1/2".into());
    let mut complete = ample(Operation::Evaluate);
    let a = producer::read(WALL, &left, &mut complete).unwrap();
    let b = producer::read(WALL, &right, &mut complete).unwrap();
    producer::sum(WALL, &a, &b, &mut complete).unwrap();
    let completed = complete.reply(()).receipt;
    assert_eq!(completed.child_work, completed.usage.work - 1);

    let limit = completed.usage.work - 1;
    let mut short = Account::new(
        Operation::Evaluate,
        Limits {
            read: 1_000_000,
            storage: 1_000_000,
            work: limit,
        },
    );
    short.open().unwrap();
    let a = producer::read(WALL, &left, &mut short).unwrap();
    let b = producer::read(WALL, &right, &mut short).unwrap();
    let fault = producer::sum(WALL, &a, &b, &mut short).unwrap_err();
    assert!(matches!(
        fault.kind,
        FaultKind::ResourceExhausted(Exhausted {
            category: Category::Work,
            ..
        })
    ));
    assert_eq!(fault.origin, Origin::Backend);
    assert_eq!(fault.child_work, fault.spent.work - 1);
    assert_eq!(fault.child_work, short.usage().work - 1);
}

/// Claim: The hand-written empty epoch can be supplied and copied without a hidden field.
/// Evidence: Its supplied rows retain both families and one zero-support attempt.
/// (´ex:pncase:empty´) ´claim:pnfirst:ground-empty-fixture´
/// ´test:unit:ground-empty-fixture´
#[test]
fn ground_empty_fixture() {
    let causes = super::fixtures::empty_causes();
    let record = super::fixtures::empty_record(&causes);
    assert_eq!(record.causes.0, causes);
    assert_eq!(causes.standing.families.len(), 2);
    assert_eq!(causes.standing.coordinates.len(), 2);
    assert_eq!(record.attempts.len(), 1);
    let mut account = ample(Operation::Check);
    account.import(&causes).unwrap();
    account.import(&record).unwrap();
    assert!(account.same(&record.causes.0, &causes).unwrap());
    let subject = super::values::Subject {
        interpretation: causes.frame.interpretation.clone(),
        standing_rules: causes.standing.identity.clone(),
        current: causes.frame.current.clone(),
    };
    account
        .subject(&subject.interpretation, &subject.standing_rules, &subject.current)
        .unwrap();
    assert_eq!(account.reply(()).receipt.subject, Some(subject));
}

/// Claim: The six kinds of nodes leave a gap after Evidence (´conv:pnacts:node´). Where another kind has to stand both
/// calls find them misplaced, and every tag without a meaning stays unknown (´tab:pnacts:changed´).
/// Evidence: Literal codes catch exchanged names. Both calls meet every other tag in place of a boundary, so that a
/// moved gap or end and a call that keeps its old end all fail.
/// ´claim:pnacts:node-tags-keep-gap´
/// ´test:unit:node-tags-keep-gap´
#[test]
fn node_tags_keep_gap() {
    use super::values::{Evaluation, FindingState};
    use super::{check, evaluate};
    let tags = [Key::CHAT, Key::TYPE, Key::COMMENT, Key::MESSAGE, Key::OFFER, Key::CONTENT];
    assert_eq!(tags, [10, 11, 12, 13, 14, 15]);
    for tag in 1..=u8::MAX {
        let (kind, state) = if tag < 16 && tag != 9 {
            (FaultKind::InvalidRequest, FindingState::Defective)
        } else {
            (FaultKind::Unsupported, FindingState::Unresolved)
        };
        let mut c = base();
        c.frame.successor.tag = tag;
        let Evaluation::Stopped { fault, .. } = evaluate::run(&c, AMPLE).result else {
            panic!("Evaluate accepted a successor with tag {tag}");
        };
        assert_eq!((fault.kind, fault.predicate.code()), (kind, "kind"), "tag {tag}");
        let found = check::run(&c, &record(&c), AMPLE).result.findings.pop().unwrap();
        assert_eq!(
            (found.state, found.reason.map(Reason::code)),
            (state, Some("kind")),
            "tag {tag}"
        );
    }
}

/// Claim: Exchange changes the sign, order or reciprocal as appropriate.
/// Evidence: Literal denominators and extra grammar neighbours exercise both readers (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-exact´
/// ´test:unit:cases-exact´
#[test]
fn cases_exact() {
    let mut runs = Runs::default();
    for (id, output) in [("N9", "equal"), ("N10", "22/35"), ("N11", "-7/15"), ("N12", "-1/5")] {
        halves!(runs, id, account, half, {
            let x = half::read(WALL, &fraction("-3/7"), &mut account).unwrap();
            let y = half::read(WALL, &fraction("1/5"), &mut account).unwrap();
            match id {
                "N9" => assert_eq!(half::order(WALL, &y, &y, &mut account).unwrap(), std::cmp::Ordering::Equal),
                "N10" => assert_eq!(half::difference(WALL, &y, &x, &mut account).unwrap().text(), output),
                "N11" => assert_eq!(half::quotient(WALL, &y, &x, &mut account).unwrap().text(), output),
                "N12" => assert_eq!(half::negate(WALL, &y, &mut account).unwrap().text(), output),
                _ => unreachable!(),
            }
        });
    }
    for (id, n) in [
        ("N21", "1/-2"),
        ("N22", "0/2"),
        ("N23", "1/02"),
        ("N23-empty", ""),
        ("N23-tail", "1/"),
        ("N23-many", "1/2/3"),
    ] {
        halves!(runs, id, account, half, {
            let fault = half::read(WALL, &fraction(n), &mut account).unwrap_err();
            assert_eq!(fault.predicate.code(), "spelling");
            assert_eq!(fault.kind, FaultKind::InvalidRequest);
            assert_eq!(fault.place, WALL);
        });
    }
    halves!(runs, "N24", account, half, {
        let n = format!("1{}", "0".repeat(2470));
        let fault = half::read(WALL, &fraction(&n), &mut account).unwrap_err();
        assert_eq!(fault.kind, FaultKind::Unsupported);
        assert_eq!(fault.predicate.code(), "size");
        assert_eq!(fault.child_work, 0);
    });
    runs.finish();
}

/// Claim: A refused loan never creates work.
/// Evidence: L20 and L21 reconcile child usage on both exact paths (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-loans´
/// ´test:unit:cases-loans´
#[test]
fn cases_loans() {
    let mut runs = Runs::default();
    for loan in [1, 0] {
        halves!(runs, format!("L20 {loan}"), account, half, {
            let x = half::read(WALL, &fraction("-3/7"), &mut account).unwrap();
            let y = half::read(WALL, &fraction("1/5"), &mut account).unwrap();
            let mut parent = Account::new(
                account.reply(()).receipt.operation,
                Limits {
                    work: 100 + loan,
                    ..AMPLE
                },
            );
            parent.debit(0, 0, 100).unwrap();
            let f = half::quotient(WALL, &x, &y, &mut parent).unwrap_err();
            assert!(matches!(f.kind,FaultKind::ResourceExhausted(Exhausted{limit,..}) if limit==100+loan));
            assert_eq!(f.child_work, parent.usage().work - 100);
            assert!(f.child_work <= loan);
            assert_eq!(parent.remaining_work(), loan - f.child_work);
            assert_eq!(f.spent, parent.usage());
            assert!(
                matches!(f.kind,FaultKind::ResourceExhausted(Exhausted{category:Category::Work,requested,..}) if requested>loan-f.child_work)
            );
            assert_eq!(f.predicate.code(), "limit");
        });
    }
    halves!(runs, "L21", account, half, {
        let x = half::read(WALL, &fraction("-3/7"), &mut account).unwrap();
        let y = half::read(WALL, &fraction("1/5"), &mut account).unwrap();
        let start = account.usage();
        for expected in ["-15/7", "-8/35", "-15/7"] {
            let v = if expected == "-8/35" {
                half::sum(WALL, &x, &y, &mut account)
            } else {
                half::quotient(WALL, &x, &y, &mut account)
            }
            .unwrap();
            assert_eq!(v.text(), expected);
        }
        let end = account.usage();
        assert_eq!(end.storage - start.storage, 15);
        assert!(end.work > start.work);
        assert_eq!(account.reply(()).receipt.child_work, end.work - 1);
    });
    runs.finish();
}

/// Claim: The comparison and row costs are compositional.
/// Evidence: L6 and L11 to L13 challenge partial rows, maps and a scalar field mismatch (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-tariff´
/// ´test:unit:cases-tariff´
#[test]
fn cases_tariff() {
    let mut runs = Runs::default();
    for op in [Operation::Evaluate, Operation::Check] {
        for (n, width, cost) in [
            (0, 1, 0),
            (1, 1, 1),
            (2, 1, 4),
            (3, 1, 6),
            (5, 1, 15),
            (1, 64, 1),
            (2, 64, 4),
            (0, 65, 0),
            (1, 65, 2),
            (2, 65, 8),
            (3, 65, 12),
            (5, 65, 30),
        ] {
            runs.row(&format!("L11 {op:?} {n} {width}"), || {
                let mut account = ample(op);
                let start = account.usage();
                account.order(n, width).unwrap();
                assert_eq!(
                    account.usage(),
                    Usage {
                        work: start.work + cost,
                        ..start
                    }
                );
            });
        }
        runs.row(&format!("L12 {op:?}"), || {
            let mut left = base().controller.rules;
            let mut right = left.clone();
            right.reverse();
            let mut account = ample(op);
            let start = account.usage().work;
            account.order(5, 12).unwrap();
            account.order(5, 12).unwrap();
            let order = |rule: &Rule| rule.name.clone();

            left.sort_by_key(order);
            right.sort_by_key(order);
            for (a, b) in left.iter().zip(&right) {
                assert!(account.same(a, b).unwrap());
            }
            assert_eq!(account.usage().work - start, 40);
        });
        for stale in [false, true] {
            runs.row(&format!("L13 {op:?} stale={stale}"), || {
                let mut left = base().standing.masses;
                let mut right = left.clone();
                right.reverse();
                if stale {
                    right[1].value.vintage = hand_key(0, "1");
                }
                let mut account = ample(op);
                let start = account.usage().work;
                account.order(2, 12).unwrap();
                account.order(2, 12).unwrap();
                let family = |mass: &Mass| mass.family.clone();
                left.sort_by_key(family);
                right.sort_by_key(family);
                assert!(account.same(&left[0], &right[0]).unwrap());
                assert_eq!(account.same(&left[1], &right[1]).unwrap(), !stale);
                assert_eq!(account.usage().work - start, 20);
            });
        }
    }
    runs.finish();
}

/// Claim: A rejected field preserves earlier charges.
/// Evidence: A partial import and a single atomic debit have different refusal points. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-events´
/// ´test:unit:cases-events´
#[test]
fn cases_events() {
    let mut runs = Runs::default();
    let size = size_of::<TinyRow>() as u64;
    let header = TinyRow {
        first: hand_key(1, "a"),
        second: hand_key(2, "b"),
        empty: vec![],
    };
    for op in [Operation::Evaluate, Operation::Check] {
        if op == Operation::Check {
            imports(&mut runs, &header, size);
        }
        projection_events(&mut runs, op, size, &header);
    }
    runs.finish();
}

fn imports(runs: &mut Runs, header: &TinyRow, size: u64) {
    let op = Operation::Check;
    runs.row("L7 Check", || {
        let mut a = ample(op);
        a.import(&record(&base()).attempts[0]).unwrap();
        let bytes = (size_of::<Attempt>() + size_of::<RangeSupport>()) as u64;
        assert_eq!(
            a.usage(),
            Usage {
                read: 167,
                storage: 131_072 + bytes + 7,
                work: 11
            }
        );
    });
    runs.row("L5 Check", || {
        let mut a = ample(op);
        a.import(header).unwrap();
        assert_eq!(
            a.usage(),
            Usage {
                read: 50,
                storage: 131_074 + size,
                work: 4
            }
        );
    });
    for (id, masses, read, storage, work) in [
        ("L8", false, 112, size_of::<Mass>() as u64 + 16, 6),
        (
            "L8-list",
            true,
            240,
            (size_of::<Vec<Mass>>() + 2 * size_of::<Mass>()) as u64 + 32,
            13,
        ),
    ] {
        runs.row(id, || {
            let mut a = ample(op);
            let first = base().standing.masses.remove(0);
            if masses {
                let mut second = first.clone();
                second.domain = hand_key(5, "Y");
                a.import(&vec![first, second]).unwrap();
            } else {
                a.import(&first).unwrap();
            }
            assert_eq!(
                a.usage(),
                Usage {
                    read,
                    storage: 131_072 + storage,
                    work: 1 + work
                }
            );
        });
    }
}
fn projection_events(runs: &mut Runs, op: Operation, size: u64, header: &TinyRow) {
    runs.row(&format!("L6 {op:?}"), || {
        let mut a = Account::new(op, Limits { read: 49, ..AMPLE });
        a.open().unwrap();
        let f = a.import(header).unwrap_err();
        assert_eq!(a.usage(), f.spent);
        assert_eq!(
            f.spent,
            Usage {
                read: 34,
                storage: 131_072 + size + 2,
                work: 3
            }
        );
        assert_eq!(
            f.kind,
            FaultKind::ResourceExhausted(Exhausted {
                category: Category::Read,
                limit: 49,
                requested: 16
            })
        );
        assert_eq!(f.predicate.code(), "limit");
    });
    runs.row(&format!("L9 {op:?}"), || {
        let mut a = ample(op);
        let before = a.usage();
        a.row::<Mass>().unwrap();
        a.visit().unwrap();
        a.visit().unwrap();
        assert_eq!(
            a.usage(),
            Usage {
                storage: before.storage + size_of::<Mass>() as u64,
                work: before.work + 3,
                ..before
            }
        );
    });
    runs.row(&format!("L15 {op:?}"), || {
        let mut a = Account::new(op, AMPLE);
        a.debit(0, 0, u64::MAX).unwrap();
        let before = a.usage();
        let f = a.visit().unwrap_err();
        assert_eq!(a.usage(), before);
        assert_eq!(f.kind, FaultKind::Unsupported);
    });
    if op == Operation::Evaluate {
        for (category, read, storage, work, request, ceiling) in [
            (Category::Read, 49, size + 1, 2, 50, 49),
            (Category::Storage, 50, size + 1, 2, size + 2, size + 1),
            (Category::Work, 50, size + 2, 2, 3, 2),
        ] {
            runs.row(&format!("L16 {op:?} {category:?}"), || {
                let mut a = Account::new(op, Limits { read, storage, work });
                let before = a.usage();
                let f = a.debit(50, size + 2, 3).unwrap_err();
                assert_eq!(
                    f.kind,
                    FaultKind::ResourceExhausted(Exhausted {
                        category,
                        limit: ceiling,
                        requested: request
                    })
                );
                assert_eq!(a.usage(), before);
                assert_eq!(f.spent, before);
                assert_eq!(f.predicate.code(), "limit");
            });
        }
    }
    runs.row(&format!("L16 equality {op:?}"), || {
        let mut a = Account::new(
            op,
            Limits {
                read: 50,
                storage: size + 2,
                work: 3,
            },
        );
        a.debit(50, size + 2, 3).unwrap();
        assert_eq!(
            a.usage(),
            Usage {
                read: 50,
                storage: size + 2,
                work: 3
            }
        );
    });
}

/// Claim: Reversing the paid operand does not drop the shorter key.
/// Evidence: The longer side switches between two adjacent keys (´tab:pnfirst:charges´).
/// ´claim:pnfirst:cases-compare´
/// ´test:unit:cases-compare´
#[test]
fn cases_compare() {
    compare_fields(Operation::Evaluate);
}

fn compare_fields(op: Operation) {
    let mut cumulative = ample(op);
    let mut runs = Runs::default();
    let payload = |len| Key {
        tag: 1,
        bytes: vec![b'a'; len],
    };
    for (id, l, r, cost) in [
        ("L10 empty", 0, 0, 1),
        ("L10 one", 1, 64, 1),
        ("L10 two", 64, 65, 2),
        ("L10 three", 128, 129, 3),
        ("L10-reversed", 65, 64, 2),
    ] {
        runs.row(id, || {
            let a = &mut cumulative;
            let before = a.usage();
            assert_eq!(a.equal(&payload(l).bytes, &payload(r).bytes).unwrap(), l == r);
            assert_eq!(
                a.usage(),
                Usage {
                    read: 0,
                    storage: 131_072,
                    work: before.work + cost
                }
            );
        });
    }
    runs.row("L10-two", || {
        let a = &mut cumulative;
        let before = a.usage();
        let left = KeyPair {
            first: payload(65),
            second: payload(1),
        };
        let right = KeyPair {
            first: payload(1),
            second: payload(65),
        };
        assert!(!a.same(&left, &right).unwrap());
        assert_eq!(
            a.usage(),
            Usage {
                read: 0,
                storage: 131_072,
                work: before.work + 4
            }
        );
    });
    runs.finish();
}

/// Claim: Prepaid exact text enters the containing row once.
/// Evidence: A retained five-byte sum pays only for the two dates when wrapping it. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-retention´
/// ´test:unit:cases-retention´
#[test]
fn cases_retention() {
    let mut runs = Runs::default();
    halves!(runs, "L14", account, half, {
        let x = half::read(WALL, &fraction("-3/7"), &mut account).unwrap();
        let y = half::read(WALL, &fraction("1/5"), &mut account).unwrap();
        let start = account.usage();
        let sum = half::sum(WALL, &x, &y, &mut account).unwrap();
        assert_eq!(sum.text(), "-8/35");
        assert_eq!(account.usage().storage, start.storage + 5);
        let current = hand_key(0, "0");
        let saved = account
            .value(&Quantity::Ratio, &current, &current, sum.into_fraction())
            .unwrap();
        assert_eq!(saved, ratio("-8/35", &current));
        assert_eq!(account.usage().storage, start.storage + 7);
    });
    runs.finish();
}

/// Claim: A zero divisor stops before the next loan.
/// Evidence: The same input and preexisting spend give zero additional usage on either half. (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-divisor´
/// ´test:unit:cases-divisor´
#[test]
fn cases_divisor() {
    let mut runs = Runs::default();
    halves!(runs, "N25", account, half, {
        let x = half::read(WALL, &fraction("-3/7"), &mut account).unwrap();
        let zero = half::read(WALL, &fraction("0"), &mut account).unwrap();
        let before = account.usage();
        let f = half::quotient(WALL, &x, &zero, &mut account).unwrap_err();
        assert_eq!(f.predicate.code(), "nonzero divisor");
        assert_eq!(f.spent, before);
        assert_eq!(account.usage(), before);
    });
    runs.finish();
}

/// Claim: Both projections accept the short pair and classify each wide refusal.
/// Evidence: The two decimal lengths, operands and outcomes are those of L23
/// (´tab:pnfirst:opening-scratch´). Live allocator peaks need the external run.
/// ´claim:pnfirst:ground-scratch´
/// ´test:unit:ground-scratch´
#[test]
fn ground_scratch() {
    let mut runs = Runs::default();
    for n in [616, 1233] {
        let nines = "9".repeat(n - 1);
        let eights = "8".repeat(n - 1);
        let left = format!("{nines}7/{eights}9");
        let right = format!("-{eights}3/{nines}1");
        for name in ["print", "sum", "difference", "product", "quotient", "negate", "compare"] {
            halves!(runs, format!("L23 {n} {name}"), account, half, {
                let x = half::read(WALL, &fraction(&left), &mut account).unwrap();
                let y = half::read(WALL, &fraction(&right), &mut account).unwrap();
                match name {
                    "print" => {
                        assert_eq!(x.text(), left);
                        assert_eq!(y.text(), right);
                    }
                    "negate" => assert_eq!(half::negate(WALL, &x, &mut account).unwrap().text(), format!("-{left}")),
                    "compare" => assert_eq!(half::order(WALL, &x, &y, &mut account).unwrap(), Ordering::Greater),
                    _ => {
                        let result = match name {
                            "sum" => half::sum(WALL, &x, &y, &mut account),
                            "difference" => half::difference(WALL, &x, &y, &mut account),
                            "product" => half::product(WALL, &x, &y, &mut account),
                            "quotient" => half::quotient(WALL, &x, &y, &mut account),
                            _ => unreachable!(),
                        };
                        if n == 616 {
                            let answer = result.unwrap();
                            assert!(answer.text().contains('/'), "reduced non-integral result");
                        } else {
                            let f = result.unwrap_err();
                            assert_eq!(f.kind, FaultKind::Unsupported);
                            assert_eq!(f.place, WALL);
                            assert_eq!(f.predicate.code(), "size");
                        }
                    }
                }
            });
        }
    }
    runs.finish();
}

/// Claim: Only successful recovery releases the empty author rows (´alg:pnfirst:finish´).
/// Evidence: Empty books have totals but no identities or standing. Supplying the
/// wrong unit in the copy must remove recovery, even when every list is empty.
/// A support that straddles one shows a finding that always names the attempted rung.
/// ´claim:pnfirst:empty-answers-preserve-empty-associations´
/// ´test:unit:empty-answers-preserve-empty-associations´
#[test]
fn empty_answers_preserve_empty_associations() {
    use super::{check, evaluate, values::Evaluation};
    let c = base();
    let Evaluation::Delivered { assessment: answer, .. } = evaluate::run(&c, AMPLE).result else {
        panic!("no assessment");
    };
    let super::values::AfterSolvency::Judged(admission) = &answer.admission else {
        panic!("empty assessment missing admission");
    };
    assert!(answer.ledger.acts.is_empty(), "unexpected charges");
    assert!(answer.ledger.authors.is_empty(), "unexpected accounts");
    assert!(answer.solvency.is_empty(), "unexpected solvency");
    assert!(answer.balances.is_empty(), "unexpected balances");
    assert!(admission.thresholds.is_empty(), "unexpected thresholds");
    assert!(admission.solution.sources.is_empty(), "unexpected sources");
    assert!(admission.solution.cells.is_empty(), "unexpected cells");
    assert!(admission.solution.hulls.is_empty(), "unexpected hulls");
    assert!(admission.solution.standing.is_empty(), "unexpected standing");
    assert!(admission.stamps.is_empty(), "unexpected stamps");
    assert!(admission.safety.is_empty(), "unexpected writers");
    assert!(answer.benchmarks.is_empty(), "unexpected requirements");
    let mut supplied = record(&c);
    let valid = check::run(&c, &supplied, AMPLE).result;
    let super::values::Conclusion::Valid {
        ledger: books, standing, ..
    } = &valid.conclusion
    else {
        panic!("expected valid delivery");
    };
    assert_eq!(**books, answer.ledger);
    assert_eq!(standing, &admission.solution.standing);
    let selected = |judgment: &super::values::Judgment, rung: &str| {
        let attempts = judgment
            .findings
            .iter()
            .find(|f| f.part == super::values::Part::Attempts)
            .unwrap();
        assert_eq!(
            attempts.detail.as_ref(),
            Some(&super::values::Detail::Selected(ratio(rung, &c.frame.current)))
        );
    };
    selected(&valid, "1");

    // The range [0,2] contains the true zero but leaves the fence open (´alg:pnfirst:attempt´).
    let mut wide = record(&c);
    let Support::Range(range) = &mut wide.attempts[0].support else {
        panic!("the fixture has a range");
    };
    range.upper = fraction("2");
    selected(&check::run(&c, &wide, AMPLE).result, "0");

    // A later refusal preserves the attempt and its selection (´alg:pnfirst:finish´).
    let mut blocked = base();
    blocked.present.policy.number.0 = "0".into();
    let stopped = check::run(&blocked, &record(&blocked), AMPLE).result;
    assert_eq!(stopped.reached, super::values::Part::Policy);
    assert_eq!(stopped.conclusion, super::values::Conclusion::Invalid);
    selected(&stopped, "1");

    supplied.causes.0.frame.unit.bytes.push(0);
    let invalid = check::run(&c, &supplied, AMPLE).result;
    assert_eq!(invalid.conclusion, super::values::Conclusion::Invalid);
}
