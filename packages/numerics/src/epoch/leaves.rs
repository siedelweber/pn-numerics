//! One list of all leaves of Causes (´tab:pnfirst:exports´). After import, walk the
//! caller's causes or the record's copy of them, each in its supplied order.
//! What a leaf may hold is for each call to say, in one match over `Field` without a
//! catch-all. The call pays for the entries it keeps, as many as `count` says, and words
//! its refusals. `singles` lends every leaf outside the lists, and the function named for a
//! list lends a single row of it. Pass the pair of offset and row as the ordered index or an
//! enumeration gives it. Rules and thresholds share a type, and so do other lists, so the
//! compiler does not notice a wrong list.

use super::{
    account::Account,
    values::{
        Causes, Controller, Coordinate, Entering, Fault, Frame, Granularity, Key, Mass, Metric, Named, NextPolicy, Place,
        Present, PriceForm, Profile, Projection, Relation, Representation, Rule, Value,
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
    /// In the caller's causes.
    pub place: Place,
    /// The same field and row in the record's copy.
    pub copy: Place,
}

// The payload type travels with its name, so neither route needs a second
// match to recover it. The caller supplies its own expectations for each arm.
macro_rules! leaves {
    ($pattern:pat => { $($single:ident $path:literal => $kind:ident($part:ident);)+ }
     $(for $group:ident.$list:ident: $row:ident as ($pattern_row:pat) {
        $($name:ident $label:literal => $ty:ident($value:ident);)+
     })+) => {
        #[derive(Debug)]
        pub(super) enum Field<'a> {
            $($single(&'a $kind),)+
            $($($name(&'a $ty),)+)+
        }

        #[cfg(test)]
        impl Field<'_> {
            fn measure(&self, account: &mut Account) -> Result<std::ops::Range<usize>, Fault> {
                match self {
                    $(Self::$single(x) => imported(account, *x),)+
                    $($(Self::$name(x) => imported(account, *x),)+)+
                }
            }
        }

        // Reads only the lengths of the lists and pays one visit for each.
        pub(super) fn count(account: &mut Account, causes: &Causes) -> Result<usize, Fault> {
            let mut total = [$(stringify!($single)),+].len();
            $(
                account.visit()?;
                let width = [$(stringify!($name)),+].len();
                // Each leaf except the one granularity tag owns distinct bytes in live storage, so the count fits usize.
                total += causes.$group.$list.len() * width;
            )+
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
                Ok([$({
                    let input = place(Projection::Causes, $label);
                    let copy = place(Projection::Record, concat!("Record.causes.", $label));
                    Leaf {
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
                field: Field::$single($part),
                place: place(Projection::Causes, $path),
                copy: place(Projection::Record, concat!("Record.causes.", $path)),
            }),+])
        }

        pub(super) fn walk<'a>(
            account: &mut Account,
            causes: &'a Causes,
            mut visit: impl FnMut(&mut Account, Leaf<'a>) -> Result<(), Fault>,
        ) -> Result<(), Fault> {
            for leaf in singles(account, causes)? {
                visit(account, leaf)?;
            }
            $(
                for row in causes.$group.$list.iter().enumerate() {
                    for leaf in self::$list(account, row)? {
                        visit(account, leaf)?;
                    }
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
            math, form, current, successor, interpretation, unit, granularity,
        },
        present: Present {
            boundary, numeraire, wall, policy, capacity, price,
            representation: Representation {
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
        entering: Entering {},
    } => {
        Math "Frame.math" => Key(math);
        Form "Frame.form" => Key(form);
        Current "Frame.current" => Key(current);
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
}

/// The bytes of a leaf. A field without size has none, and its address may be that of a neighbour.
#[cfg(test)]
fn imported<T: super::account::Measure>(account: &mut Account, value: &T) -> Result<std::ops::Range<usize>, Fault> {
    account.import(value)?;
    let start = std::ptr::from_ref(value).addr();
    Ok(start..start + size_of::<T>())
}

#[cfg(test)]
mod tests;
