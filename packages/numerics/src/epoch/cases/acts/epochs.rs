//! Independent numeric and charge controls (´ex:pnacts:two´), (´ex:pnacts:withdraw´).
use super::*;
use history_books::{epoch_input, verify_record};

// From c on A and B write in turn.
fn writer(i: usize) -> Key {
    actor(["A", "B"][i % 2])
}
fn every() -> Causes {
    let mut c = now();
    c.present.capacity = count("18");
    c.entering.completed = vec![gross("A", "387/74"), gross("B", "360/37")];
    c.entering.current.truncate(2);
    for (i, id) in ('c'..='r').enumerate() {
        let (f, ends, names, _) = FAMILIES[i + 1];
        // Nobody is reached: the Opinion ends at an Item, T of the Reference at a Content and T of the Invitation at PN.
        let ends = match id {
            'c' => "I",
            'd' => "PA R",
            'e' => "C PN",
            _ => ends,
        };
        let mut a = row(&id.to_string(), f, ends, values(names));
        a.author = writer(i);
        a.source = writer(i);
        c.entering.current.push(a);
    }
    c
}

pub(in crate::epoch::cases) fn expected(id: &str) -> Vec<Cell> {
    let mut v = match id {
        "Two" => cells::two().1,
        "First" => with_c("Invitation", "1 1", "A"),
        _ => roots(),
    };
    if id == "Cancel" {
        v.push(cell("cd", "Invitation", "0 0", "B"));
    }
    if id == "Every" {
        for (i, letter) in ('c'..='r').enumerate() {
            let (f, _, names, _) = FAMILIES[i + 1];
            let mut own = cell(&letter.to_string(), f, values(names), "B");
            own.author = writer(i);
            own.recipient = writer(i);
            v.push(own);
        }
    }
    v
}

/// Claim: Distinct paths stamp once and survive both recoveries (´verif:pnacts:two´), (´ex:pnacts:withdraw´).
/// Evidence: A binding capacity, an idle anchor and an unheld Profile change different public findings.
/// ´claim:pnacts:act-epochs´
/// ´test:unit:act-epochs´
#[test]
fn act_epochs() {
    let mut first = now();
    first.present.capacity = count("4");
    first.entering.completed[1] = gross("B", "80/37");
    let mut runs = Runs::default();
    for (id, c, left) in [
        ("First", first, "49/100 1/2"),
        ("Cancel", cells::cancel(), ""),
        ("Two", cells::two().0, "69/100 7/10"),
        ("Every", every(), ""),
    ] {
        runs.row(id, || {
            epoch_input(id, &c);
            let mut hand = record(&c);
            if !left.is_empty() {
                hand.attempts[0].mc = write::range("7", "8");
                hand.image = Image::ZeroAnchor(vec![rows::zero_row("A", left), rows::zero_row("B", "1")]);
            }
            verify_record(id, &c, &hand, !left.is_empty());
        });
    }
    runs.finish();
}

fn use_at(c: Causes, op: Operation) -> Usage {
    if op == Evaluate {
        let (u, f) = history::spend(op, c, AMPLE, true);
        assert_eq!(f.unwrap().predicate, "edition");
        u
    } else {
        let original = if c.entering.prior.is_empty() { now() } else { carried(now()) };
        let mut r = record(&original);
        r.math.bytes.push(b'?');
        r.causes = c;
        let reply = check::run(&original, &r, AMPLE);
        assert!(matches!(reply.result.conclusion,Conclusion::NotEstablished(ref f) if f.predicate=="edition"));
        reply.receipt.usage
    }
}
/// Claim: Each input pays for every field before edition refusal (´tab:pnfirst:charges´), (´verif:pnacts:rows´).
/// Evidence: A single extra triple isolates position, while relevance isolates the five fields of a contextual entry.
/// ´claim:pnacts:act-prices´
/// ´test:unit:act-prices´
#[test]
fn act_prices() {
    for half in [Evaluate, Check] {
        for (id, read, work, owned) in [
            ("Leg", 51, 3, 3),
            ("Invitation", 489, 28, 41),
            ("Prior", 489, 28, 41),
            ("Relevance", 92, 5, 12),
        ] {
            let mut with = now();
            if id != "Relevance" {
                with.entering.current[2].contextual.clear();
            }
            if id == "Leg" {
                // The charge example uses both bytes of PA, unlike the anchored node A.
                with.entering.current[2].incidence = vec![Incidence {
                    role: key(6, "T"),
                    endpoint: key(2, "PA"),
                    position: 1,
                }];
            }
            if id == "Prior" {
                with = carried(with);
            }
            let mut without = with.clone();
            match id {
                "Prior" => {
                    without.entering.prior.pop();
                }
                "Invitation" => {
                    without.entering.current.pop();
                }
                "Relevance" => without.entering.current[2].contextual.clear(),
                _ => without.entering.current[2].incidence.clear(),
            }
            let a = use_at(without, half);
            let b = use_at(with, half);
            assert_eq!((b.read - a.read, b.work - a.work), (read, work), "{id} {half:?}");
            assert!(b.storage > a.storage + owned, "{id} {half:?}");
        }
    }
}
