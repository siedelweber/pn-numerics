//! Significant digits for the trial (´verif:pnwidth:digits´), (´verif:pnwidth:digit-limits´).
use super::super::arithmetic::questions::gain::{OPENING, ROOM};
use super::super::arithmetic::{producer, verifier};
use super::super::leaves::place;
use super::*;
use Call::{Add, Divide, Enclose, Multiply, Square};
use Operation::{Check, Evaluate};
use base::{doubled, power};
use fence::{charged, opened, requested, short, too_large};
use trial::{closed, interval};

const AT: Place = place(Projection::Epoch, "Epoch.trial");
const X: &str = "9/8 11/8";
const Y: &str = "5/4 7/4";

#[derive(Clone, Copy)]
enum Call<'a> {
    Enclose(&'a str),
    Add(&'a [&'a str]),
    Multiply(&'a str, &'a str),
    Square(&'a str),
    Divide(&'a str, &'a str),
}

// Only the two private types and the imports differ. Each route keeps its own `Digits` until the answer, so `Square`
// hands on the very pair that was returned. The exact inputs are paid on a separate account.
fn ask(half: Operation, b: u32, call: &Call<'_>, work: u64) -> Reply<Result<Pair, Fault>> {
    let mut a = opened(half, ROOM - OPENING.storage, work);
    macro_rules! enter {
        ($route:path, $numbers:path) => {{
            use $numbers as numbers;
            use $route as route;
            let mut powers = route::Powers::new(16);
            let mut other = opened(half, ROOM - OPENING.storage, ROOM - OPENING.work);
            let mut enclose = |s| {
                let Pair { lower, upper } = interval(s);
                let low = numbers::Number::paid(&lower.0, &mut other).unwrap();
                let high = numbers::Number::paid(&upper.0, &mut other).unwrap();
                route::enclose(&mut a, &mut powers, b, (&low, &high))
            };
            match *call {
                Enclose(s) => enclose(s),
                Add(list) => {
                    let terms: Vec<_> = list.iter().map(|s| enclose(s).unwrap()).collect();
                    route::sum(&mut a, &mut powers, b, &terms.iter().collect::<Vec<_>>())
                }
                Square(s) => {
                    let p = enclose(s).unwrap();
                    route::product(&mut a, &mut powers, b, &p, &p)
                }
                Multiply(x, y) | Divide(x, y) => {
                    let (left, right) = (enclose(x).unwrap(), enclose(y).unwrap());
                    let op = if matches!(call, Multiply(..)) {
                        route::product
                    } else {
                        route::quotient
                    };
                    op(&mut a, &mut powers, b, &left, &right)
                }
            }
            .map(route::Digits::into_pair)
        }};
    }
    let result = match half {
        Evaluate => enter!(evaluate::digits, producer),
        Check => enter!(check::probe, verifier),
    };
    closed(half, a, result)
}

fn row(runs: &mut Runs, half: Operation, name: &str, b: u32, call: Call<'_>, want: &str) {
    runs.row(&format!("{name} {b} {half:?}"), || {
        let reply = ask(half, b, &call, ROOM - OPENING.work);
        if want == "size" {
            assert_eq!(reply.result, Err(too_large(&reply.receipt, AT)));
        } else {
            assert_eq!(reply.result.unwrap(), interval(want));
        }
    });
}

