//! The record's copy beside the caller's causes (´dec:pnfirst:order´), (´conv:pnfirst:prefix´).

use std::{array::from_ref, cmp::Ordering};

use super::super::{
    ordering::{compare_leg, legs},
    values::{Act, Grid, Incidence, Named, Representation},
};
use super::acts::leg;
use super::{
    Account, Causes, Checked, Fault, Field, FindingState, Held, Index, Key, Leaf, Maps, Operand, Place, Project, Refusal, Shown,
    Value, Within, Witness, answer, at, compare, leaves, mistake, record, refusal, sorted,
};

// The record's copy is compared and never judged (´dec:pnfirst:order´). The compiler does not
// notice a list that `associate` leaves out.
pub(super) struct Copied<'a> {
    pub account: &'a mut Account,
    pub causes: &'a Causes,
    pub copy: &'a Causes,
}

impl<'a> Copied<'a> {
    pub(super) fn associate(&mut self, own: &Maps<'a>) -> Checked {
        let entering = &self.copy.entering;
        for (extra, path) in [
            (
                self.copy.frame.overrides.first().map(|r| &r.name),
                "Record.causes.Frame.overrides",
            ),
            (
                entering.persistent_settlements.first().map(|r| &r.accept),
                "Record.causes.Entering.persistent-settlements",
            ),
            (
                entering.new_settlements.first().map(|r| &r.accept),
                "Record.causes.Entering.new-settlements",
            ),
        ] {
            if let Some(key) = extra {
                self.account.row::<Witness>()?;
                let shown = Shown::Both {
                    expected: None,
                    actual: Some(Operand::Key(self.account.keep(key)?)),
                };
                return Err(refusal(
                    self.account,
                    at(record(path), 0),
                    "binding",
                    FindingState::Contradicted,
                    None,
                    shown,
                ));
            }
        }
        let copy = Maps::index(self.account, self.copy)?;
        self.paired(&own.anchors, &copy.anchors, leaves::anchors)?;
        self.paired(&own.completed, &copy.completed, leaves::completed)?;
        let left = leaves::singles(self.account, self.causes)?;
        let right = leaves::singles(self.account, self.copy)?;
        let (ours, theirs) = (self.causes, self.copy);
        for (leaf, other) in left.iter().zip(&right) {
            self.bind(from_ref(leaf), from_ref(other))?;
            // The fields of a grid follow the last one that both alternatives have (´alg:pnwidth:declare´).
            match leaf.field {
                Field::RepresentationEndpoint(_) => self.grid(
                    &ours.present.representation,
                    &theirs.present.representation,
                    leaves::representation,
                )?,
                Field::NextEndpoint(_) => self.grid(
                    &ours.controller.next_representation,
                    &theirs.controller.next_representation,
                    leaves::next_representation,
                )?,
                _ => {}
            }
        }
        self.catalogue(&own.prior, &copy.prior, true)?;
        self.catalogue(&own.acts, &copy.acts, false)?;
        self.paired(&own.amounts, &copy.amounts, leaves::prior_amounts)?;
        self.paired(&own.rules, &copy.rules, leaves::rules)?;
        self.paired(&own.families, &copy.families, leaves::families)?;
        self.paired(&own.coordinates, &copy.coordinates, leaves::coordinates)?;
        self.paired(&own.weights, &copy.weights, leaves::weights)?;
        self.paired(&own.masses, &copy.masses, leaves::masses)?;
        self.paired(&own.parameters, &copy.parameters, leaves::parameters)?;
        self.paired(&own.thresholds, &copy.thresholds, leaves::thresholds)?;
        let (own, copy) = (&self.causes.standing, &self.copy.standing);
        self.listed(&own.depth_masses, &copy.depth_masses, leaves::depth_masses)?;
        self.listed(&own.hop_shape, &copy.hop_shape, leaves::hop_shape)?;
        self.listed(&own.rungs, &copy.rungs, leaves::rungs)
    }

