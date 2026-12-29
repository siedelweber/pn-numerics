//! Literal books, frozen rates and recovered standings of the rows in `write` (´tab:pnwidth:write´).
//! The first number of a standing is the frozen rate B/(nu). What the anchor recovers stands in the stamps, and times u
//! in the second number.
use super::amounts::{Numbers, Person};
use super::large::{person, reached};
use super::*;
use std::sync::LazyLock;

#[rustfmt::skip]
pub(super) fn numbers(id: &str) -> Numbers {
    match id {
        "Straddle" => Numbers {
            people: vec![
                Person { who: "A", books: ["252/185", "2", "6/37", "6/5"], standing: ["3/5", "3/5", "1"], amounts: ["6/37", "12/37", "252/185"], passes: [true; 4] },
                Person { who: "B", books: ["67/370", "1", "3/37", "1/10"], standing: ["1/10", "3/10", "1"], amounts: ["3/37", "6/37", "126/185"], passes: [true, true, true, false] },
            ],
            totals: ["571/370", "3", "9/37", "13/10"], slack: "1",
            stamps: &[("a", "A", "3/5"), ("b", "B", "3/10"), ("c", "A", "3/5")],
            door: ["3/2", "1/2", "-3/10", "9/5"], capacity: "4", policy: "3/5", next_price: "3/37",
        },
        "SettledStraddle" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "2", "6/37", "2"], standing: ["1", "1", "1"], amounts: ["6/37", "12/37", "80/37"], passes: [true; 4] },
                Person { who: "B", books: ["8366009/10142625", "1", "3/37", "203882/274125"], standing: ["203882/274125", "386632/456875", "1"], amounts: ["3/37", "6/37", "40/37"], passes: [true, true, true, false] },
            ],
            totals: ["30296009/10142625", "3", "9/37", "752132/274125"], slack: "1",
            stamps: &[("a", "A", "1"), ("b", "B", "386632/456875"), ("c", "A", "1")],
            door: ["1300382/456875", "1300382/1370625", "-70243/456875", "3"], capacity: "4", policy: "1", next_price: "3/37",
        },
        "HalfEmission" => Numbers {
            people: vec![
                Person { who: "A", books: ["9/37", "2", "6/37", "3/37"], standing: ["3/74", "3/74", "1/2"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, false, false] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "225/296", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["49/37", "3", "9/37", "40/37"], slack: "1",
            stamps: &[("a", "A", "3/74"), ("b", "B", "225/296"), ("c", "A", "3/74")],
            door: ["249/296", "83/296", "-195/296", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "LargeUnit" => Numbers {
            people: vec![
                Person { who: "A", books: ["252/5", "2", "6", "222/5"], standing: ["3/5", "111/5", "1"], amounts: ["6", "12", "252/5"], passes: [true; 4] },
                Person { who: "B", books: ["67/10", "1", "3", "37/10"], standing: ["1/10", "111/10", "1"], amounts: ["3", "6", "126/5"], passes: [true, true, true, false] },
            ],
            totals: ["571/10", "3", "9", "481/10"], slack: "1",
            stamps: &[("a", "A", "3/5"), ("b", "B", "3/10"), ("c", "A", "3/5")],
            door: ["3/2", "1/2", "-3/10", "9/5"], capacity: "4", policy: "3/5", next_price: "3/37",
        },
        "ThreeHulls" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "2", "6/37", "2"], standing: ["1", "34/25", "1"], amounts: ["6/37", "12/37", "12/37"], passes: [true; 4] },
                Person { who: "B", books: ["151/37", "1", "3/37", "4"], standing: ["4", "22/7", "1"], amounts: ["3/37", "6/37", "6/37"], passes: [true; 4] },
                Person { who: "C", books: ["231/37", "3", "9/37", "6"], standing: ["2", "22/13", "1"], amounts: ["9/37", "18/37", "18/37"], passes: [true; 4] },
            ],
            totals: ["462/37", "6", "18/37", "12"], slack: "-1",
            stamps: &[("a", "A", "34/25"), ("b", "B", "22/7"), ("c", "C", "22/13"), ("d", "C", "22/13"), ("e", "C", "22/13"), ("f", "A", "34/25")],
            door: ["24888/2275", "4148/2275", "879906/84175", "18/37"], capacity: "5", policy: "1/20", next_price: "3/37",
        },
        // Evaluate stops in all of these. TrialRoot shows nothing after its books and hulls.
        "TrialFirst" | "TrialRoot" | "WideSupport" => Numbers {
            capacity: "2", slack: "-1", door: ["147/50", "", "", "117/40"],
            ..reached(
                vec![
                    person("A", ["80/37", "2", "6/37", "2"], ["1", "1", "1"]),
                    Person { passes: [true, true, true, false], ..person("B", ["363/370", "1", "3/37", "9/10"], ["9/10", "47/50", "1"]) },
                ],
                ["1163/370", "3", "9/37", "29/10"],
                &[("a", "A", "1"), ("b", "B", "47/50"), ("c", "A", "1")], "39/40",
            )
        },
        "TargetFirst" => Numbers {
            door: ["27/10", "", "", "3/2"],
            ..reached(
                vec![person("A", ["11/5", "2", "1/5", "2"], ["1", "1", "1"]), person("B", ["3/5", "1", "1/10", "1/2"], ["1/2", "7/10", "1"])],
                ["14/5", "3", "3/10", "5/2"],
                &[("a", "A", "1"), ("b", "B", "7/10"), ("c", "A", "1")], "1/2",
            )
        },
        "BigFull" => big_full(),
        "BigWall" => big_wall(),
        _ => panic!("missing books for {id}"),
    }
}

