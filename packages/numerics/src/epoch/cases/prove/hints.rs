//! The search for a first point, on the machines that make it (´alg:pnwidth:point´), (´req:pninside:hint´). The columns of a
//! map are those of the table of the proofs.
use super::*;
use crate::epoch::arithmetic::producer::Number;
use base::power;
use evaluate::hint::{convert, freeze, powers, search, update};

/// Claim: The first 53 bits are cut before a root or a product (´alg:pnwidth:convert´), (´alg:pnwidth:hint´).
/// Evidence: The neighbour of `LateBits` differs in the first three roots, and Deep loses half a step.
/// ´test:unit:hint-cuts´
#[test]
fn hint_cuts() -> Result<(), Fault> {
    let a = &mut opened(Evaluate, ROOM, ROOM);
    let largest = shift(&power(1024), -1);
    let long = power(2000);
    #[rustfmt::skip]
    let inputs=[
        ("Zero","0".into(),Some(0.0)),
        ("Tenth","1/10".into(),Some(7_205_759_403_792_793./72_057_594_037_927_936.)),
        ("Deep",format!("3/{}",power(1075)),Some(f64::from_bits(1))),
        ("Deep",format!("1/{}",power(1074)),Some(f64::from_bits(1))),
        ("Low",format!("1/{}",power(1075)),None),
        ("High",power(1024),None),
        ("Top",base::doubled("9007199254740991",971),Some(f64::MAX)),
        ("Top",largest,Some(f64::MAX)),
        ("LongParts",format!("{}/{}",shift(&long,1),shift(&long,-1)),Some(1.0)),
    ];
    for (name, input, want) in inputs {
        let x = Number::paid(&input, a)?;
        assert_eq!(convert(a, &x)?.map(f64::to_bits), want.map(f64::to_bits), "{name}");
    }
    let d = 9_007_199_254_740_992_f64;
    #[rustfmt::skip]
    let table=[
        ("AtOne",1.,1.,[8_085_627_436_346_142.,8_533_982_506_354_831.,8_767_398_751_694_364.,8_886_490_167_792_827.]),
        ("LateBits",5./128.,5_542_891_849_071_379./72_057_594_037_927_936.,[8_676_034_519_549_061.,8_840_066_270_033_807.,8_923_241_469_292_955.,8_965_122_080_155_374.]),
    ];
    for (name, x, r, want) in table {
        assert_eq!(powers(a, x, r)?.map(f64::to_bits), want.map(|y| (y / d).to_bits()), "{name}");
    }
    Ok(())
}

/// One Opinion of A on B beside the Registrations, and one more of B on A.
const OUT: &str = "aa, ab 1 1, bb";
const BOTH: &str = "aa, ab 1 1, ba 1 1, bb";

/// Claim: Everybody moves from the same old point, and no order of the persons enters a sum (´alg:pnwidth:passes´).
/// Evidence: In Together a person who moves before the other changes the other’s place. Only Kept has a coordinate below the
/// wall, only Retain somebody who emits nothing. The orders of a sum differ by one step in `SmallFirst`.
/// ´test:unit:hint-update´
#[test]
fn hint_update() -> Result<(), Fault> {
    let a = &mut opened(Evaluate, ROOM, ROOM);
    // The map, the old point and the new one.
    #[rustfmt::skip]
    let cases: [(&str, [&str; 8], &str, &[f64]); 5] = [
        ("Together", [BOTH, "1", "3 1", "2 2", "1 1", "1/2", "0 2, 0 2", "0"], "1 1",
            &[1.116_009_873_325_296_8, 0.883_990_126_674_703_1]),
        ("Kept", [OUT, "1", "1/5 1/20", "2 1", "1 37/60", "3/37", "0 2, 0 2", "0"], "1/10 29/400",
            &[0.1, 0.072_734_837_019_406_38]),
        ("Retain", [BOTH, "1", "3 1", "2 2", "1 0", "1/2", "0 2, 0 2", "0"], "1 1", &[1.5, 0.777_451_492_806_030_2]),
        ("SmallFirst", ["aa, ba 1 1, bb, ca 1 1, cc", "1", "1 1 1@52", "1 2 2", "1 1 1", "1/2", "0 2, 0 2, 0 2", "0"], "1 1/2 1@53",
            &[5_268_713_754_886_782. / 9_007_199_254_740_992., 0.5, 1. / 9_007_199_254_740_992.]),
        ("Clipped", ["aa, bb", "1", "3 1", "1 2", "1 1", "1/2", "0 2, 1 2", "0"], "1 1", &[2., 1.]),
    ];
    for (name, columns, old, want) in cases {
        let mut point = vec![];
        for x in points(old) {
            let x = Number::paid(&x.0, a)?;
            point.push(convert(a, &x)?.unwrap());
        }
        let (hops, off) = match name {
            "SmallFirst" => ("One", 0.),
            "Clipped" => ("Search", 0.),
            _ => ("Search", 1e-12),
        };
        let new = with_map!(@row forward, hops, &columns, &Number::ONE, |map, hulls, _q| {
            let (frozen, _) = freeze(a, &map, &hulls)?.unwrap();
            update(a, &frozen, &point)?
        });
        assert_eq!(new.len(), want.len());
        for (x, y) in new.iter().zip(want) {
            assert!((x - y).abs() <= off, "{name} {x}");
        }
    }
    Ok(())
}

