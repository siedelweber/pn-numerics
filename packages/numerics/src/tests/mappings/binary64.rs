//! Exact relation source control from packages/records/src/binary64.rs (blob 3566649f2e9cc923e138b14333ae6d4ee8f72866).
//! Corpus: packages/host/tests/data/binary64-carriers.json (blob b2d8922848a00a5efe5972bcaa37be6621468eec).
//! Source licence: AGPL-3.0-only. (´dec:pnmap:fixtures´)
use crate::evidence::binary64::{
    Carrier, CarrierV2, Consumer, Coordinate, Data, Enclosure, Ending, Endpoint, Error, ErrorV2, Expected, ExpectedV2, Fields,
    FieldsV2, Fraction, Input, Node, Outcome, Path, Polarity, Predicate, Question, Row, Rungs, Test,
};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use std::cmp::Ordering;

fn limits() -> Limits {
    Limits {
        integer_exponent: 1074,
        work: 20_000_000,
        literal_bytes: 1024,
        ..Limits::default()
    }
}

fn fraction(text: &str) -> Fraction {
    Fraction::new(text.into(), "1".into(), limits()).expect("small canonical integer")
}

fn point(bits: u64) -> Enclosure {
    let value = Endpoint::new(bits).expect("finite nonnegative endpoint");
    Enclosure::new(value, true, value, true).expect("closed singleton")
}

fn closed(lower: u64, upper: u64) -> Enclosure {
    Enclosure::new(
        Endpoint::new(lower).expect("finite lower"),
        true,
        Endpoint::new(upper).expect("finite upper"),
        true,
    )
    .expect("ordered closed interval")
}

fn checked_fields() -> Fields {
    Fields {
        question: Question {
            nodes: vec![Node::Constant(fraction("0"))],
            root: 0,
            inputs: vec![Input {
                name: "original".into(),
                source: b"0".to_vec(),
                value: Data::Record(vec![
                    ("unit".into(), Data::Text("burn".into())),
                    ("vintage".into(), Data::Rational(fraction("0"))),
                ]),
            }],
            coordinates: vec![Coordinate {
                name: "domain".into(),
                lower: fraction("0"),
                lower_included: true,
                upper: fraction("1"),
                upper_included: true,
            }],
            hypotheses: vec![],
        },
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("0")),
        polarity: Polarity::Proposition,
        consumer: Consumer::Free,
        tests: vec![Test {
            subject: None,
            evaluated: point(0),
            result: Polarity::Proposition,
        }],
        rungs: None,
        outcome: Outcome::Completed,
    }
}

/// Claim: Exact endpoint patterns, rational thresholds and inclusion flags decide finite comparisons without host floating arithmetic; an open threshold endpoint changes its result.
/// ´claim:pnmap:mapping-support-relations´
/// ´test:crate:mapping-support-relations´
#[test]
fn mapping_support_relations() {
    super::comparison::support();
    assert_eq!(Endpoint::new(1_u64 << 63), Err(Error::NegativeZero));
    assert_eq!(Endpoint::new(0x7ff0_0000_0000_0000), Err(Error::NonFinite));
    assert_eq!(Endpoint::new(0).expect("positive zero").bits(), 0);
    assert_eq!(Fraction::new("01".into(), "1".into(), limits()), Err(Error::Rational));
    assert_eq!(Fraction::new("1".into(), "0".into(), limits()), Err(Error::Rational));
    assert_eq!(fraction("1").parts(), ("1", "1"));
    let narrow = Limits {
        literal_bytes: 1,
        ..limits()
    };
    assert_eq!(Fraction::new("10".into(), "1".into(), narrow.clone()), Err(Error::Resource));
    assert_eq!(
        Fraction::new("1".into(), "1".into(), narrow)
            .expect("one byte literal fits")
            .parts(),
        ("1", "1")
    );
    let zero = Endpoint::new(0).expect("zero");
    let one = Endpoint::new(0x3ff0_0000_0000_0000).expect("one");
    assert_eq!(Enclosure::new(one, true, zero, true), Err(Error::Enclosure));
    assert_eq!(Enclosure::new(one, false, one, true), Err(Error::Enclosure));
    assert_eq!(point(0).parts(), (zero, true, zero, true));
    for (included, expected) in [(true, Polarity::Uncertified), (false, Polarity::Proposition)] {
        let mut fields = checked_fields();
        fields.predicate = Predicate::Less(fraction("1"));
        fields.polarity = expected;
        fields.tests[0].result = expected;
        fields.tests[0].evaluated = Enclosure::new(zero, true, one, included).expect("nonempty interval");
        let result = Carrier::new(fields, limits());
        assert!(result.is_ok(), "threshold endpoint inclusion {included}: {result:?}");
    }
}

