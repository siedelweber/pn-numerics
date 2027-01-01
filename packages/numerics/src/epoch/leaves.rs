//! One list of all leaves of Causes (´tab:pnfirst:exports´). After import, walk the
//! caller's causes or the record's copy of them, each in its supplied order.
//! What a leaf may hold is for each call to say, in one match over `Field` without a
//! catch-all. The call pays for the entries it keeps, as many as `count` says, and words
//! its refusals. `singles` lends every leaf outside the lists, and the function named for a
//! list lends a single row of it. The function named for a representation lends the fields
//! of its grid, and only a declared grid has these leaves (´alg:pnwidth:declare´). The leaf
//! of the delivery comes before them and stands for the alternative alone. A function for a
//! list inside an act takes the act with its position and borrows the row by its offset, so
//! act and row cannot come apart. An outer row comes from the caller. Lists of one type,
//! such as rules and thresholds, are not told apart there. So an earlier act needs the
//! functions that begin with `prior`. Its direct fields are variants of their own, but its
//! inner rows share theirs with those of a current act. There a call asks `prior_child`
//! first, since its match compiles without that question (´alg:pnsecond:dates´).

use super::{
    account::Account,
    values::{
        Act, Anchor, Causes, Completion, Controller, Coordinate, Delivery, Entering, Fault, Frame, Granularity, Grid, Gross,
        Incidence, Key, Mass, Metric, Named, NextPolicy, Place, Present, PriceForm, PriorAmounts, Projection, Relation,
        Representation, Rule, Settlement, StandingRules, Value,
    },
};

pub(super) const fn place(projection: Projection, field: &'static str) -> Place {
    Place {
        projection,
        field,
        row: None,
    }
}

/// The place at a row of an imported list (´alg:pnfirst:account´).
///
/// # Panics
/// Panics only if u32 cannot hold the offset, which no row of an imported list can bring about.
pub(super) fn at(mut location: Place, index: usize) -> Place {
    location.row = Some(u32::try_from(index).expect("imported row position"));
    location
}

#[derive(Debug)]
pub(super) struct Leaf<'a> {
    pub field: Field<'a>,
    /// Supplied position within the act's list. Both places keep the act offset.
    pub inner: Option<u32>,
    /// In the caller's causes.
    pub place: Place,
    /// The same field and row in the record's copy.
    pub copy: Place,
}

impl Leaf<'_> {
    /// Whether this is a field of an inner row of an earlier act. The place tells it, because one more field here would
    /// enlarge what Check stores for every leaf and so charge first epochs more (´tab:pnfirst:charges´).
    pub(super) fn prior_child(&self) -> bool {
        self.inner.is_some() && self.place.field.starts_with("entering.prior.")
    }
}

