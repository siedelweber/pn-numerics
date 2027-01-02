//! Ten epochs in a row (´verif:pnset:ten´). Each calls its own boundary Today, so what was Next becomes Today behind it.
use super::*;
use assessment::{amount, point};
use history::AMPLE;
use inputs::{actor, s, t};
use whole::op;

/// The first epoch, in which A registers.
fn single() -> Causes {
    let mut c = history::example("Start");
    c.entering.current.truncate(1);
    c.entering.gross = vec![inputs::gross("A", "1")];
    c.frame.anchors.retain(|anchor| anchor.actor == actor("A"));
    c.present.numeraire.number = fraction("1/10");
    c.present.wall = q("3/5");
    supplied(&mut c).number = fraction("3/50");
    c.present.capacity = count("10000");
    c.present.policy = q("1");
    c.controller.next_numeraire.number = fraction("1/10");
    let form = declared::wall("0", "1/1000", "1/1000");
    declared::declare(&mut c.present.representation, &form);
    declared::declare(&mut c.controller.next_representation, &form);
    c
}

/// Both answers to one epoch. Width zero leaves nothing free, so Evaluate has to write the record by hand.
fn settled(c: &Causes) -> (Ledger, Schedule) {
    let made = evaluate::run(c, AMPLE).result;
    let Evaluation::Delivered {
        assessment,
        schedule,
        record: own,
    } = made
    else {
        panic!("{made:?}")
    };
    assert_eq!(*own, record(c));
    let judgment = check::run(c, &own, AMPLE).result;
    let Conclusion::Valid {
        ledger,
        standing,
        schedule: terms,
    } = judgment.conclusion
    else {
        panic!("{:?}", judgment.findings.last())
    };
    assert_eq!((&assessment.ledger, &schedule), (&*ledger, &terms));
    let unit = name("U");
    let [person] = ledger.authors.as_slice() else {
        panic!("{ledger:?}")
    };
    let books = &person.columns;
    assert_eq!((&person.actor, &books.count), (&actor("A"), &count("1")));
    assert_eq!(
        (&books.debit, &books.balance),
        (&amount(&unit, "3/50"), &amount(&unit, "47/50"))
    );
    let AfterSolvency::Judged(gates) = &assessment.admission else {
        panic!("{assessment:?}")
    };
    let rate = Standing {
        actor: actor("A"),
        reduced: point("47/5"),
        full: assessment::full(&unit, "47/50"),
    };
    assert_eq!(standing, [rate]);
    assert_eq!(gates.solution.standing, standing);
    assert_eq!(gates.solution.width, point("0"));
    // One stamp in the first epoch and none behind it.
    let (sum, mean, room) = if c.entering.current.is_empty() {
        ("0", None, "0")
    } else {
        ("47/5", Some(point("47/5")), "42/5")
    };
    let shown = (&gates.stamp_sum, &gates.mean, &gates.headroom);
    assert_eq!(shown, (&point(sum), &mean, &point(room)));
    (*ledger, *terms)
}

/// Carries on what Check has recovered, with the date of the new epoch.
fn carry(c: &mut Causes, ledger: &Ledger, terms: &Schedule) {
    for mut act in std::mem::take(&mut c.entering.current) {
        act.completion = Completion::Complete(history::old());
        c.entering.prior.push(act);
    }
    let books = &ledger.authors[0].columns;
    c.entering.prior_amounts = vec![PriorAmounts {
        actor: actor("A"),
        gross: books.gross.clone(),
        debit: books.debit.clone(),
    }];
    let today = |value: &Value| Value {
        boundary: t(),
        vintage: t(),
        ..value.clone()
    };
    c.present.numeraire = today(&terms.numeraire);
    c.present.wall = today(&terms.wall);
    c.present.policy = today(&terms.policy);
    *supplied(c) = today(&terms.price);
}

/// Claim: Both live declarations apply at the next boundary (´verif:pnset:ten´).
/// Evidence: Published admits 96 but excludes 95 and selects the floor at eight.
/// ´claim:pnset:declared-chains´
/// ´test:unit:declared-chains´
#[test]
fn declared_chains() {
    #[rustfmt::skip]
    let chains = [
        ("OldCaps", ["1/100", "1/10"],
            ["59/100", "29/50", "57/100", "14/25", "11/20", "27/50", "53/100", "13/25", "51/100", "1/2"],
            [590, 580, 570, 560, 550, 540, 530, 520, 510, 500]),
        ("Published", ["1/10", "1/4"],
            ["1/2", "2/5", "3/10", "9/40", "27/160", "507/4000", "381/4000", "3/37", "41/500", "41/500"],
            [500, 400, 300, 225, 169, 127, 96, 82, 82, 82]),
    ];
    let mut runs = Runs::default();
    for (id, [absolute, relative], ideals, indices) in chains {
        runs.row(id, || {
            let mut c = single();
            caps(&mut c, absolute, relative, "1/20");
            for (ideal, index) in ideals.into_iter().zip(indices) {
                let (ledger, terms) = settled(&c);
                let wall = op(&index.to_string(), '/', "1000");
                let price = op(&wall, '/', "10");
                assert_eq!([&terms.wall.number.0, &terms.price.number.0], [&wall, &price]);
                // Only a hold has the old wall for its ideal, and keeps its date.
                let (branch, day) = match ideal {
                    "41/500" => ("hold", t()),
                    "3/37" => ("floor", s()),
                    _ => ("cap", s()),
                };
                assert_eq!(terms.branch, name(branch));
                let asked = base::value(Quantity::Ratio, ideal, &s(), &day);
                assert_eq!(terms.ideal, Ideal::Rational(asked));
                carry(&mut c, &ledger, &terms);
            }
        });
    }
    runs.finish();
}
