//! One exact hop from frozen rows, against answers fixed by hand (´verif:pnwidth:hop´).
use super::super::account::{Account, Phase};
use super::super::leaves::{at, place};
use super::*;
use Want::*;
use base::{power, value};

const A: &str = "A";
const B: &str = "B";
const C: &str = "C";
const ROOM: u64 = 1 << 62;
const ANCHOR: Place = place(Projection::Epoch, "Epoch.anchor");
const FUNDS: Place = place(Projection::Causes, "Entering.F");

fn now() -> Key {
    key(Key::BOUNDARY, "now")
}
fn unit() -> Key {
    key(Key::DECLARATION, "amount")
}
fn actor(name: &str) -> Key {
    key(Key::ACTOR, name)
}

fn cell(acts: &str, author: &str, recipient: &str, coordinates: &[(&str, &str)]) -> Cell {
    Cell {
        author: actor(author),
        acts: acts.split(' ').map(|id| key(Key::ACT, id)).collect(),
        recipient: actor(recipient),
        coordinates: coordinates
            .iter()
            .map(|(name, number)| Named {
                name: key(Key::DECLARATION, name),
                value: ratio(number, &now()),
            })
            .collect(),
    }
}
fn registration(act: &str, author: &str) -> Cell {
    cell(act, author, author, &[])
}
fn opinion(acts: &str, author: &str, recipient: &str, x: &str, y: &str) -> Cell {
    cell(acts, author, recipient, &[("polarity", x), ("reaction", y)])
}

struct Person {
    /// The position in the supplied list of F, which runs against the order of the Actors.
    funding: usize,
    balance: Value,
    count: Value,
    source: Source,
    hull: Hull,
}

struct Frozen {
    u: String,
    people: Vec<Person>,
    /// In the order of their first acts.
    cells: Vec<Cell>,
}

/// The amount M, the count N and the standing of one person.
type Arrival = (Fraction, Fraction, Standing);

fn opened(half: Operation, storage: u64) -> Account {
    let room = Usage {
        read: ROOM,
        storage,
        work: ROOM,
    };
    let mut account = Account::new(half, room);
    account.open().unwrap();
    account
}

fn evaluate_hop(a: &mut Account, input: &Frozen) -> Result<Vec<Arrival>, Fault> {
    use crate::epoch::arithmetic::producer;
    use evaluate::standing::{FrozenRow, anchor};
    let people: Vec<_> = input
        .people
        .iter()
        .map(|p| FrozenRow {
            funding: p.funding,
            balance: &p.balance,
            count: &p.count,
            source: &p.source,
            hull: &p.hull,
        })
        .collect();
    // Evaluate takes u as a number that it has read before, here on another account.
    let u = producer::read(ANCHOR, &fraction(&input.u), &mut opened(Operation::Evaluate, ROOM)).unwrap();
    let arrivals = anchor(a, &now(), &Quantity::Amount(unit()), &u, &people, &input.cells)?;
    Ok(arrivals.into_iter().map(|v| (v.amount, v.count, v.standing)).collect())
}

fn check_hop(a: &mut Account, input: &Frozen) -> Result<Vec<Arrival>, Fault> {
    use check::books::{self, Units, hop};
    let now = now();
    let cells: Vec<Vec<Cell>> = input
        .people
        .iter()
        .map(|p| input.cells.iter().filter(|c| c.author == p.source.actor).cloned().collect())
        .collect();
    let rows: Vec<_> = input
        .people
        .iter()
        .zip(&cells)
        .map(|(p, cells)| books::Frozen {
            balance: &p.balance,
            count: &p.count,
            source: &p.source,
            cells,
            hull: &p.hull,
            place: at(FUNDS, p.funding),
        })
        .collect();
    let units = Units {
        amount: Quantity::Amount(unit()),
        boundary: &now,
    };
    let u = value(Quantity::AmountPerAct(unit()), &input.u, &now, &now);
    // A refusal pays for its evidence after it was raised, and a call of Check brings the spend up to date where it ends.
    // The hop alone has no such end, so the same step stands here. The spend of a stop is therefore a test of Evaluate
    // only. For Check the cases of whole calls test it.
    let arrivals = hop(a, &units, &u, &rows).map_err(|stop| a.at_stop(*stop.fault))?;
    Ok(arrivals.into_iter().map(|v| (v.amount, v.count, v.standing)).collect())
}