/// Claim: The complete independently supplied question, predicate, polarity, consumer, adjustment and actual enclosure bind the carrier; equality of a key alone cannot authorize one.
/// ´claim:pnmap:mapping-carrier-binding´
/// ´test:crate:mapping-carrier-binding´
// Justified: This focused control keeps the independent first- and second-edition expected values and changed fields visible together.
#[expect(clippy::too_many_lines)]
#[test]
fn mapping_carrier_binding() {
    super::comparison::binding();
    validate_refusal_neighbours();
    validate_rung_neighbours();
    let fields = checked_fields();
    let carrier = Carrier::new(fields, limits()).expect("valid exact zero case");
    let expected = Expected {
        question: Question {
            nodes: vec![Node::Constant(fraction("0"))],
            root: 0,
            inputs: vec![Input {
                name: "original".into(),
                source: b"0".to_vec(),
                value: Data::Record(vec![
                    ("unit".into(), Data::Text("burn".into())),
                    ("vintage".into(), Data::Rational(fraction("0"))),
                ]),
            }],
            coordinates: vec![Coordinate {
                name: "domain".into(),
                lower: fraction("0"),
                lower_included: true,
                upper: fraction("1"),
                upper_included: true,
            }],
            hypotheses: vec![],
        },
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("0")),
        polarity: Polarity::Proposition,
        consumer: Consumer::Free,
        grid: None,
    };
    assert_eq!(carrier.bind(&expected), Ok(()));
    let mut changed = expected.clone();
    changed.question.inputs[0].source = b"1".to_vec();
    assert_eq!(carrier.bind(&changed), Err(Error::OriginalInputs));
    let mut changed = expected.clone();
    changed.question.inputs[0].value = Data::Record(vec![("unit".into(), Data::Text("other".into()))]);
    assert_eq!(carrier.bind(&changed), Err(Error::OriginalInputs));
    let mut changed = expected.clone();
    changed.question.coordinates[0].upper = fraction("2");
    assert_eq!(carrier.bind(&changed), Err(Error::Question));
    let mut changed = expected.clone();
    changed.question.nodes[0] = Node::Constant(fraction("1"));
    assert_eq!(carrier.bind(&changed), Err(Error::Question));
    let mut changed = expected.clone();
    changed.predicate = Predicate::AtMost(fraction("1"));
    assert_eq!(carrier.bind(&changed), Err(Error::Predicate));
    let mut changed = expected.clone();
    changed.polarity = Polarity::Negation;
    assert_eq!(carrier.bind(&changed), Err(Error::Polarity));
    let mut changed = expected.clone();
    changed.consumer = Consumer::Fixed;
    assert_eq!(carrier.bind(&changed), Err(Error::Consumer));
    let mut changed = expected.clone();
    changed.adjusted = true;
    assert_eq!(carrier.bind(&changed), Err(Error::Adjustment));
    let mut changed = expected;
    changed.enclosures = Some((point(0), point(0)));
    assert_eq!(carrier.bind(&changed), Err(Error::ActualEnclosure));

    let fields_v2 = FieldsV2 {
        question: Question {
            nodes: vec![Node::Constant(fraction("0"))],
            root: 0,
            inputs: vec![],
            coordinates: vec![],
            hypotheses: vec![],
        },
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("0")),
        polarity: Some(Polarity::Proposition),
        consumer: Consumer::Free,
        tests: vec![Test {
            subject: None,
            evaluated: point(0),
            result: Polarity::Proposition,
        }],
        rungs: None,
        ending: Ending::Complete,
    };
    let second = CarrierV2::new(fields_v2, limits()).expect("valid second-edition case");
    let expected_v2 = ExpectedV2 {
        question: Question {
            nodes: vec![Node::Constant(fraction("0"))],
            root: 0,
            inputs: vec![],
            coordinates: vec![],
            hypotheses: vec![],
        },
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("0")),
        polarity: Some(Polarity::Proposition),
        consumer: Consumer::Free,
        grid: None,
    };
    assert_eq!(second.bind(&expected_v2), Ok(()));
    let mut changed_v2 = expected_v2;
    changed_v2.question.nodes[0] = Node::Constant(fraction("1"));
    assert_eq!(second.bind(&changed_v2), Err(ErrorV2::Shared(Error::Question)));
}

