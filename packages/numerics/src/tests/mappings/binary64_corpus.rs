//! Typed projections of the pinned binary64 JSON members. (´dec:pnmap:golden-inputs´)

use super::corpus::{array, field, item, number, text};
use crate::evidence::binary64::{
    Carrier, CarrierV2, Consumer, Coordinate, Data, Enclosure, Ending, Endpoint, Fields, FieldsV2, Fraction, Hypothesis, Input,
    Node, Outcome, Path, Polarity, Predicate, Question, Relation, Row, Rungs, Test,
};
use nrz_cas::limits::Limits;
use serde_json::Value;

fn limits() -> Limits {
    Limits {
        integer_exponent: 1074,
        work: 20_000_000,
        literal_bytes: 1024,
        ..Limits::default()
    }
}

fn fraction(value: &Value) -> Fraction {
    Fraction::new(text(item(value, 0)).into(), text(item(value, 1)).into(), limits()).expect("pinned canonical fraction")
}

fn bytes(value: &Value) -> Vec<u8> {
    let hex = text(field(value, "source_hex"));
    let (pairs, remainder) = hex.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty(), "pinned source hex has complete bytes");
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).expect("ASCII hex"), 16).expect("hex byte"))
        .collect()
}

fn endpoint(value: &Value) -> Endpoint {
    Endpoint::new(number(value)).expect("pinned finite endpoint")
}

fn enclosure(value: &Value) -> Enclosure {
    Enclosure::new(
        endpoint(item(value, 0)),
        item(value, 1).as_bool().expect("inclusion flag"),
        endpoint(item(value, 2)),
        item(value, 3).as_bool().expect("inclusion flag"),
    )
    .expect("pinned nonempty enclosure")
}

fn data(value: &Value) -> Data {
    match number(item(value, 0)) {
        0 => Data::Rational(fraction(item(value, 1))),
        1 => Data::Binary64(endpoint(item(value, 1))),
        2 => Data::Bytes(bytes(item(value, 1))),
        3 => Data::Text(text(item(value, 1)).into()),
        4 => Data::Array(array(item(value, 1)).iter().map(data).collect()),
        5 => Data::Record(
            array(item(value, 1))
                .iter()
                .map(|row| (text(item(row, 0)).into(), data(item(row, 1))))
                .collect(),
        ),
        6 => Data::Boolean(item(value, 1).as_bool().expect("boolean data")),
        7 => Data::Absent,
        _ => panic!("pinned data tag"),
    }
}

fn node(value: &Value) -> Node {
    let a = item(value, 1);
    match number(item(value, 0)) {
        0 => Node::Input(
            text(a).into(),
            array(item(value, 2))
                .iter()
                .map(|part| match number(item(part, 0)) {
                    0 => Path::Index(number(item(part, 1))),
                    1 => Path::Field(text(item(part, 1)).into()),
                    _ => panic!("pinned path tag"),
                })
                .collect(),
        ),
        1 => Node::Coordinate(number(a)),
        2 => Node::Constant(fraction(a)),
        3 => Node::Negate(number(a)),
        4 => Node::Add(number(a), number(item(value, 2))),
        5 => Node::Subtract(number(a), number(item(value, 2))),
        6 => Node::Multiply(number(a), number(item(value, 2))),
        7 => Node::Divide(number(a), number(item(value, 2))),
        8 => Node::SquareRoot(number(a)),
        9 => Node::Logarithm(number(a)),
        10 => Node::Exponential(number(a)),
        11 => Node::Sigmoid(number(a)),
        12 => Node::Tanh(number(a)),
        13 => Node::Power(number(a), fraction(item(value, 2))),
        14 => Node::Derivative(number(a), number(item(value, 2))),
        15 => Node::Clamp(number(a), number(item(value, 2))),
        16 => Node::GeneralizedDerivative(number(a), number(item(value, 2))),
        _ => panic!("pinned node tag"),
    }
}

fn polarity(value: &Value) -> Polarity {
    match number(value) {
        0 => Polarity::Proposition,
        1 => Polarity::Negation,
        2 => Polarity::Uncertified,
        _ => panic!("pinned polarity tag"),
    }
}

