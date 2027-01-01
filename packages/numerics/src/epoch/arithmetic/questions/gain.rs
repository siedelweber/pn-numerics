//! The gain at one wall (´verif:pnwidth:gain´) and the size of both closed terms (´calc:pnwidth:gain-memory´),
//! (´calc:pnwidth:activation-memory´).
use super::super::{producer, verifier};
use super::*;
use crate::epoch::reason::Reason;
use crate::epoch::{fixtures::power, tests::Runs};

pub(in crate::epoch) const ROOM: u64 = 1 << 62;
pub(in crate::epoch) const OPENING: Usage = Usage {
    read: 0,
    storage: 131_072,
    work: 1,
};
const WALL: Place = place(Projection::Causes, "present.wall");

fn opened(half: Operation) -> Account {
    let room = Usage {
        read: ROOM,
        storage: ROOM,
        work: ROOM,
    };
    let mut account = Account::new(half, room.into());
    account.open().unwrap();
    account
}

/// Each half reads the wall on another account, so the receipt shows only what the gain spends.
pub(in crate::epoch) fn gain(half: Operation, s: &str, g: u32) -> (Result<Option<Pair>, Fault>, Receipt) {
    let s = Fraction(s.into());
    let (mut other, mut account) = (opened(half), opened(half));
    let answer = match half {
        Operation::Evaluate => producer::gain(&producer::read(WALL, &s, &mut other).unwrap(), g, &mut account),
        Operation::Check => verifier::gain(&verifier::read(WALL, &s, &mut other).unwrap(), g, &mut account),
    };
    (answer, account.reply(()).receipt)
}

/// The number in whole steps of 1/2ᵇ.
pub(in crate::epoch) fn steps(number: &Fraction, b: u32) -> u128 {
    let (p, q) = number.0.split_once('/').unwrap_or((&number.0, "1"));
    let [p, q] = [p, q].map(|digits| digits.parse::<u128>().unwrap());
    let one = 1_u128 << b;
    assert_eq!(one % q, 0, "{number:?} is not on the grid");
    p * (one / q)
}

/// The true value lies strictly inside the cell from k to k+1 in steps of 1/2^(g+2), and nrz answers in whole steps.
/// So a right range contains the whole cell, and the width goal allows it four steps (´req:pnwidth:width´).
pub(in crate::epoch) fn contains(ends: &Pair, g: u32, k: u128) {
    let [i, j] = [&ends.lower, &ends.upper].map(|end| steps(end, g + 2));
    assert!(i <= k && k < j && j - i <= 4, "{i} to {j} around {k}");
}

/// Claim: Each half gives the gain at the wall and precision that were asked, asks once, and stops at the place of the
/// first mistake (´alg:pnwidth:gain´), (´rule:pnwidth:gain´).
/// Evidence: The three cells come from exact series. A changed part of the formula or a gain at another wall or
/// precision leaves its cell. At s=1/2³⁰ no precision suffices, because one step of the grid for tanh(p) already moves
/// the term too far. A half that goes on through the finer precisions by itself then pays more for the coarse question
/// than for the fine one. At s=2²⁰⁴⁸ the square is the first number beyond 4,096 bits. The texts of d and p are paid by
/// then, 617 and 1,235 bytes. A half that owns the number one as a text has paid for that too, so its whole charge
/// stands in the private control of each half.
/// ´claim:pnwidth:gain-rows´
/// ´test:unit:gain-rows´
#[test]
fn gain_rows() {
    let big = power(2048);
    let mut runs = Runs::default();
    for half in [Operation::Evaluate, Operation::Check] {
        for (name, s, g, k) in [
            ("StructuralFloor", "3/37", 48, 1_757_540_606_193_434),
            ("PriceWall", "41/500", 48, 1_737_788_716_938_661),
            ("FineGain", "41/500", 64, 113_887_721_353_292_107_434),
        ] {
            runs.row(&format!("{half:?} {name}"), || {
                contains(&gain(half, s, g).0.unwrap().unwrap(), g, k);
            });
        }
        runs.row(&format!("{half:?} TinyWall"), || {
            let [coarse, fine] = [48, 64].map(|g| {
                let (answer, receipt) = gain(half, "1/1073741824", g);
                assert_eq!(answer, Ok(None));
                receipt.usage.work
            });
            assert!(coarse < fine, "{coarse} at 48 and {fine} at 64");
        });
        runs.row(&format!("{half:?} SquareCeiling"), || {
            let (answer, receipt) = gain(half, &big, 48);
            let expected = stop(&receipt, FaultKind::Unsupported, WALL, Reason::SIZE, Origin::Backend);
            assert_eq!(answer, Err(expected));
            assert!(receipt.usage.storage >= OPENING.storage + 617 + 1235);
            assert!(receipt.child_work > 0);
        });
        runs.row(&format!("{half:?} GuardBeforeSquare"), || {
            let (answer, receipt) = gain(half, &big, 16);
            let expression = place(Projection::Epoch, "Epoch.expression");
            let expected = stop(
                &receipt,
                FaultKind::BackendFailure,
                expression,
                Reason::IDENTITY,
                Origin::Backend,
            );
            assert_eq!(answer, Err(expected));
            assert_eq!(receipt.usage, OPENING);
        });
    }
    runs.finish();
}

