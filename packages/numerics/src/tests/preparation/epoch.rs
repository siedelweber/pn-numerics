//! Independent controls for the three selected epoch operand helpers.
//! (´tab:pnprep:projected-tests´)

use crate::preparation::epoch::{self, Error};
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};

/// Claim: Exact clipping, integer roots and reduction-dependent wall admission retain their endpoint, domain and budget distinctions.
/// ´claim:pnprep:epoch-operand-helpers´
/// ´test:crate:epoch-operand-helpers´
#[test]
fn epoch_operand_helpers() {
    let mut budget = Budget::new(Limits::default()).unwrap();
    for (input, expected) in [
        ("-2", "-1"),
        ("-1", "-1"),
        ("-1/3", "-1/3"),
        ("0", "0"),
        ("1/3", "1/3"),
        ("1", "1"),
        ("2", "1"),
    ] {
        let value = Rational::parse(input, &mut budget).unwrap();
        assert_eq!(epoch::cells::clip(&value, &mut budget).unwrap(), expected);
    }
    for (input, expected) in [
        ("0", Some("0")),
        ("1", Some("1")),
        ("2", None),
        ("4", Some("2")),
        ("9", Some("3")),
        ("16", Some("4")),
        ("25", Some("5")),
        ("144", Some("12")),
        ("145", None),
        ("998001", Some("999")),
        ("1000000", Some("1000")),
    ] {
        let root = epoch::coefficients::integer_root(input, &mut budget).unwrap();
        assert_eq!(
            root.map(|r| r.exact_string(&mut budget).unwrap()),
            expected.map(str::to_owned)
        );
    }
    let mut policy = super::procedure().enclosure.unwrap();
    policy.refinement.reduction_ceiling = 3;
    assert_eq!(epoch::wall::check_wall_range("1/6", Some(&policy), Limits::default()), Ok(()));
    assert_eq!(
        epoch::wall::check_wall_range("1/7", Some(&policy), Limits::default()),
        Err(Error::WallRange)
    );
    assert_eq!(epoch::wall::check_wall_range("-1", None, Limits::default()), Ok(()));
    for shift in [0, 1, 64] {
        policy.refinement.reduction_ceiling = shift;
        assert_eq!(
            epoch::wall::check_wall_range("1", Some(&policy), Limits::default()),
            Err(Error::WallRange)
        );
    }
    policy.refinement.reduction_ceiling = 3;
    let zero = Limits {
        arithmetic_steps: 0,
        ..Limits::default()
    };
    assert!(matches!(
        epoch::wall::check_wall_range("1/6", Some(&policy), zero.clone()),
        Err(Error::Arithmetic(_))
    ));
    let mut exhausted = Budget::new(zero.clone()).unwrap();
    let one = Rational::from_ratio(1, 1, &mut budget).unwrap();
    assert!(matches!(epoch::cells::clip(&one, &mut exhausted), Err(Error::Arithmetic(_))));
    let mut exhausted = Budget::new(zero).unwrap();
    assert!(matches!(
        epoch::coefficients::integer_root("4", &mut exhausted),
        Err(Error::Arithmetic(_))
    ));
}
