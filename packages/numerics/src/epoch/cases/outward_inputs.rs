//! Actor, Profile and act keys are independent (´dec:pnfirst:order´).
use super::*;
use inputs::{act, actor, actors, anchor, gross, profile, profiles, registration};
use opinion_inputs::{NEIGHBOR, SMALL, member, opinion, order};

pub(super) fn parent(id: &str) -> &'static str {
    match id {
        _ if whole::epoch(id) == Some("Chain") => "V3",
        _ if whole::epoch(id).is_some() || write::terms(id).is_some() => "Q1",
        "Q2" | "Q5" | "Q9" | "Q31" | "H-P9" | "H-P10" | "H-P22" | "Straddle" | "SettledStraddle" | "HalfEmission"
        | "TrialFirst" | "BigFull" => "Q1",
        "LargeUnit" | "BigWall" => "Straddle",
        "One" => "V3",
        "Lower" | "Upper" | "Beyond" | "Fit" | "Halves" | "Full" | "Announced" => "One",
        "Policy" => "S9",
        "TrialRoot" | "WideSupport" | "NoAttempt" => "TrialFirst",
        "RootFirst" | "SilentRoot" => "Q11",
        "Q8" | "Q24" => "Q2",
        "Q6" | "Q11" | "Q19" | "Q20" | "Q21" | "Q22" | "Q23" | "Q30" | "Q10-Zero" => "Q10",
        "Q13" | "Q14" | "Q15" | "Q16" | "Q18" => "Q12",
        "Q17" | "Q39" => "Q16",
        "Q33" => "Q14",
        "Q38" => "Q15",
        "Q26" => "Q19",
        "Q27" => "Q20",
        "Q28" => "Q6",
        "Q29" => "Q21",
        "Q34" | "H-P16" => "F29",
        "Q35" | "Q37" | "H-P14" => "F27",
        "Q36" => "S14",
        _ => "R",
    }
}

fn gross_of(c: &mut Causes, who: &str, n: &str) {
    c.entering
        .completed
        .iter_mut()
        .find(|f| f.actor == actor(who))
        .unwrap()
        .amount
        .number = fraction(n);
}

fn extra(c: &mut Causes, id: &str, who: &str, p: &str, n: &str) {
    c.entering.current.push(registration(id, who, p));
    c.frame.anchors.push(anchor(who, p, id));
    c.entering.completed.push(gross(who, n));
}

fn first_and_second(c: &mut Causes, a: &str, b: &str) {
    gross_of(c, "A", a);
    gross_of(c, "B", b);
}

fn reverse_maps(c: &mut Causes) {
    c.entering.current.reverse();
    c.frame.anchors.reverse();
    c.entering.completed.reverse();
    let row = member(c, "c");
    row.mandatory.reverse();
    row.act_references.reverse();
    row.profile_references.reverse();
}

pub(super) fn sides(id: &str, r: &mut Record) {
    let [lower, upper] = write::support(id);
    sound::range(r, lower, upper);
    r.image = whole::image(id);
    let c = &mut r.causes;
    match id {
        _ if declared::own(id) => r.attempts[0].mc = write::fresh(id, Operation::Evaluate).expect("an open hull"),
        "Twice" => evidence::repeat(r),
        "Q8" => reverse_maps(c),
        "Q22" => {
            order(c, &["b", "c", "d", "a"]);
            member(c, "c").mandatory[1].value.number = fraction("1");
        }
        "H-P22" => member(c, "c").mandatory[1].value.number = fraction("0"),
        "H-P10" | "Q30" | "NoAttempt" => r.attempts.clear(),
        "Q31" => {
            order(c, &["a", "b", "c"]);
            c.entering.completed.reverse();
            c.frame.anchors.reverse();
            member(c, "c").mandatory.reverse();
        }
        _ => {}
    }
}

/// A row with the numbers of `write::terms`, whose Representations may be declared anew.
fn delivery(id: &str, [wall, price, u, next, policy, _]: [&str; 6], c: &mut Causes) {
    if id == "DownToGrid" {
        c.entering.completed.reverse();
    }
    if id == "WallFloorCoin" {
        // Everything is exchanged, but A still stands first in F.
        actors(c, &["B", "A"]);
        profiles(c, &["PB", "PA"]);
        writer(c, "c", "B");
        target(c, "c", "PA");
        c.entering.completed.reverse();
    }
    let data = write_books::numbers(id);
    first_and_second(c, data.people[0].books[0], data.people[1].books[0]);
    c.present.wall.number = fraction(wall);
    supplied(c).number = fraction(price);
    c.present.numeraire.number = fraction(u);
    c.controller.next_numeraire.number = fraction(next);
    c.present.policy.number = fraction(data.policy);
    if !policy.is_empty() {
        declarations::announce(c, policy, Quantity::Ratio);
    }
    if id.starts_with("Metric") {
        sound::wall_metric(&mut c.controller.next_representation);
    }
    if let Some((.., [now, later])) = declared::find(id) {
        declared::declare(&mut c.present.representation, now);
        declared::declare(&mut c.controller.next_representation, later);
    }
    if id.starts_with("WallFloor") {
        c.present.price = PriceForm::RecoverFromProduct;
    }
}

