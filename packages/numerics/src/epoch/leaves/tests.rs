use std::ops::Range;

use super::{Field, at, count, place, rules, walk};
use crate::epoch::{
    account::Account,
    fixtures::{empty_causes, key as tagged, with_grid},
    tests::AMPLE,
    values::{
        Act, Anchor, Completion, Gross, Incidence, Named, NextPolicy, Operation, PriceForm, PriorAmounts, Projection, Settlement,
        Value,
    },
};

pub(in crate::epoch) fn populated(c: &mut super::Causes) {
    let tag = c.frame.current.clone();
    let amount = c.present.wall.clone();
    let named = Named {
        name: tag.clone(),
        value: amount.clone(),
    };
    let leg = Incidence {
        role: tag.clone(),
        endpoint: tag.clone(),
        position: 0,
    };
    let act = Act {
        identity: tag.clone(),
        author: tag.clone(),
        family: tag.clone(),
        source: tag.clone(),
        target: tag.clone(),
        incidence: vec![leg.clone()],
        mandatory: vec![named.clone()],
        contextual: vec![named.clone()],
        act_references: vec![tag.clone()],
        profile_references: vec![tag.clone()],
        completion: Completion::Complete(tag.clone()),
    };
    c.frame.overrides.push(named);
    c.frame.anchors.push(Anchor {
        actor: tagged(3, "frame.anchors actor"),
        profile: tagged(3, "frame.anchors profile"),
        registration: tagged(3, "frame.anchors registration"),
    });
    let input = &mut c.entering;
    input.current.push(act.clone());
    input.current.push(Act {
        incidence: vec![leg.clone(), Incidence { position: 256, ..leg }],
        act_references: vec![tag.clone(), tag.clone()],
        ..act
    });
    // Equal positions in both lists, so only the names given below tell them apart (´tab:pnsecond:pieces´).
    input.prior = input.current.clone();
    // An amount carries its name as its vintage.
    let named_amount = |name: &str| Value {
        vintage: tagged(3, name),
        ..amount.clone()
    };
    for i in 0..2 {
        let own = |field: &str| format!("entering.prior_amounts.{field} {i} 0");
        input.prior_amounts.push(PriorAmounts {
            actor: tagged(3, &own("actor")),
            gross: named_amount(&own("gross")),
            debit: named_amount(&own("debit")),
        });
    }
    input.gross.push(Gross {
        actor: tagged(3, "entering.gross actor"),
        amount: named_amount("entering.gross amount"),
    });
    let settlement = Settlement {
        accept: tagged(3, "a"),
        ratify: tagged(3, "r"),
        item: tagged(4, "i"),
        seller: tagged(1, "s"),
        buyer: tagged(1, "b"),
        boundary: tagged(0, "t"),
    };
    input.persistent_settlements.push(settlement.clone());
    input.new_settlements.push(settlement);
    c.frame.overrides[0].name.bytes = b"frame.overrides".to_vec();
    for (list, rows) in [("prior", &mut input.prior), ("current", &mut input.current)] {
        for (i, a) in rows.iter_mut().enumerate() {
            let own = |field: &str, offset: usize| tagged(3, &format!("entering.{list}.{field} {i} {offset}"));
            a.identity = own("identity", 0);
            a.author = own("author", 0);
            a.family = own("family", 0);
            a.source = own("source", 0);
            a.target = own("target", 0);
            a.completion = Completion::Complete(own("completion", 0));
            for (j, leg) in a.incidence.iter_mut().enumerate() {
                leg.role = own("incidence.role", j);
                leg.endpoint = own("incidence.endpoint", j);
            }
            for (coordinates, name) in [(&mut a.mandatory, "mandatory"), (&mut a.contextual, "contextual")] {
                coordinates[0].name = own(name, 0);
                coordinates[0].value.vintage = own(name, 0);
            }
            for (j, name) in a.act_references.iter_mut().enumerate() {
                *name = own("act_references", j);
            }
            a.profile_references[0] = own("profile_references", 0);
        }
    }
}

