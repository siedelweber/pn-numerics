// SPDX-License-Identifier: AGPL-3.0-only
//! Private checked parameter causes from the selected epoch constructor.
//! Source 69badaa8881ecde17785311f64be5332af2611aa, packages/epoch/src/lib.rs, blob a982f5add4e184f07875aa7bbf48c82771cab789, lines 33–241.
//! (´def:pnepoch:checked-inputs´) (´tab:pnepoch:functions´)

use crate::{
    evidence::{floor::Floor, legacy_input::LiteralDefinition, preparation_procedure::DeclarationId},
    exact::value::units::Numeraire,
    legacy::bound,
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FamilyProfile {
    pub(crate) family: String,
    pub(crate) name: String,
    pub(crate) edition: DeclarationId,
    pub(crate) weights: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ParameterInput {
    pub(crate) boundary: u64,
    pub(crate) edition: DeclarationId,
    pub(crate) numeraire: Numeraire,
    pub(crate) profiles: Vec<FamilyProfile>,
    pub(crate) domain_weights: BTreeMap<String, String>,
    pub(crate) hop_limit: String,
    pub(crate) self_base: String,
    pub(crate) depth_mass: Vec<String>,
}

/// The selected numerical fields of a resolved edition, retaining literal order.
/// Literal values are canonical exact strings from the resolved records, never display text.
/// Consumer edition validation makes names unique; symbolic definitions cannot satisfy source `constant` lookup and are omitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedEdition {
    pub(crate) id: DeclarationId,
    pub(crate) floor: Floor,
    pub(crate) numeraire: Numeraire,
    pub(crate) domain_profiles: Vec<String>,
    pub(crate) constants: Vec<LiteralDefinition>,
}

/// Original causes after consumer history selection, including absent family domains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ParameterCauses {
    pub(crate) input: ParameterInput,
    pub(crate) edition: ResolvedEdition,
    pub(crate) profile_domains: BTreeMap<String, Vec<String>>,
}

/// Only `bind` constructs this numerically checked private value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CheckedParameters {
    input: ParameterInput,
    edition: ResolvedEdition,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum InputError {
    #[error("exact arithmetic: {0}")]
    Arithmetic(#[from] nrz_cas::Fault),
    #[error("input edition differs from the effective edition")]
    Edition,
    #[error("profile mixes constants editions")]
    MixedEdition,
    #[error("unit or numeraire differs from the effective edition")]
    Units,
    #[error("missing or unsupported literal constant")]
    Constant,
    #[error("family profile missing")]
    MissingProfile,
    #[error("duplicate or unknown family or undeclared profile")]
    ProfileIdentity,
    #[error("negative profile weight")]
    NegativeProfile,
    #[error("profile does not sum to one")]
    ProfileSum,
    #[error("profile supported outside the family's projection domains")]
    ProfileSupport,
    #[error("published domain weight missing")]
    MissingDomainWeight,
    #[error("negative published domain weight")]
    NegativeDomainWeight,
    #[error("unknown published domain")]
    UnknownDomain,
    #[error("hop limit must be a positive integer")]
    HopLimit,
    #[error("self retention must be positive")]
    SelfBase,
    #[error("depth mass must be nonempty, nonnegative and sum to one")]
    DepthMass,
}

fn constant(edition: &ResolvedEdition, name: &str, budget: &mut Budget) -> Result<Rational, InputError> {
    bound::constant(&edition.constants, name, budget).map_err(|error| match error {
        bound::InputError::Arithmetic(fault) => InputError::Arithmetic(fault),
        bound::InputError::Constant => InputError::Constant,
    })
}

/// Validate the resolved numeric edition and original parameter interpretation in source order.
/// The consumer checks a nonzero boundary and resolves the edition before this call.
/// (´def:pnepoch:checked-inputs´)
/// # Errors
/// Returns the first structural or arithmetic refusal; never a partial checked value.
// Justified: This private constructor awaits the facade, which calls it before the preparation; remove when that caller arrives.
#[allow(dead_code)]
pub(crate) fn bind(causes: ParameterCauses, limits: Limits) -> Result<CheckedParameters, InputError> {
    let ParameterCauses {
        input,
        edition,
        profile_domains,
    } = causes;
    if input.edition != edition.id {
        return Err(InputError::Edition);
    }
    if input.numeraire != edition.numeraire {
        return Err(InputError::Units);
    }
    let mut budget = Budget::new(limits)?;
    let domains = ["Identity", "Economic", "Tribal", "Epistemic", "Relational", "Minimal"];
    for (domain, name) in &input.domain_weights {
        if !domains.contains(&domain.as_str()) {
            return Err(InputError::UnknownDomain);
        }
        if constant(&edition, name, &mut budget)?.is_negative() {
            return Err(InputError::NegativeDomainWeight);
        }
    }
    if domains.iter().any(|domain| !input.domain_weights.contains_key(*domain)) {
        return Err(InputError::MissingDomainWeight);
    }
    let hops = constant(&edition, &input.hop_limit, &mut budget)?;
    if hops.is_negative() || hops.is_zero() || !hops.is_integer() {
        return Err(InputError::HopLimit);
    }
    let length = Rational::parse(&input.depth_mass.len().to_string(), &mut budget)?;
    if length.compare(&hops, &mut budget)? == std::cmp::Ordering::Greater {
        return Err(InputError::DepthMass);
    }
    let mut families = BTreeSet::new();
    for profile in &input.profiles {
        if profile.edition != input.edition {
            return Err(InputError::MixedEdition);
        }
        let allowed = profile_domains.get(&profile.family).ok_or(InputError::ProfileIdentity)?;
        if !families.insert(profile.family.as_str()) || !edition.domain_profiles.contains(&profile.name) {
            return Err(InputError::ProfileIdentity);
        }
        let mut sum = Rational::parse("0", &mut budget)?;
        for (domain, spelling) in &profile.weights {
            let weight = constant(&edition, spelling, &mut budget)?;
            if weight.is_negative() {
                return Err(InputError::NegativeProfile);
            }
            if !weight.is_zero() && !allowed.contains(domain) {
                return Err(InputError::ProfileSupport);
            }
            sum = sum.add(&weight, &mut budget)?;
        }
        if sum.exact_string(&mut budget)? != "1" {
            return Err(InputError::ProfileSum);
        }
    }
    if families.len() != 19 {
        return Err(InputError::MissingProfile);
    }
    let base = constant(&edition, &input.self_base, &mut budget)?;
    if base.is_negative() || base.is_zero() {
        return Err(InputError::SelfBase);
    }
    let mut sum = Rational::parse("0", &mut budget)?;
    for spelling in &input.depth_mass {
        let mass = constant(&edition, spelling, &mut budget)?;
        if mass.is_negative() {
            return Err(InputError::DepthMass);
        }
        sum = sum.add(&mass, &mut budget)?;
    }
    if sum.exact_string(&mut budget)? != "1" {
        return Err(InputError::DepthMass);
    }
    Ok(CheckedParameters { input, edition })
}

impl CheckedParameters {
    // Justified: This private reader awaits D2's ledger; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn input(&self) -> &ParameterInput {
        &self.input
    }
    // Justified: This private reader awaits D2's ledger, which reads the floor of each price; remove when that caller arrives.
    #[allow(dead_code)]
    pub(crate) fn edition(&self) -> &ResolvedEdition {
        &self.edition
    }
}
