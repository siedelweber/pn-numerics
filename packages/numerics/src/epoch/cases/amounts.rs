//! Literal columns, gates and displays (´tab:pnfirst:output´).
use super::Verdict::{self, Fail, Indecisive, Pass};

#[derive(Clone)]
pub(super) struct Person {
    pub who: &'static str,
    /// Amount, count, debit and balance.
    pub books: [&'static str; 4],
    /// Rate, full standing and emission. The reduced standing is the stamp.
    pub standing: [&'static str; 3],
    /// The benchmarks for payment, wall and door.
    pub amounts: [&'static str; 3],
    /// Solvency, balance against price, standing against wall and against the threshold of the door.
    pub passes: [bool; 4],
}

#[derive(Clone)]
pub(super) struct Numbers {
    pub people: Vec<Person>,
    /// Amount, count, debit and balance.
    pub totals: [&'static str; 4],
    pub slack: &'static str,
    /// Act, author and reduced standing. A colon stands between the two ends of a range, also in a full standing.
    pub stamps: &'static [(&'static str, &'static str, &'static str)],
    /// Sum, mean, headroom and the count times the threshold. A colon stands between the two ends of a range.
    pub door: [&'static str; 4],
    pub capacity: &'static str,
    pub policy: &'static str,
    pub next_price: &'static str,
}

/// The gates of the whole epoch follow from the numbers beside them, so no list of rows repeats a verdict.
impl Numbers {
    pub(super) fn capacity_holds(&self) -> bool {
        !self.slack.starts_with('-')
    }
    /// One literal policy lies below every wall of these rows. The door then takes the wall in its place.
    pub(super) fn policy_holds(&self) -> bool {
        self.policy != "1/20"
    }
    /// Where the headroom is not shown the door passes. A range that only begins below zero leaves it open
    /// (´tab:pnwidth:door´).
    pub(super) fn door_verdict(&self) -> Verdict {
        let (lower, upper) = self.door[2].split_once(':').unwrap_or((self.door[2], self.door[2]));
        if !lower.starts_with('-') {
            Pass
        } else if upper.starts_with('-') {
            Fail
        } else {
            Indecisive
        }
    }
    /// All acts of one author have the same stamp.
    pub(super) fn stamp(&self, who: &str) -> &'static str {
        let own = self.stamps.iter().find(|(_, owner, _)| *owner == who);
        own.expect("an act of each author").2
    }
}

pub(super) fn numbers(id: &str) -> Numbers {
    if let Some(data) = super::door_books::numbers(id) {
        return data;
    }
    match id {
        "Q36" | "H-P25" | "S1" | "S2" | "S4" | "S5" | "S10" | "S11" | "S12" | "S14" | "S15" | "S16" | "S17" => {
            super::large::columns(id)
        }
        "R" | "V29" => table_r(),
        "V1" => table_v1(),
        "V2" => table_v2(),
        "V3" | "V12" => table_v3(),
        "V4" => table_v4(),
        "V5" => table_v5(),
        "V6" => table_v6(),
        "V7" => table_v7(),
        "V8" => table_v8(),
        "V9" | "V22" | "V10" | "V11" | "V15" | "V17" | "V25" | "V26" | "V27" | "D25" | "A8" | "A9" | "N10" | "W4" => table_v9(id),
        "V13" => table_v13(),
        "V14" | "V16" => table_v14(),
        "V18" => table_v18(),
        "V19" => table_v19(),
        "V20" => table_v20(),
        "V21" => table_v21(),
        "V23" => table_v23(),
        "V24" => table_v24(),
        "V28" => table_v28(),
        "W9" => table_w9(),
        "W10" => table_w10(),
        "W11" => table_w11(),
        "W12" => table_w12(),
        "W1" => table_w1(),
        "P1" | "P3" | "P4" | "P5" | "A10" => table_p1(),
        "P2" => table_p2(),
        "P6" => table_p6(),
        "P7" | "J17" => table_p7(),
        "J7" => table_j7(),
        "J8" => table_j8(),
        "N1" => table_n1(),
        "N2" => table_n2(),
        "N3" | "S8" => table_n3(),
        "N4" => table_n4(),
        "N5" => table_n5(),
        "N6" => table_n6(),
        "N7" => table_n7(),
        "N8" => table_n8(),
        "N9" => table_n9(),
        "N11" => table_n11(),
        "N12" => table_n12(),
        "C6" => table_c6(),
        "C7" => table_c7(),
        "C8" => table_c8(),
        "W6" => table_w6(),
        _ if id.starts_with('Q') && super::write::open(id) => outward_cap(super::opinion_books::numbers(id)),
        _ => super::opinion_books::numbers(id),
    }
}

/// An outward row at an open hull. With p=3/37 and d=1/2 the benchmarks of a person follow from the count of acts, where the
/// row does not give its own, and every price that is delivered is the same cap (´calc:pnwidth:prices´).
fn outward_cap(mut data: Numbers) -> Numbers {
    for person in data.people.iter_mut().filter(|person| person.amounts == [""; 3]) {
        person.amounts = match person.books[1] {
            "1" => ["3/37", "6/37", "43/74"],
            "2" => ["6/37", "12/37", "43/37"],
            "3" => ["9/37", "18/37", "129/74"],
            count => panic!("no benchmarks for {count} acts"),
        };
    }
    Numbers {
        next_price: "33/370",
        ..data
    }
}

#[rustfmt::skip]
fn table_r() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v1() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["80/37", "1", "3/37", "77/37"], slack: "3",
        stamps: &[("a", "A", "77/37")],
        door: ["77/37", "77/37", "117/74", "1/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v2() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["40/37", "1", "3/37", "1"], slack: "3",
        stamps: &[("b", "B", "1")],
        door: ["1", "1", "1/2", "1/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v3() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "C", books: ["6/37", "1", "3/37", "3/37"], standing: ["3/37", "3/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
        ],
        totals: ["126/37", "3", "9/37", "117/37"], slack: "1",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1"), ("c", "C", "3/37")],
        door: ["117/37", "39/37", "123/74", "3/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v4() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "A", "1"), ("b", "B", "77/37")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v5() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["43/74", "1", "3/37", "1/2"], standing: ["1/2", "1/2", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["43/74", "1", "3/37", "1/2"], standing: ["1/2", "1/2", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["43/37", "2", "6/37", "1"], slack: "2",
        stamps: &[("a", "A", "1/2"), ("b", "B", "1/2")],
        door: ["1", "1/2", "0", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v6() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["6/37", "1", "3/37", "3/37"], standing: ["3/37", "3/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
        ],
        totals: ["86/37", "2", "6/37", "80/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "3/37")],
        door: ["80/37", "40/37", "43/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v7() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["114/37", "1", "3/37", "3"], standing: ["3", "3", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["154/37", "2", "6/37", "4"], slack: "2",
        stamps: &[("a", "A", "3"), ("b", "B", "1")],
        door: ["4", "2", "3", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v8() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["10/37", "1", "3/37", "7/37"], standing: ["7/37", "7/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
        ],
        totals: ["90/37", "2", "6/37", "84/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "7/37")],
        door: ["84/37", "42/37", "47/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v9(id: &str) -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: if id == "V22" { "3" } else { "3/37" },
    }
}

#[rustfmt::skip]
fn table_v13() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "B", "77/37"), ("b", "A", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v14() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "B", "1"), ("b", "A", "77/37")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v18() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["43/74", "1", "3/37", "1/2"], standing: ["1/2", "1/2", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["43/74", "1", "3/37", "1/2"], standing: ["1/2", "1/2", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["43/37", "2", "6/37", "1"], slack: "2",
        stamps: &[("A", "A", "1/2"), ("B", "B", "1/2")],
        door: ["1", "1/2", "0", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v19() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["6/37", "1", "3/37", "3/37"], standing: ["3/37", "3/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
            Person { who: "C", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["126/37", "3", "9/37", "117/37"], slack: "1",
        stamps: &[("a", "C", "77/37"), ("b", "A", "1"), ("c", "B", "3/37")],
        door: ["117/37", "39/37", "123/74", "3/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v20() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80", "1", "3", "77"], standing: ["77/37", "77", "1"], amounts: ["3", "6", "43/2"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40", "1", "3", "37"], standing: ["1", "37", "1"], amounts: ["3", "6", "43/2"], passes: [true, true, true, true] },
        ],
        totals: ["120", "2", "6", "114"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3",
    }
}

#[rustfmt::skip]
fn table_v21() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["800", "1", "30", "770"], standing: ["77/37", "770", "1"], amounts: ["30", "60", "215"], passes: [true, true, true, true] },
            Person { who: "B", books: ["400", "1", "30", "370"], standing: ["1", "370", "1"], amounts: ["30", "60", "215"], passes: [true, true, true, true] },
        ],
        totals: ["1200", "2", "60", "1140"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "30",
    }
}

#[rustfmt::skip]
fn table_v23() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["160/37", "1", "6/37", "154/37"], standing: ["77/37", "154/37", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["80/37", "1", "6/37", "2"], standing: ["1", "2", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
        ],
        totals: ["240/37", "2", "12/37", "228/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v24() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "0",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "2", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_v28() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["80/37", "2", "6/37", "2"], slack: "2",
        stamps: &[("a", "A", "1"), ("b", "B", "1")],
        door: ["2", "1", "1", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w1() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["43/37", "1", "6/37", "1"], standing: ["1/2", "1", "1"], amounts: ["6/37", "12/37", "326/185"], passes: [true, true, true, false] },
            Person { who: "B", books: ["234/37", "2", "12/37", "6"], standing: ["3/2", "3", "1"], amounts: ["12/37", "24/37", "652/185"], passes: [true, true, true, true] },
            Person { who: "C", books: ["12/37", "1", "6/37", "6/37"], standing: ["3/37", "6/37", "1"], amounts: ["6/37", "12/37", "326/185"], passes: [true, true, true, false] },
        ],
        totals: ["289/37", "4", "24/37", "265/37"], slack: "1",
        stamps: &[("a", "A", "1/2"), ("b", "B", "3/2"), ("c", "C", "3/37"), ("e", "B", "3/2")],
        door: ["265/74", "265/296", "141/370", "16/5"], capacity: "5", policy: "4/5",
        next_price: "9/37",
    }
}

#[rustfmt::skip]
fn table_p1() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "2", "6/37", "2"], standing: ["1", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "3", "9/37", "3"], slack: "1",
        stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1")],
        door: ["3", "1", "3/2", "3/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_p2() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["117/37", "2", "6/37", "3"], standing: ["3/2", "3/2", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["157/37", "3", "9/37", "4"], slack: "1",
        stamps: &[("a", "A", "3/2"), ("b", "B", "1"), ("c", "A", "3/2")],
        door: ["4", "4/3", "5/2", "3/2"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_p6() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "2", "6/37", "2"], standing: ["1", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "3", "9/37", "3"], slack: "-1",
        stamps: &[("a", "A", "1"), ("b", "B", "1"), ("c", "A", "1")],
        door: ["3", "1", "3/2", "3/2"], capacity: "2", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_p7() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["4/37", "2", "6/37", "-2/37"], standing: ["`solvency`", "–", "–"], amounts: ["6/37", "12/37", "43/37"], passes: [false, false, false, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, false, false] },
        ],
        totals: ["44/37", "3", "9/37", "35/37"], slack: "1",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_j7() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["43/37", "2", "6/37", "1"], standing: ["1/2", "1/2", "1"], amounts: ["6/37", "12/37", "289/185"], passes: [true, true, true, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "289/370"], passes: [true, true, true, true] },
        ],
        totals: ["83/37", "3", "9/37", "2"], slack: "1",
        stamps: &[("a", "A", "1/2"), ("b", "B", "1"), ("c", "A", "1/2")],
        door: ["2", "2/3", "-1/10", "21/10"], capacity: "4", policy: "7/10",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_j8() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["43/37", "2", "6/37", "1"], standing: ["1/2", "1/2", "1"], amounts: ["6/37", "12/37", "166/111"], passes: [true, true, true, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "83/111"], passes: [true, true, true, true] },
        ],
        totals: ["83/37", "3", "9/37", "2"], slack: "1",
        stamps: &[("a", "A", "1/2"), ("b", "B", "1"), ("c", "A", "1/2")],
        door: ["2", "2/3", "0", "2"], capacity: "4", policy: "2/3",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n1() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["2/37", "1", "3/37", "-1/37"], standing: ["`solvency`", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [false, false, false, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, false, false] },
        ],
        totals: ["42/37", "2", "6/37", "36/37"], slack: "2",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n2() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["`solvency`", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, false, false] },
            Person { who: "B", books: ["2/37", "1", "3/37", "-1/37"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [false, false, false, false] },
        ],
        totals: ["82/37", "2", "6/37", "76/37"], slack: "2",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n3() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["0", "1", "3/37", "-3/37"], standing: ["`solvency`", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [false, false, false, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, false, false] },
        ],
        totals: ["40/37", "2", "6/37", "34/37"], slack: "2",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n4() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "-1",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "77/37", "1"], capacity: "1", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n5() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "6/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "6/37"], passes: [true, true, true, true] },
        ],
        totals: ["120/37", "2", "6/37", "114/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1")],
        door: ["114/37", "57/37", "108/37", "6/37"], capacity: "4", policy: "1/20",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n6() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["3/37", "1", "3/37", "0"], standing: ["0", "0", "0"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["1", "1", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["43/37", "2", "6/37", "1"], slack: "2",
        stamps: &[("a", "A", "0"), ("b", "B", "1")],
        door: ["1", "1/2", "0", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n7() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
        ],
        totals: ["84/37", "2", "6/37", "78/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "1/37")],
        door: ["78/37", "39/37", "41/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n8() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
            Person { who: "B", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
        ],
        totals: ["8/37", "2", "6/37", "2/37"], slack: "2",
        stamps: &[("a", "A", "1/37"), ("b", "B", "1/37")],
        door: ["2/37", "1/37", "-35/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n9() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["6/37", "1", "3/37", "3/37"], standing: ["3/37", "3/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
            Person { who: "B", books: ["6/37", "1", "3/37", "3/37"], standing: ["3/37", "3/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, false] },
        ],
        totals: ["12/37", "2", "6/37", "6/37"], slack: "2",
        stamps: &[("a", "A", "3/37"), ("b", "B", "3/37")],
        door: ["6/37", "3/37", "-31/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n11() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
            Person { who: "B", books: ["3/37", "1", "3/37", "0"], standing: ["0", "0", "0"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
        ],
        totals: ["83/37", "2", "6/37", "77/37"], slack: "2",
        stamps: &[("a", "A", "77/37"), ("b", "B", "0")],
        door: ["77/37", "77/74", "40/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_n12() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["3/37", "1", "3/37", "0"], standing: ["0", "0", "0"], amounts: ["3/37", "6/37", "43/74"], passes: [true, false, false, false] },
            Person { who: "B", books: ["80/37", "1", "3/37", "77/37"], standing: ["77/37", "77/37", "1"], amounts: ["3/37", "6/37", "43/74"], passes: [true, true, true, true] },
        ],
        totals: ["83/37", "2", "6/37", "77/37"], slack: "2",
        stamps: &[("a", "A", "0"), ("b", "B", "77/37")],
        door: ["77/37", "77/74", "40/37", "1"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_c6() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["2/37", "1", "3/37", "-1/37"], standing: ["`solvency`", "–", "–"], amounts: ["3/37", "6/37", "6/37"], passes: [false, false, false, false] },
            Person { who: "B", books: ["40/37", "1", "3/37", "1"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "6/37"], passes: [true, true, false, false] },
        ],
        totals: ["42/37", "2", "6/37", "36/37"], slack: "-1",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "1", policy: "1/20",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_c7() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "6/37"], passes: [true, false, false, false] },
            Person { who: "B", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "6/37"], passes: [true, false, false, false] },
        ],
        totals: ["8/37", "2", "6/37", "2/37"], slack: "-1",
        stamps: &[("a", "A", "1/37"), ("b", "B", "1/37")],
        door: ["2/37", "1/37", "-4/37", "6/37"], capacity: "1", policy: "1/20",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_c8() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "6/37"], passes: [true, false, false, false] },
            Person { who: "B", books: ["4/37", "1", "3/37", "1/37"], standing: ["1/37", "1/37", "1/3"], amounts: ["3/37", "6/37", "6/37"], passes: [true, false, false, false] },
        ],
        totals: ["8/37", "2", "6/37", "2/37"], slack: "2",
        stamps: &[("a", "A", "1/37"), ("b", "B", "1/37")],
        door: ["2/37", "1/37", "-4/37", "6/37"], capacity: "4", policy: "1/20",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w6() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "AB", books: ["1/37", "1", "3/37", "-2/37"], standing: ["`solvency`", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [false, false, false, false] },
            Person { who: "B", books: ["2/37", "1", "3/37", "-1/37"], standing: ["–", "–", "–"], amounts: ["3/37", "6/37", "43/74"], passes: [false, false, false, false] },
        ],
        totals: ["3/37", "2", "6/37", "-3/37"], slack: "2",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "4", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w9() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "2", "12/37", "68/37"], standing: ["17/37", "34/37", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true, true, true, false] },
            Person { who: "B", books: ["43/37", "1", "6/37", "1"], standing: ["1/2", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "C", books: ["9/37", "1", "6/37", "3/37"], standing: ["3/74", "3/37", "1/2"], amounts: ["6/37", "12/37", "43/37"], passes: [true, false, false, false] },
        ],
        totals: ["132/37", "4", "24/37", "108/37"], slack: "1",
        stamps: &[("a", "A", "17/37"), ("b", "A", "17/37"), ("d", "B", "1/2"), ("e", "C", "3/74")],
        door: ["54/37", "27/74", "-20/37", "2"], capacity: "5", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w10() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["80/37", "2", "12/37", "68/37"], standing: ["–", "–", "–"], amounts: ["12/37", "24/37", "86/37"], passes: [true, true, false, false] },
            Person { who: "B", books: ["43/37", "1", "6/37", "1"], standing: ["–", "–", "–"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, false, false] },
            Person { who: "C", books: ["5/37", "1", "6/37", "-1/37"], standing: ["–", "–", "–"], amounts: ["6/37", "12/37", "43/37"], passes: [false, false, false, false] },
        ],
        totals: ["128/37", "4", "24/37", "104/37"], slack: "1",
        stamps: &[],
        door: ["–", "–", "–", "–"], capacity: "5", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w11() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["160/37", "2", "12/37", "4"], standing: ["1", "2", "1"], amounts: ["12/37", "24/37", "86/37"], passes: [true, true, true, true] },
            Person { who: "B", books: ["43/37", "1", "6/37", "1"], standing: ["1/2", "1", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
            Person { who: "C", books: ["80/37", "1", "6/37", "2"], standing: ["1", "2", "1"], amounts: ["6/37", "12/37", "43/37"], passes: [true, true, true, true] },
        ],
        totals: ["283/37", "4", "24/37", "7"], slack: "1",
        stamps: &[("a", "A", "1"), ("b", "A", "1"), ("d", "B", "1/2"), ("e", "C", "1")],
        door: ["7/2", "7/8", "3/2", "2"], capacity: "5", policy: "1/2",
        next_price: "3/37",
    }
}

#[rustfmt::skip]
fn table_w12() -> Numbers {
    Numbers {
        people: vec![
            Person { who: "A", books: ["2", "2", "240/703", "1166/703"], standing: ["583/1406", "583/703", "1"], amounts: ["240/703", "480/703", "943/703"], passes: [true, true, true, true] },
            Person { who: "B", books: ["1/2", "1", "120/703", "463/1406"], standing: ["463/2812", "463/1406", "1"], amounts: ["120/703", "240/703", "943/1406"], passes: [true, true, true, false] },
            Person { who: "C", books: ["240/703", "1", "120/703", "120/703"], standing: ["60/703", "120/703", "1"], amounts: ["120/703", "240/703", "943/1406"], passes: [true, true, true, false] },
        ],
        totals: ["3995/1406", "4", "480/703", "3035/1406"], slack: "0",
        stamps: &[("a", "A", "583/1406"), ("b", "B", "463/2812"), ("e", "C", "60/703"), ("m", "A", "583/1406")],
        door: ["3035/2812", "3035/11248", "223/2812", "1"], capacity: "4", policy: "1/4",
        next_price: "90/703",
    }
}
