//! Controls of Check for order, places, payment and evidence.

use super::books::{Books, Column, Units, runs};
use super::{Causes, Check, Comparison, FindingState, Maps, Quantity, Support, run};
use crate::epoch::fixtures::{empty_causes, empty_record, key, ratio, with_grid};
use crate::epoch::reason::Reason;
use crate::epoch::{
    account::Limits,
    values::{Cell, Conclusion, DeliveryTag, Detail, Key, Operand, Part, Shown, Witness},
};

const AMPLE: Limits = Limits {
    read: u64::MAX,
    storage: u64::MAX,
    work: u64::MAX,
};

/// Claim: An empty Trial still supplies an extra tag at zero width (´alg:pnwidth:trial-form´).
/// Evidence: Accepting it would confuse an empty list with Unique (´tab:pnwidth:trial-faults´).
/// ´claim:pnwidth:extra-trial´
/// ´test:unit:extra-trial´
#[test]
fn extra_trial() {
    use crate::epoch::values::{Image, ImageTag};
    let causes = empty_causes();
    let mut record = empty_record(&causes);
    record.image = Image::Trial(vec![]);
    let answer = run(&causes, &record, AMPLE).result;
    let last = answer.findings.last().unwrap();
    assert_eq!(last.part, Part::Equilibrium);
    assert_eq!(last.place, super::record("record.image"));
    assert_eq!(last.reason.map(Reason::code), Some("extra"));
    assert_eq!(last.state, FindingState::Defective);
    let Some(Detail::Refusal(proof)) = &last.detail else {
        panic!("expected both image tags");
    };
    let shown = Shown::Both {
        expected: Some(Operand::Image(ImageTag::Unique)),
        actual: Some(Operand::Image(ImageTag::Trial)),
    };
    assert_eq!(proof.shown, shown);
}

/// Claim: Association reaches every list of the causes and compares the frame unit (´dec:pnfirst:order´).
/// Evidence: Each extra tail must fail at its own position. Skipping a list admits its altered copy.
/// A new list without a line here fails the count. A grid in the copy alone differs in its alternative, and the pair
/// shows only that (´alg:pnwidth:declare´).
/// ´claim:pnfirst:binding-covers-every-field´
/// ´test:unit:binding-covers-every-field´
#[test]
fn binding_covers_every_field() {
    let mut budget = super::Account::new(super::Operation::Check, AMPLE);
    assert_eq!(
        super::copy::same_operand(&mut budget, &super::Held::Position(0), &super::Held::Position(1)),
        Ok(false)
    );
    let causes = empty_causes();
    let check = |copy: &super::Record, field, row| {
        let result = run(&causes, copy, AMPLE).result;
        let finding = result.findings.last().unwrap();
        assert_eq!(finding.reason.map(Reason::code), Some("binding"), "{field}");
        assert_eq!(finding.place.field, field);
        assert_eq!(finding.place.row, row);
    };
    let mut tried = 0_u64;
    macro_rules! repeated {
        ($group:ident.$list:ident, $name:literal) => {{
            tried += 1;
            let mut copy = empty_record(&causes);
            let rows = &mut copy.causes.0.$group.$list;
            let index = rows.len();
            rows.push(rows.last().unwrap().clone());
            check(&copy, concat!("record.causes.", $name), Some(u32::try_from(index).unwrap()));
        }};
    }
    repeated!(controller.rules, "controller.rules");
    repeated!(standing_rules.families, "standing_rules.families");
    repeated!(standing_rules.coordinates, "standing_rules.coordinates");
    repeated!(standing_rules.weights, "standing_rules.weights");
    repeated!(standing_rules.masses, "standing_rules.masses");
    repeated!(standing_rules.parameters, "standing_rules.parameters");
    repeated!(standing_rules.thresholds, "standing_rules.thresholds");
    repeated!(standing_rules.depth_masses, "standing_rules.depth_masses");
    repeated!(standing_rules.hop_shape, "standing_rules.hop_shape");
    repeated!(standing_rules.rungs, "standing_rules.rungs");
    let mut sample = empty_causes();
    crate::epoch::leaves::tests::populated(&mut sample);
    macro_rules! surplus {
        ($group:ident.$list:ident, $name:literal) => {{
            let mut copy = empty_record(&causes);
            copy.causes.0.$group.$list.push(sample.$group.$list[0].clone());
            check(&copy, concat!("record.causes.", $name), Some(0));
            tried += 1;
        }};
    }
    surplus!(frame.overrides, "frame.overrides");
    surplus!(frame.anchors, "frame.anchors");
    surplus!(entering.prior, "entering.prior");
    surplus!(entering.current, "entering.current");
    surplus!(entering.prior_amounts, "entering.prior_amounts");
    surplus!(entering.gross, "entering.gross");
    surplus!(entering.persistent_settlements, "entering.persistent_settlements");
    surplus!(entering.new_settlements, "entering.new_settlements");
    // Counting the leaves pays one visit for each list of the causes.
    let mut lists = super::Account::new(super::Operation::Check, AMPLE);
    super::leaves::count(&mut lists, &causes).unwrap();
    assert_eq!(lists.usage().work, tried);

    let mut copy = empty_record(&causes);
    with_grid(&mut copy.causes.0.present.representation);
    check(&copy, "record.causes.present.representation", None);
    let shown = Shown::Both {
        expected: Some(Operand::Delivery(DeliveryTag::Exact)),
        actual: Some(Operand::Delivery(DeliveryTag::Grid)),
    };
    let alternatives = Detail::Refusal(Box::new(Witness { within: None, shown }));
    let result = run(&causes, &copy, AMPLE).result;
    assert_eq!(result.findings.last().unwrap().detail, Some(alternatives));

    let mut copy = empty_record(&causes);
    copy.causes.0.frame.unit.bytes.push(0);
    check(&copy, "record.causes.frame.unit", None);

    // Equal concatenations still have distinct list boundaries.
    let mut shifted = empty_record(&causes);
    let profile = &mut shifted.causes.0.standing_rules;
    profile.hop_shape.insert(0, profile.depth_masses.remove(3));
    check(&shifted, "record.causes.standing_rules.depth_masses", Some(3));
}

/// B and A register, in this order (´tab:pnfirst:controls´).
fn registrations() -> super::Causes {
    use crate::epoch::{
        fixtures::value,
        values::{Act, Anchor, Completion, Gross, Incidence},
    };
    let mut causes = empty_causes();
    let now = &causes.frame.current;
    for (person, id, gross) in [("B", "b", "40/37"), ("A", "a", "80/37")] {
        let actor = key(Key::ACTOR, person);
        let profile = key(Key::PROFILE, person);
        let registration = key(Key::ACT, id);
        let amount = value(Quantity::Amount(causes.frame.unit.clone()), gross, now, now);
        causes.frame.anchors.push(Anchor {
            actor: actor.clone(),
            profile: profile.clone(),
            registration: registration.clone(),
        });
        causes.entering.gross.push(Gross {
            actor: actor.clone(),
            amount,
        });
        causes.entering.current.push(Act {
            identity: registration,
            author: actor.clone(),
            family: key(Key::DECLARATION, "Registration"),
            source: actor,
            target: profile.clone(),
            incidence: vec![Incidence {
                role: key(Key::ROLE, "Binary"),
                endpoint: profile,
                position: 0,
            }],
            mandatory: vec![],
            contextual: vec![],
            act_references: vec![],
            profile_references: vec![],
            completion: Completion::Complete(now.clone()),
        });
    }
    causes
}

/// Claim: Check fills every paid finding for two people, including the author of an update.
/// Evidence: Reversing the rows and updating A distinguishes author order from act order and counts from people.
/// ´claim:pnfirst:paid-registration-findings´
/// ´test:unit:paid-registration-findings´
#[test]
fn paid_registration_findings() {
    let mut causes = registrations();
    let mut change = causes.entering.current[1].clone();
    change.identity = key(Key::ACT, "c");
    change.act_references.push(key(Key::ACT, "a"));
    causes.entering.current.insert(0, change);
    let mut record = empty_record(&causes);
    record.causes.0.entering.current.reverse();
    let reply = run(&causes, &record, AMPLE).result;
    let Conclusion::Valid { ledger, standing, .. } = reply.conclusion else {
        panic!("{:?}", reply.findings.last())
    };
    assert_eq!(reply.findings.len(), reply.findings.capacity());
    assert_eq!(reply.findings.len(), 18);
    assert_eq!(ledger.authors[0].columns.balance.number.0, "2");
    assert_eq!(ledger.authors[1].columns.balance.number.0, "1");
    assert_eq!(standing[0].actor, key(Key::ACTOR, "A"));

    // The leg is missing from the copy of the update. Its witness comes from row zero,
    // but the update itself is last in the supplied copy.
    record.causes.0.entering.current[2].incidence[0].position = 1;
    let refusal = run(&causes, &record, AMPLE).result;
    let last = refusal.findings.last().unwrap();
    assert_eq!(last.place.row, Some(2));
    let Some(crate::epoch::values::Detail::Refusal(proof)) = &last.detail else {
        panic!("missing leg evidence")
    };
    assert_eq!(
        proof.within,
        Some(super::ActField::Leg(causes.entering.current[0].incidence[0].clone()))
    );
}

/// Claim: The anchors are settled before F, and only a listed family fixes the kinds inside its act
/// (´alg:pnfirst:coverage´), (´tab:pnfirst:priority´).
/// Evidence: An anchor for nobody stands beside a missing row of F. A source of the wrong kind stands in an
/// act whose family has an unknown kind but a listed name. Testing it would turn an inability into a defect.
/// ´claim:pnfirst:registration-refusal-order´
/// ´test:unit:registration-refusal-order´
#[test]
fn registration_refusal_order() {
    let last = |causes: &super::Causes, state, reason, field, row| {
        let result = run(causes, &empty_record(causes), AMPLE).result;
        let finding = result.findings.last().unwrap();
        assert_eq!(finding.state, state);
        assert_eq!(finding.reason.map(Reason::code), Some(reason));
        assert_eq!(finding.place.field, field);
        assert_eq!(finding.place.row, row);
    };
    let mut uncovered = registrations();
    uncovered.entering.gross.remove(0);
    last(&uncovered, FindingState::Contradicted, "missing", "entering.gross", None);
    let mut nobody = uncovered.frame.anchors[0].clone();
    nobody.actor = key(Key::ACTOR, "C");
    uncovered.frame.anchors.push(nobody);
    last(&uncovered, FindingState::Contradicted, "extra", "frame.anchors", Some(2));

    let mut unknown = registrations();
    unknown.entering.current[0].family.tag = 9;
    unknown.entering.current[0].source.tag = Key::PROFILE;
    let family = "entering.current.family";
    last(&unknown, FindingState::Unresolved, "kind", family, Some(0));
}

/// Claim: A row that Check has found before and finds no longer blames nobody (´tab:pnfirst:stops´).
/// Evidence: The bindings run without the coverage that precedes them. An anchor without its act and an act
/// without the anchor of its author each give an inability at the field that they serve.
/// ´claim:pnfirst:lost-row-blames-nobody´
/// ´test:unit:lost-row-blames-nobody´
#[test]
fn lost_row_blames_nobody() {
    use super::{Account, FaultKind, Maps, Operation, acts};
    let lost = |causes: &super::Causes| {
        let mut account = Account::new(Operation::Check, AMPLE);
        let Ok(maps) = Maps::index(&mut account, causes) else {
            panic!("the lists were not ordered");
        };
        let Err(refusal) = acts::bindings(&mut account, causes, &maps, &mut Vec::new()) else {
            panic!("the lost row was not noticed");
        };
        assert_eq!(refusal.state, FindingState::Unresolved);
        assert_eq!(refusal.fault.kind, FaultKind::BackendFailure);
        assert_eq!(refusal.fault.reason.code(), "identity");
        (refusal.fault.place.field, refusal.fault.place.row)
    };
    let mut causes = registrations();
    causes.entering.current.remove(0);
    assert_eq!(lost(&causes), ("frame.anchors", Some(0)));
    let mut causes = registrations();
    causes.frame.anchors.remove(0);
    assert_eq!(lost(&causes), ("entering.current.target", Some(0)));
}

/// Claim: Neither an interruption nor the end of the precisions proves a defect (´dec:pninside:stop´).
/// Evidence: No epoch is interrupted, and only a width or support made for it exhausts the precisions. Read as a defect
/// each would convict the record, as the refusal beside them does, and with the wrong origin each would be laid to the
/// input.
/// ´claim:pnfirst:unfinished-question-blames-nobody´
/// ´test:unit:unfinished-question-blames-nobody´
#[test]
fn unfinished_question_blames_nobody() {
    use super::{Account, FaultKind, Operation, Refusal, epoch};
    use crate::epoch::values::Origin;
    use FindingState::{Defective, Unresolved};
    let account = Account::new(Operation::Check, AMPLE);
    for (kind, origin, state) in [
        (FaultKind::Interrupted, Origin::Backend, Unresolved),
        (FaultKind::PrecisionExhausted(64), Origin::Limit, Unresolved),
        (FaultKind::InvalidRequest, Origin::Input, Defective),
    ] {
        let refusal = Refusal::from(account.fault(kind, epoch("Epoch.expression"), Reason::LIMIT));
        assert_eq!((refusal.fault.origin, refusal.state), (origin, state), "{kind:?}");
    }
}

/// Claim: A valid answer shows for each person that the completed amount is not below zero (´alg:pnfirst:finish´).
/// Evidence: The finding of the declarations names two people in key order, each in one comparison. A negative
/// amount of the second leaves the passed test of the first beside the one that fails.
/// ´claim:pnfirst:completed-amounts-shown´
/// ´test:unit:completed-amounts-shown´
#[test]
fn completed_amounts_shown() {
    use super::{Comparison, Verdict};
    let shown = |causes: &super::Causes| {
        let findings = run(causes, &empty_record(causes), AMPLE).result.findings;
        let declared = findings.iter().find(|row| row.part == Part::Declarations).unwrap();
        let mut people = Vec::new();
        for comparison in &declared.evidence {
            if let Comparison::Tested(test) = comparison
                && let Some(person) = &test.subject
            {
                people.push((person.clone(), test.verdict.clone()));
            }
        }
        people
    };
    let (a, b) = (key(Key::ACTOR, "A"), key(Key::ACTOR, "B"));
    let mut causes = registrations();
    assert_eq!(shown(&causes), [(a.clone(), Verdict::Pass), (b.clone(), Verdict::Pass)]);
    causes.entering.gross[0].amount.number.0 = "-1".into();
    assert_eq!(shown(&causes), [(a, Verdict::Pass), (b, Verdict::Fail)]);
}

/// Claim: A wrong rung shows the relation that fails, and one that is too large shows only both rungs
/// (´conv:pnfirst:comparisons´), (´alg:pnfirst:attempt´).
/// Evidence: Two fails to be at most one. An oversized rung stands beside an oversized lower end, which waits.
/// ´claim:pnfirst:wrong-rung-evidence´
/// ´test:unit:wrong-rung-evidence´
#[test]
fn wrong_rung_evidence() {
    use super::{Comparison, Relation, Support, Verdict};
    use crate::epoch::values::{Detail, Shown};
    let causes = empty_causes();
    let mut record = empty_record(&causes);
    record.attempts[0].rung.number.0 = "2".into();
    let wrong = run(&causes, &record, AMPLE).result;
    let last = wrong.findings.last().unwrap();
    assert_eq!(
        (last.state, last.reason.map(Reason::code)),
        (FindingState::Defective, Some("rung"))
    );
    let [Comparison::Tested(test)] = last.evidence.as_slice() else {
        panic!("expected the failed relation");
    };
    assert_eq!((&test.relation, &test.verdict), (&Relation::LessEqual, &Verdict::Fail));
    assert!(last.detail.is_none());

    let large = "9".repeat(2471);
    record.attempts[0].rung.number.0.clone_from(&large);
    let Support::Range(range) = &mut record.attempts[0].support else {
        panic!("expected a range");
    };
    range.lower.0 = large;
    let wrong = run(&causes, &record, AMPLE).result;
    let last = wrong.findings.last().unwrap();
    assert_eq!(
        (last.state, last.reason.map(Reason::code)),
        (FindingState::Defective, Some("rung"))
    );
    assert_eq!(last.evidence, []);
    let Some(Detail::Refusal(proof)) = &last.detail else {
        panic!("expected both rungs");
    };
    assert!(matches!(proof.shown, Shown::Both { .. }));
}

