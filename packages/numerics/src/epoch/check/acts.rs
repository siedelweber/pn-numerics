//! The families of acts and the rules for their acts, including the lists scoped to one identity (´alg:pnfirst:legs´).

use super::super::{
    ordering::{compare_leg, legs},
    values::{Act, Incidence, Settlement},
};
use super::{
    ANY_NODE, Account, ActField, Causes, Checked, Comparison, Completion, FindingState, Index, Key, Maps, Operand, Place,
    Relation, Shown, Witness, at, compare_values, count, distinct, field, key_pair, leaves, mistake, one, position, prove,
    refusal, repeated, sorted, unrepeated, zero_like,
};
use crate::epoch::reason::Reason;

/// One row of (´tab:pnacts:families´).
pub(super) struct Family {
    pub name: &'static str,
    /// Where the Binary leg or the leg A ends.
    pub first: u8,
    /// Where the leg T ends, in a paired family alone.
    pub last: Option<u8>,
    /// One cell for all acts with the same key, which alone can reach somebody else.
    pub shared: bool,
    pub names: &'static [&'static str],
    // The places of a missing clip, mass and coordinate (´conv:pnfirst:clips´).
    pub clip: &'static str,
    pub mass: &'static str,
    pub coordinates: &'static [&'static str],
}

// A place is static text, so each row writes out its own.
macro_rules! families {
    ($($name:literal, $first:expr, $last:expr, $shared:literal, [$($column:literal),*];)*) => {
        pub(super) const TABLE: &[Family] = &[$(Family {
            name: $name,
            first: $first,
            last: $last,
            shared: $shared,
            names: &[$($column),*],
            clip: concat!("standing_rules.families[", $name, "]"),
            mass: concat!("standing_rules.masses[", $name, "]"),
            coordinates: &[$(concat!("standing_rules.coordinates[", $name, ",", $column, "]")),*],
        }),*];

        pub(super) const FAMILIES: &[&str] = &[$($name),*];
    };
}

families! {
    "Registration", Key::PROFILE, None, false, [];
    "Opinion", ANY_NODE, None, true, ["polarity", "reaction"];
    "Reference", ANY_NODE, Some(ANY_NODE), true, ["enthusiasm", "effort"];
    "Invitation", Key::CHAT, Some(Key::PROFILE), true, ["urgency", "formality"];
    "Publish", ANY_NODE, None, false, ["attachment"];
    "Owner", ANY_NODE, None, false, ["attachment"];
    "Affinity", ANY_NODE, None, false, ["association", "attraction"];
    "Join Request", ANY_NODE, None, false, ["urgency", "formality"];
    "Tag", ANY_NODE, Some(Key::TYPE), false, ["relevance", "confidence"];
    "Review", ANY_NODE, Some(Key::COMMENT), false, ["enthusiasm", "effort"];
    "Send", Key::CHAT, Some(Key::MESSAGE), false, ["importance"];
    "Bid", Key::ITEM, Some(Key::OFFER), false, ["generosity", "urgency"];
    "Participant", Key::CHAT, Some(Key::CHAT), false, ["interactivity", "responsibility"];
    "Withdraw", ANY_NODE, None, false, [];
    "Rescind", ANY_NODE, None, false, [];
    "Leave", ANY_NODE, None, false, [];
    "De-invite", Key::CHAT, Some(Key::PROFILE), false, [];
    "Accept", Key::ACTOR, None, false, ["comfort", "equity"];
    "Ratify", Key::ACTOR, None, false, ["comfort", "equity"];
}

/// The two that standing rules may declare alone (´dec:pnacts:declared´).
pub(super) const FIRST: &[Family] = TABLE.split_at(2).0;

