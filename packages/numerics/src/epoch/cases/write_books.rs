//! Literal books, frozen rates and emissions of the rows in `write` (´tab:pnwidth:write´). What a standing decides stays
//! empty here and follows from the claims of the record by hand.
use super::amounts::{Numbers, Person};
use super::large::{person, reached};
use super::*;
use door_books::kept;
use std::sync::LazyLock;

#[rustfmt::skip]
pub(super) fn numbers(id: &str) -> Numbers {
    if let Some([.., next_price]) = write::terms(id) {
        return delivery(write::base_id(id), next_price);
    }
    match id {
        "Straddle" => reached(
            vec![person("A", ["252/185", "2", "6/37", "6/5"], ["3/5", "", "1"]), person("B", ["67/370", "1", "3/37", "1/10"], ["1/10", "", "1"])],
            ["571/370", "3", "9/37", "13/10"], OPEN, "3/5",
        ),
        "HalfEmission" => reached(
            vec![person("A", ["9/37", "2", "6/37", "3/37"], ["3/74", "", "1/2"]), person("B", ["40/37", "1", "3/37", "1"], ["1", "", "1"])],
            ["49/37", "3", "9/37", "40/37"], OPEN, "1/2",
        ),
        "LargeUnit" => reached(
            vec![person("A", ["252/5", "2", "6", "222/5"], ["3/5", "", "1"]), person("B", ["67/10", "1", "3", "37/10"], ["1/10", "", "1"])],
            ["571/10", "3", "9", "481/10"], OPEN, "3/5",
        ),
        "ThreeHulls" => Numbers { capacity: "5", ..reached(
            vec![
                person("A", ["80/37", "2", "6/37", "2"], ["1", "", "1"]),
                person("B", ["151/37", "1", "3/37", "4"], ["4", "", "1"]),
                person("C", ["231/37", "3", "9/37", "6"], ["2", "", "1"]),
            ],
            ["462/37", "6", "18/37", "12"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "C", ""), ("d", "C", ""), ("e", "C", ""), ("f", "A", "")], "1/20",
        ) },
        "TrialFirst" | "TrialRoot" | "WideSupport" | "NoAttempt" => whole::books("Door", ["39/40","2"], &["1","9/10:1"]),
        "BigWall" => big_wall(),
        _ => whole::numbers(id).unwrap_or_else(|| panic!("missing books for {id}")),
    }
}

const OPEN: &[(&str, &str, &str)] = &[("a", "A", ""), ("b", "B", ""), ("c", "A", "")];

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

// Gross amounts in delivery order (´tab:pnwidth:delivery-cases´).
#[rustfmt::skip]
const DELIVERIES: &[(&[&str], &str, &str)] = &[
    (&["TargetFirst"], "11/5", "3/5"),
    (&["Lead", "Three", "Equal", "Announce"], "541/125", "291/250"),
    (&["Carry"], "541/125", "291/250"),
    (&["HoldNew", "HoldLow"], "160/37", "26152/13875"),
    (&["Edge", "EdgeEqual", "EdgeLow"], "1526/703", "763/703"),
    (&["Near"], "1528/703", "764/703"),
    (&["Touch"], "242/111", "121/111"),
    (&["LowHold"], "80/37", "13076/13875"),
    (&["SettledStraddle"], "80/37", "9212178147458940184/9754350364373561475"),
    (&["Double"], "12/5", "62/75"),
    (&["Band"], "11/5", "697/750"),
    (&["Down"], "11/5", "157/150"),
    (&["Short"], "3", "217/150"),
    (&["Reach"], "1087/500", "3101/3000"),
    (&["UpInverse"], "80/37", "4334/4625"),
    (&["DownInverse"], "11/5", "763/810"),
    (&["FloorInverse"], "1087/500", "88291/93000"),
    (&["ZeroByTenth"], "219/100", "219/200"),
    (&["ZeroByHundredth"], "3", "3/2"),
    // Two rows on a grid with W = 0, and one with W = 16/(75T), where T stands in the middle of a range.
    (&["WallFloor"], "1087/250", "1087/500"),
    (&["WallFloorCoin"], "40219/25", "40219/50"),
    (&["SplitOpen"], "80/37", "170248310641095260960019546669618466405782118456/181903463484443854852627999321601566946698211175"),
    (&["Twice"], "11/5", "11/10"),
    (&["Sharp"], "80/37", "9350521737991998267396744616/9973248165284540269480192725"),
    (&["Open144"], "80/37", "172486681456396230770162473980248129551181122456/183973956488597251927010207083934005356192289875"),
];

fn delivery(id: &str, next_price: &'static str) -> Numbers {
    use whole::op;
    let &(_, a, b) = DELIVERIES.iter().find(|(ids, ..)| ids.contains(&id)).unwrap();
    let [_, price, unit, ..] = write::terms(id).unwrap();
    let entry = |who, gross, count| {
        let debit = kept(op(price, '*', count));
        let balance = kept(op(gross, '-', debit));
        let rate = kept(op(&op(balance, '/', unit), '/', count));
        person(who, [gross, count, debit, balance], [rate, "", "1"])
    };
    let policy = if id == "Carry" { "41/500" } else { "1/2" };
    let (people, stamps) = if id == "WallFloorCoin" {
        (
            vec![entry("A", b, "1"), entry("B", a, "2")],
            &[("a", "B", "1"), ("b", "A", "1"), ("c", "B", "1")],
        )
    } else {
        (
            vec![entry("A", a, "2"), entry("B", b, "1")],
            &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1")],
        )
    };
    let total = |i: usize| kept(op(people[0].books[i], '+', people[1].books[i]));
    let totals = [total(0), "3", total(2), total(3)];
    let data = Numbers {
        next_price,
        ..reached(people, totals, stamps, policy)
    };
    if write::open(id) {
        data
    } else {
        whole::recover(data, &["1", "1"], [write::terms(id).unwrap()[0], unit])
    }
}