/// Claim: A surviving cut enters Delivery without a second payment (´conv:pnwidth:cuts´), (´alg:pnwidth:show´).
/// Evidence: On one grid both moves end at 209/2500, upward after one cut (´verif:pnwidth:selection´) and downward
/// without any. So the call spends the same beyond its private choice. Listing the cut like a new test pays its row again.
/// ´claim:pnwidth:paid-cuts´
/// ´test:unit:paid-cuts´
#[test]
fn paid_cuts() {
    use crate::epoch::{
        fixtures::fraction,
        grid::{Branch, Direction, Inverse, Search, Selection},
        values::Choice,
    };
    let beyond = |wall: &str, direction: Direction, cuts: usize| {
        let mut causes = empty_causes();
        causes.present.wall.number.0 = wall.into();
        let form = &mut causes.controller.next_representation;
        form.limit.number.0 = "1/200".into();
        let grid = with_grid(form);
        grid.origin.number.0 = "209/2500".into();
        grid.quantum.number.0 = "1/200".into();
        let form = &causes.controller.next_representation;
        let grid = form.delivery.grid().unwrap();
        let target = fraction("40/27");
        let question = Selection {
            metric: &form.metric,
            origin: &grid.origin.number,
            quantum: &grid.quantum.number,
            numeraire: &causes.controller.next_numeraire,
            wall: &causes.present.wall,
            branch: Branch::Inverse(Inverse {
                direction,
                target: &target,
            }),
        };
        let mut alone = Check::new(AMPLE);
        alone.account.open().unwrap();
        let Ok(Search::Chosen(_)) = alone.select(&question, &super::price::Limits::from(&causes)) else {
            panic!("no price from {wall}");
        };

        let mut call = Check::new(AMPLE);
        call.account.open().unwrap();
        let Ok(ledger) = super::empty_ledger(&mut call.account, &causes.frame) else {
            panic!("no ledger");
        };
        let choice = Choice::Inverse {
            branch: key(Key::DECLARATION, "inverse"),
            direction,
            target: target.clone(),
        };
        let Ok(Conclusion::Valid { schedule, .. }) = call.deliver(&causes, ledger, Vec::new(), choice) else {
            panic!("no schedule from {wall}");
        };
        assert_eq!(schedule.wall.number.0, "209/2500");
        // The error and the policy follow the cuts.
        assert_eq!(call.findings[0].evidence.len(), cuts + 2);
        let (all, private) = (call.account.usage(), alone.account.usage());
        (all.storage - private.storage, all.work - private.work)
    };
    assert_eq!(beyond("3/37", Direction::Up, 1), beyond("43/500", Direction::Down, 0));
}

/// Claim: The copy of a grid is compared at its representation, in the order of its fields (´alg:pnwidth:declare´).
/// Evidence: Each field of either grid differs together with all that follow it there and with a later single field.
/// Only the first is named. A grid left out, or compared after all single fields, names the later one.
/// ´claim:pnwidth:grid-copy-order´
/// ´test:unit:grid-copy-order´
#[test]
fn grid_copy_order() {
    use crate::epoch::values::Grid;
    let mut causes = empty_causes();
    with_grid(&mut causes.present.representation);
    with_grid(&mut causes.controller.next_representation);
    let changes: [fn(&mut Grid); 4] = [
        |grid| grid.origin.number.0 = "1/100".into(),
        |grid| grid.quantum.number.0 = "1/50".into(),
        |grid| grid.selection.bytes.push(0),
        |grid| grid.tie.bytes.push(0),
    ];
    for (first, name) in ["origin", "quantum", "selection", "tie"].into_iter().enumerate() {
        let mut present = empty_record(&causes);
        let mut next = present.clone();
        let current = with_grid(&mut present.causes.0.present.representation);
        let successor = with_grid(&mut next.causes.0.controller.next_representation);
        for change in &changes[first..] {
            change(current);
            change(successor);
        }
        present.causes.0.controller.law.bytes.push(0);
        next.causes.0.standing_rules.identity.bytes.push(0);
        for (record, place) in [
            (present, "record.causes.present.representation"),
            (next, "record.causes.controller.next_representation"),
        ] {
            let result = run(&causes, &record, AMPLE).result;
            let finding = result.findings.last().unwrap();
            assert_eq!(finding.reason.map(Reason::code), Some("binding"));
            assert_eq!(finding.place.field, format!("{place}.delivery.{name}"));
        }
    }
}

/// Claim: A failed policy test stays paid when the Barrier runs out of work (´alg:pnwidth:show´).
/// Evidence: The last visit of the call copies the comparison. With one visit less the finding of the stop still shows
/// all four tests, with the failure of 3/37 ≤ 1/20 last. Paying for the copy first loses that failure.
/// ´claim:pnwidth:policy-copy´
/// ´test:unit:policy-copy´
#[test]
fn policy_copy() {
    let mut causes = empty_causes();
    causes.controller.next_policy = super::NextPolicy::Announced(ratio("1/20", &causes.frame.successor));
    let record = empty_record(&causes);
    let paid = run(&causes, &record, AMPLE);
    let Conclusion::Undelivered { barrier } = paid.result.conclusion else {
        panic!("expected a policy barrier");
    };
    assert_eq!(barrier.reason.code(), "next policy");
    let work = paid.receipt.usage.work - 1;
    let short = run(&causes, &record, Limits { work, ..AMPLE }).result;
    let Conclusion::NotEstablished { fault: stop } = short.conclusion else {
        panic!("the copy needs its own visit");
    };
    assert_eq!(stop.reason.code(), "limit");
    let shown = &short.findings.last().unwrap().evidence;
    assert_eq!(shown.len(), 4);
    assert_eq!(shown.last(), Some(&barrier.evidence));
}

/// Claim: An empty epoch recovers the held price and preserves the held wall's vintage.
/// Evidence: The act count, branch and pair at (´ex:pncase:empty´) expose a spurious renewal.
/// ´claim:pnfirst:empty-epoch-recovers-the-hold´
/// ´test:unit:empty-epoch-recovers-the-hold´
#[test]
fn empty_epoch_recovers_the_hold() {
    // The floor is itself the target and the present wall. With next numeraire one, price is the floor too.
    let causes = empty_causes();
    let reply = run(&causes, &empty_record(&causes), AMPLE);
    let Conclusion::Valid {
        ledger: books,
        standing,
        schedule,
    } = reply.result.conclusion
    else {
        panic!("{:?}", reply.result)
    };
    assert_eq!(standing, []);
    assert_eq!(books.total.count.number.0, "0");
    assert_eq!(schedule.price.number.0, "3/37");
    assert_eq!(schedule.wall.boundary, causes.frame.successor);
    assert_eq!(schedule.wall.vintage, causes.frame.current);
    assert_eq!(schedule.branch.bytes, b"hold");
    assert_eq!(reply.result.reached, Part::Delivery);
    assert_eq!(reply.result.findings.len(), 12);
    let evidence = |part| {
        reply
            .result
            .findings
            .iter()
            .find(|row| row.part == part)
            .unwrap()
            .evidence
            .len()
    };
    assert_eq!(evidence(Part::Declarations), 4);
    // Without authors Allocation shows the reason `no authors` in place of a width (´tab:pnfirst:findings´).
    assert_eq!(evidence(Part::Allocation), 1);
    assert_eq!(evidence(Part::Attempts), 3);
    assert_eq!(evidence(Part::Delivery), 4);
    assert_eq!(reply.result.findings.len(), reply.result.findings.capacity());
    assert!(reply.receipt.child_work > 0);
}

/// Claim: Coverage precedes identities and settings (´tab:pnfirst:priority´).
/// Evidence: Each missing row competes with a later refusal. A wrong price fits even when its difference would overflow.
/// ´claim:pnfirst:declaration-priority´
/// ´test:unit:declaration-priority´
#[test]
fn declaration_priority() {
    let refusal = |causes, reason, field, row| {
        let result = run(causes, &empty_record(causes), AMPLE).result;
        assert_eq!(result.conclusion, Conclusion::Invalid);
        let finding = result.findings.last().unwrap();
        assert_eq!(finding.part, Part::Declarations);
        assert_eq!(finding.reason.map(Reason::code), Some(reason));
        assert_eq!(finding.place.field, field);
        assert_eq!(finding.place.row, row);
    };

    // The same subject error disproves a declaration but spoils an attempt.
    let mut wrong = empty_causes();
    wrong.present.capacity.quantity = Quantity::Ratio;
    let declaration = run(&wrong, &empty_record(&wrong), AMPLE).result;
    let causes = empty_causes();
    let mut recorded = empty_record(&causes);
    recorded.attempts[0].rung.quantity = Quantity::Count;
    let attempt = run(&causes, &recorded, AMPLE).result;
    for (result, state) in [(declaration, FindingState::Contradicted), (attempt, FindingState::Defective)] {
        let finding = result.findings.last().unwrap();
        assert_eq!(finding.reason.map(Reason::code), Some("quantity"));
        assert_eq!(finding.state, state);
    }

    let mut split = empty_causes();
    let mut spare = split.standing_rules.weights[0].clone();
    spare.name.bytes = b"Y".to_vec();
    split.standing_rules.weights.push(spare);
    split.standing_rules.masses.retain(|mass| mass.family.bytes != b"Opinion");
    refusal(&split, "range", "standing_rules.masses[Opinion]", None);

    let mut missing = empty_causes();
    missing.standing_rules.weights.clear();
    let super::PriceForm::Supplied(price) = &mut missing.present.price else {
        unreachable!()
    };
    price.number.0 = "4/37".into();
    refusal(&missing, "missing", "standing_rules.masses", Some(0));

    let mut large = empty_causes();
    let super::PriceForm::Supplied(price) = &mut large.present.price else {
        unreachable!()
    };
    price.number.0 = format!("1/1{}1", "0".repeat(1231));
    refusal(&large, "price", "present.price", None);
}

/// Claim: A deferred size refusal includes subsequent work (´rule:pnfirst:competing´).
/// Evidence: A large canonical integer reaches nrz before later values are read.
/// Returning the early snapshot loses their work. Reclassifying size as input loses the origin.
/// ´claim:pnfirst:deferred-spend´
/// ´test:unit:deferred-spend´
#[test]
fn deferred_spend() {
    let mut causes = empty_causes();
    causes.present.wall.number.0 = "9".repeat(1300);
    let reply = run(&causes, &empty_record(&causes), AMPLE);
    let Conclusion::NotEstablished { fault } = reply.result.conclusion else {
        panic!("expected an oversized operand");
    };
    assert_eq!(fault.origin, super::super::values::Origin::Backend);
    assert_eq!(fault.spent, reply.receipt.usage);
    assert_eq!(fault.child_work, reply.receipt.child_work);
}

/// Claim: A proved defect comes before an inability found earlier in the same pass (´rule:pnfirst:competing´).
/// Evidence: A misplaced kind in the attempt, a repeated key and a wrong date each follow an inability. A pass
/// that ends at the inability misses them. Without the defect the inability returns.
/// ´claim:pnfirst:check-competing-refusals´
/// ´test:unit:check-competing-refusals´
#[test]
fn check_competing_refusals() {
    use FindingState::{Contradicted, Defective, Unresolved};
    let last = |causes: &super::Causes, record: &super::Record, state, reason, field| {
        let result = run(causes, record, AMPLE).result;
        let finding = result.findings.last().unwrap();
        assert_eq!(finding.state, state);
        assert_eq!(finding.reason.map(Reason::code), Some(reason));
        assert_eq!(finding.place.field, field);
    };

    let mut unknown = empty_causes();
    unknown.frame.current.tag = 9;
    let mut record = empty_record(&unknown);
    last(&unknown, &record, Unresolved, "kind", "frame.current");
    record.attempts[0].rung.vintage.tag = 1;
    last(&unknown, &record, Defective, "kind", "record.attempts.rung");
    let rule = unknown.controller.rules[0].clone();
    unknown.controller.rules.push(rule);
    record = empty_record(&unknown);
    last(&unknown, &record, Defective, "duplicate", "controller.rules");

    let mut large = empty_causes();
    large.present.wall.number.0 = "9".repeat(2471);
    record = empty_record(&large);
    last(&large, &record, Unresolved, "size", "present.wall");
    large.standing_rules.margin.vintage = large.frame.successor.clone();
    record = empty_record(&large);
    last(&large, &record, Contradicted, "vintage", "standing_rules.margin");
}

/// Claim: A reference is content even when it is a key (´dec:pnfirst:order´).
/// Evidence: Ignore the coordinate name in this test projection only. A changed reference
/// after a permutation must name its supplied offset even when the caller's key is less.
/// ´claim:pnfirst:reference-is-content´
/// ´test:unit:reference-is-content´
#[test]
fn reference_is_content() {
    use super::{Account, Copied, Operation, leaves, sorted};
    let mut causes = empty_causes();
    causes.standing_rules.coordinates[1].family.bytes = b"Registration".to_vec();
    let mut copy = causes.clone();
    copy.standing_rules.coordinates.reverse();
    copy.standing_rules.coordinates[1].name.bytes = b"zz".to_vec();
    let own = &causes.standing_rules.coordinates;
    let rows = &copy.standing_rules.coordinates;
    let mut account = Account::new(Operation::Check, AMPLE);
    let first = sorted(&mut account, own, |row| (&row.family, None)).unwrap();
    let second = sorted(&mut account, rows, |row| (&row.family, None)).unwrap();
    let mut reader = Copied {
        account: &mut account,
        causes: &causes,
        copy: &copy,
    };
    let Err(refusal) = reader.paired(&first, &second, leaves::coordinates) else {
        panic!("changed reference accepted");
    };
    assert_eq!(refusal.fault.reason.code(), "binding");
    assert_eq!(refusal.fault.place.row, Some(1));
}

/// Claim: A count above capacity contradicts the gate (´alg:pnfirst:gates´).
/// Evidence: Inject a number of new acts just beyond the empty fixture's capacity. Reading the
/// cumulative count instead admits it. Treating a failed comparison as malformed evidence
/// changes its state even when the verdict is still Fail.
/// ´claim:pnfirst:capacity-contradiction´
/// ´test:unit:capacity-contradiction´
#[test]
fn capacity_contradiction() {
    let causes = empty_causes();
    let mut check = super::Check::new(AMPLE);
    check.account.open().unwrap();
    let Ok(mut ledger) = super::empty_ledger(&mut check.account, &causes.frame) else {
        panic!("empty ledger refused");
    };
    ledger.total.new_count.number.0 = "5".into();
    let Err(refusal) = check.capacity_and_policy(&causes, &ledger) else {
        panic!("five acts admitted to four places");
    };
    assert_eq!(check.part, Part::Capacity);
    assert_eq!(refusal.state, FindingState::Contradicted);
    assert_eq!(refusal.fault.reason.code(), "capacity");
}

/// Claim: A second author in a part retains the first finding (´alg:pnfirst:findings´).
/// Evidence: Two supplied subjects with separate comparisons precede the total, all in the room that the part
/// has paid. Indexing the findings by part loses both author rows.
/// ´claim:pnfirst:authors-retained´
/// ´test:unit:authors-retained´
#[test]
fn authors_retained() {
    use super::{Check, Comparison, Relation, compare_values, field};
    let causes = empty_causes();
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    check.begin(Part::Ledger, 3).unwrap();
    let mut actor = causes.frame.current.clone();
    actor.tag = super::Key::ACTOR;
    let place = field("entering.gross");
    let value = &causes.present.capacity;
    for byte in [1, 2] {
        actor.bytes = vec![byte];
        check.subject = Some(check.account.keep(&actor).unwrap());
        let Ok((true, test)) = compare_values(&mut check.account, place, value, Relation::LessEqual, value) else {
            panic!("equal counts refused");
        };
        assert!(check.witness(test).is_ok());
        check.establish(place);
    }
    check.establish(super::epoch("Epoch.ledger"));
    assert_eq!(check.findings.len(), check.findings.capacity());
    let [first, second, total] = check.findings.as_slice() else {
        panic!("expected two authors followed by the total");
    };
    for (row, byte) in [(first, 1), (second, 2)] {
        let [Comparison::Tested(test)] = row.evidence.as_slice() else {
            panic!("expected one comparison per author");
        };
        assert_eq!(row.subject.as_ref().unwrap().bytes, [byte]);
        assert_eq!(test.subject, row.subject);
    }
    assert!(total.subject.is_none());
    assert_eq!(total.evidence.len(), 0);
}

