use std::ops::Range;

use super::{Field, at, count, place, rules, walk};
use crate::epoch::{
    account::Account,
    fixtures::{empty_causes, key as tagged},
    tests::AMPLE,
    values::{
        Act, Anchor, Completed, Completion, Incidence, Named, NextPolicy, Operation, PriceForm, PriorAmounts, Projection,
        Settlement,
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
        actor: tagged(3, "Frame.anchors actor"),
        profile: tagged(3, "Frame.anchors profile"),
        registration: tagged(3, "Frame.anchors registration"),
    });
    let input = &mut c.entering;
    input.prior.push(Act {
        incidence: vec![],
        completion: Completion::Incomplete(vec![tag.clone()]),
        ..act.clone()
    });
    input.current.push(act.clone());
    input.current.push(Act {
        incidence: vec![leg.clone(), Incidence { position: 256, ..leg }],
        act_references: vec![tag.clone(), tag.clone()],
        ..act
    });
    input.prior_amounts.push(PriorAmounts {
        actor: tag.clone(),
        gross: amount.clone(),
        debit: amount.clone(),
    });
    input.completed.push(Completed {
        actor: tagged(3, "Entering.F actor"),
        amount,
    });
    let settlement = Settlement {
        item: tag.clone(),
        accept: tag.clone(),
        ratify: tag.clone(),
        buyer: tag.clone(),
        seller: tag.clone(),
        boundary: tag,
    };
    input.persistent_settlements.push(settlement.clone());
    input.new_settlements.push(settlement);
    for (field, bytes) in [
        ("Frame.overrides", &mut c.frame.overrides[0].name.bytes),
        ("Entering.prior", &mut input.prior[0].identity.bytes),
        ("Entering.prior-amounts", &mut input.prior_amounts[0].actor.bytes),
        (
            "Entering.persistent-settlements",
            &mut input.persistent_settlements[0].item.bytes,
        ),
        ("Entering.new-settlements", &mut input.new_settlements[0].item.bytes),
    ] {
        *bytes = field.as_bytes().to_vec();
    }
    for (i, a) in input.current.iter_mut().enumerate() {
        let own = |field: &str, offset: usize| tagged(3, &format!("Entering.current.{field} {i} {offset}"));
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
        a.mandatory[0].name = own("mandatory", 0);
        a.contextual[0].name = own("contextual", 0);
        for (j, name) in a.act_references.iter_mut().enumerate() {
            *name = own("act-references", j);
        }
        a.profile_references[0] = own("profile-references", 0);
    }
}

// The labels on the data are independent of the leaf declaration.
fn check_name(leaf: &super::Leaf<'_>) {
    let opaque = match leaf.field {
        Field::Override(row) => Some(&row.name),
        Field::Prior(row) => Some(&row.identity),
        Field::PriorAmount(row) => Some(&row.actor),
        Field::Persistent(row) | Field::New(row) => Some(&row.item),
        _ => None,
    };
    if let Some(name) = opaque {
        assert_eq!(leaf.place.row, Some(0));
        assert_eq!(leaf.inner, None);
        assert_eq!(name.bytes, leaf.place.field.as_bytes());
        return;
    }
    // An amount holds no Key of its own, so only its place can be wrong.
    let list = match leaf.field {
        Field::CompletedAmount(_) => Some("Entering.F"),
        Field::MandatoryValue(_) => Some("Entering.current.mandatory"),
        Field::ContextualValue(_) => Some("Entering.current.contextual"),
        _ => None,
    };
    if let Some(list) = list {
        assert_eq!(leaf.place.field, list);
        return;
    }
    let (word, key) = match leaf.field {
        Field::AnchorActor(k) | Field::CompletedActor(k) => ("actor", k),
        Field::AnchorProfile(k) => ("profile", k),
        Field::AnchorRegistration(k) => ("registration", k),
        Field::ActIdentity(x) => ("identity", x),
        Field::ActAuthor(x) => ("author", x),
        Field::ActFamily(x) => ("family", x),
        Field::ActSource(x) => ("source", x),
        Field::ActTarget(x) => ("target", x),
        Field::ActCompletion(Completion::Complete(x)) => ("completion", x),
        Field::LegRole(x) => ("incidence.role", x),
        Field::LegEndpoint(x) => ("incidence.endpoint", x),
        Field::MandatoryName(x) => ("mandatory", x),
        Field::ContextualName(x) => ("contextual", x),
        Field::ActReference(x) => ("act-references", x),
        Field::ProfileReference(x) => ("profile-references", x),
        _ => return,
    };
    if matches!(leaf.place.field, "Entering.F" | "Frame.anchors") {
        assert_eq!(leaf.place.row, Some(0));
        assert_eq!(key.bytes, format!("{} {word}", leaf.place.field).as_bytes());
        return;
    }
    let expected = format!("Entering.current.{word}");
    assert_eq!(leaf.place.field, expected);
    let row = leaf.place.row.unwrap();
    let offset = leaf.inner.unwrap_or_default();
    assert_eq!(key.bytes, format!("{expected} {row} {offset}").as_bytes());
}

