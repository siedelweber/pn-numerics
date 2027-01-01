//! Both ends of the stamp sum before either entry (´verif:pnwidth:side´).
use super::super::account::Receipt;
use super::super::arithmetic::questions::gain::ROOM;
use super::super::arithmetic::questions::stop;
use super::*;
use crate::epoch::reason::Reason;
use Operation::{Check, Evaluate};
use assessment::{count, point};
use base::{doubled, halved, multiple, power};
use fence::{ACCOUNT, bill, charged, dated, short};
use wide::{CURRENT, RESERVE, start};

/// Count and stamp of the writers A, B, C and so on.
type Stamps<'a> = &'a [(&'a str, Support)];
/// Name, stamps, k, lower and upper end.
type Row<'a> = (&'a str, Stamps<'a>, &'a str, [&'a str; 2]);

/// The integer part of √(2⁴⁰⁹⁵), with 617 digits and remainder 56 by 97. Next to it the two least of four stamps still
/// sum to 4,096 bits and the two greatest to 4,097 (´calc:pnwidth:rounded´).
pub(super) const S: &str = concat!(
    "22851574140670840300926120983824826842582533364022312952497553478186783482813495097891921889985881917088",
    "49339036881780903271411066829711331345541554459170717027559879378042865351768560845902395964253118564968",
    "44894086637815762362447779429974269386588336013755613656682729461862655454804944023896673433813286794700",
    "11104360695306609547851609045667295386714448351055517648290191403934343913441951959677922254139936494128",
    "07624136503679486993602467870848292174919802464864081851678707061709955516097565583174541362684857513986",
    "8537459778026613992403125131588774376510125278376084062729261849299063911595344452094067643507681",
);

fn ask(side: Operation, stamps: Stamps<'_>, k: &str, bytes: u64, work: u64) -> (Result<[String; 2], Fault>, Receipt) {
    let actors = ["A", "B", "C", "D", "E", "F"].map(inputs::actor);
    let counts: Vec<_> = stamps.iter().map(|(n, _)| count(n)).collect();
    let rows: Vec<_> = (0..stamps.len()).map(|i| (&actors[i], &stamps[i].1, &counts[i])).collect();
    let (mut a, permit) = start(side, bytes, work);
    let k = count(k);
    let result = match side {
        Evaluate => evaluate::door::sum_ends(&mut a, &permit, &rows, &k).map(|(l, u)| [l, u].map(|n| n.text().to_owned())),
        Check => check::probe::sum_ends(&mut a, &permit, &rows, &k).map(|(l, u)| [l, u].map(|n| n.text().to_owned())),
    };
    (result, a.reply(()).receipt)
}

fn range(lo: &str, hi: &str) -> Support {
    Support::Range(Box::new(dated(Pair {
        lower: fraction(lo),
        upper: fraction(hi),
    })))
}

/// The sum of two whole numbers. Neither the second one nor the sum has more digits than the first.
pub(super) fn plus(a: &str, b: &str) -> String {
    let mut carry = 0;
    let padded = b.bytes().rev().chain(std::iter::repeat(b'0'));
    let digits = a.bytes().rev().zip(padded).map(|(x, y)| {
        let sum = x - b'0' + (y - b'0') + carry;
        carry = sum / 10;
        char::from(b'0' + sum % 10)
    });
    digits.collect::<Vec<_>>().iter().rev().collect()
}

/// L, U, 2L and 2U of (´calc:pnwidth:two´), where L=(3c(y+1)+1)/(37c(y+1)) and U=(3cy+1)/(37cy). Since y³=M/2, c is
/// (y−2)/10.
pub(super) fn registrations() -> [String; 4] {
    let times = |k: u8| {
        let mut part = shift(&multiple(k, 1365), -2 * i32::from(k));
        assert_eq!(part.pop(), Some('0'));
        let half = doubled(&part, 1364);
        let whole = doubled(&half, 1);
        [plus(&whole, &part), whole, half]
    };
    let top = times(3).map(|n| shift(&n, 1));
    let bottom = times(37);
    [
        format!("{}/{}", top[0], bottom[0]),
        format!("{}/{}", top[1], bottom[1]),
        format!("{}/{}", doubled(&top[0], 1), bottom[0]),
        format!("{}/{}", top[1], bottom[2]),
    ]
}

/// Claim: Each side leaves its exact sum only for an excess and limits its own sum on the grid (´alg:pnwidth:side´).
/// Evidence: Another order of the additions avoids the excess for unequal counts and meets one for equal counts. A restart
/// of both sides widens an exact end, and an ordinary loan refuses the point above the greatest stamp on the grid. With
/// one unit or one byte too little the last payment is refused and nothing is rounded (´alg:pnwidth:door-stop´).
/// ´claim:pnwidth:stamp-rows´
/// ´test:unit:stamp-rows´
#[test]
fn stamp_rows() {
    let [_, limit, _, odd] = &*BOUNDARY;
    let over = |top: &str, by, bottom: &str| format!("{}/{bottom}", shift(top, by));
    let grid = |whole: &str, steps| halved(&shift(&doubled(whole, 128), steps), 128);
    let one = |n: &str| ("1", point(n));

    let a = over(limit, -6, odd);
    let b = over(odd, 2, odd);
    let weighted = [one(&a), ("2", point(&b))];
    let exchanged = [("2", point(&b)), one(&a)];
    let alone = [("2", point(&b))];
    let twice = over(limit, 2, odd);

    let (q, t) = (shift(&power(2048), -1), shift(&power(2048), 1));
    let by_product = [
        ("8", point(&over(&power(2047), -1, &doubled(&q, 2)))),
        ("4", point(&format!("{}/{q}", power(2046)))),
        ("2", point(&format!("{}/{t}", power(2047)))),
        one(&over(&t, 1, &t)),
    ];
    let (near, far) = (shift(S, -2), shift(S, 2));
    let four = [
        over(&near, -1, &near),
        over(&near, 1, &near),
        over(&far, -1, &far),
        over(&far, 1, &far),
    ]
    .map(|n| one(&n));
    let fits = [("2", point(&over(limit, -1, &shift(limit, -2)))), one(&over(odd, -1, odd))];

    let [low, high, least, most] = registrations();
    let pair = [one(&high), one(&low)];
    let greatest = multiple(3, 4094);
    let (step, third) = (format!("1/{}", power(128)), format!("1/{}", multiple(3, 128)));
    let on_grid = ["0", "1", "2", &step, &third, &greatest].map(one);
    let whole = shift(&greatest, 3);

    let lower_alone = [one("5/3"), ("2", range(&b, "7/3"))];
    // (11G−2)/(3G) in lowest terms, since G=2¹²⁸ leaves 1 modulo 3.
    let lower = format!("623851006021720516349520113624908387669/{}", power(127));
    let upper_alone = [
        ("1", range("1/3", &over(&q, -1, &q))),
        ("1", range("1/3", &over(&q, 1, &q))),
        ("1", range("1/3", &over(&t, -1, &t))),
        ("1", range("2/3", &over(&t, 1, &t))),
    ];
    let upper = format!("{}/{q}", power(2050));

    let exact: Row<'_> = ("ExactFour", &four, "4", ["4", "4"]);
    let restarted: Row<'_> = ("Denominator", &pair, "2", [&least, &most]);
    let table: &[Row<'_>] = &[
        ("Weighted", &weighted, "3", [&grid("4", -1), &grid("4", 2)]),
        ("Weighted, exchanged", &exchanged, "3", [&grid("4", -1), &grid("4", 2)]),
        ("Alone", &alone, "2", [&twice, &twice]),
        ("ByProduct", &by_product, "15", [&grid("4", -10), &grid("4", 5)]),
        exact,
        ("JustFits", &fits, "3", ["3", "3"]),
        restarted,
        ("OnGrid", &on_grid, "6", [&grid(&whole, 1), &grid(&whole, 2)]),
        ("LowerAlone", &lower_alone, "3", [&lower, "19/3"]),
        ("UpperAlone", &upper_alone, "4", ["5/3", &upper]),
    ];
    let mut runs = Runs::default();
    for side in [Evaluate, Check] {
        for &(name, stamps, k, ends) in table {
            runs.row(&format!("{side:?} {name}"), || {
                assert_eq!(ask(side, stamps, k, ROOM, ROOM).0.unwrap(), ends);
            });
        }
        let crossed = [("1", range("2", "1"))];
        let bad: [(&str, Stamps<'_>, &str); 4] = [
            ("BadCount 0", &alone, "0"),
            ("BadCount -1", &alone, "-1"),
            ("NoWriter", &[], "1"),
            ("Crossed", &crossed, "1"),
        ];
        for (name, stamps, k) in bad {
            runs.row(&format!("{side:?} {name}"), || {
                let (answer, receipt) = ask(side, stamps, k, 1000, ROOM);
                let want = stop(
                    &receipt,
                    FaultKind::BackendFailure,
                    CURRENT,
                    Reason::IDENTITY,
                    Origin::Backend,
                );
                assert_eq!(answer.unwrap_err(), want);
            });
        }
        runs.row(&format!("{side:?} CutInExact"), || cut(side, exact, 660, RESERVE));
        runs.row(&format!("{side:?} CutInRestart"), || cut(side, restarted, 571, ROOM));
    }
    runs.finish();
}

/// The tariff demands the least work beside nrz. A second reservation would not stay below the bytes.
fn cut(side: Operation, (name, stamps, k, ends): Row<'_>, least: u64, below: u64) {
    let (answer, full) = ask(side, stamps, k, ROOM, ROOM);
    assert_eq!(answer.unwrap(), ends);
    let Usage { storage, work, .. } = charged(&full);
    let bytes = storage - RESERVE;
    assert!(work >= full.child_work + least, "{work}");
    assert!(bytes < below, "{bytes}");

    let (answer, again) = ask(side, stamps, k, bytes, work);
    assert_eq!(answer.unwrap(), ends);
    assert_eq!(again.usage, full.usage);

    let (answer, r) = ask(side, stamps, k, bytes - 1, ROOM);
    assert_eq!(answer.unwrap_err(), bill(&r, storage - 1, storage - charged(&r).storage));

    let (answer, r) = ask(side, stamps, k, ROOM, work - 1);
    let fault = answer.unwrap_err();
    let refused = |at| short(&r, work - 1, work - charged(&r).work, at);
    // A side may end its exact sum with the size, which it pays itself, or with a comparison of both ends.
    let paid_itself = name == "ExactFour" && fault == refused(ACCOUNT);
    assert!(paid_itself || fault == refused(CURRENT), "{fault:?}");
}