/// Claim: A refusal after opening carries its witness into the deciding finding (´conv:pnfirst:places´).
/// Evidence: Two rows with equal keys still need both positions. Losing the second, or leaving
/// the pair on an invalid conclusion, would leave the contradiction unexplained.
/// ´claim:pnfirst:refusal-retains-both-positions´
/// ´test:unit:refusal-retains-both-positions´
#[test]
fn refusal_retains_both_positions() {
    use super::{Check, field, invalid};
    use crate::epoch::values::{Detail, Shown, Witness};
    let mut check = Check::new(AMPLE);
    check.begin(Part::Association, 1).unwrap();
    let mut refusal = invalid(
        &check.account,
        super::at(field("entering.current"), 2),
        Reason::DUPLICATE,
        FindingState::Defective,
    );
    refusal.fault.witness = Some(Box::new(Witness {
        within: None,
        shown: Shown::Positions(2, 5),
    }));
    assert_eq!(check.stop(refusal), Conclusion::Invalid);
    let Some(Detail::Refusal(proof)) = &check.findings[0].detail else {
        panic!("missing refusal witness");
    };
    assert_eq!(proof.shown, Shown::Positions(2, 5));
}

/// Claim: A stop inside a part names the person it concerns and takes nothing from the one before (´alg:pnfirst:findings´).
/// Evidence: The second of two authors has one comparison when a debit is refused. A finding that kept the first
/// person or comparison shows. A payment refused halfway through a part still finds room for its own report.
/// ´claim:pnfirst:stop-names-its-person´
/// ´test:unit:stop-names-its-person´
#[test]
fn stop_names_its_person() {
    use super::{Check, Comparison, field};
    let mut actor = empty_causes().frame.current;
    actor.tag = super::Key::ACTOR;
    let mut midway = Check::new(AMPLE);
    midway.begin(Part::Safety, 2).unwrap();
    for byte in [1, 2] {
        actor.bytes = vec![byte];
        midway.subject = Some(midway.account.keep(&actor).unwrap());
        assert!(midway.witness(Comparison::Empty(Reason::NO_ACTS)).is_ok());
        if byte == 1 {
            midway.establish(field("present.wall"));
        }
    }
    let refused = midway.account.debit(0, u64::MAX, 0).unwrap_err();
    assert!(matches!(midway.stop(refused.into()), Conclusion::NotEstablished { .. }));
    assert_eq!((midway.findings.len(), midway.findings.capacity()), (2, 2));
    assert_eq!(midway.findings[1].subject.as_ref().unwrap().bytes, [2]);
    assert_eq!(midway.findings[1].evidence.len(), 1);

    // The opening costs one work and the first of three findings another.
    let mut tight = Check::new(Limits { work: 2, ..AMPLE });
    tight.account.open().unwrap();
    let refused = tight.begin(Part::Ledger, 3).unwrap_err();
    assert!(matches!(tight.stop(refused.into()), Conclusion::NotEstablished { .. }));
    assert_eq!((tight.findings.len(), tight.findings.capacity()), (1, 1));
    assert!(tight.findings[0].subject.is_none());
}

/// Claim: Only reached parts request finding slots (´alg:pnfirst:account´).
/// Evidence: Inspect the list on a refused opening, a refused import and two offsetting row changes.
/// ´claim:pnfirst:reached-findings´
/// ´test:unit:reached-findings´
#[test]
fn reached_findings() {
    let causes = empty_causes();
    let recorded = empty_record(&causes);
    let stopped = run(&causes, &recorded, Limits::default()).result;
    assert_eq!(stopped.reached, Part::Opening);
    assert_eq!(stopped.findings.capacity(), 0);
    assert!(matches!(stopped.conclusion, Conclusion::NotEstablished { .. }));

    let refused = run(&causes, &recorded, Limits { work: 1, ..AMPLE });
    assert!(refused.receipt.subject.is_none());
    assert_eq!(refused.result.reached, Part::Association);
    assert_eq!(refused.result.findings.capacity(), 1);

    // Offsetting omissions cannot be located from the total number of entries.
    let mut shifted = recorded;
    shifted
        .causes
        .0
        .controller
        .rules
        .retain(|rule| rule.name.bytes != b"relative-cap");
    let mut extra = shifted.causes.0.standing_rules.thresholds[0].clone();
    extra.name.bytes = b"zz".to_vec();
    shifted.causes.0.standing_rules.thresholds.push(extra);
    let association = run(&causes, &shifted, AMPLE).result;
    let refusal = association.findings.last().unwrap();
    assert_eq!(refusal.place.field, "record.causes.controller.rules");
    assert_eq!(refusal.place.row, Some(2));
    assert_eq!(association.findings.capacity(), 1);
}

fn prepared(causes: &Causes) -> (Check, Books, Units<'_>) {
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    check.account.phase(super::Phase::Verification);
    let maps = Maps::index(&mut check.account, causes).ok().unwrap();
    let books = check.books(causes, &maps).ok().unwrap();
    let units = Units {
        amount: Quantity::Amount(causes.frame.unit.clone()),
        boundary: &causes.frame.current,
    };
    (check, books, units)
}

fn frozen(causes: &Causes) -> (Check, Units<'_>, Vec<Column>) {
    let (mut check, books, units) = prepared(causes);
    check.begin(Part::Allocation, books.ledger.authors.len() + 1).unwrap();
    let columns = check.freeze(causes, &books, &units).ok().unwrap();
    (check, units, columns)
}

