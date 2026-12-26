//! Selected from packages/records/src/numerics/comparison.rs at 69badaa8 (blob 641481bae6a76db0e9e4e37d05a94950df0e1d8a).
//! Source licence: AGPL-3.0-only. (´dec:pnmap:validation´)
//! Explicit comparison editions; endpoint consistency is not soundness.
//! (´[PEERNETWORK-dec:design:comparison-verdict-record]´)

use crate::evidence::{
    binary64::Fraction,
    primitive::PrimitiveRecord,
    ridge::{ChargeEvidence, ChargeVerifier, Definition, Wall},
};
use crate::exact::value::comparison::with_numeric;
use crate::exact::value::{Floor, NumericError};
use std::cmp::Ordering;

/// Structural refusals, separate from carried operational outcomes.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The retained left operand differs from the independent question.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    QuestionLeft,
    /// The retained right operand or its defining identity differs.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    QuestionRight,
    /// The reduction code is outside the closed list.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Reduction,
    /// The predicate code is outside the five comparisons.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Predicate,
    /// The declared reduction differs from the expected quantity.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExpectedReduction,
    /// The declared predicate differs from the expected predicate.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExpectedPredicate,
    /// The derivative reduction needs a rational left operand.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    DerivativeLeft,
    /// The derivative reduction needs a defining-ridge right operand.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    DerivativeRight,
    /// The derivative wall is not strictly above zero.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    WallLower,
    /// The derivative wall is not strictly below one.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    WallUpper,
    /// The defining object is not the admitted clean ridge.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Definition,
    /// No defining proof is supplied.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    MissingProof,
    /// The defining proof belongs to a different defining object.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ProofIdentity,
    /// The defining proof is invalid or incomplete.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Proof,
    /// An evaluated result has two exact rational contextual operands.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactEvaluated,
    /// An exact result has a symbolic contextual operand.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactContext,
    /// The exact left operand differs from its original contextual value.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactLeft,
    /// The exact right operand differs from its original contextual value.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactRight,
    /// The enclosure endpoints are reversed.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    EnclosureOrder,
    /// An equal-endpoint enclosure excludes its lower endpoint.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    LowerInclusion,
    /// An equal-endpoint enclosure excludes its upper endpoint.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    UpperInclusion,
    /// The reduction threshold is not exact zero.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Threshold,
    /// The threshold differs from the independently expected threshold.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExpectedThreshold,
    /// The relation code is unknown.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Relation,
    /// An exact comparison carries an unresolved relation.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactUnresolved,
    /// The retained relation differs from the endpoint relation.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    RelationAgreement,
    /// The verdict code is unknown.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Verdict,
    /// An exact comparison carries INDECISIVE.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    ExactIndecisive,
    /// The retained verdict differs from the endpoint implication.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    VerdictAgreement,
    /// The operational cause is outside the closed seven.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Cause,
    /// The retained ridge wall differs from the independent wall.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    WallBinding,
    /// The retained ridge floor differs from the independent floor.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    FloorBinding,
    /// The supplied cumulative arithmetic ceiling is exhausted.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Resource,
    /// An original operand is not an exact rational.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Number,
}

/// The original operands supplied by the containing question, never by an interval.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub left: Wall,
    pub right: Wall,
}

/// Independently supplied binding; its interval is deliberately not a member.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    pub question: Question,
    pub reduction: u64,
    pub predicate: u64,
    pub threshold: Fraction,
}

/// Exact rational enclosure with explicit endpoint inclusion.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    pub lower: Fraction,
    pub lower_included: bool,
    pub upper: Fraction,
    pub upper_included: bool,
}

/// Disjoint evaluated, exact and operational constructors of the second edition.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
// Justified: The A2 comparison carrier receives these variants from the held consumer codec; remove when a production constructor arrives.
#[allow(dead_code)]
pub enum ResultKind {
    /// A claim about the reduction's quantity, with its endpoint-derived verdict.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Evaluated {
        reduction: u64,
        predicate: u64,
        enclosure: Enclosure,
        threshold: Fraction,
        relation: u64,
        verdict: u64,
    },
    /// Original exact operands; no enclosure or mathematical indecision is invented.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Exact {
        left: Fraction,
        predicate: u64,
        right: Fraction,
        relation: u64,
        verdict: u64,
    },
    /// An operational outcome has a cause and has no verdict.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    Operational { cause: u64 },
}