// The labels on the data are independent of the leaf declaration.
fn check_name(leaf: &super::Leaf<'_>) {
    if let Field::Override(row) = leaf.field {
        assert_eq!(leaf.place.row, Some(0));
        assert_eq!(leaf.inner, None);
        assert_eq!(row.name.bytes, leaf.place.field.as_bytes());
        return;
    }
    let (word, key) = match leaf.field {
        Field::AnchorActor(k) | Field::GrossActor(k) | Field::PriorActor(k) => ("actor", k),
        Field::AnchorProfile(k) => ("profile", k),
        Field::AnchorRegistration(k) => ("registration", k),
        Field::GrossAmount(x) => ("amount", &x.vintage),
        Field::PriorGross(x) => ("gross", &x.vintage),
        Field::PriorDebit(x) => ("debit", &x.vintage),
        Field::ActIdentity(x) | Field::PriorIdentity(x) => ("identity", x),
        Field::ActAuthor(x) | Field::PriorAuthor(x) => ("author", x),
        Field::ActFamily(x) | Field::PriorFamily(x) => ("family", x),
        Field::ActSource(x) | Field::PriorSource(x) => ("source", x),
        Field::ActTarget(x) | Field::PriorTarget(x) => ("target", x),
        Field::ActCompletion(Completion::Complete(x)) | Field::PriorCompletion(Completion::Complete(x)) => ("completion", x),
        Field::LegRole(x) => ("incidence.role", x),
        Field::LegEndpoint(x) => ("incidence.endpoint", x),
        Field::MandatoryName(x) | Field::MandatoryValue(Value { vintage: x, .. }) => ("mandatory", x),
        Field::ContextualName(x) | Field::ContextualValue(Value { vintage: x, .. }) => ("contextual", x),
        Field::ActReference(x) => ("act_references", x),
        Field::ProfileReference(x) => ("profile_references", x),
        _ => return,
    };
    if matches!(leaf.place.field, "entering.gross" | "frame.anchors") {
        assert_eq!(leaf.place.row, Some(0));
        assert_eq!(key.bytes, format!("{} {word}", leaf.place.field).as_bytes());
        return;
    }
    // The name on the data repeats the list, so a place in the wrong one shows.
    let list = leaf.place.field.split('.').nth(1).unwrap();
    let expected = format!("entering.{list}.{word}");
    assert_eq!(leaf.place.field, expected);
    let row = leaf.place.row.unwrap();
    let offset = leaf.inner.unwrap_or_default();
    assert_eq!(key.bytes, format!("{expected} {row} {offset}").as_bytes());
}

