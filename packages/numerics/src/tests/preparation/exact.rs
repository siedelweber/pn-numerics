//! Projected exact-value controls from the selected records numerical tests.
//! (´tab:pnprep:test-source´) (´tab:pnprep:projected-tests´)

use crate::exact::value::{Floor, FloorComparison, NumericContext, NumericError};
use nrz_accuracy::Limits as ComparisonLimits;
use nrz_cas::limits::Limits as ExactLimits;

/// Claim: Exact decimal, dyadic and fractional literals retain source and canonical value, while malformed input and a measured exact-work boundary refuse.
/// ´claim:pnprep:exact-literal-projection´
/// Source projection: `packages/records/src/numerics.rs` at 62a35947, `literal_admission`; packages/records/tests/public/numerics.rs, `literal_displays`.
/// ´test:crate:exact-literal-projection´
#[test]
fn exact_literal_projection() {
    let mut c = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(10, 10)).unwrap();
    for (source, canonical) in [("1.25", "5/4"), ("0.125", "1/8"), ("1/3", "1/3")] {
        let literal = c.literal(source).unwrap();
        assert_eq!((literal.source(), literal.exact()), (source, canonical));
        assert_eq!(c.computed(&literal).unwrap().exact(), canonical);
    }
    assert!(c.literal("NaN").is_err());
    let mut measured = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(0, 0)).unwrap();
    measured.literal("1/3").unwrap();
    let steps = measured.budget.usage().arithmetic_steps;
    assert!(steps > 0);
    let mut below = NumericContext::new(
        ExactLimits {
            arithmetic_steps: steps - 1,
            ..ExactLimits::default()
        },
        ComparisonLimits::new(0, 0),
    )
    .unwrap();
    assert!(matches!(below.literal("1/3"), Err(NumericError::Backend(_))));
    let mut exact = NumericContext::new(
        ExactLimits {
            arithmetic_steps: steps,
            ..ExactLimits::default()
        },
        ComparisonLimits::new(0, 0),
    )
    .unwrap();
    assert_eq!(exact.literal("1/3").unwrap().exact(), "1/3");
    let mut display = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(0, 0)).unwrap();
    for (source, expected) in [("1/3", "0.3333333333333333"), ("3/2", "1.5000000000000000")] {
        let literal = display.literal(source).unwrap();
        let value = display.computed(&literal).unwrap();
        assert_eq!(display.display(&value, 16).unwrap().text(), expected);
        assert_eq!(value.exact(), source);
    }
}

/// Claim: Frame integers retain independently specified unsigned totals and denominator one; an exact measured arithmetic boundary refuses at N minus one.
/// ´claim:pnprep:frame-document-exact-input´
/// Source projection: `packages/records/src/numerics.rs` at 62a35947, ´´claim:identity:frame-document-exact-input´´ and ´´test:unit:frame-document-exact-input´´.
/// ´test:crate:frame-document-exact-input´
#[test]
fn frame_document_exact_input() {
    let cases = [
        ([0; 32], "0"),
        (
            {
                let mut bytes = [0; 32];
                bytes[30] = 1;
                bytes[31] = 0;
                bytes
            },
            "256",
        ),
        (
            {
                let mut bytes = [0; 32];
                bytes[23] = 1;
                bytes
            },
            "18446744073709551616",
        ),
        (
            {
                let mut bytes = [0; 32];
                bytes[15] = 1;
                bytes[31] = 1;
                bytes
            },
            "340282366920938463463374607431768211457",
        ),
        (
            [255; 32],
            "115792089237316195423570985008687907853269984665640564039457584007913129639935",
        ),
    ];
    for (bytes, expected) in cases {
        let mut context = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(0, 0)).unwrap();
        let computed = context.frame_integer(&bytes).unwrap();
        assert_eq!(computed.exact(), expected);
        assert!(computed.exact.value.is_integer());
        let steps = context.budget.usage().arithmetic_steps;
        assert!(steps > 0);
        let mut below = NumericContext::new(
            ExactLimits {
                arithmetic_steps: steps - 1,
                ..ExactLimits::default()
            },
            ComparisonLimits::new(0, 0),
        )
        .unwrap();
        assert!(matches!(below.frame_integer(&bytes), Err(NumericError::Backend(_))));
        let mut equal = NumericContext::new(
            ExactLimits {
                arithmetic_steps: steps,
                ..ExactLimits::default()
            },
            ComparisonLimits::new(0, 0),
        )
        .unwrap();
        assert_eq!(equal.frame_integer(&bytes).unwrap().exact(), expected);
        assert!(matches!(equal.frame_integer(&bytes), Err(NumericError::Backend(_))));
    }
}

/// Claim: Exact neighboring walls retain distinct floor decisions despite equal display text, while the same comparison ledger exhausts and ridge without evidence remains indecisive.
/// ´claim:pnprep:floor-comparison-scope´
/// Source projection: `packages/records/tests/public/numerics.rs` at 62a35947, ´´claim:numerics:boundary-comparisons-remain-sound-or-indecisive´´ and ´´test:integration:floor-decisions´´.
/// ´test:crate:floor-comparison-scope´
#[test]
fn floor_comparison_scope() {
    let mut c = NumericContext::new(ExactLimits::default(), ComparisonLimits::new(4, 4)).unwrap();
    for (text, expected) in [
        ("2999999999999999999/37000000000000000000", FloorComparison::Below),
        ("3/37", FloorComparison::Equal),
        ("3000000000000000001/37000000000000000000", FloorComparison::Above),
    ] {
        let literal = c.literal(text).unwrap();
        let wall = c.computed(&literal).unwrap();
        assert_eq!(c.compare_floor(&wall, Floor::RationalThreeThirtySevenths), Ok(expected));
        assert_eq!(c.display(&wall, 2).unwrap().text(), "0.08");
    }
    let literal = c.literal("3/37").unwrap();
    let wall = c.computed(&literal).unwrap();
    assert_eq!(c.compare_floor(&wall, Floor::RidgeImage), Ok(FloorComparison::Indecisive));
    assert_eq!(
        c.compare_floor(&wall, Floor::RationalThreeThirtySevenths),
        Ok(FloorComparison::Indecisive)
    );
}