/// The row with this name. Each row that is read costs a visit and a comparison (´tab:pnfirst:charges´).
pub(super) fn family(account: &mut Account, rows: &'static [Family], name: &Key) -> Checked<Option<&'static Family>> {
    for row in rows {
        account.visit()?;
        if account.equal(&name.bytes, row.name.as_bytes())? {
            return Ok(Some(row));
        }
    }
    Ok(None)
}

/// Where a leg with this role may end. In a paired act any other role than A and T names no column and leaves its end
/// untested, since its own name is refused in the next step (´tab:pnacts:tests´).
pub(super) fn end(account: &mut Account, row: &Family, role: &Key) -> Checked<Option<u8>> {
    let Some(last) = row.last else {
        return Ok(Some(row.first));
    };
    if role.tag != Key::ROLE {
        return Ok(None);
    }
    if account.equal(&role.bytes, b"A")? {
        return Ok(Some(row.first));
    }
    Ok(account.equal(&role.bytes, b"T")?.then_some(last))
}

/// The row of a name that has passed step 3 (´tab:pnfirst:priority´).
pub(super) fn listed(account: &mut Account, name: &Key, place: Place) -> Checked<&'static Family> {
    family(account, TABLE, name)?.ok_or_else(|| mistake(account, place))
}

const P: &str = "entering.prior_amounts";

