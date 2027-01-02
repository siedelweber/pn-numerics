//! The fence alone, against answers fixed by hand (´verif:pnwidth:fence´).
use super::super::account::{Account, Phase, Receipt};
use super::super::arithmetic::questions::gain::{OPENING, ROOM, gain};
use super::super::arithmetic::questions::stop;
use super::super::arithmetic::{producer, verifier};
use super::super::leaves::{at, place};
use super::*;
use crate::epoch::reason::Reason;
use Input::{Rounded, Whole};
use Operation::{Check, Evaluate};
use Verdict::{Fail, Indecisive, Pass};
use assessment::{point, q};
use base::{multiple, power};
use check::probe::Judged;
use inputs::t;
use verdict::bounds;

const FENCE: Place = place(Projection::Epoch, "Epoch.fence");
pub(super) const ACCOUNT: Place = place(Projection::Epoch, "account");
pub(super) const EXPRESSION: Place = place(Projection::Epoch, "Epoch.expression");
pub(super) const SCRATCH: u64 = 16_777_216;
const HALF: &str = "1/2";
const FLOOR: &str = "3/37";
/// 1/2⁴⁰, where no precision gives a sufficient gain.
const TINY: &str = "1/1099511627776";
/// The wall 2⁹⁰ and W=2¹⁶⁵/5, whose pair spans one at every precision.
const FAR: &str = "1237940039285380274899124224";
const VAST: &str = "46768052394588893382517914646921056628989841375232/5";

/// W and the wall, or a pair that is rounded already and its b.
#[derive(Clone, Copy)]
enum Input<'a> {
    Whole(&'a str, &'a str),
    Rounded(&'a Pair, u32),
}

/// The pair and verdict of a whole run. The comparison alone gives no pair, and no verdict calls for the next precision.
type Produced = Result<(Option<Pair>, Option<Verdict>), Fault>;

/// An open account with this much left. A refusal names the limits of the caller, so these count the opening too.
pub(super) fn opened(half: Operation, storage: u64, work: u64) -> Account {
    let limits = Limits {
        read: ROOM,
        storage: OPENING.storage + storage,
        work: OPENING.work + work,
    };
    let mut a = Account::new(half, limits);
    a.open().unwrap();
    a.phase(phase(half));
    a
}

/// The phase in which either call asks. It is the caller's and has to stay as it is.
pub(super) fn phase(half: Operation) -> Phase {
    match half {
        Evaluate => Phase::Production,
        Check => Phase::Verification,
    }
}

/// Each b in order. The gain is asked at b+16 (´alg:pnwidth:compare´).
pub(super) fn precisions(half: Operation) -> [u32; 3] {
    match half {
        Evaluate => [32, 48, 80],
        Check => [48, 80, 144],
    }
}

/// The work of nrz for the gain at this wall, asked alone at each precision. All three answers are pairs, or none is.
pub(super) fn alone(half: Operation, wall: &str, sufficient: bool) -> u64 {
    let work = precisions(half).map(|b| {
        let (answer, receipt) = gain(half, wall, b + 16);
        assert_eq!(answer.unwrap().is_some(), sufficient, "the gain alone for b={b}");
        receipt.child_work
    });
    work.iter().sum()
}

/// What was charged since the call began. The opening stands in another phase.
pub(super) fn charged(r: &Receipt) -> Usage {
    r.phases[r.phase as usize]
}

/// The numbers are read on another account, here and in `examine`, so the receipt shows only what the fence spends.
fn produce(input: Input<'_>, storage: u64) -> Reply<Produced> {
    use evaluate::fence::{choose, fence};
    let read = |text| producer::read(FENCE, &fraction(text), &mut opened(Evaluate, ROOM, ROOM)).unwrap();
    let mut a = opened(Evaluate, storage, ROOM);
    let result = match input {
        Whole(w, wall) => fence(
            &mut a,
            1,
            &read(&super::declared_margin().0),
            &read(w),
            &read(wall),
            &[q("1"), q("0")],
        )
        .map(|rows| {
            let [(pair, verdict)] = rows.try_into().expect("only one positive strength");
            (Some(pair), Some(verdict))
        }),
        Rounded(pair, b) => choose(&mut a, pair, b).map(|verdict| (None, verdict)),
    };
    let origin = result.as_ref().err().map(|fault| fault.origin);
    let reply = a.finish(result, origin);
    assert_eq!(reply.receipt.phase, Phase::Production);
    reply
}

