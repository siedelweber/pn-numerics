//! The rows whose sum starts again or whose door has long numbers (´verif:pnwidth:door´), (´verif:pnwidth:large´).
//! Every long number is written from its factors by hand, and all books are built once.
use super::*;
use amounts::{Numbers, Person};
use base::{doubled, multiple, power};
use inputs::{act, anchor, gross, registration};
use large::{person, reached};
use registrations::Row;
use std::sync::LazyLock;

// Here q = 2^2048-1, t = 2^2048+1, h = 1/2^128 and s is the root in `door`. A comparison too long to read has no operand
// here and stands only in the books.
#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // V3 · acts + d D→PD; anchors + D→PD,d; F A = 40/37-1/q; F B = 40/37+1/q; F C = 40/37-1/t; F + D 40/37+1/t; d = 1
    Row::new("One", "rejects O", "O", "present.policy", &[None], "–", "door"),
    // One · d = 1-1/q
    Row::new("Lower", "OK", "OK", "", &[None], "–", ""),
    // One · d = 1+1/q
    Row::new("Upper", "rejects O", "O", "present.policy", &[None], "–", "door"),
    // One · d = 1+h/2
    Row::new("Beyond", "rejects O", "O", "present.policy", &[None], "–", "door"),
    // One · s-2 for q and s+2 for t
    Row::new("Fit", "OK", "OK", "", &[None], "–", ""),
    // One · acts + e C→PC of c; acts + f D→PD of d; F C = 43/37-1/t; F D = 43/37+1/t; K = 6; d = 2/3
    Row::new("Halves", "rejects O", "O", "present.policy", &[None], "–", "door"),
    // R · u = 37; p = 3; F A = 49/4; F B = 43/2+1/2^4090; d = 3/8
    Row::new("LongMean", "OK", "OK", "", &[None], "–", ""),
    // One · K = 3
    Row::new("Full", "rejects K, O", "K", "present.capacity", &[None], "4 ≤ 3", "capacity"),
    // S9 · d = 1/20
    Row::new("Policy", "rejects P", "P", "present.policy", &[None], "3/37 ≤ 1/20", "policy"),
    // One · d′ = 1/20
    Row::new("Announced", "rejects O", "O", "present.policy", &[None], "–", "door"),
];

/// Claim: A sum that is too long is judged from both rounded and limited ends, and every exact one as before.
/// Evidence: Both calls and each delivered record against the books. In act order One would deliver, without the counts
/// Halves would, and `LongMean` has only its mean too long (´verif:pnwidth:door´).
/// ´test:unit:door-epochs´
#[test]
fn door_epochs() {
    registrations::every(ROWS);
}

static BOOKS: LazyLock<Vec<(&str, Numbers)>> = LazyLock::new(|| {
    let mut books = four();
    books.extend([("Halves", halves()), ("LongMean", long_mean())]);
    books.extend(earlier());
    books
});

pub(super) fn numbers(id: &str) -> Option<Numbers> {
    BOOKS.iter().find(|(name, _)| *name == id).map(|(_, data)| data.clone())
}

/// What a row changes in its parent. Amounts, capacity and policy stand in its books.
pub(super) fn edit(id: &str, c: &mut Causes) {
    let Some(data) = numbers(id) else { return };
    c.entering.gross = data.people.iter().map(|p| gross(p.who, p.books[0])).collect();
    c.present.capacity.number = fraction(data.capacity);
    c.present.policy.number = fraction(data.policy);
    match id {
        "One" => {
            c.entering.current.push(registration("d", "D", "PD"));
            c.frame.anchors.push(anchor("D", "PD", "d"));
        }
        "Halves" => {
            for (id, who, profile, root) in [("e", "C", "PC", "c"), ("f", "D", "PD", "d")] {
                let mut update = registration(id, who, profile);
                update.act_references = vec![act(root)];
                c.entering.current.push(update);
            }
        }
        "LongMean" => {
            c.present.numeraire.number = fraction("37");
            supplied(c).number = fraction("3");
        }
        "Announced" => declarations::announce(c, "1/20", Quantity::Ratio),
        _ => {}
    }
}

/// k times a positive whole number and a small number beside it, by hand like `doubled`.
fn linear(n: &str, k: i32, beside: i32) -> String {
    let mut carry = beside;
    let digits = n.bytes().rev().chain([b'0'; 3]).map(|digit| {
        carry += k * i32::from(digit - b'0');
        let last = u8::try_from(carry.rem_euclid(10)).unwrap();
        carry = carry.div_euclid(10);
        char::from(b'0' + last)
    });
    let digits: Vec<_> = digits.collect();
    let whole: String = digits.iter().rev().collect();
    whole.trim_start_matches('0').to_owned()
}

