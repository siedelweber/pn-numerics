//! Registrations and the independent record edits (´tab:pnfirst:input´).
use super::*;

pub(super) fn t() -> Key {
    key(0, "0")
}
pub(super) fn s() -> Key {
    key(0, "1")
}
pub(super) fn actor(name: &str) -> Key {
    key(1, name)
}
pub(super) fn act(name: &str) -> Key {
    key(3, name)
}
pub(super) fn profile(name: &str) -> Key {
    key(2, name)
}
pub(super) fn name(n: &str) -> Key {
    key(7, n)
}
fn amount(unit: &str, n: &str) -> Value {
    base::value(Quantity::Amount(name(unit)), n, &t(), &t())
}
pub(super) fn gross(a: &str, n: &str) -> Completed {
    Completed {
        actor: actor(a),
        amount: amount("U", n),
    }
}
fn anchor(a: &str, p: &str, id: &str) -> Anchor {
    Anchor {
        actor: actor(a),
        profile: profile(p),
        registration: act(id),
    }
}
pub(super) fn leg(p: &str, position: u32) -> Incidence {
    Incidence {
        role: key(6, "Binary"),
        endpoint: profile(p),
        position,
    }
}
pub(super) fn registration(id: &str, a: &str, p: &str) -> Act {
    Act {
        identity: act(id),
        author: actor(a),
        family: name("Registration"),
        source: actor(a),
        target: profile(p),
        incidence: vec![leg(p, 0)],
        mandatory: vec![],
        contextual: vec![],
        act_references: vec![],
        profile_references: vec![],
        completion: Completion::Complete(t()),
    }
}
pub(super) fn note(n: &str, x: &str) -> Named {
    Named {
        name: name(n),
        value: ratio(x, &t()),
    }
}
fn settlement() -> Settlement {
    Settlement {
        item: key(4, "i"),
        accept: act("x"),
        ratify: act("y"),
        buyer: actor("A"),
        seller: actor("B"),
        boundary: t(),
    }
}
fn previous() -> PriorAmounts {
    PriorAmounts {
        actor: actor("A"),
        gross: amount("U", "1"),
        debit: amount("U", "1"),
    }
}

fn actors(c: &mut Causes, names: &[&str]) {
    for (i, &a) in names.iter().enumerate() {
        c.frame.anchors[i].actor = actor(a);
        c.entering.completed[i].actor = actor(a);
        c.entering.current[i].author = actor(a);
        c.entering.current[i].source = actor(a);
    }
}
fn unit(c: &mut Causes) {
    c.frame.unit = name("V");
    c.present.representation.unit = name("V");
    c.controller.next_representation.unit = name("V");
    supplied(c).quantity = Quantity::AmountPerAct(name("V"));
    for v in [
        &mut c.present.numeraire,
        &mut c.present.representation.limit,
        &mut c.controller.next_numeraire,
        &mut c.controller.next_representation.limit,
    ] {
        v.quantity = Quantity::AmountPerAct(name("V"));
    }
    for row in &mut c.entering.completed {
        row.amount.quantity = Quantity::Amount(name("V"));
    }
}
fn range(r: &mut Record, lo: &str, hi: &str) {
    sound::range(r, lo, hi);
}

pub(super) fn input(id: &str) -> (Causes, Record) {
    if id == "B" {
        let c = base();
        return (c.clone(), record(&c));
    }
    let before = input(parent(id));
    let (mut c, mut r) = before.clone();
    edit(id, &mut c);
    edit(id, &mut r.causes);
    sides(id, &mut c, &mut r);
    // Without its edit a row would silently repeat its base.
    assert!((&c, &r) != (&before.0, &before.1), "{id} has no edit");
    (c, r)
}