fn examine(input: Input<'_>, s: &Support, storage: u64, work: u64) -> Reply<Judged> {
    use check::probe::{Question, ask};
    let read = |number: &Fraction| verifier::read(FENCE, number, &mut opened(Check, ROOM, ROOM)).unwrap();
    let question = match input {
        Whole(w, wall) => Question::Whole(read(&fraction(w)), read(&fraction(wall))),
        Rounded(pair, b) => Question::Rounded((read(&pair.lower), read(&pair.upper)), b),
    };
    let attempt = Attempt {
        rung: q("1"),
        support: s.clone(),
    };
    let (low, high) = bounds(s);
    let reply = ask(
        opened(Check, storage, work),
        question,
        &super::declared_margin(),
        &attempt,
        (&read(low), &read(high)),
    );
    assert_eq!(reply.receipt.phase, Phase::Verification);
    reply
}

/// [low, high]/2ᵇ in lowest terms.
pub(super) fn grid(b: u32, low: u128, high: u128) -> Pair {
    let reduced = |n: u128| {
        let twos = n.trailing_zeros().min(b);
        let odd = n >> twos;
        let text = if twos == b {
            odd.to_string()
        } else {
            format!("{odd}/{}", 1_u128 << (b - twos))
        };
        fraction(&text)
    };
    Pair {
        lower: reduced(low),
        upper: reduced(high),
    }
}

/// Both ends as a current ratio.
pub(super) fn dated(Pair { lower, upper }: Pair) -> RangeSupport {
    RangeSupport {
        quantity: Quantity::Ratio,
        boundary: t(),
        vintage: t(),
        lower,
        upper,
    }
}

pub(super) fn support(pair: Pair) -> Support {
    Support::Range(Box::new(dated(pair)))
}

fn range(low: u128, high: u128) -> Support {
    support(grid(0, low, high))
}

/// H at 48 for W=1/2.
fn first_cell() -> Pair {
    grid(48, 549_231_439_435_448, 549_231_439_435_449)
}

/// S whose upper end is the middle of that cell.
fn half_cell() -> Support {
    support(grid(49, 0, 1_098_462_878_870_897))
}

/// No precision is left on this side (´tab:pnwidth:stops´).
pub(super) fn exhausted(r: &Receipt, place: Place) -> Fault {
    let last = if r.operation == Evaluate { 96 } else { 160 };
    stop(
        r,
        FaultKind::PrecisionExhausted(last),
        place,
        Reason::PRECISION,
        Origin::Limit,
    )
}

pub(super) fn too_large(r: &Receipt, place: Place) -> Fault {
    stop(r, FaultKind::Unsupported, place, Reason::SIZE, Origin::Backend)
}

/// A refused payment of storage where `left` was left.
pub(super) fn bill(r: &Receipt, left: u64, requested: u64) -> Fault {
    let kind = FaultKind::ResourceExhausted(Exhausted {
        category: Category::Storage,
        limit: OPENING.storage + left,
        requested,
    });
    stop(r, kind, ACCOUNT, Reason::LIMIT, Origin::Limit)
}

/// A refused payment of work where `left` was left, at `account` or by nrz at the place of its loan.
pub(super) fn short(r: &Receipt, left: u64, requested: u64, at: Place) -> Fault {
    let kind = FaultKind::ResourceExhausted(Exhausted {
        category: Category::Work,
        limit: OPENING.work + left,
        requested,
    });
    let origin = if at == ACCOUNT { Origin::Limit } else { Origin::Backend };
    stop(r, kind, at, Reason::LIMIT, origin)
}

