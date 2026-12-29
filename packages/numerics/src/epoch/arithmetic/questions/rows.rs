//! Literal inputs and independent results (´tab:pnfirst:controls´).
use super::{
    AMPLE,
    Entry::{self, C, H, Q, R, W},
    Expect::{self, *},
    Row,
    reports::Change::*,
};
use crate::epoch::values::{Node::*, *};
use nrz_cas::{
    Location,
    enclosure::{
        EnclosureCertificate, EnclosureLaw,
        EnclosureOutcome::{self, Bound, Exhausted, Proved, Refuted, Undecided},
        UndecidedReason::{DomainBoundary, Straddle},
    },
    limits::Budget,
    proof::LemmaSchema,
};

const X: [&str; 2] = ["1", "2"];
const Y: [&str; 2] = ["5", "7"];
const Z: [&str; 2] = ["-3/7", "1/5"];

// Least and greatest width at each precision. An answer that is not exact at 32 or 64 is at least one
// step of its presentation wide.
const AT_16: [&str; 2] = ["0", "1/65536"];
const AT_32: [&str; 2] = ["1/17179869184", "1/4294967296"];
const AT_64: [&str; 2] = ["1/73786976294838206464", "1/18446744073709551616"];

fn f(text: &str) -> Fraction {
    Fraction(text.into())
}
fn lit(text: &str) -> Node {
    Literal(f(text))
}
fn pow(base: u32, exponent: &str) -> Node {
    PositivePower(Power {
        base,
        exponent: f(exponent),
    })
}
fn sub(minuend: u32, subtrahend: u32) -> Node {
    Subtract(Difference { minuend, subtrahend })
}
fn mul(left: u32, right: u32) -> Node {
    Multiply(Product { left, right })
}
fn add(left: u32, right: u32) -> Node {
    Add(Sum { left, right })
}
fn div(dividend: u32, divisor: u32) -> Node {
    Divide(Quotient { dividend, divisor })
}

fn boxed<const P: usize, const N: usize>(pairs: [[&str; 2]; P], nodes: [Node; N]) -> Question {
    let pairs = pairs.map(|[lower, upper]| Pair {
        lower: f(lower),
        upper: f(upper),
    });
    Question {
        pairs: pairs.into(),
        nodes: nodes.into(),
        goal: Goal::Width,
    }
}
fn q<const N: usize>(nodes: [Node; N]) -> Question {
    boxed([], nodes)
}
fn less(mut question: Question, t: &str) -> Question {
    question.goal = Goal::LessThan(f(t));
    question
}
fn difference(a: [&str; 2], b: [&str; 2]) -> Question {
    less(boxed([a, b], [Variable(0), Variable(1), sub(0, 1)]), "0")
}
fn two(operation: Node) -> Question {
    q([lit("8"), lit("2"), operation])
}
fn chain() -> Question {
    q([lit("8"), lit("2"), sub(0, 1), div(2, 1)])
}
fn wide() -> Question {
    boxed([Z], [Variable(0)])
}
fn edge() -> Question {
    boxed([["1", "65537/65536"]], [Variable(0)])
}
fn missing() -> Question {
    q([lit("1/18446744073709551616"), mul(0, 0), Logarithm(1)])
}

fn point(value: &'static str) -> Expect {
    Contains([value; 2], AT_16, None)
}
fn row(name: &'static str, entry: Entry, question: Question, visits: u64, expect: Expect) -> Row {
    Row {
        name,
        question,
        visits,
        entry,
        expect,
        work: AMPLE,
    }
}
impl Row {
    fn left(self, work: u64) -> Self {
        Self { work, ..self }
    }
}