/// Claim: Four rounds at the selected strength give the point, on the grid and in the hull, and one image proves it
/// (´alg:pnwidth:point´), (´alg:pnwidth:proof´).
/// Evidence: Three, four and five rounds differ in Five on the grid and in Door before it. Outside has a coordinate beyond
/// binary64. `OtherUnit` is Door in halves of the unit. The proof hides a search that nobody uses, because corrections reach
/// the same standing. But they move the point, so the accepted one is that of the search only if its image sufficed.
/// ´test:unit:hint-search´
#[test]
fn hint_search() -> Result<(), Fault> {
    let outside: &str = &format!("aa, ab 1 1/{}, bb", power(1075));
    // The strength, the map, the point, that of every other machine and B before the grid in steps of 2⁻³².
    #[rustfmt::skip]
    let cases = [
        ("Door", "1", [OUT, "1", "3 1/2", "2 1", "1 1", "1/2", "3/2, 1/2 3/2", "3/4"],
            "3/2 4232708140@32", "3/2 1", Some(4_232_708_140.17)),
        ("OtherUnit", "1", [OUT, "2", "6 1", "2 1", "1 1", "1/2", "3/2, 1/2 3/2", "3/4"],
            "3/2 4232708140@32", "3/2 1", Some(4_232_708_140.17)),
        ("Middle", "2/3", [OUT, "1", "2 4/5", "2 1", "1 1", "3/37", "1, 4/5 1", "4190303341@32"],
            "1 3855831836@32", "1 3865470566@32", Some(3_855_831_835.87)),
        ("Five", "2/3", ["aa, ab 1 4/625, bb", "1", "3 3/5", "2 1", "1 1", "3/37", "3/2, 3/5 3/2", "0"],
            "3/2 3027187782@32", "3/2 4509715661@32", None),
        ("Outside", "1", [outside, "1", "3 1/2", "2 1", "1 1", "1/2", "3/2, 1/2 3/2", "0"], "3/2 1", "3/2 1", None),
        ("Project", "1", [OUT, "1", "1/5 1/20", "2 1", "1 37/60", "3/37", "1/10, 1/20 1/10", "0"],
            "1/10 312393746@32", "1/10 322122547@32", None),
        ("Ties", "1", ["aa, bb, cc", "1", "3@33 5@33 3@32", "1 1 1", "1 1 1", "1/2", "0 1, 0 1, 0 1", "0"],
            "2@32 2@32 3@32", "1/2 1/2 1/2", None),
    ];
    for (name, strength, columns, want, elsewhere, before) in cases {
        let a = &mut opened(Evaluate, ROOM, ROOM);
        let strength = Number::paid(strength, a)?;
        with_map!(@row forward, "Search", &columns, &strength, |map, hulls, q| {
            let ask = |work| {
                let mut a = opened(Evaluate, ROOM, work);
                let result = search(&mut a, &map, &hulls);
                trial::closed(Evaluate, a, result)
            };
            let whole = ask(ROOM);
            assert_eq!(whole.result, Ok(points(want)), "{name}");
            assert_eq!(forward::middle(a, 32, &hulls, &hulls)?, points(elsewhere), "{name} without a search");
            if let Some(steps) = before {
                let (frozen, mut point) = freeze(a, &map, &hulls)?.unwrap();
                for _ in 0..4 {
                    point = update(a, &frozen, &point)?;
                }
                assert!((point[1] * 4_294_967_296. - steps).abs() <= 0.01, "{name} before the grid");
                assert_eq!(forward::propose(a, &map, &hulls, &q)?.point, Some(points(want)), "OneImage at {name}");
            }
            if name == "Door" {
                let work = charged(&whole.receipt).work;
                assert_eq!(ask(work).result, whole.result);
                for left in [work - 1, work / 2] {
                    let Reply { result, receipt } = ask(left);
                    let fault = result.unwrap_err();
                    assert!([ACCOUNT, AT].contains(&fault.place), "{fault:?}");
                    assert_eq!(fault, short(&receipt, left, fence::requested(&fault), fault.place), "NoDebit");
                }
            }
        });
    }
    Ok(())
}