fn question(value: &Value) -> Question {
    let syntax = item(value, 0);
    assert_eq!(number(item(syntax, 0)), 1, "pinned question edition");
    Question {
        nodes: array(item(syntax, 1)).iter().map(node).collect(),
        root: number(item(syntax, 2)),
        inputs: array(item(value, 1))
            .iter()
            .map(|input| Input {
                name: text(item(input, 0)).into(),
                source: bytes(item(input, 1)),
                value: data(item(input, 2)),
            })
            .collect(),
        coordinates: array(item(item(value, 2), 0))
            .iter()
            .map(|coordinate| Coordinate {
                name: text(item(coordinate, 0)).into(),
                lower: fraction(item(coordinate, 1)),
                lower_included: item(coordinate, 2).as_bool().expect("inclusion flag"),
                upper: fraction(item(coordinate, 3)),
                upper_included: item(coordinate, 4).as_bool().expect("inclusion flag"),
            })
            .collect(),
        hypotheses: array(item(item(value, 2), 1))
            .iter()
            .map(|hypothesis| Hypothesis {
                relation: match number(item(hypothesis, 0)) {
                    0 => Relation::Equal,
                    1 => Relation::Less,
                    2 => Relation::AtMost,
                    _ => panic!("pinned relation tag"),
                },
                left: number(item(hypothesis, 1)),
                right: number(item(hypothesis, 2)),
            })
            .collect(),
    }
}

fn predicate(value: &Value) -> Predicate {
    let threshold = item(value, 1);
    match number(item(value, 0)) {
        0 => Predicate::Membership,
        1 => Predicate::AtMost(fraction(threshold)),
        2 => Predicate::Less(fraction(threshold)),
        3 => Predicate::Equal(fraction(threshold)),
        4 => Predicate::AtLeast(fraction(threshold)),
        5 => Predicate::Greater(fraction(threshold)),
        _ => panic!("pinned predicate tag"),
    }
}

fn consumer(value: &Value) -> Consumer {
    match number(value) {
        0 => Consumer::Free,
        1 => Consumer::Value,
        2 => Consumer::Map,
        3 => Consumer::Residual,
        4 => Consumer::Rung,
        5 => Consumer::Fixed,
        6 => Consumer::Local,
        _ => panic!("pinned consumer tag"),
    }
}

fn tests(value: &Value) -> Vec<Test> {
    array(value)
        .iter()
        .map(|test| Test {
            subject: item(test, 0).as_u64(),
            evaluated: enclosure(item(test, 1)),
            result: polarity(item(test, 2)),
        })
        .collect()
}

fn rungs(value: &Value) -> Option<Rungs> {
    if value.is_null() {
        return None;
    }
    Some(Rungs {
        coordinate: number(item(value, 0)),
        grid: array(item(value, 1)).iter().map(fraction).collect(),
        rows: array(item(value, 2))
            .iter()
            .map(|row| Row {
                grid: number(item(row, 0)),
                test: number(item(row, 1)),
                result: polarity(item(row, 2)),
            })
            .collect(),
    })
}

fn fields(row: &Value) -> (Question, Predicate, Option<Polarity>, Consumer, Vec<Test>, Option<Rungs>) {
    let original = field(row, "original_question");
    let declaration = item(original, 3);
    let role = consumer(item(declaration, 3));
    assert_eq!(role, consumer(field(row, "consumer")), "pinned consumer agrees");
    (
        question(original),
        predicate(declaration),
        item(declaration, 2).as_u64().map(|_| polarity(item(declaration, 2))),
        role,
        tests(field(row, "tests")),
        rungs(row.get("rungs").unwrap_or(&Value::Null)),
    )
}

fn has_source_hex(row: &Value) -> bool {
    array(item(field(row, "original_question"), 1))
        .iter()
        .any(|input| item(input, 1).get("source_hex").is_some())
}

