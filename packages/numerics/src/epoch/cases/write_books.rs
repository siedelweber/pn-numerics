//! Literal books, frozen rates and recovered standings of the rows in `write` (´tab:pnwidth:write´).
//! The first number of a standing is the frozen rate B/(nu). What the anchor recovers stands in the stamps, and times u
//! in the second number.
use super::amounts::{Numbers, Person};
use super::large::{person, reached};
use super::*;
use std::sync::LazyLock;

#[rustfmt::skip]
pub(super) fn numbers(id: &str) -> Numbers {
    if let Some([.., next_price]) = write::terms(id) {
        return delivery(write::base_id(id), next_price);
    }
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

/// What sets the books of one delivery apart (´tab:pnwidth:delivery-cases´). In all of them A has two acts and rate one,
/// B has one act, and both have full emission.
struct Books {
    /// Amount, debit, balance, full standing and the benchmarks for wall and door. That for payment is the debit.
    first: [&'static str; 6],
    /// The same for B, with the rate in front of the full standing.
    second: [&'static str; 7],
    stamps: [(&'static str, &'static str, &'static str); 3],
    /// Amount, debit and balance.
    total: [&'static str; 3],
    door: [&'static str; 4],
}

const fn books(
    first: [&'static str; 6],
    second: [&'static str; 7],
    stamp: &'static str,
    total: [&'static str; 3],
    door: [&'static str; 4],
) -> Books {
    Books {
        first,
        second,
        stamps: [("a", "A", "1"), ("b", "B", stamp), ("c", "A", "1")],
        total,
        door,
    }
}

#[rustfmt::skip]
const DELIVERIES: &[(&[&str], Books)] = &[
    (&["TargetFirst"], books(["11/5", "1/5", "2", "1", "2/5", "6/5"], ["3/5", "1/10", "1/2", "1/2", "7/10", "1/5", "3/5"], "7/10", ["14/5", "3/10", "5/2"], ["27/10", "9/10", "6/5", "3/2"])),
    (&["Lead", "Three", "Equal", "Announce"], books(["541/125", "41/125", "4", "2", "82/125", "291/125"], ["291/250", "41/250", "1", "1/2", "7/5", "41/125", "291/250"], "7/10", ["1373/250", "123/250", "5"], ["27/10", "9/10", "6/5", "3/2"])),
    (&["Carry"], books(["541/125", "41/125", "4", "2", "82/125", "82/125"], ["291/250", "41/250", "1", "1/2", "7/5", "41/125", "41/125"], "7/10", ["1373/250", "123/250", "5"], ["27/10", "9/10", "1227/500", "123/500"])),
    (&["HoldNew", "HoldLow"], books(["160/37", "12/37", "4", "2", "24/37", "86/37"], ["1519/925", "6/37", "37/25", "37/50", "211/125", "12/37", "43/37"], "211/250", ["5519/925", "18/37", "137/25"], ["711/250", "237/250", "168/125", "3/2"])),
    (&["Edge", "EdgeEqual", "EdgeLow"], books(["1526/703", "120/703", "2", "1", "240/703", "823/703"], ["763/703", "60/703", "1", "1", "1", "120/703", "823/1406"], "1", ["2289/703", "180/703", "3"], ["3", "1", "3/2", "3/2"])),
    (&["Near"], books(["1528/703", "122/703", "2", "1", "244/703", "825/703"], ["764/703", "61/703", "1", "1", "1", "122/703", "825/1406"], "1", ["2292/703", "183/703", "3"], ["3", "1", "3/2", "3/2"])),
    (&["Touch"], books(["242/111", "20/111", "2", "1", "40/111", "131/111"], ["121/111", "10/111", "1", "1", "1", "20/111", "131/222"], "1", ["121/37", "10/37", "3"], ["3", "1", "3/2", "3/2"])),
    (&["LowHold"], books(["80/37", "6/37", "2", "1", "12/37", "43/37"], ["1519/1850", "3/37", "37/50", "37/50", "211/250", "6/37", "43/74"], "211/250", ["5519/1850", "9/37", "137/50"], ["711/250", "237/250", "168/125", "3/2"])),
    (&["Double"], books(["12/5", "2/5", "2", "1", "4/5", "7/5"], ["1/2", "1/5", "3/10", "3/10", "29/50", "2/5", "7/10"], "29/50", ["29/10", "3/5", "23/10"], ["129/50", "43/50", "27/25", "3/2"])),
    (&["Band"], books(["11/5", "1/5", "2", "1", "2/5", "6/5"], ["39/50", "1/10", "17/25", "17/25", "101/125", "1/5", "3/5"], "101/125", ["149/50", "3/10", "67/25"], ["351/125", "117/125", "327/250", "3/2"])),
    (&["Down"], books(["11/5", "1/5", "2", "1", "2/5", "6/5"], ["1", "1/10", "9/10", "9/10", "47/50", "1/5", "3/5"], "47/50", ["16/5", "3/10", "29/10"], ["147/50", "49/50", "36/25", "3/2"])),
    (&["Short"], books(["3", "1", "2", "1", "2", "2"], ["7/5", "1/2", "9/10", "9/10", "47/50", "1", "1"], "47/50", ["22/5", "3/2", "29/10"], ["147/50", "49/50", "36/25", "3/2"])),
    (&["Reach"], books(["1087/500", "87/500", "2", "1", "87/250", "587/500"], ["987/1000", "87/1000", "9/10", "9/10", "47/50", "87/500", "587/1000"], "47/50", ["3161/1000", "261/1000", "29/10"], ["147/50", "49/50", "36/25", "3/2"])),
    (&["UpInverse"], books(["80/37", "6/37", "2", "1", "12/37", "43/37"], ["3001/3700", "3/37", "73/100", "73/100", "419/500", "6/37", "43/74"], "419/500", ["11001/3700", "9/37", "273/100"], ["1419/500", "473/500", "669/500", "3/2"])),
    (&["DownInverse"], books(["11/5", "1/5", "2", "1", "2/5", "6/5"], ["217/270", "1/10", "19/27", "19/27", "37/45", "1/5", "3/5"], "37/45", ["811/270", "3/10", "73/27"], ["127/45", "127/135", "119/90", "3/2"])),
    (&["FloorInverse"], books(["1087/500", "87/500", "2", "1", "87/250", "587/500"], ["25697/31000", "87/1000", "23/31", "23/31", "131/155", "87/500", "587/1000"], "131/155", ["93091/31000", "261/1000", "85/31"], ["441/155", "147/155", "417/310", "3/2"])),
    (&["ZeroByTenth"], books(["219/100", "19/100", "2", "1", "19/50", "119/100"], ["219/200", "19/200", "1", "1", "1", "19/100", "119/200"], "1", ["657/200", "57/200", "3"], ["3", "1", "3/2", "3/2"])),
    (&["ZeroByHundredth"], books(["3", "1", "2", "1", "2", "2"], ["3/2", "1/2", "1", "1", "1", "1", "1"], "1", ["9/2", "3/2", "3"], ["3", "1", "3/2", "3/2"])),
    (&["Twice"], books(["11/5", "1/5", "2", "1", "2/5", "6/5"], ["11/10", "1/10", "1", "1", "1", "1/5", "3/5"], "1", ["33/10", "3/10", "3"], ["3", "1", "3/2", "3/2"])),
    (&["Sharp"], books(["80/37", "6/37", "2", "1", "12/37", "43/37"], ["539871639258082829493409752/664883211018969351298679515", "3/37", "13134113235567681984923391/17969816514026198683748095", "13134113235567681984923391/17969816514026198683748095", "75341972734755443322266363/89849082570130993418740475", "6/37", "43/74"], "75341972734755443322266363/89849082570130993418740475", ["1977456960380178724193257352/664883211018969351298679515", "9/37", "49073746263620079352419581/17969816514026198683748095"], ["255040137875017430159747313/89849082570130993418740475", "85013379291672476719915771/89849082570130993418740475", "240533028039641880063273201/179698165140261986837480950", "3/2"])),
    (&["Open144"], books(["80/37", "6/37", "2", "1", "12/37", "43/37"], ["9958873962047900346368764656652295135399027432/12264930432573150128467347138928933690412819325", "3/37", "242281625491638321716758400934512869933181561/331484606285760814282901274025106315957103225", "242281625491638321716758400934512869933181561/331484606285760814282901274025106315957103225", "463271363015478864572025916951250413904583711/552474343809601357138168790041843859928505375", "6/37", "43/74"], "463271363015478864572025916951250413904583711/552474343809601357138168790041843859928505375", ["36477642464908765489000866578660800411967285432/12264930432573150128467347138928933690412819325", "9/37", "905250838063159950282560948984725501847388011/331484606285760814282901274025106315957103225"], ["1568220050634681578848363497034938133761594461/552474343809601357138168790041843859928505375", "1568220050634681578848363497034938133761594461/1657423031428804071414506370125531579785516125", "1479017069840559086282220623944344687737672797/1104948687619202714276337580083687719857010750", "3/2"])),
];

// All four tests of both authors pass, even where the next policy fails.
fn delivery(id: &str, next_price: &'static str) -> Numbers {
    let found = DELIVERIES.iter().find(|(ids, _)| ids.contains(&id));
    let (_, row) = found.unwrap_or_else(|| panic!("missing books for {id}"));
    let [gross, debit, balance, full, wall, door] = row.first;
    let first = Person {
        amounts: [debit, wall, door],
        ..person("A", [gross, "2", debit, balance], ["1", full, "1"])
    };
    let [gross, debit, balance, rate, full, wall, door] = row.second;
    let second = Person {
        amounts: [debit, wall, door],
        ..person("B", [gross, "1", debit, balance], [rate, full, "1"])
    };
    let [gross, debit, balance] = row.total;
    let policy = if id == "Carry" { "41/500" } else { "1/2" };
    Numbers {
        slack: "1",
        door: row.door,
        next_price,
        ..reached(vec![first, second], [gross, "3", debit, balance], &row.stamps, policy)
    }
}
