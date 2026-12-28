use std::ops::Range;

use super::{Field, at, count, place, rules, walk};
use crate::epoch::{
    account::Account,
    fixtures::empty_causes,
    tests::AMPLE,
    values::{NextPolicy, Operation, PriceForm, Projection},
};

/// Claim: Each imported field occurs once, at its own row (´tab:pnfirst:exports´).
/// Evidence: Dropping a leaf changes Work. Substituting another of equal cost, or a
/// part of another, repeats bytes. Swapping the limits, losing row one or renaming the
/// granularity, which no case names, breaks the witnesses. A free row changes the visits.
/// ´claim:pnfirst:leaves-cover-import´
/// ´test:unit:leaves-cover-import´
#[test]
fn leaves_cover_import() {
    let mut c = empty_causes();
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
        let mut witnessed = [false; 4];
        walk(&mut visits, &c, |_, leaf| {
            let bytes = leaf.field.measure(&mut parts)?;
            let apart = seen.iter().all(|x| bytes.end <= x.start || x.end <= bytes.start);
            assert!(apart, "repeated {leaf:?}");
            seen.push(bytes);
            assert_eq!(leaf.place.projection, Projection::Causes);
            assert_eq!(leaf.copy.projection, Projection::Record);
            assert_eq!(leaf.copy.field.strip_prefix("Record.causes."), Some(leaf.place.field));
            assert_eq!(leaf.copy.row, leaf.place.row);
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
        assert_eq!(witnessed, [true; 4]);
        // The causes, five rules, three thresholds and two rows in each of the other eight lists.
        assert_eq!(visits.usage().work, 25);
        let mut headers = Account::new(Operation::Check, AMPLE);
        assert_eq!(count(&mut headers, &c), Ok(seen.len()));
        assert_eq!(headers.usage().work, 10);
        // Beside the leaves, import charges only the ten list headers.
        assert_eq!(parts.usage().work + 10, whole.usage().work);
        assert_eq!(parts.usage().read + 160, whole.usage().read);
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
