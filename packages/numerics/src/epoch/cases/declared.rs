//! Epochs whose present or next price lies on a declared grid (´tab:pnwidth:delivery-cases´).
use super::*;
use Conclusion::Valid;
use registrations::Row;
use write_limits::SMALL;

/// Origin, quantum and limit in one metric, or Exact.
pub(super) type Form = Option<(Metric, [&'static str; 3])>;
pub(super) const EXACT: Form = None;
pub(super) const GRID: Form = price("0", "1/500", "1/500");

// Justified: Exact is the other form in the same column.
#[allow(clippy::unnecessary_wraps)]
pub(super) const fn price(origin: &'static str, quantum: &'static str, limit: &'static str) -> Form {
    Some((Metric::Price, [origin, quantum, limit]))
}
// Justified: as above.
#[allow(clippy::unnecessary_wraps)]
pub(super) const fn wall(origin: &'static str, quantum: &'static str, limit: &'static str) -> Form {
    Some((Metric::Wall, [origin, quantum, limit]))
}

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    Row::new("PriceCap", "OK", "OK", "", &[None], "–", ""),
    Row::new("WallCap", "OK", "OK", "", &[None], "–", ""),
    Row::new("ShiftedWallCap", "OK", "OK", "", &[None], "–", ""),
    Row::new("Refused", "Barrier", "Barrier", "controller.next_policy", &[None], "–", "next policy"),
    Row::new("SplitOpen", "Open", "Open", "present.wall", &[None], "–", "selection"),
    // Evaluate selects rung one here and Check on the record by hand rung zero, with one winner (´verif:pnwidth:inverse´)
    Row::new("DownToGrid", "OK", "OK", "", &[None], "++ ++ +", ""),
    // WallFloor with A and B exchanged and every amount in a coin of 1/370
    Row::new("WallFloorCoin", "OK", "OK", "", &[None], "–", ""),
];
/// `write_limits` compares these two, because it measures what they spend.
#[rustfmt::skip]
pub(super) const MEASURED: &[Row] = &[
    Row::new("UpToGrid", "OK", "OK", "", &[None], "–", ""),
    Row::new("WallFloor", "OK", "OK", "", &[None], "–", ""),
];

/// A row, the row that has its books, its numbers as in `write::terms`, the branch with ideal and wall, and the present and the
/// next Representation.
type Epoch = (&'static str, &'static str, [&'static str; 6], [&'static str; 3], [Form; 2]);
#[rustfmt::skip]
const EPOCHS: &[Epoch] = &[
    ("PriceCap", "Lead", ["41/500", "41/250", "2", "2", "", "9/50"], ["cap", "451/5000", "9/100"], [EXACT, GRID]),
    ("WallCap", "Lead", ["41/500", "41/250", "2", "2", "", "22/125"], ["cap", "451/5000", "11/125"], [GRID, wall("0", "1/250", "1/250")]),
    ("ShiftedWallCap", "Three", ["41/500", "41/250", "2", "3", "", "267/1000"], ["cap", "451/5000", "89/1000"], [EXACT, wall("101/1000", "1/250", "1/250")]),
    ("UpToGrid", "UpInverse", ["3/37", "3/37", "1", "1", "", "79/925"], ["inverse", "40/27", "79/925"], [EXACT, price("4/37", "1/3700", "1/3700")]),
    ("Refused", "Lead", ["41/500", "41/250", "2", "2", "89/1000", ""], ["cap", "451/5000", "9/100"], [EXACT, price("0", "1/500", "1/400")]),
    ("SplitOpen", "SplitOpen", ["3/37", "3/37", "1", "1", "", ""], ["", "", ""], [EXACT, price("209/2500", "1/200", "1/200")]),
    ("DownToGrid", "DownInverse", ["1/10", "1/10", "1", "1", "", "93/1000"], ["inverse", "27/20", "93/1000"], [EXACT, price("0", "3/1000", "3/1000")]),
    ("WallFloor", "WallFloor", ["87/1000", "87/500", "2", "3", "17/200", "51/200"], ["floor", "3/37", "17/200"], [price("1/5", "1/500", "1/300"), wall("101/1000", "1/250", "1/200")]),
    ("WallFloorCoin", "WallFloorCoin", ["87/1000", "3219/50", "740", "1110", "17/200", "1887/20"], ["floor", "3/37", "17/200"], [price("74", "37/50", "37/30"), wall("101/1000", "1/250", "1/200")]),
];

pub(super) fn find(id: &str) -> Option<&'static Epoch> {
    EPOCHS.iter().find(|row| row.0 == id)
}

/// Whether the supplied record already holds the range that Evaluate has to find.
pub(super) fn own(id: &str) -> bool {
    write::open(id) && !write::positive(id) && find(id).is_some() && registrations::named(id).eval == "OK"
}

/// Declares this form. The common fields and all dates stay (´alg:pnwidth:declare´).
pub(super) fn declare(r: &mut Representation, form: &Form) {
    let Some((metric, [origin, quantum, limit])) = form else {
        return;
    };
    if *metric == Metric::Wall {
        sound::wall_metric(r);
    }
    r.limit.number = fraction(limit);
    let grid = base::with_grid(r);
    grid.origin.number = fraction(if *origin == "2^4095" { &BOUNDARY[0] } else { origin });
    grid.quantum.number = fraction(quantum);
}

