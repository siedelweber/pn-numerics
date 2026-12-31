//! Powers and amounts over several hops (´sec:pnwidth:four´).
use super::super::whole::op;
use super::*;

/// The exact numbers of A, B, C and D stand inside their pairs, and no pair is wider than 2⁻⁴⁰ (´verif:pnwidth:rolling´).
fn around(answer: &Answer, want: [&str; 3]) {
    let Images(rows) = answer else { panic!("{answer:?}") };
    assert_eq!(rows.len(), 4);
    for (k, column) in want.iter().enumerate() {
        for (row, number) in rows.iter().zip(column.split(' ')) {
            let Pair { lower, upper } = &row[k];
            ascending(&[&lower.0, number, &upper.0]);
            ascending(&[&op(&upper.0, '-', &lower.0), "1/1099511627776"]);
        }
    }
}

/// Claim: Each root keeps both ends and each prefix advances both channels (´verif:pnwidth:roots´),
/// (´verif:pnwidth:rolling´), (´verif:pnwidth:mixture´), (´verif:pnwidth:four-map´).
/// Evidence: The scores are compared after every call, because a rounded root can disappear in the final ratio. Three
/// arrivals distinguish a running sum, and one person alone the roundings before the first hop.
/// ´claim:pnwidth:four-passes´
/// ´test:unit:four-passes´
#[test]
fn four_passes() {
    // At each call AB, AD and both ends of DC.
    let keys = [
        [3_448_297_181_u64, 3_855_527_609, 2_586_222_885, 2_586_222_887],
        [3_848_418_327, 4_069_319_966, 2_886_313_745, 2_886_313_746],
        [4_065_566_486, 4_180_621_505, 3_049_174_864, 3_049_174_866],
        [4_178_692_989, 4_237_408_718, 3_134_019_741, 3_134_019_743],
    ]
    .map(|[ab, ad, low, high]| {
        let (ab, ad) = (format!("{ab}@32 {}@32", ab + 1), format!("{ad}@33 {}@33", ad + 1));
        let text = format!("AA 2, AB {ab}, AC {ab}, AD {ad}, BB 2, BC {ab}, CC 2, DC {low}@30 {high}@30, DD 2");
        Scores(edges(&text))
    });
    let keys = Steps(keys.into());
    // Amounts, counts and quotients, each for A, B, C and D.
    #[rustfmt::skip]
    let chain = [
        ("OneStep", "1", ["4/3 2/3 0 0", "4/3 8/3 2 1", "1 1/4 0 0"]),
        ("TwoSteps", "0 1", ["8/9 8/9 2/9 0", "8/9 26/9 20/9 1", "1 4/13 1/10 0"]),
        ("ThreeSteps", "0 0 1", ["16/27 8/9 4/9 2/27", "16/27 26/9 22/9 29/27", "1 4/13 2/11 2/29"]),
        ("FourSteps", "0 0 0 1", ["32/81 64/81 16/27 2/9", "32/81 226/81 70/27 11/9", "1 32/113 8/35 2/11"]),
        ("AllFour", "1/2 1/4 1/8 1/8", ["82/81 62/81 5/27 1/27", "82/81 224/81 59/27 28/27", "1 31/112 5/59 1/28"]),
    ];
    #[rustfmt::skip]
    let small: [(Passed<'_>, &str); 3] = [
        (("TwoWays", "2", &[["6", "5", "1/4"], ["3", "7", "1"]], "AA 1, AB 3, BA 2, BB 1",
            &[["3 4", "7 10", "9/32 5/8"], ["1 11/8", "11/4 9/2", "7/32 1/2"]]), "3/4 1/4"),
        (("ThreeInARow", "2", &[["4", "8", "1"], ["2", "6", "1"], ["2", "1", "1"]],
            "AA 7/4, AB 7, AC 3/2, BB 1, BC 1, CC 3/2 13/8",
            &[["15/128 13/64", "15/32 13/16", "9/64 7/16"], ["9/8 7/4", "5 8", "9/64 3/8"],
                ["15/8 13/4", "11/2 11", "5/32 5/8"]]), "1/3 2/3"),
        (("Alone", "5", &[["17", "19", "3/5"]], "AA 1", &[["11/4 15/4", "16 22", "1/8 15/64"]]), "1"),
    ];
    let both = "297201109993806@48 297201109993816@48";
    let end = images(&[
        [both, both, "281474976710646@48 281474976710666@48"],
        [
            "406486331782822@48 406486331782836@48",
            "547223820138148@48 547223820138164@48",
            "209083973615918@48 209083973615932@48",
        ],
    ]);
    let joined = [
        252_675_857_385_816_u64,
        266_686_953_323_588,
        273_981_210_990_448,
        277_702_817_743_525,
    ]
    .map(|ab| Scores(edges(&format!("AA 2, AB {ab}@48 {}@48, BB 1", ab + 1))));
    let joined = Steps(joined.into_iter().chain([end]).collect());
    let mut runs = Runs::default();
    for half in [Evaluate, Check] {
        let mut row = |name: &str, f: &dyn Fn()| runs.row(&format!("{name} {half:?}"), f);
        let root = |pair: &str, storage: u64, work: u64| {
            let next = if half == Evaluate { forward::next } else { check::probe::next };
            let mut a = opened(half, storage, work);
            let result = next(&mut a, 64, &interval(pair));
            closed(half, a, result)
        };
        row("OneNumber", &|| {
            assert_eq!(root("1/256", SPACE, WORK).result, Ok(Some(interval("1/16"))));
        });
        row("TwoEnds, RootLastWork, RootLastByte", &|| {
            let ends = |storage, work| root("1/4 9/16", storage, work);
            limits(&ends, &Some(interval("1/2 3/4")), EXPRESSION);
        });
        row("TwoKeys", &|| {
            let bases = edges("AA 2, AB 1, AC 1, AD 1/2, BB 2, BC 1, CC 2, DC 3, DD 2");
            assert_eq!(run(half, 32, Tilt(&bases, "1/3", &["1/2", "1/8", "1/4", "1"], 4)), keys);
        });
        for (name, masses, want) in chain {
            row(name, &|| {
                let people = [["4", "2", "1"], ["0", "2", "0"], ["0", "2", "0"], ["0", "1", "0"]];
                let scores = edges("AA 2, AB 1, BB 2, BC 1, CC 2, CD 1, DD 1");
                around(&run(half, 48, Walk("2", &people, &scores, masses, &[])), want);
            });
        }
        for ((name, unit, people, scores, want), masses) in small {
            row(name, &|| {
                let pass = |storage, work| ask(half, 4, Walk(unit, people, &edges(scores), masses, &[]), storage, work);
                // MapLastWork and MapLastByte.
                if name == "TwoWays" {
                    limits(&pass, &images(want), AT);
                } else {
                    assert_eq!(pass(SPACE, WORK).result, Ok(images(want)));
                }
            });
        }
        row("BeforeTheHull", &|| {
            let people = [["4", "2", "1"], ["1", "1", "1/2"]];
            let bases = edges("AA 2, AB 1, BB 1");
            let masses = "1/2 1/4 1/8 1/8";
            assert_eq!(run(half, 48, Walk("2", &people, &bases, masses, &["1", "1/2"])), joined);
        });
    }
    runs.finish();
}
