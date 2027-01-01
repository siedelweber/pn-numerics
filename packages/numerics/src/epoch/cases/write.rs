//! The first verdict at an open hull (´verif:pnwidth:verdict´).
use super::*;
use registrations::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // Q1 · F A = 252/185; F B = 67/370; d = 3/5; record: support = [0,4]
    Row::new("Straddle", "rejects O", "O", "present.policy", &[None], "77/50:31/20 ≥ 9/5", "door"),
    // Q1 · F A = 9/37; record: support = [5/4,24]
    Row::new("HalfEmission", "rejects S(A)", "S(A)", "present.wall", &[None], "A: 3/74 ≥ 3/37", "safety"),
    // Straddle · u = 37; p = 3; F A = 252/5; F B = 67/10
    Row::new("LargeUnit", "rejects O", "O", "present.policy", &[None], "77/50:31/20 ≥ 9/5", "door"),
    // R · acts + c C→PC; anchors + C→PC,c; +d C→PB(1,1); +e C→PA(1,1); +f A→PC(1,1); F A = 80/37; F B = 151/37; F + C 231/37; K = 5; d = 1/20; order acts = f,e,d,c,b,a; order F = B,C,A; record: support = [5/4,24]
    Row::new("ThreeHulls", "rejects K, P", "K", "present.capacity", &[None], "6 ≤ 5", "capacity"),
    // Q1 · F B = 363/370; d = 39/40; K = 2; record: support = [0,1]
    Row::new("TrialFirst", "rejects K", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    // TrialFirst · c.y = 1/100
    Row::new("TrialRoot", "rejects K, O", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    // TrialFirst · record: support = [0,4]
    Row::new("WideSupport", "as TrialFirst", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    // TrialFirst · record: attempts = []; the short storage limit
    Row::new("NoAttempt", "as TrialFirst", "MT", "record.attempts", &[Some(0)], "1", "missing"),
    // Q1 · w = 1/10; p = 1/10; F A = 11/5; F B = 3/5; record: support = [5/4,24]
    Row::new("TargetFirst", "OK", "OK", "", &[None], "–", ""),
    // Q1 · from here to Twice with the numbers of `terms`, and F A, F B and d from `write_books`; record: support = [0,4], and
    // [0,0] at W=0
    Row::new("Lead", "OK", "OK", "", &[None], "–", ""),
    Row::new("Three", "OK", "OK", "", &[None], "–", ""),
    Row::new("Equal", "OK", "OK", "", &[None], "–", ""),
    Row::new("HoldNew", "OK", "OK", "", &[None], "–", ""),
    Row::new("Edge", "OK", "OK", "", &[None], "–", ""),
    Row::new("EdgeEqual", "OK", "OK", "", &[None], "–", ""),
    Row::new("EdgeLow", "Barrier", "Barrier", "controller.next_policy", &[None], "–", "next policy"),
    Row::new("Near", "OK", "OK", "", &[None], "–", ""),
    Row::new("Touch", "OK", "OK", "", &[None], "–", ""),
    Row::new("LowHold", "OK", "OK", "", &[None], "–", ""),
    Row::new("SettledStraddle", "OK", "OK", "", &[None], "–", ""),
    Row::new("Double", "OK", "OK", "", &[None], "–", ""),
    Row::new("Band", "OK", "OK", "", &[None], "–", ""),
    Row::new("Down", "OK", "OK", "", &[None], "–", ""),
    Row::new("Short", "OK", "OK", "", &[None], "–", ""),
    Row::new("Reach", "OK", "OK", "", &[None], "–", ""),
    Row::new("Announce", "Barrier", "Barrier", "controller.next_policy", &[None], "–", "next policy"),
    Row::new("Carry", "Barrier", "Barrier", "present.policy", &[None], "–", "next policy"),
    Row::new("HoldLow", "Barrier", "Barrier", "controller.next_policy", &[None], "–", "next policy"),
    Row::new("UpInverse", "Open", "Open", "present.wall", &[None], "–", "no exact price"),
    Row::new("DownInverse", "Open", "Open", "present.wall", &[None], "–", "no exact price"),
    Row::new("FloorInverse", "Open", "Open", "present.wall", &[None], "–", "no exact price"),
    Row::new("ZeroByTenth", "OK", "OK", "", &[None], "–", ""),
    Row::new("ZeroByHundredth", "OK", "OK", "", &[None], "–", ""),
    Row::new("Sharp", "Open", "OK", "", &[None], "–", ""),
    Row::new("Open144", "Open", "Open", "present.wall", &[None], "–", "branch"),
    // The next Representation measures the wall
    Row::new("MetricLead", "OK", "OK", "", &[None], "–", ""),
    Row::new("MetricThree", "OK", "OK", "", &[None], "–", ""),
    Row::new("MetricEqual", "OK", "OK", "", &[None], "–", ""),
    Row::new("MetricAnnounce", "Barrier", "Barrier", "controller.next_policy", &[None], "–", "next policy"),
    Row::new("MetricCarry", "Barrier", "Barrier", "present.policy", &[None], "–", "next policy"),
    // record: the attempt twice. Check alone is asked
    // The first established attempt survives the extra row (´alg:pnwidth:prefix´).
    Row::new("Twice", "–", "XT", "record.attempts", &[Some(1)], "1", "extra"),
    // Q11 · K = 3
    Row::new("RootFirst", "rejects K", "K", "present.capacity", &[None], "4 ≤ 3", "capacity"),
    // Straddle · with z = 2^2048: w = z; p = z; d = z; F A = 2z+6/5; F B = z+1/10
    Row::new("BigWall", "Size", "Size T", "present.wall", &[None], "–", "size"),
];

/// The row that has the books of this one.
pub(super) fn base_id(id: &str) -> &str {
    if let Some(epoch) = whole::epoch(id) {
        return epoch;
    }
    declared::find(id).map_or_else(|| id.strip_prefix("Metric").unwrap_or(id), |row| row.1)
}

/// Present wall, price, numeraire, next numeraire, announcement and next price. A carried policy leaves the
/// announcement empty, a row without a delivery the next price.
pub(super) fn terms(id: &str) -> Option<[&'static str; 6]> {
    if let Some(row) = declared::find(id) {
        return Some(row.2);
    }
    Some(match base_id(id) {
        "Lead" => ["41/500", "41/250", "2", "2", "", "451/2500"],
        "Three" => ["41/500", "41/250", "2", "3", "", "1353/5000"],
        "Equal" => ["41/500", "41/250", "2", "3", "451/5000", "1353/5000"],
        "Announce" => ["41/500", "41/250", "2", "3", "41/500", ""],
        "Carry" => ["41/500", "41/250", "2", "2", "", ""],
        "HoldNew" => ["3/37", "6/37", "2", "3", "3/37", "9/37"],
        "HoldLow" => ["3/37", "6/37", "2", "3", "1/20", ""],
        "Edge" => ["60/703", "60/703", "1", "1", "", "60/703"],
        "EdgeEqual" => ["60/703", "60/703", "1", "1", "60/703", "60/703"],
        "EdgeLow" => ["60/703", "60/703", "1", "1", "1/20", ""],
        "Near" => ["61/703", "61/703", "1", "1", "", "3/37"],
        "Touch" => ["10/111", "10/111", "1", "1", "", "3/37"],
        "LowHold" | "SettledStraddle" | "Sharp" => ["3/37", "3/37", "1", "1", "", "3/37"],
        "UpInverse" | "Open144" => ["3/37", "3/37", "1", "1", "", ""],
        "Double" => ["1/5", "1/5", "1", "1", "", "21/100"],
        "TargetFirst" => ["1/10", "1/10", "1", "1", "", "11/100"],
        "Band" => ["1/10", "1/10", "1", "1", "", "1/10"],
        "Down" | "Twice" => ["1/10", "1/10", "1", "1", "", "9/100"],
        "DownInverse" => ["1/10", "1/10", "1", "1", "", ""],
        "Short" | "ZeroByHundredth" => ["1/2", "1/2", "1", "1", "", "49/100"],
        "Reach" => ["87/1000", "87/1000", "1", "1", "", "3/37"],
        "FloorInverse" => ["87/1000", "87/1000", "1", "1", "", ""],
        "ZeroByTenth" => ["19/200", "19/200", "1", "1", "", "171/2000"],
        _ => return None,
    })
}

/// The width of a row with an open hull, and the multiples of 1/2³² and 1/2⁴⁸ just below its fence 75WG/16, calculated by
/// hand (´calc:pnwidth:gain´). Zero stands where the row shows no such range.
fn fence(id: &str) -> Option<(&'static str, [u64; 2])> {
    Some(match base_id(id) {
        "Second" => ("18/37", [15_288_944_620, 1_001_976_274_645_750]),
        "Relay" => ("180/37", [152_889_446_204, 10_019_762_746_457_503]),
        "MiddleFails" | "LastFails" => ("6/37", [5_096_314_873, 333_992_091_548_583]),
        "GridCap" | "TrueEquality" | "ForeignWidth" | "Weight" | "Lead" | "Three" | "Equal" | "Announce" | "Carry" => {
            ("1/2", [15_537_041_875, 1_018_235_576_331_246])
        }
        "Straddle" | "LargeUnit" => ("1/2", [15_713_637_526, 1_029_808_948_941_465]),
        "SettledStraddle" => ("36028797018963968/263631090929015175", [4_294_967_296, 281_474_976_710_656]),
        "HalfEmission" | "Q13" => ("71/74", [30_153_196_334, 1_976_119_874_995_785]),
        "Q10" | "Q10-Zero" | "Q11" | "Q19" | "Q20" | "Q22" | "Q30" | "RootFirst" => {
            ("40/111", [11_325_144_163, 742_204_647_885_740])
        }
        "Q9" | "Q12" | "Q14" => ("1", [31_427_275_053, 2_059_617_897_882_931]),
        "ThreeHulls" | "Q33" => ("3", [94_281_825_159, 6_178_853_693_648_793]),
        "Q15" | "Q16" | "Q17" | "Q18" | "Q38" | "Q39" => ("2", [62_854_550_106, 4_119_235_795_765_862]),
        "TrialFirst" | "TrialRoot" | "WideSupport" | "NoAttempt" | "Door" | "Doubled" | "FourDoor" => {
            ("1/10", [3_142_727_505, 205_961_789_788_293])
        }
        "Poor" => ("1/20", [1_571_363_752, 102_980_894_894_146]),
        "Crowded" => ("7/200", [890_718_456, 58_374_124_749_998]),
        "Chain" => ("2/25", [2_514_182_004, 164_769_431_830_634]),
        "TargetFirst" => ("1/2", [12_724_549_375, 833_916_067_857_115]),
        "BigWall" => ("1/2", [0, 0]),
        "HoldNew" | "LowHold" | "HoldLow" => ("52/375", [4_357_915_474, 285_600_348_506_433]),
        "Double" => ("28/75", [4_641_987_431, 304_217_288_320_690]),
        "Band" => ("64/375", [4_343_312_853, 284_643_351_161_895]),
        "Down" => ("4/75", [1_357_285_266, 88_951_047_238_092]),
        "Short" => ("4/75", [230_145_429, 15_082_810_888_185]),
        "Reach" => ("4/75", [1_561_677_738, 102_346_112_245_028]),
        "UpInverse" => ("18/125", [4_525_527_607, 296_584_977_295_142]),
        "DownInverse" => ("64/405", [4_021_585_975, 263_558_658_483_236]),
        "FloorInverse" => ("64/465", [4_030_136_098, 264_118_999_342_008]),
        "Sharp" => (
            "38685626227668133590597632/269547247710392980256221425",
            [4_510_466_444, 295_597_928_920_134],
        ),
        "Open144" => (
            "713623846352979940529142984724747568191373312/4972269094286412214243519110376594739356548375",
            [4_510_466_444, 295_597_928_920_134],
        ),
        "SplitOpen" => (
            "713623846352979940529142984724747568191373312/4916309823903887968989945927610853160721573275",
            [4_561_806_254, 298_962_534_695_899],
        ),
        _ => return None,
    })
}

pub(super) fn open(id: &str) -> bool {
    fence(id).is_some()
}

/// Whether the fence of Evaluate ends at or below one, so that it needs a Trial.
pub(super) fn positive(id: &str) -> bool {
    fence(id).is_some_and(|(_, [below, _])| (1..1_u64 << 32).contains(&below))
}

pub(super) fn width(id: &str) -> &'static str {
    fence(id).map_or("0", |(width, _)| width)
}

/// The support that the supplied record states for its only attempt.
pub(super) fn support(id: &str) -> [&'static str; 2] {
    if let Some(ends) = whole::support(id) {
        return ends;
    }
    match id {
        "TargetFirst" => ["5/4", "24"],
        // It selects zero even where the fence of Evaluate passes (´verif:pnwidth:delivery´).
        _ if terms(id).is_some() && open(id) => ["0", "4"],
        "V29" | "TrialFirst" | "TrialRoot" | "NoAttempt" => ["0", "1"],
        "V26" => ["0", "2"],
        "X24" => ["1", "2"],
        "Straddle" | "LargeUnit" | "WideSupport" | "BigWall" => ["0", "4"],
        _ if open(id) && id != "Q10-Zero" => ["5/4", "24"],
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
        // The cell at 32 bits straddles one here, so Evaluate goes on to 48 (´verif:pnwidth:verdict´).
        Operation::Evaluate if id != "SettledStraddle" => (coarse, 32),
        Operation::Evaluate | Operation::Check => (fine, 48),
    };
    Some(cell(below, bits))
}

/// From one multiple of 1/2ᵇ to the next, where b is the number of bits.
pub(super) fn cell(below: u64, bits: u32) -> Support {
    let end = |n: u64| {
        let shift = n.trailing_zeros().min(bits);
        let above = n >> shift;
        if shift == bits {
            above.to_string()
        } else {
            format!("{above}/{}", 1_u64 << (bits - shift))
        }
    };
    range(&end(below), &end(below + 1))
}

/// Both calls on the rows whose fence passes, or on all others.
fn compared(passes: bool) -> Runs {
    let mut runs = Runs::default();
    for row in ROWS.iter().filter(|row| positive(row.id) == passes) {
        runs.row(row.id, || {
            let (c, r) = inputs::input(row.id);
            let mut calls = Runs::default();
            registrations::pair_row(&mut calls, row, &c, &r);
            calls.finish();
        });
    }
    runs
}

/// Claim: Behind a passed fence Evaluate goes down from the lower edge, and Check recovers the same price from the Trial
/// that comes out (´alg:pnwidth:probe´), (´verif:pnwidth:delivery´).
/// Evidence: The five prices after a pass, and two epochs with one act too many (´verif:pnwidth:order´). Every row asks for
/// activations, so they run beside the others.
/// ´test:unit:verdicts-after-a-pass´
#[test]
fn verdicts_after_a_pass() {
    compared(true).finish();
}

/// Claim: Exact prices, undecided branches and policy barriers have different public evidence (´alg:pnwidth:show´).
/// Evidence: Both answers on the hand record, Check again on the record that Evaluate delivers, and one changed field at a
/// time in a copy of the schedule by hand (´verif:pnwidth:lead´) (´verif:pnwidth:delivery´).
/// ´test:unit:first-verdicts´
#[test]
fn first_verdicts() {
    let mut runs = compared(false);
    for &(name, id, field, reason) in CHANGES {
        runs.row(name, || altered(name, id, field, reason));
    }
    runs.finish();
}

// The place and the reason that refuse each changed copy (´verif:pnwidth:lead´).
const CHANGES: &[(&str, &str, &str, &str)] = &[
    ("Boundary", "Edge", "Epoch.schedule", "hold"),
    ("Branch", "Lead", "Epoch.schedule", "identity"),
    ("SamePair", "Touch", "Epoch.schedule", "identity"),
    ("Ideal", "Lead", "Epoch.schedule", "identity"),
    ("Wall", "Lead", "Epoch.schedule", "identity"),
    ("OldHold", "Edge", "Epoch.schedule", "hold"),
    ("Numeraire", "Lead", "Epoch.schedule", "identity"),
    ("OldStep", "Lead", "Epoch.schedule", "identity"),
    ("Policy", "Lead", "Epoch.schedule", "identity"),
    ("PriceDate", "Lead", "Epoch.schedule", "identity"),
    ("Price", "Lead", "Epoch.schedule.price", "identity"),
    ("PriceHigh", "Lead", "Epoch.schedule.price", "identity"),
    ("OtherTarget", "UpToGrid", "Epoch.schedule", "identity"),
    ("OtherE", "UpToGrid", "Epoch.schedule", "identity"),
    ("OtherLaw", "UpToGrid", "Epoch.schedule", "identity"),
    ("OldIdeal", "UpToGrid", "Epoch.schedule", "identity"),
    ("IdealAsNumber", "UpToGrid", "Epoch.schedule", "identity"),
];

/// The row itself has shown that both calls give the schedule by hand. So the copy is made of that, without another call.
fn altered(name: &str, id: &str, field: &'static str, reason: &'static str) {
    let original = assessment::schedule(id);
    let mut changed = original.clone();
    let proof = edit_copy(name, &mut changed, &original);
    let fault = evaluate::tests::certify_copy(&inputs::input(id).0, &original, &changed);
    assert_eq!(fault.operation, Operation::Evaluate);
    assert_eq!(
        (fault.kind, fault.origin, fault.phase),
        (
            FaultKind::BackendFailure,
            Origin::Backend,
            super::super::account::Phase::Verification
        )
    );
    assert_eq!((fault.place, fault.reason.code()), (replay::place(field, None), reason));
    assert_eq!(
        fault.witness.as_deref(),
        Some(&Witness {
            within: None,
            shown: proof
        })
    );
}

fn edit_copy(name: &str, copy: &mut Schedule, proof: &Schedule) -> Shown {
    use inputs::{s, t};
    let pair = |expected, actual| Shown::Both {
        expected: Some(expected),
        actual: Some(actual),
    };
    let values = |x: &Value, y: &Value| pair(Operand::Value(x.clone()), Operand::Value(y.clone()));
    match name {
        "Boundary" => {
            copy.boundary = t();
            pair(Operand::Key(s()), Operand::Key(t()))
        }
        "Branch" | "SamePair" => {
            copy.branch = key(7, if name == "Branch" { "hold" } else { "cap" });
            pair(Operand::Key(proof.branch.clone()), Operand::Key(copy.branch.clone()))
        }
        "Ideal" => {
            let mut ideal = proof.wall.clone();
            ideal.number = fraction("9/100");
            copy.ideal = Ideal::Rational(ideal);
            pair(Operand::Ideal(proof.ideal.clone()), Operand::Ideal(copy.ideal.clone()))
        }
        "OtherTarget" | "OtherE" | "OtherLaw" | "OldIdeal" | "IdealAsNumber" => {
            let Ideal::Inverse(equation) = &mut copy.ideal else {
                panic!("{name} needs an inverse")
            };
            match name {
                "OtherTarget" => equation.target = fraction("3/2"),
                "OtherE" => equation.bleed = fraction("1/200"),
                "OtherLaw" => equation.gain = key(7, "WallGainX"),
                "OldIdeal" => equation.vintage = t(),
                _ => copy.ideal = Ideal::Rational(ratio("79/925", &s())),
            }
            pair(Operand::Ideal(proof.ideal.clone()), Operand::Ideal(copy.ideal.clone()))
        }
        "Wall" => {
            copy.wall.number = fraction("9/100");
            values(&proof.wall, &copy.wall)
        }
        "OldHold" => {
            copy.wall.vintage = s();
            values(&proof.wall, &copy.wall)
        }
        "Numeraire" => {
            copy.numeraire.number = fraction("3");
            values(&proof.numeraire, &copy.numeraire)
        }
        "OldStep" => {
            copy.floor.vintage = t();
            values(&proof.floor, &copy.floor)
        }
        "Policy" => {
            copy.policy.vintage = s();
            values(&proof.policy, &copy.policy)
        }
        "PriceDate" => {
            copy.price.vintage = t();
            values(&proof.price, &copy.price)
        }
        "Price" | "PriceHigh" => {
            let (n, relation) = if name == "Price" {
                ("9/50", Relation::GreaterEqual)
            } else {
                ("181/1000", Relation::LessEqual)
            };
            copy.price.number = fraction(n);
            Shown::Compared(vec![assessment::test(
                None,
                copy.price.clone(),
                relation,
                proof.price.clone(),
                false,
            )])
        }
        _ => unreachable!(),
    }
}