enum Want {
    Arrivals(Vec<[&'static str; 4]>),
    Root(&'static str),
    TooLarge,
    FullTooLarge,
    Inside,
    /// One byte less is left than the same call has spent with ample storage.
    Short(u64),
}
struct Case {
    name: &'static str,
    u: &'static str,
    persons: Vec<[&'static str; 6]>,
    extra: Vec<Cell>,
    want: Want,
}

// A person has balance, count, frozen rate, emission and both ends of the hull. An answer has M, N, r and ur.
#[rustfmt::skip]
fn table() -> Vec<Case> {
    vec![
        Case { name: "BaseFlow", u: "2",
            persons: vec![["4","2","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Arrivals(vec![["4/3","4/3","1","2"],["7/6","5/3","7/10","7/5"]]) },
        Case { name: "HeldHalf", u: "1",
            persons: vec![["3/37","2","3/74","1/2","3/74","3/74"],
                          ["1","1","1","1","3/74","1"]],
            extra: vec![opinion("d e", A, B, "1", "1")],
            want: Arrivals(vec![["5/74","5/3","3/74","3/74"],["75/74","4/3","225/296","225/296"]]) },
        Case { name: "SignedHome", u: "2",
            persons: vec![["6","3","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", A, A, "-1", "1")],
            want: Arrivals(vec![["9/4","9/4","1","2"],["5/4","7/4","5/7","10/7"]]) },
        Case { name: "SilentSecond", u: "2",
            persons: vec![["6","3","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", A, A, "-1", "0")],
            want: Arrivals(vec![["2","2","1","2"],["3/2","2","3/4","3/2"]]) },
        Case { name: "SilentHalves", u: "2",
            persons: vec![["8","4","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", A, A, "1/2", "0"), opinion("f", A, A, "0", "1/2")],
            want: Arrivals(vec![["8/3","8/3","1","2"],["11/6","7/3","11/14","11/7"]]) },
        Case { name: "TwinHome", u: "2",
            persons: vec![["10","5","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", A, A, "1", "1"),
                        opinion("f", A, A, "1", "1"), registration("g", A)],
            want: Arrivals(vec![["25/6","25/6","1","2"],["4/3","11/6","8/11","16/11"]]) },
        Case { name: "Relay", u: "1",
            persons: vec![["4","2","2","1","2","2"],
                          ["2","2","1","1","1","2"],
                          ["1","1","1","1","1","1"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", B, C, "1", "1")],
            want: Arrivals(vec![["8/3","4/3","2","2"],["8/3","2","4/3","4/3"],["5/3","5/3","1","1"]]) },
        Case { name: "Crossing", u: "1",
            persons: vec![["6","3","2","1","2","2"],
                          ["0","2","0","0","0","2"],
                          ["2","2","1","1","1","2"]],
            extra: vec![opinion("d", A, B, "1", "1"), opinion("e", A, C, "1", "1"),
                        opinion("f", C, B, "1", "1"), opinion("g", B, A, "1", "1")],
            want: Arrivals(vec![["3","3/2","2","2"],["13/6","41/12","26/41","26/41"],["17/6","25/12","34/25","34/25"]]) },
        Case { name: "WideMass", u: "1",
            persons: vec![["2^4094","2","2^4093","1","2^4093","2^4093"],
                          ["1","1","1","1","1","2^4093"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Arrivals(vec![["2^4095/3","4/3","2^4093","2^4093"],["(2^4094+3)/3","5/3","(2^4094+3)/5","(2^4094+3)/5"]]) },
        Case { name: "EarlierSilent", u: "1",
            persons: vec![["4","2","2","1","2","2"],
                          ["0","2","0","0","0","2"],
                          ["1","1","1","1","1","1"]],
            extra: vec![opinion("d f", B, C, "1", "1/100"), opinion("e", A, B, "1", "1/2")],
            want: Root(B) },
        Case { name: "EarlierActive", u: "1/2",
            persons: vec![["2^4095","2","2^4095","1","2^4095","2^4095"],
                          ["0","2","0","0","0","2^4095"],
                          ["1","1","2","1","2","2"]],
            extra: vec![opinion("d", A, B, "1", "1/2"), opinion("e", B, C, "1", "1/100")],
            want: Root(A) },
        Case { name: "MassCeiling", u: "1",
            persons: vec![["2^4095","2","2^4094","1","2^4094","2^4094"],
                          ["1","1","1","1","1","2^4094"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: TooLarge },
        Case { name: "BalanceCeiling", u: "1/2",
            persons: vec![["2^4095","2","2^4095","1","2^4095","2^4095"],
                          ["1","1","2","1","2","2^4095"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: TooLarge },
        Case { name: "FullCeiling", u: "2^4095",
            persons: vec![["2^4095","2","1/2","1","1/2","1/2"],
                          ["2^4095","1","1","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: FullTooLarge },
        Case { name: "EmptyCount", u: "2",
            persons: vec![["4","0","1","1","1","1"],
                          ["1","1","1/2","1","1/2","1"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Inside },
        Case { name: "NegativeCount", u: "1",
            persons: vec![["-2","-2","1","1","1","1"],
                          ["1","1","1","1","1","1"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Inside },
        Case { name: "FalseHull", u: "2",
            persons: vec![["4","2","1","1","1","1"],
                          ["1","1","1/2","1","1","1"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Inside },
        Case { name: "HighHull", u: "2",
            persons: vec![["4","2","1","1","1","1"],
                          ["1","1","1/2","1","1/2","3/5"]],
            extra: vec![opinion("d", A, B, "1", "1")],
            want: Inside },
    ]
}

// The long numbers of the table. All their exponents have four digits, and 2^4094 ends in four.
fn number(text: &str) -> String {
    let Some((_, tail)) = text.split_once("2^") else {
        return text.into();
    };
    let (exponent, tail) = tail.split_at(4);
    let mut digits = power(exponent.parse().unwrap());
    let Some(divisor) = tail.strip_prefix("+3)") else {
        return digits + tail;
    };
    assert_eq!(digits.pop(), Some('4'));
    digits + "7" + divisor
}

/// The row with `middle` as the name of B.
fn freeze(row: &Case, middle: &str) -> Frozen {
    let now = &now();
    let mut people = Vec::new();
    let mut cells = Vec::new();
    for (i, (numbers, (act, name))) in row.persons.iter().zip([("a", A), ("b", middle), ("c", C)]).enumerate() {
        let [balance, count, rate, emission, least, greatest] = numbers.map(number);
        people.push(Person {
            funding: row.persons.len() - 1 - i,
            balance: value(Quantity::Amount(unit()), &balance, now, now),
            count: value(Quantity::Count, &count, now, now),
            source: Source {
                actor: actor(name),
                rate: ratio(&rate, now),
                emission: ratio(&emission, now),
            },
            hull: Hull {
                actor: actor(name),
                least: ratio(&least, now),
                greatest: ratio(&greatest, now),
            },
        });
        cells.push(registration(act, name));
    }
    for cell in &row.extra {
        let mut cell = cell.clone();
        for name in [&mut cell.author, &mut cell.recipient] {
            if *name == actor(B) {
                *name = actor(middle);
            }
        }
        cells.push(cell);
    }
    Frozen {
        u: number(row.u),
        people,
        cells,
    }
}

/// Gives back the storage spent since the call began.
fn run(half: Operation, input: &Frozen, want: &Want) -> u64 {
    let storage = if let Short(total) = want { 131_072 + total - 1 } else { ROOM };
    let mut account = opened(half, storage);
    let phase = match half {
        Operation::Evaluate => Phase::Production,
        Operation::Check => Phase::Verification,
    };
    account.phase(phase);
    let answer = match half {
        Operation::Evaluate => evaluate_hop(&mut account, input),
        Operation::Check => check_hop(&mut account, input),
    };
    let receipt = account.reply(()).receipt;
    let bytes = receipt.usage.storage - 131_072;
    let (kind, place, predicate, cause, shown) = match want {
        Arrivals(rows) => {
            let now = &now();
            let mut expected = Vec::new();
            for (numbers, person) in rows.iter().zip(&input.people) {
                let [amount, count, reduced, full] = numbers.map(number);
                let standing = Standing {
                    actor: person.source.actor.clone(),
                    reduced: exact(ratio(&reduced, now)),
                    full: exact(value(Quantity::Amount(unit()), &full, now, now)),
                };
                expected.push((Fraction(amount), Fraction(count), standing));
            }
            assert_eq!(answer.unwrap(), expected);
            return bytes;
        }
        Root(author) => {
            let shown = Shown::One(Operand::Key(actor(author)));
            (FaultKind::Unsupported, ANCHOR, "root", Cause::Input, Some(shown))
        }
        TooLarge => (FaultKind::Unsupported, ANCHOR, "size", Cause::Nrz, None),
        FullTooLarge => {
            let shown = Shown::Calculation {
                operation: "multiply",
                column: Some("full"),
                term: None,
            };
            (FaultKind::Unsupported, at(FUNDS, 0), "size", Cause::Nrz, Some(shown))
        }
        Inside => (FaultKind::BackendFailure, ANCHOR, "identity", Cause::Nrz, None),
        Short(total) => {
            let bill = Exhausted {
                category: Category::Storage,
                limit: storage,
                requested: total - bytes,
            };
            let payment = place(Projection::Epoch, "account");
            (FaultKind::ResourceExhausted(bill), payment, "limit", Cause::Limit, None)
        }
    };
    let expected = Fault {
        witness: shown.map(|shown| Box::new(Witness { within: None, shown })),
        kind,
        operation: half,
        place,
        predicate,
        phase,
        cause,
        spent: receipt.usage,
        child_work: receipt.child_work,
    };
    assert_eq!(answer.unwrap_err(), expected);
    bytes
}

/// Claim: Each route moves both masses once and stops as in (´tab:pnwidth:anchor-stops´).
/// Evidence: Rows and answers are fixed by hand (´tab:pnwidth:hop´). M and N are compared beside the standing, because a
/// lost share can leave every ratio unchanged, and a stop is compared whole. A key one byte longer has to cost more.
/// With one byte less than that run spent, the same payments have to end in a refusal that names nobody.
/// ´claim:pnwidth:anchor-rows´
/// ´test:unit:anchor-rows´
#[test]
fn anchor_rows() {
    let mut runs = Runs::default();
    for half in [Operation::Evaluate, Operation::Check] {
        for row in table() {
            runs.row(&format!("{half:?} {}", row.name), || {
                let bytes = run(half, &freeze(&row, B), &row.want);
                if row.name == "EarlierSilent" {
                    // LongWitness
                    let long = freeze(&row, "BB");
                    let total = run(half, &long, &Root("BB"));
                    assert!(total > bytes, "{total} after {bytes}");
                    run(half, &long, &Short(total));
                }
            });
        }
    }
    runs.finish();
}
