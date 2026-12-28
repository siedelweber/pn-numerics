//! Registrations and Opinions, including the lists scoped to one identity (´alg:pnfirst:legs´).

use super::super::{
    ordering::{compare_leg, legs},
    values::{Act, Incidence},
};
use super::{
    Account, Causes, Checked, Comparison, Completion, FAMILIES, FindingState, Index, Key, Maps, Operand, Place, Relation, Shown,
    Within, Witness, at, compare, compare_values, count, distinct, field, key_pair, known, leaves, mistake, one, position, prove,
    refusal, repeated, sorted, zero_like,
};

const ACTS: &str = "Entering.current";
const BINDINGS: &str = "Frame.anchors";
const MONEY: &str = "Entering.F";
const LEGS: &str = "Entering.current.incidence";

fn both(account: &mut Account, place: Place, why: &'static str, expected: &Key, actual: &Key) -> Checked {
    if account.same(expected, actual)? {
        return Ok(());
    }
    key_pair(account, place, why, FindingState::Contradicted, expected, actual)
}

pub(super) fn leg(row: &Incidence) -> (&Key, &Key, u32) {
    (&row.role, &row.endpoint, row.position)
}

pub(super) fn unique(account: &mut Account, maps: &Maps<'_>) -> Checked {
    distinct(account, &maps.anchors, leaves::anchors)?;
    distinct(account, &maps.completed, leaves::completed)?;
    for pair in maps.acts.rows().windows(2) {
        account.visit()?;
        if compare(account, maps.acts.key(pair[0].1), maps.acts.key(pair[1].1))?.is_eq() {
            repeated(account, at(field(ACTS), pair[1].0), pair[0].0, pair[1].0, None)?;
        }
    }
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        let legs = legs(account, &act.incidence, leg)?;
        for pair in legs.rows().windows(2) {
            account.visit()?;
            if compare_leg(account, leg(pair[0].1), leg(pair[1].1))?.is_eq() {
                account.row::<Witness>()?;
                let within = Within::Leg(account.keep(pair[1].1)?);
                repeated(account, at(field(LEGS), index), pair[0].0, pair[1].0, Some(within))?;
            }
        }
        for (list, path) in [
            (&act.mandatory, "Entering.current.mandatory"),
            (&act.contextual, "Entering.current.contextual"),
        ] {
            let names = sorted(account, list, |r| (&r.name, None))?;
            for pair in names.rows().windows(2) {
                account.visit()?;
                if account.same(&pair[0].1.name, &pair[1].1.name)? {
                    account.row::<Witness>()?;
                    let within = Within::Coordinate {
                        family: account.keep(&act.family)?,
                        name: account.keep(&pair[1].1.name)?,
                    };
                    repeated(account, at(field(path), index), pair[0].0, pair[1].0, Some(within))?;
                }
            }
        }
        for (list, path) in [
            (&act.act_references, "Entering.current.act-references"),
            (&act.profile_references, "Entering.current.profile-references"),
        ] {
            let keys = sorted(account, list, |key| (key, None))?;
            for pair in keys.rows().windows(2) {
                account.visit()?;
                if account.same(pair[0].1, pair[1].1)? {
                    account.row::<Witness>()?;
                    let within = Within::Reference {
                        offset: position(pair[1].0),
                        key: account.keep(pair[1].1)?,
                    };
                    repeated(account, at(field(path), index), pair[0].0, pair[1].0, Some(within))?;
                }
            }
        }
    }
    Ok(())
}

pub(super) fn forms(account: &mut Account, causes: &Causes) -> Checked {
    for (index, act) in causes.entering.current.iter().enumerate() {
        account.visit()?;
        let family = at(field("Entering.current.family"), index);
        known(account, &act.family, FAMILIES, family)?;
        for leg in &act.incidence {
            account.visit()?;
            if !account.equal(&leg.role.bytes, b"Binary")? {
                let role = at(field("Entering.current.incidence.role"), index);
                return leg_error(account, role, leg, "name", FindingState::Unresolved, None);
            }
        }
        if let Completion::Incomplete(_) = &act.completion {
            account.row::<Witness>()?;
            let shown = Shown::One(Operand::Completion(account.keep(&act.completion)?));
            return Err(refusal(
                account,
                at(field("Entering.current.completion"), index),
                "form",
                FindingState::Unresolved,
                None,
                shown,
            ));
        }
    }
    Ok(())
}

