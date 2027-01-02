//! Independent caller and replay projections (´tab:pnfirst:controls´).
#![cfg(test)]

use super::account::{Limits, Reply, Usage};
use super::values::*;
use super::{check, evaluate};

mod acts;
mod amounts;
mod assessment;
mod charges;
mod choice;
mod competing;
mod cuts;
mod declarations;
mod declared;
mod depth;
mod digits;
mod door;
mod door_books;
mod evidence;
mod fence;
mod fields;
mod history;
mod history_books;
mod hop;
mod inputs;
mod large;
mod lattice;
mod limits;
mod operands;
mod opinion_books;
mod opinion_cells;
mod opinion_evidence;
mod opinion_inputs;
mod opinions;
mod outward;
mod outward_books;
mod outward_cells;
mod outward_inputs;
mod prefix;
mod priority;
mod prove;
mod reference;
mod registrations;
mod replay;
mod rows;
mod settings;
mod sound;
mod spread;
mod trial;
mod verdict;
mod whole;
mod wide;
mod wire;
mod write;
mod write_books;
mod write_limits;

use super::fixtures as base;
use super::tests::{AMPLE, Runs};
use base::{empty_causes as base, empty_record as record, fraction, key, ratio};
use verdict::{Expect, Why, alternatives, delivered, expect, verify_check, verify_eval};

/// The margin of (´def:pncase:profile´), for the older questions that name none.
fn declared_margin() -> Fraction {
    base().standing_rules.margin.number
}

/// The same as Evaluate reads it.
fn earlier_margin() -> super::arithmetic::producer::Number {
    super::arithmetic::producer::Number::paid(
        &declared_margin().0,
        &mut fence::opened(Operation::Evaluate, 1 << 20, 1 << 24),
    )
    .unwrap()
}

/// Change the final two digits where the table needs a neighbour. No carry reaches the prefix.
fn shift(n: &str, by: i32) -> String {
    if n.len() == 1 {
        return (n.parse::<i32>().unwrap() + by).to_string();
    }
    let (start, end) = n.split_at(n.len() - 2);
    format!("{start}{:02}", end.parse::<i32>().unwrap() + by)
}

/// H, M, M−1 and m around the shared component limit (´alg:pnwidth:fits´).
static BOUNDARY: std::sync::LazyLock<[String; 4]> = std::sync::LazyLock::new(|| {
    let high = base::power(4095);
    let limit = base::doubled(&high, 1);
    let (below, odd) = (shift(&limit, -1), shift(&high, -1));
    [high, limit, below, odd]
});

fn exact(v: Value) -> Support {
    Support::Exact(Box::new(v))
}
fn supplied(c: &mut Causes) -> &mut Value {
    let PriceForm::Supplied(p) = &mut c.present.price else {
        panic!("expected supplied price")
    };
    p
}
fn policy(c: &mut Causes) -> &mut Value {
    let NextPolicy::Announced(v) = &mut c.controller.next_policy else {
        panic!("expected announced policy")
    };
    v
}

// 10^1232+1 has 4093 bits (´req:pnfirst:reserve´).
fn wide_denominator() -> Fraction {
    fraction(&format!("1/1{}1", "0".repeat(1231)))
}

// 10^2470 has one byte more than a literal may have (´req:pnfirst:reserve´).
fn oversized() -> Fraction {
    fraction(&format!("1{}", "0".repeat(2470)))
}

fn pair(runs: &mut Runs, id: &str, c: &Causes, r: &Record, eval: Expect, check: Expect) {
    runs.row(&format!("{id} Evaluate"), || {
        verify_eval(c, eval, &evaluate::run(c, AMPLE));
    });
    runs.row(&format!("{id} Check"), || {
        verify_check(c, r, check, &check::run(c, r, AMPLE));
    });
}

fn matched(runs: &mut Runs, id: &str, c: &Causes, answer: Expect) {
    pair(runs, id, c, &record(c), answer, answer);
}
