//! Exact intermediates (´conv:pnset:cost´).
use super::*;
use crate::epoch::arithmetic::questions::gain::ROOM;
use crate::epoch::reason::Reason;
use fence::{opened, too_large};
use history::AMPLE;

/// The declaration of `LongProduct`, whose first product does not fit. Y stands before X, and the Key of X comes first.
pub(super) fn product(p: &mut StandingRules) {
    let scale = base::power(2100);
    let (least, rest) = (format!("1/{scale}"), format!("{}/{scale}", shift(&scale, -1)));
    weights(p, &[("X", &least)]);
    shares(p, "Opinion", &[("Y", &rest), ("X", &least)]);
}

/// Both calls stop at the same calculation, Evaluate without any answer and Check in this part. Nothing names a person or a
/// column.
fn stops(c: &Causes, part: Part, place: Place, step: &'static str, k: &str) {
    let witness = Box::new(Witness {
        within: None,
        shown: Shown::Calculation {
            step,
            column: None,
            term: Some(domain(k)),
        },
    });
    let made = evaluate::run(c, AMPLE);
    assert_eq!(
        made.result,
        Evaluation::Stopped {
            fault: Fault {
                witness: Some(witness.clone()),
                ..too_large(&made.receipt, place)
            },
            findings: vec![],
        }
    );

    let reply = check::run(c, &record(c), AMPLE);
    let fault = too_large(&reply.receipt, place);
    assert_eq!(reply.result.conclusion, Conclusion::NotEstablished { fault });
    let evidence = if part == Part::Declarations {
        verdict::declaration_evidence(c)
    } else {
        vec![]
    };
    let last = Finding {
        place,
        state: FindingState::Unresolved,
        reason: Some(Reason::SIZE),
        ..replay::closed(part, "", Some(Detail::Refusal(witness)), evidence)
    };
    assert_eq!(reply.result.findings.last(), Some(&last));
}

/// Claim: A column belongs to a result, and the step and domain identify the failed calculation (´tab:pnfirst:stops´).
/// Evidence: The Keys decide the order, and the shares stand the other way round. In Common neither product fits, though the
/// factor itself fits.
/// ´claim:pnset:declared-size´
/// ´test:unit:declared-size´
#[test]
fn declared_size() {
    let decimal = format!("1{}", "0".repeat(632));
    let first = format!("1/{decimal}");
    let second = format!("1/{}", shift(&decimal, 1));
    let mut runs = Runs::default();
    runs.row("LongSum", || {
        let mut c = row();
        let p = &mut c.standing_rules;
        shares(p, "Opinion", &[("Z", "1/2"), ("Y", &second), ("X", &first)]);
        stops(&c, Part::Declarations, at(OPINION, None), "add", "Y");
    });
    runs.row("LongProduct", || {
        let mut c = row();
        product(&mut c.standing_rules);
        stops(&c, Part::Allocation, at(SHARES, Some(2)), "multiply", "X");
    });
    runs.row("LongTerms", || {
        let mut c = row();
        let p = &mut c.standing_rules;
        weights(p, &[("X", &first), ("Y", &second)]);
        shares(p, "Opinion", &[("Y", "1/2"), ("X", "1/2")]);
        stops(&c, Part::Allocation, at(SHARES, Some(1)), "add", "Y");
    });
    runs.row("Common", || {
        let mut c = row();
        product(&mut c.standing_rules);
        let least = c.standing_rules.weights[0].value.number.clone();
        c.standing_rules.weights[1].value.number = least.clone();
        let half = fraction("1/2");
        let made = evaluate::request::factors(&mut opened(Evaluate, ROOM, ROOM), &c).unwrap();
        assert_eq!(made, (half.clone(), vec![least.clone(), half.clone()]));
        let read = check::probe::factors(&mut opened(Check, ROOM, ROOM), &c).unwrap();
        let rows = vec![(name("Opinion"), least), (name("Registration"), half.clone())];
        assert_eq!(read, (half, rows));
    });
    runs.finish();
}