fn profiles(c: &mut Causes, names: &[&str]) {
    for (i, &p) in names.iter().enumerate() {
        c.frame.anchors[i].profile = profile(p);
        c.entering.current[i].target = profile(p);
        c.entering.current[i].incidence[0].endpoint = profile(p);
    }
}
pub(super) fn identities(c: &mut Causes, names: &[&str]) {
    for (i, &id) in names.iter().enumerate() {
        c.frame.anchors[i].registration = act(id);
        c.entering.current[i].identity = act(id);
    }
}
fn parent(id: &str) -> &'static str {
    match id {
        "R" | "A4" | "A5" => "B",
        "B" => unreachable!(),
        "W10" | "W11" => "W9",
        "X27" | "X28" => "W12",
        "W12" | "W9" | "S13" | "V12" | "V19" | "W1" | "W5" => "V3",
        "V18" | "X21" => "V5",
        "P2" | "P3" | "P4" | "P5" | "P6" | "P7" | "P8" | "P9" | "A10" | "J7" | "A6" => "P1",
        "J8" => "J7",
        "J17" => "P7",
        "S17" => "S16",
        "N12" | "X25" => "N11",
        "C6" => "N1",
        "C7" | "C8" => "N8",
        "D39" | "D43" | "D44" | "X20" => "V20",
        "U2" | "U9" | "U10" => "U1",
        "A2" => "A1",
        "W3" | "W2" => "W1",
        "X23" => "N4",
        "X24" => "V6",
        "A12" | "J6" => "A9",
        "J4" | "J5" | "J11" => "A10",
        "S4" | "S5" | "S15" => "V1",
        "S11" => "S1",
        "S12" => "S4",
        _ => opinion_inputs::parent(id),
    }
}
fn edit(id: &str, c: &mut Causes) {
    match id {
        "R" => {
            c.entering.current.push(registration("a", "A", "PA"));
            c.entering.current.push(registration("b", "B", "PB"));
            c.frame.anchors.push(anchor("A", "PA", "a"));
            c.frame.anchors.push(anchor("B", "PB", "b"));
            c.entering.completed.push(gross("A", "80/37"));
            c.entering.completed.push(gross("B", "40/37"));
        }
        "V1" => {
            drop(c.entering.current.remove(1));
            drop(c.frame.anchors.remove(1));
            drop(c.entering.completed.remove(1));
        }
        "V2" => {
            drop(c.entering.current.remove(0));
            drop(c.frame.anchors.remove(0));
            drop(c.entering.completed.remove(0));
        }
        "V3" => {
            c.entering.current.push(registration("c", "C", "PC"));
            c.frame.anchors.push(anchor("C", "PC", "c"));
            c.entering.completed.push(gross("C", "6/37"));
        }
        "V4" => {
            c.entering.completed[0].amount.number = fraction("40/37");
            c.entering.completed[1].amount.number = fraction("80/37");
        }
        "V5" => {
            c.entering.completed[0].amount.number = fraction("43/74");
            c.entering.completed[1].amount.number = fraction("43/74");
        }
        "V6" => {
            c.entering.completed[1].amount.number = fraction("6/37");
        }
        "V7" => {
            c.entering.completed[0].amount.number = fraction("114/37");
        }
        "V8" => {
            c.entering.completed[1].amount.number = fraction("10/37");
        }
        "V13" => {
            actors(c, &["B", "A"]);
        }
        "V14" => {
            identities(c, &["b", "a"]);
        }
        "V15" => {
            profiles(c, &["PB", "PA"]);
        }
        "V16" => {
            c.frame.anchors[0] = anchor("A", "PB", "b");
            c.frame.anchors[1] = anchor("B", "PA", "a");
            c.entering.current[0].author = key(1, "B");
            c.entering.current[0].source = key(1, "B");
            c.entering.current[1].author = key(1, "A");
            c.entering.current[1].source = key(1, "A");
        }
        "V18" => {
            identities(c, &["A", "B"]);
            profiles(c, &["A", "B"]);
        }
        "V19" => {
            actors(c, &["C", "A", "B"]);
            c.entering.current.rotate_left(1);
        }
        "V20" => {
            unit(c);
            c.entering.completed[0].amount.number = fraction("80");
            c.entering.completed[1].amount.number = fraction("40");
            c.present.numeraire.number = fraction("37");
            supplied(c).number = fraction("3");
            c.controller.next_numeraire.number = fraction("37");
        }
        _ => edit_from_v21(id, c),
    }
}

