//! Numerical projections of the pinned comparison corpus from packages/host/tests/data/comparison-carriers.json at 69badaa8 (blob bdf0e1e6325586313f43e305372ea7ff738a2493).
//! Source licence: AGPL-3.0-only. (´dec:pnmap:fixtures´)

use super::corpus::{comparison, field, floor, item, number, text, wall};
use crate::evidence::binary64::Fraction;
use crate::evidence::comparison::{
    ComparisonRecordV2, DefiningProof, Enclosure, Error, Expected, FloorComparisonV2, Question, ResultKind,
};
use crate::evidence::ridge::Wall;
use crate::exact::value::Floor;
use nrz_cas::limits::{Budget, Limits};
use serde_json::Value;

fn wall_name(value: &Value) -> Wall {
    let name = text(value);
    if name == "ridge" || name == "foreign-ridge" {
        let mut definition = super::ridge_evidence().input.definition;
        if name == "foreign-ridge" {
            definition.core_power = "2".into();
        }
        Wall::DefiningRidge(definition)
    } else {
        Wall::Rational(name.into())
    }
}

fn corpus_question(value: &Value) -> Question {
    Question {
        left: wall_name(item(value, 0)),
        right: wall_name(item(value, 1)),
    }
}

fn codec_only(row: &Value) -> bool {
    let result = text(field(row, "result"));
    matches!(
        result,
        "Arity"
            | "Member"
            | "Edition"
            | "Projection::CanonicalNumber"
            | "Float"
            | "IndefiniteLength"
            | "TrailingBytes"
            | "Constructor"
            | "NonPreferredHead"
            | "Tag"
    ) || matches!(text(field(row, "case")), "number-spelling" | "number-reduction")
}

/// Pinned typed rows preserve each numerical receiver's first refusal and valid result.
/// Failure disproves the finite source-case agreement, not the truth of an enclosure.
/// (´dec:pnmap:golden-inputs´) (´rule:practice:focused-floor´)
/// ´claim:pnmap:comparison-corpus-results´
/// ´test:crate:typed-comparison-rows-keep-their-first-result´
#[test]
fn typed_comparison_rows_keep_their_first_result() {
    let corpus: Value =
        serde_json::from_str(include_str!("data/comparison-carriers.json")).expect("pinned comparison corpus JSON");
    let mut valid = 0;
    let mut refused = 0;
    let mut codec = 0;
    let baseline_evidence = super::ridge_evidence();
    for row in field(&corpus, "cases").as_array().expect("pinned comparison cases") {
        if codec_only(row) {
            codec += 1;
            continue;
        }
        let expected_result = text(field(row, "result"));
        let q = corpus_question(field(row, "question"));
        let e = field(row, "expected");
        let expected = Expected {
            question: corpus_question(field(e, "question")),
            reduction: number(field(e, "reduction")),
            predicate: number(field(e, "predicate")),
            threshold: fraction(field(e, "threshold")),
        };
        let payload = field(row, "value");
        let mut evidence = baseline_evidence.clone();
        match text(field(row, "proof")) {
            "foreign" => evidence.input.definition.core_power = "2".into(),
            "incomplete" => evidence.record.image = None,
            _ => {}
        }
        let verifier: &dyn crate::evidence::ridge::ChargeVerifier = if field(row, "proof") == "invalid" {
            &super::Rejecting
        } else {
            &super::Permissive
        };
        let proof = DefiningProof {
            evidence: &evidence,
            verifier,
        };
        let proof = if field(row, "proof") == "missing" {
            None
        } else {
            Some(&proof)
        };
        let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
        let result = if field(row, "edition") == "ridge" {
            let value = ComparisonRecordV2 {
                wall: wall(item(payload, 1)),
                floor: floor(item(payload, 2)),
                queries: Vec::new(),
                comparison: comparison(item(payload, 4)),
                work: text(item(payload, 5)).parse().expect("pinned decimal work"),
            };
            let expected_floor = if matches!(q.right, Wall::DefiningRidge(_)) {
                Floor::RidgeImage
            } else {
                Floor::RationalThreeThirtySevenths
            };
            value.validate(&q.left, expected_floor, &expected, proof, &mut budget)
        } else {
            let value = comparison(payload);
            value.validate(&q, &expected, proof, &mut budget)
        };
        if expected_result == "valid" {
            assert_eq!(result, Ok(()), "valid source case {}", text(field(row, "case")));
            valid += 1;
        } else {
            assert_eq!(
                format!("{:?}", result.expect_err("source-refused case")),
                expected_result,
                "source first refusal: {}",
                text(field(row, "case"))
            );
            refused += 1;
        }
    }
    assert_eq!((valid, refused, codec), (166, 82, 31));
}