    // The caller repeats no key. So at the first two keys that differ the lesser row stands alone.
    pub(super) fn paired<T, const N: usize>(
        &mut self,
        own: &Index<'a, T>,
        copy: &Index<'a, T>,
        project: Project<'a, T, N>,
    ) -> Checked {
        for step in 0..own.rows().len().max(copy.rows().len()) {
            self.account.visit()?;
            let (alone, expected) = match (own.rows().get(step), copy.rows().get(step)) {
                (Some(&left), Some(&right)) => match compare(self.account, own.key(left.1), copy.key(right.1))? {
                    Ordering::Equal => {
                        let (left, right) = (project(self.account, left)?, project(self.account, right)?);
                        self.bind(&left, &right)?;
                        continue;
                    }
                    Ordering::Less => (left, true),
                    Ordering::Greater => (right, false),
                },
                (Some(&row), None) => (row, true),
                (None, Some(&row)) => (row, false),
                (None, None) => break,
            };
            let leaf = project(self.account, alone)?;
            return Err(absent(self.account, self.causes, self.copy, &leaf[0], expected)?);
        }
        Ok(())
    }

    fn listed<const N: usize>(&mut self, own: &'a [Value], copy: &'a [Value], project: Project<'a, Value, N>) -> Checked {
        for (step, (left, right)) in own.iter().zip(copy).enumerate() {
            let (left, right) = (project(self.account, (step, left))?, project(self.account, (step, right))?);
            self.bind(&left, &right)?;
        }
        let shared = own.len().min(copy.len());
        if let Some(alone) = own.get(shared).or(copy.get(shared)) {
            let leaf = project(self.account, (shared, alone))?;
            return Err(absent(self.account, self.causes, self.copy, &leaf[0], own.len() > shared)?);
        }
        Ok(())
    }

    fn bind<const N: usize>(&mut self, own: &[Leaf<'a>; N], copy: &[Leaf<'a>; N]) -> Checked {
        for (left, right) in own.iter().zip(copy) {
            if !same_operand(self.account, &answer(self.causes, left), &answer(self.copy, right))? {
                return Err(difference(self.account, self.causes, self.copy, Some(left), Some(right))?);
            }
        }
        Ok(())
    }

    // A different alternative has failed at its tag before. So both sides declare a grid here or neither does.
    fn grid<const N: usize>(
        &mut self,
        own: &'a Representation,
        copy: &'a Representation,
        project: fn(&mut Account, &'a Grid) -> Result<[Leaf<'a>; N], Fault>,
    ) -> Checked {
        if let (Some(left), Some(right)) = (own.delivery.grid(), copy.delivery.grid()) {
            let (left, right) = (project(self.account, left)?, project(self.account, right)?);
            self.bind(&left, &right)?;
        }
        Ok(())
    }

    // Acts pair by identity like the rows of any map. After that both orders agree step by step.
    fn catalogue(&mut self, own: &Index<'a, Act>, copy: &Index<'a, Act>, prior: bool) -> Checked {
        self.paired(own, copy, if prior { leaves::prior } else { leaves::current })?;
        for (&left, &right) in own.rows().iter().zip(copy.rows()) {
            self.account.visit()?;
            self.inside(left, right, prior)?;
        }
        Ok(())
    }

