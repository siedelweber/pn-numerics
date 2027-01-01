//! Wide operations without an epoch (´tab:pnwidth:wide-cases´).
use super::super::account::{Account, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::questions::stop;
use super::super::arithmetic::{Permit, producer, verifier};
use super::super::leaves::place;
use super::*;
use crate::epoch::reason::Reason;
use Operation::{Check, Evaluate};
use base::power;
use fence::{ACCOUNT, bill, charged, opened, requested, short, too_large};

pub(super) const CURRENT: Place = place(Projection::Causes, "entering.current");
pub(super) const RESERVE: u64 = 1 << 20;

/// Left operand, call, right operand. Besides the four signs there are `?` for the order, `s` for the size of the left
/// one and `o` for the sum in an ordinary loan. Every answer is a text.
type Call<'a> = (&'a str, char, &'a str);
type Ask<'a> = &'a mut dyn FnMut(Place, Call<'_>, &mut (Account, Permit)) -> Result<String, Fault>;

struct Half<'a> {
    side: Operation,
    ask: Ask<'a>,
}

/// An operand is the last answer with this text, or a literal that the half reads on another account.
macro_rules! rows {
    ($runs:ident, $side:ident, $half:ident) => {
        let mut known: Vec<$half::Number> = vec![];
        let ask: Ask<'_> = &mut |at, (left, op, right), (a, permit)| {
            let [left, right] = [left, right].map(|text| {
                known.iter().rposition(|n| n.text() == text).unwrap_or_else(|| {
                    known.push($half::read(CURRENT, &fraction(text), &mut opened($side, ROOM, ROOM)).unwrap());
                    known.len() - 1
                })
            });
            let (left, right) = (&known[left], &known[right]);
            let answer = match op {
                '+' => $half::wide_sum(at, left, right, permit, a),
                '-' => $half::wide_difference(at, left, right, permit, a),
                '*' => $half::wide_product(at, left, right, permit, a),
                '/' => $half::wide_quotient(at, left, right, permit, a),
                'o' => $half::sum(at, left, right, a),
                's' => return $half::fits(left, a).map(|fits| if fits { "fits" } else { "exceeds" }.into()),
                _ => return $half::wide_order(at, left, right, permit, a).map(|order| format!("{order:?}")),
            }?;
            let text = answer.text().to_owned();
            known.push(answer);
            Ok(text)
        };
        let half = &mut Half { side: $side, ask };
        answers(&mut $runs, half);
        sizes(&mut $runs, half);
        stops(&mut $runs, half);
    };
}

impl Half<'_> {
    /// The calls in order on an account of their own, up to the first fault.
    fn run(&mut self, at: Place, calls: &[Call<'_>], bytes: u64, work: u64) -> (Result<Vec<String>, Fault>, Receipt) {
        let mut open = start(self.side, bytes, work);
        let answers = calls.iter().map(|&call| (self.ask)(at, call, &mut open)).collect();
        (answers, open.0.reply(()).receipt)
    }
}

fn reserve(side: Operation, a: &mut Account) -> Result<Permit, Fault> {
    match side {
        Evaluate => producer::reserve_wide(a),
        Check => verifier::reserve_wide(a),
    }
}

/// An account with a paid permit and this much left.
pub(super) fn start(side: Operation, bytes: u64, work: u64) -> (Account, Permit) {
    let mut a = opened(side, RESERVE + bytes, work);
    let permit = reserve(side, &mut a).unwrap();
    assert_eq!((a.usage().storage, a.usage().work), (OPENING.storage + RESERVE, OPENING.work));
    (a, permit)
}

/// Bytes and work since the opening, and the work of nrz in it.
fn spent(r: &Receipt) -> [u64; 3] {
    [charged(r).storage, charged(r).work, r.child_work]
}

/// Claim: Both halves give reduced answers at the wide limits and stop at the first refusal (´verif:pnwidth:wide´).
/// Evidence: Powers and their neighbours lie on both sides of each limit. Every answer, byte and stop is written out here,
/// and with one unit or one byte too little the last debit of the same calls is refused (´verif:pnwidth:wide-work´). A
/// lost sign, a free permit or a skipped payment changes a row.
/// ´claim:pnwidth:wide-rows´
/// ´test:unit:wide-rows´
#[test]
fn wide_rows() {
    let mut runs = Runs::default();
    rows!(runs, Evaluate, producer);
    rows!(runs, Check, verifier);
    runs.finish();
}