/// Explicitly selected `FloorComparison` edition two, not an admission carrier.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloorComparisonV2 {
    pub result: ResultKind,
}

/// Explicitly selected ridge comparison edition two with unchanged context projections.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonRecordV2 {
    pub wall: Wall,
    pub floor: Floor,
    pub queries: Vec<PrimitiveRecord>,
    pub comparison: FloorComparisonV2,
    pub work: u64,
}

/// External defining evidence and the existing admitted replay boundary.
/// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
#[derive(Debug)]
pub struct DefiningProof<'a> {
    pub evidence: &'a ChargeEvidence,
    pub verifier: &'a dyn ChargeVerifier,
}

pub(crate) fn predicate(code: u64) -> Result<(), Error> {
    if (1..=5).contains(&code) {
        Ok(())
    } else {
        Err(Error::Predicate)
    }
}

pub(crate) fn clean(definition: &Definition) -> bool {
    definition.schema == "clean-elasticity-ridge-v1"
        && definition.inverse_temperature == "2*ln(2)"
        && definition.bleed_squared == "0"
        && definition.core_power == "1"
}

pub(crate) fn proof_error(error: NumericError) -> Error {
    use crate::backend::{FaultClass, fault_class};
    use nrz_scalar::ArithmeticFailure as Scalar;
    match error {
        NumericError::Backend(fault) => match fault_class(fault.kind) {
            FaultClass::Exhausted => Error::Resource,
            FaultClass::InvalidPair | FaultClass::Invalid => Error::Proof,
        },
        NumericError::RetainedFault(fault) => match fault_class(fault.kind) {
            FaultClass::Exhausted => Error::Resource,
            FaultClass::InvalidPair | FaultClass::Invalid => Error::Proof,
        },
        NumericError::Scalar(
            Scalar::NonFinite
            | Scalar::InvertedEndpoints
            | Scalar::ZeroInDivisor
            | Scalar::NegativeRoot
            | Scalar::Overflow
            | Scalar::InvalidLiteral
            | Scalar::LiteralRange
            | Scalar::ResourceLimit
            | Scalar::LengthMismatch
            | Scalar::UnsupportedEnvironment,
        )
        | NumericError::RidgeDefinition
        | NumericError::RidgeEvidence
        | NumericError::Sign
        | NumericError::Empty
        | NumericError::Units
        | NumericError::BelowFloor
        | NumericError::Indecisive
        | NumericError::DisplayBound => Error::Proof,
    }
}

pub(crate) fn endpoint_verdict(
    code: u64,
    enclosure: &Enclosure,
    lower: Ordering,
    upper: Ordering,
    relation: u64,
    verdict: u64,
) -> Result<(), Error> {
    let below = upper.is_lt() || (upper.is_eq() && !enclosure.upper_included);
    let above = lower.is_gt() || (lower.is_eq() && !enclosure.lower_included);
    let equal = lower.is_eq() && upper.is_eq();
    let actual_relation = if below {
        0
    } else if equal {
        1
    } else if above {
        2
    } else {
        3
    };
    if relation > 3 {
        return Err(Error::Relation);
    }
    if relation != actual_relation {
        return Err(Error::RelationAgreement);
    }
    if verdict > 2 {
        return Err(Error::Verdict);
    }
    let (pass, fail) = match code {
        1 => (!upper.is_gt(), above),
        2 => (below, !lower.is_lt()),
        3 => (equal, below || above),
        4 => (!lower.is_lt(), below),
        5 => (above, !upper.is_gt()),
        _ => return Err(Error::Predicate),
    };
    let actual_verdict = if pass {
        0
    } else if fail {
        1
    } else {
        2
    };
    if verdict != actual_verdict {
        return Err(Error::VerdictAgreement);
    }
    Ok(())
}

pub(crate) fn comparison_codes(reduction: u64, code: u64, expected_reduction: u64, expected_predicate: u64) -> Result<(), Error> {
    if reduction > 1 {
        return Err(Error::Reduction);
    }
    predicate(code)?;
    if reduction != expected_reduction {
        return Err(Error::ExpectedReduction);
    }
    if code != expected_predicate {
        return Err(Error::ExpectedPredicate);
    }
    Ok(())
}