fn validate_refusal_neighbours() {
    let mut bad = checked_fields();
    bad.question.inputs[0].name.clear();
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Name));
    let mut bad = checked_fields();
    bad.question.coordinates[0].upper = fraction("-1");
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Domain));
    let mut bad = checked_fields();
    bad.question.root = 1;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Reference));
    let mut bad = checked_fields();
    bad.question.nodes.push(Node::Constant(fraction("1")));
    assert_eq!(Carrier::new(bad, limits()), Err(Error::CanonicalNodes));
    let mut bad = checked_fields();
    bad.predicate = Predicate::Membership;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Predicate));
    let mut bad = checked_fields();
    bad.adjusted = true;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Adjustment));
    let mut bad = checked_fields();
    bad.consumer = Consumer::Value;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Consumer));
    let mut bad = checked_fields();
    bad.tests[0].result = Polarity::Negation;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Polarity));
    let mut bad = checked_fields();
    bad.outcome = Outcome::Resource;
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Polarity));
    let mut bad = checked_fields();
    bad.tests.clear();
    assert_eq!(Carrier::new(bad, limits()), Err(Error::Tests));
}

fn validate_rung_neighbours() {
    let grid = vec![fraction("1"), fraction("0")];
    let test = Test {
        subject: Some(0),
        evaluated: point(0),
        result: Polarity::Proposition,
    };
    let row = Row {
        grid: 0,
        test: 0,
        result: Polarity::Proposition,
    };
    let mut first = checked_fields();
    first.consumer = Consumer::Rung;
    first.predicate = Predicate::AtMost(fraction("1"));
    first.tests = vec![test.clone()];
    first.rungs = Some(Rungs {
        coordinate: 0,
        grid: grid.clone(),
        rows: vec![row.clone()],
    });
    assert!(Carrier::new(first.clone(), limits()).is_ok(), "first-edition completed rung");
    let mut changed = first.clone();
    changed.rungs.as_mut().expect("rung grid").grid.pop();
    assert_eq!(Carrier::new(changed, limits()), Err(Error::RungPrefix));
    let mut changed = first.clone();
    changed.polarity = Polarity::Negation;
    assert_eq!(Carrier::new(changed, limits()), Err(Error::TerminalPass));
    let mut changed = first;
    changed.rungs.as_mut().expect("rung rows").rows[0].grid = 1;
    assert_eq!(Carrier::new(changed, limits()), Err(Error::RefusalPrefix));

    let second = FieldsV2 {
        question: checked_fields().question,
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("1")),
        polarity: Some(Polarity::Proposition),
        consumer: Consumer::Rung,
        tests: vec![test],
        rungs: Some(Rungs {
            coordinate: 0,
            grid,
            rows: vec![row],
        }),
        ending: Ending::Complete,
    };
    assert!(
        CarrierV2::new(second.clone(), limits()).is_ok(),
        "second-edition completed rung"
    );
    let mut changed = second.clone();
    changed.rungs.as_mut().expect("rung grid").grid.push(fraction("0"));
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::GridDescent));
    let mut changed = second.clone();
    changed.rungs.as_mut().expect("rung grid").rows[0].grid = 1;
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::RowIndex));
    let mut changed = second.clone();
    changed.tests[0].subject = None;
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::Subject));
    let mut changed = second;
    changed.ending = Ending::Anchor;
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::AnchorPass));

    let half = Fraction::new("1".into(), "2".into(), limits()).expect("half");
    let stopped = FieldsV2 {
        question: checked_fields().question,
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("1")),
        polarity: None,
        consumer: Consumer::Rung,
        tests: vec![],
        rungs: Some(Rungs {
            coordinate: 0,
            grid: vec![fraction("1"), half, fraction("0")],
            rows: vec![],
        }),
        ending: Ending::Operational(1),
    };
    assert!(
        CarrierV2::new(stopped.clone(), limits()).is_ok(),
        "stopped rung has no completed verdict"
    );
    let mut changed = stopped;
    changed.ending = Ending::Operational(0);
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::Cause));
}