/// Row, call and answer.
type Asked<'a> = (&'a str, Call<'a>, &'a str);

fn answers(runs: &mut Runs, half: &mut Half<'_>) {
    let [high, limit, below, _] = &*BOUNDARY;
    let [minus_high, minus_limit, minus_below] = [high, limit, below].map(|n| format!("-{n}"));
    let [part, least] = [high, limit].map(|n| format!("1/{n}"));
    let (above, square, cube) = (shift(limit, 1), power(8192), power(12_288));
    let table: &[Asked<'_>] = &[
        ("FiveBytes", ("-2/3", '+', "3/5"), "-1/15"),
        ("Product", ("-2/3", '*', "3/5"), "-2/5"),
        ("Quotient", ("-2/3", '/', "3/5"), "-10/9"),
        ("Difference", ("-2/3", '-', "3/5"), "-19/15"),
        ("Order", ("-2/3", '?', "3/5"), "Less"),
        ("TwoBytes", ("1", '+', "1"), "2"),
        ("TwoBytes", ("2", '+', "1"), "3"),
        ("Signs", ("-2/3", '+', "3/5"), "-1/15"),
        ("Signs", ("3/5", '+', "-2/3"), "-1/15"),
        ("Signs", ("-2/3", '*', "3/5"), "-2/5"),
        ("Signs", ("3/5", '*', "-2/3"), "-2/5"),
        ("Signs", ("-2/3", '?', "3/5"), "Less"),
        ("Signs", ("3/5", '?', "-2/3"), "Greater"),
        ("Signs", ("-1/15", '?', "-1/15"), "Equal"),
        ("Double", (high, '+', high), limit),
        ("Double", (limit, 's', limit), "exceeds"),
        ("Double", (high, '*', "2"), limit),
        ("Double", (limit, 's', limit), "exceeds"),
        ("Double", (limit, '+', "-1"), below),
        ("Double", (below, 's', below), "fits"),
        ("Double", (limit, '+', "1"), &above),
        ("Double", (&above, 's', &above), "exceeds"),
        ("BelowOne", (&part, '*', "1/2"), &least),
        ("BelowOne", (&least, 's', &least), "exceeds"),
        ("BelowOne", (&least, '*', "2"), &part),
        ("BelowOne", (&part, 's', &part), "fits"),
        ("BelowOne", (&least, '?', &part), "Less"),
        ("Powers", (limit, '*', limit), &square),
        ("Powers", (&square, '*', limit), &cube),
        ("Powers", (&square, '?', &cube), "Less"),
        ("Negative", (&minus_high, '*', "2"), &minus_limit),
        ("Negative", (&minus_limit, 's', &minus_limit), "exceeds"),
        ("Negative", (&minus_limit, '+', "1"), &minus_below),
        ("Negative", (&minus_below, 's', &minus_below), "fits"),
    ];
    for row in table.chunk_by(|one, next| one.0 == next.0) {
        let calls: Vec<_> = row.iter().map(|asked| asked.1).collect();
        let want: Vec<_> = row.iter().map(|asked| asked.2).collect();
        let (mut bytes, mut sizes) = (0, 0);
        for &(_, (_, op, _), answer) in row {
            match op {
                '?' => {}
                's' => sizes += 60,
                _ => bytes += answer.len() as u64,
            }
        }
        runs.row(&format!("{:?} {}", half.side, row[0].0), || {
            let (answers, full) = half.run(CURRENT, &calls, ROOM, ROOM);
            assert_eq!(answers.unwrap(), want);
            let work = full.child_work + sizes;
            assert_eq!(spent(&full), [RESERVE + bytes, work, full.child_work]);
            let (answers, again) = half.run(CURRENT, &calls, bytes, work);
            assert_eq!(answers.unwrap(), want);
            assert_eq!(again.usage, full.usage);

            let op = calls[calls.len() - 1].1;
            let at = if op == 's' { ACCOUNT } else { CURRENT };
            let (answers, r) = half.run(CURRENT, &calls, ROOM, work - 1);
            assert_eq!(answers.unwrap_err(), short(&r, work - 1, work - charged(&r).work, at));
            if !"?s".contains(op) {
                let unpaid = want[want.len() - 1].len() as u64;
                let (answers, r) = half.run(CURRENT, &calls, bytes - 1, ROOM);
                assert_eq!(answers.unwrap_err(), bill(&r, RESERVE + bytes - 1, unpaid));
                assert_eq!(spent(&r), [RESERVE + bytes - unpaid, work, work]);
            }
        });
    }
    // The first answer has so many bytes, and the second call is refused for its size.
    let refused: [(&str, [Call<'_>; 2], u64); 2] = [
        ("Loan", [(high, '+', high), (high, 'o', high)], 1234),
        ("Powers refused", [(limit, '*', limit), (&square, '*', &square)], 2467),
    ];
    for (name, calls, bytes) in refused {
        runs.row(&format!("{:?} {name}", half.side), || {
            let (answers, r) = half.run(CURRENT, &calls, ROOM, ROOM);
            assert_eq!(answers.unwrap_err(), too_large(&r, CURRENT));
            assert_eq!(spent(&r), [RESERVE + bytes, r.child_work, r.child_work]);
        });
    }
}

/// A call that gives the number, its length, the three payments and the answer (´alg:pnwidth:fits´).
fn sizes(runs: &mut Runs, half: &mut Half<'_>) {
    let [high, limit, below, odd] = &*BOUNDARY;
    let ten = |zeros| format!("1{}", "0".repeat(zeros));
    let (minus, tens) = (format!("-{}", ten(640)), ten(639));
    let (both, part) = (format!("{below}/{}", shift(limit, -2)), format!("1/{odd}"));
    let table: [(&str, Call<'_>, usize, [u64; 3], &str); 4] = [
        ("SizeOfM", (high, '+', high), 1234, [20, 20, 20], "exceeds"),
        ("SignInText", (&minus, '*', &tens), 1281, [21, 20, 20], "exceeds"),
        ("BothLong", (&both, '+', "0"), 2469, [39, 20, 20], "fits"),
        ("ThreePayments", (odd, '+', &part), 3700, [58, 39, 20], "exceeds"),
    ];
    for (name, call, bytes, payments, want) in table {
        runs.row(&format!("{:?} {name}", half.side), || {
            let number = half.run(CURRENT, &[call], ROOM, ROOM).0.unwrap().remove(0);
            assert_eq!(number.len(), bytes);
            let mut look = |work| half.run(CURRENT, &[(&number, 's', &number)], 0, work);
            let mut paid = 0;
            for payment in payments {
                let left = paid + payment - 1;
                let (answer, r) = look(left);
                assert_eq!(answer.unwrap_err(), short(&r, left, payment, ACCOUNT));
                assert_eq!(spent(&r), [RESERVE, paid, 0]);
                paid += payment;
            }
            let (answer, r) = look(paid);
            assert_eq!(answer.unwrap(), [want]);
            assert_eq!(spent(&r), [RESERVE, paid, 0]);
        });
    }
}

fn stops(runs: &mut Runs, half: &mut Half<'_>) {
    let side = half.side;
    for (name, at, call, work) in [
        ("PermitThenLoan", CURRENT, ("1", '+', "1"), 0),
        ("GivenPlace", place(Projection::Causes, "present.policy"), ("1", '?', "2"), 0),
        ("OtherFault", CURRENT, ("1", '/', "0"), ROOM),
    ] {
        runs.row(&format!("{side:?} {name}"), || {
            let (answer, r) = half.run(at, &[call], 0, work);
            let fault = answer.unwrap_err();
            let want = if work == 0 {
                short(&r, 0, requested(&fault), at)
            } else {
                stop(&r, FaultKind::InvalidRequest, at, Reason::NONZERO_DIVISOR, Origin::Input)
            };
            assert_eq!(fault, want);
            assert_eq!(spent(&r), [RESERVE, 0, 0]);
        });
    }
    let all = u64::MAX - OPENING.storage;
    for (name, left, used) in [("PermitRefused", RESERVE - 1, 0), ("PermitOverflow", all, all)] {
        runs.row(&format!("{side:?} {name}"), || {
            let mut a = opened(side, left, 0);
            a.debit(0, used, 0).unwrap();
            let fault = reserve(side, &mut a).unwrap_err();
            let r = a.reply(()).receipt;
            let want = if used == 0 {
                bill(&r, left, RESERVE)
            } else {
                stop(&r, FaultKind::Unsupported, ACCOUNT, Reason::U64_OVERFLOW, Origin::Input)
            };
            assert_eq!(fault, want);
            assert_eq!(spent(&r), [used, 0, 0]);
        });
    }
}