// A list by person has to name exactly the authors of the current acts.
fn exactly<T>(account: &mut Account, authors: &Index<'_, Act>, list: &Index<'_, T>, name: &'static str) -> Checked {
    for (_, act) in authors.rows() {
        account.visit()?;
        if list.find(account, (&act.author, None))?.is_none() {
            return one(account, field(name), "missing", FindingState::Contradicted, &act.author);
        }
    }
    for &(index, row) in list.rows() {
        account.visit()?;
        let (actor, _) = list.key(row);
        if authors.find(account, (actor, None))?.is_none() {
            return one(account, at(field(name), index), "extra", FindingState::Contradicted, actor);
        }
    }
    Ok(())
}

// The anchors come first, then F, then the references (´alg:pnfirst:coverage´).
pub(super) fn coverage(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for &(i, anchor) in maps.anchors.rows() {
        account.visit()?;
        if maps.acts.find(account, (&anchor.registration, None))?.is_none() {
            return one(
                account,
                at(field(BINDINGS), i),
                "missing",
                FindingState::Contradicted,
                &anchor.registration,
            );
        }
    }
    let authors = sorted(account, &causes.entering.current, |act| (&act.author, None))?;
    exactly(account, &authors, &maps.anchors, BINDINGS)?;
    exactly(account, &authors, &maps.completed, MONEY)?;
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        for (offset, key) in act.act_references.iter().enumerate() {
            account.visit()?;
            if maps.acts.find(account, (key, None))?.is_none() {
                account.row::<Witness>()?;
                let row = Within::Reference {
                    offset: position(offset),
                    key: account.keep(key)?,
                };
                return Err(refusal(
                    account,
                    at(field("Entering.current.act-references"), index),
                    "missing",
                    FindingState::Contradicted,
                    Some(row),
                    Shown::Row,
                ));
            }
        }
    }
    Ok(())
}

fn leg_error(
    account: &mut Account,
    place: Place,
    row: &Incidence,
    why: &'static str,
    state: FindingState,
    target: Option<&Key>,
) -> Checked {
    account.row::<Witness>()?;
    let within = Some(Within::Leg(account.keep(row)?));
    let shown = if let Some(key) = target {
        Shown::One(Operand::Key(account.keep(key)?))
    } else {
        Shown::Row
    };
    Err(refusal(account, place, why, state, within, shown))
}

pub(super) fn bindings(account: &mut Account, causes: &Causes, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    nonnegative(account, maps, evidence)?;
    anchors(account, causes, maps)?;
    legs_and_targets(account, causes, maps)
}

fn anchors(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for &(i, anchor) in maps.anchors.rows() {
        account.visit()?;
        // Coverage has found the act of every anchor.
        let Some((_, act)) = maps.acts.find(account, (&anchor.registration, None))? else {
            return Err(mistake(account, at(field(BINDINGS), i)));
        };
        if !account.equal(&act.family.bytes, b"Registration")?
            || !account.same(&anchor.actor, &act.author)?
            || !account.same(&anchor.profile, &act.target)?
        {
            return one(
                account,
                at(field(BINDINGS), i),
                "anchor",
                FindingState::Contradicted,
                &anchor.registration,
            );
        }
    }
    let profiles = sorted(account, &causes.frame.anchors, |row| (&row.profile, None))?;
    for pair in profiles.rows().windows(2) {
        account.visit()?;
        if account.same(&pair[0].1.profile, &pair[1].1.profile)? {
            account.row::<Witness>()?;
            let shown = Shown::Positions(position(pair[0].0), position(pair[1].0));
            return Err(refusal(
                account,
                at(field(BINDINGS), pair[1].0),
                "anchor",
                FindingState::Contradicted,
                None,
                shown,
            ));
        }
    }
    Ok(())
}

fn legs_and_targets(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        let location = |name| at(field(name), index);
        if let Completion::Complete(boundary) = &act.completion {
            both(
                account,
                location("Entering.current.completion"),
                "boundary",
                &causes.frame.current,
                boundary,
            )?;
        }
        both(
            account,
            location("Entering.current.source"),
            "source",
            &act.author,
            &act.source,
        )?;
        if account.equal(&act.family.bytes, b"Registration")? {
            // Coverage has found the anchor of every author.
            let target = location("Entering.current.target");
            let Some((_, anchor)) = maps.anchors.find(account, (&act.author, None))? else {
                return Err(mistake(account, target));
            };
            both(account, target, "target", &anchor.profile, &act.target)?;
        }
        let Some(first) = act.incidence.first() else {
            account.row::<Witness>()?;
            account.text(b"Binary".len())?;
            let required = Incidence {
                role: Key {
                    tag: Key::ROLE,
                    bytes: b"Binary".to_vec(),
                },
                endpoint: account.keep(&act.target)?,
                position: 0,
            };
            return Err(refusal(
                account,
                location(LEGS),
                "missing",
                FindingState::Contradicted,
                Some(Within::Leg(required)),
                Shown::Row,
            ));
        };
        if act.incidence.len() > 1 {
            for row in &act.incidence {
                account.visit()?;
                if row.position != 0 || !account.same(&row.endpoint, &act.target)? {
                    return leg_error(account, location(LEGS), row, "extra", FindingState::Contradicted, None);
                }
            }
        }
        if !account.same(&first.endpoint, &act.target)? {
            let place = location("Entering.current.incidence.endpoint");
            return leg_error(
                account,
                place,
                first,
                "endpoint",
                FindingState::Contradicted,
                Some(&act.target),
            );
        }
        if first.position != 0 {
            let place = location("Entering.current.incidence.position");
            return leg_error(account, place, first, "position", FindingState::Contradicted, None);
        }
    }
    Ok(())
}