pub(super) fn table() -> Vec<Row> {
    [
        requests(),
        admission_stops(),
        operations(),
        comparisons(),
        changed_reports(),
        question_stops(),
        single_questions(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn requests() -> Vec<Row> {
    let offset = boxed([X, Y], [lit("8"), Variable(1), sub(1, 0)]);
    // Node 1 is neither the first node nor the one before any operation.
    let links = q([
        lit("9"),
        lit("4"),
        lit("5"),
        Negate(1),
        Logarithm(1),
        Exponential(1),
        Sigmoid(1),
        Tanh(1),
        SquareRoot(1),
        pow(1, "3/2"),
    ]);
    vec![
        row("AskBox", Q, difference(X, Y), 5, Request),
        row("AskChain", Q, chain(), 4, Request),
        row("AskPower", Q, q([lit("9"), SquareRoot(0), pow(1, "2")]), 3, Request),
        row("AskOffset", Q, offset, 5, Request),
        row("AskLinks", Q, links, 10, Request),
    ]
}

fn admission_stops() -> Vec<Row> {
    let large = format!("1{}", "0".repeat(1300));
    vec![
        row("AskEmpty", H, boxed([X], []), 0, Identity).left(0),
        row("AskShort", H, chain(), 0, Visits(4)).left(3),
        row("AskRace", H, q([Negate(0)]), 0, Visits(1)).left(0),
        row("AskPair", H, boxed([X, Y], [Variable(2)]), 3, Identity),
        row("AskSelf", H, less(q([Negate(0)]), &large), 1, Identity),
        row("AskAhead", H, q([Negate(1), lit("8")]), 2, Identity),
        row("AskFirst", H, q([pow(0, &large)]), 1, Identity),
        row("AskDry", H, q([lit("8"), Negate(1)]), 2, Loan).left(2),
        row("AskSize", H, boxed([["0", &large]], [Negate(0)]), 2, Size),
        row("AskSpent", H, chain(), 4, Spent),
    ]
}

fn operations() -> Vec<Row> {
    // At this pin no presentation grid point at p=16 splits any of these three brackets.
    let exp = Contains(["2718281828/1000000000", "2718281829/1000000000"], AT_16, None);
    let sigmoid = Contains(["731058578/1000000000", "731058579/1000000000"], AT_16, None);
    let tanh = Contains(["761594155/1000000000", "761594156/1000000000"], AT_16, None);
    let mixed = q([lit("1"), Logarithm(0), Exponential(1), SquareRoot(2), Negate(3)]);
    // The root stands once on each side of every operation and on no other way to the target.
    let carry = q([
        lit("1"),
        SquareRoot(0),
        add(1, 0),
        add(0, 2),
        sub(3, 0),
        sub(0, 4),
        mul(5, 0),
        mul(0, 6),
        div(7, 0),
        div(0, 8),
    ]);
    vec![
        row("LeafSign", H, q([lit("-3/7")]), 1, point("-3/7")),
        row("OpSum", H, two(add(0, 1)), 3, point("10")),
        row("OpProduct", H, two(mul(0, 1)), 3, point("16")),
        row("OpMinus", H, two(sub(0, 1)), 3, point("6")),
        row("OpDivide", H, two(div(0, 1)), 3, point("4")),
        row("OpPower", H, q([lit("8"), pow(0, "2")]), 2, point("64")),
        row("OpNeg", H, q([lit("1"), Negate(0)]), 2, point("-1")),
        row("OpLog", H, q([lit("1"), Logarithm(0)]), 2, point("0")),
        row("OpRoot", H, q([lit("9"), SquareRoot(0)]), 2, point("3")),
        row("OpExp", H, q([lit("1"), Exponential(0)]), 2, exp),
        row("OpSig", H, q([lit("1"), Sigmoid(0)]), 2, sigmoid),
        row("OpTan", H, q([lit("1"), Tanh(0)]), 2, tanh),
        row("OpMixed", H, mixed, 5, point("-1")),
        row("OpUnused", H, q([lit("1"), Exponential(0), lit("8")]), 3, point("8")),
        row("OpCarry", H, carry, 10, point("-1")),
    ]
}

fn comparisons() -> Vec<Row> {
    let third = less(q([lit("1/3")]), "68719476733/206158430208");
    let square = q([lit("1/8192"), mul(0, 0), lit("1024"), mul(1, 2), lit("1/3"), add(3, 4)]);
    let small = q([lit("1/262144"), mul(0, 0), pow(1, "2"), Negate(2)]);
    let below = Contains(["-1/4722366482869645213696"; 2], AT_32, None);
    let over = boxed([["1", "262149/262144"]], [Variable(0)]);
    vec![
        row("LeafBox", H, less(wide(), "1"), 2, Box),
        row("LessBox", H, difference(X, Y), 5, Negative),
        row("LessTouch", H, difference(X, ["2", "3"]), 5, Precision),
        // Whole ends stay exact at the pin. The later widths below depend on its outward grid.
        row("LessEqual", H, difference(["2", "3"], X), 5, Equal),
        row("LessLater", H, third, 1, Contains(["1/3"; 2], AT_64, Some(false))),
        row("WidthEdge", H, edge(), 2, Ends("1", "65537/65536")),
        row("WidthOver", H, over, 2, Precision),
        row("WidthLater", H, square, 6, Contains(["65539/196608"; 2], AT_32, None)),
        // At the pin the square first separates at 32 here, and never in MissLast.
        row("MissLater", H, small, 4, below),
        row("MissLast", H, missing(), 3, Precision),
        row("WidthLast", H, wide(), 2, Precision),
        row("CopyBoth", H, chain(), 4, Storage),
    ]
}

type Edit = fn(&mut EnclosureCertificate, &mut [LemmaSchema], &mut Budget);

/// One change each to the certificate of `OpTan`, to its three schemas or to the loan. Only the first may pass.
pub(super) static CHANGES: [(&str, Edit); 13] = [
    ("unchanged", |_, _, _| {}),
    ("grid 4097", |c, _, _| c.grid = 4097),
    ("presentation 16", |c, _, _| c.presentation = 16),
    ("version 2", |c, _, _| c.version = 2),
    ("law SigmoidCompose", |c, _, _| c.law = EnclosureLaw::SigmoidCompose),
    ("last schema sigmoid", |_, s, _| s[2].name = "enclosure.sigmoid-compose"),
    ("both SigmoidCompose", |c, s, _| {
        c.law = EnclosureLaw::SigmoidCompose;
        s[2].name = "enclosure.sigmoid-compose";
    }),
    ("both PositivePower", |c, s, _| {
        c.law = EnclosureLaw::PositivePower;
        s[2].name = "enclosure.positive-power";
    }),
    ("first schema exp", |_, s, _| s[0].name = "enclosure.exp-taylor"),
    ("first schema version 2", |_, s, _| s[0].version = 2),
    ("middle schema version 2", |_, s, _| s[1].version = 2),
    ("last schema version 2", |_, s, _| s[2].version = 2),
    // The law needs both nodes, since a power below the tangent would change it. Each visit costs a unit.
    ("one unit left", |_, _, loan| {
        let left = loan.limits().work - loan.usage().work;
        loan.work(left - 1, Location::new("question")).unwrap();
    }),
];

fn changed_reports() -> Vec<Row> {
    let unseparated = Undecided(DomainBoundary);
    let straddle = Outcome(unseparated, Undecided(Straddle));
    let mut rows = vec![
        row("BadOutcome", R(Outcome(Proved, Refuted)), difference(X, Y), 5, Negative),
        row("BadOutcome", R(Outcome(Proved, unseparated)), difference(X, Y), 5, Negative),
        row("BadNeighbour", R(Target), difference(X, Y), 5, Identity),
        row("BadNeighbour", R(Context), difference(X, Y), 5, Identity),
        row("BadNeighbour", R(Coordinates), difference(X, Y), 5, Identity),
        row("BadNeighbour", R(GoalOnly), difference(X, Y), 5, Identity),
        row("BadMissing", R(Outcome(unseparated, unseparated)), missing(), 3, Next),
        row("BadMissing", R(straddle), missing(), 3, Identity),
        row("BadMissing", R(Missing), two(add(0, 1)), 3, Identity),
        row("BadRounds", R(Rounds(0)), two(add(0, 1)), 3, Identity),
        row("BadRounds", R(Rounds(2)), two(add(0, 1)), 3, Identity),
        row("BadPrint", R(Print), two(add(0, 1)), 3, Identity),
        row("BadFlag", R(Flag(true)), difference(X, Y), 5, Identity),
        row("BadFlag", R(Flag(false)), edge(), 2, Identity),
    ];
    rows.extend(CHANGES.map(|(change, _)| {
        let tangent = q([lit("1"), Tanh(0)]);
        let expect = match change {
            "one unit left" => Debit(1),
            _ => Certificate(change == "unchanged"),
        };
        row("BadCertificate", C(change), tangent, 2, expect)
    }));
    rows
}

fn question_stops() -> Vec<Row> {
    let square = format!("1{}", "0".repeat(1200));
    let interrupted = Outcome(Proved, EnclosureOutcome::Interrupted);
    vec![
        row("StopLoan", H, wide(), 2, Loan),
        row("StopSize", H, q([lit(&square), mul(0, 0)]), 2, Size),
        row("StopDomain", H, q([lit("-1"), Logarithm(0)]), 2, Refusal),
        row("StopDivideZero", H, q([lit("1"), lit("0"), div(0, 1)]), 3, Refusal),
        row("StopUnsupported", H, q([lit("8"), Exponential(0)]), 2, Unsupported),
        row("StopFault", R(Work(7)), difference(X, Y), 5, Debit(7)),
        row("StopRun", R(interrupted), difference(X, Y), 5, Interrupted),
        row("StopEmpty", R(Outcome(Bound, Exhausted)), two(div(0, 1)), 3, Identity),
    ]
}

/// One precision and no second try (´tab:pnwidth:once´). For h=1/2^(g+2) the two variables end at 4h, which is still
/// narrow enough, and at 5h.
fn single_questions() -> Vec<Row> {
    let one = || q([lit("1")]);
    let hidden = q([lit("1/68719476736"), mul(0, 0), Logarithm(1)]);
    let mut rows = vec![
        row("ForeignGoal", W(64), less(one(), "2"), 0, Identity).left(0),
        row("OldRound", W(16), one(), 0, Identity).left(0),
        row("DeepRoot", W(160), q([lit("9"), SquareRoot(0)]), 2, Ends("3", "3")),
        row("HiddenPositive", W(48), hidden, 3, Next),
        row("EmptyPurse", W(64), one(), 0, Visits(1)).left(0),
        row("SingleByte", W(64), one(), 1, Storage),
    ];
    for (g, enough, wide) in [
        (48, "1/281474976710656", "5/1125899906842624"),
        (64, "1/18446744073709551616", "5/73786976294838206464"),
        (96, "1/79228162514264337593543950336", "5/316912650057057350374175801344"),
        (
            160,
            "1/1461501637330902918203684832716283019655932542976",
            "5/5846006549323611672814739330865132078623730171904",
        ),
    ] {
        let variable = |upper| boxed([["0", upper]], [Variable(0)]);
        rows.push(row("Edge", W(g), variable(enough), 2, Ends("0", enough)));
        rows.push(row("Beyond", W(g), variable(wide), 2, Next));
    }
    rows
}
