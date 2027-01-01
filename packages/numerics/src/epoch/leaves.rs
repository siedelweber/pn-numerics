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
        Act, Anchor, Causes, Completed, Completion, Controller, Coordinate, Delivery, Entering, Fault, Frame, Granularity, Grid,
        Incidence, Key, Mass, Metric, Named, NextPolicy, Place, Present, PriceForm, PriorAmounts, Profile, Projection, Relation,
        Representation, Rule, Settlement, Value,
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
        self.inner.is_some() && self.place.field.starts_with("Entering.prior.")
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
                    let copy = place(Projection::Record, concat!("Record.causes.", $label));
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
                copy: place(Projection::Record, concat!("Record.causes.", $path)),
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
                    copy: place(Projection::Record, concat!("Record.causes.", $spot)),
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
                    let input = concat!("Entering.current.", $suffix);
                    let copy = concat!("Record.causes.Entering.current.", $suffix);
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
                    (concat!("Entering.prior.", $suffix), concat!("Record.causes.Entering.prior.", $suffix)),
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
                endpoint: representation_endpoint,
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
                endpoint: next_representation_endpoint,
            },
        },
        standing: Profile {
            identity, self_base, activation, gain, cap_lemma, depth, margin, families, coordinates, weights, masses, parameters,
            depth_masses, hop_shape, rungs, thresholds,
        },
        entering: Entering { prior, current, prior_amounts, completed, persistent_settlements, new_settlements },
    } => {
        Math "Frame.math" => Key(math);
        Form "Frame.form" => Key(form);
        Current "Frame.current" => Key(current_boundary);
        Successor "Frame.successor" => Key(successor);
        Interpretation "Frame.interpretation" => Key(interpretation);
        Unit "Frame.unit" => Key(unit);
        Granularity "Frame.granularity" => Granularity(granularity);
        Boundary "Present.boundary" => Key(boundary);
        Numeraire "Present.u" => Value(numeraire);
        Wall "Present.w" => Value(wall);
        Policy "Present.d" => Value(policy);
        Capacity "Present.K" => Value(capacity);
        Price "Present.price" => PriceForm(price);
        RepresentationDelivery "Present.representation" => Delivery(representation_delivery);
        RepresentationBoundary "Present.representation.boundary" => Key(representation_boundary);
        RepresentationUnit "Present.representation.unit" => Key(representation_unit);
        RepresentationMetric "Present.representation" => Metric(representation_metric);
        RepresentationLimit "Present.representation.limit" => Value(representation_limit);
        RepresentationEndpoint "Present.representation" => Relation(representation_endpoint);
        Law "Controller.law" => Key(law);
        Floor "Controller.floor" => Value(floor);
        Full "Controller.full" => Value(full_strength);
        Deadband "Controller.deadband" => Value(deadband);
        AbsoluteCap "Controller.absolute-cap" => Value(absolute_cap);
        RelativeCap "Controller.relative-cap" => Value(relative_cap);
        NextBoundary "Controller.next-boundary" => Key(next_boundary);
        NextNumeraire "Controller.next-u" => Value(next_numeraire);
        NextPolicy "Controller.policy" => NextPolicy(next_policy);
        NextDelivery "Controller.next-representation" => Delivery(next_representation_delivery);
        NextRepresentationBoundary "Controller.next-representation.boundary" => Key(next_representation_boundary);
        NextRepresentationUnit "Controller.next-representation.unit" => Key(next_representation_unit);
        NextMetric "Controller.next-representation" => Metric(next_representation_metric);
        NextLimit "Controller.next-representation.limit" => Value(next_representation_limit);
        NextEndpoint "Controller.next-representation" => Relation(next_representation_endpoint);
        Identity "Profile.name" => Key(identity);
        SelfBase "Profile.self-base" => Value(self_base);
        Activation "Profile.activation" => Key(activation);
        Gain "Profile.gain" => Key(gain);
        Lemma "Profile.lemma" => Key(cap_lemma);
        Depth "Profile.depth" => Value(depth);
        Margin "Profile.margin" => Value(margin);
    }
    if present.representation: Grid as (Grid { origin, quantum, selection, tie }) {
        RepresentationOrigin "Present.representation.origin" => Value(origin);
        RepresentationQuantum "Present.representation.quantum" => Value(quantum);
        RepresentationSelection "Present.representation.selection" => Key(selection);
        RepresentationTie "Present.representation.tie" => Key(tie);
    }
    if controller.next_representation: Grid as (Grid { origin, quantum, selection, tie }) {
        NextOrigin "Controller.next-representation.origin" => Value(origin);
        NextQuantum "Controller.next-representation.quantum" => Value(quantum);
        NextSelection "Controller.next-representation.selection" => Key(selection);
        NextTie "Controller.next-representation.tie" => Key(tie);
    }
    for frame.overrides: Named as (row) {
        Override "Frame.overrides" => Named(row);
    }
    for frame.anchors: Anchor as (Anchor { actor, profile, registration }) {
        AnchorActor "Frame.anchors" => Key(actor);
        AnchorProfile "Frame.anchors" => Key(profile);
        AnchorRegistration "Frame.anchors" => Key(registration);
    }
    for entering.prior_amounts: PriorAmounts as (PriorAmounts { actor, gross, debit }) {
        PriorActor "Entering.prior-amounts.actor" => Key(actor);
        PriorGross "Entering.prior-amounts.gross" => Value(gross);
        PriorDebit "Entering.prior-amounts.debit" => Value(debit);
    }
    for entering.completed: Completed as (Completed { actor, amount }) {
        CompletedActor "Entering.F" => Key(actor);
        CompletedAmount "Entering.F" => Value(amount);
    }
    for entering.prior: Act as (Act { identity, author, family, source, target, completion, incidence, mandatory, contextual, act_references, profile_references }) {
        PriorIdentity "Entering.prior.identity" => Key(identity);
        PriorAuthor "Entering.prior.author" => Key(author);
        PriorFamily "Entering.prior.family" => Key(family);
        PriorSource "Entering.prior.source" => Key(source);
        PriorTarget "Entering.prior.target" => Key(target);
        PriorCompletion "Entering.prior.completion" => Completion(completion);
    } with (incidence => prior_incidence, mandatory => prior_mandatory, contextual => prior_contextual,
        act_references => prior_act_references, profile_references => prior_profile_references)
    for entering.current: Act as (Act { identity, author, family, source, target, completion, incidence, mandatory, contextual, act_references, profile_references }) {
        ActIdentity "Entering.current.identity" => Key(identity);
        ActAuthor "Entering.current.author" => Key(author);
        ActFamily "Entering.current.family" => Key(family);
        ActSource "Entering.current.source" => Key(source);
        ActTarget "Entering.current.target" => Key(target);
        ActCompletion "Entering.current.completion" => Completion(completion);
    } with (incidence => incidence, mandatory => mandatory, contextual => contextual,
        act_references => act_references, profile_references => profile_references)
    // The kinds of an event are tested after those of both act lists (´tab:pntrade:tests´).
    for entering.persistent_settlements: Settlement as (Settlement { accept, ratify, item, seller, buyer, boundary }) {
        PersistentAccept "Entering.persistent-settlements.accept" => Key(accept);
        PersistentRatify "Entering.persistent-settlements.ratify" => Key(ratify);
        PersistentItem "Entering.persistent-settlements.item" => Key(item);
        PersistentSeller "Entering.persistent-settlements.seller" => Key(seller);
        PersistentBuyer "Entering.persistent-settlements.buyer" => Key(buyer);
        PersistentBoundary "Entering.persistent-settlements.boundary" => Key(boundary);
    }
    for entering.new_settlements: Settlement as (Settlement { accept, ratify, item, seller, buyer, boundary }) {
        NewAccept "Entering.new-settlements.accept" => Key(accept);
        NewRatify "Entering.new-settlements.ratify" => Key(ratify);
        NewItem "Entering.new-settlements.item" => Key(item);
        NewSeller "Entering.new-settlements.seller" => Key(seller);
        NewBuyer "Entering.new-settlements.buyer" => Key(buyer);
        NewBoundary "Entering.new-settlements.boundary" => Key(boundary);
    }
    for controller.rules: Rule as (Rule { name, relation }) {
        RuleName "Controller.rules" => Key(name);
        RuleRelation "Controller.rules" => Relation(relation);
    }
    for standing.families: Key as (family) {
        Family "Profile.clips" => Key(family);
    }
    for standing.coordinates: Coordinate as (Coordinate { family, name, lower, upper }) {
        CoordinateFamily "Profile.clips.coordinates" => Key(family);
        CoordinateName "Profile.clips.coordinates" => Key(name);
        Lower "Profile.clips.coordinates.low" => Value(lower);
        Upper "Profile.clips.coordinates.high" => Value(upper);
    }
    for standing.weights: Named as (Named { name, value }) {
        WeightName "Profile.weights" => Key(name);
        Weight "Profile.weights" => Value(value);
    }
    for standing.masses: Mass as (Mass { family, domain, value }) {
        MassFamily "Profile.masses" => Key(family);
        MassDomain "Profile.masses" => Key(domain);
        MassValue "Profile.masses" => Value(value);
    }
    for standing.parameters: Named as (Named { name, value }) {
        ParameterName "Profile.parameters" => Key(name);
        Parameter "Profile.parameters" => Value(value);
    }
    for standing.depth_masses: Value as (mass) {
        DepthMass "Profile.depth-masses" => Value(mass);
    }
    for standing.hop_shape: Value as (hop) {
        Hop "Profile.shape" => Value(hop);
    }
    for standing.rungs: Value as (rung) {
        Rung "Profile.rungs" => Value(rung);
    }
    for standing.thresholds: Rule as (Rule { name, relation }) {
        ThresholdName "Profile.thresholds" => Key(name);
        ThresholdRelation "Profile.thresholds" => Relation(relation);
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
        ActReference "act-references" => Key(reference);
    }
    inside profile_references, prior_profile_references: Key as (reference) {
        ProfileReference "profile-references" => Key(reference);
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