fn limits() -> Limits {
    Limits {
        work: 20_000_000,
        literal_bytes: 4096,
        ..Limits::default()
    }
}

fn fraction(value: &Value) -> Fraction {
    Fraction::new(text(item(value, 0)).into(), text(item(value, 1)).into(), limits())
        .expect("pinned comparison corpus canonical fraction")
}

fn question(value: &Value) -> Question {
    Question {
        left: Wall::Rational(text(item(value, 0)).into()),
        right: Wall::Rational(text(item(value, 1)).into()),
    }
}

fn case(name: &str) -> Value {
    let corpus: Value =
        serde_json::from_str(include_str!("data/comparison-carriers.json")).expect("pinned comparison corpus JSON");
    field(&corpus, "cases")
        .as_array()
        .expect("pinned comparison cases")
        .iter()
        .find(|row| text(field(row, "case")) == name)
        .expect("named comparison corpus case")
        .clone()
}

fn exact(name: &str) -> (FloorComparisonV2, Question, Expected) {
    let row = case(name);
    let q = question(field(&row, "question"));
    let e = field(&row, "expected");
    let expected = Expected {
        question: question(field(e, "question")),
        reduction: number(field(e, "reduction")),
        predicate: number(field(e, "predicate")),
        threshold: fraction(field(e, "threshold")),
    };
    let payload = item(field(&row, "value"), 1);
    assert_eq!(number(item(payload, 0)), 1, "selected source case is exact");
    let value = FloorComparisonV2 {
        result: ResultKind::Exact {
            left: fraction(item(payload, 1)),
            predicate: number(item(payload, 2)),
            right: fraction(item(payload, 3)),
            relation: number(item(payload, 4)),
            verdict: number(item(payload, 5)),
        },
    };
    (value, q, expected)
}

fn evaluated(name: &str) -> (FloorComparisonV2, Question, Expected) {
    let row = case(name);
    let q = field(&row, "question");
    let definition = super::ridge_evidence().input.definition;
    let question = Question {
        left: Wall::Rational(text(item(q, 0)).into()),
        right: Wall::DefiningRidge(definition.clone()),
    };
    let e = field(&row, "expected");
    let expected = Expected {
        question: question.clone(),
        reduction: number(field(e, "reduction")),
        predicate: number(field(e, "predicate")),
        threshold: fraction(field(e, "threshold")),
    };
    let payload = item(field(&row, "value"), 4);
    let result = item(payload, 1);
    assert_eq!(number(item(result, 0)), 0, "selected source case is evaluated");
    let enclosure = item(result, 3);
    let value = FloorComparisonV2 {
        result: ResultKind::Evaluated {
            reduction: number(item(result, 1)),
            predicate: number(item(result, 2)),
            enclosure: Enclosure {
                lower: fraction(item(enclosure, 0)),
                lower_included: item(enclosure, 1).as_bool().expect("pinned inclusion flag"),
                upper: fraction(item(enclosure, 2)),
                upper_included: item(enclosure, 3).as_bool().expect("pinned inclusion flag"),
            },
            threshold: fraction(item(result, 4)),
            relation: number(item(result, 5)),
            verdict: number(item(result, 6)),
        },
    };
    (value, question, expected)
}

fn make_proof(evidence: &crate::evidence::ridge::ChargeEvidence) -> DefiningProof<'_> {
    DefiningProof {
        evidence,
        verifier: &super::Permissive,
    }
}