fn edit_from_v21(id: &str, c: &mut Causes) {
    match id {
        "V21" => {
            unit(c);
            c.entering.completed[0].amount.number = fraction("800");
            c.entering.completed[1].amount.number = fraction("400");
            c.present.numeraire.number = fraction("370");
            supplied(c).number = fraction("30");
            c.controller.next_numeraire.number = fraction("370");
        }
        "V22" => {
            c.controller.next_numeraire.number = fraction("37");
        }
        "V23" => {
            c.present.numeraire.number = fraction("2");
            supplied(c).number = fraction("6/37");
            c.entering.completed[0].amount.number = fraction("160/37");
            c.entering.completed[1].amount.number = fraction("80/37");
        }
        "V24" | "P6" => {
            c.present.capacity.number = fraction("2");
        }
        "V25" => {
            declarations::announce(c, "3/37", Quantity::Ratio);
        }
        "V27" => {
            unit(c);
        }
        "V28" => {
            c.entering.completed[0].amount.number = fraction("40/37");
        }
        "D25" => {
            c.entering.current[0].profile_references = vec![profile("PZ")];
        }
        "W1" => {
            c.entering.current.push(registration("e", "B", "PB"));
            c.entering.current[3].act_references = vec![act("a"), act("b"), act("c")];
            c.entering.current[3].profile_references = vec![profile("PA"), profile("PB"), profile("PC")];
            c.present.numeraire.number = fraction("2");
            supplied(c).number = fraction("6/37");
            c.controller.next_numeraire.number = fraction("3");
            c.present.policy.number = fraction("4/5");
            c.present.capacity.number = fraction("5");
            c.entering.completed[0].amount.number = fraction("43/37");
            c.entering.completed[1].amount.number = fraction("234/37");
            c.entering.completed[2].amount.number = fraction("12/37");
            c.entering.current.rotate_right(1);
            c.frame.anchors.rotate_left(1);
            c.entering.completed.rotate_right(1);
        }
        "W4" => {
            c.entering.current[0].act_references = vec![act("b")];
            c.entering.current[1].act_references = vec![act("a")];
        }
        "P1" => {
            c.entering.current.push(registration("c", "A", "PA"));
            c.entering.current[2].act_references = vec![act("a")];
        }
        "P2" => {
            c.entering.completed[0].amount.number = fraction("117/37");
        }
        "P3" => {
            c.entering.current[2].act_references = vec![];
        }
        "P4" => {
            c.frame.anchors[0].registration = act("c");
        }
        "P7" => {
            c.entering.completed[0].amount.number = fraction("4/37");
        }
        _ => edit_from_p8(id, c),
    }
}
fn edit_from_p8(id: &str, c: &mut Causes) {
    match id {
        "P8" => {
            c.entering.current[2].target = key(2, "PB");
            c.entering.current[2].incidence[0].endpoint = key(2, "PB");
        }
        "A10" => {
            c.entering.current[2].act_references = vec![act("a"), act("b")];
            c.entering.current[2].profile_references = vec![profile("PA"), profile("PB")];
        }
        "J7" => {
            c.entering.completed[0].amount.number = fraction("43/37");
            c.present.policy.number = fraction("7/10");
        }
        "J8" => {
            c.present.policy.number = fraction("2/3");
        }
        "J17" => {
            c.entering.completed.reverse();
        }
        "N1" => {
            c.entering.completed[0].amount.number = fraction("2/37");
        }
        "N2" => {
            c.entering.completed[1].amount.number = fraction("2/37");
        }
        "N3" => {
            c.entering.completed[0].amount.number = fraction("0");
        }
        "N4" => {
            c.present.capacity.number = fraction("1");
        }
        "N5" | "C8" => {
            c.present.policy.number = fraction("1/20");
        }
        "N6" => {
            c.entering.completed[0].amount.number = fraction("3/37");
        }
        "N7" => {
            c.entering.completed[1].amount.number = fraction("4/37");
        }
        "N8" => {
            c.entering.completed[0].amount.number = fraction("4/37");
            c.entering.completed[1].amount.number = fraction("4/37");
        }
        "N9" => {
            c.entering.completed[0].amount.number = fraction("6/37");
            c.entering.completed[1].amount.number = fraction("6/37");
        }
        "N10" => {
            declarations::announce(c, "1/20", Quantity::Ratio);
        }
        "N11" => {
            c.entering.completed[1].amount.number = fraction("3/37");
        }
        _ => edit_from_n12(id, c),
    }
}

fn edit_from_n12(id: &str, c: &mut Causes) {
    match id {
        "N12" => {
            c.entering.completed[0].amount.number = fraction("3/37");
            c.entering.completed[1].amount.number = fraction("80/37");
        }
        "C6" | "C7" => {
            c.present.capacity.number = fraction("1");
            c.present.policy.number = fraction("1/20");
        }
        "W6" => {
            actors(c, &["B", "AB"]);
            c.entering.completed = vec![gross("B", "2/37"), gross("AB", "1/37")];
        }
        "D01" => {
            c.entering.current[0].incidence[0].endpoint = key(2, "PB");
        }
        "D02" => {
            c.entering.current[1].target = key(2, "PA");
        }
        "D03" => {
            c.entering.current[0].target = key(2, "PB");
            c.entering.current[0].incidence[0].endpoint = key(2, "PB");
        }
        "D04" => {
            c.entering.current[1].source = key(1, "A");
        }
        "D05" => {
            c.entering.current[0].author = key(1, "B");
        }
        "D06" => {
            c.entering.current[1].incidence[0].position = 1;
        }
        "D07" => {
            c.entering.current[0].incidence[0].role = key(6, "Other");
        }
        "D08" => {
            c.entering.current[1].incidence[0].endpoint = key(1, "B");
        }
        "D09" => {
            c.entering.current[0].incidence[0].role = key(7, "Binary");
        }
        "D10" => {
            c.entering.current[1].incidence[0].role = key(9, "Binary");
        }
        "D11" => {
            c.entering.current[0].completion = Completion::Complete(s());
        }
        _ => edit_from_d12(id, c),
    }
}
fn edit_from_d12(id: &str, c: &mut Causes) {
    match id {
        "D12" => {
            c.entering.current[1].completion = Completion::Incomplete(vec![key(6, "Binary")]);
        }
        "D13" => {
            c.entering.current[1].mandatory.push(note("polarity", "1"));
        }
        "D14" => {
            c.entering.current[0].mandatory.push(note("Other", "0"));
        }
        "D15" => {
            c.entering.current[0].family = key(7, "Other");
        }
        "D16" => {
            c.entering.current[1].target = key(1, "B");
        }
        "D17" => {
            c.entering.current[0].identity = key(1, "a");
        }
        "D18" => {
            c.entering.current[1].author = key(2, "B");
        }
        "D19" => {
            c.entering.current[0].incidence.push(leg("PA", 1));
        }
        "D20" => {
            c.entering.current[0].incidence.push(leg("PA", 0));
        }
        "D21" => {
            c.frame.anchors[0].registration = act("b");
            c.frame.anchors[1].registration = act("a");
        }
        "D22" => {
            c.frame.anchors[0].profile = profile("PB");
            c.frame.anchors[1].profile = profile("PA");
        }
        "D23" => {
            c.frame.anchors[0].registration = act("z");
        }
        "D24" => {
            c.entering.current[1].act_references = vec![act("z")];
        }
        "D26" => {
            c.frame.anchors[1].registration = act("a");
        }
        "D27" => {
            c.frame.anchors[0].profile = profile("PZ");
        }
        "D28" => {
            drop(c.frame.anchors.remove(1));
        }
        _ => edit_from_d29(id, c),
    }
}

