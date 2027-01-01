//! Pure declaration and support changes (´ex:pncase:empty´).
use super::*;
use assessment::{q, test};

pub(super) fn set_price(c: &mut Causes, n: &str) {
    c.present.wall.number = fraction(n);
    supplied(c).number = fraction(n);
}

fn new_domain(c: &mut Causes) {
    c.standing_rules.masses[1].domain = key(5, "Y");
    c.standing_rules.weights.push(Named {
        name: key(5, "Y"),
        value: ratio("1", &c.frame.current),
    });
}

pub(super) fn wall_metric(r: &mut Representation) {
    r.metric = Metric::Wall;
    r.limit.quantity = Quantity::Ratio;
}

pub(super) fn change(c: &mut Causes, id: &str) {
    match id {
        "B" => {}
        "V1" => c.controller.next_numeraire.number = fraction("2"),
        "V2" => c.present.capacity.number = fraction("0"),
        "V3" => declarations::announce(c, "1/2", Quantity::Ratio),
        "V4" => declarations::announce(c, "3/37", Quantity::Ratio),
        "V5" => c.present.policy.number = fraction("3/37"),
        "V6" => c.present.price = PriceForm::RecoverFromProduct,
        "V7" => wall_metric(&mut c.present.representation),
        "V8" => wall_metric(&mut c.controller.next_representation),
        "V9" => {
            change(c, "V7");
            change(c, "V8");
        }
        "V10" => {
            change(c, "V6");
            change(c, "V9");
        }
        "V11" => {
            c.present.numeraire.number = fraction("2");
            supplied(c).number = fraction("6/37");
        }
        "V12" => set_price(c, "60/703"),
        "V13" => c.frame.interpretation = key(7, "?"),
        "V14" => c.standing_rules.identity = key(7, "!"),
        "V15" => new_domain(c),
        "V24" => fields::unit(c, "coin"),
        "V28" => {
            new_domain(c);
            c.standing_rules.families.reverse();
            c.standing_rules.coordinates.reverse();
            c.standing_rules.masses.reverse();
            c.standing_rules.weights.reverse();
            c.controller.rules.reverse();
            c.standing_rules.thresholds.reverse();
        }
        "V25" => fields::exchange_dates(c),
        "I+" => c.frame.interpretation = key(7, "II"),
        _ => panic!("unknown caller edit: {id}"),
    }
}

pub(super) fn change_record(r: &mut Record, id: &str) {
    match id {
        "V27" => {
            r.causes.0.standing_rules.families.reverse();
            r.causes.0.standing_rules.coordinates.reverse();
        }
        "V29" => r.causes.0.standing_rules.weights.reverse(),
        "V16" => r.causes.0.controller.rules.reverse(),
        "V17" => r.causes.0.standing_rules.thresholds.reverse(),
        "V18" => r.causes.0.standing_rules.masses.reverse(),
        "V19" => r.aids = Aids(Some(vec![vec![255, 0]])),
        "V20" => r.attempts[0].support = exact(ratio("0", &r.causes.0.frame.current)),
        "V21" => range(r, "0", "2"),
        "V22" => range(r, "-1", "1"),
        "V23" => range(r, "0", "3/2"),
        _ => panic!("unknown evidence edit: {id}"),
    }
}
pub(super) fn range(r: &mut Record, low: &str, high: &str) {
    let Support::Range(b) = &mut r.attempts[0].support else {
        panic!("range required")
    };
    b.lower = fraction(low);
    b.upper = fraction(high);
}
pub(super) fn variant(id: &str) -> (Causes, Record) {
    let mut c = base();
    if matches!(id, "V27" | "V28" | "V29") {
        let mut caller = base();
        if id != "V27" {
            new_domain(&mut caller);
        }
        let mut copy = record(&caller);
        if id == "V28" {
            change(&mut c, id);
        } else {
            c = caller;
            change_record(&mut copy, id);
        }
        return (c, copy);
    }
    if matches!(id, "V16" | "V17" | "V18" | "V19" | "V20" | "V21" | "V22" | "V23") {
        let mut r = record(&c);
        change_record(&mut r, id);
        return (c, r);
    }
    change(&mut c, id);
    let r = record(&c);
    (c, r)
}

// N26: x = 10^1230. Form the operands in decimal without an arithmetic
// route (´alg:pnfirst:hold´). 37(3x+13)−3(37x+160)=1. The input has
// 4092 denominator bits, both bounds 4096 and the residual 4097.
pub(super) fn wide_wall() -> String {
    format!("3{}13/37{}160", "0".repeat(1228), "0".repeat(1227))
}

pub(super) fn brackets() -> (String, String) {
    // 19(3x+13)=57x+247, 21(3x+13)=63x+273 and 20(37x+160)=740x+3200.
    let zeros = "0".repeat(1227);
    let tail = "0".repeat(1226);
    (format!("57{zeros}247/740{tail}3200"), format!("63{zeros}273/740{tail}3200"))
}