pub(super) fn edit(id: &str, c: &mut Causes) {
    if let Some(terms) = write::terms(id) {
        return delivery(id, terms, c);
    }
    if whole::epoch(id).is_some() {
        return whole::edit(id, c);
    }
    match id {
        "Q1" => opinion(c, "c", "A", "PB", "1", "1"),
        "Q2" => reverse_maps(c),
        "Q3" => {
            extra(c, "c", "C", "PC", "40/37");
            extra(c, "d", "D", "PD", "77/37");
            opinion(c, "e", "A", "PB", "1/2", "1");
            opinion(c, "f", "A", "PC", "1", "1/3");
            opinion(c, "g", "B", "PC", "1", "1");
            opinion(c, "h", "A", "PD", "-1", "1");
            first_and_second(c, "160/37", "80/37");
            c.present.capacity.number = fraction("8");
            c.entering.current.reverse();
            c.entering.completed.reverse();
            c.frame.anchors.swap(0, 1);
            c.frame.anchors.swap(2, 3);
        }
        "Q4" => {
            opinion(c, "c", "A", "PB", "1", "1");
            opinion(c, "d", "A", "PB", "1", "0");
            opinion(c, "e", "A", "PB", "-1", "1");
            member(c, "d").act_references = vec![act("a")];
            member(c, "e").act_references = vec![act("a"), act("b"), act("c")];
            gross_of(c, "A", "160/37");
            c.present.capacity.number = fraction("5");
            order(c, &["e", "d", "b", "a", "c"]);
            c.entering.completed.reverse();
        }
        "Q5" => gross_of(c, "A", "6/37"),
        "Q6" | "Q13" | "HalfEmission" | "SilentRoot" => gross_of(c, "A", "9/37"),
        "Q7" => {
            opinion(c, "c", "B", "PA", "1/2", "1/3");
            gross_of(c, "B", "6/37");
            c.entering.completed.reverse();
        }
        "Q8" => first_and_second(c, "9/37", "9/74"),
        "Q9" => gross_of(c, "B", "3/37"),
        "Q10" => {
            opinion(c, "c", "A", "PB", "1", "0");
            opinion(c, "d", "A", "PB", "0", "1");
            order(c, &["d", "b", "a", "c"]);
            c.frame.anchors.reverse();
        }
        "Q11" => {
            order(c, &["b", "a", "d", "c"]);
            member(c, "d").mandatory[1].value.number = fraction("1/100");
        }
        "Q31" => {
            profiles(c, &["PB", "PA"]);
            let row = member(c, "c");
            row.target = profile("PA");
            row.incidence[0].endpoint = profile("PA");
            row.profile_references.reverse();
            row.mandatory[0].value.number = fraction("1/2");
            c.present.numeraire.number = fraction("2");
            supplied(c).number = fraction("6/37");
            first_and_second(c, "160/37", "80/37");
            order(c, &["b", "c", "a"]);
            c.entering.completed.reverse();
        }
        _ => network(id, c),
    }
}

fn network(id: &str, c: &mut Causes) {
    match id {
        "Q12" => {
            extra(c, "c", "C", "PC", "40/37");
            opinion(c, "d", "A", "PB", "1", "1");
            opinion(c, "e", "B", "PC", "1", "1");
            first_and_second(c, "154/37", "80/37");
            c.present.capacity.number = fraction("5");
        }
        "Q14" => {
            actors(c, &["C", "B", "A"]);
            writer(c, "d", "C");
        }
        "Q15" => {
            writer(c, "e", "C");
            target(c, "e", "PB");
            first_and_second(c, "80/37", "77/37");
            gross_of(c, "C", "228/37");
            c.entering.current.reverse();
            c.entering.completed.rotate_left(1);
            c.frame.anchors.rotate_right(1);
        }
        "Q16" => {
            writer(c, "e", "A");
            first_and_second(c, "120/37", "77/37");
            gross_of(c, "C", "114/37");
            c.entering.current.reverse();
            c.entering.completed.reverse();
            c.frame.anchors.rotate_left(1);
        }
        "Q17" => {
            for x in &mut c.entering.completed {
                exchange(&mut x.actor);
            }
            for a in &mut c.frame.anchors {
                exchange(&mut a.actor);
            }
            for a in &mut c.entering.current {
                exchange(&mut a.author);
                exchange(&mut a.source);
            }
        }
        "Q18" => {
            opinion(c, "f", "C", "PA", "1", "1");
            first_and_second(c, "80/37", "154/37");
            gross_of(c, "C", "228/37");
            c.present.capacity.number = fraction("6");
            c.entering.current.reverse();
            c.entering.completed.swap(0, 1);
            c.frame.anchors.reverse();
        }
        "Q33" => {
            gross_of(c, "B", "154/37");
            gross_of(c, "C", "302/37");
        }
        "Q38" => {
            gross_of(c, "B", "114/37");
            gross_of(c, "C", "154/37");
        }
        "Q39" => gross_of(c, "B", "40/37"),
        _ => competing(id, c),
    }
}

