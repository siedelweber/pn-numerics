//! The first power, its roots and the scores that take them (´verif:pnwidth:first-power´), (´verif:pnwidth:roots´).
use super::super::whole::op;
use super::super::wire;
use super::*;

#[derive(Clone, Copy)]
enum Question<'a> {
    /// Standing and strength.
    First(&'a str, &'a str),
    /// Both ends as in every table, and the strength.
    Raise(&'a str, &'a str),
    Join(&'a Pair, &'a Pair),
    Next(&'a Pair),
}
use self::Question::{First, Join, Next, Raise};

fn ask_power(half: Operation, question: Question<'_>, g: u32, work: u64) -> Reply<Result<Option<Pair>, Fault>> {
    let mut a = opened(half, SPACE, work);
    macro_rules! enter {
        ($route:path, $numbers:path) => {{
            use $numbers as numbers;
            use $route as route;
            let read = |text| numbers::Number::paid(text, &mut opened(half, SPACE, WORK)).unwrap();
            match question {
                First(s, strength) => route::first(&mut a, &read(s), &read(strength), g),
                Raise(ends, strength) => route::raise(&mut a, &interval(ends), &read(strength), g),
                Join(low, high) => route::join(&mut a, low, high, g),
                Next(pair) => route::next(&mut a, g, pair),
            }
        }};
    }
    let result = match half {
        Evaluate => enter!(forward, producer),
        Check => enter!(check::probe, verifier),
    };
    closed(half, a, result)
}

fn answer(half: Operation, question: Question<'_>, g: u32) -> Option<Pair> {
    ask_power(half, question, g, WORK).result.unwrap()
}

/// Whole steps of 1/2^(g+2), at most four apart, with k and k+n between them.
fn holds(pair: &Pair, g: u32, k: &str, n: &str) {
    let [low, high] = [&pair.lower, &pair.upper].map(|end| op(&end.0, '*', &power(g + 2)));
    assert!(!low.contains('/') && !high.contains('/'), "{pair:?}");
    ascending(&[&low, k, &op(k, '+', n), &high, &op(&low, '+', "4")]);
}

/// The place of a stop on less work than the question needs, and what was spent before it.
fn cut(half: Operation, question: Question<'_>, g: u32, work: u64) -> (Place, u64) {
    let Reply { result, receipt } = ask_power(half, question, g, work);
    let fault = result.unwrap_err();
    assert!([ACCOUNT, AT, EXPRESSION].contains(&fault.place), "{fault:?}");
    assert_eq!(fault, short(&receipt, work, requested(&fault), fault.place));
    (fault.place, charged(&receipt).work)
}