pub(super) fn support() {
    // The pinned producer supplies exact 3 > 2 and 1 < 2 for every predicate.
    for (name, relation, verdict) in [("exact-5-3-2", 2, 0), ("exact-5-1-2", 0, 1), ("exact-3-3-2", 2, 1)] {
        let (value, question, expected) = exact(name);
        let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
        assert_eq!(value.validate(&question, &expected, None, &mut budget), Ok(()), "{name}");
        if let ResultKind::Exact {
            relation: actual,
            verdict: actual_verdict,
            ..
        } = value.result
        {
            assert_eq!((actual, actual_verdict), (relation, verdict), "source exact relation: {name}");
        }
    }
    let (mut value, question, expected) = exact("exact-5-3-2");
    if let ResultKind::Exact { relation, .. } = &mut value.result {
        *relation = 0;
    }
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        value.validate(&question, &expected, None, &mut budget),
        Err(Error::RelationAgreement)
    );

    // A strict upper endpoint exactly at zero proves a negative relation; a
    // closed one at zero does not. This checks endpoint inclusion separately.
    let (mut value, _, _) = evaluated("ridge-symbolic-0-5-2");
    if let ResultKind::Evaluated {
        enclosure,
        threshold,
        relation,
        verdict,
        ..
    } = &mut value.result
    {
        enclosure.lower = fraction(&serde_json::json!(["-1", "1"]));
        enclosure.upper = fraction(&serde_json::json!(["0", "1"]));
        enclosure.upper_included = false;
        *threshold = fraction(&serde_json::json!(["0", "1"]));
        *relation = 0;
        *verdict = 1;
    }
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(value.validate_controller(None, 5, None, &mut budget), Ok(()));
    if let ResultKind::Evaluated { enclosure, .. } = &mut value.result {
        enclosure.upper_included = true;
    }
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        value.validate_controller(None, 5, None, &mut budget),
        Err(Error::RelationAgreement)
    );
}

pub(super) fn binding() {
    let (value, question, expected) = exact("exact-5-3-2");
    let check = |q: &Question, e: &Expected| {
        let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
        value.validate(q, e, None, &mut budget)
    };
    assert_eq!(check(&question, &expected), Ok(()));
    let mut changed = expected.clone();
    changed.question.left = Wall::Rational("4".into());
    assert_eq!(check(&question, &changed), Err(Error::QuestionLeft));
    let mut changed = expected.clone();
    changed.question.right = Wall::Rational("4".into());
    assert_eq!(check(&question, &changed), Err(Error::QuestionRight));
    let mut changed = expected.clone();
    changed.predicate = 1;
    assert_eq!(check(&question, &changed), Err(Error::ExpectedPredicate));
    let mut changed = expected.clone();
    changed.threshold = Fraction::new("1".into(), "1".into(), limits()).expect("canonical one");
    // Exact results bind the operands and predicate. Their declared threshold is
    // checked on the evaluated route, tested by the neighbouring carrier control.
    assert_eq!(check(&question, &changed), Ok(()));

    let (value, question, expected) = evaluated("ridge-symbolic-1-5-2");
    let evidence = super::ridge_evidence();
    let proof = make_proof(&evidence);
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(value.validate(&question, &expected, Some(&proof), &mut budget), Ok(()));
    let mut changed = expected.clone();
    changed.threshold = Fraction::new("1".into(), "1".into(), limits()).expect("canonical one");
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        value.validate(&question, &changed, Some(&proof), &mut budget),
        Err(Error::ExpectedThreshold)
    );
}

