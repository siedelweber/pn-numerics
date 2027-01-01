//! Hand operands for (´ex:pncase:empty´), independent of both routes.

use super::values::*;
use Relation::{GreaterEqual as Ge, LessEqual as Le};

pub(crate) fn key(tag: u8, name: &str) -> Key {
    Key {
        tag,
        bytes: name.as_bytes().to_vec(),
    }
}
pub(crate) fn fraction(n: &str) -> Fraction {
    Fraction(n.into())
}
pub(crate) fn value(quantity: Quantity, n: &str, b: &Key, v: &Key) -> Value {
    Value {
        quantity,
        number: fraction(n),
        boundary: b.clone(),
        vintage: v.clone(),
    }
}
pub(crate) fn ratio(n: &str, b: &Key) -> Value {
    value(Quantity::Ratio, n, b, b)
}
/// 2ⁿ in decimal digits.
pub(crate) fn power(n: u32) -> String {
    multiple(1, n)
}
/// k times 2ⁿ in decimal digits.
pub(crate) fn multiple(k: u8, n: u32) -> String {
    doubled(&k.to_string(), n)
}
/// A whole number times 2ⁿ in decimal digits, doubled by hand and not by a program under test.
pub(crate) fn doubled(number: &str, n: u32) -> String {
    let mut digits: Vec<_> = number.bytes().rev().map(|digit| digit - b'0').collect();
    for _ in 0..n {
        let mut carry = 0;
        for digit in &mut digits {
            let twice = 2 * *digit + carry;
            *digit = twice % 10;
            carry = twice / 10;
        }
        if carry > 0 {
            digits.push(carry);
        }
    }
    digits.iter().rev().map(|digit| char::from(b'0' + digit)).collect()
}
/// A positive whole number over 2ⁿ in lowest terms, halved by hand for the same reason.
pub(crate) fn halved(number: &str, mut n: u32) -> String {
    let mut digits: Vec<_> = number.bytes().map(|digit| digit - b'0').collect();
    while n > 0 && digits.last().is_some_and(|digit| digit.is_multiple_of(2)) {
        let mut rest = 0;
        for digit in &mut digits {
            let ten = 10 * rest + *digit;
            *digit = ten / 2;
            rest = ten % 2;
        }
        n -= 1;
    }
    let digits: String = digits.iter().map(|digit| char::from(b'0' + digit)).collect();
    format!("{}/{}", digits.trim_start_matches('0'), power(n))
}
fn rule(name: &str, relation: Relation) -> Rule {
    Rule {
        name: key(7, name),
        relation,
    }
}

/// Declares a grid beside the unchanged common fields and lends it for a further change (´alg:pnwidth:declare´).
pub(crate) fn with_grid(r: &mut Representation) -> &mut Grid {
    let mut quantum = r.limit.clone();
    quantum.number = fraction("1/100");
    r.delivery = Delivery::Grid(Box::new(Grid {
        origin: r.limit.clone(),
        quantum,
        selection: key(7, "nearest"),
        tie: key(7, "wall-then-lower"),
    }));
    let Delivery::Grid(grid) = &mut r.delivery else {
        panic!("expected the grid just declared")
    };
    grid
}

pub(crate) fn empty_causes() -> Causes {
    let t = key(0, "0");
    let s = key(0, "1");
    let unit = key(7, "U");
    let q = |x: &str| ratio(x, &t);
    let price = |x: &str, b: &Key| value(Quantity::AmountPerAct(unit.clone()), x, b, b);
    let representation = |b: &Key| Representation {
        delivery: Delivery::Exact,
        boundary: b.clone(),
        unit: unit.clone(),
        metric: Metric::Price,
        limit: price("0", b),
        relation: Le,
    };
    Causes {
        entering: Entering {
            prior: vec![],
            current: vec![],
            prior_amounts: vec![],
            gross: vec![],
            persistent_settlements: vec![],
            new_settlements: vec![],
        },
        frame: Frame {
            overrides: vec![],
            anchors: vec![],
            math: key(7, "FirstMath"),
            form: key(7, "FirstRecord"),
            current: t.clone(),
            successor: s.clone(),
            interpretation: key(7, "I"),
            unit: unit.clone(),
            granularity: Granularity::Rational,
        },
        present: Present {
            boundary: t.clone(),
            numeraire: price("1", &t),
            wall: q("3/37"),
            policy: q("1/2"),
            capacity: value(Quantity::Count, "4", &t, &t),
            price: PriceForm::Supplied(price("3/37", &t)),
            representation: representation(&t),
        },
        controller: Controller {
            law: key(7, "InterimWall"),
            floor: q("3/37"),
            full_strength: q("1"),
            deadband: q("1/20"),
            absolute_cap: q("1/100"),
            relative_cap: q("1/10"),
            rules: vec![
                rule("deadband", Le),
                rule("absolute-cap", Le),
                rule("relative-cap", Le),
                rule("floor", Ge),
                rule("policy", Le),
            ],
            next_boundary: s.clone(),
            next_numeraire: price("1", &s),
            next_representation: representation(&s),
            next_policy: NextPolicy::Carry,
        },
        standing_rules: profile(&t),
    }
}

fn profile(t: &Key) -> StandingRules {
    let one = ratio("1", t);
    let families = vec![key(7, "Registration"), key(7, "Opinion")];
    let coordinates = ["polarity", "reaction"]
        .map(|name| Coordinate {
            family: key(7, "Opinion"),
            name: key(7, name),
            lower: ratio("-1", t),
            upper: one.clone(),
        })
        .to_vec();
    let masses = families
        .iter()
        .map(|family| Mass {
            family: family.clone(),
            domain: key(5, "X"),
            value: one.clone(),
        })
        .collect();
    StandingRules {
        identity: key(7, "P"),
        families,
        coordinates,
        masses,
        weights: vec![Named {
            name: key(5, "X"),
            value: one.clone(),
        }],
        self_base: one.clone(),
        activation: key(7, "ClampedModel"),
        parameters: vec![Named {
            name: key(7, "e"),
            value: ratio("1/400", t),
        }],
        gain: key(7, "WallGain"),
        cap_lemma: key(7, "ReferenceCap"),
        depth: value(Quantity::Count, "4", t, t),
        depth_masses: vec![ratio("1/2", t), ratio("1/4", t), ratio("1/8", t), ratio("1/8", t)],
        hop_shape: vec![one.clone(), ratio("1/2", t), ratio("1/4", t), ratio("1/8", t)],
        rungs: vec![one, ratio("0", t)],
        margin: ratio("5/4", t),
        thresholds: vec![rule("fence", Le), rule("safety", Ge), rule("door", Ge)],
    }
}

pub(crate) fn empty_record(c: &Causes) -> Record {
    let t = &c.frame.current;
    Record {
        form: key(7, "FirstRecord"),
        math: key(7, "FirstMath"),
        causes: crate::epoch::values::Claimed(c.clone()),
        attempts: vec![Attempt {
            rung: ratio("1", t),
            support: Support::Range(Box::new(RangeSupport {
                quantity: Quantity::Ratio,
                boundary: t.clone(),
                vintage: t.clone(),
                lower: fraction("0"),
                upper: fraction("0"),
            })),
        }],
        image: Image::Unique,
        aids: Aids(None),
    }
}
