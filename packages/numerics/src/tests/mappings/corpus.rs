//! Typed accessors for the three pinned numerical corpora. (´dec:pnmap:golden-inputs´)

use crate::evidence::{
    binary64::Fraction,
    comparison::{Enclosure, FloorComparisonV2, ResultKind},
    ridge::Wall,
};
use crate::exact::value::Floor;
use nrz_cas::limits::Limits;
use serde_json::Value;

pub(super) fn array(value: &Value) -> &[Value] {
    value.as_array().expect("pinned corpus array")
}

pub(super) fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).expect("pinned corpus field exists")
}

pub(super) fn item(value: &Value, index: usize) -> &Value {
    value.get(index).expect("pinned corpus item exists")
}

pub(super) fn text(value: &Value) -> &str {
    value.as_str().expect("pinned corpus text")
}

pub(super) fn number(value: &Value) -> u64 {
    value.as_u64().expect("pinned corpus unsigned number")
}

pub(super) fn floor(value: &Value) -> Floor {
    match number(item(value, 0)) {
        0 => Floor::RationalThreeThirtySevenths,
        1 => Floor::RidgeImage,
        _ => panic!("pinned floor code"),
    }
}

fn fraction(value: &Value) -> Fraction {
    Fraction::new(
        text(item(value, 0)).into(),
        text(item(value, 1)).into(),
        Limits {
            work: 20_000_000,
            literal_bytes: 4096,
            ..Limits::default()
        },
    )
    .expect("pinned canonical fraction")
}

pub(super) fn comparison(value: &Value) -> FloorComparisonV2 {
    let payload = item(value, 1);
    let result = match number(item(payload, 0)) {
        0 => {
            let enclosure = item(payload, 3);
            ResultKind::Evaluated {
                reduction: number(item(payload, 1)),
                predicate: number(item(payload, 2)),
                enclosure: Enclosure {
                    lower: fraction(item(enclosure, 0)),
                    lower_included: item(enclosure, 1).as_bool().expect("inclusion flag"),
                    upper: fraction(item(enclosure, 2)),
                    upper_included: item(enclosure, 3).as_bool().expect("inclusion flag"),
                },
                threshold: fraction(item(payload, 4)),
                relation: number(item(payload, 5)),
                verdict: number(item(payload, 6)),
            }
        }
        1 => ResultKind::Exact {
            left: fraction(item(payload, 1)),
            predicate: number(item(payload, 2)),
            right: fraction(item(payload, 3)),
            relation: number(item(payload, 4)),
            verdict: number(item(payload, 5)),
        },
        2 => ResultKind::Operational {
            cause: number(item(payload, 1)),
        },
        _ => panic!("pinned comparison result code"),
    };
    FloorComparisonV2 { result }
}

pub(super) fn wall(value: &Value) -> Wall {
    match number(item(value, 0)) {
        0 => Wall::Rational(text(item(item(value, 1), 0)).into()),
        1 => Wall::DefiningRidge(super::ridge_evidence().input.definition),
        _ => panic!("pinned wall code"),
    }
}