    fn inside(&mut self, own: (usize, &'a Act), copy: (usize, &'a Act), prior: bool) -> Checked {
        let (x, y) = (own.1, copy.1);
        let first = legs(self.account, &x.incidence, leg)?;
        let second = legs(self.account, &y.incidence, leg)?;
        // The missing entry supplies the witness, but the paired act supplies the copy position.
        let missing = |account: &mut Account, leaf: &mut leaves::Leaf<'_>| {
            leaf.copy = at(leaf.copy, copy.0);
            absent(account, self.causes, self.copy, leaf, true)
        };
        macro_rules! rows {
            ($name:ident,$old:ident,$a:expr,$b:expr,$cmp:ident) => {{
                let (a, b) = ($a, $b);
                let lend = if prior { leaves::$old } else { leaves::$name };
                for i in 0..a.rows().len().max(b.rows().len()) {
                    self.account.visit()?;
                    match (a.rows().get(i), b.rows().get(i)) {
                        (Some(&(l, u)), Some(&(r, v))) => {
                            let order = $cmp(self.account, a.key(u), b.key(v))?;
                            let mut left = lend(self.account, own, l)?;
                            let right = lend(self.account, copy, r)?;
                            match order {
                                Ordering::Equal => self.bind(&left, &right)?,
                                Ordering::Less => return Err(missing(self.account, &mut left[0])?),
                                Ordering::Greater => return Err(absent(self.account, self.causes, self.copy, &right[0], false)?),
                            }
                        }
                        (Some(&(l, _)), None) => {
                            let mut row = lend(self.account, own, l)?;
                            return Err(missing(self.account, &mut row[0])?);
                        }
                        (None, Some(&(r, _))) => {
                            let extra = lend(self.account, copy, r)?;
                            return Err(absent(self.account, self.causes, self.copy, &extra[0], false)?);
                        }
                        (None, None) => break,
                    }
                }
            }};
        }
        rows!(incidence, prior_incidence, first, second, compare_leg);
        rows!(
            mandatory,
            prior_mandatory,
            sorted(self.account, &x.mandatory, |v| (&v.name, None))?,
            sorted(self.account, &y.mandatory, |v| (&v.name, None))?,
            compare
        );
        rows!(
            contextual,
            prior_contextual,
            sorted(self.account, &x.contextual, |v| (&v.name, None))?,
            sorted(self.account, &y.contextual, |v| (&v.name, None))?,
            compare
        );
        rows!(
            act_references,
            prior_act_references,
            sorted(self.account, &x.act_references, |v| (v, None))?,
            sorted(self.account, &y.act_references, |v| (v, None))?,
            compare
        );
        rows!(
            profile_references,
            prior_profile_references,
            sorted(self.account, &x.profile_references, |v| (v, None))?,
            sorted(self.account, &y.profile_references, |v| (v, None))?,
            compare
        );
        Ok(())
    }
}