/// Claim: Complete typed membership, threshold, expression and anchor paths accept their stated results; nearby structural changes refuse at the named stage.
/// Failure disproves the named result, or the stage at which a changed claim refuses.
/// (´dec:pnmap:validation´) (´rule:practice:focused-floor´)
/// ´claim:pnmap:mapping-carrier-binding´
/// ´test:crate:typed-binary64-paths-keep-their-first-result´
#[test]
fn typed_binary64_paths_keep_their_first_result() {
    let one = 0x3ff0_0000_0000_0000;
    let two = 0x4000_0000_0000_0000;
    for (value, result) in [
        (closed(0, 0), Polarity::Proposition),
        (closed(two, two), Polarity::Negation),
        (closed(0, two), Polarity::Uncertified),
    ] {
        let mut fields = checked_fields();
        fields.enclosures = Some((value, closed(0, one)));
        fields.adjusted = true;
        fields.predicate = Predicate::Membership;
        fields.polarity = result;
        fields.tests[0].evaluated = value;
        fields.tests[0].result = result;
        assert!(Carrier::new(fields, limits()).is_ok(), "valid membership result {result:?}");
    }

    for (predicate, value) in [
        (Predicate::Equal(fraction("1")), one),
        (Predicate::AtLeast(fraction("1")), two),
        (Predicate::Greater(fraction("1")), two),
    ] {
        let mut fields = checked_fields();
        fields.predicate = predicate;
        fields.tests[0].evaluated = point(value);
        assert!(Carrier::new(fields, limits()).is_ok(), "valid threshold path");
    }
    let mut fields = checked_fields();
    fields.question.nodes.push(Node::Negate(0));
    fields.question.root = 1;
    assert!(Carrier::new(fields, limits()).is_ok(), "canonical child node");
    let mut fields = checked_fields();
    fields.question.nodes[0] = Node::Input("original".into(), vec![Path::Field("vintage".into())]);
    assert!(Carrier::new(fields, limits()).is_ok(), "numeric input path");

    let mut second = FieldsV2 {
        question: checked_fields().question,
        enclosures: Some((closed(0, 0), closed(0, one))),
        adjusted: true,
        predicate: Predicate::Membership,
        polarity: Some(Polarity::Proposition),
        consumer: Consumer::Free,
        tests: vec![Test {
            subject: None,
            evaluated: point(0),
            result: Polarity::Proposition,
        }],
        rungs: None,
        ending: Ending::Complete,
    };
    assert!(
        CarrierV2::new(second.clone(), limits()).is_ok(),
        "valid second-edition membership"
    );
    let mut missing = second.clone();
    missing.enclosures = None;
    assert_eq!(CarrierV2::new(missing, limits()), Err(ErrorV2::MembershipEnclosures));
    let mut equal = second.clone();
    equal.enclosures = Some((point(0), point(0)));
    assert_eq!(CarrierV2::new(equal, limits()), Err(ErrorV2::Adjustment));
    second.adjusted = false;
    assert_eq!(CarrierV2::new(second.clone(), limits()), Err(ErrorV2::Adjustment));
    second.adjusted = true;
    second.consumer = Consumer::Fixed;
    assert_eq!(CarrierV2::new(second.clone(), limits()), Err(ErrorV2::FixedPredicate));
    second.consumer = Consumer::Value;
    second.tests[0].evaluated = closed(0, two);
    second.tests[0].result = Polarity::Uncertified;
    second.polarity = Some(Polarity::Uncertified);
    assert_eq!(CarrierV2::new(second, limits()), Err(ErrorV2::ConsumerPolarity));

    single_edition_refusals();

    let mut anchor = FieldsV2 {
        question: checked_fields().question,
        enclosures: None,
        adjusted: false,
        predicate: Predicate::AtMost(fraction("1")),
        polarity: None,
        consumer: Consumer::Rung,
        tests: vec![Test {
            subject: Some(0),
            evaluated: point(two),
            result: Polarity::Negation,
        }],
        rungs: Some(Rungs {
            coordinate: 0,
            grid: vec![fraction("1"), fraction("0")],
            rows: vec![Row {
                grid: 0,
                test: 0,
                result: Polarity::Negation,
            }],
        }),
        ending: Ending::Anchor,
    };
    assert!(CarrierV2::new(anchor.clone(), limits()).is_ok(), "valid anchor ending");
    anchor.adjusted = true;
    assert_eq!(CarrierV2::new(anchor.clone(), limits()), Err(ErrorV2::RungAdjustment));
    anchor.adjusted = false;
    anchor.enclosures = Some((point(0), point(0)));
    assert_eq!(CarrierV2::new(anchor, limits()), Err(ErrorV2::RungEnclosures));
}