// Show F ≥ 0 for each person (´alg:pnfirst:subject´). One finding holds the comparisons of all, so pay for them and
// make their room at once. One by one, each would move all earlier ones.
fn nonnegative(account: &mut Account, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    let rows = maps.completed.rows();
    rows.iter().try_for_each(|_| account.row::<Comparison>())?;
    evidence.reserve_exact(rows.len());
    for &(i, row) in rows {
        account.visit()?;
        let location = at(field(MONEY), i);
        let zero = zero_like(account, location, &row.amount)?;
        let (valid, mut comparison) = compare_values(account, location, &row.amount, Relation::GreaterEqual, &zero)?;
        if let Comparison::Tested(test) = &mut comparison {
            test.subject = Some(account.keep(&row.actor)?);
        }
        evidence.push(comparison);
        prove(account, valid, location, "nonnegative")?;
    }
    Ok(())
}

const REQUIRED: &str = "Entering.current.mandatory";

// An Opinion has these two coordinates and a Registration none, in the Profile as in an act (´tab:pnfirst:places´).
pub(super) const NAMES: [&str; 2] = ["polarity", "reaction"];

pub(super) fn has(account: &mut Account, family: &Key, name: &Key) -> Checked<bool> {
    if account.equal(&family.bytes, b"Opinion")? {
        for listed in NAMES {
            if account.equal(&name.bytes, listed.as_bytes())? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(super) fn declared(account: &mut Account, name: &str) -> Checked<Key> {
    account.text(name.len())?;
    Ok(Key {
        tag: Key::DECLARATION,
        bytes: name.as_bytes().to_vec(),
    })
}

// Every refusal of a coordinate shows its family and name (´tab:pnfirst:places´).
pub(super) fn coordinate(account: &mut Account, place: Place, why: &'static str, family: &Key, name: &Key) -> Checked {
    account.row::<Witness>()?;
    let within = Some(Within::Coordinate {
        family: account.keep(family)?,
        name: account.keep(name)?,
    });
    Err(refusal(account, place, why, FindingState::Contradicted, within, Shown::Row))
}

// No name stands twice in an act by now (´alg:pnfirst:priority´).
pub(super) fn mandatory(account: &mut Account, maps: &Maps<'_>) -> Checked {
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        let place = at(field(REQUIRED), index);
        for row in &act.mandatory {
            account.visit()?;
            if !has(account, &act.family, &row.name)? {
                return coordinate(account, place, "extra", &act.family, &row.name);
            }
        }
        if account.equal(&act.family.bytes, b"Opinion")? {
            for name in NAMES {
                if count(account, act.mandatory.iter().map(|row| &row.name), name.as_bytes())? == 0 {
                    let name = declared(account, name)?;
                    return coordinate(account, place, "missing", &act.family, &name);
                }
            }
        }
    }
    Ok(())
}

// Only a failure identifies the coordinate whose comparison a reader sees (´alg:pnfirst:subject´).
pub(super) fn ranges(account: &mut Account, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        let place = at(field(REQUIRED), index);
        for row in &act.mandatory {
            account.visit()?;
            let value = &row.value;
            for bound in ["-1", "1"] {
                let end = super::literal(account, place, bound)?;
                let limit = account.value(&value.quantity, &value.boundary, &value.vintage, end.into_fraction())?;
                let (left, right) = if bound == "-1" { (&limit, value) } else { (value, &limit) };
                let (passes, test) = compare_values(account, place, left, Relation::LessEqual, right)?;
                if !passes {
                    super::witness(account, evidence, test)?;
                    return coordinate(account, place, "range", &act.family, &row.name);
                }
            }
        }
    }
    Ok(())
}