fn edit_from_d29(id: &str, c: &mut Causes) {
    match id {
        "D29" => {
            c.frame.anchors.push(anchor("A", "PA", "a"));
        }
        "D30" => {
            c.frame.anchors[0].registration = key(2, "a");
        }
        "D31" => {
            c.frame.anchors[1].profile = key(3, "PB");
        }
        "D32" => {
            c.entering.current.push(c.entering.current[0].clone());
        }
        "D33" => {
            drop(c.entering.current.remove(1));
        }
        "D34" => {
            drop(c.entering.completed.remove(0));
        }
        "D35" => {
            c.entering.completed.push(gross("C", "0"));
        }
        "D36" => {
            c.entering.completed.push(gross("B", "40/37"));
        }
        "D37" => {
            c.entering.completed[1].amount.number = fraction("-1/37");
        }
        "D38" => {
            c.entering.completed[0].amount.number = fraction("160/74");
        }
        "D39" => {
            c.entering.completed[1].amount.quantity = Quantity::Amount(name("U"));
        }
        "D40" => {
            c.entering.completed[0].amount.boundary = s();
        }
        "D41" => {
            c.entering.completed[1].amount.vintage = s();
        }
        "D42" => {
            c.entering.completed[0].amount.quantity = Quantity::Ratio;
        }
        "D43" => {
            supplied(c).number = fraction("3/37");
        }
        "D44" => {
            c.controller.next_numeraire.quantity = Quantity::AmountPerAct(name("U"));
        }
        _ => edit_from_d45(id, c),
    }
}
fn edit_from_d45(id: &str, c: &mut Causes) {
    match id {
        "D45" => {
            c.entering.current[1].incidence[0].endpoint = key(2, "PA");
        }
        "D46" => {
            c.entering.current[0].incidence[0].endpoint = key(2, "PB");
            c.entering.current[0].incidence.push(leg("PA", 1));
        }
        "J9" => {
            c.entering.current[0].act_references = vec![act("b")];
            c.entering.current[1].act_references = vec![act("z")];
        }
        "J10" => {
            c.entering.current[0].act_references = vec![act("z")];
            c.entering.current[1].act_references = vec![act("a")];
        }
        "J12" => {
            c.entering.current[0].incidence.clear();
        }
        "J18" => {
            c.entering.current[0].incidence.push(leg("PB", 0));
        }
        "U1" => {
            c.entering.current.push(registration("c", "A", "PB"));
            c.entering.current[2].family = key(7, "Opinion");
            c.entering.current[2].mandatory.push(note("polarity", "1"));
            c.entering.current[2].mandatory.push(note("reaction", "1"));
            c.entering.current[2].act_references = vec![act("a"), act("b")];
            c.entering.current[2].profile_references = vec![profile("PA"), profile("PB")];
        }
        "U9" => {
            c.entering.current[2].target = actor("B");
        }
        "U10" => {
            c.entering.current[2].incidence[0].endpoint = actor("A");
        }
        "U2" => {
            c.entering.current[2].mandatory.truncate(1);
        }
        "U3" => {
            c.entering.current[0].family = key(7, "Other");
            c.entering.current[0].target = key(4, "i");
        }
        "U4" => {
            c.entering.prior.push(registration("z", "A", "PA"));
        }
        "U5" => {
            c.entering.prior_amounts.push(previous());
        }
        "U6" => {
            c.entering.persistent_settlements.push(settlement());
        }
        "U7" => {
            c.entering.new_settlements.push(settlement());
        }
        "U8" => {
            c.frame.overrides.push(note("w", "1"));
        }
        "A1" => {
            c.frame.anchors.push(anchor("C", "PC", "a"));
        }
        "A2" => {
            c.entering.completed.push(gross("C", "0"));
        }
        _ => edit_from_a3(id, c),
    }
}