impl FloorComparisonV2 {
    pub(crate) fn validate_controller(
        &self,
        exact: Option<(&str, &str)>,
        expected_predicate: u64,
        ridge: Option<(&Definition, Option<&DefiningProof<'_>>)>,
        budget: &mut nrz_cas::limits::Budget,
    ) -> Result<(), Error> {
        with_numeric(budget, |numeric| {
            if let Some((left, right)) = exact {
                let question = Question {
                    left: Wall::Rational(left.to_owned()),
                    right: Wall::Rational(right.to_owned()),
                };
                let expected = Expected {
                    question: question.clone(),
                    reduction: 0,
                    predicate: expected_predicate,
                    // 0/1 is canonical; only the limits can refuse it.
                    threshold: Fraction::new("0".into(), "1".into(), numeric.budget.limits().clone())
                        .map_err(|_| Error::Resource)?,
                };
                return numeric.comparison_inner(self, &question, &expected, None);
            }
            match &self.result {
                ResultKind::Operational { cause } => {
                    if !(1..=7).contains(cause) {
                        return Err(Error::Cause);
                    }
                }
                ResultKind::Exact { .. } => return Err(Error::ExactContext),
                ResultKind::Evaluated {
                    reduction,
                    predicate: code,
                    enclosure,
                    threshold,
                    relation,
                    verdict,
                } => {
                    comparison_codes(*reduction, *code, 0, expected_predicate)?;
                    if let Some((definition, proof)) = ridge {
                        numeric.comparison_proof(definition, proof)?;
                    }
                    // 0/1 is canonical; only the limits can refuse it.
                    let zero =
                        Fraction::new("0".into(), "1".into(), numeric.budget.limits().clone()).map_err(|_| Error::Resource)?;
                    let (lower, upper) = numeric.comparison_evaluated(enclosure, threshold, &zero)?;
                    endpoint_verdict(*code, enclosure, lower, upper, *relation, *verdict)?;
                }
            }
            Ok(())
        })
    }

    /// Check the explicit second edition against an independent original question.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    /// # Errors
    /// Returns the first structural refusal in the recorded order, never a verdict.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "comparison-floor-validate",
            source_item = "evidence::comparison::FloorComparisonV2::validate"
        ),
        ret
    )]
    // Justified: The A2 floor comparison receiver awaits its facade caller; remove when production calls it directly.
    #[allow(dead_code)]
    pub fn validate(
        &self,
        question: &Question,
        expected: &Expected,
        proof: Option<&DefiningProof<'_>>,
        budget: &mut nrz_cas::limits::Budget,
    ) -> Result<(), Error> {
        with_numeric(budget, |numeric| numeric.comparison_inner(self, question, expected, proof))
    }
}

impl ComparisonRecordV2 {
    /// Check retained ridge projections before the nested explicit comparison.
    /// (´[PEERNETWORK-dec:design:comparison-verdict-record]´)
    /// # Errors
    /// Refuses outer binding or the first nested structural violation.
    #[tracing::instrument(
        name = "sig:design:records",
        fields(
            execution_owner = "PNNUMERICS",
            claim_owner = "PEERNETWORK",
            claim_label = "sig:design:records",
            operation = "comparison-ridge-validate",
            source_item = "evidence::comparison::ComparisonRecordV2::validate"
        ),
        ret
    )]
    pub fn validate(
        &self,
        expected_wall: &Wall,
        expected_floor: Floor,
        expected: &Expected,
        proof: Option<&DefiningProof<'_>>,
        budget: &mut nrz_cas::limits::Budget,
    ) -> Result<(), Error> {
        if self.wall != *expected_wall {
            return Err(Error::WallBinding);
        }
        if self.floor != expected_floor {
            return Err(Error::FloorBinding);
        }
        let right = match self.floor {
            Floor::RationalThreeThirtySevenths => Wall::Rational("3/37".into()),
            Floor::RidgeImage => Wall::DefiningRidge(Definition {
                schema: "clean-elasticity-ridge-v1".into(),
                inverse_temperature: "2*ln(2)".into(),
                bleed_squared: "0".into(),
                core_power: "1".into(),
            }),
        };
        let question = Question {
            left: self.wall.clone(),
            right,
        };
        with_numeric(budget, |numeric| {
            numeric.comparison_inner(&self.comparison, &question, expected, proof)
        })
    }
}
