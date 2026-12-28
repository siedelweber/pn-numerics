//! Independent literal books and stamps (´alg:pnfirst:books´).
use super::amounts::{Numbers, Person};
use super::large::{person, reached, without_emission};

#[rustfmt::skip]
pub(super) fn numbers(id: &str) -> Numbers {
    match id {
        "U1" | "H-P9" | "H-P10" => numbers("H1"),
        "H1" | "H3" | "H4" | "H5" | "H6" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "2", "6/37", "2"], standing: ["1", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true; 4] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["120/37", "3", "9/37", "3"], slack: "1",
            stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1")],
            door: ["3", "1", "3/2", "3/2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "H2" | "H7" | "H13" | "H14" | "H15" | "H16" | "H17" => Numbers {
            people: vec![
                Person { who: "A", books: ["83/37", "3", "9/37", "2"], standing: ["2/3", "2/3", "1"], amounts: ["9/37", "18/37", "129/74"], passes: [true; 4] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["123/37", "4", "12/37", "3"], slack: "0",
            stamps: &[("a", "A", "2/3"), ("b", "B", "1"), ("c", "A", "2/3"), ("d", "A", "2/3")],
            door: ["3", "3/4", "1", "2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "H8" | "H12" => Numbers {
            people: vec![
                Person { who: "A", books: ["160/37", "4", "12/37", "4"], standing: ["1", "1", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true; 4] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["200/37", "5", "15/37", "5"], slack: "0",
            stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1"), ("d", "A", "1"), ("e", "A", "1")],
            door: ["5", "1", "5/2", "5/2"], capacity: "5", policy: "1/2", next_price: "3/37",
        },
        "H9" => Numbers {
            people: vec![
                Person { who: "A", books: ["80/37", "3", "9/37", "71/37"], standing: ["71/111", "71/111", "1"], amounts: ["9/37", "18/37", "129/74"], passes: [true; 4] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["120/37", "4", "12/37", "108/37"], slack: "0",
            stamps: &[("a", "A", "71/111"), ("b", "A", "71/111"), ("c", "A", "71/111"), ("d", "B", "1")],
            door: ["108/37", "27/37", "34/37", "2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "H10" => Numbers {
            people: vec![
                Person { who: "A", books: ["234/37", "4", "12/37", "6"], standing: ["3/2", "3/2", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true; 4] },
            ],
            totals: ["234/37", "4", "12/37", "6"], slack: "0",
            stamps: &[("a", "A", "3/2"), ("c", "A", "3/2"), ("d", "A", "3/2"), ("e", "A", "3/2")],
            door: ["6", "3/2", "4", "2"], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        "H11" => Numbers {
            people: vec![
                Person { who: "A", books: ["83/37", "3", "9/37", "2"], standing: ["2/3", "2/3", "1"], amounts: ["9/37", "18/37", "129/74"], passes: [true; 4] },
                Person { who: "B", books: ["117/37", "2", "6/37", "3"], standing: ["3/2", "3/2", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true; 4] },
            ],
            totals: ["200/37", "5", "15/37", "5"], slack: "0",
            stamps: &[("a", "A", "2/3"), ("b", "B", "3/2"), ("c", "B", "3/2"), ("d", "A", "2/3"), ("e", "A", "2/3")],
            door: ["5", "1", "5/2", "5/2"], capacity: "5", policy: "1/2", next_price: "3/37",
        },
        _ => stopped(id),
    }
}

// Only the books of these rows are compared, and for the author who stops whether the balance reaches pH.
#[rustfmt::skip]
fn stopped(id: &str) -> Numbers {
    match id {
        "F24" | "F27" | "F28" | "F33" | "H-P12" | "H-P17" => reached(
            vec![person("A", ["80/37", "3", "9/37", "71/37"], [""; 3]), person("B", ["40/37", "1", "3/37", "1"], [""; 3])],
            ["120/37", "4", "12/37", "108/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "A", ""), ("d", "A", "")],
            "1/2",
        ),
        "F25" => reached(
            vec![without_emission(person("A", ["9/37", "3", "9/37", "0"], [""; 3])), person("B", ["40/37", "1", "3/37", "1"], [""; 3])],
            ["49/37", "4", "12/37", "1"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "A", ""), ("d", "A", "")],
            "1/2",
        ),
        "F26" => reached(
            vec![person("A", ["80/37", "1", "3/37", "77/37"], [""; 3]), without_emission(person("B", ["6/37", "2", "6/37", "0"], [""; 3]))],
            ["86/37", "3", "9/37", "77/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "B", "")],
            "1/2",
        ),
        "F29" => reached(
            vec![person("A", ["80/37", "1", "3/37", "77/37"], [""; 3]), person("B", ["40/37", "3", "9/37", "31/37"], [""; 3])],
            ["120/37", "4", "12/37", "108/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "B", ""), ("d", "B", "")],
            "1/2",
        ),
        "H-P11" | "H-P13" | "H-P14" | "H-P15" => reached(
            vec![person("A", ["80/37", "4", "12/37", "68/37"], [""; 3]), person("B", ["40/37", "1", "3/37", "1"], [""; 3])],
            ["120/37", "5", "15/37", "105/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "A", ""), ("d", "A", ""), ("e", "A", "")],
            "1/2",
        ),
        "H-P16" => reached(
            vec![person("A", ["80/37", "2", "6/37", "2"], [""; 3]), person("B", ["40/37", "3", "9/37", "31/37"], [""; 3])],
            ["120/37", "5", "15/37", "105/37"],
            &[("a", "A", ""), ("b", "B", ""), ("c", "B", ""), ("d", "B", ""), ("e", "A", "")],
            "1/2",
        ),
        // Evaluate does not stop here and shows everything but the gates that follow solvency.
        "H-P18" => Numbers {
            people: vec![
                Person { who: "A", books: ["8/37", "3", "9/37", "-1/37"], standing: [""; 3], amounts: ["9/37", "18/37", "129/74"], passes: [false; 4] },
                Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: [""; 3], amounts: ["3/37", "6/37", "43/74"], passes: [true; 4] },
            ],
            totals: ["48/37", "4", "12/37", "36/37"], slack: "0",
            stamps: &[],
            door: [""; 4], capacity: "4", policy: "1/2", next_price: "3/37",
        },
        _ => panic!("missing Opinion books for {id}"),
    }
}