/// Claim: Each imported field occurs once, at its own row (´tab:pnfirst:exports´).
/// Evidence: Dropping a leaf changes Work. Substituting another of equal cost, or a
/// part of another, repeats bytes. Swapping the limits, losing row one or renaming the
/// granularity, which no case names, breaks the witnesses. A free row changes the visits.
/// Both lists of acts have the same positions, and each amount has a name of its own. So a field lent from the
/// other list, another row or the other amount of its row shows (´tab:pnsecond:pieces´).
/// The second round declares a grid. If its fields stood under the alternative too, they would be paid twice.
/// ´claim:pnfirst:leaves-cover-import´
/// ´test:unit:leaves-cover-import´
#[test]
fn leaves_cover_import() {
    let mut c = empty_causes();
    populated(&mut c);
    let p = &mut c.standing_rules;
    p.weights.push(p.weights[0].clone());
    p.parameters.push(p.parameters[0].clone());
    p.depth_masses.push(p.depth_masses[0].clone());
    p.hop_shape.push(p.hop_shape[0].clone());
    for announced in [false, true] {
        if announced {
            c.present.price = PriceForm::RecoverFromProduct;
            with_grid(&mut c.controller.next_representation);
            c.controller.next_policy = NextPolicy::Announced(c.present.policy.clone());
        }
        let mut whole = Account::new(Operation::Check, AMPLE);
        whole.import(&c).unwrap();
        let mut parts = Account::new(Operation::Check, AMPLE);
        let mut visits = Account::new(Operation::Check, AMPLE);
        let mut seen: Vec<Range<usize>> = Vec::new();
        let mut legs = [Vec::new(), Vec::new()];
        let mut witnessed = [false; 4];
        walk(&mut visits, &c, |_, leaf| {
            check_name(&leaf);
            let bytes = match leaf.field {
                // The alternative alone. The fields of a grid are leaves of their own.
                Field::RepresentationDelivery(form) | Field::NextDelivery(form) => {
                    parts.import(form.tag())?;
                    let start = std::ptr::from_ref(form).addr();
                    start..start + size_of_val(form)
                }
                _ => leaf.field.measure(&mut parts)?,
            };
            let apart = seen.iter().all(|x| bytes.end <= x.start || x.end <= bytes.start);
            assert!(apart, "repeated {leaf:?}");
            seen.push(bytes);
            assert_eq!(leaf.place.projection, Projection::Causes);
            assert_eq!(leaf.copy.projection, Projection::Record);
            assert_eq!(leaf.copy.field.strip_prefix("record.causes."), Some(leaf.place.field));
            assert_eq!(leaf.copy.row, leaf.place.row);
            if let Field::LegPosition(number) = leaf.field {
                let names = ["entering.prior.incidence.position", "entering.current.incidence.position"];
                let list = names.iter().position(|name| *name == leaf.place.field).unwrap();
                legs[list].push((leaf.place.row, leaf.inner, *number));
            }
            match leaf.field {
                Field::RepresentationLimit(x) => {
                    assert!(
                        std::ptr::eq(x, &raw const c.present.representation.limit),
                        "wrong limit {x:?}"
                    );
                    assert_eq!(leaf.place.field, "present.representation.limit");
                    witnessed[0] = true;
                }
                Field::NextLimit(x) => {
                    assert!(
                        std::ptr::eq(x, &raw const c.controller.next_representation.limit),
                        "wrong next limit {x:?}"
                    );
                    assert_eq!(leaf.place.field, "controller.next_representation.limit");
                    witnessed[1] = true;
                }
                Field::Upper(x) if std::ptr::eq(x, &raw const c.standing_rules.coordinates[1].upper) => {
                    assert_eq!(leaf.copy.field, "record.causes.standing_rules.coordinates.upper");
                    assert_eq!(leaf.copy.row, Some(1));
                    witnessed[2] = true;
                }
                Field::Granularity(_) => {
                    assert_eq!(leaf.place.field, "frame.granularity");
                    witnessed[3] = true;
                }
                _ => {}
            }
            Ok(())
        })
        .unwrap();
        let positions = [(Some(0), Some(0), 0), (Some(1), Some(0), 0), (Some(1), Some(1), 256)];
        assert_eq!(legs, [positions, positions]);
        assert_eq!(witnessed, [true; 4]);
        let grids = u64::from(announced);
        assert_eq!(visits.usage().work, 66 + grids);
        let mut headers = Account::new(Operation::Check, AMPLE);
        assert_eq!(count(&mut headers, &c), Ok(seen.len()));
        assert_eq!(headers.usage().work, 42 + grids);
        // Count visits four acts and the eighteen outer and twenty inner headers.
        assert_eq!(parts.usage().work + 38, whole.usage().work);
        assert_eq!(parts.usage().read + 608, whole.usage().read);
    }
}

/// Claim: The last admitted position keeps all its bits (´alg:pnfirst:priority´).
/// Evidence: Truncation would report a different row or silently lose its position.
/// ´claim:pnfirst:place-retains-position´
/// ´test:unit:place-retains-position´
#[test]
fn place_retains_position() {
    let location = place(Projection::Causes, "standing_rules.rungs");
    let last = u32::MAX as usize;
    assert_eq!(at(location, last).row, Some(u32::MAX));
}

