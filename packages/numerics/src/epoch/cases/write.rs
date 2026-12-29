//! The first verdict at an open hull (´verif:pnwidth:verdict´).
use super::*;
use registrations::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // Q1 · F A = 252/185; F B = 67/370; d = 3/5; record: support = [0,4]
    Row::new("Straddle", "rejects O", "O", "Present.d", &[None], "3/2 ≥ 9/5", "door"),
    // Q1 · F B = 8366009/10142625; d = 1; record: support = [0,4]
    Row::new("SettledStraddle", "rejects O", "O", "Present.d", &[None], "1300382/456875 ≥ 3", "door"),
    // Q1 · F A = 9/37; record: support = [5/4,8]
    Row::new("HalfEmission", "rejects S(A), O", "S(A)", "Present.w", &[None], "A: 3/74 ≥ 3/37", "safety"),
    // Straddle · u = 37; p = 3; F A = 252/5; F B = 67/10
    Row::new("LargeUnit", "rejects O", "O", "Present.d", &[None], "3/2 ≥ 9/5", "door"),
    // R · acts + c C→PC; anchors + C→PC,c; +d C→PB(1,1); +e C→PA(1,1); +f A→PC(1,1); F A = 80/37; F B = 151/37; F + C 231/37; K = 5; d = 1/20; order acts = f,e,d,c,b,a; order F = B,C,A; record: support = [5/4,8]
    Row::new("ThreeHulls", "rejects K, P", "K", "Present.K", &[None], "6 ≤ 5", "capacity"),
    // Q1 · F B = 363/370; d = 39/40; K = 2; record: support = [0,1]
    Row::new("TrialFirst", "Trial", "Trial", "Epoch.trial", &[None], "–", "trial"),
    // TrialFirst · c.y = 1/100
    Row::new("TrialRoot", "Trial", "Trial", "Epoch.trial", &[None], "–", "trial"),
    // TrialFirst · record: support = [0,4]
    Row::new("WideSupport", "as TrialFirst", "K", "Present.K", &[None], "3 ≤ 2", "capacity"),
    // TrialFirst · record: attempts = []; the short storage limit
    Row::new("NoAttempt", "as TrialFirst", "MT", "Record.attempts", &[Some(0)], "1", "missing"),
    // Q1 · w = 1/10; p = 1/10; F A = 11/5; F B = 3/5; record: support = [5/4,8]
    Row::new("TargetFirst", "Target", "Target", "Present.w", &[None], "–", "target"),
    // Q11 · K = 3
    Row::new("RootFirst", "Root", "Root", "Epoch.anchor", &[None], "A", "root"),
    // Q11 · F A = 9/37; record: support = [0,2]; the short storage limit
    Row::new("SilentRoot", "rejects S(A), O", "S(A)", "Present.w", &[None], "A: 0 ≥ 3/37", "safety"),
    // Q1 · with x = 2^2045 and y = 16x-1: w = 1; u = 1/y; p = 1/y; d = 1; F A = (18x-1)/(xy); F B = 2/y; order F = B,A; record: support = [5/4,8]
    Row::new("BigFull", "Size", "Size E(B)", "Entering.F", &[Some(0)], "multiply full", "size"),
    // Straddle · with z = 2^2048: w = z; p = z; d = z; F A = 2z+6/5; F B = z+1/10
    Row::new("BigWall", "Size", "Size T", "Present.w", &[None], "–", "size"),
];

/// The width of a row with an open hull, and the multiples of 1/2³² and 1/2⁴⁸ just below its fence 5WG/2, calculated by
/// hand (´calc:pnwidth:gain´). Zero stands where the row shows no such range.
fn fence(id: &str) -> Option<(&'static str, [u64; 2])> {
    Some(match id {
        "Straddle" | "LargeUnit" => ("1/2", [8_380_606_680, 549_231_439_435_448]),
        "SettledStraddle" => ("70243/274125", [4_294_967_296, 281_474_976_746_113]),
        "HalfEmission" | "Q13" => ("71/74", [16_081_704_711, 1_053_930_599_997_752]),
        "Q10" | "Q10-Zero" | "Q11" | "Q19" | "Q20" | "Q22" | "Q30" | "RootFirst" => {
            ("40/111", [6_040_076_887, 395_842_478_872_395])
        }
        "Q9" | "Q12" | "Q14" => ("1", [0, 1_098_462_878_870_896]),
        "ThreeHulls" | "Q15" | "Q16" | "Q17" | "Q18" | "Q33" | "Q38" | "Q39" => ("2", [33_522_426_723, 2_196_925_757_741_793]),
        "TrialFirst" | "TrialRoot" | "WideSupport" | "NoAttempt" => ("1/10", [0, 109_846_287_887_089]),
        "TargetFirst" => ("1/2", [0, 444_755_236_190_461]),
        "BigFull" => (write_books::big_width(), [0, 403_926_459_185_452]),
        "BigWall" => ("1/2", [0, 0]),
        _ => return None,
    })
}

pub(super) fn open(id: &str) -> bool {
    fence(id).is_some()
}

pub(super) fn width(id: &str) -> &'static str {
    fence(id).map_or("0", |(width, _)| width)
}

/// The support that the supplied record states for its only attempt.
pub(super) fn support(id: &str) -> [&'static str; 2] {
    match id {
        "V29" | "TrialFirst" | "TrialRoot" => ["0", "1"],
        "V26" | "SilentRoot" => ["0", "2"],
        "X24" => ["1", "2"],
        "Straddle" | "SettledStraddle" | "LargeUnit" | "WideSupport" | "BigWall" => ["0", "4"],
        _ if open(id) && id != "Q10-Zero" => ["5/4", "8"],
        _ => ["0", "0"],
    }
}

pub(super) fn range(lower: &str, upper: &str) -> Support {
    Support::Range(Box::new(RangeSupport {
        quantity: Quantity::Ratio,
        boundary: inputs::t(),
        vintage: inputs::t(),
        lower: fraction(lower),
        upper: fraction(upper),
    }))
}

/// The range that a call finds itself, in reduced spelling. At width zero there is none (´calc:pnwidth:verdict´).
pub(super) fn fresh(id: &str, op: Operation) -> Option<Support> {
    let (_, [coarse, fine]) = fence(id)?;
    let (below, bits) = match op {
        Operation::Evaluate => (coarse, 32),
        Operation::Check => (fine, 48),
    };
    let end = |n: u64| {
        let shift = n.trailing_zeros().min(bits);
        let above = n >> shift;
        if shift == bits {
            above.to_string()
        } else {
            format!("{above}/{}", 1_u64 << (bits - shift))
        }
    };
    Some(range(&end(below), &end(below + 1)))
}

/// Claim: A hull that is open for one person gives the epoch an exact anchor. A gate that fails refuses the write, and
/// what the calls cannot answer yet stops them at its place in the order (´verif:pnwidth:verdict´) (´verif:pnwidth:order´).
/// Evidence: Both answers and every finding of the literal rows, with the mistakes that each of them notices.
/// ´test:unit:first-verdicts´
#[test]
fn first_verdicts() {
    registrations::every(ROWS);
}