fn single_edition_refusals() {
    let first = checked_fields();
    let single = FieldsV2 {
        question: first.question,
        enclosures: None,
        adjusted: false,
        predicate: first.predicate,
        polarity: Some(first.polarity),
        consumer: first.consumer,
        tests: first.tests,
        rungs: None,
        ending: Ending::Complete,
    };
    assert!(CarrierV2::new(single.clone(), limits()).is_ok(), "valid single test");
    let mut changed = single.clone();
    changed.enclosures = Some((point(0), point(0)));
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::ThresholdEnclosures));
    let mut changed = single.clone();
    changed.adjusted = true;
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::ThresholdAdjustment));
    let mut changed = single.clone();
    changed.tests[0].subject = Some(0);
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::SingleSubject));
    let mut changed = single.clone();
    changed.tests.clear();
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::SingleCount));
    let mut changed = single.clone();
    changed.polarity = Some(Polarity::Negation);
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::SinglePolarity));
    let mut changed = single.clone();
    changed.ending = Ending::Anchor;
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::NonRungAnchor));
    let mut changed = single;
    changed.ending = Ending::Operational(1);
    assert_eq!(CarrierV2::new(changed, limits()), Err(ErrorV2::OperationalTests));
}

/// Claim: Exact-route rational arithmetic independently checks the corpus's dyadic operands, threshold signs and membership relations, including original rational inputs distinct from their rounded surrogate; these checks establish no native law.
/// ´claim:pnmap:binary64-exact-golden-relations´
/// ´test:crate:binary64-exact-golden-relations´
#[test]
fn binary64_exact_golden_relations() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("data/binary64-carriers.json")).unwrap();
    let limits = Limits {
        integer_exponent: 1074,
        work: 20_000_000,
        literal_bytes: 1024,
        ..Limits::default()
    };
    let mut valid = 0;
    let mut memberships = 0;
    for row in corpus["cases"].as_array().expect("pinned corpus field has the expected type") {
        if !row["refusal"].is_null() {
            continue;
        }
        valid += 1;
        check_operands(row, &limits);
        memberships += usize::from(check_membership(row, &limits));
        check_threshold(row, &limits);
    }
    assert_eq!(valid, 526, "all source-valid exact rows are checked");
    assert_eq!(memberships, 64, "all source-valid membership rows are checked");
    let mut budget = Budget::new(limits).unwrap();
    let row = corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["case"] == "original-not-rounded")
        .unwrap();
    let original_pair = &row["original_question"][1][0][2][1];
    let evaluated_pair = &row["exact_operands"][0];
    let original = Rational::parse(
        &format!(
            "{}/{}",
            original_pair[0].as_str().expect("pinned corpus field has the expected type"),
            original_pair[1].as_str().expect("pinned corpus field has the expected type")
        ),
        &mut budget,
    )
    .unwrap();
    let rounded = Rational::parse(
        &format!(
            "{}/{}",
            evaluated_pair[0].as_str().expect("pinned corpus field has the expected type"),
            evaluated_pair[1].as_str().expect("pinned corpus field has the expected type")
        ),
        &mut budget,
    )
    .unwrap();
    assert_eq!(
        original.compare(&rounded, &mut budget).unwrap(),
        Ordering::Greater,
        "original exact input differs from rounded surrogate"
    );
}
fn check_operands(row: &serde_json::Value, limits: &Limits) {
    let patterns = row["endpoint_patterns"]
        .as_array()
        .expect("pinned corpus field has the expected type");
    let operands = row["exact_operands"]
        .as_array()
        .expect("pinned corpus field has the expected type");
    for (pattern, pair) in patterns.iter().zip(operands) {
        let mut budget = Budget::new(limits.clone()).unwrap();
        let bits = u64::from_str_radix(pattern.as_str().expect("pinned corpus field has the expected type"), 16).unwrap();
        let exponent = (bits / (1_u64 << 52)) % 2048;
        let significand = (bits % (1_u64 << 52)) + if exponent == 0 { 0 } else { 1_u64 << 52 };
        let signed = if bits >= 1_u64 << 63 {
            format!("-{significand}")
        } else {
            significand.to_string()
        };
        let integer = Rational::parse(&signed, &mut budget).unwrap();
        let shift = if exponent == 0 {
            -1074
        } else {
            i64::try_from(exponent).unwrap() - 1075
        };
        let power = Rational::from_ratio(2, 1, &mut budget)
            .unwrap()
            .pow(shift, &mut budget)
            .unwrap();
        let exact = integer.mul(&power, &mut budget).unwrap();
        let golden = Rational::parse(
            &format!(
                "{}/{}",
                pair[0].as_str().expect("pinned corpus field has the expected type"),
                pair[1].as_str().expect("pinned corpus field has the expected type")
            ),
            &mut budget,
        )
        .unwrap();
        assert_eq!(
            exact.compare(&golden, &mut budget).unwrap(),
            Ordering::Equal,
            "exact-route operand {}",
            row["case"]
        );
    }
}