/// Exact, evaluated and operational routes retain their distinct refusals, and
/// a ridge record binds its outer wall and floor before its nested comparison.
/// Failure disproves the source's ordering of those numerical refusals.
/// (´dec:pnmap:validation´)
/// ´claim:pnmap:comparison-numeric-paths´
/// ´test:crate:distinct-comparison-paths-keep-their-refusals´
#[test]
fn distinct_comparison_paths_keep_their_refusals() {
    let evidence = super::ridge_evidence();
    let proof = make_proof(&evidence);
    let (value, question, expected) = evaluated("ridge-symbolic-1-5-2");
    let check = |value: &FloorComparisonV2| {
        let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
        value.validate(&question, &expected, Some(&proof), &mut budget)
    };
    assert_eq!(check(&value), Ok(()));
    let mut changed = value.clone();
    if let ResultKind::Evaluated { enclosure, .. } = &mut changed.result {
        enclosure.lower = fraction(&serde_json::json!(["3", "1"]));
    }
    assert_eq!(check(&changed), Err(Error::EnclosureOrder));
    let mut changed = value.clone();
    if let ResultKind::Evaluated { threshold, .. } = &mut changed.result {
        *threshold = fraction(&serde_json::json!(["1", "1"]));
    }
    assert_eq!(check(&changed), Err(Error::Threshold));
    let mut changed = value.clone();
    if let ResultKind::Evaluated { verdict, .. } = &mut changed.result {
        *verdict = 1;
    }
    assert_eq!(check(&changed), Err(Error::VerdictAgreement));
    let operational = FloorComparisonV2 {
        result: ResultKind::Operational { cause: 1 },
    };
    assert_eq!(check(&operational), Ok(()));
    let invalid_cause = FloorComparisonV2 {
        result: ResultKind::Operational { cause: 8 },
    };
    assert_eq!(check(&invalid_cause), Err(Error::Cause));
    let record = ComparisonRecordV2 {
        wall: question.left.clone(),
        floor: Floor::RidgeImage,
        queries: Vec::new(),
        comparison: value,
        work: 0,
    };
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        record.validate(&question.left, Floor::RidgeImage, &expected, Some(&proof), &mut budget),
        Ok(())
    );
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        record.validate(
            &Wall::Rational("2".into()),
            Floor::RidgeImage,
            &expected,
            Some(&proof),
            &mut budget
        ),
        Err(Error::WallBinding)
    );
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        record.validate(
            &question.left,
            Floor::RationalThreeThirtySevenths,
            &expected,
            Some(&proof),
            &mut budget
        ),
        Err(Error::FloorBinding)
    );
    let mut foreign = evidence.clone();
    foreign.input.definition.core_power = "2".into();
    let foreign_proof = make_proof(&foreign);
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    assert_eq!(
        record.validate(
            &question.left,
            Floor::RidgeImage,
            &expected,
            Some(&foreign_proof),
            &mut budget
        ),
        Err(Error::ProofIdentity)
    );
}

/// A refused comparison retains the caller's arithmetic spend and its remaining ceiling.
/// Failure disproves the source's transfer-and-restore budget mechanism.
/// (´dec:pnmap:validation´)
/// ´claim:pnmap:comparison-budget-restoration´
/// ´test:crate:refusal-keeps-the-work-already-spent´
#[test]
fn refusal_keeps_the_work_already_spent() {
    let (value, question, mut expected) = exact("exact-5-3-2");
    let mut budget = Budget::new(limits()).expect("valid arithmetic limits");
    nrz_cas::Rational::parse("314159/271828", &mut budget).expect("pre-spend fits");
    let before = budget.usage().work;
    expected.predicate = 1;
    assert_eq!(
        value.validate(&question, &expected, None, &mut budget),
        Err(Error::ExpectedPredicate)
    );
    assert!(budget.usage().work > before, "refusal retains exact comparison work");
    let after_refusal = budget.usage().work;
    nrz_cas::Rational::parse("7/11", &mut budget).expect("remaining allowance is usable");
    assert!(budget.usage().work > after_refusal, "the restored ledger remains cumulative");
}

/// Claim: The least complete arithmetic allowance accepts an exact comparison and one less refuses as Resource.
/// Failure disproves the source boundary transition for this finite comparison.
/// (´rule:practice:focused-floor´)
/// ´claim:pnmap:comparison-work-boundary´
/// ´test:crate:comparison-at-least-work-accepts-and-one-below-refuses´
#[test]
fn comparison_at_least_work_accepts_and_one_below_refuses() {
    let (value, question, expected) = exact("exact-5-3-2");
    let run = |work| {
        let mut declaration = limits();
        declaration.work = work;
        let mut budget = Budget::new(declaration).expect("valid work limit");
        value.validate(&question, &expected, None, &mut budget)
    };
    let mut lower = 1;
    let mut upper = limits().work;
    assert_eq!(run(upper), Ok(()), "selected exact comparison is valid");
    while lower < upper {
        let middle = lower + (upper - lower) / 2;
        if run(middle).is_ok() {
            upper = middle;
        } else {
            lower = middle + 1;
        }
    }
    assert!(lower > 1, "comparison charges positive Work");
    assert_eq!(run(lower), Ok(()), "least complete Work admits");
    assert_eq!(run(lower - 1), Err(Error::Resource), "one below least refuses");
}
