//! Literal books, rates, stamps and hulls of the outward rows (´tab:pnfirst:output´).
use super::amounts::{Numbers, Person};
use super::large::{person, reached};
use super::opinion_books::{self, home_b};
use super::{write, write_books};

#[rustfmt::skip]
pub(super) fn numbers(id: &str) -> Numbers {
    match id {
        // The cells and their recipients differ from those rows, the books and the gates do not.
        "Q1" | "Q2" => opinion_books::numbers("H1"),
        "Q4" => opinion_books::numbers("H8"),
        "Q3" => Numbers {
            people: vec![
                Person { who: "A", books: ["160/37", "4", "12/37", "4"], standing: ["1", "1", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true; 4] },
                Person { who: "B", books: ["80/37", "2", "6/37", "2"], standing: ["1", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true; 4] },
                Person { who: "C", ..home_b() },
                Person { who: "D", books: ["77/37", "1", "3/37", "2"], standing: ["2", "2", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["357/37", "8", "24/37", "9"], slack: "0",
            stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "C", "1"), ("d", "D", "2"), ("e", "A", "1"), ("f", "A", "1"), ("g", "B", "1"), ("h", "A", "1")],
            door: ["9", "9/8", "5", "4"], capacity: "8", policy: "1/2", next_price: "3/37",
        },
        "Q31" => Numbers {
            people: vec![
                Person { who: "A", books: ["160/37", "2", "12/37", "4"], standing: ["1", "2", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true; 4] },
                Person { who: "B", books: ["80/37", "1", "6/37", "2"], standing: ["1", "2", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true; 4] },
            ],
            totals: ["240/37", "3", "18/37", "6"], slack: "1",
            stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1")],
            door: ["3", "1", "3/2", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "Q5" => Numbers {
            people: vec![
                Person { who: "A", books: ["6/37", "2", "6/37", "0"], standing: ["0", "0", "0"], amounts: ["6/37", "12/37", "43/37"], passes: [true, false, false, false] },
                home_b(),
            ],
            totals: ["46/37", "3", "9/37", "1"], slack: "1",
            stamps: &[("a", "A", "0"), ("b", "B", "1"), ("c", "A", "0")],
            door: ["1", "1/3", "-1/2", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "Q6" | "SilentRoot" => Numbers {
            people: vec![
                Person { who: "A", books: ["9/37", "3", "9/37", "0"], standing: ["0", "0", "0"], amounts: ["9/37", "18/37", "129/74"], passes: [true, false, false, false] },
                home_b(),
            ],
            totals: ["49/37", "4", "12/37", "1"], slack: "0",
            stamps: &[("a", "A", "0"), ("b", "B", "1"), ("c", "A", "0"), ("d", "A", "0")],
            door: ["1", "1/4", "-1", "2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "Q7" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
                Person { who: "B", books: ["6/37", "2", "6/37", "0"], standing: ["0", "0", "0"], amounts: ["6/37", "12/37", "43/37"], passes: [true, false, false, false] },
            ],
            totals: ["86/37", "3", "9/37", "77/37"], slack: "1",
            stamps: &[("a", "A", "77/37"), ("b", "B", "0"), ("c", "B", "0")],
            door: ["77/37", "77/111", "43/74", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "Q8" => Numbers {
            people: vec![
                // A covers one price, but not the debit of both acts.
                Person { who: "A", books: ["9/37", "2", "6/37", "3/37"], standing: ["3/74", "3/74", "1/2"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, false, false] },
                Person { who: "B", books: ["9/74", "1", "3/37", "3/74"], standing: ["3/74", "3/74", "1/2"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
            ],
            totals: ["27/74", "3", "9/37", "9/74"], slack: "1",
            stamps: &[("a", "A", "3/74"), ("b", "B", "3/74"), ("c", "A", "3/74")],
            door: ["9/74", "3/74", "-51/37", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        _ => wide(id),
    }
}

// The benchmarks that Q9 and the rows of `network` leave out are filled in by `amounts`.
#[rustfmt::skip]
fn wide(id: &str) -> Numbers {
    match id {
        "Q9" => Numbers { slack: "1", door: ["12/5", "4/5", "9/10", "3/2"], ..reached(
            vec![
                person("A", ["80/37", "2", "6/37", "2"], ["1", "1", "1"]),
                Person { passes: [true, false, true, false], ..person("B", ["3/37", "1", "3/37", "0"], ["0", "2/5", "0"]) },
            ],
            ["83/37", "3", "9/37", "2"],
            &[("a", "A", "1"), ("b", "B", "2/5"), ("c", "A", "1")], "1/2",
        ) },
        // Q11 and RootFirst stop in front of the standings, which are those of Q10.
        "Q10" | "Q11" | "RootFirst" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "3", "9/37", "71/37"], standing: ["71/111", "71/111", "1"], amounts: ["9/37", "18/37", "129/74"], passes: [true; 4] },
                Person { standing: ["1", "91/111", "1"], ..home_b() },
            ],
            totals: ["120/37", "4", "12/37", "108/37"], slack: "0",
            stamps: &[("a", "A", "71/111"), ("b", "B", "91/111"), ("c", "A", "71/111"), ("d", "A", "71/111")],
            door: ["304/111", "76/111", "82/111", "2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "Q19" => Numbers { capacity: "3", slack: "-1", ..numbers("Q10") },
        "Q20" => {
            let mut data = numbers("Q10");
            data.people[0].amounts[2] = "18/37";
            data.people[1].amounts[2] = "6/37";
            Numbers { policy: "1/20", door: ["304/111", "76/111", "268/111", "12/37"], ..data }
        }
        _ => network(id),
    }
}

// The same for three persons. Their hulls stand in `ends`.
#[rustfmt::skip]
fn network(id: &str) -> Numbers {
    match id {
        "Q12" => Numbers { slack: "0", capacity: "5", door: ["23/3", "23/15", "31/6", "5/2"], ..reached(
            vec![
                person("A", ["154/37", "2", "6/37", "4"], ["2", "2", "1"]),
                person("B", ["80/37", "2", "6/37", "2"], ["1", "4/3", "1"]),
                person("C", ["40/37", "1", "3/37", "1"], ["1", "1", "1"]),
            ],
            ["274/37", "5", "15/37", "7"],
            &[("a", "A", "2"), ("b", "B", "4/3"), ("c", "C", "1"), ("d", "A", "2"), ("e", "B", "4/3")], "1/2",
        ) },
        "Q13" => Numbers {
            people: vec![
                Person { who: "A", books: ["9/37", "2", "6/37", "3/37"], standing: ["3/74", "3/74", "1/2"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, false, false] },
                Person { who: "B", books: ["80/37", "2", "6/37", "2"], standing: ["1", "299/370", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true; 4] },
                Person { who: "C", ..home_b() },
            ],
            totals: ["129/37", "5", "15/37", "114/37"], slack: "0",
            stamps: &[("a", "A", "3/74"), ("b", "B", "299/370"), ("c", "C", "1"), ("d", "A", "3/74"), ("e", "B", "299/370")],
            door: ["499/185", "499/925", "73/370", "5/2"], capacity: "5", policy: "1/2", next_price: "3/37",
        },
        "Q14" => Numbers { slack: "0", capacity: "5", door: ["23/3", "23/15", "31/6", "5/2"], ..reached(
            vec![
                person("A", ["40/37", "1", "3/37", "1"], ["1", "1", "1"]),
                person("B", ["80/37", "2", "6/37", "2"], ["1", "4/3", "1"]),
                person("C", ["154/37", "2", "6/37", "4"], ["2", "2", "1"]),
            ],
            ["274/37", "5", "15/37", "7"],
            &[("a", "C", "2"), ("b", "B", "4/3"), ("c", "A", "1"), ("d", "C", "2"), ("e", "B", "4/3")], "1/2",
        ) },
        "Q15" => Numbers { slack: "0", capacity: "5", door: ["10", "2", "15/2", "5/2"], ..reached(
            vec![
                person("A", ["80/37", "2", "6/37", "2"], ["1", "1", "1"]),
                person("B", ["77/37", "1", "3/37", "2"], ["2", "2", "1"]),
                person("C", ["228/37", "2", "6/37", "6"], ["3", "3", "1"]),
            ],
            ["385/37", "5", "15/37", "10"],
            &[("a", "A", "1"), ("b", "B", "2"), ("c", "C", "3"), ("d", "A", "1"), ("e", "C", "3")], "1/2",
        ) },
        "Q16" => Numbers { slack: "0", capacity: "5", door: ["47/7", "47/35", "59/14", "5/2"], ..reached(
            vec![
                person("A", ["120/37", "3", "9/37", "3"], ["1", "1", "1"]),
                person("B", ["77/37", "1", "3/37", "2"], ["2", "11/7", "1"]),
                person("C", ["114/37", "1", "3/37", "3"], ["3", "15/7", "1"]),
            ],
            ["311/37", "5", "15/37", "8"],
            &[("a", "A", "1"), ("b", "B", "11/7"), ("c", "C", "15/7"), ("d", "A", "1"), ("e", "A", "1")], "1/2",
        ) },
        "Q17" => Numbers { slack: "0", capacity: "5", door: ["47/7", "47/35", "59/14", "5/2"], ..reached(
            vec![
                person("A", ["120/37", "3", "9/37", "3"], ["1", "1", "1"]),
                person("B", ["114/37", "1", "3/37", "3"], ["3", "15/7", "1"]),
                person("C", ["77/37", "1", "3/37", "2"], ["2", "11/7", "1"]),
            ],
            ["311/37", "5", "15/37", "8"],
            &[("a", "A", "1"), ("b", "C", "11/7"), ("c", "B", "15/7"), ("d", "A", "1"), ("e", "A", "1")], "1/2",
        ) },
        "Q18" => Numbers { slack: "0", capacity: "6", door: ["12", "2", "9", "3"], ..reached(
            vec![
                person("A", ["80/37", "2", "6/37", "2"], ["1", "5/3", "1"]),
                person("B", ["154/37", "2", "6/37", "4"], ["2", "5/3", "1"]),
                person("C", ["228/37", "2", "6/37", "6"], ["3", "8/3", "1"]),
            ],
            ["462/37", "6", "18/37", "12"],
            &[("a", "A", "5/3"), ("b", "B", "5/3"), ("c", "C", "8/3"), ("d", "A", "5/3"), ("e", "B", "5/3"), ("f", "C", "8/3")], "1/2",
        ) },
        "Q33" => Numbers { slack: "0", capacity: "5", door: ["221/15", "221/75", "367/30", "5/2"], ..reached(
            vec![
                person("A", ["40/37", "1", "3/37", "1"], ["1", "7/5", "1"]),
                person("B", ["154/37", "2", "6/37", "4"], ["2", "8/3", "1"]),
                person("C", ["302/37", "2", "6/37", "8"], ["4", "4", "1"]),
            ],
            ["496/37", "5", "15/37", "13"],
            &[("a", "C", "4"), ("b", "B", "8/3"), ("c", "A", "7/5"), ("d", "C", "4"), ("e", "B", "8/3")], "1/2",
        ) },
        "Q38" => Numbers { slack: "0", capacity: "5", door: ["57/7", "57/35", "79/14", "5/2"], ..reached(
            vec![
                person("A", ["80/37", "2", "6/37", "2"], ["1", "1", "1"]),
                person("B", ["114/37", "1", "3/37", "3"], ["3", "15/7", "1"]),
                person("C", ["154/37", "2", "6/37", "4"], ["2", "2", "1"]),
            ],
            ["348/37", "5", "15/37", "9"],
            &[("a", "A", "1"), ("b", "B", "15/7"), ("c", "C", "2"), ("d", "A", "1"), ("e", "C", "2")], "1/2",
        ) },
        "Q39" => Numbers { slack: "0", capacity: "5", door: ["43/7", "43/35", "51/14", "5/2"], ..reached(
            vec![
                person("A", ["120/37", "3", "9/37", "3"], ["1", "1", "1"]),
                person("B", ["40/37", "1", "3/37", "1"], ["1", "1", "1"]),
                person("C", ["114/37", "1", "3/37", "3"], ["3", "15/7", "1"]),
            ],
            ["274/37", "5", "15/37", "7"],
            &[("a", "A", "1"), ("b", "B", "1"), ("c", "C", "15/7"), ("d", "A", "1"), ("e", "A", "1")], "1/2",
        ) },
        _ => stopped(id),
    }
}

// A sum becomes too large. Only the books are compared, and for the author of the cell whether the balance reaches pH.
#[rustfmt::skip]
fn stopped(id: &str) -> Numbers {
    match id {
        "Q23" => reached(
            vec![person("A", ["80/37", "3", "9/37", "71/37"], [""; 3]), person("B", ["40/37", "3", "9/37", "31/37"], [""; 3])],
            ["120/37", "6", "18/37", "102/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "A", ""), ("d", "A", ""), ("e", "B", ""), ("f", "B", "")], "1/2",
        ),
        "Q34" => reached(
            vec![person("A", ["80/37", "3", "9/37", "71/37"], [""; 3]), person("B", ["40/37", "3", "9/37", "31/37"], [""; 3])],
            ["120/37", "6", "18/37", "102/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "B", ""), ("d", "B", ""), ("e", "A", ""), ("f", "A", "")], "1/2",
        ),
        "Q35" => reached(
            vec![person("A", ["80/37", "5", "15/37", "65/37"], [""; 3]), person("B", ["40/37", "1", "3/37", "1"], [""; 3])],
            ["120/37", "6", "18/37", "102/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "A", ""), ("d", "A", ""), ("e", "A", ""), ("f", "A", "")], "1/2",
        ),
        _ => write_books::numbers(id),
    }
}

/// Both ends of the hull of this person. Where nothing of another rate comes in, both are their own rate.
#[rustfmt::skip]
pub(super) fn ends(id: &str, who: &str, rate: &'static str) -> [&'static str; 2] {
    match (write::base_id(id), who) {
        (_, "B") if write::terms(id).is_some() => [rate, "1"],
        ("Q9", "B") => ["0", "1"],
        ("Q10" | "Q11" | "Q19" | "Q20" | "RootFirst", "B") => ["71/111", "1"],
        ("Q12" | "Q14" | "Q16" | "Q18", "B") | ("Q17", "C") | ("Q33", "A") | ("ThreeHulls", "A" | "C") => ["1", "2"],
        ("Q13" | "HalfEmission", "B") => ["3/74", "1"],
        ("Q15" | "Q17" | "Q38", "B") | ("Q16" | "Q39", "C") | ("Q18", "A") => ["1", "3"],
        ("Q18", "C") => ["2", "3"],
        ("Q33" | "ThreeHulls", "B") => ["2", "4"],
        ("Straddle" | "LargeUnit" | "BigWall", "B") => ["1/10", "3/5"],
        ("SettledStraddle", "B") => ["203882/274125", "1"],
        ("TrialFirst" | "TrialRoot" | "WideSupport" | "Door" | "Doubled", "B") => ["9/10", "1"],
        ("Poor", "B") => ["1/20", "1/10"],
        ("Crowded", "B") => ["3/50", "19/200"],
        ("Chain", "A") => ["1/10", "1/5"],
        ("Chain", "B") => ["1/20", "1/5"],
        ("BigFull", "B") => ["1", write_books::numbers(id).people[0].standing[0]],
        _ => [rate, rate],
    }
}
