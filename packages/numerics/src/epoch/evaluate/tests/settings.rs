//! Whole calls under declared settings other than those of the first profile (´tab:pnset:changes´).
use super::*;
use crate::epoch::fixtures::{fraction, key, ratio, with_grid};
use crate::epoch::values::{Metric, Representation};

fn wall_grid(rep: &mut Representation) {
    rep.metric = Metric::Wall;
    rep.limit = ratio("0", &rep.boundary);
    with_grid(rep).quantum.number = fraction("1/1000");
    rep.limit.number = fraction("1/1000");
}

/// Claim: Every step counts from the wall that the last one delivered, under the declared caps (´verif:pnset:ten´).
/// Evidence: One writer alone has width zero, so the walls follow from the caps, the grid and the floor. The fourth step
/// separates the two caps, the seventh asks the grid and the eighth ends on the floor, which then lies inside the band. Only
/// the wall moves on here. The books keep their first state.
/// ´claim:pnset:evaluate-ten-walls´
/// ´test:unit:evaluate-ten-walls´
#[test]
fn evaluate_ten_walls() {
    for (absolute, relative, indices) in [
        ("1/100", "1/10", [590, 580, 570, 560, 550, 540, 530, 520, 510, 500]),
        ("1/10", "1/4", [500, 400, 300, 225, 169, 127, 96, 82, 82, 82]),
    ] {
        let mut c = writers();
        c.entering.current.pop();
        c.entering.gross.pop();
        c.frame.anchors.remove(0);
        c.entering.gross[0].amount.number = fraction("1");
        c.present.price = PriceForm::RecoverFromProduct;
        c.present.numeraire.number = fraction("1/10");
        c.present.wall.number = fraction("3/5");
        c.present.capacity.number = fraction("10000");
        c.present.policy.number = fraction("1");
        c.controller.next_numeraire.number = fraction("1/10");
        c.controller.absolute_cap.number = fraction(absolute);
        c.controller.relative_cap.number = fraction(relative);
        wall_grid(&mut c.present.representation);
        wall_grid(&mut c.controller.next_representation);
        let mut a = Account::new(Operation::Evaluate, limits());
        let loc = place(Epoch, "Epoch.schedule.wall");
        let thousand = literal(&mut a, loc, "1000").unwrap();
        for (i, index) in indices.into_iter().enumerate() {
            let reply = run(&c, wide());
            let Evaluation::Delivered { schedule, .. } = reply.result else {
                panic!("expected step {i}, got {:?}", reply.result);
            };
            let branch = match (absolute, i) {
                ("1/10", 7) => "floor",
                ("1/10", 8 | 9) => "hold",
                _ => "cap",
            };
            assert_eq!(schedule.branch.bytes, branch.as_bytes());
            let wall = producer::read(loc, &schedule.wall.number, &mut a).unwrap();
            let scaled = producer::product(loc, &wall, &thousand, &mut a).unwrap();
            assert_eq!(scaled.text(), index.to_string());
            c.present.wall.number = schedule.wall.number;
        }
    }
}

// Four strengths under twice the margin of the first profile (´ex:pnset:margin´).
fn doubled() -> Causes {
    let mut c = writers();
    c.entering.current.push(opinion(&c, "c", "PB", "1", "1"));
    c.entering.gross[0].amount.number = fraction("363/370");
    let p = &mut c.standing_rules;
    p.rungs = ["1", "2/3", "1/3", "0"].map(|v| ratio(v, &c.frame.current)).into();
    p.margin.number = fraction("5/2");
    c
}