fn check_threshold(row: &serde_json::Value, limits: &Limits) {
    let predicate = &row["original_question"][3];
    let code = predicate[0].as_u64().expect("pinned corpus field has the expected type");
    if code == 0 {
        return;
    }
    let mut budget = Budget::new(limits.clone()).unwrap();
    let pair = &predicate[1];
    let threshold = Rational::parse(
        &format!(
            "{}/{}",
            pair[0].as_str().expect("pinned corpus field has the expected type"),
            pair[1].as_str().expect("pinned corpus field has the expected type")
        ),
        &mut budget,
    )
    .unwrap();
    for (test, endpoints) in row["tests"].as_array().unwrap().iter().zip(
        row["exact_operands"]
            .as_array()
            .expect("pinned corpus field has the expected type")
            .as_chunks::<2>()
            .0,
    ) {
        let mut read = |pair: &serde_json::Value| {
            Rational::parse(
                &format!(
                    "{}/{}",
                    pair[0].as_str().expect("pinned corpus field has the expected type"),
                    pair[1].as_str().expect("pinned corpus field has the expected type")
                ),
                &mut budget,
            )
            .unwrap()
        };
        let lower = read(&endpoints[0]);
        let upper = read(&endpoints[1]);
        let lo = lower.compare(&threshold, &mut budget).unwrap();
        let hi = upper.compare(&threshold, &mut budget).unwrap();
        let possible = [
            lo == Ordering::Less,
            lo != Ordering::Greater
                && hi != Ordering::Less
                && (lo != Ordering::Equal || test[1][1].as_bool().expect("pinned corpus field has the expected type"))
                && (hi != Ordering::Equal || test[1][3].as_bool().expect("pinned corpus field has the expected type")),
            hi == Ordering::Greater,
        ];
        let admitted = match code {
            1 => [true, true, false],
            2 => [true, false, false],
            3 => [false, true, false],
            4 => [false, true, true],
            5 => [false, false, true],
            _ => panic!("closed threshold vocabulary"),
        };
        let positive = possible.iter().zip(admitted).any(|(p, a)| *p && a);
        let negative = possible.iter().zip(admitted).any(|(p, a)| *p && !a);
        let result = if !negative {
            0
        } else if !positive {
            1
        } else {
            2
        };
        assert_eq!(
            test[2].as_u64().expect("pinned corpus field has the expected type"),
            result,
            "exact-route enclosure and threshold {}",
            row["case"]
        );
    }
}