/// Claim: Each imported field occurs once, at its own row (´tab:pnfirst:exports´).
/// Evidence: Dropping a leaf changes Work. Substituting another of equal cost, or a
/// part of another, repeats bytes. Swapping the limits, losing row one or renaming the
/// granularity, which no case names, breaks the witnesses. A free row changes the visits.
/// ´claim:pnfirst:leaves-cover-import´
/// ´test:unit:leaves-cover-import´
#[test]
fn leaves_cover_import() {
    let mut c = empty_causes();
    populated(&mut c);
    let p = &mut c.standing;
    p.weights.push(p.weights[0].clone());
    p.parameters.push(p.parameters[0].clone());
    p.depth_masses.push(p.depth_masses[0].clone());
    p.hop_shape.push(p.hop_shape[0].clone());
    for announced in [false, true] {
        if announced {
            c.present.price = PriceForm::RecoverFromProduct;
            c.controller.next_policy = NextPolicy::Announced(c.present.policy.clone());
        }
        let mut whole = Account::new(Operation::Check, AMPLE);
        whole.import(&c).unwrap();
        let mut parts = Account::new(Operation::Check, AMPLE);
        let mut visits = Account::new(Operation::Check, AMPLE);
        let mut seen: Vec<Range<usize>> = Vec::new();
        let mut legs = Vec::new();
        let mut witnessed = [false; 4];
        walk(&mut visits, &c, |_, leaf| {
            check_name(&leaf);
            let bytes = leaf.field.measure(&mut parts)?;
            let apart = seen.iter().all(|x| bytes.end <= x.start || x.end <= bytes.start);
            assert!(apart, "repeated {leaf:?}");
            seen.push(bytes);
            assert_eq!(leaf.place.projection, Projection::Causes);
            assert_eq!(leaf.copy.projection, Projection::Record);
            assert_eq!(leaf.copy.field.strip_prefix("Record.causes."), Some(leaf.place.field));
            assert_eq!(leaf.copy.row, leaf.place.row);
            if let Field::LegPosition(number) = leaf.field {
                assert_eq!(leaf.copy.field, "Record.causes.Entering.current.incidence.position");
                legs.push((leaf.place.row, leaf.inner, *number));
            }
            match leaf.field {
                Field::RepresentationLimit(x) => {
                    assert!(
                        std::ptr::eq(x, &raw const c.present.representation.limit),
                        "wrong limit {x:?}"
                    );
                    assert_eq!(leaf.place.field, "Present.representation.limit");
                    witnessed[0] = true;
                }
                Field::NextLimit(x) => {
                    assert!(
                        std::ptr::eq(x, &raw const c.controller.next_representation.limit),
                        "wrong next limit {x:?}"
                    );
                    assert_eq!(leaf.place.field, "Controller.next-representation.limit");
                    witnessed[1] = true;
                }
                Field::Upper(x) if std::ptr::eq(x, &raw const c.standing.coordinates[1].upper) => {
                    assert_eq!(leaf.copy.field, "Record.causes.Profile.clips.coordinates.high");
                    assert_eq!(leaf.copy.row, Some(1));
                    witnessed[2] = true;
                }
                Field::Granularity(_) => {
                    assert_eq!(leaf.place.field, "Frame.granularity");
                    witnessed[3] = true;
                }
                _ => {}
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(legs, [(Some(0), Some(0), 0), (Some(1), Some(0), 0), (Some(1), Some(1), 256)]);
        assert_eq!(witnessed, [true; 4]);
        // The prior act is opaque. Only the two current acts lend children.
        assert_eq!(visits.usage().work, 46);
        let mut headers = Account::new(Operation::Check, AMPLE);
        assert_eq!(count(&mut headers, &c), Ok(seen.len()));
        assert_eq!(headers.usage().work, 30);
        // Count visits two current acts and the eighteen outer and ten inner headers.
        assert_eq!(parts.usage().work + 28, whole.usage().work);
        assert_eq!(parts.usage().read + 448, whole.usage().read);
    }
}

/// Claim: The last admitted position keeps all its bits (´alg:pnfirst:priority´).
/// Evidence: Truncation would report a different row or silently lose its position.
/// ´claim:pnfirst:place-retains-position´
/// ´test:unit:place-retains-position´
#[test]
fn place_retains_position() {
    let location = place(Projection::Causes, "Profile.rungs");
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
    copy.standing.coordinates.clear();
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
    use super::act_references;
    let mut c = empty_causes();
    populated(&mut c);
    c.entering.current[1].act_references[1] = c.frame.successor.clone();
    let mut other = c.clone();
    other.entering.current.reverse();
    other.entering.current[0].act_references.reverse();
    let mut account = Account::new(Operation::Check, AMPLE);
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

/// Claim: Either call refuses a nonempty new table before arithmetic (´tab:pnfirst:priority´).
/// Evidence: Move the same act from the caller to the copy alone. Accepting it as
/// empty would deliver, while validating the copy would lose the binding reason.
/// ´claim:pnfirst:unsupported-current-act-stops-both´
/// ´test:unit:unsupported-current-act-stops-both´
#[test]
fn unsupported_current_act_stops_both() {
    use crate::epoch::{
        check, evaluate,
        fixtures::empty_record,
        values::{Conclusion, Evaluation, FaultKind},
    };
    let base = empty_causes();
    let mut c = base.clone();
    populated(&mut c);
    c.frame = base.frame.clone();
    c.entering.prior.clear();
    c.entering.prior_amounts.clear();
    c.entering.completed.clear();
    c.entering.persistent_settlements.clear();
    c.entering.new_settlements.clear();
    let record = empty_record(&c);
    let Evaluation::Stopped(fault, _) = evaluate::run(&c, AMPLE).result else {
        panic!("received a result for an unsupported act");
    };
    assert_eq!(fault.kind, FaultKind::Unsupported);
    assert_eq!(fault.place, at(place(Projection::Causes, "Entering.current.identity"), 0));
    assert_eq!(fault.predicate, "form");
    let result = check::run(&c, &record, AMPLE).result;
    let Conclusion::NotEstablished(stop) = result.conclusion else {
        panic!("checked an unsupported act");
    };
    assert_eq!(stop.place, fault.place);
    assert_eq!(stop.kind, fault.kind);
    let copy_only = check::run(&base, &record, AMPLE).result;
    assert_eq!(copy_only.conclusion, Conclusion::Invalid);
    let finding = copy_only.findings.last().unwrap();
    assert_eq!(finding.reason, Some("binding"));
    assert_eq!(
        finding.place,
        at(place(Projection::Record, "Record.causes.Entering.current"), 0)
    );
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
