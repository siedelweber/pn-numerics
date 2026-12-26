//! Selected from packages/records/src/numerics/comparison.rs at 69badaa8 (blob 641481bae6a76db0e9e4e37d05a94950df0e1d8a).
//! Source licence: AGPL-3.0-only. (´dec:pnmap:validation´)
use super::NumericContext;
use crate::evidence::binary64::Fraction;
use crate::evidence::comparison::{
    DefiningProof, Enclosure, Error, Expected, FloorComparisonV2, Question, ResultKind, clean, comparison_codes,
    endpoint_verdict, predicate, proof_error,
};
use crate::evidence::ridge::{Definition, Wall};
use nrz_cas::Rational;
use std::cmp::Ordering;

impl NumericContext {
    fn comparison_q(&mut self, fraction: &Fraction) -> Result<Rational, Error> {
        let (numerator, denominator) = fraction.parts();
        let text = if denominator == "1" {
            numerator.to_owned()
        } else {
            format!("{numerator}/{denominator}")
        };
        Rational::parse(&text, &mut self.budget).map_err(arithmetic_fault)
    }

    fn comparison_rational(&mut self, operand: &Wall) -> Result<Rational, Error> {
        let Wall::Rational(text) = operand else {
            return Err(Error::ExactContext);
        };
        Rational::parse(text, &mut self.budget).map_err(number_fault)
    }

    pub(crate) fn comparison_proof(&mut self, definition: &Definition, proof: Option<&DefiningProof<'_>>) -> Result<(), Error> {
        if !clean(definition) {
            return Err(Error::Definition);
        }
        let proof = proof.ok_or(Error::MissingProof)?;
        if proof.evidence.input.definition != *definition {
            return Err(Error::ProofIdentity);
        }
        if self.ridge_envelope(proof.evidence).map_err(proof_error)?.is_none() {
            return Err(Error::Proof);
        }
        proof.verifier.replay(proof.evidence).map_err(proof_error)
    }

    fn comparison_domain(&mut self, reduction: u64, question: &Question, proof: Option<&DefiningProof<'_>>) -> Result<(), Error> {
        if reduction == 0 {
            for operand in [&question.left, &question.right] {
                match operand {
                    Wall::Rational(_) => {
                        self.comparison_rational(operand)?;
                    }
                    Wall::DefiningRidge(definition) => self.comparison_proof(definition, proof)?,
                }
            }
        } else {
            if !matches!(question.left, Wall::Rational(_)) {
                return Err(Error::DerivativeLeft);
            }
            let Wall::DefiningRidge(definition) = &question.right else {
                return Err(Error::DerivativeRight);
            };
            let wall = self.comparison_rational(&question.left)?;
            if wall.is_negative() || wall.is_zero() {
                return Err(Error::WallLower);
            }
            let one = Rational::parse("1", &mut self.budget).map_err(arithmetic_fault)?;
            if !wall.compare(&one, &mut self.budget).map_err(arithmetic_fault)?.is_lt() {
                return Err(Error::WallUpper);
            }
            self.comparison_proof(definition, proof)?;
        }
        Ok(())
    }

    pub(crate) fn comparison_evaluated(
        &mut self,
        enclosure: &Enclosure,
        threshold: &Fraction,
        expected: &Fraction,
    ) -> Result<(Ordering, Ordering), Error> {
        let lower = self.comparison_q(&enclosure.lower)?;
        let upper = self.comparison_q(&enclosure.upper)?;
        let order = lower.compare(&upper, &mut self.budget).map_err(arithmetic_fault)?;
        if order.is_gt() {
            return Err(Error::EnclosureOrder);
        }
        if order.is_eq() && !enclosure.lower_included {
            return Err(Error::LowerInclusion);
        }
        if order.is_eq() && !enclosure.upper_included {
            return Err(Error::UpperInclusion);
        }
        let threshold_value = self.comparison_q(threshold)?;
        if !threshold_value.is_zero() {
            return Err(Error::Threshold);
        }
        if threshold != expected {
            return Err(Error::ExpectedThreshold);
        }
        Ok((
            lower.compare(&threshold_value, &mut self.budget).map_err(arithmetic_fault)?,
            upper.compare(&threshold_value, &mut self.budget).map_err(arithmetic_fault)?,
        ))
    }