/// Claim: Both routes round outward once at the scale of each end and keep all significant digits
/// (´def:pnwidth:digits´), (´alg:pnwidth:combine´), (´conv:pnwidth:digits´).
/// Evidence: Exact neighbours, separated scales and the first excess on either side expose a common grid,
/// rounding inside a sum and saturation. Each quotient pays its own bill exactly, then lacks one work unit.
/// ´claim:pnwidth:digit-rows´
/// ´test:unit:digit-rows´
#[test]
fn digit_rows() {
    let [top, _, neighbour, _] = &*BOUNDARY;
    let tiny = &format!("1/{top}");
    let below = &format!("1/{}", shift(top, 1));
    // 1/(2⁴⁰⁹⁵+2⁴⁰⁰⁰). Its denominator has the short odd part 2⁹⁵+1. With a long one a route that scales the end is
    // refused on the way, even if it takes a wrong scale.
    let under = &format!("1/{}", doubled(&shift(&power(95), 1), 4000));
    let near = &format!("{}/{}", shift(&power(1024), -1), power(1024));
    let far = &format!("1/{}", power(128));
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        for (name, call, want) in [
            ("Zero", Enclose("0"), "0"),
            ("Smallest", Enclose(tiny), tiny.as_str()),
            ("Third", Enclose("1/3"), "5/16 11/32"),
            ("AroundOne", Enclose("31/32 33/32"), "15/16 9/8"),
            ("Carry", Enclose("63/32"), "15/8 2"),
            ("BelowOne", Enclose(near), "15/16 1"),
            ("EmptySum", Add(&[]), "0"),
            ("SmallTermsLast", Add(&["1", "1/16", "1/16"]), "9/8"),
            ("SmallTermsFirst", Add(&["1/16", "1/16", "1"]), "9/8"),
            ("DistantDigit", Add(&["1", far]), "1 9/8"),
            ("Sum", Add(&[X, Y]), "9/4 13/4"),
            ("SumInTwoScales", Add(&[X, Y, "0 1"]), "9/4 9/2"),
            ("Product", Multiply(X, Y), "11/8 5/2"),
            ("ProductInTwoScales", Multiply(X, "3/2"), "13/8 9/4"),
            ("ZeroFactor", Multiply("0 9/8", "3/2"), "0 7/4"),
            ("CarrySquared", Square("63/32"), "7/2 4"),
            ("Quotient", Divide(X, Y), "5/8 9/8"),
            ("QuotientInTwoScales", Divide(Y, "11/8 3/2"), "13/16 11/8"),
            ("ZeroDividend", Divide("0 9/8", "3/2"), "0 3/4"),
        ] {
            row(&mut runs, half, name, 4, call, want);
        }
        // Literal numerators bracketing one third, with denominators 2ᵇ and 2ᵇ⁺¹.
        for (b, low, high) in [
            (4, "5", "11"),
            (32, "1431655765", "2863311531"),
            (48, "93824992236885", "187649984473771"),
            (80, "402975273204876391568725", "805950546409752783137451"),
            (
                144,
                "7433581732843541047178572757549453835326805",
                "14867163465687082094357145515098907670653611",
            ),
        ] {
            let at = |i| format!("{}/{}", shift(&power(b - i), 1), power(b - i));
            let (mid, step, two) = (at(0), at(1), at(2));
            let three = format!("{}/{}", shift(&power(b - 1), 3), power(b - 1));
            let third = format!("{low}/{} {high}/{}", power(b), power(b + 1));
            let cell = format!("1 {step}");
            row(&mut runs, half, "HalfStep", b, Enclose(&mid), &cell);
            row(&mut runs, half, "One", b, Enclose("1"), "1");
            row(&mut runs, half, "OneAndAStep", b, Enclose(&step), &step);
            row(&mut runs, half, "LastBit", b, Add(&["1", tiny]), &cell);
            row(&mut runs, half, "Top", b, Multiply(top, "1"), top);
            let square = format!("{two} {three}");
            row(&mut runs, half, "StepSquared", b, Multiply(&step, &step), &square);
            row(&mut runs, half, "OneByThree", b, Divide("1", "3"), &third);
            row(&mut runs, half, "ProductTooLarge", b, Multiply(top, "2"), "size");
            row(&mut runs, half, "QuotientTooSmall", b, Divide(tiny, "2"), "size");
            row(&mut runs, half, "SumTooLong", b, Add(&["2", tiny]), "size");
            row(&mut runs, half, "NeighbourTooLarge", b, Enclose(neighbour), "size");
            row(&mut runs, half, "EndTooSmall", b, Enclose(below), "size");
        }
        for (name, call) in [
            ("OnlyProductTooLarge", Multiply(&format!("1 {top}"), "2")),
            ("OnlyQuotientTooSmall", Divide(&format!("{tiny} 1"), "2")),
            ("OnlyLowerTooSmall", Enclose(&format!("{below} 1"))),
            ("OnlyUpperTooSmall", Enclose(&format!("0 {under}"))),
        ] {
            row(&mut runs, half, name, 4, call, "size");
        }
        // Both operands cost the same in every run. So what is taken from the whole work is missing in the quotient.
        let divide = |work| ask(half, 4, &Divide(X, Y), work);
        let whole = || charged(&divide(ROOM - OPENING.work).receipt).work;
        runs.row(&format!("ExactWork {half:?}"), || {
            let work = whole();
            let Reply { result, receipt } = divide(work);
            assert_eq!(result.unwrap(), interval("5/8 9/8"));
            assert_eq!(charged(&receipt).work, work);
        });
        runs.row(&format!("LastTest {half:?}"), || {
            let left = whole() - 1;
            let Reply { result, receipt } = divide(left);
            let fault = result.unwrap_err();
            assert_eq!(fault, short(&receipt, left, requested(&fault), AT));
        });
    }
    runs.finish();
}