// The row inside an act to which a leaf belongs, on the side on which the leaf was read.
enum InnerRow<'a> {
    Leg(&'a Incidence),
    Coordinate(&'a Key, &'a Named),
    Reference(u32, &'a Key),
}

fn inner_row<'a>(causes: &'a Causes, leaf: &Leaf<'a>) -> Option<InnerRow<'a>> {
    let list = if leaf.prior_child() {
        &causes.entering.prior
    } else {
        &causes.entering.current
    };
    let act = list.get(leaf.place.row? as usize)?;
    let offset = leaf.inner?;
    let index = offset as usize;
    Some(match leaf.field {
        Field::LegRole(_) | Field::LegPosition(_) | Field::LegEndpoint(_) => InnerRow::Leg(act.incidence.get(index)?),
        Field::MandatoryName(_) | Field::MandatoryValue(_) => InnerRow::Coordinate(&act.family, act.mandatory.get(index)?),
        Field::ContextualName(_) | Field::ContextualValue(_) => InnerRow::Coordinate(&act.family, act.contextual.get(index)?),
        Field::ActReference(key) | Field::ProfileReference(key) => InnerRow::Reference(offset, key),
        _ => return None,
    })
}

// Name that row in the evidence. A leaf outside the inner lists has none.
pub(super) fn within(account: &mut Account, causes: &Causes, leaf: &Leaf<'_>, place: Place) -> Checked<Option<Within>> {
    if leaf.inner.is_none() {
        return Ok(None);
    }
    Ok(Some(match inner_row(causes, leaf) {
        Some(InnerRow::Leg(leg)) => Within::Leg(account.keep(leg)?),
        Some(InnerRow::Coordinate(family, row)) => Within::Coordinate {
            family: account.keep(family)?,
            name: account.keep(&row.name)?,
        },
        Some(InnerRow::Reference(offset, key)) => Within::Reference {
            offset,
            key: account.keep(key)?,
        },
        None => return Err(mistake(account, place)),
    }))
}

fn operand(account: &mut Account, causes: &Causes, leaf: &Leaf<'_>) -> Checked<Operand> {
    Ok(match leaf.field {
        Field::Price(x) => Operand::PriceForm(account.keep(x)?),
        Field::NextPolicy(x) => Operand::NextPolicy(account.keep(x)?),
        Field::Granularity(x) => Operand::Granularity(account.keep(x)?),
        // `within` already names the key of this row, so show the rest of it.
        Field::LegRole(_) | Field::MandatoryName(_) | Field::ContextualName(_) => match inner_row(causes, leaf) {
            Some(InnerRow::Leg(leg)) => Operand::Position(leg.position),
            Some(InnerRow::Coordinate(_, row)) => Operand::Value(account.keep(&row.value)?),
            _ => return Err(mistake(account, leaf.copy)),
        },
        _ => match answer(causes, leaf) {
            Held::Key(x, ..) | Held::Conditional(x, ..) | Held::Excluded(x) => Operand::Key(account.keep(x)?),
            Held::Position(x) => Operand::Position(x),
            Held::Complete(x) => Operand::Completion(account.keep(x)?),
            Held::Value(x, ..) => Operand::Value(account.keep(x)?),
            Held::Relation(x) | Held::Endpoint(x) => Operand::Relation(account.keep(x)?),
            Held::Metric(x) => Operand::Metric(account.keep(x)?),
            Held::Delivery(x) => Operand::Delivery(account.keep(x)?),
            // Every alternative without content is answered above.
            Held::Bare => return Err(mistake(account, leaf.copy)),
        },
    })
}

fn absent(account: &mut Account, own: &Causes, copy: &Causes, leaf: &Leaf<'_>, expected: bool) -> Checked<Refusal> {
    if expected {
        difference(account, own, copy, Some(leaf), None)
    } else {
        difference(account, own, copy, None, Some(leaf))
    }
}

fn difference(
    account: &mut Account,
    own: &Causes,
    copy: &Causes,
    left: Option<&Leaf<'_>>,
    right: Option<&Leaf<'_>>,
) -> Checked<Refusal> {
    account.row::<Witness>()?;
    let Some(leaf) = right.or(left) else {
        return Err(mistake(account, record("Record.causes")));
    };
    let within = within(account, if right.is_some() { copy } else { own }, leaf, leaf.copy)?;
    let expected = left.map(|l| operand(account, own, l)).transpose()?;
    let actual = right.map(|r| operand(account, copy, r)).transpose()?;
    let mut place = leaf.copy;
    if left.is_none() || right.is_none() {
        place.field = match leaf.field {
            Field::PriorIdentity(_) => "Record.causes.Entering.prior",
            Field::ActIdentity(_) => "Record.causes.Entering.current",
            Field::PriorActor(_) => "Record.causes.Entering.prior-amounts",
            _ => place.field,
        };
    }
    if matches!(within, Some(Within::Leg(_))) {
        place.field = if leaf.prior_child() {
            "Record.causes.Entering.prior.incidence"
        } else {
            "Record.causes.Entering.current.incidence"
        };
    }
    Ok(refusal(
        account,
        place,
        "binding",
        FindingState::Contradicted,
        within,
        Shown::Both { expected, actual },
    ))
}

pub(super) fn same_operand(account: &mut Account, left: &Held<'_>, right: &Held<'_>) -> Result<bool, Fault> {
    match (left, right) {
        (Held::Complete(x), Held::Complete(y)) => account.same(*x, *y),
        (Held::Position(x), Held::Position(y)) => account.same(x, y),
        (Held::Conditional(x, ..), Held::Conditional(y, ..)) | (Held::Key(x, ..), Held::Key(y, ..)) => account.same(*x, *y),
        (Held::Value(x, ..), Held::Value(y, ..)) => account.same(*x, *y),
        (Held::Endpoint(x), Held::Endpoint(y)) | (Held::Relation(x), Held::Relation(y)) => account.same(*x, *y),
        (Held::Metric(x), Held::Metric(y)) => account.same(*x, *y),
        (Held::Delivery(x), Held::Delivery(y)) => account.same(*x, *y),
        (Held::Bare, Held::Bare) => account.visit().map(|()| true),
        _ => Ok(false),
    }
}