// Both rows of large numbers stop before a standing is shown, so their stamps stay empty.
const OPEN: &[(&str, &str, &str)] = &[("a", "A", ""), ("b", "B", ""), ("c", "A", "")];

/// One less than a whole number that does not end in zero.
fn less_one(mut digits: String) -> String {
    let last = digits.pop().and_then(|digit| digit.to_digit(10)).expect("a digit");
    digits.push_str(&(last - 1).to_string());
    digits
}

// With x = 2^2045 and y = 16x-1: 1/y, 2/y, 3/y, 1/x, y/(2x), the amounts and the balances, and the width (14x-1)/(2x).
static FULL: LazyLock<[String; 9]> = LazyLock::new(|| {
    let x = |k| base::multiple(k, 2045);
    let y = less_one(x(16));
    let xy = base::doubled(&y, 2045);
    [
        format!("1/{y}"),
        format!("2/{y}"),
        format!("3/{y}"),
        format!("1/{}", x(1)),
        format!("{y}/{}", x(2)),
        format!("{}/{xy}", less_one(x(18))),
        // 20x-1 is ten times 2x-1 and nine more.
        format!("{}9/{xy}", less_one(x(2))),
        format!("{}/{xy}", less_one(x(17))),
        format!("{}/{}", less_one(x(14)), x(2)),
    ]
});

// With z = 2^2048: 2z+6/5, z+1/10, 3z+13/10, the emissions 3/(5z) and 1/(10z), and z, 2z, 3z.
static WALL: LazyLock<[String; 8]> = LazyLock::new(|| {
    let z = |k| base::multiple(k, 2048);
    let [one, two, three] = [1, 2, 3].map(z);
    [
        format!("{one}6/5"),
        format!("{one}1/10"),
        format!("{}93/10", three.strip_suffix('8').expect("3z ends in 8")),
        format!("3/{}", z(5)),
        format!("1/{}", z(10)),
        one,
        two,
        three,
    ]
});

pub(super) fn big_width() -> &'static str {
    &FULL[8]
}

fn big_full() -> Numbers {
    let [one, two, three, balance, rate, amount, amounts, balances, _] = FULL.each_ref().map(String::as_str);
    reached(
        vec![
            person("A", [amount, "2", two, balance], [rate, "", "1"]),
            person("B", [two, "1", one, one], ["1", "", "1"]),
        ],
        [amounts, "3", three, balances],
        OPEN,
        "1",
    )
}

fn big_wall() -> Numbers {
    let [first, second, amounts, some, less, one, two, three] = WALL.each_ref().map(String::as_str);
    // Nobody has the price of one act left.
    let short = |who, books, standing| Person {
        passes: [true, false, false, false],
        ..person(who, books, standing)
    };
    reached(
        vec![
            short("A", [first, "2", two, "6/5"], ["3/5", "", some]),
            short("B", [second, "1", one, "1/10"], ["1/10", "", less]),
        ],
        [amounts, "3", three, "13/10"],
        OPEN,
        one,
    )
}