/// Claim: Each side keeps its own supplied offset (´alg:pnfirst:priority´).
/// Evidence: Pair reversed rules by their original offsets. A shared offset
/// names a wrong row. Removing both coordinates must save eight entries.
/// ´claim:pnfirst:paired-rules-retain-their-positions´
/// ´test:unit:paired-rules-retain-their-positions´
#[test]
fn paired_rules_retain_their_positions() {
    let c = empty_causes();
    let mut copy = c.clone();
    copy.controller.rules.reverse();
    let mut account = Account::new(Operation::Check, AMPLE);
    let before = count(&mut account, &c).unwrap();
    copy.standing_rules.coordinates.clear();
    assert_eq!(count(&mut account, &copy), Ok(before - 8));
    let before_rows = account.usage().work;
    let left = rules(&mut account, (0, &c.controller.rules[0])).unwrap();
    let right = rules(&mut account, (4, &copy.controller.rules[4])).unwrap();
    assert_eq!(account.usage().work - before_rows, 2);
    for (a, b) in left.iter().zip(&right) {
        assert_eq!(a.place.row, Some(0));
        assert_eq!(b.copy.row, Some(4));
        match (&a.field, &b.field) {
            (Field::RuleName(x), Field::RuleName(y)) => assert_eq!(x, y),
            (Field::RuleRelation(x), Field::RuleRelation(y)) => assert_eq!(x, y),
            pair => panic!("different fields {pair:?}"),
        }
    }
}

/// Claim: Two paired acts keep separate inner offsets (´dec:pnfirst:order´).
/// Evidence: A reversed reference has the same key at two different positions.
/// Losing the act offset or looking into the adjacent act changes the witness.
/// ´claim:pnfirst:paired-acts-keep-inner-offsets´
/// ´test:unit:paired-acts-keep-inner-offsets´
#[test]
fn paired_acts_keep_inner_offsets() {
    use super::{act_references, prior_act_references};
    let mut c = empty_causes();
    populated(&mut c);
    c.entering.current[1].act_references[1] = c.frame.successor.clone();
    let mut other = c.clone();
    other.entering.current.reverse();
    other.entering.current[0].act_references.reverse();
    let mut account = Account::new(Operation::Check, AMPLE);
    let [old] = prior_act_references(&mut account, (1, &c.entering.prior[1]), 1).unwrap();
    assert_eq!(old.place, at(place(Projection::Causes, "entering.prior.act_references"), 1));
    assert_eq!(old.inner, Some(1));
    let one = (1, &c.entering.current[1]);
    let [left] = act_references(&mut account, one, 1).unwrap();
    let zero = (0, &other.entering.current[0]);
    let [right] = act_references(&mut account, zero, 0).unwrap();
    assert_eq!((left.place.row, left.inner), (Some(1), Some(1)));
    assert_eq!((right.copy.row, right.inner), (Some(0), Some(0)));
    match (left.field, right.field) {
        (Field::ActReference(a), Field::ActReference(b)) => assert_eq!(a, b),
        pair => panic!("expected references {pair:?}"),
    }
}

/// Claim: Each incidence imports two keys and one position (´tab:pnfirst:charges´).
/// Evidence: A duplicate position debit changes the independent cost. Ignoring
/// the position in paid equality would identify the two legs.
/// ´claim:pnfirst:incidence-charges-position-once´
/// ´test:unit:incidence-charges-position-once´
#[test]
fn incidence_charges_position_once() {
    use crate::epoch::fixtures::key;
    let leg = Incidence {
        role: key(6, "x"),
        endpoint: key(2, "ab"),
        position: 0,
    };
    let mut account = Account::new(Operation::Check, AMPLE);
    account.import(&leg).unwrap();
    assert_eq!(account.usage().read, 51);
    assert_eq!(account.usage().work, 3);
    let next = Incidence {
        position: 1,
        ..leg.clone()
    };
    assert_eq!(account.same(&leg, &next), Ok(false));
    assert_eq!(account.usage().work, 6);
}

/// Claim: A row of P imports eleven fields (´verif:pnsecond:cost´).
/// Evidence: The row is counted by hand, one key and twice an amount with its tag, unit, both dates and number.
/// ´claim:pnsecond:history-reading´
/// ´test:unit:history-reading´
#[test]
fn history_reading() {
    use crate::epoch::{account::Usage, fixtures::value, values::Quantity};

    let c = empty_causes();
    let boundary = &c.frame.current;
    let amount = value(Quantity::Amount(tagged(7, "U")), "3/37", boundary, boundary);
    let row = PriorAmounts {
        actor: tagged(1, "A"),
        gross: amount.clone(),
        debit: amount,
    };
    let mut account = Account::new(Operation::Check, AMPLE);
    account.import(&row).unwrap();
    let cost = Usage {
        read: 191,
        storage: size_of::<PriorAmounts>() as u64 + 15,
        work: 11,
    };
    assert_eq!(account.usage(), cost);
}