fn edit_from_a3(id: &str, c: &mut Causes) {
    match id {
        "A3" => {
            c.frame.anchors[1].profile = profile("PA");
            c.entering.current[1].target = key(2, "PA");
            c.entering.current[1].incidence[0].endpoint = key(2, "PA");
        }
        "A4" => {
            c.entering.completed.push(gross("A", "0"));
        }
        "A5" => {
            c.frame.anchors.push(anchor("A", "PA", "a"));
        }
        "A6" => {
            c.entering.current[2].act_references = vec![act("a"), act("b"), act("a")];
        }
        "A7" => {
            c.entering.current[0].contextual.push(note("note", "1"));
            c.entering.current[0].contextual.push(note("memo", "1"));
            c.entering.current[0].contextual.push(note("note", "2"));
        }
        "A8" => {
            c.entering.current[0].contextual.push(note("polarity", "1"));
        }
        "A9" => {
            c.entering.current[0].contextual.push(note("note", "2"));
        }
        "A11" => {
            c.entering.current[0].profile_references = vec![profile("PA"), profile("PB"), profile("PA")];
        }
        "A13" => {
            c.entering.current[0].contextual.push(note("note", "02"));
        }
        "W3" => {
            c.entering.current[0].act_references = vec![act("a"), act("b"), act("z")];
        }
        "W5" => {
            c.frame.anchors[2].profile = profile("PA");
            c.entering.current[2].target = key(2, "PA");
            c.entering.current[2].incidence[0].endpoint = key(2, "PA");
        }
        "X22" => {
            c.entering.current[0].act_references = vec![act("b"), act("z")];
        }
        "J6" => {
            c.entering.current[1].contextual.push(note("note", "2"));
        }
        "C1" => {
            c.entering.current[0].incidence[0].role = key(9, "Binary");
            c.entering.current[1].author = key(2, "B");
        }
        "J13" => {
            c.entering.current[0].incidence[0].role = key(9, "Binary");
        }
        "C2" => {
            c.entering.current[0].incidence[0].role = key(9, "Binary");
            c.entering.current.push(c.entering.current[1].clone());
        }
        _ => edit_from_c3(id, c),
    }
}
fn edit_from_c3(id: &str, c: &mut Causes) {
    match id {
        "C3" => {
            c.entering.completed[0].amount.number = oversized();
            c.entering.completed[1].amount.vintage = s();
        }
        "J14" => {
            c.entering.completed[0].amount.number = oversized();
        }
        "C4" => {
            c.entering.completed[0].amount.number = oversized();
            c.entering.completed[0].amount.vintage = s();
        }
        "C5" => {
            c.entering.completed[0].amount.number = oversized();
            drop(c.frame.anchors.remove(1));
        }
        "C9" => {
            c.present.numeraire.number = wide_denominator();
            c.entering.current[1].incidence[0].position = 1;
        }
        "C11" => {
            c.present.numeraire.number = wide_denominator();
        }
        "C10" => {
            c.standing.margin.number = fraction("3/2");
            c.entering.current[1].incidence[0].position = 1;
        }
        "S1" => {
            c.entering.completed[0].amount.number = fraction("1");
            c.entering.completed[1].amount.number = fraction(large::S1_FB);
        }
        "S2" => {
            c.entering.completed[0].amount.number = fraction(large::S2_FA);
            c.entering.completed[1].amount.number = fraction(large::S2_FB);
        }
        "S3" => {
            c.entering.completed[0].amount.number = fraction(large::S3_FA);
            c.present.policy.number = fraction(large::S3_D);
        }
        "S4" => {
            c.present.numeraire.number = fraction(large::S4_U);
            supplied(c).number = fraction(large::S4_P);
            c.entering.completed[0].amount.number = fraction(large::S4_F);
            c.present.policy.number = fraction(large::S4_D);
        }
        "S5" => {
            c.present.numeraire.number = fraction(large::S5_U);
            supplied(c).number = fraction(large::S5_P);
            c.entering.completed[0].amount.number = fraction(large::S5_F);
            c.present.policy.number = fraction("3/37");
        }
        "S6" => {
            c.present.numeraire.number = fraction(large::S6_U);
            supplied(c).number = fraction(large::S6_P);
            c.entering.completed[0].amount.number = fraction(large::S5_F);
            c.entering.completed[1].amount.number = fraction(large::S6_FB);
            c.present.policy.number = fraction("3/37");
        }
        "S7" => {
            c.entering.completed[0].amount.number = fraction(large::S1_FB);
            c.entering.completed[1].amount.number = fraction("0");
        }
        "S8" => {
            c.entering.completed[0].amount.number = fraction("0");
            c.entering.completed[1].amount.number = fraction(large::S1_FB);
        }
        _ => edit_from_s9(id, c),
    }
}

fn edit_from_s9(id: &str, c: &mut Causes) {
    match id {
        "S9" => {
            c.present.numeraire.number = fraction(large::S9_U);
            supplied(c).number = fraction(large::S9_P);
            c.entering.completed[0].amount.number = fraction(large::S9_FA);
            c.entering.completed[1].amount.number = fraction(large::S9_FB);
            c.present.policy.number = fraction("3/37");
        }
        "S10" => {
            c.entering.completed[0].amount.number = fraction("40/37");
            c.present.policy.number = fraction(large::S10_D);
        }
        "S11" => {
            c.present.capacity.number = fraction("1");
        }
        "S12" => {
            c.controller.next_numeraire.number = wide_denominator();
        }
        "S16" => {
            c.present.numeraire.number = fraction("111/4");
            supplied(c).number = fraction("9/4");
            // The row of B comes first, but the key of A does.
            c.entering.completed = vec![gross("B", large::S16_FB), gross("A", large::S16_FA)];
        }
        "S17" => c.entering.completed[1].amount.number = fraction(large::S17_FA),
        _ => edit_from_c12(id, c),
    }
}