pub(super) fn first(row: &Value) -> Fields {
    let (question, predicate, polarity, consumer, tests, rungs) = fields(row);
    let enclosures = if predicate == Predicate::Membership && has_source_hex(row) {
        let value = tests.first().expect("selected source input has one test").evaluated;
        Some((value, value))
    } else {
        None
    };
    Fields {
        question,
        enclosures,
        adjusted: false,
        predicate,
        polarity: polarity.expect("first-edition polarity"),
        consumer,
        tests,
        rungs,
        outcome: match number(field(row, "outcome")) {
            0 => Outcome::Completed,
            1 => Outcome::InvalidInput,
            2 => Outcome::InvalidEvidence,
            3 => Outcome::Unsupported,
            4 => Outcome::TargetNotCertifiable,
            5 => Outcome::Resource,
            6 => Outcome::Interrupted,
            _ => panic!("pinned outcome tag"),
        },
    }
}

pub(super) fn second(row: &Value) -> FieldsV2 {
    let (question, predicate, polarity, consumer, tests, rungs) = fields(row);
    let ending = field(row, "outcome");
    FieldsV2 {
        question,
        enclosures: None,
        adjusted: false,
        predicate,
        polarity,
        consumer,
        tests,
        rungs,
        ending: match number(item(ending, 0)) {
            0 => Ending::Complete,
            1 => Ending::Anchor,
            2 => Ending::Operational(number(item(ending, 1))),
            _ => panic!("pinned ending tag"),
        },
    }
}

/// Claim: Pinned source members retain their first structural result after a typed projection.
/// Failure disproves the agreement with that source row, not the truth of its interval.
/// (´dec:pnmap:golden-inputs´) (´rule:practice:focused-floor´)
/// ´claim:pnmap:mapping-carrier-binding´
/// ´test:crate:typed-binary64-rows-keep-their-first-result´
#[test]
fn typed_binary64_rows_keep_their_first_result() {
    let corpus: Value = serde_json::from_str(include_str!("data/binary64-carriers.json")).expect("pinned JSON");
    let mut accepted = 0;
    for row in array(field(&corpus, "cases")) {
        if !field(row, "refusal").is_null()
            || (number(item(item(field(row, "original_question"), 3), 0)) == 0 && !has_source_hex(row))
            || (row.get("edition").is_none() && number(field(row, "consumer")) == 4)
        {
            continue;
        }
        let result = if row.get("edition").is_some() {
            format!("{:?}", CarrierV2::new(second(row), limits()))
        } else {
            format!("{:?}", Carrier::new(first(row), limits()))
        };
        assert!(result.starts_with("Ok("), "{}: {result}", text(field(row, "case")));
        accepted += 1;
    }
    assert_eq!(accepted, 455, "JSON-complete and source-byte input rows were projected");

    let mut refused = 0;
    let mut hidden = 0;
    let hidden_members = [
        "threshold-adjusted-flag",
        "threshold-enclosure-pair",
        "positive-adjustment",
        "positive-enclosures",
        "positive-threshold-enclosures",
        "positive-threshold-adjustment",
        "positive-within-adjustment-enclosures",
        "positive-within-enclosures-missing-rungs",
        "positive-within-threshold-enclosures-consumer",
        "positive-within-threshold-adjustment-consumer",
        "positive-order-single-question-test",
    ];
    for row in array(field(&corpus, "cases")) {
        let refusal = field(row, "refusal");
        let Some(expected) = refusal.as_str() else { continue };
        if !(expected.starts_with("Structure(") || expected.starts_with("SecondEdition("))
            || (number(item(item(field(row, "original_question"), 3), 0)) == 0 && !has_source_hex(row))
            || (row.get("edition").is_none() && number(field(row, "consumer")) == 4)
        {
            continue;
        }
        let name = text(field(row, "case"));
        if hidden_members.contains(&name) {
            hidden += 1;
            continue;
        }
        let result = if row.get("edition").is_some() {
            format!("{:?}", CarrierV2::new(second(row), limits()))
        } else {
            format!("{:?}", Carrier::new(first(row), limits()))
        };
        let expected = expected
            .split_once('(')
            .expect("source refusal wrapper")
            .1
            .trim_end_matches(')');
        assert_eq!(result, format!("Err({expected})"), "first numerical refusal {name}");
        refused += 1;
    }
    assert_eq!(hidden, 11, "encoded fields are accounted for explicitly");
    assert_eq!(refused, 88, "JSON-complete and source-byte input refusals were projected");
}
