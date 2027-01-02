//! The two private calculations of the trial, each half alone against one table: the activation of a standing
//! (´verif:pnwidth:activation´) and the ranges recovered from a checked image (´verif:pnwidth:radii´).
use super::super::account::Account;
use super::super::arithmetic::questions::gain::{OPENING, ROOM, contains};
use super::super::arithmetic::questions::stop;
use super::super::arithmetic::{producer, verifier};
use super::super::leaves::place;
use super::*;
use crate::epoch::reason::Reason;
use Operation::{Check, Evaluate};
use base::power;
use fence::{ACCOUNT, EXPRESSION, bill, charged, opened, phase, requested, short, too_large};

const TRIAL: Place = place(Projection::Epoch, "Epoch.trial");

type Answer<T> = Reply<Result<T, Fault>>;

/// The phase is the caller's and has to stay as it is.
pub(super) fn closed<T>(half: Operation, a: Account, result: T) -> Reply<T> {
    let reply = a.reply(result);
    assert_eq!(reply.receipt.phase, phase(half));
    reply
}

/// The standing is read on another account, so the receipt shows only what the activation spends.
pub(super) fn activation(half: Operation, s: &str, g: u32, storage: u64, work: u64) -> Answer<Option<Pair>> {
    let (s, mut other, mut a) = (fraction(s), opened(half, ROOM, ROOM), opened(half, storage, work));
    let result = match half {
        Evaluate => producer::activation(&producer::read(TRIAL, &s, &mut other).unwrap(), g, &mut a),
        Check => verifier::activation(&verifier::read(TRIAL, &s, &mut other).unwrap(), g, &mut a),
    };
    closed(half, a, result)
}

/// The work of one exact call whose operands are read on another account.
fn alone(half: Operation, left: &str, sign: char, right: &str) -> u64 {
    let mut a = opened(half, ROOM, ROOM);
    macro_rules! ask {
        ($half:ident) => {{
            let read = |text| $half::read(TRIAL, &fraction(text), &mut opened(half, ROOM, ROOM)).unwrap();
            let call = match sign {
                '+' => $half::sum,
                '-' => $half::difference,
                _ => $half::quotient,
            };
            call(TRIAL, &read(left), &read(right), &mut a).unwrap();
        }};
    }
    match half {
        Evaluate => ask!(producer),
        Check => ask!(verifier),
    }
    charged(&a.reply(()).receipt).work
}

/// Claim: Each half encloses the activation at the precision that was asked, gives no pair where nrz cannot separate the
/// base from zero, and stops at the first refusal (´alg:pnwidth:one-activation´), (´conv:pnwidth:activation´).
/// Evidence: Both cells are calculated by hand (´calc:pnwidth:activation-cells´), and a changed part of the formula or
/// another standing or precision leaves its cell. Every stop is compared whole. Work and storage end where the half has
/// spent them itself, in the sum alone or in One. Nothing is paid after the question of Tiny. So one byte less than it
/// spends is refused before that question, with less than half of the work done.
/// ´claim:pnwidth:activation-rows´
/// ´test:unit:activation-rows´
#[test]
fn activation_rows() {
    let (large, tiny) = (&BOUNDARY[2], format!("1/{}", power(1000)));
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let one = activation(half, "1", 64, ROOM, ROOM);
        let whole = charged(&one.receipt);
        let texts = match &one.result {
            Ok(Some(ends)) => (ends.lower.0.len() + ends.upper.0.len()) as u64,
            _ => 0,
        };
        runs.row(&format!("{half:?} One"), || {
            contains(&one.result.unwrap().unwrap(), 64, 66_237_459_958_547_582_424);
        });
        runs.row(&format!("{half:?} Third"), || {
            let Reply { result, .. } = activation(half, "1/3", 48, ROOM, ROOM);
            contains(&result.unwrap().unwrap(), 48, 903_950_416_260_858);
        });
        runs.row(&format!("{half:?} Tiny"), || {
            let Reply { result, receipt } = activation(half, &tiny, 48, ROOM, ROOM);
            assert_eq!(result, Ok(None));
            let paid = charged(&receipt);
            let Reply { result, receipt } = activation(half, &tiny, 48, paid.storage - 1, ROOM);
            let before = charged(&receipt);
            assert_eq!(result, Err(bill(&receipt, paid.storage - 1, paid.storage - before.storage)));
            assert!(2 * before.work < paid.work, "{} of {}", before.work, paid.work);
        });
        runs.row(&format!("{half:?} Huge"), || {
            let Reply { result, receipt } = activation(half, large, 64, ROOM, ROOM);
            assert_eq!(result, Err(too_large(&receipt, TRIAL)));
            assert_eq!(charged(&receipt).storage, 1);
        });
        for g in [16, 80] {
            runs.row(&format!("{half:?} Guard at {g}"), || {
                let Reply { result, receipt } = activation(half, large, g, ROOM, 0);
                let wrong = stop(
                    &receipt,
                    FaultKind::BackendFailure,
                    EXPRESSION,
                    Reason::IDENTITY,
                    Origin::Backend,
                );
                assert_eq!(result, Err(wrong));
                assert_eq!(receipt.usage, OPENING);
            });
        }
        let sum = alone(half, "1", '+', "1");
        // Name, g, work left, place of the refused loan and bytes paid before it.
        let loans = [
            ("Dry", 48, 0, TRIAL, 1),
            ("Dry", 64, 0, TRIAL, 1),
            ("Dry", 96, 0, TRIAL, 1),
            ("Dry", 160, 0, TRIAL, 1),
            ("DryQuotient", 64, sum, TRIAL, 2),
            ("InLoan", 64, whole.work / 100, EXPRESSION, whole.storage - texts),
        ];
        for (name, g, left, at, bytes) in loans {
            runs.row(&format!("{half:?} {name} at {g}"), || {
                let Reply { result, receipt } = activation(half, "1", g, ROOM, left);
                let fault = result.unwrap_err();
                assert_eq!(fault, short(&receipt, left, requested(&fault), at));
                let paid = charged(&receipt);
                assert_eq!(paid.storage, bytes);
                assert!(at == EXPRESSION || paid.work == left, "{} of {left}", paid.work);
            });
        }
        runs.row(&format!("{half:?} BothTexts"), || {
            let Reply { result, receipt } = activation(half, "1", 64, whole.storage - 1, ROOM);
            assert_eq!(result, Err(bill(&receipt, whole.storage - 1, texts)));
            assert_eq!(charged(&receipt).storage, whole.storage - texts);
        });
    }
    runs.finish();
}