// The payload type travels with its name, so neither route needs a second
// match to recover it. The caller supplies its own expectations for each arm.
macro_rules! leaves {
    ($pattern:pat => { $($single:ident $path:literal => $kind:ident($part:ident);)+ }
     $(if $owner:ident.$form:ident: $option:ident as ($option_pattern:pat) {
        $($term:ident $spot:literal => $held:ident($lent:ident);)+
     })+
     $(for $group:ident.$list:ident: $row:ident as ($pattern_row:pat) {
        $($name:ident $label:literal => $ty:ident($value:ident);)+
     } $(with ($($nested:ident => $lend:ident),+))?)+
     $(inside $sub:ident, $old:ident: $child:ident as ($child_pattern:pat) {
        $($inner:ident $suffix:literal => $payload:ident($borrow:ident);)+
     })+) => {
        #[derive(Debug)]
        pub(super) enum Field<'a> {
            $($single(&'a $kind),)+
            $($($term(&'a $held),)+)+
            $($($name(&'a $ty),)+)+
            $($($inner(&'a $payload),)+)+
        }

        #[cfg(test)]
        impl Field<'_> {
            fn measure(&self, account: &mut Account) -> Result<std::ops::Range<usize>, Fault> {
                match self {
                    $($(Self::$inner(x) => imported(account, *x),)+)+
                    $(Self::$single(x) => imported(account, *x),)+
                    $($(Self::$term(x) => imported(account, *x),)+)+
                    $($(Self::$name(x) => imported(account, *x),)+)+
                }
            }
        }

        // Reads only the lengths of the lists and pays one visit for each and for each declared grid.
        pub(super) fn count(account: &mut Account, causes: &Causes) -> Result<usize, Fault> {
            let mut total = [$(stringify!($single)),+].len();
            $(
                if causes.$owner.$form.delivery.grid().is_some() {
                    account.visit()?;
                    total += [$(stringify!($term)),+].len();
                }
            )+
            $(
                account.visit()?;
                let width = [$(stringify!($name)),+].len();
                // Each leaf except the one granularity tag owns distinct bytes in live storage, so the count fits usize.
                total += causes.$group.$list.len() * width;
            )+
            for act in causes.entering.prior.iter().chain(&causes.entering.current) {
                account.visit()?;
                $(
                    account.visit()?;
                    total += act.$sub.len() * [$(stringify!($inner)),+].len();
                )+
            }
            Ok(total)
        }

        // One visit pays for the whole row, however many of its leaves the call keeps.
        $(
            pub(super) fn $list<'a>(
                account: &mut Account,
                (index, row): (usize, &'a $row),
            ) -> Result<[Leaf<'a>; [$(stringify!($name)),+].len()], Fault> {
                account.visit()?;
                let $pattern_row = row;
                $(let _ = ($($nested,)+);)?
                Ok([$({
                    let input = place(Projection::Causes, $label);
                    let copy = place(Projection::Record, concat!("record.causes.", $label));
                    Leaf {
                        inner: None,
                        field: Field::$name($value),
                        place: at(input, index),
                        copy: at(copy, index),
                    }
                }),+])
            }
        )+

        pub(super) fn singles<'a>(
            account: &mut Account,
            causes: &'a Causes,
        ) -> Result<[Leaf<'a>; [$(stringify!($single)),+].len()], Fault> {
            account.visit()?;
            let $pattern = causes;
            // The pattern names the lists too. Their rows come from the functions above.
            let _ = ($($list,)+);
            Ok([$(Leaf {
                inner: None,
                field: Field::$single($part),
                place: place(Projection::Causes, $path),
                copy: place(Projection::Record, concat!("record.causes.", $path)),
            }),+])
        }

        $(
            pub(super) fn $form<'a>(
                account: &mut Account,
                terms: &'a $option,
            ) -> Result<[Leaf<'a>; [$(stringify!($term)),+].len()], Fault> {
                account.visit()?;
                let $option_pattern = terms;
                Ok([$(Leaf {
                    inner: None,
                    field: Field::$term($lent),
                    place: place(Projection::Causes, $spot),
                    copy: place(Projection::Record, concat!("record.causes.", $spot)),
                }),+])
            }
        )+

        // The offset comes from this list of this act, as an index or an enumeration gives it. Any other panics.
        $(
            pub(super) fn $sub<'a>(
                account: &mut Account,
                (index, act): (usize, &'a Act),
                offset: usize,
            ) -> Result<[Leaf<'a>; [$(stringify!($inner)),+].len()], Fault> {
                account.visit()?;
                let $child_pattern = &act.$sub[offset];
                let inner = Some(u32::try_from(offset).expect("imported inner row"));
                Ok([$({
                    let input = concat!("entering.current.", $suffix);
                    let copy = concat!("record.causes.entering.current.", $suffix);
                    Leaf {
                        field: Field::$inner($borrow),
                        inner,
                        place: at(place(Projection::Causes, input), index),
                        copy: at(place(Projection::Record, copy), index),
                    }
                }),+])
            }

            pub(super) fn $old<'a>(
                account: &mut Account,
                row: (usize, &'a Act),
                offset: usize,
            ) -> Result<[Leaf<'a>; [$(stringify!($inner)),+].len()], Fault> {
                let mut fields = self::$sub(account, row, offset)?;
                for (leaf, (input, copy)) in fields.iter_mut().zip([$(
                    (concat!("entering.prior.", $suffix), concat!("record.causes.entering.prior.", $suffix)),
                )+]) {
                    leaf.place.field = input;
                    leaf.copy.field = copy;
                }
                Ok(fields)
            }
        )+

        pub(super) fn walk<'a>(
            account: &mut Account,
            causes: &'a Causes,
            mut visit: impl FnMut(&mut Account, Leaf<'a>) -> Result<(), Fault>,
        ) -> Result<(), Fault> {
            for leaf in singles(account, causes)? {
                visit(account, leaf)?;
            }
            $(
                if let Some(terms) = causes.$owner.$form.delivery.grid() {
                    for leaf in self::$form(account, terms)? {
                        visit(account, leaf)?;
                    }
                }
            )+
            $(
                for row in causes.$group.$list.iter().enumerate() {
                    let fields = self::$list(account, row)?;
                    for leaf in fields {
                        visit(account, leaf)?;
                    }
                    $($(
                        for offset in 0..row.1.$nested.len() {
                            for leaf in self::$lend(account, row, offset)? {
                                visit(account, leaf)?;
                            }
                        }
                    )+)?
                }
            )+
            Ok(())
        }
    };
}

// The patterns name every field. With `..` in one of them a new field would go unnoticed.
leaves! {
    Causes {
        frame: Frame {
            overrides, anchors, math, form, current: current_boundary, successor, interpretation, unit, granularity,
        },
        present: Present {
            boundary, numeraire, wall, policy, capacity, price,
            representation: Representation {
                delivery: representation_delivery,
                boundary: representation_boundary,
                unit: representation_unit,
                metric: representation_metric,
                limit: representation_limit,
                relation: representation_relation,
            },
        },
        controller: Controller {
            law, floor, full_strength, deadband, absolute_cap, relative_cap, next_boundary, next_numeraire, next_policy, rules,
            next_representation: Representation {
                delivery: next_representation_delivery,
                boundary: next_representation_boundary,
                unit: next_representation_unit,
                metric: next_representation_metric,
                limit: next_representation_limit,
                relation: next_representation_relation,
            },
        },
        standing_rules: StandingRules {
            identity, self_base, activation, gain, cap_lemma, depth, margin, families, coordinates, weights, masses, parameters,
            depth_masses, hop_shape, rungs, thresholds,
        },
        entering: Entering { prior, current, prior_amounts, gross, persistent_settlements, new_settlements },
    } => {
        Math "frame.math" => Key(math);
        Form "frame.form" => Key(form);
        Current "frame.current" => Key(current_boundary);
        Successor "frame.successor" => Key(successor);
        Interpretation "frame.interpretation" => Key(interpretation);
        Unit "frame.unit" => Key(unit);
        Granularity "frame.granularity" => Granularity(granularity);
        Boundary "present.boundary" => Key(boundary);
        Numeraire "present.numeraire" => Value(numeraire);
        Wall "present.wall" => Value(wall);
        Policy "present.policy" => Value(policy);
        Capacity "present.capacity" => Value(capacity);
        Price "present.price" => PriceForm(price);
        RepresentationDelivery "present.representation" => Delivery(representation_delivery);
        RepresentationBoundary "present.representation.boundary" => Key(representation_boundary);
        RepresentationUnit "present.representation.unit" => Key(representation_unit);
        RepresentationMetric "present.representation" => Metric(representation_metric);
        RepresentationLimit "present.representation.limit" => Value(representation_limit);
        RepresentationRelation "present.representation" => Relation(representation_relation);
        Law "controller.law" => Key(law);
        Floor "controller.floor" => Value(floor);
        Full "controller.full_strength" => Value(full_strength);
        Deadband "controller.deadband" => Value(deadband);
        AbsoluteCap "controller.absolute_cap" => Value(absolute_cap);
        RelativeCap "controller.relative_cap" => Value(relative_cap);
        NextBoundary "controller.next_boundary" => Key(next_boundary);
        NextNumeraire "controller.next_numeraire" => Value(next_numeraire);
        NextPolicy "controller.next_policy" => NextPolicy(next_policy);
        NextDelivery "controller.next_representation" => Delivery(next_representation_delivery);
        NextRepresentationBoundary "controller.next_representation.boundary" => Key(next_representation_boundary);
        NextRepresentationUnit "controller.next_representation.unit" => Key(next_representation_unit);
        NextMetric "controller.next_representation" => Metric(next_representation_metric);
        NextLimit "controller.next_representation.limit" => Value(next_representation_limit);
        NextRelation "controller.next_representation" => Relation(next_representation_relation);
        Identity "standing_rules.identity" => Key(identity);
        SelfBase "standing_rules.self_base" => Value(self_base);
        Activation "standing_rules.activation" => Key(activation);
        Gain "standing_rules.gain" => Key(gain);
        Lemma "standing_rules.cap_lemma" => Key(cap_lemma);
        Depth "standing_rules.depth" => Value(depth);
        Margin "standing_rules.margin" => Value(margin);
    }
    if present.representation: Grid as (Grid { origin, quantum, selection, tie }) {
        RepresentationOrigin "present.representation.delivery.origin" => Value(origin);
        RepresentationQuantum "present.representation.delivery.quantum" => Value(quantum);
        RepresentationSelection "present.representation.delivery.selection" => Key(selection);
        RepresentationTie "present.representation.delivery.tie" => Key(tie);
    }
    if controller.next_representation: Grid as (Grid { origin, quantum, selection, tie }) {
        NextOrigin "controller.next_representation.delivery.origin" => Value(origin);
        NextQuantum "controller.next_representation.delivery.quantum" => Value(quantum);
        NextSelection "controller.next_representation.delivery.selection" => Key(selection);
        NextTie "controller.next_representation.delivery.tie" => Key(tie);
    }
    for frame.overrides: Named as (row) {
        Override "frame.overrides" => Named(row);
    }
    for frame.anchors: Anchor as (Anchor { actor, profile, registration }) {
        AnchorActor "frame.anchors" => Key(actor);
        AnchorProfile "frame.anchors" => Key(profile);
        AnchorRegistration "frame.anchors" => Key(registration);
    }
    for entering.prior_amounts: PriorAmounts as (PriorAmounts { actor, gross, debit }) {
        PriorActor "entering.prior_amounts.actor" => Key(actor);
        PriorGross "entering.prior_amounts.gross" => Value(gross);
        PriorDebit "entering.prior_amounts.debit" => Value(debit);
    }
    for entering.gross: Gross as (Gross { actor, amount }) {
        GrossActor "entering.gross" => Key(actor);
        GrossAmount "entering.gross" => Value(amount);
    }
    for entering.prior: Act as (Act { identity, author, family, source, target, completion, incidence, mandatory, contextual, act_references, profile_references }) {
        PriorIdentity "entering.prior.identity" => Key(identity);
        PriorAuthor "entering.prior.author" => Key(author);
        PriorFamily "entering.prior.family" => Key(family);
        PriorSource "entering.prior.source" => Key(source);
        PriorTarget "entering.prior.target" => Key(target);
        PriorCompletion "entering.prior.completion" => Completion(completion);
    } with (incidence => prior_incidence, mandatory => prior_mandatory, contextual => prior_contextual,
        act_references => prior_act_references, profile_references => prior_profile_references)
    for entering.current: Act as (Act { identity, author, family, source, target, completion, incidence, mandatory, contextual, act_references, profile_references }) {
        ActIdentity "entering.current.identity" => Key(identity);
        ActAuthor "entering.current.author" => Key(author);
        ActFamily "entering.current.family" => Key(family);
        ActSource "entering.current.source" => Key(source);
        ActTarget "entering.current.target" => Key(target);
        ActCompletion "entering.current.completion" => Completion(completion);
    } with (incidence => incidence, mandatory => mandatory, contextual => contextual,
        act_references => act_references, profile_references => profile_references)
    // The kinds of an event are tested after those of both act lists (´tab:pntrade:tests´).
    for entering.persistent_settlements: Settlement as (Settlement { accept, ratify, item, seller, buyer, boundary }) {
        PersistentAccept "entering.persistent_settlements.accept" => Key(accept);
        PersistentRatify "entering.persistent_settlements.ratify" => Key(ratify);
        PersistentItem "entering.persistent_settlements.item" => Key(item);
        PersistentSeller "entering.persistent_settlements.seller" => Key(seller);
        PersistentBuyer "entering.persistent_settlements.buyer" => Key(buyer);
        PersistentBoundary "entering.persistent_settlements.boundary" => Key(boundary);
    }
    for entering.new_settlements: Settlement as (Settlement { accept, ratify, item, seller, buyer, boundary }) {
        NewAccept "entering.new_settlements.accept" => Key(accept);
        NewRatify "entering.new_settlements.ratify" => Key(ratify);
        NewItem "entering.new_settlements.item" => Key(item);
        NewSeller "entering.new_settlements.seller" => Key(seller);
        NewBuyer "entering.new_settlements.buyer" => Key(buyer);
        NewBoundary "entering.new_settlements.boundary" => Key(boundary);
    }
    for controller.rules: Rule as (Rule { name, relation }) {
        RuleName "controller.rules" => Key(name);
        RuleRelation "controller.rules" => Relation(relation);
    }
    for standing_rules.families: Key as (family) {
        Family "standing_rules.families" => Key(family);
    }
    for standing_rules.coordinates: Coordinate as (Coordinate { family, name, lower, upper }) {
        CoordinateFamily "standing_rules.coordinates" => Key(family);
        CoordinateName "standing_rules.coordinates" => Key(name);
        Lower "standing_rules.coordinates.lower" => Value(lower);
        Upper "standing_rules.coordinates.upper" => Value(upper);
    }
    for standing_rules.weights: Named as (Named { name, value }) {
        WeightName "standing_rules.weights" => Key(name);
        Weight "standing_rules.weights" => Value(value);
    }
    for standing_rules.masses: Mass as (Mass { family, domain, value }) {
        MassFamily "standing_rules.masses" => Key(family);
        MassDomain "standing_rules.masses" => Key(domain);
        MassValue "standing_rules.masses" => Value(value);
    }
    for standing_rules.parameters: Named as (Named { name, value }) {
        ParameterName "standing_rules.parameters" => Key(name);
        Parameter "standing_rules.parameters" => Value(value);
    }
    for standing_rules.depth_masses: Value as (mass) {
        DepthMass "standing_rules.depth_masses" => Value(mass);
    }
    for standing_rules.hop_shape: Value as (hop) {
        Hop "standing_rules.hop_shape" => Value(hop);
    }
    for standing_rules.rungs: Value as (rung) {
        Rung "standing_rules.rungs" => Value(rung);
    }
    for standing_rules.thresholds: Rule as (Rule { name, relation }) {
        ThresholdName "standing_rules.thresholds" => Key(name);
        ThresholdRelation "standing_rules.thresholds" => Relation(relation);
    }
    inside incidence, prior_incidence: Incidence as (Incidence { role, endpoint, position }) {
        LegRole "incidence.role" => Key(role);
        LegEndpoint "incidence.endpoint" => Key(endpoint);
        LegPosition "incidence.position" => u32(position);
    }
    inside mandatory, prior_mandatory: Named as (Named { name, value }) {
        MandatoryName "mandatory" => Key(name);
        MandatoryValue "mandatory" => Value(value);
    }
    inside contextual, prior_contextual: Named as (Named { name, value }) {
        ContextualName "contextual" => Key(name);
        ContextualValue "contextual" => Value(value);
    }
    inside act_references, prior_act_references: Key as (reference) {
        ActReference "act_references" => Key(reference);
    }
    inside profile_references, prior_profile_references: Key as (reference) {
        ProfileReference "profile_references" => Key(reference);
    }
}

/// The bytes of a leaf. A field without size has none, and its address may be that of a neighbour.
#[cfg(test)]
fn imported<T: super::account::Measure>(account: &mut Account, value: &T) -> Result<std::ops::Range<usize>, Fault> {
    account.import(value)?;
    let start = std::ptr::from_ref(value).addr();
    Ok(start..start + size_of::<T>())
}

#[cfg(test)]
pub(in crate::epoch) mod tests;