/// Only nrz knows how much it still needed, so that number comes from the answer.
pub(super) fn requested(fault: &Fault) -> u64 {
    let FaultKind::ResourceExhausted(debit) = fault.kind else {
        panic!("{fault:?}")
    };
    assert!(debit.requested > 0, "{fault:?}");
    debit.requested
}

/// The work lent to nrz ran out, where `left` was left before the call.
pub(super) fn loan_spent<T: std::fmt::Debug>(r: &Receipt, left: u64, answer: &Result<T, Conclusion>) -> Fault {
    let Err(Conclusion::NotEstablished { fault }) = answer else {
        panic!("{answer:?}")
    };
    short(r, left, requested(fault), EXPRESSION)
}

/// As many of L ≤ H, H ≤ U and S ≤ 1 as there are verdicts (´alg:pnwidth:contain´), (´rule:pnwidth:published´).
pub(super) fn comparisons(s: &Support, h: &Pair, verdicts: &[Verdict]) -> Vec<Comparison> {
    let (low, high) = bounds(s);
    let h = support(h.clone());
    let sides = [(point(&low.0), h.clone()), (h, point(&high.0)), (s.clone(), point("1"))];
    sides
        .into_iter()
        .zip(verdicts)
        .map(|((left, right), verdict)| {
            Comparison::Tested(Tested {
                subject: None,
                left,
                relation: Relation::LessEqual,
                right,
                verdict: verdict.clone(),
            })
        })
        .collect()
}

pub(super) fn finding(place: Place, state: FindingState, reason: Option<Reason>, evidence: Vec<Comparison>) -> Finding {
    Finding {
        part: Part::Attempts,
        place,
        subject: None,
        state,
        reason,
        evidence,
        detail: None,
    }
}

/// The third comparison selects the rung. Without it one of the two others has failed.
fn judged(s: &Support, h: &Pair, verdicts: &[Verdict]) -> Judged {
    let position = at(place(Projection::Record, "record.attempts.support"), 0);
    let evidence = comparisons(s, h, verdicts);
    let Some(third) = verdicts.get(2) else {
        let excluded = finding(position, FindingState::Contradicted, Some(Reason::SUPPORT), evidence);
        return (vec![excluded], Err(Conclusion::Invalid));
    };
    let one = *third == Pass;
    let mut established = finding(position, FindingState::Established, None, evidence);
    established.detail = Some(Detail::Selected(q(if one { "1" } else { "0" })));
    (vec![established], Ok(Some(one)))
}

/// Every call of Check brings the spend of a stop up to date where it ends, and the probe does the same. So the spend of
/// a stop is a test of Evaluate only, which gives its fault to the caller as it was raised.
fn unresolved(fault: Fault, evidence: Vec<Comparison>) -> Judged {
    let shown = finding(fault.place, FindingState::Unresolved, Some(fault.reason), evidence);
    (vec![shown], Err(Conclusion::NotEstablished { fault }))
}

/// A stop of either side, in Check for the support [0,4] and without a comparison.
fn refused(half: Operation, input: Input<'_>, storage: u64, want: impl FnOnce(&Receipt) -> Fault) -> Receipt {
    if half == Evaluate {
        let Reply { result, receipt } = produce(input, storage);
        assert_eq!(result, Err(want(&receipt)));
        receipt
    } else {
        let Reply { result, receipt } = examine(input, &range(0, 4), storage, ROOM);
        assert_eq!(result, unresolved(want(&receipt), vec![]));
        receipt
    }
}

/// One reservation, however many precisions follow (´alg:pnwidth:reserve´). All other texts and rows are far smaller.
fn reserved_once(r: &Receipt) {
    let bytes = charged(r).storage;
    assert!((SCRATCH..2 * SCRATCH).contains(&bytes), "{bytes} bytes");
}