/// Claim: At a fixed width the declared margin moves both selection and recovery (´calc:pnset:margin´).
/// Evidence: Full strength would give 0.948516 and a hold. Using five quarters only in recovery still meets the
/// right neighbourhood, so test the constant separately beside the epoch (´alg:pnwidth:radii´).
/// ´claim:pnset:evaluate-margin-epoch´
/// ´test:unit:evaluate-margin-epoch´
#[test]
fn evaluate_margin_epoch() -> Result<(), Fault> {
    let reply = run(&doubled(), wide());
    let Evaluation::Delivered {
        assessment, schedule, ..
    } = reply.result
    else {
        panic!("expected the higher cap, got {:?}", reply.result)
    };
    assert_eq!(schedule.wall.number, fraction("33/370"));
    let AfterSolvency::Judged(answer) = assessment.admission else {
        panic!("funded trial")
    };
    assert_eq!(answer.solution.rung.number, fraction("2/3"));
    let Support::Range(b) = &answer.solution.standing[1].reduced else {
        panic!("expected bounds")
    };
    let mut a = Account::new(Operation::Evaluate, wide());
    let loc = place(Epoch, "Epoch.trial");
    let hi = producer::read(loc, &b.upper, &mut a)?;
    let lo = producer::read(loc, &b.lower, &mut a)?;
    let left = literal(&mut a, loc, "94891/100000")?;
    let right = literal(&mut a, loc, "948911/1000000")?;
    assert!(producer::order(loc, &hi, &left, &mut a)?.is_ge(), "{b:?}");
    assert!(producer::order(loc, &lo, &right, &mut a)?.is_le(), "{b:?}");
    let width = producer::difference(loc, &hi, &lo, &mut a)?;
    let goal = literal(&mut a, loc, "1/1048576")?;
    assert!(producer::order(loc, &width, &goal, &mut a)?.is_le());
    Ok(())
}

/// Claim: A lawful small margin waits behind contradictions and the earlier fixed fields (´verif:pnset:margin-edge´).
/// Evidence: Each repair exposes a different reason. A fixed comparison or an early proof check refuses the wrong field.
/// ´claim:pnset:evaluate-margin-priority´
/// ´test:unit:evaluate-margin-priority´
#[test]
fn evaluate_margin_priority() {
    let mut c = empty_causes();
    c.standing_rules.margin.number = fraction("6/5");
    c.standing_rules.depth.number = fraction("3");
    c.controller.absolute_cap.number = fraction("0");
    assert_eq!(fault(&c).place.field, "controller.absolute_cap");
    c.controller.absolute_cap.number = fraction("1/10");
    assert_eq!(fault(&c).place.field, "standing_rules.depth");
    c.standing_rules.depth.number = fraction("4");
    let refusal = fault(&c);
    assert_eq!(refusal.place.field, "standing_rules.margin");
    assert!(matches!(refusal.kind, FaultKind::Unsupported));
    for n in ["1", "0", "-5/2"] {
        c.standing_rules.margin.number = fraction(n);
        let stop = fault(&c);
        assert!(matches!(stop.kind, FaultKind::InvalidRequest));
        assert_eq!(stop.reason.code(), "range");
    }
}

/// Claim: The product overflows before scratch at positive width alone (´verif:pnset:margin-edge´).
/// Evidence: The scale needs one more bit than the largest input. With zero width there is no scale at all.
/// ´claim:pnset:evaluate-overflow-before-scratch´
/// ´test:unit:evaluate-overflow-before-scratch´
#[test]
fn evaluate_overflow_before_scratch() {
    let mut c = doubled();
    c.standing_rules.margin.number = Fraction(crate::epoch::fixtures::power(4095));
    let stop = fault_with_limits(&c, wide());
    assert_eq!((stop.place.field, stop.reason.code()), ("Epoch.fence", "size"));
    assert!(matches!(stop.kind, FaultKind::Unsupported));
    let mut clean = empty_causes();
    clean.standing_rules.margin = c.standing_rules.margin;
    assert!(matches!(run(&clean, wide()).result, Evaluation::Delivered { .. }));
}

