//! Independent caller and replay projections (´tab:pnfirst:controls´).
#![cfg(test)]

use super::account::{Limits, Reply, Usage};
use super::values::*;
use super::{check, evaluate};

mod amounts;
mod anchor;
mod assessment;
mod charges;
mod choice;
mod competing;
mod declarations;
mod evidence;
mod fence;
mod fields;
mod hop;
mod inputs;
mod large;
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
mod priority;
mod reference;
mod registrations;
mod replay;
mod sound;
mod verdict;
mod write;
mod write_books;
mod write_limits;

use super::fixtures as base;
use super::tests::{AMPLE, Runs};
use base::{empty_causes as base, empty_record as record, fraction, key, ratio};
use verdict::{Expect, Why, alternatives, delivered, expect, verify_check, verify_eval};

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