fn production(runs: &mut Runs) {
    let second = if gain(Evaluate, FLOOR, 64).0 == Ok(None) {
        grid(80, 1_208_925_819_614_629_280_003_425, 1_208_925_819_614_629_280_003_426)
    } else {
        grid(48, 1 << 48, (1 << 48) + 1)
    };
    // At the wall 2³⁵ nrz may present the gain in ten ways. Each end has four values, for ThirdGrid in steps of 2⁻³⁰
    // and for UnevenGrid in steps of 2⁻⁸⁰.
    let low = [
        (37_074_521, 11_926_342_782_895_687_766_601),
        (37_074_522, 11_926_343_104_581_375_435_922),
        (37_074_523, 11_926_343_426_267_063_105_243),
        (37_074_524, 11_926_343_747_952_750_774_564),
    ];
    let high = [
        (37_074_525, 11_926_344_069_638_438_443_886),
        (37_074_526, 11_926_344_391_324_126_113_207),
        (37_074_527, 11_926_344_713_009_813_782_528),
        (37_074_528, 11_926_345_034_695_501_451_850),
    ];
    let (mut third, mut uneven) = (vec![], vec![]);
    for (i, from) in low {
        for (j, to) in high {
            if j - i <= 4 {
                third.push(grid(30, i, j));
                uneven.push(grid(80, from, to));
            }
        }
    }
    #[rustfmt::skip]
    let rows = [
        ("FailsAtOnce", HALF, FLOOR, vec![grid(32, 8_380_606_680, 8_380_606_681)], Fail),
        ("PassesAtOnce", "1/10", FLOOR, vec![grid(32, 1_676_121_336, 1_676_121_337)], Pass),
        ("SecondGrid", "4503599627370496/17575406061934345", FLOOR, vec![second], Indecisive),
        ("ThirdGrid", "590295810358705651712/5", "34359738368", third, Pass),
        ("UnevenGrid", "1180591620717411303424/35", "34359738368", uneven, Pass),
    ];
    for (name, w, wall, pairs, verdict) in rows {
        runs.row(name, || {
            let Reply { result, receipt } = produce(Whole(w, wall), ROOM);
            let answer = |pair| Ok((Some(pair), Some(verdict.clone())));
            let allowed: Vec<_> = pairs.into_iter().map(answer).collect();
            assert!(allowed.contains(&result), "{result:?} is not among {allowed:?}");
            reserved_once(&receipt);
        });
    }
    runs.row("NeverEnough", || {
        let place = if gain(Evaluate, FAR, 96).0 == Ok(None) {
            EXPRESSION
        } else {
            FENCE
        };
        reserved_once(&refused(Evaluate, Whole(VAST, FAR), ROOM, |r| exhausted(r, place)));
    });
}

fn choices(runs: &mut Runs) {
    let (t, u) = (1 << 32, 1 << 48);
    // The third column is the first b whose grid has both ends. Without a verdict the next precision is due.
    let rows = [
        ("NarrowPass", grid(32, t - 1, t), 32, Some(Pass)),
        ("EqualEnds", grid(32, t, t), 32, Some(Pass)),
        ("WideFail", grid(32, t + 1, 3 * t), 32, Some(Fail)),
        ("NarrowContact", grid(32, t, t + 1), 32, Some(Indecisive)),
        ("WideContact", grid(32, t, t + 2), 32, None),
        ("InnerStraddle", grid(33, 2 * t - 1, 2 * t + 1), 48, Some(Indecisive)),
        ("JustTooWide", grid(48, u - (1 << 15), u + (1 << 15) + 1), 48, None),
        ("WideStraddle", grid(32, t - 1, t + 1), 32, None),
    ];
    for (name, pair, first, verdict) in rows {
        for b in [32, 48, 80].into_iter().filter(|b| *b >= first) {
            runs.row(&format!("{name} at {b}"), || {
                let Reply { result, receipt } = produce(Rounded(&pair, b), ROOM);
                let want = if verdict.is_none() && b == 80 {
                    Err(exhausted(&receipt, FENCE))
                } else {
                    Ok((None, verdict.clone()))
                };
                assert_eq!(result, want);
            });
        }
    }
}