/// Hull, point and image of one person. One number stands for an interval of one point.
type Person<'a> = [&'a str; 3];
/// c, r and R, then the reduced intervals.
type Ranges = ([Fraction; 3], Vec<Pair>);
/// Name, q and people, then the answer.
type Case<'a> = (&'a str, &'a str, &'a [Person<'a>], [&'a str; 3], &'a [&'a str]);

/// `3@20` is 3/2²⁰ in lowest terms, and every other text stands as it is.
pub(super) fn number(text: &str) -> Fraction {
    text.split_once('@')
        .map_or_else(|| fraction(text), |(n, b)| fraction(&base::halved(n, b.parse().unwrap())))
}

pub(super) fn interval(text: &str) -> Pair {
    let (lower, upper) = text.split_once(' ').unwrap_or((text, text));
    Pair {
        lower: number(lower),
        upper: number(upper),
    }
}

fn ranges(radii: [&str; 3], reduced: &[&str]) -> Ranges {
    (radii.map(fraction), reduced.iter().map(|text| interval(text)).collect())
}

fn recover(half: Operation, q: &str, people: &[Person<'_>], storage: u64, work: u64) -> Answer<Ranges> {
    let people: Vec<_> = people
        .iter()
        .map(|[hull, point, image]| (interval(hull), fraction(point), interval(image)))
        .collect();
    let rows: Vec<_> = people.iter().map(|(hull, point, image)| (hull, point, image)).collect();
    let mut a = opened(half, storage, work);
    let result = match half {
        Evaluate => evaluate::recover(&mut a, &fraction(q), &super::earlier_margin(), &rows),
        Check => check::probe::recover(&mut a, &fraction(q), &super::declared_margin(), &rows),
    };
    closed(half, a, result)
}

/// Claim: Each half takes one radius from all people before any image meets its hull, keeps ends that meet and gives
/// nothing beside a stop (´alg:pnwidth:radii´), (´alg:pnwidth:intersect´), (´conv:pnwidth:radii´).
/// Evidence: All ranges are exact fractions by hand. In Three c, r, R and cR differ. The greatest distance stands at
/// either end, at the first, a middle or the last person, and at an image outside its hull on either side. Two people
/// keep a common point only by equality. Work and storage end where the half has spent them itself
/// (´verif:pnwidth:radius-limits´).
/// ´claim:pnwidth:radius-rows´
/// ´test:unit:radius-rows´
#[test]
fn radius_rows() {
    let (q, large) = ("5/12", &BOUNDARY[2]);
    let hull = format!("0 {large}");
    let (fixed, point) = (["1", "1", "1"], ["0 9", "3", "3"]);
    let (left, middle, right) = (["0 9", "3", "2 5/2"], ["0 9", "5", "5"], ["0 9", "7", "7 9"]);
    let three = [left, middle, right];
    let negative = [["-4 0", "-2", "-3 -5/2"]];
    #[rustfmt::skip]
    let cases: [Case<'_>; 12] = [
        ("Door", "13/24", &[fixed, ["9/10 1", "9/10", "9/10 1"]], ["13/30", "1/10", "3/17"], &["1", "9/10 1"]),
        ("Sharp", "13/24", &[fixed, ["9/10 1", "25573/27260", "136/145 441/470"]], ["13/30", "1/5452", "15/46342"],
            &["1", "434591/463420 9253/9860"]),
        ("Three", q, &three, ["1/3", "2", "3"], &["1 7/2", "4 6", "6 9"]),
        ("First", q, &[["0 9", "3", "0 5/2"], middle, right], ["1/3", "3", "9/2"], &["0 4", "7/2 13/2", "11/2 9"]),
        ("Narrow", q, &[["2 4", "3", "0 5/2"], middle, right], ["1/3", "3", "9/2"], &["2 4", "7/2 13/2", "11/2 9"]),
        ("Points", q, &[point, middle, ["0 9", "7", "7"]], ["1/3", "0", "0"], &["3", "5", "7"]),
        ("Middle", q, &[point, ["5", "5", "3 6"], point], ["1/3", "2", "3"], &["2 4", "5", "2 4"]),
        ("Touch", q, &[["0 2", "2", "3 4"], ["3 6", "3", "1 2"]], ["1/3", "2", "3"], &["2", "3"]),
        ("BeyondBoth", "1", &[["2 4", "3", "0 7"]], ["4/5", "4", "20"], &["2 4"]),
        ("Negative", q, &negative, ["1/3", "1", "3/2"], &["-7/2 -2"]),
        ("Crossing", q, &[["-4 9", "-1", "-2 3/2"]], ["1/3", "5/2", "15/4"], &["-13/4 11/4"]),
        ("ZeroFence", "0", &[left], ["0", "1", "1"], &["2 5/2"]),
    ];
    let apart: [(&str, &str, &[Person<'_>]); 2] = [
        ("Empty", "0", &[["0 9", "3", "11"]]),
        ("EmptyBetween", q, &[fixed, ["4 9", "5", "0"], point]),
    ];
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for (name, q, people, radii, reduced) in cases {
            runs.row(&format!("{half:?} {name}"), || {
                let Reply { result, .. } = recover(half, q, people, ROOM, ROOM);
                assert_eq!(result, Ok(ranges(radii, reduced)));
            });
        }
        for (name, q, people) in apart {
            runs.row(&format!("{half:?} {name}"), || {
                let Reply { result, receipt } = recover(half, q, people, ROOM, ROOM);
                let empty = stop(&receipt, FaultKind::BackendFailure, TRIAL, Reason::IDENTITY, Origin::Backend);
                assert_eq!(result, Err(empty));
            });
        }
        runs.row(&format!("{half:?} Oversize"), || {
            let Reply { result, receipt } = recover(half, q, &[[&hull, "0", large]], ROOM, ROOM);
            assert_eq!(result, Err(too_large(&receipt, TRIAL)));
        });
        let work = charged(&recover(half, q, &three, ROOM, ROOM).receipt).work;
        let storage = charged(&recover(half, q, &negative, ROOM, ROOM).receipt).storage;
        let divided = alone(half, q, '/', "5/4");
        let both = divided + alone(half, "1", '-', "1/3");
        runs.row(&format!("{half:?} ExactWork"), || {
            let Reply { result, receipt } = recover(half, q, &three, ROOM, work);
            assert_eq!(result, Ok(ranges(["1/3", "2", "3"], &["1 7/2", "4 6", "6 9"])));
            assert_eq!(charged(&receipt).work, work);
        });
        runs.row(&format!("{half:?} LastTest"), || {
            let Reply { result, receipt } = recover(half, q, &three, ROOM, work - 1);
            let missing = work - charged(&receipt).work;
            assert_eq!(result, Err(short(&receipt, work - 1, missing, TRIAL)));
        });
        runs.row(&format!("{half:?} FirstVisit"), || {
            let Reply { result, receipt } = recover(half, q, &three, ROOM, both);
            assert_eq!(result, Err(short(&receipt, both, 1, ACCOUNT)));
            assert_eq!(charged(&receipt).work, both);
        });
        runs.row(&format!("{half:?} TextUnpaid"), || {
            let Reply { result, receipt } = recover(half, q, &negative, storage - 1, ROOM);
            let missing = storage - charged(&receipt).storage;
            assert_eq!(result, Err(bill(&receipt, storage - 1, missing)));
        });
        runs.row(&format!("{half:?} NoStorage"), || {
            let Reply { result, receipt } = recover(half, q, &three, 0, ROOM);
            let fault = result.unwrap_err();
            assert_eq!(fault, bill(&receipt, 0, requested(&fault)));
            let paid = charged(&receipt).work;
            assert!(paid <= divided, "{paid} above {divided}");
        });
    }
    runs.finish();
}