const UNIT: Question<'static> = First("1/10", "1");
const THIRD: Question<'static> = First("1/10", "2/3");
/// The cell of a single answer.
#[rustfmt::skip]
const CELLS: &[(&str, Question<'static>, u32, &str)] = &[
    ("Unit", UNIT, 64, "51065577917618526180"),
    ("Third", THIRD, 64, "57731397705732159650"),
    ("LastDigit", Raise("9/16", "23/32"), 160, "3865982321059690615078593397576215762475593672600"),
    ("FarStrengths", Raise("9/16", "4096/4097"), 160, "3288840521448493426003208618168001920487018347607"),
    ("FarStrengths", Raise("9/16", "1/18446744073709551615"), 160, "5846006549323611672632399154955931543139747333378"),
];

/// Claim: Both ends of the activation are raised once, and only a pair that is narrow as a whole goes on to the roots
/// (´alg:pnwidth:first-power´), (´conv:pnwidth:first-power´).
/// Evidence: Seed has no answer as one question. `BothEnds` needs both ends of its base. Apart and Beyond have two narrow
/// answers that lie too far from each other. Cuts loses one debit after another through both powers.
/// ´claim:pnwidth:power-terms´
/// ´test:unit:power-terms´
#[test]
fn power_terms() {
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let mut row = |name: &str, f: &dyn Fn()| runs.row(&format!("{name} {half:?}"), f);
        row("Seed", &|| {
            let mut pair = answer(half, First("1/500", "2/3"), 64).unwrap();
            holds(&pair, 64, "41590910150753849727", "1");
            for k in ["55397360057807989789", "63934370203999781305", "68684232969932349748"] {
                pair = answer(half, Next(&pair), 64).unwrap();
                holds(&pair, 64, k, "1");
            }
        });
        for &(name, question, g, k) in CELLS {
            row(name, &|| holds(&answer(half, question, g).unwrap(), g, k, "1"));
        }
        row("LongerBill", &|| {
            let [unit, third] = [UNIT, THIRD].map(|question| ask_power(half, question, 64, WORK));
            let pair = third.result.unwrap().unwrap();
            let texts = u64::try_from(pair.lower.0.len() + pair.upper.0.len()).unwrap();
            assert!(charged(&third.receipt).storage >= charged(&unit.receipt).storage + texts);
        });
        row("Addition", &|| {
            let Reply { result, receipt } = ask_power(half, First(&BOUNDARY[2], "2/3"), 64, WORK);
            assert_eq!(result, Err(too_large(&receipt, AT)));
        });
        row("Square, ZeroLow", &|| {
            let Reply { result, receipt } = ask_power(half, Raise("9/16", "1/2"), 64, WORK);
            let pair = result.unwrap().unwrap();
            wire::contains([&pair.lower.0, &pair.upper.0], "3/4", &format!("1/{}", power(64)));
            let left = charged(&receipt).work / 2;
            assert_eq!(ask_power(half, Raise("0 1/2", "1/2"), 64, left).result, Ok(None));
        });
        // The upper end is 9/16 + 3/2⁵⁰, and k is 3/4.
        let both = Raise("9/16 633318697598979@50", "1/2");
        row("BothEnds", &|| {
            holds(&answer(half, both, 48).unwrap(), 48, "844424930131968", "2");
        });
        // The upper end is 9/16 + 1/2⁵⁶, whose root lies about 171/2⁶⁴ above 3/4.
        row("Apart", &|| {
            assert_eq!(answer(half, Raise("9/16 40532396646334465@56", "1/2"), 64), None);
        });
        row("Cuts", &|| {
            let [unit, third] = [UNIT, THIRD].map(|question| ask_power(half, question, 64, WORK));
            let [plain, whole] = [&unit, &third].map(|reply| charged(&reply.receipt).work);
            assert_eq!(ask_power(half, THIRD, 64, whole).result, third.result);
            for left in [plain, whole - 1] {
                assert_ne!(cut(half, THIRD, 64, left).0, EXPRESSION);
            }
            let mut left = charged(&ask_power(half, both, 48, WORK).receipt).work;
            for place in [EXPRESSION, ACCOUNT, EXPRESSION] {
                loop {
                    let (at, spent) = cut(half, both, 48, left - 1);
                    left = spent;
                    if at == place {
                        break;
                    }
                }
            }
        });
        // 1 + i/2¹⁶²
        let one = power(162);
        let near = |i: &str| fraction(&op(&op(&one, '+', i), '/', &one));
        let pair = |low, high| Pair {
            lower: near(low),
            upper: near(high),
        };
        for (name, low, high, want) in [
            ("Contact", pair("-5", "-3"), pair("-2", "-1"), Some(pair("-5", "-1"))),
            ("Beyond", pair("-5", "-3"), pair("-2", "0"), None),
            ("Overlap", pair("-3", "0"), pair("-2", "1"), Some(pair("-3", "1"))),
        ] {
            row(name, &|| assert_eq!(answer(half, Join(&low, &high), 160), want));
        }
    }
    runs.finish();
}

/// Claim: A hop cuts the recipient’s power to its digits before the weight, and only the uncut pair goes on
/// (´alg:pnwidth:tilt´), (´alg:pnwidth:roots´).
/// Evidence: The lower end of AC at the first hop and its upper end at the second lie one step further in if the power is
/// multiplied before it is cut.
/// ´test:unit:power-scores´
#[test]
fn power_scores() {
    #[rustfmt::skip]
    let hops = [
        "AA 2, AB 3360409621@32 3360409622@32, AC 2520307215@31 2520307217@31, BA 3996770078@32 3996770079@32, BB 1, CC 3",
        "AA 2, AB 3799059018@32 3799059019@32, AC 2849294263@31 2849294265@31, BA 4143186789@32 4143186790@32, BB 1, CC 3",
        "AA 2, AB 4039410135@32 4039410136@32, AC 3029557601@31 3029557602@31, BA 4218394453@32 4218394454@32, BB 1, CC 3",
        "AA 2, AB 4165229216@32 4165229217@32, AC 3123921912@31 3123921913@31, BA 4256508688@32 4256508689@32, BB 1, CC 3",
    ];
    let bases = edges("AA 2, AB 1, AC 3/2, BA 1, BB 1, CC 3");
    let tiny: &str = &format!("1/{}", power(1000));
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let ask = |wall: &str, point: &[&str], steps| {
            let call = Tilt(&bases, wall, point, steps);
            ask_strength(half, 32, call, SPACE, WORK, "2/3").result
        };
        runs.row(&format!("ThreeHalves {half:?}"), || {
            let want = hops.map(|scores| Scores(edges(scores)));
            assert_eq!(ask("1/10", &["1", "1/20", "1/10"], 4), Ok(Steps(want.into())));
        });
        runs.row(&format!("TooSmall {half:?}"), || {
            assert_eq!(ask(tiny, &[tiny; 3], 1), Ok(Insufficient));
        });
    }
    runs.finish();
}