fn verification(runs: &mut Runs) {
    let first = first_cell();
    let around = grid(48, (1 << 48) - 1, (1 << 48) + 1);
    let second = grid(80, 2_358_931_070_310_255_276_530_686, 2_358_931_070_310_255_276_530_687);
    let last = Pair {
        lower: fraction("21757298870767515573215338355859320088932673/11150372599265311570767859136324180752990208"),
        upper: fraction("43514597741535031146430676711718640177865347/22300745198530623141535718272648361505980416"),
    };
    let small = grid(48, 109_846_287_887_089, 109_846_287_887_090);
    #[rustfmt::skip]
    let rows = [
        ("WideAbove", HALF, range(0, 4), &first, &[Pass, Pass, Indecisive][..]),
        ("TwoCells", "590295810358705651712/2303643623349858668485", range(0, 4), &around, &[Pass, Pass, Indecisive]),
        ("ProducerPair", HALF, support(grid(32, 8_380_606_680, 8_380_606_681)), &first, &[Pass, Pass, Fail]),
        ("TooLow", HALF, range(0, 1), &first, &[Pass, Fail]),
        ("TooHigh", HALF, range(2, 3), &first, &[Fail, Pass]),
        ("ExactTwo", HALF, point("2"), &first, &[Fail, Pass]),
        ("HalfCell", HALF, half_cell(), &second, &[Pass, Pass, Indecisive]),
        ("NextCell", HALF, support(grid(48, 549_231_439_435_449, 3 << 48)), &second, &[Fail, Pass]),
        ("FinestCell", HALF, support(last.clone()), &last, &[Pass, Pass, Fail]),
        ("SmallPass", "1/10", range(0, 1), &small, &[Pass, Pass, Pass]),
        ("WideBelow", "1/10", range(0, 4), &small, &[Pass, Pass, Indecisive]),
    ];
    for (name, w, s, h, verdicts) in rows {
        runs.row(name, || {
            let missing = name == "FinestCell" && gain(Check, FLOOR, 160).0 == Ok(None);
            let Reply { result, receipt } = examine(Whole(w, FLOOR), &s, ROOM, ROOM);
            let want = if missing {
                unresolved(exhausted(&receipt, EXPRESSION), vec![])
            } else {
                judged(&s, h, verdicts)
            };
            assert_eq!(result, want);
            reserved_once(&receipt);
        });
    }
    runs.row("NeverClear", || {
        let s = range(0, 1);
        let Reply { result, receipt } = examine(Whole(VAST, FAR), &s, ROOM, ROOM);
        let overlap = |upper| {
            let shown = comparisons(&s, &grid(0, 0, upper), &[Pass, Indecisive]);
            unresolved(exhausted(&receipt, FENCE), shown)
        };
        let allowed = if gain(Check, FAR, 160).0 == Ok(None) {
            vec![unresolved(exhausted(&receipt, EXPRESSION), vec![])]
        } else {
            vec![overlap(4), overlap(8), overlap(12), overlap(16)]
        };
        assert!(allowed.contains(&result), "{result:?} is not among {allowed:?}");
        reserved_once(&receipt);
    });
}

fn contacts(runs: &mut Runs) {
    let pair = grid(0, 1, 2);
    let rows = [
        ("SameEnds", range(1, 2), &[Pass, Pass, Indecisive][..]),
        ("Outside", support(grid(32, 0, (1 << 32) - 1)), &[Pass, Fail]),
        ("UpperContact", range(0, 1), &[Pass, Indecisive]),
        ("LowerContact", range(2, 3), &[Indecisive, Pass]),
    ];
    for (name, s, verdicts) in rows {
        for b in [48, 80, 144] {
            runs.row(&format!("{name} at {b}"), || {
                let Reply { result, receipt } = examine(Rounded(&pair, b), &s, ROOM, ROOM);
                let want = match (name.ends_with("Contact"), b) {
                    (false, _) => judged(&s, &pair, verdicts),
                    (true, 144) => unresolved(exhausted(&receipt, FENCE), comparisons(&s, &pair, verdicts)),
                    (true, _) => (vec![], Ok(None)),
                };
                assert_eq!(result, want);
            });
        }
    }
}