fn weighted() -> Causes {
    let mut c = writers();
    c.present.capacity.number = fraction("3");
    c.present.policy.number = fraction("1");
    c.entering.gross[0].amount.number = fraction("77/37");
    c.entering.current.push(opinion(&c, "c", "PB", "1/4", "1/4"));
    c.controller.absolute_cap.number = fraction("1/10");
    c.controller.relative_cap.number = fraction("1/4");
    c.controller.deadband.number = fraction("0");
    let p = &mut c.standing_rules;
    p.self_base.number = fraction("1/2");
    p.weights[0].value.number = fraction("1/2");
    for (name, weight, share) in [("Y", "1", "1/4"), ("Z", "5", "3/4")] {
        let domain = key(5, name);
        p.weights.push(Named {
            name: domain.clone(),
            value: ratio(weight, &c.frame.current),
        });
        let mut row = p.masses[1].clone();
        row.value.number = fraction(share);
        row.domain = domain;
        p.masses.push(row);
    }
    p.masses.remove(1);
    c
}

/// Claim: The weighted row delivers the cap and its eligible grid neighbour (´calc:pnset:row´).
/// Evidence: The old caps give indices 91 or 89. A unit diagonal moves the second standing even if the price is right.
/// ´claim:pnset:evaluate-weighted-delivery´
/// ´test:unit:evaluate-weighted-delivery´
#[test]
fn evaluate_weighted_delivery() {
    let mut c = weighted();
    for wall in ["15/148", "101/1000"] {
        let reply = run(&c, wide());
        let Evaluation::Delivered {
            assessment,
            schedule,
            record,
        } = reply.result
        else {
            panic!("expected delivery at {wall}, got {:?}", reply.result);
        };
        assert_eq!(record.causes.0, c);
        assert_eq!(schedule.wall.number, fraction(wall));
        assert_eq!(schedule.price.number, fraction(wall));
        let AfterSolvency::Judged(answer) = assessment.admission else {
            panic!("weighted books must be solvent")
        };
        assert_eq!(answer.solution.rung.number, fraction("0"));
        let Image::ZeroAnchor(anchors) = record.image else {
            panic!("expected zero anchor")
        };
        assert_eq!(anchors[0].range.lower, fraction("1"));
        assert_eq!(anchors[0].range.upper, fraction("1"));
        let pair = &anchors[1].range;
        let mut a = Account::new(Operation::Evaluate, wide());
        let loc = place(Epoch, "Epoch.trial");
        let lo = producer::Number::paid(&pair.lower.0, &mut a).unwrap();
        let hi = producer::Number::paid(&pair.upper.0, &mut a).unwrap();
        let target = producer::Number::paid("213/149", &mut a).unwrap();
        assert!(producer::order(loc, &lo, &target, &mut a).unwrap().is_le());
        assert!(producer::order(loc, &hi, &target, &mut a).unwrap().is_ge());
        let span = producer::difference(loc, &hi, &lo, &mut a).unwrap();
        let goal = producer::Number::paid("1/1048576", &mut a).unwrap();
        assert!(producer::order(loc, &span, &goal, &mut a).unwrap().is_le());
        wall_grid(&mut c.controller.next_representation);
    }
}

/// Claim: Zero influence retains the addressed cell and removes its outward reach (´alg:pnset:cells´).
/// Evidence: The same Opinion with zero family factor cannot widen either hull. Routing it home would still get zero width.
/// ´claim:pnset:evaluate-zero-recipient´
/// ´test:unit:evaluate-zero-recipient´
#[test]
fn evaluate_zero_recipient() {
    let mut c = weighted();
    for weight in &mut c.standing_rules.weights[1..] {
        weight.value.number = fraction("0");
    }
    let reply = run(&c, wide());
    let Evaluation::Delivered {
        assessment, schedule, ..
    } = reply.result
    else {
        panic!("zero factor: {:?}", reply.result);
    };
    let AfterSolvency::Judged(answer) = assessment.admission else {
        panic!("solvent ledger")
    };
    let solution = answer.solution;
    assert_eq!(solution.width, aggregate(&c, "0"));
    assert_eq!(solution.standing[1].reduced, aggregate(&c, "2"));
    assert_eq!(solution.cells[2].recipient, key(Key::ACTOR, "B"));
    assert_eq!(schedule.wall.number, fraction("3/37"));
}