    pub(crate) fn comparison_inner(
        &mut self,
        comparison: &FloorComparisonV2,
        question: &Question,
        expected: &Expected,
        proof: Option<&DefiningProof<'_>>,
    ) -> Result<(), Error> {
        if question.left != expected.question.left {
            return Err(Error::QuestionLeft);
        }
        if question.right != expected.question.right {
            return Err(Error::QuestionRight);
        }
        match &comparison.result {
            ResultKind::Operational { cause } => {
                if !(1..=7).contains(cause) {
                    return Err(Error::Cause);
                }
            }
            ResultKind::Evaluated {
                reduction,
                predicate: code,
                enclosure,
                threshold,
                relation,
                verdict,
            } => {
                comparison_codes(*reduction, *code, expected.reduction, expected.predicate)?;
                self.comparison_domain(*reduction, question, proof)?;
                if matches!((&question.left, &question.right), (Wall::Rational(_), Wall::Rational(_))) {
                    return Err(Error::ExactEvaluated);
                }
                let (lower, upper) = self.comparison_evaluated(enclosure, threshold, &expected.threshold)?;
                endpoint_verdict(*code, enclosure, lower, upper, *relation, *verdict)?;
            }
            ResultKind::Exact {
                left,
                predicate: code,
                right,
                relation,
                verdict,
            } => {
                if !matches!((&question.left, &question.right), (Wall::Rational(_), Wall::Rational(_))) {
                    return Err(Error::ExactContext);
                }
                let original_left = self.comparison_rational(&question.left)?;
                let original_right = self.comparison_rational(&question.right)?;
                let left = self.comparison_q(left)?;
                if left != original_left {
                    return Err(Error::ExactLeft);
                }
                let right = self.comparison_q(right)?;
                if right != original_right {
                    return Err(Error::ExactRight);
                }
                predicate(*code)?;
                if *code != expected.predicate {
                    return Err(Error::ExpectedPredicate);
                }
                if *relation > 3 {
                    return Err(Error::Relation);
                }
                if *relation == 3 {
                    return Err(Error::ExactUnresolved);
                }
                let order = left.compare(&right, &mut self.budget).map_err(arithmetic_fault)?;
                let actual_relation = match order {
                    Ordering::Less => 0,
                    Ordering::Equal => 1,
                    Ordering::Greater => 2,
                };
                if *relation != actual_relation {
                    return Err(Error::RelationAgreement);
                }
                if *verdict > 2 {
                    return Err(Error::Verdict);
                }
                if *verdict == 2 {
                    return Err(Error::ExactIndecisive);
                }
                let pass = match code {
                    1 => !order.is_gt(),
                    2 => order.is_lt(),
                    3 => order.is_eq(),
                    4 => !order.is_lt(),
                    5 => order.is_gt(),
                    _ => return Err(Error::Predicate),
                };
                if *verdict != u64::from(!pass) {
                    return Err(Error::VerdictAgreement);
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn with_numeric<T>(
    budget: &mut nrz_cas::limits::Budget,
    check: impl FnOnce(&mut NumericContext) -> Result<T, Error>,
) -> Result<T, Error> {
    let placeholder = nrz_cas::limits::Budget::new(budget.limits().clone()).map_err(arithmetic_fault)?;
    let mut numeric = NumericContext {
        budget: std::mem::replace(budget, placeholder),
        comparisons: nrz_accuracy::Limits::new(1, 1).start(),
    };
    let result = check(&mut numeric);
    *budget = numeric.budget;
    result
}

/// Retain the distinction between an invalid operand and exhausted arithmetic.
/// (´tab:pnextract:lost-causes´)
pub(crate) fn number_fault(fault: nrz_cas::Fault) -> Error {
    use crate::backend::FaultClass::{Exhausted, Invalid, InvalidPair};
    match crate::backend::fault_class(fault.kind) {
        InvalidPair | Invalid => Error::Number,
        Exhausted => Error::Resource,
    }
}

/// Retain Resource even for invalid declarations in record arithmetic.
/// (´tab:pnextract:lost-causes´)
pub(crate) fn arithmetic_fault(fault: nrz_cas::Fault) -> Error {
    use crate::backend::FaultClass::{Exhausted, Invalid, InvalidPair};
    match crate::backend::fault_class(fault.kind) {
        InvalidPair | Invalid | Exhausted => Error::Resource,
    }
}