fn edit_from_c12(id: &str, c: &mut Causes) {
    match id {
        "C12" | "C13" => {
            let mut extra = c.standing.coordinates[0].clone();
            extra.family = name("Registration");
            c.standing.coordinates.push(extra);
            if id == "C12" {
                let mut rule = c.standing.thresholds[2].clone();
                rule.name = name("zz");
                c.standing.thresholds.push(rule);
            } else {
                c.present.representation.endpoint = Relation::Less;
            }
        }
        "D48" => drop(c.standing.masses.remove(0)),
        "C14" => {
            drop(c.entering.completed.remove(0));
            drop(c.frame.anchors.remove(1));
        }
        "C15" => {
            c.entering.current[1].act_references = vec![act("z")];
            c.entering.completed.push(gross("C", "0"));
        }
        "D47" => c.frame.anchors[1].profile = profile("PA"),
        "U11" | "U12" => {
            let tag = if id == "U11" { 1 } else { 9 };
            c.entering.current[1].completion = Completion::Incomplete(vec![key(tag, "Binary")]);
        }
        "S13" => {
            for (id, person, p) in [("d", "D", "PD"), ("e", "E", "PE")] {
                c.entering.current.push(registration(id, person, p));
                c.frame.anchors.push(anchor(person, p, id));
            }
            c.entering.completed = ["A", "B", "C", "D", "E"].map(|a| gross(a, "13/12")).to_vec();
            c.present.capacity.number = fraction("5");
            c.present.wall.number = fraction("1/12");
            supplied(c).number = fraction("1/12");
            c.present.policy.number = fraction(large::S13_D);
        }
        "S14" => {
            c.present.numeraire.number = fraction(large::S5_U);
            supplied(c).number = fraction(large::S5_P);
            c.entering.completed = vec![gross("A", large::S5_P), gross("B", large::S5_F)];
            c.present.policy.number = fraction("3/37");
        }
        "S15" => {
            c.entering.current.push(registration("c", "A", "PA"));
            c.entering.current[1].act_references = vec![act("a")];
            c.present.numeraire.number = fraction(large::S15_U);
            supplied(c).number = fraction(large::S15_P);
            c.entering.completed[0].amount.number = fraction(large::S15_F);
            c.present.policy.number = fraction("3/37");
        }
        "A14" => repeat_polarity(c),
        "W9" => {
            identities(c, &["b", "d", "e"]);
            c.entering.current.push(registration("a", "A", "PA"));
            c.entering.current[3].act_references = vec![act("b")];
            c.entering.current[..3].rotate_right(1);
            c.frame.anchors.rotate_left(1);
            c.entering.completed = vec![gross("C", "9/37"), gross("A", "80/37"), gross("B", "43/37")];
            c.present.capacity.number = fraction("5");
            c.present.numeraire.number = fraction("2");
            c.present.price = PriceForm::RecoverFromProduct;
        }
        "W10" => c.entering.completed[0].amount.number = fraction("5/37"),
        "W11" => {
            c.entering.completed[0].amount.number = fraction("80/37");
            c.entering.completed[1].amount.number = fraction("160/37");
        }
        "W12" => {
            identities(c, &["m", "b", "e"]);
            c.entering.current.push(registration("a", "A", "PA"));
            c.entering.current[3].act_references = vec![act("m")];
            c.entering.current[3].contextual.push(note("note", "2"));
            c.entering.current[..3].rotate_right(1);
            c.frame.anchors.rotate_left(1);
            c.entering.completed = vec![gross("B", "1/2"), gross("C", "240/703"), gross("A", "2")];
            c.present.numeraire.number = fraction("2");
            c.present.wall.number = fraction("60/703");
            supplied(c).number = fraction("120/703");
            c.present.policy.number = fraction("1/4");
            c.controller.next_numeraire.number = fraction("3/2");
        }
        "C16" => {
            c.frame.anchors.push(anchor("C", "PC", "a"));
            drop(c.entering.completed.remove(0));
        }
        "U13" => {
            c.entering.current[0].family = key(9, "Registration");
            c.entering.current[0].source = profile("PA");
        }
        _ => opinion_inputs::edit(id, c),
    }
}

fn repeat_polarity(c: &mut Causes) {
    c.entering.current[0].mandatory = vec![note("polarity", "1"), note("polarity", "1")];
}