fn check_membership(row: &serde_json::Value, limits: &Limits) -> bool {
    if let Some(intervals) = row
        .get("membership_operands")
        .expect("pinned membership field exists")
        .as_array()
    {
        let mut budget = Budget::new(limits.clone()).unwrap();
        let mut read = |pair: &serde_json::Value| {
            Rational::parse(
                &format!(
                    "{}/{}",
                    pair[0].as_str().expect("pinned corpus field has the expected type"),
                    pair[1].as_str().expect("pinned corpus field has the expected type")
                ),
                &mut budget,
            )
            .unwrap()
        };
        let lo = read(&intervals[0][0]);
        let hi = read(&intervals[0][2]);
        let tl = read(&intervals[1][0]);
        let th = read(&intervals[1][2]);
        let li = intervals[0][1].as_bool().expect("pinned corpus field has the expected type");
        let ui = intervals[0][3].as_bool().expect("pinned corpus field has the expected type");
        let tli = intervals[1][1].as_bool().expect("pinned corpus field has the expected type");
        let tui = intervals[1][3].as_bool().expect("pinned corpus field has the expected type");
        let lower = lo.compare(&tl, &mut budget).unwrap();
        let upper = hi.compare(&th, &mut budget).unwrap();
        let left = hi.compare(&tl, &mut budget).unwrap();
        let right = lo.compare(&th, &mut budget).unwrap();
        let contained = (lower == Ordering::Greater || (lower == Ordering::Equal && (!li || tli)))
            && (upper == Ordering::Less || (upper == Ordering::Equal && (!ui || tui)));
        let disjoint = left == Ordering::Less
            || right == Ordering::Greater
            || (left == Ordering::Equal && !(ui && tli))
            || (right == Ordering::Equal && !(li && tui));
        let result = if contained {
            0
        } else if disjoint {
            1
        } else {
            2
        };
        assert_eq!(
            row["expected_relation"]
                .as_u64()
                .expect("pinned corpus field has the expected type"),
            result,
            "exact-route membership {}",
            row["case"]
        );
        return true;
    }
    false
}