/// Nodes, logarithms, sigmoids, hyperbolic tangents, square roots and powers, each counted wherever it occurs. A root or
/// a power also inserts its exponent as a node (´alg:pnfirst:admission´).
fn written_out(question: &Question) -> [usize; 6] {
    let mut counts: Vec<[usize; 6]> = Vec::new();
    for node in &question.nodes {
        let (family, links) = match node {
            Node::Literal(_) => (0, vec![]),
            Node::Logarithm(x) => (1, vec![x]),
            Node::Sigmoid(x) => (2, vec![x]),
            Node::Tanh(x) => (3, vec![x]),
            Node::SquareRoot(x) => (4, vec![x]),
            Node::PositivePower(p) => (5, vec![&p.base]),
            Node::Add(n) => (0, vec![&n.left, &n.right]),
            Node::Subtract(n) => (0, vec![&n.minuend, &n.subtrahend]),
            Node::Multiply(n) => (0, vec![&n.left, &n.right]),
            Node::Divide(n) => (0, vec![&n.dividend, &n.divisor]),
            _ => panic!("neither term has {node:?}"),
        };
        let mut count = [1 + usize::from(family > 3), 0, 0, 0, 0, 0];
        count[family] = 1;
        for link in links {
            for (sum, part) in count.iter_mut().zip(counts[*link as usize]) {
                *sum += part;
            }
        }
        counts.push(count);
    }
    counts.pop().unwrap()
}

/// Claim: Written out, the term of either half has 50 nodes, two logarithms, one sigmoid and six hyperbolic tangents.
/// Evidence: Counted by hand in (´alg:pnwidth:term´). The bound on the memory of nrz holds for these numbers alone,
/// because the certificate keeps its fractions for every occurrence, even of a shared node (´arg:pnwidth:gain-memory´).
/// ´claim:pnwidth:gain-term-size´
/// ´test:unit:gain-term-size´
#[test]
fn gain_term_size() {
    let one = Fraction("1".into());
    let mut account = opened(Operation::Evaluate);
    let n = producer::read(WALL, &one, &mut account).unwrap();
    let term = producer::gain_term(n.clone(), n, &mut account).unwrap();
    assert_eq!(written_out(&term), [50, 2, 1, 6, 0, 0]);
    let mut account = opened(Operation::Check);
    let n = verifier::read(WALL, &one, &mut account).unwrap();
    let term = verifier::gain_term(n.clone(), n.clone(), n, &mut account).unwrap();
    assert_eq!(written_out(&term), [50, 2, 1, 6, 0, 0]);
}

/// Claim: Written out, the activation of either half has 41 nodes, two logarithms, two sigmoids, four hyperbolic
/// tangents, two square roots and one further power.
/// Evidence: Counted by hand in (´alg:pnwidth:one-activation´). The bound on the memory of nrz holds for these numbers
/// alone (´calc:pnwidth:activation-memory´).
/// ´claim:pnwidth:activation-term-size´
/// ´test:unit:activation-term-size´
#[test]
fn activation_term_size() {
    let one = Fraction("1".into());
    let mut account = opened(Operation::Evaluate);
    let n = producer::read(WALL, &one, &mut account).unwrap();
    let term = producer::activation_term(n.clone(), n, &mut account).unwrap();
    assert_eq!(written_out(&term), [41, 2, 2, 4, 2, 1]);
    let mut account = opened(Operation::Check);
    let n = verifier::read(WALL, &one, &mut account).unwrap();
    let term = verifier::activation_term(n.clone(), n, &mut account).unwrap();
    assert_eq!(written_out(&term), [41, 2, 2, 4, 2, 1]);
}