fn sides(id: &str, c: &mut Causes, r: &mut Record) {
    match id {
        "V9" => {
            c.entering.current.reverse();
        }
        "V10" => {
            r.causes.entering.completed.reverse();
        }
        "V11" => {
            c.frame.anchors.reverse();
        }
        "V12" => {
            c.entering.current.rotate_right(1);
            c.frame.anchors.rotate_left(1);
            c.entering.completed.reverse();
        }
        "V17" => {
            r.causes.frame.anchors.reverse();
            r.causes.entering.current.reverse();
            c.entering.completed.reverse();
        }
        "V29" => range(r, "0", "1"),
        "V26" => {
            range(r, "0", "2");
        }
        "W1" => {
            r.causes.entering.current[0].act_references = vec![act("c"), act("a"), act("b")];
            r.causes.entering.current[0].profile_references = vec![profile("PC"), profile("PA"), profile("PB")];
        }
        "P5" => {
            r.causes.entering.current.reverse();
        }
        "P9" => {
            drop(r.causes.entering.current.remove(2));
        }
        "A10" => {
            r.causes.entering.current[2].act_references = vec![act("b"), act("a")];
            r.causes.entering.current[2].profile_references = vec![profile("PB"), profile("PA")];
        }
        "X1" => {
            r.causes.entering.completed[0].amount.number = fraction("40/37");
            r.causes.entering.completed[1].amount.number = fraction("80/37");
        }
        "X2" => {
            r.causes.frame.anchors[0].registration = act("b");
            r.causes.frame.anchors[1].registration = act("a");
        }
        "X3" => {
            r.causes.frame.anchors[0].profile = profile("PB");
            r.causes.frame.anchors[1].profile = profile("PA");
        }
        "X4" => {
            r.causes.entering.current[0].author = key(1, "B");
            r.causes.entering.current[1].author = key(1, "A");
        }
        "X5" => {
            r.causes.entering.current[0].source = key(1, "B");
            r.causes.entering.current[1].source = key(1, "A");
        }
        _ => sides_from_x6(id, c, r),
    }
}

fn sides_from_x6(id: &str, c: &mut Causes, r: &mut Record) {
    match id {
        "X6" => {
            r.causes.entering.current[0].target = key(2, "PB");
            r.causes.entering.current[1].target = key(2, "PA");
        }
        "X7" => {
            r.causes.entering.current[0].incidence[0].endpoint = key(2, "PB");
            r.causes.entering.current[1].incidence[0].endpoint = key(2, "PA");
        }
        "X8" => {
            r.causes.entering.current[0].incidence[0].role = key(6, "Other");
        }
        "X9" => {
            r.causes.entering.current[1].incidence[0].position = 1;
        }
        "X10" => {
            r.causes.entering.current[1].act_references = vec![act("z")];
        }
        "X11" => {
            r.causes.entering.current[0].profile_references = vec![profile("PB")];
        }
        "X12" => {
            r.causes.entering.current[0].completion = Completion::Complete(s());
        }
        "X27" | "X28" => {
            // From e,m,b,a to a,b,e,m.
            r.causes.entering.current.reverse();
            r.causes.entering.current.swap(2, 3);
            if id == "X27" {
                r.causes.entering.current[0].contextual[0].value.number = fraction("1");
            }
        }
        "X29" => repeat_polarity(&mut r.causes),
        "X26" => r.causes.entering.current.push(registration("z", "A", "PA")),
        "X13" => {
            r.causes.entering.current.push(r.causes.entering.current[0].clone());
        }
        "X14" => {
            drop(r.causes.entering.completed.remove(1));
        }
        "X15" => {
            r.causes.entering.current[1].contextual.push(note("note", "1"));
        }
        "X16" => {
            r.causes.entering.current[0].mandatory.push(note("polarity", "0"));
        }
        "X17" => {
            c.entering.completed[0].amount.number = fraction("40/37");
            c.entering.completed[1].amount.number = fraction("80/37");
        }
        "X18" => {
            c.entering.current[1].incidence[0].endpoint = key(2, "PA");
        }
        "X19" => {
            c.entering.current.push(c.entering.current[0].clone());
        }
        "X20" => {
            r.causes.entering.completed[1].amount.quantity = Quantity::Amount(name("U"));
        }
        "X21" => {
            r.causes.frame.anchors[0] = anchor("A", "PB", "b");
            r.causes.frame.anchors[1] = anchor("B", "PA", "a");
        }
        "X22" => {
            r.causes.entering.current[0].act_references = vec![act("z"), act("b")];
        }
        _ => sides_from_x23(id, c, r),
    }
}
fn sides_from_x23(id: &str, c: &mut Causes, r: &mut Record) {
    match id {
        "X23" => {
            r.attempts.clear();
        }
        "X24" => {
            range(r, "1", "2");
        }
        "X25" => {
            r.causes.entering.current[0].author = key(1, "B");
            r.causes.entering.current[1].author = key(1, "A");
        }
        "A12" => {
            r.causes.entering.current[0].contextual[0].value.number = fraction("1");
        }
        "J1" => {
            r.causes.entering.current[0].author = key(1, "B");
        }
        "J2" => {
            r.causes.entering.current[0].identity = key(3, "z");
        }
        "J3" => {
            r.causes.entering.current[1].family = key(7, "Opinion");
        }
        "J4" => {
            r.causes.entering.current[2].act_references = vec![act("b")];
        }
        "J5" => {
            r.causes.entering.current[2].profile_references = vec![profile("PB"), profile("PZ")];
        }
        "J6" => {
            r.causes.entering.current[1].contextual[0].value.number = fraction("1");
        }
        "J11" => {
            r.causes.entering.current[2].act_references = vec![act("b"), act("a"), act("b")];
        }
        "W2" => {
            r.causes.entering.current[0].profile_references = vec![profile("PA"), profile("PB"), profile("PD")];
        }
        "W7" => {
            r.causes.entering.current.reverse();
            r.causes.entering.current[0].incidence[0].position = 1;
        }
        "W8" => {
            r.causes.entering.completed.reverse();
            r.causes.entering.completed[0].amount.number = fraction("1");
        }
        _ => opinion_inputs::sides(id, c, r),
    }
}

