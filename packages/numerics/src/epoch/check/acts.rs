//! Registrations, including the lists scoped to one identity (´alg:pnfirst:legs´).

use super::super::{
    ordering::{compare_leg, legs},
    values::{Act, Incidence},
};
use super::{
    Account, Causes, Checked, Comparison, Completion, Copied, FAMILIES, FaultKind, FindingState, Index, Key, Maps, Operand,
    Ordering, Place, Refusal, Relation, Shown, Within, Witness, absent, at, compare, compare_values, distinct, field, invalid,
    key_pair, known, leaves, mistake, position, prove, sorted, zero_like,
};

const ACTS: &str = "Entering.current";
const BINDINGS: &str = "Frame.anchors";
const MONEY: &str = "Entering.F";
const LEGS: &str = "Entering.current.incidence";

pub(super) fn refusal(
    account: &mut Account,
    place: Place,
    why: &'static str,
    state: FindingState,
    within: Option<Within>,
    shown: Shown,
) -> Refusal {
    let mut error = if state == FindingState::Unresolved {
        Refusal::from(account.fault(FaultKind::Unsupported, place, why))
    } else {
        invalid(account, place, why, state)
    };
    error.fault.witness = Some(Box::new(Witness { within, shown }));
    error
}

pub(super) fn one(account: &mut Account, place: Place, why: &'static str, state: FindingState, key: &Key) -> Checked {
    account.row::<Witness>()?;
    let key = account.keep(key)?;
    Err(refusal(account, place, why, state, None, Shown::One(Operand::Key(key))))
}

fn both(account: &mut Account, place: Place, why: &'static str, expected: &Key, actual: &Key) -> Checked {
    if account.same(expected, actual)? {
        return Ok(());
    }
    key_pair(account, place, why, FindingState::Contradicted, expected, actual)
}

pub(super) fn repeated(account: &mut Account, place: Place, left: usize, right: usize, within: Option<Within>) -> Checked {
    if within.is_none() {
        account.row::<Witness>()?;
    }
    let a = left.min(right);
    let b = left.max(right);
    let shown = Shown::Positions(position(a), position(b));
    Err(refusal(account, place, "duplicate", FindingState::Defective, within, shown))
}

fn leg(row: &Incidence) -> (&Key, &Key, u32) {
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

impl<'a> Copied<'a> {
    // Acts pair by identity like the rows of any map. After that both orders agree step by step.
    pub(super) fn current(&mut self, own: &Index<'a, Act>, copy: &Index<'a, Act>) -> Checked {
        self.paired(own, copy, leaves::current)?;
        for (&left, &right) in own.rows().iter().zip(copy.rows()) {
            self.account.visit()?;
            self.inside(left, right)?;
        }
        Ok(())
    }

    fn inside(&mut self, own: (usize, &'a Act), copy: (usize, &'a Act)) -> Checked {
        let (x, y) = (own.1, copy.1);
        let first = legs(self.account, &x.incidence, leg)?;
        let second = legs(self.account, &y.incidence, leg)?;
        // The missing entry supplies the witness, but the paired act supplies the copy position.
        let missing = |account: &mut Account, leaf: &mut leaves::Leaf<'_>| {
            leaf.copy = at(leaf.copy, copy.0);
            absent(account, self.causes, self.copy, leaf, true)
        };
        macro_rules! rows {
            ($name:ident,$a:expr,$b:expr,$cmp:ident) => {{
                let (a, b) = ($a, $b);
                for i in 0..a.rows().len().max(b.rows().len()) {
                    self.account.visit()?;
                    match (a.rows().get(i), b.rows().get(i)) {
                        (Some(&(l, u)), Some(&(r, v))) => {
                            let order = $cmp(self.account, a.key(u), b.key(v))?;
                            let mut left = leaves::$name(self.account, own, l)?;
                            let right = leaves::$name(self.account, copy, r)?;
                            match order {
                                Ordering::Equal => self.bind(&left, &right)?,
                                Ordering::Less => return Err(missing(self.account, &mut left[0])?),
                                Ordering::Greater => return Err(absent(self.account, self.causes, self.copy, &right[0], false)?),
                            }
                        }
                        (Some(&(l, _)), None) => {
                            let mut row = leaves::$name(self.account, own, l)?;
                            return Err(missing(self.account, &mut row[0])?);
                        }
                        (None, Some(&(r, _))) => {
                            let extra = leaves::$name(self.account, copy, r)?;
                            return Err(absent(self.account, self.causes, self.copy, &extra[0], false)?);
                        }
                        (None, None) => break,
                    }
                }
            }};
        }
        rows!(incidence, first, second, compare_leg);
        rows!(
            mandatory,
            sorted(self.account, &x.mandatory, |v| (&v.name, None))?,
            sorted(self.account, &y.mandatory, |v| (&v.name, None))?,
            compare
        );
        rows!(
            contextual,
            sorted(self.account, &x.contextual, |v| (&v.name, None))?,
            sorted(self.account, &y.contextual, |v| (&v.name, None))?,
            compare
        );
        rows!(
            act_references,
            sorted(self.account, &x.act_references, |v| (v, None))?,
            sorted(self.account, &y.act_references, |v| (v, None))?,
            compare
        );
        rows!(
            profile_references,
            sorted(self.account, &x.profile_references, |v| (v, None))?,
            sorted(self.account, &y.profile_references, |v| (v, None))?,
            compare
        );
        Ok(())
    }
}

pub(super) fn forms(account: &mut Account, causes: &Causes) -> Checked {
    for (index, act) in causes.entering.current.iter().enumerate() {
        account.visit()?;
        let family = at(field("Entering.current.family"), index);
        known(account, &act.family, FAMILIES, family)?;
        if !account.equal(&act.family.bytes, b"Registration")? {
            return one(account, family, "form", FindingState::Unresolved, &act.family);
        }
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
        // Coverage has found the anchor of every author.
        let target = location("Entering.current.target");
        let Some((_, anchor)) = maps.anchors.find(account, (&act.author, None))? else {
            return Err(mistake(account, target));
        };
        both(account, target, "target", &anchor.profile, &act.target)?;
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

// Registration has no mandatory coordinates. Contextual coordinates bind only the copy.
pub(super) fn mandatory(account: &mut Account, maps: &Maps<'_>) -> Checked {
    for (i, act) in maps.acts.rows() {
        account.visit()?;
        if let Some(row) = act.mandatory.first() {
            account.row::<Witness>()?;
            let within = Within::Coordinate {
                family: account.keep(&act.family)?,
                name: account.keep(&row.name)?,
            };
            return Err(refusal(
                account,
                at(field("Entering.current.mandatory"), *i),
                "extra",
                FindingState::Contradicted,
                Some(within),
                Shown::Row,
            ));
        }
    }
    Ok(())
}