/// Present wall, price and numeraire of an epoch without acts, and its next numeraire (´ex:pncase:empty´).
pub(super) type Nobody = [&'static str; 4];
pub(super) const HOLD: Nobody = ["41/500", "41/250", "2", "2"];
const FLOOR: Nobody = ["87/1000", "87/500", "2", "2"];

pub(super) fn epoch([wall, price, unit, next]: Nobody, [now, later]: [&Form; 2]) -> Causes {
    let mut c = base();
    c.present.wall.number = fraction(wall);
    supplied(&mut c).number = fraction(price);
    c.present.numeraire.number = fraction(unit);
    c.controller.next_numeraire.number = fraction(next);
    declare(&mut c.present.representation, now);
    declare(&mut c.controller.next_representation, later);
    c
}

const NEXT: &str = "controller.next_representation";
#[rustfmt::skip]
const NOBODY: &[(&str, Nobody, [Form; 2], Expect)] = &[
    ("PriceFloor", FLOOR, [EXACT, GRID], delivered()),
    ("OnePrice", ["1/10", "1/5", "2", "2"], [EXACT, price("0", "19/1000", "19/1000")], delivered()),
    ("RepricedHold", ["41/500", "41/250", "2", "3"], [EXACT, GRID], delivered()),
    ("RepricedHoldCoin", ["41/500", "1517/25", "740", "1110"], [EXACT, price("0", "37/50", "37/50")], delivered()),
    ("StepStays", ["1/5", "2/5", "2", "2"], [EXACT, price("2/5", "3/100", "3/100")], delivered()),
    ("LeavesGrid", FLOOR, [GRID, EXACT], delivered()),
    ("FloorGap", FLOOR, [EXACT, price("0", "1/40", "1/40")], expect(NEXT, None, Why::Gap)),
    ("HoldGap", ["41/500", "41/250", "2", "21/10"], [GRID, GRID], expect(NEXT, None, Why::Gap)),
    ("LongOrigin", FLOOR, [EXACT, wall("2^4095", "1/250", "1/250")], expect(NEXT, None, Why::HoldSize)),
];

/// Compares both calls where storage has no room for a reservation. Returns the bytes they read and what Check concludes.
fn both(c: &Causes, e: Expect) -> ([u64; 2], Conclusion) {
    let r = record(c);
    let answer = evaluate::run(c, SMALL);
    verify_eval(c, e, &answer);
    let replay = check::run(c, &r, SMALL);
    verify_check(c, &r, e, &replay);
    (
        [answer.receipt.usage.read, replay.receipt.usage.read],
        replay.result.conclusion,
    )
}

/// The epoch that follows this Schedule. Its present grid is a declaration of its own, and its next price is Exact.
fn admission(plan: &Schedule, price: PriceForm, form: &Form) -> Causes {
    let mut c = base();
    fields::exchange_dates(&mut c);
    let current = &c.frame.current;
    let renewed = |v: &Value| Value {
        vintage: current.clone(),
        ..v.clone()
    };
    c.present.wall = renewed(&plan.wall);
    c.present.policy = renewed(&plan.policy);
    c.present.numeraire = plan.numeraire.clone();
    c.present.price = price;
    c.controller.next_numeraire.number = fraction("2");
    declare(&mut c.present.representation, form);
    c
}

/// Claim: On a grid a delivery keeps the ideal beside the chosen pair, and a split that stays open, a step without a price
/// and a refused policy deliver nothing (´alg:pnwidth:schedule´), (´tab:pnwidth:price´).
/// Evidence: Schedules, Barriers and ordered comparisons by hand in both metrics, up, down and at the floor
/// (´verif:pnwidth:delivery´).
/// ´test:unit:grid-gains´
#[test]
fn grid_gains() {
    registrations::every(ROWS);
}

/// Claim: A grid needs no reservation at zero width, and the next epoch accepts the delivered pair on any grid that has it
/// (´alg:pnwidth:declarations´). Only the texts of a grid change what is read (´tab:pnfirst:charges´).
/// Evidence: Epochs without acts, three of them behind the Schedule that Check returns for a hold. The six texts of the
/// second declaration have twelve bytes more, and Check reads the causes twice.
/// ´test:unit:grid-epochs´
#[test]
fn grid_epochs() {
    let mut runs = Runs::default();
    for (id, numbers, [now, next], e) in NOBODY {
        runs.row(id, || drop(both(&epoch(*numbers, [now, next]), *e)));
    }
    runs.row("Bytes", || {
        let read = |now, next| both(&epoch(HOLD, [now, next]), delivered()).0;
        let [one, two] = read(&GRID, &GRID);
        let long = read(&price("2/5", "1/1000", "11/500"), &price("-1/500", "1/2500", "111/500"));
        assert_eq!(long, [one + 12, two + 24]);
    });
    let mut hold = None;
    runs.row("PriceHold", || {
        hold = Some(both(&epoch(HOLD, [&EXACT, &GRID]), delivered()).1);
    });
    if let Some(Valid { schedule: plan, .. }) = hold {
        let given = || PriceForm::Supplied(plan.price.clone());
        for (id, price, form) in [
            ("NextSupplied", given(), &GRID),
            ("NextRecovered", PriceForm::RecoverFromProduct, &GRID),
            ("NextInWall", given(), &wall("1/500", "1/100", "1/100")),
        ] {
            runs.row(id, || drop(both(&admission(&plan, price, form), delivered())));
        }
    }
    runs.finish();
}