pub(super) fn indexed(i: usize, mode: &str) -> (Causes, Record) {
    let source = match i {
        16 | 17 => "W1",
        21 => "D13",
        24 => "U8",
        25 => "U4",
        26 => "U5",
        27 => "U6",
        28 => "U7",
        29..=32 => "H11",
        _ => "R",
    };
    let (mut c, mut r) = input(source);
    if matches!(i, 18..=20 | 23) {
        c.entering.current[1].contextual.push(note("note", "2"));
    }
    if i < 29 {
        r = record(&c);
    }
    if mode.starts_with("copy") {
        if (24..=28).contains(&i) {
            r.causes = c.clone();
            c = input("R").0;
        } else {
            change(i, mode, &mut r.causes);
        }
    } else {
        change(i, mode, &mut c);
        if i >= 29 {
            change(i, mode, &mut r.causes);
        } else {
            r.causes = c.clone();
        }
    }
    (c, r)
}
fn change(i: usize, mode: &str, c: &mut Causes) {
    let entering = &mut c.entering;
    if (24..=28).contains(&i) {
        forms(i, mode, c);
        return;
    }
    let (first, rest) = entering.current.split_first_mut().unwrap();
    let second = &mut rest[0];
    let completed = &mut entering.completed[1];
    match i {
        22 | 23 | 32 => {
            let v = if i == 22 {
                &mut completed.amount
            } else if i == 32 {
                &mut rest[2].mandatory[1].value
            } else {
                &mut second.contextual[0].value
            };
            match mode {
                "quantity" | "copy quantity" => v.quantity = Quantity::Count,
                "use" | "copy use" => v.boundary = s(),
                "vintage" | "copy vintage" => v.vintage = s(),
                "spelling" => v.number = fraction("2/2"),
                "size" => v.number = oversized(),
                "copy number" => v.number = fraction("1"),
                _ => unreachable!(),
            }
        }

        _ => {
            let anchor = &mut c.frame.anchors[1];
            let k = match i {
                1 => &mut anchor.actor,
                2 => &mut anchor.profile,
                3 => &mut anchor.registration,
                4 => &mut completed.actor,
                5 => {
                    let Quantity::Amount(u) = &mut completed.amount.quantity else {
                        unreachable!()
                    };
                    u
                }
                6 => &mut completed.amount.boundary,
                7 => &mut completed.amount.vintage,
                8 => &mut second.identity,
                9 => &mut second.author,
                10 => &mut second.family,
                11 => &mut second.source,
                12 => &mut second.target,
                13 => &mut second.incidence[0].role,
                14 => &mut second.incidence[0].endpoint,
                15 => {
                    let Completion::Complete(at) = &mut second.completion else {
                        unreachable!()
                    };
                    at
                }
                16 => &mut first.act_references[2],
                17 => &mut first.profile_references[2],
                18 => &mut second.contextual[0].name,
                19 => &mut second.contextual[0].value.boundary,
                20 => &mut second.contextual[0].value.vintage,
                21 => &mut second.mandatory[0].name,
                29 => &mut rest[2].mandatory[1].name,
                30 => &mut rest[2].mandatory[1].value.boundary,
                31 => &mut rest[2].mandatory[1].value.vintage,
                _ => unreachable!(),
            };
            match mode {
                "copy" => *k = key(k.tag, "x"),
                "unknown" => k.tag = 9,
                _ => k.tag = 8,
            }
        }
    }
}

fn forms(i: usize, mode: &str, c: &mut Causes) {
    let e = &mut c.entering;
    let tag = if mode == "unknown" { 9 } else { 8 };
    macro_rules! row {
        ($items:expr,$field:ident) => {
            if mode == "duplicate" {
                $items.push($items[0].clone());
            } else {
                $items[0].$field.tag = tag;
            }
        };
    }
    match i {
        24 => row!(c.frame.overrides, name),
        25 => row!(e.prior, identity),
        26 => row!(e.prior_amounts, actor),
        27 => row!(e.persistent_settlements, item),
        28 => row!(e.new_settlements, item),
        _ => unreachable!(),
    }
}