/// Claim: Each sale lends six keys in order at its supplied position, after the fields of all acts (´tab:pntrade:tests´).
/// Evidence: Two rows share an Item. Distinct Accepts expose a lost sale or a borrowed row.
/// Matching each key by address catches a swap even between equal keys on the two lists.
/// If an act followed an event, both calls would name a wrong kind in the event first.
/// ´claim:pntrade:event-places´
/// ´test:unit:event-places´
#[test]
fn event_places() {
    let mut c = empty_causes();
    populated(&mut c);
    for rows in [&mut c.entering.persistent_settlements, &mut c.entering.new_settlements] {
        rows.push(Settlement {
            accept: tagged(3, "z"),
            ..rows[0].clone()
        });
    }
    let mut account = Account::new(Operation::Check, AMPLE);
    let mut events = Vec::new();
    walk(&mut account, &c, |_, leaf| {
        let field = leaf.place.field;
        if field.contains("_settlements") {
            events.push(leaf);
        } else if field.starts_with("entering.prior.") || field.starts_with("entering.current.") {
            assert!(events.is_empty(), "{field} after an event");
        }
        Ok(())
    })
    .unwrap();
    let mut leaves = events.iter();
    for (list, rows) in [
        ("persistent_settlements", &c.entering.persistent_settlements),
        ("new_settlements", &c.entering.new_settlements),
    ] {
        for (i, row) in rows.iter().enumerate() {
            for (field, key) in [
                ("accept", &row.accept),
                ("ratify", &row.ratify),
                ("item", &row.item),
                ("seller", &row.seller),
                ("buyer", &row.buyer),
                ("boundary", &row.boundary),
            ] {
                let leaf = leaves.next().unwrap();
                assert_eq!(leaf.place.field, format!("entering.{list}.{field}"));
                assert_eq!(leaf.copy.field, format!("record.causes.entering.{list}.{field}"));
                assert_eq!(leaf.place.row, Some(u32::try_from(i).unwrap()));
                assert_eq!(leaf.copy.row, leaf.place.row);
                assert_eq!(leaf.inner, None);
                let bytes = leaf.field.measure(&mut Account::new(Operation::Check, AMPLE)).unwrap();
                assert_eq!(bytes.start, std::ptr::from_ref(key).addr(), "{leaf:?}");
            }
        }
    }
    assert!(leaves.next().is_none());
}

/// Claim: One event pays for six one-byte keys on each import (´verif:pntrade:cost´).
/// Evidence: A whole-row charge or a missing payload changes the exact bill. Each
/// limit one short must stop on its own resource.
/// ´claim:pntrade:event-reading´
/// ´test:unit:event-reading´
#[test]
fn event_reading() {
    use crate::epoch::{
        account::Usage,
        values::{Category, Exhausted, FaultKind},
    };
    let mut c = empty_causes();
    populated(&mut c);
    let cost = Usage {
        read: 102,
        storage: size_of::<Settlement>() as u64 + 6,
        work: 6,
    };
    let row = &c.entering.new_settlements[0];
    let mut exact = Account::new(Operation::Check, cost.into());
    exact.import(row).unwrap();
    assert_eq!(exact.usage(), cost);
    for (limit, category) in [
        (Usage { read: 101, ..cost }, Category::Read),
        (
            Usage {
                storage: cost.storage - 1,
                ..cost
            },
            Category::Storage,
        ),
        (Usage { work: 5, ..cost }, Category::Work),
    ] {
        let fault = Account::new(Operation::Check, limit.into()).import(row).unwrap_err();
        assert!(matches!(fault.kind, FaultKind::ResourceExhausted(Exhausted { category: found, .. }) if found == category));
    }
}