const SOUND: &[&str] = &[
    "B", "V1", "V2", "V3", "V4", "V5", "V6", "V7", "V8", "V9", "V10", "V11", "V12", "V13", "V14", "V15", "V16", "V17", "V18",
    "V19", "V20", "V21", "V22", "V23", "V24", "V25", "V27", "V28", "V29", "I+",
];

/// Claim: Every sound delivery survives direct replay with the same ledger and schedule.
/// Evidence: The record that crosses the boundary is the producer's own (´alg:pnfirst:finish´).
/// ´claim:pnfirst:cases-handoff´
/// ´test:unit:cases-handoff´
#[test]
fn cases_handoff() {
    let mut trials = Runs::default();
    for &id in SOUND {
        trials.row(&format!("{id} replay"), || {
            let (c, _) = variant(id);
            let answer = evaluate::run(&c, AMPLE);
            let Evaluation::Delivered {
                assessment,
                schedule,
                record: output,
            } = answer.result
            else {
                panic!("expected delivery for replay")
            };
            let checked = check::run(&c, &output, AMPLE);
            let Conclusion::Valid {
                ledger,
                standing,
                schedule: recovered,
            } = checked.result.conclusion
            else {
                panic!("delivered record did not verify")
            };
            assert!(standing.is_empty(), "unexpected standing");
            assert_eq!(*ledger, assessment.ledger);
            assert_eq!(recovered, schedule);
        });
    }
    trials.finish();
}

/// Claim: Empty standing survives changed subjects, representation and certified selection.
/// Evidence: Fresh base and replay rows have the same empty answer with the stated witnesses (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-sound´
/// ´test:unit:cases-sound´
#[test]
fn cases_sound() {
    let mut trials = Runs::default();
    for &id in SOUND {
        let (c, r) = variant(id);
        pair(&mut trials, id, &c, &r, delivered(), delivered());
    }
    let mut c = base();
    set_price(&mut c, &wide_wall());
    let stopped = expect("present.wall", None, Why::HoldSize);
    pair(&mut trials, "N26", &c, &record(&c), stopped, delivered());
    let mut next = base();
    next.controller.next_numeraire.number = wide_denominator();
    let fail = expect("controller.next_numeraire", None, Why::HoldSize);
    matched(&mut trials, "N27", &next, fail);
    // At w = 125·2⁴⁰⁸⁹ the lower edge 475·2⁴⁰⁸⁷ has 4096 bits and the upper one 525·2⁴⁰⁸⁷ has 4097. The test of the lower
    // edge is paid before the upper one is formed (´alg:pnwidth:show´).
    let wall = base::multiple(125, 4089);
    set_price(&mut c, &wall);
    c.present.policy.number = fraction(&wall);
    matched(&mut trials, "SecondEdge", &c, stopped);
    trials.row("SecondEdge shown", || {
        let findings = check::run(&c, &record(&c), AMPLE).result.findings;
        let lower = q(&base::doubled("475", 4087));
        let paid = test(None, lower, Relation::LessEqual, q("3/37"), false);
        assert_eq!(findings.last().expect("Delivery").evidence, [paid]);
    });
    trials.finish();
}

/// Claim: Display values do not bind the record.
/// Evidence: Each altered display disagrees with the recovered schedule, or ledger (´tab:pnfirst:controls´).
/// ´claim:pnfirst:cases-display´
/// ´test:unit:cases-display´
#[test]
fn cases_display() {
    let c = base();
    let r = record(&c);
    let mut runs = Runs::default();
    // Only the two display fields represented in this portion can be compared.
    for (id, field, changed, expected) in [("Y1", "Schedule.wall", "1/10", "3/37"), ("Y2", "Ledger.gross", "1", "0")] {
        runs.row(&format!("{id} Evaluate"), || {
            verify_eval(&c, delivered(), &evaluate::run(&c, AMPLE));
        });
        runs.row(&format!("{id} Check {field}"), || {
            let answer = check::run(&c, &r, AMPLE);
            verify_check(&c, &r, delivered(), &answer);
            let Conclusion::Valid {
                ledger,
                standing,
                schedule,
            } = answer.result.conclusion
            else {
                panic!("expected valid B")
            };
            assert!(standing.is_empty(), "unexpected standing");
            let Evaluation::Delivered {
                mut assessment,
                schedule: mut advertised,
                record: emitted,
            } = evaluate::run(&c, AMPLE).result
            else {
                panic!("expected delivery")
            };
            assert_eq!(*emitted, r);
            assert_eq!(*advertised, *schedule);
            assert_eq!(assessment.ledger, *ledger);
            let (display, recovered) = if id == "Y1" {
                (&mut advertised.wall, &schedule.wall)
            } else {
                (&mut assessment.ledger.total.gross, &ledger.total.gross)
            };
            assert_eq!(display, recovered);
            display.number = fraction(changed);
            assert_ne!(display, recovered, "accepting a changed display");
            assert_eq!(recovered.number, fraction(expected));
            assert_eq!(
                (*advertised != *schedule, assessment.ledger != *ledger),
                (id == "Y1", id == "Y2")
            );
        });
    }
    runs.finish();
}