fn stops(runs: &mut Runs) {
    let high = power(2048);
    let present = place(Projection::Causes, "present.wall");
    for (half, missing) in [(Evaluate, "NoPair"), (Check, "NoFreshPair")] {
        // Neither side can be handed a missing pair, so a wall without one goes through all three precisions. Less work
        // than the three gains cost alone would show that one of them was left out.
        runs.row(missing, || {
            let gains = alone(half, TINY, false);
            let whole = refused(half, Whole(HALF, TINY), ROOM, |r| exhausted(r, EXPRESSION)).child_work;
            assert!(whole > gains, "{whole} after {gains}");
        });
        for (name, w, wall, left, place) in [
            ("FactorTooLarge", power(4095), FLOOR, SCRATCH / 2, FENCE),
            ("ProductTooLarge", multiple(3, 4093), FLOOR, ROOM, FENCE),
            ("WallTooLarge", HALF.into(), high.as_str(), ROOM, present),
        ] {
            runs.row(&format!("{half:?} {name}"), || {
                refused(half, Whole(&w, wall), left, |r| too_large(r, place));
            });
        }
        runs.row(&format!("{half:?} NoRoom"), || {
            let run = |left| refused(half, Whole(HALF, &high), left, |r| bill(r, left, SCRATCH));
            let before = charged(&run(SCRATCH / 2)).storage;
            assert_eq!(charged(&run(before + SCRATCH - 1)).storage, before);
        });
    }
}

fn payment(runs: &mut Runs) {
    let wide = range(0, 4);
    runs.row("PaidInOrder", || {
        let all = comparisons(&wide, &first_cell(), &[Pass, Pass, Indecisive]);
        let run = |left| examine(Whole(HALF, FLOOR), &wide, left, ROOM);
        let mut bytes = charged(&run(ROOM).receipt).storage;
        let mut shown = vec![all.len()];
        while shown.last() != Some(&0) {
            // One byte is missing for the last payment of the run before.
            let left = bytes - 1;
            let Reply { result, receipt } = run(left);
            let paid = charged(&receipt).storage;
            let kept = result.0[0].evidence.len();
            let want = unresolved(bill(&receipt, left, bytes - paid), all[..kept].to_vec());
            assert_eq!(result, want);
            shown.push(kept);
            bytes = paid;
        }
        shown.dedup();
        assert_eq!(shown, [3, 2, 1, 0]);
    });
    runs.row("SecondRoundCut", || {
        let first = examine(Whole(HALF, FLOOR), &wide, ROOM, ROOM).receipt;
        let left = 3 * charged(&first).work / 2;
        let Reply { result, receipt } = examine(Whole(HALF, FLOOR), &half_cell(), ROOM, left);
        let want = loan_spent(&receipt, left, &result.1);
        assert_eq!(result, unresolved(want, vec![]));
    });
}

/// Claim: Each side judges the one attempt from a range that contains the product, and stops as in (´tab:pnwidth:stops´).
/// Evidence: Inputs, ranges, verdicts and stops are fixed by hand (´tab:pnwidth:fence´). The gain is a real one, and the
/// comparison of the rounded ends also runs alone at each precision, so that both contacts are met. Verdicts are compared
/// beside the ranges, because a failure and a narrow straddle select the same rung. One byte less at a time shows which
/// comparisons are paid before a refusal.
/// ´claim:pnwidth:fence-rows´
/// ´test:unit:fence-rows´
#[test]
fn fence_rows() {
    let mut runs = Runs::default();
    production(&mut runs);
    choices(&mut runs);
    verification(&mut runs);
    contacts(&mut runs);
    stops(&mut runs);
    payment(&mut runs);
    runs.finish();
}
