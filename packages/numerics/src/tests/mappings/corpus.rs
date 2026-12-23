//! Typed accessors for the three pinned numerical corpora. (´dec:pnmap:golden-inputs´)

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