/// Claim: Width sees every edge and the middle column and closes with the maximum (´alg:pnwidth:join´).
/// Evidence: In the chain a reversed edge widens A and a second hop widens C. Ignoring emission widens B on the second
/// pass. In the ring each of the four edges alone sets one end of a hull. A lost or merged edge moves that end, and so
/// does a hull that only grows upwards. In the star B has the widest hull but A is the first with a width, though not in
/// the supplied order. Each person shows only their own comparison.
/// ´claim:pnfirst:one-hop-columns´
/// ´test:unit:one-hop-columns´
#[test]
fn one_hop_columns() {
    let mut causes = registrations();
    let mut third = causes.entering.gross[0].clone();
    third.actor = key(Key::ACTOR, "C");
    causes.entering.gross.push(third);
    let mut act = causes.entering.current[0].clone();
    act.author = key(Key::ACTOR, "C");
    act.identity = key(Key::ACT, "c");
    causes.entering.current.push(act);
    // The chain repeats one pair and keeps one cell of B at home.
    let chain = [(0, "B"), (0, "B"), (1, "B"), (1, "C")];
    let ring = [(0, "B"), (1, "C"), (2, "A"), (2, "B")];
    let star = [(0, "B"), (1, "A"), (1, "C"), (2, "B")];
    for (rates, emission, edges, width, expected) in [
        (["2", "1", "1"], "1", chain, "1", [("2", "2"), ("1", "2"), ("1", "1")]),
        (["0", "1", "1"], "0", chain, "0", [("0", "0"), ("1", "1"), ("1", "1")]),
        (["1", "2", "3"], "1/2", ring, "2", [("1", "3"), ("1", "3"), ("2", "3")]),
        (["1", "2", "3"], "1", star, "2", [("1", "2"), ("1", "3"), ("2", "3")]),
    ] {
        let (mut check, units, mut columns) = frozen(&causes);
        columns[0].source.emission = ratio(emission, units.boundary);
        for (column, rate) in columns.iter_mut().zip(rates) {
            column.source.rate = ratio(rate, units.boundary);
        }
        for (i, target) in edges {
            let from = &mut columns[i];
            from.cells.push(Cell {
                author: from.source.actor.clone(),
                acts: vec![key(Key::ACT, target)],
                recipient: key(Key::ACTOR, target),
                coordinates: vec![],
            });
        }
        // The fence judges by the returned number, and the finding shows a copy of it.
        let (_, returned) = check.width(&units, columns, 1, None).ok().unwrap();
        assert_eq!(returned.as_ref().map(super::Number::text), (width != "0").then_some(width));
        let close = check.findings.last().unwrap();
        assert!(close.subject.is_none());
        assert_eq!(close.evidence, []);
        let Some(Detail::Width(value)) = &close.detail else {
            panic!("missing maximum");
        };
        assert_eq!(value, &Support::Exact(Box::new(ratio(width, units.boundary))));
        let hulls: Vec<_> = check
            .findings
            .iter()
            .filter_map(|row| match &row.detail {
                Some(Detail::Allocation { hull, .. }) => {
                    assert_eq!(row.evidence.len(), 1);
                    Some((hull.lower.number.0.as_str(), hull.upper.number.0.as_str()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(hulls, expected);
    }
}

/// Claim: Exactly the binding groups Opinions (´alg:pnfirst:cells´).
/// Evidence: Including identity splits the first pair and dropping any field merges one changed pair.
/// ´claim:pnfirst:whole-binding´
/// ´test:unit:whole-binding´
#[test]
fn whole_binding() {
    let mut check = Check::new(AMPLE);
    let mut left = registrations().entering.current.remove(0);
    let mut right = left.clone();
    right.identity = key(Key::ACT, "a");
    let mut groups = |x, y| {
        runs(&mut check.account, &[], &[x, y])
            .ok()
            .unwrap()
            .into_iter()
            .map(|group| group.into_iter().map(|member| member.row).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    assert_eq!(groups(left.clone(), right.clone()), [vec![1], vec![0]]);
    left.family = key(Key::DECLARATION, "Opinion");
    right.family = left.family.clone();
    assert_eq!(groups(left.clone(), right.clone()), [vec![1, 0]]);
    // The changed act has the greater identity. With the smaller one it would come first if the key forgot the family,
    // and as no Opinion it would stand alone all the same.
    for part in 0..7 {
        let mut other = left.clone();
        match part {
            0 => other.author.bytes.push(1),
            1 => other.family = key(Key::DECLARATION, "Publish"),
            2 => other.source.bytes.push(1),
            3 => other.target.bytes.push(1),
            4 => other.incidence[0].role.bytes.push(1),
            5 => other.incidence[0].endpoint.bytes.push(1),
            _ => other.incidence[0].position += 1,
        }
        assert_eq!(groups(right.clone(), other).len(), 2, "part {part}");
    }
}

/// Claim: The point, the standing and the selected upper end are read (´alg:pnfirst:image´), (´alg:pnfirst:gates´).
/// Evidence: Recomputing the rate hides the substituted point. With standing 2 put in for A, the own rate would leave
/// 77/37 in the stamp or the safety and 114/37 at the door. A constant zero changes the left operand.
/// ´claim:pnfirst:point-and-certificate´
/// ´test:unit:point-and-certificate´
#[test]
fn point_and_certificate() {
    let causes = registrations();
    let exact = |number| Support::Exact(Box::new(ratio(number, &causes.frame.current)));
    let (one, two) = (exact("1"), exact("2"));
    let (mut check, books, units) = prepared(&causes);
    let (mut points, _) = check.allocation(&causes, &books).ok().unwrap();
    check.begin(Part::Equilibrium, points.len()).unwrap();
    let mut standing = check.equilibrium(&causes, &books, &points).ok().unwrap();
    standing[0].reduced = two.clone();
    let certificate = ratio("1", units.boundary);
    assert!(check.gates(&causes, &books, &standing, &certificate).is_ok());
    let [.., safe, _, door] = check.findings.as_slice() else {
        panic!("missing gates");
    };
    let ([Comparison::Tested(rate)], [Comparison::Tested(sum)]) = (safe.evidence.as_slice(), door.evidence.as_slice()) else {
        panic!("missing comparison");
    };
    let Some(Detail::Safety(stamps)) = &safe.detail else {
        panic!("missing stamps");
    };
    assert_eq!([&stamps[0].reduced, &rate.left, &sum.left], [&two, &two, &exact("3")]);

    points[0].number.0 = "1".into();
    check.begin(Part::Equilibrium, points.len()).unwrap();
    let Err(stop) = check.equilibrium(&causes, &books, &points) else {
        panic!("accepted another point");
    };
    assert_eq!(stop.fault.reason.code(), "identity");

    let mut record = empty_record(&causes);
    let Support::Range(range) = &mut record.attempts[0].support else {
        panic!("expected range");
    };
    range.upper.0 = "1".into();
    let reply = run(&causes, &record, AMPLE).result;
    assert!(matches!(reply.conclusion, Conclusion::Valid { .. }));
    let finding = |part| reply.findings.iter().find(|f| f.part == part).unwrap();
    let Some(Detail::Selected(rung)) = &finding(Part::Attempts).detail else {
        panic!("missing selection");
    };
    assert_eq!(rung.number.0, "1");
    let [Comparison::Tested(proof)] = finding(Part::Certificate).evidence.as_slice() else {
        panic!("missing certificate");
    };
    assert_eq!((&proof.left, &proof.right), (&one, &one));
    assert_eq!(
        (&proof.relation, &proof.verdict),
        (&super::Relation::LessEqual, &super::Verdict::Pass)
    );
}

/// Claim: The first large result names its author and operation (´tab:pnfirst:stops´).
/// Evidence: A zero balance beside an overflowing quotient exposes premature publication. A denominator that
/// fits in the rate and not, times three, in the emission exposes a stop without the comparison behind it. With
/// count two and unit one half the rate fits while doubling its odd denominator for the full value exceeds 4096 bits.
/// ´claim:pnfirst:large-rate-and-full´
/// ´test:unit:large-rate-and-full´
#[test]
fn large_rate_and_full() {
    let mut causes = registrations();
    let (mut check, mut books, _) = prepared(&causes);
    let rows = &mut books.ledger.authors;
    rows[0].columns.balance.number.0 = "0".into();
    rows[1].columns.balance.number.0 = "3".into();
    causes.present.numeraire.number.0 = format!("1/1{}", "0".repeat(1233));
    let Err(stop) = check.allocation(&causes, &books) else {
        panic!("rate fitted");
    };
    assert_eq!(check.subject, Some(key(Key::ACTOR, "B")));
    assert!(check.findings.iter().all(|f| f.part != Part::Allocation));
    assert_eq!(check.evidence, []);
    let calculation = |error: super::Refusal| {
        let proof = error.fault.witness.unwrap();
        let Shown::Calculation {
            step: operation, column, ..
        } = proof.shown
        else {
            panic!("missing operation");
        };
        (operation, column)
    };
    assert_eq!(calculation(stop), ("divide", Some("rate")));

    let causes = registrations();
    let (mut check, mut books, _) = prepared(&causes);
    books.ledger.authors[1].columns.balance.number.0 = format!("1/5{}1", "0".repeat(1231));
    let Err(stop) = check.allocation(&causes, &books) else {
        panic!("emission fitted");
    };
    assert_eq!(check.subject, Some(key(Key::ACTOR, "B")));
    let [Comparison::Tested(proof)] = check.evidence.as_slice() else {
        panic!("expected the one comparison of B");
    };
    assert_eq!(proof.subject, check.subject);
    assert_eq!(proof.verdict, super::Verdict::Fail);
    assert_eq!(calculation(stop), ("divide", Some("emission")));

    let mut causes = registrations();
    let mut update = causes.entering.current[1].clone();
    update.identity = key(Key::ACT, "c");
    update.act_references.push(key(Key::ACT, "a"));
    causes.entering.current.push(update);
    causes.present.numeraire.number.0 = "1/2".into();
    // Two charges of one half make emission divide by one, isolating the product in equilibrium.
    let super::PriceForm::Supplied(price) = &mut causes.present.price else {
        unreachable!()
    };
    price.number.0 = "1/2".into();
    let (mut check, mut books, _) = prepared(&causes);
    books.ledger.authors[0].columns.balance.number.0 = format!("1/1{}1", "0".repeat(1232));
    let (points, _) = check.allocation(&causes, &books).ok().unwrap();
    check.begin(Part::Equilibrium, points.len()).unwrap();
    let Err(stop) = check.equilibrium(&causes, &books, &points) else {
        panic!("full standing fitted");
    };
    assert_eq!(calculation(stop), ("multiply", Some("full")));
}

/// Claim: Each Opinion needs its own two bounded coordinates (´alg:pnfirst:subject´), (´conv:pnfirst:witness´).
/// Evidence: Missing or extra names stop before the comparisons. A bad bound follows the two numeraires, floor
/// and both receipts in actor order. The failed comparison names nobody and precedes even a wrong source.
/// ´claim:pnfirst:own-coordinates´
/// ´test:unit:own-coordinates´
#[test]
fn own_coordinates() {
    use super::{ActField, Relation, Tested, Verdict, Witness, at, field};
    use crate::epoch::values::Named;
    let (polarity, reaction) = (("polarity", "0"), ("reaction", "0"));
    for (family, pairs, reason, wrong) in [
        ("Opinion", vec![reaction], "missing", "polarity"),
        ("Opinion", vec![polarity], "missing", "reaction"),
        ("Opinion", vec![reaction, ("note", "0"), polarity], "extra", "note"),
        ("Registration", vec![polarity], "extra", "polarity"),
        ("Opinion", vec![("polarity", "3/2"), reaction], "range", "polarity"),
        ("Opinion", vec![polarity, ("reaction", "-3/2")], "range", "reaction"),
    ] {
        let mut causes = registrations();
        let number = |text| ratio(text, &causes.frame.current);
        let mut act = causes.entering.current[1].clone();
        act.identity = key(Key::ACT, "c");
        act.family = key(Key::DECLARATION, family);
        for (name, text) in pairs {
            act.mandatory.push(Named {
                name: key(Key::DECLARATION, name),
                value: number(text),
            });
        }
        let [left, right] = if wrong == "polarity" { ["3/2", "1"] } else { ["-1", "-3/2"] };
        let bound = Comparison::Tested(Tested {
            subject: None,
            left: Support::Exact(Box::new(number(left))),
            relation: Relation::LessEqual,
            right: Support::Exact(Box::new(number(right))),
            verdict: Verdict::Fail,
        });
        let mut expected = Vec::new();
        if reason == "range" {
            let comparison = |subject, left, relation, right| {
                Comparison::Tested(Tested {
                    subject,
                    left: Support::Exact(Box::new(left)),
                    relation,
                    right: Support::Exact(Box::new(right)),
                    verdict: Verdict::Pass,
                })
            };
            for unit in [&causes.present.numeraire, &causes.controller.next_numeraire] {
                let mut zero = unit.clone();
                zero.number.0 = "0".into();
                expected.push(comparison(None, unit.clone(), Relation::Greater, zero));
            }
            expected.push(comparison(
                None,
                causes.controller.floor.clone(),
                Relation::LessEqual,
                causes.present.wall.clone(),
            ));
            for row in causes.entering.gross.iter().rev() {
                let mut zero = row.amount.clone();
                zero.number.0 = "0".into();
                expected.push(comparison(
                    Some(row.actor.clone()),
                    row.amount.clone(),
                    Relation::GreaterEqual,
                    zero,
                ));
            }
            expected.push(bound);
            if wrong == "reaction" {
                act.source = key(Key::ACTOR, "B");
            }
        }
        causes.entering.current.push(act);
        let reply = run(&causes, &empty_record(&causes), AMPLE).result;
        let last = reply.findings.last().unwrap();
        assert_eq!(last.reason.map(Reason::code), Some(reason));
        assert_eq!(last.place, at(field("entering.current.mandatory"), 2));
        assert_eq!(last.evidence, expected);
        let within = Some(ActField::Coordinate {
            family: key(Key::DECLARATION, family),
            name: key(Key::DECLARATION, wrong),
        });
        let shown = Shown::Row;
        assert_eq!(last.detail, Some(Detail::Refusal(Box::new(Witness { within, shown }))));
    }
}

/// Claim: A failed fold belongs to its author even after a solvent zero balance (´alg:pnfirst:cells´).
/// Evidence: Supplied order separates the terms. Both sums overflow at the same identity and would fit again
/// after the next one. Without the first polarity only the reaction overflows there, and adding all polarities first
/// would stop later. Reversing the column order or discarding a failed emission comparison changes the refusal.
/// ´claim:pnfirst:fold-stop´
/// ´test:unit:fold-stop´
#[test]
fn fold_stop() {
    use super::{Verdict, at, field};
    use crate::epoch::values::Named;
    let mut causes = registrations();
    let mut opinion = causes.entering.current[0].clone();
    opinion.family = key(Key::DECLARATION, "Opinion");
    let digits = "0".repeat(631);
    for (name, amount) in [
        ("e", format!("-1/1{digits}0")),
        ("c", format!("1/1{digits}0")),
        ("d", format!("1/1{digits}1")),
    ] {
        opinion.identity = key(Key::ACT, name);
        opinion.mandatory = ["reaction", "polarity"]
            .map(|label| Named {
                name: key(Key::DECLARATION, label),
                value: ratio(&amount, &causes.frame.current),
            })
            .into();
        causes.entering.current.insert(0, opinion.clone());
    }
    for first in ["polarity", "reaction"] {
        if first == "reaction" {
            causes.entering.current[1].mandatory[1].value.number.0 = "0".into();
        }
        let (mut check, mut books, _) = prepared(&causes);
        books.ledger.authors[1].columns.balance.number.0 = "0".into();
        let Err(stop) = check.allocation(&causes, &books) else {
            panic!("lost the intermediate sum");
        };
        assert_eq!(stop.fault.place, at(field("entering.current.mandatory"), 0));
        assert_eq!(stop.fault.reason.code(), "size");
        let shown = stop.fault.witness.unwrap().shown;
        let Shown::Calculation {
            step: operation,
            column,
            term,
        } = shown
        else {
            panic!("missing operation");
        };
        assert_eq!((operation, column, term), ("add", Some(first), None));
        assert!(check.findings.iter().all(|finding| finding.part != Part::Allocation));
        assert_eq!(check.subject, Some(key(Key::ACTOR, "B")));
        let [Comparison::Tested(proof)] = check.evidence.as_slice() else {
            panic!("lost the comparison");
        };
        assert_eq!(proof.subject, check.subject);
        assert_eq!(proof.verdict, Verdict::Fail);
    }
}

/// Claim: The first identity orders a whole cell; only the final pair selects the recipient (´alg:pnfirst:cells´).
/// Evidence: The sums are −3/2 and 3/2. Without a clip they show, and early clipping would give reaction 1/2. Reading
/// the first act or the reaction alone would send it to B. So would polarity alone, or a zero taken as positive,
/// for the sums 1/2 and 0 of a second pair. With a positive reaction this pair goes outward together despite zero
/// emission and two zero individual weights (´alg:pnfirst:recipient´).
/// ´claim:pnfirst:ordered-home-cell´
/// ´test:unit:ordered-home-cell´
#[test]
fn ordered_home_cell() {
    use crate::epoch::values::Named;
    let mut causes = registrations();
    let mut opinion = causes.entering.current[1].clone();
    opinion.family = key(Key::DECLARATION, "Opinion");
    opinion.target = key(Key::PROFILE, "B");
    opinion.incidence[0].endpoint = opinion.target.clone();
    for (name, x, y) in [("0", "1/2", "1"), ("c", "-1", "1"), ("d", "-1", "-1/2")] {
        opinion.identity = key(Key::ACT, name);
        opinion.mandatory = [("reaction", y), ("polarity", x)]
            .map(|(label, n)| Named {
                name: key(Key::DECLARATION, label),
                value: ratio(n, &causes.frame.current),
            })
            .into();
        causes.entering.current.insert(0, opinion.clone());
    }
    let reply = run(&causes, &empty_record(&causes), AMPLE).result;
    // Five acts exceed capacity four although three cells would fit.
    assert_eq!(reply.findings.last().unwrap().reason.map(Reason::code), Some("capacity"));
    let (mut check, books, _) = prepared(&causes);
    assert!(check.allocation(&causes, &books).is_ok());
    let first = check.findings.iter().find(|row| row.part == Part::Allocation).unwrap();
    let Some(Detail::Allocation { cells, .. }) = &first.detail else {
        panic!("no home cells");
    };
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0].acts, ["0", "c", "d"].map(|id| key(Key::ACT, id)));
    assert_eq!(cells[1].acts, [key(Key::ACT, "a")]);
    assert_eq!(cells[0].recipient, key(Key::ACTOR, "A"));
    let pair: Vec<_> = cells[0]
        .coordinates
        .iter()
        .map(|r| (r.name.bytes.as_slice(), r.value.number.0.as_str()))
        .collect();
    assert_eq!(pair, [(b"polarity".as_slice(), "-1"), (b"reaction".as_slice(), "1")]);

    causes.entering.current.remove(0);
    causes.entering.current[0].mandatory[1].value.number.0 = "0".into();
    causes.entering.current[1].mandatory[0].value.number.0 = "-1".into();
    let (mut check, books, _) = prepared(&causes);
    assert!(check.allocation(&causes, &books).is_ok());

    causes.entering.current[1].mandatory[0].value.number.0 = "0".into();
    let (mut check, mut books, _) = prepared(&causes);
    books.ledger.authors[0].columns.balance.number.0 = "0".into();
    assert!(check.allocation(&causes, &books).is_ok());
    let first = check.findings.iter().find(|row| row.part == Part::Allocation).unwrap();
    let Some(Detail::Allocation { cells, source, .. }) = &first.detail else {
        panic!("lost the outgoing cell");
    };
    assert_eq!(cells[0].recipient, key(Key::ACTOR, "B"));
    assert_eq!(cells[0].acts, [key(Key::ACT, "0"), key(Key::ACT, "c")]);
    assert_eq!(source.emission.number.0, "0");
    let [Comparison::Tested(proof)] = first.evidence.as_slice() else {
        panic!("missing emission test");
    };
    assert_eq!(proof.verdict, super::Verdict::Fail);
}

/// Claim: The shared hop pays for both scans, and wherever its budget ends the stop belongs to nobody (´dec:pnfirst:hop´).
/// Evidence: Stop just before and at the first emission, then the first incoming rate. An unpaid row moves the earlier
/// stop into the arithmetic loan. Then let each budget pay for the step that stopped the one before. The last one ends
/// after the wide hull of A is known, so a comparison of its ends kept as evidence shows there.
/// ´claim:pnfirst:hop-payments´
/// ´test:unit:hop-payments´
#[test]
fn hop_payments() {
    use super::{
        Account, FaultKind, Operation, Verdict,
        books::{Ends, gather, seeds},
        epoch,
    };

    let causes = registrations();
    let hop = || {
        let (check, units, mut columns) = frozen(&causes);
        let b = &mut columns[1];
        b.cells.push(Cell {
            author: b.source.actor.clone(),
            acts: vec![key(Key::ACT, "c")],
            recipient: key(Key::ACTOR, "A"),
            coordinates: vec![],
        });
        (check, units, columns)
    };
    let (account, width) = (epoch("account"), epoch("Epoch.width"));
    // The place of a stop in the hop and the work that pays for its step, or nothing once the finding of A begins.
    let stopped = |work| {
        let (mut check, units, columns) = hop();
        check.account = Account::new(Operation::Check, Limits { work, ..AMPLE });
        let Err(stop) = check.width(&units, columns, 1, None) else {
            panic!("work covered the first personal finding");
        };
        let (place, spent) = (stop.fault.place, stop.fault.spent.work);
        let FaultKind::ResourceExhausted(short) = stop.fault.kind else {
            panic!("expected a limit");
        };
        assert!(matches!(check.stop(stop), Conclusion::NotEstablished { .. }));
        let [.., ledger, last] = check.findings.as_slice() else {
            panic!("lost the ledger");
        };
        assert!(matches!(ledger.detail, Some(Detail::Totals(_))));
        assert_eq!((last.part, last.state), (Part::Allocation, FindingState::Unresolved));
        if last.subject.is_some() {
            let [Comparison::Tested(own)] = last.evidence.as_slice() else {
                panic!("named a person in the hop");
            };
            assert_eq!(own.verdict, Verdict::Pass);
            return None;
        }
        assert_eq!(last.evidence, []);
        assert!([account, width].contains(&place));
        Some((place, spent + short.requested))
    };

    let (_, _, columns) = hop();
    let mut emission = Account::new(Operation::Check, AMPLE);
    assert_eq!(gather(&mut emission, &columns, None).ok().unwrap(), [(0, 1)]);
    for _ in &columns {
        emission.row::<Ends<'_>>().unwrap();
    }
    super::literal(&mut emission, width, "0").unwrap();
    emission.visit().unwrap();
    let mut rate = Account::new(Operation::Check, AMPLE);
    gather(&mut rate, &columns, None).ok().unwrap();
    seeds(&mut rate, &columns).ok().unwrap();
    for _ in &columns {
        rate.row::<Ends<'_>>().unwrap();
        rate.visit().unwrap();
    }
    // Visit the hop and the only edge before comparing its lower end.
    rate.debit(0, 0, 2).unwrap();
    for paid in [emission, rate] {
        let work = paid.usage().work;
        assert_eq!(stopped(work - 1).unwrap().0, account);
        assert_eq!(stopped(work).unwrap().0, width);
    }

    let mut work = 0;
    while let Some((_, next)) = stopped(work) {
        assert!(next > work);
        work = next;
    }
    assert!(stopped(work - 1).is_some());
}

/// Claim: A standing whose lower end is the wall passes, and one that reaches the wall only from below stays undecided
/// (´verif:pnwidth:safety´).
/// Evidence: A strict test of the lower end loses the first contact, a weak rejection by the upper end the second. The
/// comparison shows both ends every time.
/// ´claim:pnwidth:wall-contact´
/// ´test:unit:wall-contact´
#[test]
fn wall_contact() {
    use super::Verdict::{Fail, Indecisive, Pass};
    use super::{Fraction, RangeSupport};
    let causes = registrations();
    let now = &causes.frame.current;
    for (low, high, expected) in [("0", "1/20", Fail), ("0", "3/37", Indecisive), ("3/37", "1", Pass)] {
        let (mut check, books, _) = prepared(&causes);
        let (points, _) = check.allocation(&causes, &books).ok().unwrap();
        check.begin(Part::Equilibrium, points.len()).unwrap();
        let mut rows = check.equilibrium(&causes, &books, &points).ok().unwrap();
        let rate = Support::Range(Box::new(RangeSupport {
            quantity: Quantity::Ratio,
            boundary: now.clone(),
            vintage: now.clone(),
            lower: Fraction(low.into()),
            upper: Fraction(high.into()),
        }));
        rows[1].reduced = rate.clone();
        let result = check.gates(&causes, &books, &rows, &ratio("0", now));
        assert_eq!(result.is_ok(), expected == Pass);
        let evidence = if let Err(stop) = result {
            assert_eq!(stop.fault.reason.code(), "safety");
            &check.evidence
        } else {
            &check.findings.iter().rev().find(|f| f.part == Part::Safety).unwrap().evidence
        };
        let [Comparison::Tested(test)] = evidence.as_slice() else {
            panic!("missing personal comparison");
        };
        assert_eq!((&test.left, &test.verdict), (&rate, &expected));
    }
}

/// Claim: Every full standing is formed before the first finding of a person. Equal recovered ends become Exact, while the
/// own pair beside a claim stays a Range (´verif:pnwidth:standing´).
/// Evidence: The rows of F run against the Actor order, so a place counted along the claims shows. Take back the last
/// payments until only the first comparison of B is paid. It has to stay, beside the finding of A from the full run. If
/// only the last product is too large, B is named and A has no finding.
/// ´claim:pnwidth:personal-pairs´
/// ´test:unit:personal-pairs´
#[test]
fn personal_pairs() {
    use super::image::Proved;
    use crate::epoch::{
        fixtures::{fraction, value},
        values::{Pair, RangeSupport, TrialRow},
    };
    let mut causes = registrations();
    causes.present.numeraire.number = fraction("2");
    let now = &causes.frame.current;
    let pair = |low, high| Pair {
        lower: fraction(low),
        upper: fraction(high),
    };
    let range = |quantity, lower, upper| RangeSupport {
        quantity,
        boundary: now.clone(),
        vintage: now.clone(),
        lower: fraction(lower),
        upper: fraction(upper),
    };
    let claims = ["A", "B"].map(|name| TrialRow {
        actor: key(Key::ACTOR, name),
        point: ratio("1", now),
        range: range(Quantity::Ratio, "0", "1"),
    });
    let issue = |input: &Causes, storage, high| {
        let (mut check, books, _) = prepared(&causes);
        check.account = super::Account::new(super::Operation::Check, Limits { storage, ..AMPLE });
        check.begin(Part::Equilibrium, 2).unwrap();
        let proof = Proved {
            ranges: vec![pair("1", "1"), pair("1/2", high)],
            pairs: vec![pair("1", "1"), pair("2/3", "7/10")],
        };
        let result = check.standings(input, &books, &claims, &proof);
        (check, result)
    };
    let (check, rows) = issue(&causes, u64::MAX, "3/4");
    let rows = rows.ok().unwrap();
    assert_eq!(rows[0].reduced, Support::Exact(Box::new(ratio("1", now))));
    let money = Quantity::Amount(causes.frame.unit.clone());
    let two = value(money.clone(), "2", now, now);
    assert_eq!(rows[0].full, Support::Exact(Box::new(two)));
    assert_eq!(
        rows[1].reduced,
        Support::Range(Box::new(range(Quantity::Ratio, "1/2", "3/4")))
    );
    assert_eq!(rows[1].full, Support::Range(Box::new(range(money, "1", "3/2"))));
    let [.., first, last] = check.findings.as_slice() else {
        panic!("missing standings");
    };
    assert_eq!((first.place.row, last.place.row), (Some(1), Some(0)));
    let [Comparison::Tested(x), Comparison::Tested(y)] = first.evidence.as_slice() else {
        panic!("missing proof");
    };
    let singleton = Support::Range(Box::new(range(Quantity::Ratio, "1", "1")));
    assert_eq!((&x.right, &y.left), (&singleton, &singleton));
    let mut storage = check.account.usage().storage;
    loop {
        let (cut, result) = issue(&causes, storage - 1, "3/4");
        let stop = result.err().unwrap();
        assert_eq!(cut.subject, Some(claims[1].actor.clone()));
        if cut.evidence.len() == 1 {
            assert_eq!(cut.evidence, last.evidence[..1]);
            assert_eq!(cut.findings.last(), Some(first));
            break;
        }
        storage = stop.fault.spent.storage;
    }
    let mut huge = causes.clone();
    huge.present.numeraire.number.0 = format!("1{}", "0".repeat(1233));
    let (failed, result) = issue(&huge, u64::MAX, "10");
    let stop = result.err().unwrap();
    assert_eq!(stop.fault.reason.code(), "size");
    assert_eq!(stop.fault.place.row, Some(0));
    let product = super::Shown::Calculation {
        step: "multiply",
        column: Some("full"),
        term: None,
    };
    assert_eq!(stop.fault.witness.as_ref().map(|witness| &witness.shown), Some(&product));
    assert_eq!(failed.subject, Some(claims[1].actor.clone()));
    assert_eq!(failed.findings.len(), check.findings.len() - 2);
}

/// Claim: The entry judges descent before support (´alg:pnwidth:rungs´), and the passed comparisons stand until the
/// failed one is paid that replaces them (´conv:pnfirst:witness´).
/// Evidence: The entry accepts (1,2/3,1/3,0). With the middle two exchanged it has to end at the second of them,
/// with that comparison alone. One byte less refuses its row. The four of Declarations then have to stand. With
/// descent restored, 25/32 must fail settings even though this empty epoch takes only the first strength.
/// ´claim:pnwidth:entry-rungs´
/// ´test:unit:entry-rungs´
#[test]
fn entry_rungs() {
    let mut causes = empty_causes();
    let now = &causes.frame.current;
    causes.standing_rules.rungs = ["1", "2/3", "1/3", "0"].map(|s| ratio(s, now)).to_vec();
    let record = empty_record(&causes);
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let reply = super::probe::settings(check.account, &causes, &record);
    assert!(reply.result.1.is_ok());
    let last = |input: &Causes, storage| {
        let reply = run(input, &empty_record(input), Limits { storage, ..AMPLE });
        let finding = reply.result.findings.last().unwrap();
        let seen = (finding.reason.map(Reason::code), finding.place.row, finding.evidence.len());
        (seen, reply.receipt.usage.storage)
    };
    let reply = run(&causes, &record, AMPLE);
    assert!(matches!(reply.result.conclusion, Conclusion::Valid { .. }));
    causes.standing_rules.rungs.swap(1, 2);
    let (seen, spent) = last(&causes, AMPLE.storage);
    assert_eq!(seen, (Some("order"), Some(2), 1));
    assert_eq!(last(&causes, spent - 1).0, (Some("limit"), None, 4));
    causes.standing_rules.rungs[1] = ratio("25/32", &causes.frame.current);
    assert_eq!(last(&causes, AMPLE.storage).0, (Some("setting"), Some(1), 4));
}

/// Claim: Three strengths share one gain and pay for all findings before the first visit (´alg:pnwidth:ladder´),
/// (´alg:pnwidth:prefix´).
/// Evidence: Three straddles spend less than two loans for the first gain alone at the same wall, and each extra question
/// would repeat that loan. One byte short of three rows, even the first visit must wait. Two attempts need three rows as
/// well, the last for the missing one, so paying only for the attempts given goes on to that visit.
/// ´claim:pnwidth:prefix-payment´
/// ´test:unit:prefix-payment´
#[test]
fn prefix_payment() {
    use crate::epoch::fixtures::fraction;
    let mut causes = empty_causes();
    let now = &causes.frame.current;
    causes.standing_rules.rungs = ["1", "2/3", "1/3", "0"].map(|s| ratio(s, now)).to_vec();
    let mut record = empty_record(&causes);
    let mut row = record.attempts[0].clone();
    let Support::Range(range) = &mut row.support else {
        panic!("missing range");
    };
    range.upper = fraction("4");
    record.attempts = vec![row; 3];
    for (attempt, rung) in record.attempts.iter_mut().zip(&causes.standing_rules.rungs) {
        attempt.rung = rung.clone();
    }
    let ask = |input: &super::Record, storage| {
        let mut check = Check::new(Limits { storage, ..AMPLE });
        let width = super::literal(&mut check.account, super::epoch("Epoch.width"), "1/10").unwrap();
        let before = check.account.usage();
        let answer = check.attempts(&causes, input, Some(&width)).ok();
        (answer, check.findings.len(), before, check.account.reply(()).receipt)
    };
    let (answer, rows, before, spent) = ask(&record, AMPLE.storage);
    assert_eq!(
        (answer.map(|(v, q)| (v.number, q)), rows),
        (Some((fraction("0"), fraction("0"))), 3)
    );
    let bytes = u64::try_from(size_of::<super::Finding>()).unwrap();
    let mut cut = record.clone();
    cut.attempts.pop();
    for input in [&record, &cut] {
        let (answer, rows, _, stop) = ask(input, before.storage + 3 * bytes - 1);
        assert_eq!((answer, rows, stop.usage.work), (None, 0, before.work + 2));
    }
    let mut check = Check::new(AMPLE);
    let wall = super::number(&mut check.account, super::field("present.wall"), &causes.present.wall).unwrap();
    super::verifier::gain(&wall, 64, &mut check.account).unwrap().unwrap();
    let one = check.account.reply(()).receipt.child_work;
    assert!((one..2 * one).contains(&spent.child_work));
}

/// Claim: Nothing is left to pay once the attempt has its finding, whether a trial follows or not (´tab:pnfirst:findings´).
/// Evidence: Both widths select one and return the published upper end. A late copy of either value would leave a
/// completed finding beside the stop one byte short.
/// ´claim:pnwidth:attempt-paid-first´
/// ´test:unit:attempt-paid-first´
#[test]
fn attempt_paid_first() {
    use crate::epoch::fixtures::fraction;
    let causes = registrations();
    let mut record = empty_record(&causes);
    let Support::Range(support) = &mut record.attempts[0].support else {
        panic!("missing attempt");
    };
    let upper = fraction("13/24");
    support.upper = upper.clone();
    let place = super::epoch("Epoch.width");
    for width in [None, Some("4/75")] {
        let ask = |storage| {
            let mut check = Check::new(Limits { storage, ..AMPLE });
            let width = width.map(|text| super::literal(&mut check.account, place, text).unwrap());
            let answer = check.attempts(&causes, &record, width.as_ref()).ok();
            let answer = answer.map(|(selected, q)| (selected.number, q));
            (answer, check.findings.len(), check.account.usage().storage)
        };
        let (answer, findings, storage) = ask(AMPLE.storage);
        assert_eq!(
            (answer, findings),
            (Some((fraction("1"), upper.clone())), 1),
            "width {width:?}"
        );
        let (answer, findings, _) = ask(storage - 1);
        assert_eq!((answer, findings), (None, 0), "width {width:?}");
    }
}

/// Two old Registrations whose charges consume the whole entering gross (´alg:pnsecond:books´).
fn carried_registrations() -> Causes {
    use crate::epoch::{fixtures::value, values::PriorAmounts};
    let mut causes = registrations();
    let now = &causes.frame.current;
    causes.entering.prior = std::mem::take(&mut causes.entering.current);
    for row in &mut causes.entering.gross {
        row.amount.number.0 = "3/37".into();
        causes.entering.prior_amounts.push(PriorAmounts {
            actor: row.actor.clone(),
            gross: value(Quantity::Amount(causes.frame.unit.clone()), "3/37", now, now),
            debit: row.amount.clone(),
        });
    }
    causes
}

/// Claim: The certificate still applies with no fresh acts (´alg:pnsecond:gates´).
/// Evidence: Both registrants have exhausted their funds. Charging either again fails solvency, testing safety
/// refuses their zero rates, and declaring the whole suffix empty loses the certificate comparison.
/// ´claim:pnsecond:silent-certificate´
/// ´test:unit:silent-certificate´
#[test]
fn silent_certificate() {
    let causes = carried_registrations();
    let now = &causes.frame.current;
    let (mut check, books, _) = prepared(&causes);
    let total = &books.ledger.total;
    assert_eq!(total.count.number.0, "2");
    assert_eq!(total.new_count.number.0, "0");
    assert_eq!(total.balance.number.0, "0");
    assert_eq!(books.ledger.acts.len(), 0);
    let (points, width) = check.allocation(&causes, &books).ok().unwrap();
    assert!(width.is_none());
    check.begin(Part::Equilibrium, 2).unwrap();
    let rows = check.equilibrium(&causes, &books, &points).ok().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(check.gates(&causes, &books, &rows, &ratio("1", now)).is_ok());
    let end = &check.findings[check.findings.len() - 3..];
    assert_eq!(end[0].part, Part::Certificate);
    assert!(matches!(end[0].evidence.as_slice(), [Comparison::Tested(_)]));
    assert_eq!(end[1].reason.map(Reason::code), Some("no acts"));
    assert!(matches!(end[2].evidence.as_slice(), [Comparison::Empty(Reason::NO_ACTS)]));
}

/// Claim: A held price may start a complete epoch without writers (´tab:pnsecond:who´).
/// Evidence: Width vanishes in both isolated profiles. Dropping the catalogue would also give zero width,
/// but would lose both persons, and skipping the certificate would lose its operands.
/// ´claim:pnsecond:quiet-call´
/// ´test:unit:quiet-call´
#[test]
fn quiet_call() {
    let causes = carried_registrations();
    let mut record = empty_record(&causes);
    record.causes.0.entering.prior.reverse();
    record.causes.0.entering.prior_amounts.reverse();
    let result = run(&causes, &record, AMPLE).result;
    let Conclusion::Valid { ledger, standing, .. } = result.conclusion else {
        panic!("{:?}", result.findings.last())
    };
    assert_eq!(ledger.authors.len(), 2);
    assert_eq!(standing.len(), 2);
    assert_eq!(ledger.total.prior_count.number.0, "2");
    assert_eq!(ledger.total.debit.number.0, "6/37");
    assert_eq!(ledger.total.charge.number.0, "0");
    assert_eq!(ledger.total.balance.number.0, "0");
}

/// Write the separate declarations of (´ex:pnsecond:causes´), including the carried price at the later instant.
fn taking_back(later: bool) -> Causes {
    use crate::epoch::{
        fixtures::value,
        values::{Completion, Named, PriceForm, PriorAmounts},
    };
    let mut c = registrations();
    for (anchor, act) in c.frame.anchors.iter_mut().zip(&mut c.entering.current) {
        let name = if anchor.actor == key(Key::ACTOR, "A") { "PA" } else { "PB" };
        anchor.profile = key(Key::PROFILE, name);
        act.target = anchor.profile.clone();
        act.incidence[0].endpoint = anchor.profile.clone();
    }
    let now = &c.frame.current;
    let past = key(Key::BOUNDARY, "t");
    let money = |n| value(Quantity::Amount(c.frame.unit.clone()), n, now, now);
    for (row, amount) in c.entering.gross.iter_mut().zip(["80/37", "3/37"]) {
        row.amount = money(amount);
    }
    let mut opinion = c.entering.current[0].clone();
    opinion.family = key(Key::DECLARATION, "Opinion");
    opinion.target = c.frame.anchors[1].profile.clone();
    opinion.incidence[0].endpoint = opinion.target.clone();
    for (identity, sign) in [("c", "1"), ("d", "-1")] {
        opinion.identity = key(Key::ACT, identity);
        opinion.mandatory = ["polarity", "reaction"]
            .map(|name| Named {
                name: key(Key::DECLARATION, name),
                value: ratio(sign, now),
            })
            .into();
        if identity == "c" || later {
            c.entering.current.push(opinion.clone());
        }
    }
    if later {
        c.entering.prior = c.entering.current.drain(..3).collect();
        for act in &mut c.entering.prior {
            act.completion = Completion::Complete(past.clone());
            for row in &mut act.mandatory {
                row.value.vintage = past.clone();
            }
        }
        for (row, amount) in c.entering.gross.iter().zip(["6/37", "3/37"]) {
            c.entering.prior_amounts.push(PriorAmounts {
                actor: row.actor.clone(),
                gross: row.amount.clone(),
                debit: money(amount),
            });
        }
        c.present.wall = ratio("33/370", now);
        c.present.price = PriceForm::Supplied(value(Quantity::AmountPerAct(c.frame.unit.clone()), "33/370", now, now));
    }
    c
}

/// The two hand images are fixed before any calculation (´ex:pnsecond:first´), (´ex:pnsecond:second´).
fn hand(c: &Causes, later: bool) -> super::Record {
    use crate::epoch::{
        fixtures::fraction,
        values::{Image, RangeSupport, ZeroRow},
    };
    let mut record = empty_record(c);
    if !later {
        let now = &c.frame.current;
        let range = |lo, hi| RangeSupport {
            quantity: Quantity::Ratio,
            boundary: now.clone(),
            vintage: now.clone(),
            lower: fraction(lo),
            upper: fraction(hi),
        };
        record.attempts[0].support = Support::Range(Box::new(range("7", "8")));
        record.image = Image::ZeroAnchor(vec![
            ZeroRow {
                actor: key(Key::ACTOR, "A"),
                range: range("49/100", "1/2"),
            },
            ZeroRow {
                actor: key(Key::ACTOR, "B"),
                range: range("1", "1"),
            },
        ]);
    }
    record
}

/// Claim: Opposite Opinions cancel without a second payment for c (´tab:pnsecond:ledger´).
/// Evidence: The two supplied records require different image tags. Omitting either Opinion, repricing history, asking
/// silent A for safety or counting the earlier acts of B at the door changes a displayed figure or defeats delivery.
/// ´claim:pnsecond:hand-deliveries´
/// ´test:unit:hand-deliveries´
#[test]
fn hand_deliveries() {
    for later in [false, true] {
        let causes = taking_back(later);
        let mut record = hand(&causes, later);
        record.causes.0.entering.prior.reverse();
        record.causes.0.entering.current.reverse();
        record.causes.0.entering.prior_amounts.reverse();
        let reply = run(&causes, &record, AMPLE);
        assert!(reply.receipt.usage.work > reply.receipt.child_work);
        let Conclusion::Valid {
            ledger,
            standing,
            schedule,
        } = reply.result.conclusion
        else {
            panic!("later={later} {:?}", reply.result.findings.last())
        };
        assert_eq!(standing.len(), 2);
        let total = &ledger.total;
        assert_eq!(total.count.number.0, if later { "4" } else { "3" });
        assert_eq!(total.new_count.number.0, if later { "1" } else { "3" });
        assert_eq!(total.balance.number.0, if later { "707/370" } else { "2" });
        assert_eq!(schedule.price.number.0, if later { "3/37" } else { "33/370" });
        if later {
            assert_eq!(ledger.acts.len(), 1);
            assert_eq!(ledger.acts[0].act, key(Key::ACT, "d"));
            let b = &ledger.authors[1].columns;
            assert_eq!(b.prior_count.number.0, "2");
            assert_eq!(b.prior_debit.number.0, "6/37");
            assert_eq!(b.increment.number.0, "0");
            assert_eq!(b.charge.number.0, "33/370");
            assert_eq!(b.debit.number.0, "93/370");
            assert_eq!(b.count.number.0, "3");
            let safety: Vec<_> = reply.result.findings.iter().filter(|f| f.part == Part::Safety).collect();
            assert_eq!(safety.len(), 1);
            assert_eq!(safety[0].subject, Some(key(Key::ACTOR, "B")));
            assert_eq!(
                standing[0].reduced,
                Support::Exact(Box::new(ratio("0", &causes.frame.current)))
            );
            assert_eq!(
                standing[1].reduced,
                Support::Exact(Box::new(ratio("707/1110", &causes.frame.current)))
            );
            let door = reply.result.findings.iter().find(|f| f.part == Part::Door).unwrap();
            let [Comparison::Tested(sum)] = door.evidence.as_slice() else {
                panic!("missing sum")
            };
            assert_eq!(sum.left, standing[1].reduced);
        }
    }
}

/// Claim: The cell keeps both supplied positions even with counts and order opposed (´alg:pnsecond:cells´).
/// Evidence: With the newer act first by identity and both at offset zero, erasing the list label gives the
/// same address twice. Splitting at the catalogue boundary instead leaves only singleton groups.
/// ´claim:pnsecond:one-run´
/// ´test:unit:one-run´
#[test]
fn one_run() {
    let mut c = taking_back(true);
    c.entering.prior.reverse();
    c.entering.current[0].identity = key(Key::ACT, "0");
    let mut check = Check::new(AMPLE);
    let groups = runs(&mut check.account, &c.entering.prior, &c.entering.current).ok().unwrap();
    assert_eq!(groups.len(), 3);
    let pair = groups.iter().find(|run| run.len() == 2).unwrap();
    assert_eq!((pair[0].prior, pair[0].row), (false, 0));
    assert_eq!((pair[1].prior, pair[1].row), (true, 0));
    assert_eq!(pair[0].act.identity, key(Key::ACT, "0"));
    assert_eq!(pair[1].act.identity, key(Key::ACT, "c"));
}

/// Claim: An old Opinion reaches a person who registers only now (´alg:pnsecond:cells´), (´tab:pnsecond:variants´).
/// Evidence: The Registration of A stands in the current list alone and c in the prior one. Looking for the recipient
/// among the earlier Registrations keeps c with B and leaves no width.
/// ´claim:pnsecond:late-registration´
/// ´test:unit:late-registration´
#[test]
fn late_registration() {
    let mut causes = taking_back(true);
    let mut registration = causes.entering.prior.remove(1);
    registration.completion = causes.entering.current[0].completion.clone();
    causes.entering.current = vec![registration];
    causes.entering.prior_amounts.pop();
    let super::PriceForm::Supplied(price) = &mut causes.present.price else {
        unreachable!()
    };
    price.number.0 = "3/37".into();
    let (mut check, books, _) = prepared(&causes);
    let [a, b] = books.ledger.authors.as_slice() else {
        panic!("expected both persons");
    };
    assert_eq!([&a.columns.prior_count.number.0, &a.columns.new_count.number.0], ["0", "1"]);
    assert_eq!([&b.columns.prior_count.number.0, &b.columns.new_count.number.0], ["2", "0"]);
    let (_, width) = check.allocation(&causes, &books).ok().unwrap();
    assert_eq!(width.as_ref().map(super::Number::text), Some("1"));
    let mut cells = check.findings.iter().filter_map(|finding| match &finding.detail {
        Some(Detail::Allocation { cells, .. }) => Some(cells),
        _ => None,
    });
    let c = key(Key::ACT, "c");
    let old = cells.find_map(|cells| cells.iter().find(|cell| cell.acts[0] == c));
    assert_eq!(old.unwrap().recipient, key(Key::ACTOR, "A"));
}

/// Claim: An earlier act without its author ends the ledger instead of losing the count (´alg:pnsecond:books´).
/// Evidence: The books run without the coverage that precedes them. The act of A comes first and would hide both acts
/// of B, whose balance passes all the same.
/// ´claim:pnsecond:lost-history´
/// ´test:unit:lost-history´
#[test]
fn lost_history() {
    let mut causes = taking_back(true);
    causes.entering.gross.remove(1);
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    check.account.phase(super::Phase::Verification);
    let maps = Maps::index(&mut check.account, &causes).ok().unwrap();
    let Err(stop) = check.books(&causes, &maps) else {
        panic!("the earlier acts of B were lost");
    };
    assert_eq!(stop.fault.place.field, "entering.prior");
    assert_eq!(stop.fault.reason.code(), "identity");
    assert_eq!(check.findings.last().unwrap().subject, Some(key(Key::ACTOR, "B")));
}

// The families beyond the first two and their coordinates, written down a second time to notice a slip in the table.
const MORE: &[(&str, &[&str])] = &[
    ("Reference", &["enthusiasm", "effort"]),
    ("Invitation", &["urgency", "formality"]),
    ("Publish", &["attachment"]),
    ("Owner", &["attachment"]),
    ("Affinity", &["association", "attraction"]),
    ("Join Request", &["urgency", "formality"]),
    ("Tag", &["relevance", "confidence"]),
    ("Review", &["enthusiasm", "effort"]),
    ("Send", &["importance"]),
    ("Bid", &["generosity", "urgency"]),
    ("Participant", &["interactivity", "responsibility"]),
    ("Withdraw", &[]),
    ("Rescind", &[]),
    ("Leave", &[]),
    ("De-invite", &[]),
    ("Accept", &["comfort", "equity"]),
    ("Ratify", &["comfort", "equity"]),
];

fn declare_all(c: &mut Causes) {
    let profile = &mut c.standing_rules;
    for &(family, names) in MORE {
        let family = key(Key::DECLARATION, family);
        profile.families.push(family.clone());
        let mut mass = profile.masses[0].clone();
        mass.family = family.clone();
        profile.masses.push(mass);
        for name in names {
            let mut row = profile.coordinates[0].clone();
            row.family = family.clone();
            row.name = key(Key::DECLARATION, name);
            profile.coordinates.push(row);
        }
    }
}

fn allocation_rows(rows: &[super::Finding]) -> impl Iterator<Item = &Cell> + Clone {
    rows.iter().flat_map(|row| match &row.detail {
        Some(Detail::Allocation { cells, .. }) => cells.as_slice(),
        _ => &[],
    })
}

// In place of the Opinion c, B invites PA through Chat C. The act stores T before A.
fn invitation(c: &mut Causes) {
    use crate::epoch::values::Incidence;
    let act = c.entering.current.last_mut().unwrap();
    act.family = key(Key::DECLARATION, "Invitation");
    for (row, name) in act.mandatory.iter_mut().zip(["urgency", "formality"]) {
        row.name = key(Key::DECLARATION, name);
    }
    act.incidence[0].role = key(Key::ROLE, "T");
    act.incidence[0].position = 1;
    act.incidence.push(Incidence {
        role: key(Key::ROLE, "A"),
        endpoint: key(Key::CHAT, "C"),
        position: 0,
    });
}

// The field and the reason of the first refusal up to the settings.
fn reading(causes: &Causes) -> Option<(&'static str, &'static str)> {
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let stop = check.through_settings(causes, &empty_record(causes)).err()?;
    Some((stop.fault.place.field, stop.fault.reason.code()))
}

// The causes at t and v of (´ex:pntrade:wait´) and (´ex:pntrade:reply´). B stands first in F.
fn sale(reply: bool) -> Causes {
    use crate::epoch::values::{Completion, Named, PriorAmounts, Settlement};
    let mut c = taking_back(false);
    declare_all(&mut c);
    invitation(&mut c);
    let now = &c.frame.current;
    let list = &mut c.entering.current;
    for row in &mut c.entering.gross {
        row.amount.number.0 = if row.actor == key(Key::ACTOR, "B") { "80/37" } else { "43/37" }.into();
    }
    for (row, name) in list.iter_mut().zip(["reg-b", "reg-a"]) {
        row.identity = key(Key::ACT, name);
        let anchor = c.frame.anchors.iter_mut().find(|r| r.actor == row.author).unwrap();
        anchor.registration = row.identity.clone();
    }
    let bid = &mut list[2];
    bid.identity = key(Key::ACT, "b");
    bid.family = key(Key::DECLARATION, "Bid");
    bid.target = key(Key::OFFER, "O");
    bid.incidence[0].endpoint = bid.target.clone();
    bid.incidence[1].endpoint = key(Key::ITEM, "I");
    for (row, name) in bid.mandatory.iter_mut().zip(["generosity", "urgency"]) {
        row.name = key(Key::DECLARATION, name);
    }
    let mut half = list[1].clone();
    half.identity = key(Key::ACT, "a");
    half.family = key(Key::DECLARATION, "Accept");
    half.target = key(Key::ACTOR, "B");
    half.incidence[0].endpoint = half.target.clone();
    half.act_references.push(key(Key::ACT, "b"));
    half.mandatory = ["comfort", "equity"]
        .map(|name| Named {
            name: key(Key::DECLARATION, name),
            value: ratio("1/4", now),
        })
        .into();
    list.push(half.clone());
    if reply {
        let past = key(Key::BOUNDARY, "t");
        c.entering.prior = std::mem::take(list);
        for act in &mut c.entering.prior {
            act.completion = Completion::Complete(past.clone());
            for row in &mut act.mandatory {
                row.value.vintage = past.clone();
            }
        }
        for row in &c.entering.gross {
            let mut debit = row.amount.clone();
            debit.number.0 = "6/37".into();
            c.entering.prior_amounts.push(PriorAmounts {
                actor: row.actor.clone(),
                gross: row.amount.clone(),
                debit,
            });
        }
        let buyer = c.entering.gross.iter_mut().find(|r| r.actor == key(Key::ACTOR, "B")).unwrap();
        buyer.amount.number.0 = "160/37".into();
        half.family = key(Key::DECLARATION, "Ratify");
        half.author = key(Key::ACTOR, "B");
        half.source = half.author.clone();
        half.target = key(Key::ACTOR, "A");
        half.incidence[0].endpoint = half.target.clone();
        half.act_references.push(key(Key::ACT, "a"));
        for (id, amount) in [("s", "1/2"), ("r", "1")] {
            half.identity = key(Key::ACT, id);
            for row in &mut half.mandatory {
                row.value = ratio(amount, now);
            }
            list.push(half.clone());
        }
        c.entering.new_settlements.push(Settlement {
            accept: key(Key::ACT, "a"),
            ratify: key(Key::ACT, "r"),
            item: key(Key::ITEM, "I"),
            seller: key(Key::ACTOR, "A"),
            buyer: key(Key::ACTOR, "B"),
            boundary: now.clone(),
        });
    }
    c
}

// The field, its row and the reason of the first refusal by the tests of the events alone.
fn judged(c: &Causes) -> Option<(&'static str, Option<u32>, &'static str)> {
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let maps = Maps::index(&mut check.account, c).ok().unwrap();
    let fault = super::acts::events(&mut check.account, c, &maps).err()?.fault;
    Some((fault.place.field, fault.place.row, fault.reason.code()))
}

/// Claim: The Ratify has to name the Accept, and both the Bid, whichever list holds the act (´conv:pntrade:links´).
/// Evidence: The Ratify completes now and stands among the new acts, then among the prior ones
/// (´alg:pnsecond:completion´). The event is new both times, so a place taken from its list instead of the list of the
/// act shows a wrong act.
/// ´claim:pntrade:event-links´
/// ´test:unit:event-links´
#[test]
fn event_links() {
    let mut c = sale(true);
    assert_eq!(judged(&c), None);
    let whole = c.entering.current[1].act_references.clone();
    c.entering.current[1].act_references.retain(|id| *id != key(Key::ACT, "a"));
    assert_eq!(judged(&c), Some(("entering.current.act_references", Some(1), "missing")));
    let ratify = c.entering.current.pop().unwrap();
    c.entering.prior.push(ratify);
    assert_eq!(judged(&c), Some(("entering.prior.act_references", Some(4), "missing")));
    c.entering.prior[4].act_references = whole;
    assert_eq!(judged(&c), None);
    for index in [3, 4] {
        let mut changed = c.clone();
        let named = &mut changed.entering.prior[index].act_references;
        named.retain(|id| *id != key(Key::ACT, "b"));
        assert_eq!(judged(&changed), Some(("entering.new_settlements.item", Some(0), "bid")));
    }
}

/// Claim: Every lawful form of a sale passes (´conv:pntrade:links´), (´tab:pntrade:variants´).
/// Evidence: Both acts name an older Ratify and a Bid for a different Item before the Bid that fits, and the Ratify also
/// a second Accept. Trying only the first common act, or refusing any but a Bid, breaks the sale. So does a test that
/// seller and buyer differ.
/// ´claim:pntrade:event-choices´
/// ´test:unit:event-choices´
#[test]
fn event_choices() {
    let mut c = sale(true);
    let mut other = c.entering.prior[2].clone();
    other.identity = key(Key::ACT, "e");
    other.incidence[1].endpoint = key(Key::ITEM, "J");
    let mut second = c.entering.prior[3].clone();
    second.identity = key(Key::ACT, "c");
    c.entering.prior.extend([other, second]);
    c.entering.prior[3].act_references = ["s", "e", "b"].map(|id| key(Key::ACT, id)).into();
    c.entering.current[1].act_references = ["c", "s", "e", "b", "a"].map(|id| key(Key::ACT, id)).into();
    for item in ["I", "J"] {
        c.entering.new_settlements[0].item = key(Key::ITEM, item);
        assert_eq!(judged(&c), None, "{item}");
    }
    c.entering.new_settlements[0].item = key(Key::ITEM, "K");
    assert_eq!(judged(&c), Some(("entering.new_settlements.item", Some(0), "bid")));

    let mut c = sale(true);
    let alone = key(Key::ACTOR, "A");
    c.entering.prior[2].author = alone.clone();
    c.entering.prior[3].target = alone.clone();
    c.entering.current[1].author = alone.clone();
    c.entering.new_settlements[0].buyer = alone;
    assert_eq!(judged(&c), None);
}

/// Claim: Seller and buyer are each compared with both acts, and the Bid with the buyer (´tab:pntrade:tests´).
/// Evidence: One Actor is changed at a time. A comparison that is left out, or made with the other act, passes one.
/// ´claim:pntrade:event-parties´
/// ´test:unit:event-parties´
#[test]
fn event_parties() {
    type Party = fn(&mut crate::epoch::values::Entering) -> &mut Key;
    let changes: [(Party, &str, &str); 5] = [
        (|e| &mut e.prior[3].author, "entering.new_settlements.seller", "party"),
        (|e| &mut e.current[1].target, "entering.new_settlements.seller", "party"),
        (|e| &mut e.current[1].author, "entering.new_settlements.buyer", "party"),
        (|e| &mut e.prior[3].target, "entering.new_settlements.buyer", "party"),
        (|e| &mut e.prior[2].author, "entering.new_settlements.item", "bid"),
    ];
    for (actor, field, why) in changes {
        let mut c = sale(true);
        *actor(&mut c.entering) = key(Key::ACTOR, "C");
        assert_eq!(judged(&c), Some((field, Some(0), why)));
    }
}

/// Claim: One event is finished before the next, in the order of the Accepts (´tab:pntrade:tests´).
/// Evidence: The first row lacks its Accept, which sorts last. The second then gets a wrong seller. Going through the
/// rows as supplied, or through all identities before any party, still shows the absent act. At last the second row has
/// its two acts exchanged, and both are there.
/// ´claim:pntrade:event-order´
/// ´test:unit:event-order´
#[test]
fn event_order() {
    let mut c = sale(true);
    let mut absent = c.entering.new_settlements[0].clone();
    absent.accept = key(Key::ACT, "z");
    c.entering.new_settlements.insert(0, absent);
    assert_eq!(judged(&c), Some(("entering.new_settlements.accept", Some(0), "missing")));
    c.entering.new_settlements[1].seller = key(Key::ACTOR, "B");
    assert_eq!(judged(&c), Some(("entering.new_settlements.seller", Some(1), "party")));
    let event = &mut c.entering.new_settlements[1];
    std::mem::swap(&mut event.accept, &mut event.ratify);
    assert_eq!(judged(&c), Some(("entering.new_settlements.accept", Some(1), "family")));
}

/// Claim: The list dates the sale, and its completion dates each act (´tab:pntrade:tests´).
/// Evidence: A new event has an older Accept, and the same sale carried over needs both acts in the past. An Accept that
/// completes now reaches the last of these tests only when the Ratify agrees with the event.
/// ´claim:pntrade:event-boundaries´
/// ´test:unit:event-boundaries´
#[test]
fn event_boundaries() {
    use crate::epoch::values::Completion;
    let past = key(Key::BOUNDARY, "t");
    let mut c = sale(true);
    c.entering.new_settlements[0].boundary = past.clone();
    assert_eq!(judged(&c), Some(("entering.new_settlements.boundary", Some(0), "boundary")));
    let mut c = sale(true);
    c.entering.persistent_settlements = std::mem::take(&mut c.entering.new_settlements);
    let refused = Some(("entering.persistent_settlements.boundary", Some(0), "boundary"));
    assert_eq!(judged(&c), refused);
    c.entering.persistent_settlements[0].boundary = past.clone();
    assert_eq!(judged(&c), refused);
    c.entering.current[1].completion = Completion::Complete(past);
    assert_eq!(judged(&c), None);
    c.entering.prior[3].completion = Completion::Complete(c.frame.current.clone());
    assert_eq!(judged(&c), refused);
}

// The fields of an event in order, written down a second time to notice a slip in any list of them.
type Slot = fn(&mut crate::epoch::values::Settlement) -> &mut Key;
const PARTS: [(&str, Slot); 6] = [
    ("accept", |row| &mut row.accept),
    ("ratify", |row| &mut row.ratify),
    ("item", |row| &mut row.item),
    ("seller", |row| &mut row.seller),
    ("buyer", |row| &mut row.buyer),
    ("boundary", |row| &mut row.boundary),
];

/// Claim: Each field of an event has its kind, which is asked for before any repeated key (´tab:pntrade:tests´).
/// Evidence: A second row repeats both keys of the first and has one field of a wrong kind. A field that is left out, or
/// allowed any kind, shows a repeated key or the refusal of a later step instead.
/// ´claim:pntrade:event-kinds´
/// ´test:unit:event-kinds´
#[test]
fn event_kinds() {
    for (name, part) in PARTS {
        for list in ["persistent", "new"] {
            let mut c = sale(true);
            let mut row = c.entering.new_settlements[0].clone();
            part(&mut row).tag = Key::DECLARATION;
            if list == "new" {
                c.entering.new_settlements.push(row);
            } else {
                c.entering.persistent_settlements.push(row);
            }
            let place = format!("entering.{list}_settlements.{name}");
            assert_eq!(reading(&c), Some((place.as_str(), "kind")));
        }
    }
}

/// Claim: Accept and Ratify each name one event alone in both lists together (´tab:pntrade:tests´).
/// Evidence: The first row sorts last, so a place in the order of the keys is not the supplied one. Each key is repeated
/// alone, within either list and across both. Then a Ratify within the new list comes before an Accept across the two,
/// and an Accept across them before the Ratify of the same rows.
/// ´claim:pntrade:event-keys´
/// ´test:unit:event-keys´
#[test]
fn event_keys() {
    use crate::epoch::values::Settlement;
    let c = sale(true);
    let check = |old: &[&Settlement], new: &[&Settlement]| {
        let mut changed = c.clone();
        changed.entering.persistent_settlements = old.iter().map(|&row| row.clone()).collect();
        changed.entering.new_settlements = new.iter().map(|&row| row.clone()).collect();
        let mut check = Check::new(AMPLE);
        check.account.open().unwrap();
        let maps = Maps::index(&mut check.account, &changed).ok().unwrap();
        let fault = maps.unique(&mut check.account).err().unwrap().fault;
        assert_eq!(fault.reason.code(), "duplicate");
        let Shown::Positions(left, right) = fault.witness.unwrap().shown else {
            panic!("expected two positions");
        };
        (fault.place.field, fault.place.row, [left, right])
    };
    let event = |accept, ratify| {
        let mut row = c.entering.new_settlements[0].clone();
        row.accept = key(Key::ACT, accept);
        row.ratify = key(Key::ACT, ratify);
        row
    };
    let (far, first) = (event("z", "z"), event("a", "r"));
    for (same, old, new) in [
        (
            event("a", "0"),
            "entering.persistent_settlements.accept",
            "entering.new_settlements.accept",
        ),
        (
            event("0", "r"),
            "entering.persistent_settlements.ratify",
            "entering.new_settlements.ratify",
        ),
    ] {
        assert_eq!(check(&[&far, &first, &same], &[]), (old, Some(2), [1, 2]));
        assert_eq!(check(&[], &[&far, &first, &same]), (new, Some(2), [1, 2]));
        assert_eq!(check(&[&far, &same], &[&first]), (new, Some(0), [1, 0]));
    }
    let twice = check(&[&event("a", "0")], &[&first, &event("1", "r")]);
    assert_eq!(twice, ("entering.new_settlements.ratify", Some(1), [0, 1]));
    let moved = check(&[&first], &[&first]);
    assert_eq!(moved, ("entering.new_settlements.accept", Some(0), [0, 0]));
}

/// Claim: The copy has the same events in the same lists, in any order, and they follow P (´alg:pntrade:order´).
/// Evidence: An event that moves shows at the persistent list in both directions, where only one side has it. Each other
/// field shows itself, so a field that the comparison forgets passes. A difference in P comes before one in the events.
/// ´claim:pntrade:event-copy´
/// ´test:unit:event-copy´
#[test]
fn event_copy() {
    use super::{Account, Copied, Operation};
    use crate::epoch::values::Entering;
    let mut c = sale(true);
    for (list, id) in [(false, "b"), (true, "c")] {
        let mut row = c.entering.new_settlements[0].clone();
        row.accept = key(Key::ACT, id);
        if list {
            c.entering.persistent_settlements.push(row);
        } else {
            c.entering.new_settlements.push(row);
        }
    }
    let check = |change: &dyn Fn(&mut Entering)| {
        let mut copy = c.clone();
        change(&mut copy.entering);
        let mut account = Account::new(Operation::Check, AMPLE);
        account.open().unwrap();
        let own = Maps::index(&mut account, &c).ok().unwrap();
        let mut reader = Copied {
            account: &mut account,
            causes: &c,
            copy: &copy,
        };
        let fault = reader.associate(&own).err()?.fault;
        assert_eq!(fault.reason.code(), "binding");
        Some((fault.place.field, fault.place.row))
    };
    assert_eq!(check(&|e| e.new_settlements.reverse()), None);
    let old = "record.causes.entering.persistent_settlements";
    let forth = check(&|e| e.persistent_settlements.push(e.new_settlements[1].clone()));
    assert_eq!(forth, Some((old, Some(1))));
    let back = check(&|e| e.new_settlements.append(&mut e.persistent_settlements));
    assert_eq!(back, Some((old, Some(0))));
    let gone = check(&|e| e.new_settlements.truncate(1));
    assert_eq!(gone, Some(("record.causes.entering.new_settlements", Some(1))));
    for (name, part) in &PARTS[1..] {
        let place = |list| format!("record.causes.entering.{list}_settlements.{name}");
        let changed = check(&|e| part(&mut e.persistent_settlements[0]).bytes.push(b'x'));
        assert_eq!(changed, Some((place("persistent").as_str(), Some(0))));
        let changed = check(&|e| part(&mut e.new_settlements[1]).bytes.push(b'x'));
        assert_eq!(changed, Some((place("new").as_str(), Some(1))));
    }
    let first = check(&|e| {
        e.persistent_settlements.clear();
        e.prior_amounts[0].debit.number.0 = "0".into();
    });
    assert_eq!(first, Some(("record.causes.entering.prior_amounts.debit", Some(0))));
}

/// Claim: Each half of a sale reaches the other party through its event alone and by its own signs
/// (´alg:pntrade:events´), in this epoch and in every later one (´alg:pntrade:later´).
/// Evidence: Both Ratifies have the same target and the same references, so a choice by key or by target sends the wrong
/// one. Every sign of either half is changed alone, which a common test of both would show in the other half. The Accept
/// is older than its event each time. At last both targets end at the author, who would keep both cells.
/// ´claim:pntrade:sale-cells´
/// ´test:unit:sale-cells´
#[test]
fn sale_cells() {
    let check = |c: &Causes, expected: [&str; 3]| {
        let (mut check, books, _) = prepared(c);
        assert!(check.allocation(c, &books).is_ok());
        let cells = allocation_rows(&check.findings);
        let actual = ["a", "r", "s"].map(|id| {
            let id = key(Key::ACT, id);
            let cell = cells.clone().find(|cell| cell.acts.contains(&id)).unwrap();
            assert_eq!(cell.acts, [id]);
            cell.recipient.clone()
        });
        assert_eq!(actual, expected.map(|name| key(Key::ACTOR, name)));
    };
    let c = sale(true);
    check(&c, ["B", "A", "B"]);
    let mut none = c.clone();
    none.entering.new_settlements.clear();
    check(&none, ["A", "B", "B"]);
    let mut other = c.clone();
    other.entering.new_settlements[0].ratify = key(Key::ACT, "s");
    check(&other, ["B", "B", "A"]);
    for index in [0, 1] {
        for sign in ["0", "-1/4"] {
            let mut changed = c.clone();
            changed.entering.prior[3].mandatory[index].value.number.0 = sign.into();
            check(&changed, ["A", "A", "B"]);
            let mut changed = c.clone();
            changed.entering.current[1].mandatory[index].value.number.0 = sign.into();
            check(&changed, ["B", "B", "B"]);
        }
    }
    let mut later = c.clone();
    let entering = &mut later.entering;
    entering.persistent_settlements.append(&mut entering.new_settlements);
    entering.prior[3].target = key(Key::ACTOR, "A");
    entering.current[1].target = key(Key::ACTOR, "B");
    check(&later, ["B", "A", "B"]);
}

/// Claim: A call reads, compares and refuses an event in the order of its steps (´alg:pntrade:order´).
/// Evidence: The caller's event has a wrong seller. The copy agrees, then lacks the event. Leaving the tests out of the
/// call passes the first, and asking them before the copy shows the seller both times.
/// ´claim:pntrade:event-reached´
/// ´test:unit:event-reached´
#[test]
fn event_reached() {
    let mut c = sale(true);
    assert_eq!(reading(&c), None);
    c.entering.new_settlements[0].seller = key(Key::ACTOR, "B");
    assert_eq!(reading(&c), Some(("entering.new_settlements.seller", "party")));
    let mut record = empty_record(&c);
    record.causes.0.entering.new_settlements.clear();
    let result = run(&c, &record, AMPLE).result;
    let last = result.findings.last().unwrap();
    assert_eq!(last.place.field, "record.causes.entering.new_settlements");
    assert_eq!(last.reason.map(Reason::code), Some("binding"));
}

/// Claim: The unanswered sale stays at home (´ex:pntrade:wait´).
/// Evidence: Sending the Accept outward already changes the image and the wall.
/// ´claim:pntrade:sale-waits´
/// ´test:unit:sale-waits´
#[test]
fn sale_waits() {
    check_sale(false);
}

/// Claim: Waiting, then completing, changes the two standings but charges only today's acts (´verif:pntrade:pair´).
/// Evidence: Full recovery needs the different image and wall in each call. Every mistaken standing pair in
/// (´tab:pntrade:mistakes´) misses at least one of the two supplied ranges.
/// ´claim:pntrade:sale-calls´
/// ´test:unit:sale-calls´
#[test]
fn sale_calls() {
    check_sale(true);
}

fn check_sale(reply: bool) {
    use crate::epoch::{fixtures::fraction, values::Image};
    let c = sale(reply);
    let mut record = hand(&c, !reply);
    if reply {
        let Support::Range(range) = &mut record.attempts[0].support else {
            panic!("expected an interval");
        };
        range.lower = fraction("3");
        range.upper = fraction("4");
        let Image::ZeroAnchor(rows) = &mut record.image else {
            panic!("expected two rows");
        };
        for (row, (low, high)) in rows.iter_mut().zip([("18/25", "73/100"), ("47/50", "19/20")]) {
            row.range.lower = fraction(low);
            row.range.upper = fraction(high);
        }
    }
    record.causes.0.entering.prior.reverse();
    record.causes.0.entering.current.reverse();
    let answer = run(&c, &record, AMPLE);
    assert!(answer.receipt.usage.work > answer.receipt.child_work);
    let Conclusion::Valid {
        ledger,
        standing,
        schedule,
    } = answer.result.conclusion
    else {
        panic!("{:?}", answer.result.findings.last());
    };
    assert_eq!(ledger.total.new_count.number.0, if reply { "2" } else { "4" });
    assert_eq!(standing.len(), 2);
    if reply {
        let Image::ZeroAnchor(rows) = &record.image else {
            panic!("missing image");
        };
        for (row, actual) in rows.iter().zip(&standing) {
            assert_eq!(row.actor, actual.actor);
            assert_eq!(actual.reduced, Support::Range(Box::new(row.range.clone())));
        }
    } else {
        assert_eq!(standing[0].reduced, Support::Exact(Box::new(ratio("1/2", &c.frame.current))));
        assert_eq!(standing[1].reduced, Support::Exact(Box::new(ratio("1", &c.frame.current))));
    }
    assert_eq!(ledger.total.count.number.0, if reply { "6" } else { "4" });
    assert_eq!(ledger.total.balance.number.0, if reply { "5" } else { "3" });
    assert_eq!(schedule.price.number.0, if reply { "33/370" } else { "3/37" });
}

/// Claim: The lower edge counts even at equality with the floor (´verif:pnset:band´).
/// Evidence: A strict test moves on equality. A fixed band moves in both rows.
/// ´claim:pnset:check-band´
/// ´test:unit:check-band´
#[test]
fn check_band() {
    let mut causes = empty_causes();
    let now = &causes.frame.current;
    causes.present.wall = ratio("3/34", now);
    causes.controller.absolute_cap = ratio("1/10", now);
    causes.controller.relative_cap = ratio("1/4", now);
    for (band, expected) in [("3/37", "3/34"), ("1/16", "3/37")] {
        causes.controller.deadband = ratio(band, now);
        let mut check = Check::new(AMPLE);
        check.account.open().unwrap();
        let limits = super::price::Limits::from(&causes);
        let result = check.zero_width(&causes.present.wall, &causes.controller.floor, &limits);
        let Ok(super::Choice::Chosen { ideal, .. }) = result else {
            panic!("expected a rational choice at {band}");
        };
        assert_eq!(ideal.0, expected, "band {band}");
    }
}

/// Claim: Recovery and target both take the declared margin (´calc:pnset:margin´), (´verif:pnset:margin-wall´).
/// Evidence: The earlier margin expands the second row to a different interval even at the same point and bound. In the
/// choice it would ask for a gain of 4 instead of 25/19 and lower the wall to 9/100.
/// ´claim:pnset:check-margin´
/// ´test:unit:check-margin´
#[test]
fn check_margin() {
    use crate::epoch::{fixtures::fraction, values::Pair};
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let pair = |lower, upper| Pair {
        lower: fraction(lower),
        upper: fraction(upper),
    };
    let unit = pair("1", "1");
    let rows = [
        (&unit, &fraction("1"), &unit),
        (&pair("9/10", "1"), &fraction("19/20"), &pair("94891/100000", "23723/25000")),
    ];
    let Ok((_, ranges)) = super::recover::recover(&mut check.account, &fraction("1"), &fraction("5/2"), &rows) else {
        panic!("no ranges");
    };
    assert_eq!(ranges, [unit, pair("56891/60000", "142447/150000")]);

    let mut causes = empty_causes();
    causes.standing_rules.margin.number = fraction("19/5");
    let wall = ratio("1/10", &causes.frame.current);
    let limits = super::price::Limits::from(&causes);
    let Ok(super::Choice::Chosen { ideal, .. }) = check.choose(4, &fraction("4/75"), &wall, &limits) else {
        panic!("no rational choice");
    };
    assert_eq!(ideal, fraction("1/10"));
}

/// Claim: A factor uses its shares and its own family even when the rows arrive backwards (´alg:pnset:factors´).
/// Evidence: Equal weighting gives three and a second normalization would erase the factor four. Two shares with coprime
/// denominators of 633 digits have no sum that fits, and only the shown domain says at which one it stopped.
/// ´claim:pnset:check-factors´
/// ´test:unit:check-factors´
#[test]
fn check_factors() {
    use crate::epoch::fixtures::fraction;
    let mut causes = empty_causes();
    // Only where somebody takes part is a factor formed.
    causes.entering.gross = taking_back(false).entering.gross;
    let rules = &mut causes.standing_rules;
    let mut weight = rules.weights[0].clone();
    weight.name.bytes = b"Y".to_vec();
    weight.value.number = fraction("5");
    let mut other = rules.masses[1].clone();
    other.domain = weight.name.clone();
    other.value.number = fraction("3/4");
    rules.weights.push(weight);
    rules.masses[1].value.number = fraction("1/4");
    rules.masses.insert(0, other);
    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let Ok(maps) = super::Maps::index(&mut check.account, &causes) else {
        panic!("no maps");
    };
    assert!(super::bounds(&mut check.account, &causes, &maps, &mut check.evidence).is_ok());
    let Ok(factors) = super::factors(&mut check.account, &causes, &maps) else {
        panic!("no factors");
    };
    assert_eq!(factors.own, &fraction("1"));
    assert_eq!(factors.rows[0].1.text(), "4");
    assert_eq!(factors.rows[1].1.text(), "1");
    let mut account = super::Account::new(super::Operation::Check, AMPLE);
    account.open().unwrap();
    let (_, rows) = super::probe::factors(&mut account, &causes).unwrap();
    assert_eq!(rows[0], (key(Key::DECLARATION, "Opinion"), fraction("4")));

    let mut long = causes.clone();
    let zeros = "0".repeat(631);
    let rules = &mut long.standing_rules;
    let opinions = rules.masses.iter_mut().filter(|mass| mass.family.bytes == b"Opinion");
    for (mass, digit) in opinions.zip(["1", "0"]) {
        mass.value.number = fraction(&format!("1/1{zeros}{digit}"));
    }
    let Ok(maps) = super::Maps::index(&mut check.account, &long) else {
        panic!("no maps");
    };
    let Err(stop) = super::bounds(&mut check.account, &long, &maps, &mut check.evidence) else {
        panic!("the sum fitted");
    };
    assert_eq!(stop.fault.reason.code(), "size");
    assert_eq!(stop.fault.place, super::field("standing_rules.masses[Opinion]"));
    let shown = Shown::Calculation {
        step: "add",
        column: None,
        term: Some(key(Key::DOMAIN, "Y")),
    };
    assert_eq!(stop.fault.witness.unwrap().shown, shown);
}

/// Claim: A score encloses factor and coefficient before their product and adds the own base once (´verif:pnset:digits´).
/// Evidence: Enclosing a ninth directly misses both ends where the cell goes to B. At home the sum hides that and shows
/// instead whether the own base counts once. Registration has the factor zero, and read as one it would add to A at home.
/// ´claim:pnset:check-digits´
/// ´test:unit:check-digits´
#[test]
fn check_digits() {
    use super::{digits::Powers, scores::bases};
    use crate::epoch::fixtures::fraction;
    let mut causes = taking_back(false);
    let rules = &mut causes.standing_rules;
    rules.self_base.number = fraction("1/2");
    let mut weight = rules.weights[0].clone();
    weight.name.bytes = b"Y".to_vec();
    rules.weights.push(weight);
    rules.weights[0].value.number = fraction("0");
    let mut other = rules.masses[1].clone();
    other.domain.bytes = b"Y".to_vec();
    other.value.number = fraction("1/3");
    rules.masses.push(other);
    rules.masses[1].value.number = fraction("2/3");
    let mut third = causes.entering.current[2].mandatory[0].clone();
    third.value.number = fraction("1/3");

    let mut check = Check::new(AMPLE);
    check.account.open().unwrap();
    let Ok(maps) = super::Maps::index(&mut check.account, &causes) else {
        panic!("no maps");
    };
    let Ok(table) = super::factors(&mut check.account, &causes, &maps) else {
        panic!("no factors");
    };
    let (a, b) = (key(Key::ACTOR, "A"), key(Key::ACTOR, "B"));
    let registration = Cell {
        author: a.clone(),
        acts: vec![key(Key::ACT, "a")],
        recipient: a.clone(),
        coordinates: vec![],
    };
    let mut opinion = Cell {
        acts: vec![key(Key::ACT, "c")],
        coordinates: vec![third],
        ..registration.clone()
    };
    for (recipient, expected) in [
        (&b, vec![(0, 0, "1/2", "1/2"), (0, 1, "3/32", "1/8"), (1, 1, "1/2", "1/2")]),
        (&a, vec![(0, 0, "9/16", "5/8"), (1, 1, "1/2", "1/2")]),
    ] {
        opinion.recipient = recipient.clone();
        let cells = [&registration, &opinion];
        let scores = bases(&mut check.account, &mut Powers::new(16), 4, &[&a, &b], &cells, Some(&table));
        let scores = scores.unwrap().unwrap().into_iter();
        let pairs: Vec<_> = scores.map(|s| (s.from, s.to, s.weight.into_pair())).collect();
        let found: Vec<_> = pairs
            .iter()
            .map(|(from, to, pair)| (*from, *to, pair.lower.0.as_str(), pair.upper.0.as_str()))
            .collect();
        assert_eq!(found, expected);
    }
}

// The weighted pair before the choice of delivery (´ex:pnset:row´).
fn weighted_pair() -> Causes {
    use crate::epoch::fixtures::fraction;
    let mut c = taking_back(false);
    let now = &c.frame.current;
    let act = &mut c.entering.current[2];
    act.author = key(Key::ACTOR, "A");
    act.source = act.author.clone();
    act.target = c.frame.anchors[0].profile.clone();
    act.incidence[0].endpoint = act.target.clone();
    for row in &mut act.mandatory {
        row.value = ratio("1/4", now);
    }
    for (row, amount) in c.entering.gross.iter_mut().zip(["77/37", "80/37"]) {
        row.amount.number = fraction(amount);
    }
    c.present.capacity.number = fraction("3");
    c.present.policy = ratio("1", now);
    c.controller.absolute_cap = ratio("1/10", now);
    c.controller.relative_cap = ratio("1/4", now);
    c.controller.deadband = ratio("0", now);
    let rules = &mut c.standing_rules;
    rules.self_base = ratio("1/2", now);
    rules.weights[0].value = ratio("1/2", now);
    rules.rungs = ["1", "0"].map(|n| ratio(n, now)).to_vec();
    let mut mass = rules.masses.pop().unwrap();
    for (name, weight, share) in [("Y", "1", "1/4"), ("Z", "5", "3/4")] {
        let domain = key(Key::DOMAIN, name);
        let mut row = rules.weights[0].clone();
        row.name = domain.clone();
        row.value = ratio(weight, now);
        rules.weights.push(row);
        mass.domain = domain;
        mass.value = ratio(share, now);
        rules.masses.push(mass.clone());
    }
    c
}

/// Claim: The copy, zero anchor, two stamps and price use one profile (´calc:pnset:row´).
/// Evidence: Either unit cap gives a smaller price, and an unscaled coordinate misses the published cell. The second run
/// doubles the margin and the supplied support, so a fence with a fixed margin would contradict it.
/// ´claim:pnset:check-row´
/// ´test:unit:check-row´
#[test]
fn check_row() {
    use crate::epoch::{
        fixtures::fraction,
        values::{Image, Metric},
    };
    let mut c = weighted_pair();
    for (expected, margin, low, high) in [("15/148", "5/4", "7", "8"), ("101/1000", "5/2", "14", "16")] {
        c.standing_rules.margin.number = fraction(margin);
        let mut record = hand(&c, false);
        let Support::Range(bound) = &mut record.attempts[0].support else {
            panic!("missing support");
        };
        bound.lower = fraction(low);
        bound.upper = fraction(high);
        let Image::ZeroAnchor(rows) = &mut record.image else {
            panic!("missing anchor");
        };
        rows[0].range.lower = fraction("1");
        rows[0].range.upper = fraction("1");
        rows[1].range.lower = fraction("142953/100000");
        rows[1].range.upper = fraction("1429531/1000000");
        let answer = run(&c, &record, AMPLE);
        assert!(answer.receipt.child_work > 0);
        let Conclusion::Valid { schedule, .. } = answer.result.conclusion else {
            panic!("{:?}", answer.result.findings.last());
        };
        assert_eq!(schedule.wall.number.0, expected);
        assert_eq!(schedule.price.number.0, expected);
        let form = &mut c.controller.next_representation;
        form.metric = Metric::Wall;
        form.limit = ratio("1/1000", &c.frame.successor);
        let grid = with_grid(form);
        grid.origin.number = fraction("0");
        grid.quantum.number = fraction("1/1000");
    }
}

/// Claim: Ten deliveries use the preceding delivered wall (´verif:pnset:ten´).
/// Evidence: A wrong relative cap loses step four. Rounding through the cap loses 96 and reusing the ideal loses 82.
/// ´claim:pnset:check-ten´
/// ´test:unit:check-ten´
#[test]
fn check_ten() {
    use crate::epoch::{
        fixtures::{fraction, value},
        values::{Metric, PriceForm, PriorAmounts},
    };
    let reduced = |n: u32, d: u32| {
        let (mut x, mut y) = (n, d);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        fraction(&format!("{}/{}", n / x, d / x))
    };
    for (a, r, indices) in [
        ("1/100", "1/10", [590, 580, 570, 560, 550, 540, 530, 520, 510, 500]),
        ("1/10", "1/4", [500, 400, 300, 225, 169, 127, 96, 82, 82, 82]),
    ] {
        let mut c = registrations();
        c.frame.anchors.remove(0);
        c.entering.current.remove(0);
        c.entering.gross.remove(0);
        c.entering.gross[0].amount.number = fraction("1");
        c.present.capacity.number = fraction("10000");
        c.present.price = PriceForm::RecoverFromProduct;
        c.present.wall.number = fraction("3/5");
        c.present.policy.number = fraction("1");
        c.present.numeraire.number = fraction("1/10");
        c.controller.next_numeraire.number = fraction("1/10");
        c.controller.absolute_cap.number = fraction(a);
        c.controller.relative_cap.number = fraction(r);
        for form in [&mut c.present.representation, &mut c.controller.next_representation] {
            form.metric = Metric::Wall;
            form.limit = ratio("1/1000", &form.boundary);
            let grid = with_grid(form);
            grid.origin.number = fraction("0");
            grid.quantum.number = fraction("1/1000");
        }
        for (i, index) in indices.into_iter().enumerate() {
            let answer = run(&c, &empty_record(&c), AMPLE);
            assert!(answer.receipt.child_work > 0);
            let Conclusion::Valid { schedule, ledger, .. } = answer.result.conclusion else {
                panic!("{a} {i} {:?}", answer.result.findings.last());
            };
            assert_eq!(schedule.wall.number, reduced(index, 1000));
            assert_eq!(schedule.price.number, reduced(index, 10000));
            let now = &c.frame.current;
            c.present.wall = ratio(&schedule.wall.number.0, now);
            c.present.policy = ratio(&schedule.policy.number.0, now);
            c.present.numeraire.number = schedule.numeraire.number;
            if i == 0 {
                c.entering.prior = std::mem::take(&mut c.entering.current);
                let mut debit = value(Quantity::Amount(c.frame.unit.clone()), "0", now, now);
                debit.number = ledger.total.debit.number;
                c.entering.prior_amounts.push(PriorAmounts {
                    actor: c.entering.gross[0].actor.clone(),
                    gross: c.entering.gross[0].amount.clone(),
                    debit,
                });
            }
        }
    }
}

/// Claim: The first missing weight precedes all ranges, which precede the margin refusal (´alg:pnset:read´).
/// Evidence: Two missing domains distinguish supplied order from key order. An unused negative weight still contradicts
/// the rules. A margin just above one stops later at its setting.
/// ´claim:pnset:check-priority´
/// ´test:unit:check-priority´
#[test]
fn check_priority() {
    use crate::epoch::fixtures::fraction;
    let mut c = empty_causes();
    c.standing_rules.margin.number = fraction("6/5");
    c.controller.absolute_cap.number = fraction("0");
    c.controller.relative_cap.number = fraction("1");
    c.controller.deadband.number = fraction("1");
    let mut extra = c.standing_rules.weights[0].clone();
    extra.name.bytes = b"Y".to_vec();
    extra.value.number = fraction("-1");
    c.standing_rules.weights.push(extra);
    let mut absent = c.clone();
    absent.standing_rules.weights.clear();
    let result = run(&absent, &empty_record(&absent), AMPLE).result;
    let first = result.findings.last().unwrap();
    assert_eq!((first.place.row, first.reason.map(Reason::code)), (Some(0), Some("missing")));
    for (field, reason) in [
        ("controller.absolute_cap", "positive"),
        ("controller.relative_cap", "range"),
        ("controller.deadband", "range"),
        ("standing_rules.weights", "nonnegative"),
        ("standing_rules.margin", "setting"),
    ] {
        assert_eq!(reading(&c), Some((field, reason)));
        match field {
            "controller.absolute_cap" => c.controller.absolute_cap.number = fraction("1/10"),
            "controller.relative_cap" => c.controller.relative_cap.number = fraction("1/4"),
            "controller.deadband" => c.controller.deadband.number = fraction("0"),
            "standing_rules.weights" => c.standing_rules.weights[1].value.number = fraction("0"),
            _ => c.standing_rules.margin.number = fraction("1000000"),
        }
    }
    assert_eq!(reading(&c), None);
}

/// Claim: A zero factor keeps the recorded recipient and removes the transmission (´alg:pnset:cells´).
/// Evidence: Even one surviving cross edge would put the two rates in the same hull. A changed recipient is visible
/// in Allocation even though neither cell carries any amount.
/// ´claim:pnset:check-zero-family´
/// ´test:unit:check-zero-family´
#[test]
fn check_zero_family() {
    use crate::epoch::fixtures::fraction;
    let mut c = weighted_pair();
    for weight in &mut c.standing_rules.weights[1..] {
        weight.value.number = fraction("0");
    }
    let record = empty_record(&c);
    let answer = run(&c, &record, AMPLE).result;
    let Conclusion::Valid { schedule, standing, .. } = answer.conclusion else {
        panic!("{:?}", answer.findings.last());
    };
    assert_eq!(schedule.wall.number.0, "3/37");
    assert_eq!(standing[1].reduced, Support::Exact(Box::new(ratio("2", &c.frame.current))));
    let cell = allocation_rows(&answer.findings)
        .find(|cell| cell.acts[0].bytes == b"c")
        .unwrap();
    assert_eq!(cell.recipient, key(Key::ACTOR, "B"));
    let mut wrong = record;
    wrong.causes.0.standing_rules.weights[1].value.number = fraction("4");
    let other = run(&c, &wrong, AMPLE).result;
    let last = other.findings.last().unwrap();
    assert_eq!(last.reason.map(Reason::code), Some("binding"));
    assert_eq!(last.place.row, Some(1));
}