fn exchange(k: &mut Key) {
    if *k == actor("B") {
        *k = actor("C");
    } else if *k == actor("C") {
        *k = actor("B");
    }
}

fn writer(c: &mut Causes, id: &str, who: &str) {
    let a = member(c, id);
    a.author = actor(who);
    a.source = actor(who);
}

fn target(c: &mut Causes, id: &str, p: &str) {
    let a = member(c, id);
    a.target = profile(p);
    a.incidence[0].endpoint = profile(p);
}

fn competing(id: &str, c: &mut Causes) {
    match id {
        "Q19" | "RootFirst" => c.present.capacity.number = fraction("3"),
        "Q20" => c.present.policy.number = fraction("1/20"),
        "Q21" => gross_of(c, "A", "8/37"),
        "Q23" => {
            opinion(c, "e", "B", "PA", SMALL, "0");
            opinion(c, "f", "B", "PA", NEIGHBOR, "0");
            c.present.capacity.number = fraction("6");
            order(c, &["f", "d", "e", "b", "a", "c"]);
            c.entering.completed.reverse();
            c.frame.anchors.reverse();
        }
        "Q24" => {
            let duplicate = member(c, "c").clone();
            c.entering.current.push(duplicate);
        }
        "Q26" | "Q27" | "Q28" | "Q29" => {
            drop(member(c, "d").mandatory.remove(1));
        }
        "Q34" | "Q35" => {
            if id == "Q35" {
                target(c, "c", "PC");
                target(c, "d", "PC");
                c.present.capacity.number = fraction("6");
            } else {
                c.entering.completed.reverse();
            }
            opinion(c, "e", "A", "PB", SMALL, "0");
            opinion(c, "f", "A", "PB", NEIGHBOR, "0");
        }
        "Q36" => {
            gross_of(c, "A", large::Q36_A);
            opinion(c, "c", "A", "PB", SMALL, "0");
            opinion(c, "d", "A", "PB", NEIGHBOR, "0");
        }
        "Q37" => member(c, "b").source = actor("A"),
        _ => verdicts(id, c),
    }
}

fn verdicts(id: &str, c: &mut Causes) {
    match id {
        "Straddle" => {
            first_and_second(c, "252/185", "67/370");
            c.present.policy.number = fraction("3/5");
        }
        "SettledStraddle" => {
            gross_of(c, "B", "8366009/10142625");
            c.present.policy.number = fraction("1");
        }
        "LargeUnit" => {
            c.present.numeraire.number = fraction("37");
            supplied(c).number = fraction("3");
            first_and_second(c, "252/5", "67/10");
        }
        "ThreeHulls" => {
            extra(c, "c", "C", "PC", "231/37");
            opinion(c, "d", "C", "PB", "1", "1");
            opinion(c, "e", "C", "PA", "1", "1");
            opinion(c, "f", "A", "PC", "1", "1");
            first_and_second(c, "80/37", "151/37");
            c.present.capacity.number = fraction("5");
            c.present.policy.number = fraction("1/20");
            c.entering.current.reverse();
            c.entering.completed.rotate_left(1);
        }
        "TrialFirst" => {
            gross_of(c, "B", "363/370");
            c.present.policy.number = fraction("39/40");
            c.present.capacity.number = fraction("2");
        }
        "TrialRoot" => member(c, "c").mandatory[1].value.number = fraction("1/100"),
        // Their numbers are too long to spell out and stand only in `write_books`.
        "BigFull" | "BigWall" => {
            let books = write_books::numbers(id);
            first_and_second(c, books.people[0].books[0], books.people[1].books[0]);
            c.present.wall.number = fraction(assessment::wall(id));
            c.present.policy.number = fraction(books.policy);
            supplied(c).number = fraction(assessment::price(id));
            if id == "BigFull" {
                // At the wall one the numeraire is the price.
                c.present.numeraire.number = fraction(assessment::price(id));
                c.entering.completed.reverse();
            }
        }
        _ => door_books::edit(id, c),
    }
}