/// The books keep their long texts for the whole run.
pub(super) fn kept(text: String) -> &'static str {
    text.leak()
}

/// (kn+c)/d.
fn over(n: &str, k: i32, beside: i32, d: &str) -> &'static str {
    kept(format!("{}/{d}", linear(n, k, beside)))
}

fn range(lower: &str, upper: &str) -> &'static str {
    kept(format!("{lower}:{upper}"))
}

/// The amount b/37±1/n of one person and the balance 1±1/n that is left of it.
fn near(n: &str, b: i32, sign: i32) -> [&'static str; 2] {
    [over(n, b, 37 * sign, &linear(n, 37, 0)), over(n, 1, sign, n)]
}

/// The last word says whether the standing reaches the threshold of the door.
fn writer(who: &'static str, books: [&'static str; 4], rate: &'static str, amounts: [&'static str; 3], meets: bool) -> Person {
    Person {
        amounts,
        passes: [true, true, true, meets],
        ..person(who, books, [rate, rate, "1"])
    }
}

/// One act each, at the numeraire one. `meets` names the persons who reach the policy (´calc:pnwidth:crossing´).
fn each_once(
    writers: [[&'static str; 2]; 4],
    policy: &'static str,
    benchmark: &'static str,
    meets: &str,
    door: [&'static str; 4],
) -> Numbers {
    let names = [("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")].into_iter().zip(writers);
    let people = names.clone().map(|((_, who), [amount, own])| {
        let benchmarks = ["3/37", "6/37", benchmark];
        writer(who, [amount, "1", "3/37", own], own, benchmarks, meets.contains(who))
    });
    let stamps: Vec<_> = names.map(|((act, who), [_, own])| (act, who, own)).collect();
    Numbers {
        slack: "0",
        door,
        ..reached(people.collect(), ["160/37", "4", "12/37", "4"], stamps.leak(), policy)
    }
}

/// The four writers at each of the thresholds, and those whose sum just fits (´calc:pnwidth:rounded´).
fn four() -> Vec<(&'static str, Numbers)> {
    let around = |low: &str, high: &str| [near(low, 40, -1), near(low, 40, 1), near(high, 40, -1), near(high, 40, 1)];
    let q = shift(&power(2048), -1);
    let writers = around(&q, &shift(&q, 2));
    let [[less, least], [more, greatest], ..] = writers;
    let [low, high] = [-4, 4].map(|beside| over(&q, 4, beside, &q));
    let case = |policy, benchmark, meets, headroom, kf| {
        let door = [range(low, high), range(least, greatest), headroom, kf];
        each_once(writers, policy, benchmark, meets, door)
    };
    let one = case("1", "40/37", "BD", kept(format!("-4/{q}:4/{q}")), "4");
    let full = Numbers {
        capacity: "3",
        slack: "-1",
        ..one.clone()
    };
    // With g=2¹²⁹ the threshold 1+h/2 is 1+1/g. Its headroom begins at -(q+g)/(2¹²⁷q) and ends at -(q-g)/(2¹²⁷q).
    let g = power(129);
    let [benchmark, policy] = near(&g, 40, 1);
    let below = door::plus(&q, &g);
    let above = shift(&doubled(&shift(&power(1919), -1), 129), -1);
    let d = doubled(&q, 127);
    let headroom = kept(format!("-{below}/{d}:-{above}/{d}"));
    let fit = around(&shift(door::S, -2), &shift(door::S, 2));
    vec![
        ("Lower", case(least, less, "ABCD", kept(format!("0:8/{q}")), low)),
        ("Upper", case(greatest, more, "B", kept(format!("-8/{q}:0")), high)),
        ("Beyond", case(policy, benchmark, "", headroom, over(&g, 1, 1, &power(127)))),
        ("Fit", each_once(fit, "1", "40/37", "BD", ["4", "1", "0", "4"])),
        ("Announced", one.clone()),
        ("One", one),
        ("Full", full),
    ]
}

/// C and D have two acts each and half the stamps. The grid gives [4-3h,4+3h], and the limit has no effect.
fn halves() -> Numbers {
    let [half, whole, grid] = [2047, 2048, 128].map(power);
    let (q, t) = (shift(&whole, -1), shift(&whole, 1));
    let single = |who, sign| {
        let [amount, own] = near(&q, 40, sign);
        writer(who, [amount, "1", "3/37", own], own, ["3/37", "6/37", "83/111"], true)
    };
    let double = |who, sign, beside| {
        let [amount, own] = near(&t, 43, sign);
        let rate = over(&half, 1, beside, &t);
        writer(who, [amount, "2", "6/37", own], rate, ["6/37", "12/37", "166/111"], false)
    };
    let people = vec![single("A", -1), single("B", 1), double("C", -1, 0), double("D", 1, 1)];
    let acts = [("a", 0), ("b", 1), ("c", 2), ("d", 3), ("e", 2), ("f", 3)];
    let stamps = acts.map(|(act, i)| (act, people[i].who, people[i].standing[0]));
    let ends = |d: &str| range(over(&grid, 4, -3, d), over(&grid, 4, 3, d));
    let headroom = kept(format!("-3/{grid}:3/{grid}"));
    Numbers {
        slack: "0",
        capacity: "6",
        door: [ends(&grid), ends(&multiple(6, 128)), headroom, "4"],
        ..reached(people, ["166/37", "6", "18/37", "4"], stamps.to_vec().leak(), "2/3")
    }
}

/// With n=2⁴⁰⁸⁸ the sum is (111n+1)/(148n), whose denominator has 4,096 bits. That of the mean has one more.
fn long_mean() -> Numbers {
    let n = power(4088);
    let (d, unit) = (power(4090), multiple(37, 4090));
    let balance = over(&n, 74, 1, &d);
    let stamp = over(&n, 74, 1, &unit);
    let benchmarks = ["3", "6", "135/8"];
    let mut people = vec![
        writer("A", ["49/4", "1", "3", "37/4"], "1/4", benchmarks, false),
        writer("B", [over(&n, 86, 1, &d), "1", "3", balance], stamp, benchmarks, true),
    ];
    // Here the numeraire is 37.
    for person in &mut people {
        person.standing[1] = person.books[3];
    }
    let mean = over(&n, 111, 1, &multiple(74, 4090));
    Numbers {
        slack: "2",
        door: [over(&n, 111, 1, &unit), mean, kept(format!("1/{unit}")), "3/4"],
        ..reached(
            people,
            [over(&n, 135, 1, &d), "2", "6", over(&n, 111, 1, &d)],
            vec![("a", "A", "1/4"), ("b", "B", stamp)].leak(),
            "3/8",
        )
    }
}

/// What S3, S6, S9 and S13 show at the door and only in Evaluate.
fn earlier() -> Vec<(&'static str, Numbers)> {
    let tens = |n| format!("1{}", "0".repeat(n));
    let case = |id, slack, amounts, door| {
        let mut data = large::columns(id);
        for person in &mut data.people {
            person.amounts = amounts;
            // In S13 all have the mean itself.
            person.passes[3] = id != "S13";
        }
        Numbers { slack, door, ..data }
    };

    let z = tens(632);
    let mean = over(&z, 114, 37, &linear(&z, 74, 0));
    // (77z²+40z+37)/(37z²+37z).
    let zeros = "0".repeat(630);
    let headroom = kept(format!("77{zeros}40{zeros}37/37{zeros}37{zeros}00"));
    let door = [large::S3_B, mean, headroom, large::S3_KF];
    let s3 = case("S3", "2", ["3/37", "6/37", over(&z, 43, 117, &linear(&z, 74, 74))], door);

    // Twice both stamps, in lowest terms.
    let (x, sixes) = (tens(1230), "6".repeat(1228));
    let d = linear(&x, 740, 37);
    let sum = range(&format!("58{sixes}77/246{sixes}79"), over(&x, 176, 68, &d));
    let headroom = range(&format!("18{sixes}75/246{sixes}79"), over(&x, 56, 62, &d));
    let door = [sum, range(large::S6_RA, large::S6_RB), headroom, "6/37"];
    let s6 = case("S6", "2", [large::S6_P, large::S6_D, large::S6_D], door);

    // Both ends exceed 6/37 by their own last term, 2/(37c(y+1)) and 1/(37cy/2).
    let [_, _, low, high] = door::registrations();
    let bottom = |n: &str| n.split_once('/').unwrap().1.to_owned();
    let headroom = kept(format!("2/{}:1/{}", bottom(&low), bottom(&high)));
    let door = [range(&low, &high), range(large::S9_RB, large::S9_RA), headroom, "6/37"];
    let s9 = case("S9", "2", [large::S9_P, large::S9_D, large::S9_D], door);
    let policy = Numbers {
        policy: "1/20",
        ..s9.clone()
    };

    let m = tens(1233);
    let headroom = kept(format!("-{}/12", linear(&m, 5, -45)));
    let door = ["5", "1", headroom, over(&m, 5, 15, "12")];
    let s13 = case("S13", "0", ["1/12", "1/6", over(&tens(1231), 25, 1, "3")], door);
    vec![("S3", s3), ("S6", s6), ("S9", s9), ("Policy", policy), ("S13", s13)]
}