// The field of an act is named in the list that holds it (´tab:pnsecond:tests´).
fn path(prior: bool, current: &'static str) -> &'static str {
    if !prior {
        return current;
    }
    match current {
        "entering.current.act_references" => "entering.prior.act_references",
        "entering.current.completion" => "entering.prior.completion",
        "entering.current.contextual" => "entering.prior.contextual",
        "entering.current.family" => "entering.prior.family",
        "entering.current.incidence" => "entering.prior.incidence",
        "entering.current.incidence.endpoint" => "entering.prior.incidence.endpoint",
        "entering.current.incidence.position" => "entering.prior.incidence.position",
        "entering.current.incidence.role" => "entering.prior.incidence.role",
        "entering.current.mandatory" => "entering.prior.mandatory",
        "entering.current.profile_references" => "entering.prior.profile_references",
        "entering.current.source" => "entering.prior.source",
        "entering.current.target" => "entering.prior.target",
        _ => "entering.prior",
    }
}

impl<'a> Maps<'a> {
    // The acts of both lists with their rows, the prior ones first and each list in key order (´tab:pnsecond:order´).
    pub(super) fn catalogue(&self) -> impl Iterator<Item = (bool, usize, &'a Act)> {
        self.prior
            .rows()
            .iter()
            .map(|&(i, a)| (true, i, a))
            .chain(self.acts.rows().iter().map(|&(i, a)| (false, i, a)))
    }

    // No identity stands in both lists by now. Like the catalogue, the answer says which list holds the act.
    pub(super) fn lookup(&self, account: &mut Account, key: &Key) -> Checked<Option<(bool, usize, &'a Act)>> {
        for (prior, list) in [(true, &self.prior), (false, &self.acts)] {
            if let Some((index, act)) = list.find(account, (key, None))? {
                return Ok(Some((prior, index, act)));
            }
        }
        Ok(None)
    }
}

const ACTS: &str = "entering.current";
const BINDINGS: &str = "frame.anchors";
const MONEY: &str = "entering.gross";
const LEGS: &str = "entering.current.incidence";

fn both(account: &mut Account, place: Place, why: Reason, expected: &Key, actual: &Key) -> Checked {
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
    distinct(account, &maps.gross, leaves::gross)?;
    unrepeated(account, &maps.amounts, |_, (index, _)| Ok(at(field(P), index)))?;
    for (prior, list) in [(true, &maps.prior), (false, &maps.acts)] {
        unrepeated(account, list, |_, (index, _)| Ok(at(field(path(prior, ACTS)), index)))?;
    }
    for (prior, index, act) in maps.catalogue() {
        account.visit()?;
        let legs = legs(account, &act.incidence, leg)?;
        for pair in legs.rows().windows(2) {
            account.visit()?;
            if compare_leg(account, leg(pair[0].1), leg(pair[1].1))?.is_eq() {
                account.row::<Witness>()?;
                let within = ActField::Leg(account.keep(pair[1].1)?);
                repeated(
                    account,
                    at(field(path(prior, LEGS)), index),
                    pair[0].0,
                    pair[1].0,
                    Some(within),
                )?;
            }
        }
        for (list, path) in [
            (&act.mandatory, path(prior, "entering.current.mandatory")),
            (&act.contextual, path(prior, "entering.current.contextual")),
        ] {
            let names = sorted(account, list, |r| (&r.name, None))?;
            for pair in names.rows().windows(2) {
                account.visit()?;
                if account.same(&pair[0].1.name, &pair[1].1.name)? {
                    account.row::<Witness>()?;
                    let within = ActField::Coordinate {
                        family: account.keep(&act.family)?,
                        name: account.keep(&pair[1].1.name)?,
                    };
                    repeated(account, at(field(path), index), pair[0].0, pair[1].0, Some(within))?;
                }
            }
        }
        for (list, path) in [
            (&act.act_references, path(prior, "entering.current.act_references")),
            (&act.profile_references, path(prior, "entering.current.profile_references")),
        ] {
            let keys = sorted(account, list, |key| (key, None))?;
            for pair in keys.rows().windows(2) {
                account.visit()?;
                if account.same(pair[0].1, pair[1].1)? {
                    account.row::<Witness>()?;
                    let within = ActField::Reference {
                        offset: position(pair[1].0),
                        key: account.keep(pair[1].1)?,
                    };
                    repeated(account, at(field(path), index), pair[0].0, pair[1].0, Some(within))?;
                }
            }
        }
    }
    for &(index, act) in maps.acts.rows() {
        account.visit()?;
        if let Some((old, _)) = maps.prior.find(account, (&act.identity, None))? {
            // Different lists keep their positions in list order (´conv:pnsecond:defects´).
            account.row::<Witness>()?;
            let shown = Shown::Positions(position(old), position(index));
            return Err(refusal(
                account,
                at(field(ACTS), index),
                Reason::DUPLICATE,
                FindingState::Defective,
                None,
                shown,
            ));
        }
    }
    event_keys(account, maps)
}

// Both keys within each list come before either across the two (´tab:pntrade:tests´).
fn event_keys(account: &mut Account, maps: &Maps<'_>) -> Checked {
    let keys = [(&maps.persistent, &maps.fresh), (&maps.old_ratify, &maps.new_ratify)];
    for (column, (old, new)) in keys.into_iter().enumerate() {
        for (persistent, list) in [(true, old), (false, new)] {
            unrepeated(account, list, |_, (index, _)| Ok(places(persistent, index)[column]))?;
        }
    }
    for (column, (old, new)) in keys.into_iter().enumerate() {
        for &(index, sale) in new.rows() {
            account.visit()?;
            if let Some((first, _)) = old.find(account, new.key(sale))? {
                // The persistent position stands first, even if it is the greater one.
                account.row::<Witness>()?;
                let shown = Shown::Positions(position(first), position(index));
                let place = places(false, index)[column];
                return Err(refusal(
                    account,
                    place,
                    Reason::DUPLICATE,
                    FindingState::Defective,
                    None,
                    shown,
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn forms(account: &mut Account, causes: &Causes) -> Checked {
    for (prior, list) in [(true, &causes.entering.prior), (false, &causes.entering.current)] {
        for (index, act) in list.iter().enumerate() {
            account.visit()?;
            let Some(row) = family(account, TABLE, &act.family)? else {
                let place = at(field(path(prior, "entering.current.family")), index);
                return one(account, place, Reason::NAME, FindingState::Unresolved, &act.family);
            };
            for leg in &act.incidence {
                account.visit()?;
                let admitted = if row.last.is_some() {
                    account.equal(&leg.role.bytes, b"A")? || account.equal(&leg.role.bytes, b"T")?
                } else {
                    account.equal(&leg.role.bytes, b"Binary")?
                };
                if !admitted {
                    let role = at(field(path(prior, "entering.current.incidence.role")), index);
                    return leg_error(account, role, leg, Reason::NAME, FindingState::Unresolved, None);
                }
            }
            if let Completion::Incomplete(_) = &act.completion {
                account.row::<Witness>()?;
                let shown = Shown::One(Operand::Completion(account.keep(&act.completion)?));
                return Err(refusal(
                    account,
                    at(field(path(prior, "entering.current.completion")), index),
                    Reason::FORM,
                    FindingState::Unresolved,
                    None,
                    shown,
                ));
            }
        }
    }
    Ok(())
}

// A list by person has to name exactly the authors in the supplied lists.
fn exactly<T>(account: &mut Account, authors: &Index<'_, &Act>, list: &Index<'_, T>, name: &'static str) -> Checked {
    for (_, act) in authors.rows() {
        account.visit()?;
        if list.find(account, (&act.author, None))?.is_none() {
            return one(account, field(name), Reason::MISSING, FindingState::Contradicted, &act.author);
        }
    }
    for &(index, row) in list.rows() {
        account.visit()?;
        let (actor, _) = list.key(row);
        if authors.find(account, (actor, None))?.is_none() {
            return one(
                account,
                at(field(name), index),
                Reason::EXTRA,
                FindingState::Contradicted,
                actor,
            );
        }
    }
    Ok(())
}

// The anchors come first, then F, then the references (´alg:pnfirst:coverage´).
pub(super) fn coverage(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for &(i, anchor) in maps.anchors.rows() {
        account.visit()?;
        if maps.lookup(account, &anchor.registration)?.is_none() {
            return one(
                account,
                at(field(BINDINGS), i),
                Reason::MISSING,
                FindingState::Contradicted,
                &anchor.registration,
            );
        }
    }
    let old = &causes.entering.prior;
    let mut people = super::books::keep_list(account, old.len() + causes.entering.current.len())?;
    people.extend(old);
    let earlier = sorted(account, &people, |act: &&Act| (&act.author, None))?;
    exactly(account, &earlier, &maps.amounts, P)?;
    people.extend(&causes.entering.current);
    let authors = sorted(account, &people, |act: &&Act| (&act.author, None))?;
    exactly(account, &authors, &maps.anchors, BINDINGS)?;
    exactly(account, &authors, &maps.gross, MONEY)?;
    for (prior, index, act) in maps.catalogue() {
        account.visit()?;
        for (offset, key) in act.act_references.iter().enumerate() {
            account.visit()?;
            if maps.lookup(account, key)?.is_none() {
                account.row::<Witness>()?;
                let row = ActField::Reference {
                    offset: position(offset),
                    key: account.keep(key)?,
                };
                return Err(refusal(
                    account,
                    at(field(path(prior, "entering.current.act_references")), index),
                    Reason::MISSING,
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
    why: Reason,
    state: FindingState,
    target: Option<&Key>,
) -> Checked {
    account.row::<Witness>()?;
    let within = Some(ActField::Leg(account.keep(row)?));
    let shown = if let Some(key) = target {
        Shown::One(Operand::Key(account.keep(key)?))
    } else {
        Shown::Row
    };
    Err(refusal(account, place, why, state, within, shown))
}

pub(super) fn bindings(account: &mut Account, causes: &Causes, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    nonnegative(account, maps, evidence)?;
    ranges(account, maps, evidence)?;
    anchors(account, causes, maps)?;
    legs_and_targets(account, causes, maps)?;
    events(account, causes, maps)
}

fn anchors(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for &(i, anchor) in maps.anchors.rows() {
        account.visit()?;
        // Coverage has found the act of every anchor.
        let Some((.., act)) = maps.lookup(account, &anchor.registration)? else {
            return Err(mistake(account, at(field(BINDINGS), i)));
        };
        if !account.equal(&act.family.bytes, b"Registration")?
            || !account.same(&anchor.actor, &act.author)?
            || !account.same(&anchor.profile, &act.target)?
        {
            return one(
                account,
                at(field(BINDINGS), i),
                Reason::ANCHOR,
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
                Reason::ANCHOR,
                FindingState::Contradicted,
                None,
                shown,
            ));
        }
    }
    Ok(())
}

fn legs_and_targets(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for (prior, index, act) in maps.catalogue() {
        account.visit()?;
        let location = |name| at(field(name), index);
        if let Completion::Complete(boundary) = &act.completion {
            if prior {
                if account.same(boundary, &causes.frame.successor)? {
                    return one(
                        account,
                        location(path(prior, "entering.current.completion")),
                        Reason::BOUNDARY,
                        FindingState::Contradicted,
                        boundary,
                    );
                }
            } else {
                both(
                    account,
                    location(path(prior, "entering.current.completion")),
                    Reason::BOUNDARY,
                    &causes.frame.current,
                    boundary,
                )?;
            }
        }
        both(
            account,
            location(path(prior, "entering.current.source")),
            Reason::SOURCE,
            &act.author,
            &act.source,
        )?;
        if account.equal(&act.family.bytes, b"Registration")? {
            // Coverage has found the anchor of every author.
            let target = location(path(prior, "entering.current.target"));
            let Some((_, anchor)) = maps.anchors.find(account, (&act.author, None))? else {
                return Err(mistake(account, target));
            };
            both(account, target, Reason::TARGET, &anchor.profile, &act.target)?;
        }
        let place = location(path(prior, LEGS));
        if listed(account, &act.family, place)?.last.is_some() {
            paired_legs(account, prior, index, act)?;
            continue;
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
                location(path(prior, LEGS)),
                Reason::MISSING,
                FindingState::Contradicted,
                Some(ActField::Leg(required)),
                Shown::Row,
            ));
        };
        if act.incidence.len() > 1 {
            for row in &act.incidence {
                account.visit()?;
                if row.position != 0 || !account.same(&row.endpoint, &act.target)? {
                    return leg_error(
                        account,
                        location(path(prior, LEGS)),
                        row,
                        Reason::EXTRA,
                        FindingState::Contradicted,
                        None,
                    );
                }
            }
        }
        if !account.same(&first.endpoint, &act.target)? {
            let place = location(path(prior, "entering.current.incidence.endpoint"));
            return leg_error(
                account,
                place,
                first,
                Reason::ENDPOINT,
                FindingState::Contradicted,
                Some(&act.target),
            );
        }
        if first.position != 0 {
            let place = location(path(prior, "entering.current.incidence.position"));
            return leg_error(account, place, first, Reason::POSITION, FindingState::Contradicted, None);
        }
    }
    Ok(())
}

// Each role in turn has to stand there once. Only then does the end of T meet the target, and the positions come last
// (´tab:pnacts:tests´).
fn paired_legs(account: &mut Account, prior: bool, index: usize, act: &Act) -> Checked {
    let location = |name| at(field(path(prior, name)), index);
    let place = location(LEGS);
    let order = legs(account, &act.incidence, leg)?;
    let mut ends = [None, None];
    for (slot, role) in ends.iter_mut().zip(["A", "T"]) {
        for &(_, row) in order.rows() {
            account.visit()?;
            if account.equal(&row.role.bytes, role.as_bytes())? && slot.replace(row).is_some() {
                return leg_error(account, place, row, Reason::EXTRA, FindingState::Contradicted, None);
            }
        }
        if slot.is_none() {
            // Nothing in the act says where this leg would end (´conv:pnacts:missing´).
            account.row::<Witness>()?;
            account.text(role.len())?;
            let key = Key {
                tag: Key::ROLE,
                bytes: role.as_bytes().to_vec(),
            };
            let shown = Shown::One(Operand::Key(key));
            return Err(refusal(
                account,
                place,
                Reason::MISSING,
                FindingState::Contradicted,
                None,
                shown,
            ));
        }
    }
    let [Some(a), Some(t)] = ends else {
        return Err(mistake(account, place));
    };
    if !account.same(&t.endpoint, &act.target)? {
        let here = location("entering.current.incidence.endpoint");
        return leg_error(
            account,
            here,
            t,
            Reason::ENDPOINT,
            FindingState::Contradicted,
            Some(&act.target),
        );
    }
    for (row, position) in [(a, 0), (t, 1)] {
        account.visit()?;
        if row.position != position {
            let here = location("entering.current.incidence.position");
            return leg_error(account, here, row, Reason::POSITION, FindingState::Contradicted, None);
        }
    }
    Ok(())
}

// Show D > 0 and G ≥ D for each earlier author (´tab:pnsecond:order´) and then F ≥ 0 for each participant
// (´alg:pnfirst:subject´). One finding holds the comparisons of all, so pay for them and make their room at once. One by
// one, each would move all earlier ones.
fn nonnegative(account: &mut Account, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    let (amounts, rows) = (maps.amounts.rows(), maps.gross.rows());
    let count = 2 * amounts.len() + rows.len();
    (0..count).try_for_each(|_| account.row::<Comparison>())?;
    evidence.reserve_exact(count);
    for &(i, row) in amounts {
        account.visit()?;
        let debit = at(field("entering.prior_amounts.debit"), i);
        let zero = zero_like(account, debit, &row.debit)?;
        for (place, left, relation, right, reason) in [
            (debit, &row.debit, Relation::Greater, &zero, Reason::POSITIVE),
            (
                at(field("entering.prior_amounts.gross"), i),
                &row.gross,
                Relation::GreaterEqual,
                &row.debit,
                Reason::ORDER,
            ),
        ] {
            let (valid, mut comparison) = compare_values(account, place, left, relation, right)?;
            if let Comparison::Tested(test) = &mut comparison {
                test.subject = Some(account.keep(&row.actor)?);
            }
            evidence.push(comparison);
            prove(account, valid, place, reason)?;
        }
    }
    for &(i, row) in rows {
        account.visit()?;
        let location = at(field(MONEY), i);
        let zero = zero_like(account, location, &row.amount)?;
        let (valid, mut comparison) = compare_values(account, location, &row.amount, Relation::GreaterEqual, &zero)?;
        if let Comparison::Tested(test) = &mut comparison {
            test.subject = Some(account.keep(&row.actor)?);
        }
        evidence.push(comparison);
        prove(account, valid, location, Reason::NONNEGATIVE)?;
    }
    Ok(())
}

const REQUIRED: &str = "entering.current.mandatory";

pub(super) fn has(account: &mut Account, names: &[&str], name: &Key) -> Checked<bool> {
    for own in names {
        if account.equal(&name.bytes, own.as_bytes())? {
            return Ok(true);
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
pub(super) fn coordinate(account: &mut Account, place: Place, why: Reason, family: &Key, name: &Key) -> Checked {
    account.row::<Witness>()?;
    let within = Some(ActField::Coordinate {
        family: account.keep(family)?,
        name: account.keep(name)?,
    });
    Err(refusal(account, place, why, FindingState::Contradicted, within, Shown::Row))
}

// No name stands twice in an act by now (´alg:pnfirst:priority´).
pub(super) fn mandatory(account: &mut Account, maps: &Maps<'_>) -> Checked {
    for (prior, index, act) in maps.catalogue() {
        account.visit()?;
        let place = at(field(path(prior, REQUIRED)), index);
        let names = listed(account, &act.family, place)?.names;
        for row in &act.mandatory {
            account.visit()?;
            if !has(account, names, &row.name)? {
                return coordinate(account, place, Reason::EXTRA, &act.family, &row.name);
            }
        }
        for name in names {
            if count(account, act.mandatory.iter().map(|row| &row.name), name.as_bytes())? == 0 {
                let name = declared(account, name)?;
                return coordinate(account, place, Reason::MISSING, &act.family, &name);
            }
        }
    }
    Ok(())
}

// Only a failure identifies the coordinate whose comparison a reader sees (´alg:pnfirst:subject´).
fn ranges(account: &mut Account, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    for (prior, index, act) in maps.catalogue() {
        account.visit()?;
        let place = at(field(path(prior, REQUIRED)), index);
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
                    return coordinate(account, place, Reason::RANGE, &act.family, &row.name);
                }
            }
        }
    }
    Ok(())
}

// The fields of an event in its own list, in the order of a row (´tab:pntrade:tests´).
fn places(old: bool, index: usize) -> [Place; 6] {
    let names = if old {
        [
            "entering.persistent_settlements.accept",
            "entering.persistent_settlements.ratify",
            "entering.persistent_settlements.item",
            "entering.persistent_settlements.seller",
            "entering.persistent_settlements.buyer",
            "entering.persistent_settlements.boundary",
        ]
    } else {
        [
            "entering.new_settlements.accept",
            "entering.new_settlements.ratify",
            "entering.new_settlements.item",
            "entering.new_settlements.seller",
            "entering.new_settlements.buyer",
            "entering.new_settlements.boundary",
        ]
    };
    names.map(|name| at(field(name), index))
}

// The act that an event names, with the list that holds it. The event itself may stand in the other one.
fn named<'a>(
    account: &mut Account,
    maps: &Maps<'a>,
    place: Place,
    id: &Key,
    family: &'static str,
) -> Checked<(bool, usize, &'a Act)> {
    let Some(found) = maps.lookup(account, id)? else {
        one(account, place, Reason::MISSING, FindingState::Contradicted, id)?;
        return Err(mistake(account, place));
    };
    let (.., act) = found;
    if !account.equal(&act.family.bytes, family.as_bytes())? {
        let expected = declared(account, family)?;
        key_pair(
            account,
            place,
            Reason::FAMILY,
            FindingState::Contradicted,
            &expected,
            &act.family,
        )?;
    }
    Ok(found)
}

// A reference has no role, so every act that both name is a candidate, and one that fits is enough
// (´conv:pntrade:links´).
fn common_bid(account: &mut Account, maps: &Maps<'_>, sale: &Settlement, accept: &Act, links: &Index<'_, Key>) -> Checked<bool> {
    for id in &accept.act_references {
        account.visit()?;
        if links.find(account, (id, None))?.is_some()
            && let Some((.., bid)) = maps.lookup(account, id)?
            && account.equal(&bid.family.bytes, b"Bid")?
            && account.same(&bid.author, &sale.buyer)?
        {
            for leg in &bid.incidence {
                account.visit()?;
                if account.equal(&leg.role.bytes, b"A")? && account.same(&leg.endpoint, &sale.item)? {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Each event to its end before the next, after all acts have passed their own tests (´tab:pntrade:tests´).
pub(super) fn events(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    let now = &causes.frame.current;
    for (old, order) in [(true, &maps.persistent), (false, &maps.fresh)] {
        for &(index, sale) in order.rows() {
            account.visit()?;
            let [a, r, item, seller, buyer, boundary] = places(old, index);
            let (.., accept) = named(account, maps, a, &sale.accept, "Accept")?;
            let (prior, row, ratify) = named(account, maps, r, &sale.ratify, "Ratify")?;
            both(account, seller, Reason::PARTY, &accept.author, &sale.seller)?;
            both(account, seller, Reason::PARTY, &ratify.target, &sale.seller)?;
            both(account, buyer, Reason::PARTY, &ratify.author, &sale.buyer)?;
            both(account, buyer, Reason::PARTY, &accept.target, &sale.buyer)?;
            // The list dates an event: a new one now, a persistent one neither now nor at the next boundary.
            let when = &sale.boundary;
            if account.same(when, now)? == old || (old && account.same(when, &causes.frame.successor)?) {
                return one(account, boundary, Reason::BOUNDARY, FindingState::Contradicted, when);
            }
            let (Completion::Complete(start), Completion::Complete(end)) = (&accept.completion, &ratify.completion) else {
                return Err(mistake(account, boundary));
            };
            both(account, boundary, Reason::BOUNDARY, end, when)?;
            if old && account.same(start, now)? {
                return key_pair(account, boundary, Reason::BOUNDARY, FindingState::Contradicted, start, when);
            }
            let links = sorted(account, &ratify.act_references, |id| (id, None))?;
            if links.find(account, (&sale.accept, None))?.is_none() {
                let place = at(field(path(prior, "entering.current.act_references")), row);
                return one(account, place, Reason::MISSING, FindingState::Contradicted, &sale.accept);
            }
            if !common_bid(account, maps, sale, accept, &links)? {
                return one(account, item, Reason::BID, FindingState::Contradicted, &sale.item);
            }
        }
    }
    Ok(())
}
