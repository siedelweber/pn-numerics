//! Two epochs of one person, by a program outside the library (´tab:pnapi:surface´). Copy from it what you need.
//!
//! One side works an epoch out and sends the record, with the next schedule beside it. The other side knows the facts from its
//! own sources, checks the record against them and goes on with what `check` gives back.
//!
//! The tests come first and say what happens. Then follow the steps that they take, the facts of the two epochs, and at the
//! end the settings of the network, which are those of (´listing:pnapi:example´).
use Relation::{GreaterEqual, LessEqual};
use pn_numerics::{
    Act, Aids, Anchor, Attempt, Category, Causes, Claimed, Completion, Conclusion, Controller, Coordinate, Delivery, Entering,
    Evaluation, Fault, FaultKind, Fraction, Frame, Granularity, Gross, Image, Incidence, Key, Ledger, Limits, Mass, Metric,
    Named, NextPolicy, Present, PriceForm, PriorAmounts, Quantity, RangeSupport, Reason, Record, Relation, Representation, Rule,
    Schedule, Standing, StandingRules, Support, Value, check, evaluate,
};

/// A first try for up to 100 writers (´tab:pnapi:limits´). These epochs need far less, and what is left over costs nothing.
const ENOUGH: Limits = Limits {
    read: 1 << 20,
    storage: 1 << 26,
    work: 1 << 35,
};

/// What one side keeps of an epoch for the next one.
#[derive(Debug, PartialEq)]
struct Kept {
    /// Every act so far with its date, from this side's own history. The ledger cannot replace it. It names only the acts of
    /// its own epoch, with their authors and prices.
    acts: Vec<Act>,
    books: Ledger,
    standing: Vec<Standing>,
    next: Schedule,
}

/// Claim: One registration and an epoch in which nobody acts leave the same balance, standing and price.
/// Evidence: The expected numbers in `one_is_left` are worked out by hand (´ex:pnapi:example´).
/// ´test:integration:registration-and-silence-recover-the-same-balance´
#[test]
fn registration_and_silence_recover_the_same_balance() {
    let (record, sent) = write(&first_epoch());
    let kept = receive(first_epoch(), &record);
    // The schedule is no part of the record. One that was sent along is worth nothing until it equals this one.
    assert_eq!(sent, kept.next);
    one_is_left(&kept, "t");

    let (record, sent) = write(&silent_epoch(&kept));
    let later = receive(silent_epoch(&kept), &record);
    assert_eq!(sent, later.next);
    one_is_left(&later, "v");

    // Nobody acted, so nobody is charged. The registration still counts.
    assert_eq!(later.books.acts, []);
    assert_eq!(later.acts, kept.acts);
}

/// Claim: A wrong schedule beside a right record shows only when it is compared with the one that `check` gives back.
/// Evidence: The wall that was sent is 1/10 in place of 3/37 (´cex:pncase:wall´).
/// ´test:integration:wrong-wall-beside-a-right-record´
#[test]
fn wrong_wall_beside_a_right_record() {
    let (record, mut sent) = write(&first_epoch());
    sent.wall.number = Fraction("1/10".into());
    // `check` never sees the schedule. So it accepts the record, and its own schedule has the right wall.
    let kept = receive(first_epoch(), &record);
    assert_eq!(kept.next.wall.number.0, "3/37");
    assert_ne!(sent, kept.next);
}

/// Claim: `check` needs nothing from `evaluate`. A record that somebody wrote by hand leads to the same numbers.
/// Evidence: `by_hand` states what follows for a person who is alone (´ex:pncase:check´).
/// ´test:integration:record-by-hand´
#[test]
fn record_by_hand() {
    let kept = receive(first_epoch(), &by_hand(first_epoch()));
    one_is_left(&kept, "t");
    let (record, _) = write(&first_epoch());
    assert_eq!(kept, receive(first_epoch(), &record));
}

/// Claim: A limit that is too small ends the call and says which one to raise (´alg:pnapi:limits´).
/// Evidence: There is no storage at all.
/// ´test:integration:limit-to-raise´
#[test]
fn limit_to_raise() {
    let no_storage = Limits { storage: 0, ..ENOUGH };
    let fault = refused(&first_epoch(), no_storage);
    assert_eq!(fault.reason, Reason::LIMIT);
    let FaultKind::ResourceExhausted(short) = fault.kind else {
        panic!("{:?}", fault.kind)
    };
    assert_eq!(short.category, Category::Storage);
}

/// Claim: Facts that are malformed are for the caller to correct, and the fault says where (´expl:pnapi:class´).
/// Evidence: The capacity of 4 is written with a zero before it, and each number has one spelling only.
/// ´test:integration:facts-to-correct´
#[test]
fn facts_to_correct() {
    let mut facts = first_epoch();
    facts.present.capacity.number = Fraction("04".into());
    let fault = refused(&facts, ENOUGH);
    assert_eq!(fault.kind, FaultKind::InvalidRequest);
    assert_eq!(fault.reason, Reason::SPELLING);
    assert_eq!(fault.place.field, "present.capacity");
}

/// Claim: Facts that this release cannot calculate with are refused as unsupported and not as wrong.
/// Evidence: The record is to have an edition that may come one day.
/// ´test:integration:edition-of-another-release´
#[test]
fn edition_of_another_release() {
    let mut facts = first_epoch();
    facts.frame.form = declared("FutureRecord");
    let fault = refused(&facts, ENOUGH);
    assert_eq!(fault.kind, FaultKind::Unsupported);
    assert_eq!(fault.reason, Reason::EDITION);
    assert_eq!(fault.place.field, "frame.form");
}

/// Claim: Where the precision of the library ends, the call says so and blames neither the facts nor a limit.
/// Evidence: The two people of `far_apart` (´rec:coverage:fault-classes´).
/// ´test:integration:end-of-the-precision´
#[test]
fn end_of_the_precision() {
    let fault = refused(&far_apart(), ENOUGH);
    assert_eq!(fault.reason, Reason::PRECISION);
    assert!(matches!(fault.kind, FaultKind::PrecisionExhausted(_)));
}

/// Works an epoch out. The record is for everybody, and the schedule is what its writer says about the next epoch.
fn write(facts: &Causes) -> (Record, Schedule) {
    match evaluate(facts, ENOUGH).result {
        Evaluation::Delivered { record, schedule, .. } => (*record, *schedule),
        other => panic!("{other:?}"),
    }
}

/// Checks a record against one's own facts and keeps what comes back. Do not take the facts out of the record, because then it
/// would only be compared with itself. Here both sides know the same, so the tests build the facts of both with one function.
fn receive(own: Causes, record: &Record) -> Kept {
    let judgment = check(&own, record, ENOUGH).result;
    match judgment.conclusion {
        Conclusion::Valid {
            ledger,
            standing,
            schedule,
            ..
        } => Kept {
            acts: [own.entering.prior, own.entering.current].concat(),
            books: *ledger,
            standing,
            next: *schedule,
        },
        // The last finding shows what decided.
        other => panic!("{other:?} {:?}", judgment.findings.last()),
    }
}

/// Asks for an answer that must not come, and returns the reason why there is none.
fn refused(facts: &Causes, limits: Limits) -> Fault {
    match evaluate(facts, limits).result {
        Evaluation::Stopped { fault, .. } => fault,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// A received 40/37 and paid 3/37 for the only act there is, so 1 is left for it. That is also the standing of A, because
/// nobody else has any influence on it. For the same reason the price has no cause to move.
#[track_caller]
fn one_is_left(kept: &Kept, now: &str) {
    let total = &kept.books.total;
    assert_eq!(total.gross.number.0, "40/37");
    assert_eq!(total.debit.number.0, "3/37");
    assert_eq!(total.balance.number.0, "1");
    let one = ratio(&boundary(now), "1");
    assert_eq!(kept.standing.len(), 1);
    assert_eq!(kept.standing[0].reduced, Support::Exact(Box::new(one)));
    assert_eq!(kept.next.wall.number.0, "3/37");
    assert_eq!(kept.next.price.number.0, "3/37");
}

/// The record of an epoch in which A is alone. It repeats the facts and says what was proved. It holds no results, because
/// `check` works them out itself.
fn by_hand(facts: Causes) -> Record {
    let now = facts.frame.current.clone();
    // Influence can pull standings apart only where people have different amounts left for each act. With one person the bound
    // on this is zero, which is at most one. So the full strength is proved.
    let bound = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: now.clone(),
        vintage: now.clone(),
        lower: Fraction("0".into()),
        upper: Fraction("0".into()),
    };
    let full_strength = Attempt {
        rung: ratio(&now, "1"),
        support: Support::Range(Box::new(bound)),
    };
    Record {
        form: declared("FirstRecord"),
        math: declared("FirstMath"),
        causes: Claimed(facts),
        // `Unique` says that the standings follow without a proof of their own. The strengths that were tried are needed all
        // the same, because without them nobody knows which one counts.
        attempts: vec![full_strength],
        image: Image::Unique,
        aids: Aids(None),
    }
}

/// At t, A registers and has received 40/37. Nobody acted before.
fn first_epoch() -> Causes {
    let now = boundary("t");
    let entering = Entering {
        prior: vec![],
        current: vec![registration(&now, "a", "A", "PA")],
        prior_amounts: vec![],
        gross: vec![received(&now, "A", "40/37")],
        persistent_settlements: vec![],
        new_settlements: vec![],
    };
    let present = Present {
        boundary: now.clone(),
        numeraire: price(&now, "1"),
        wall: ratio(&now, "3/37"),
        // Always the numeraire times the wall.
        price: PriceForm::Supplied(price(&now, "3/37")),
        policy: ratio(&now, "1/2"),
        capacity: value(&now, Quantity::Count, "4"),
        representation: exact(&now),
    };
    causes(&boundary("v"), entering, present)
}

/// At v nobody acts and nothing comes in. What `check` gave back for t is now a fact.
fn silent_epoch(last: &Kept) -> Causes {
    let now = &last.next.boundary;
    // The amounts at the end of the last epoch are those at the beginning of this one, so they get its date.
    let opening = last.books.authors.iter().map(|row| PriorAmounts {
        actor: row.actor.clone(),
        gross: amount(now, &row.columns.gross.number.0),
        debit: amount(now, &row.columns.debit.number.0),
    });
    let entering = Entering {
        // The registration keeps the date that it had.
        prior: last.acts.clone(),
        current: vec![],
        prior_amounts: opening.collect(),
        // Everything since the beginning and not only what is new. It comes from one's own sources, like the acts.
        gross: vec![received(now, "A", "40/37")],
        persistent_settlements: vec![],
        new_settlements: vec![],
    };
    let present = Present {
        boundary: now.clone(),
        numeraire: last.next.numeraire.clone(),
        // Numeraire and price already have the date of this epoch. Wall and policy get it here.
        wall: ratio(now, &last.next.wall.number.0),
        price: PriceForm::Supplied(last.next.price.clone()),
        policy: ratio(now, &last.next.policy.number.0),
        capacity: value(now, Quantity::Count, "4"),
        representation: exact(now),
    };
    causes(&boundary("x"), entering, present)
}

/// B registers too, and A gives an opinion on B. The wall is 2⁹⁰. After two acts A has 1 + 2¹⁶⁸/75 left for each, and B has 1
/// left for one. Whether a strength is proved depends on a tiny number times this distance. The library knows the tiny number
/// only within a range, and times so much even its narrowest range is too wide for a decision.
fn far_apart() -> Causes {
    let mut facts = first_epoch();
    let now = facts.frame.current.clone();
    facts.frame.anchors.push(anchor("B", "PB", "b"));
    facts.entering.current.push(registration(&now, "b", "B", "PB"));
    facts.entering.current.push(opinion(&now));
    facts.entering.gross = vec![
        received(&now, "A", "748288838313422294120472325356629713105072330637462/75"),
        received(&now, "B", "1237940039285380274899124225"),
    ];
    facts.present.wall = ratio(&now, "1237940039285380274899124224");
    facts.present.policy = facts.present.wall.clone();
    // The library can also work the price out itself.
    facts.present.price = PriceForm::RecoverFromProduct;
    facts
}

/// What the epochs have in common: names, people and settings.
fn causes(then: &Key, entering: Entering, present: Present) -> Causes {
    let now = present.boundary.clone();
    Causes {
        frame: Frame {
            math: declared("FirstMath"),
            form: declared("FirstRecord"),
            current: now.clone(),
            successor: then.clone(),
            interpretation: declared("I"),
            unit: declared("U"),
            granularity: Granularity::Rational,
            overrides: vec![],
            anchors: vec![anchor("A", "PA", "a")],
        },
        entering,
        present,
        controller: controller(&now, then),
        standing_rules: standing_rules(&now),
    }
}

/// The act with which a person comes in. It is completed now.
fn registration(now: &Key, act: &str, person: &str, profile: &str) -> Act {
    let person = key(Key::ACTOR, person);
    let profile = key(Key::PROFILE, profile);
    Act {
        identity: key(Key::ACT, act),
        author: person.clone(),
        family: declared("Registration"),
        source: person,
        target: profile.clone(),
        incidence: vec![Incidence {
            role: key(Key::ROLE, "Binary"),
            endpoint: profile,
            position: 0,
        }],
        mandatory: vec![],
        contextual: vec![],
        act_references: vec![],
        profile_references: vec![],
        completion: Completion::Complete(now.clone()),
    }
}

/// A thinks as well of B as one can. An opinion is built like a registration and refers to both registrations and both profiles
/// as well (´tab:pnacts:families´).
fn opinion(now: &Key) -> Act {
    let full = |name| Named {
        name: declared(name),
        value: ratio(now, "1"),
    };
    Act {
        family: declared("Opinion"),
        mandatory: vec![full("polarity"), full("reaction")],
        act_references: vec![key(Key::ACT, "a"), key(Key::ACT, "b")],
        profile_references: vec![key(Key::PROFILE, "PA"), key(Key::PROFILE, "PB")],
        ..registration(now, "c", "A", "PB")
    }
}

/// How the price moves. The deadband, both caps and the four fields that begin with `next_` are yours. Copy the rest
/// (´tab:pnapi:yours´).
fn controller(now: &Key, then: &Key) -> Controller {
    Controller {
        law: declared("InterimWall"),
        floor: ratio(now, "3/37"),
        full_strength: ratio(now, "1"),
        deadband: ratio(now, "1/20"),
        absolute_cap: ratio(now, "1/100"),
        relative_cap: ratio(now, "1/10"),
        rules: vec![
            rule("deadband", LessEqual),
            rule("absolute-cap", LessEqual),
            rule("relative-cap", LessEqual),
            rule("floor", GreaterEqual),
            rule("policy", LessEqual),
        ],
        next_boundary: then.clone(),
        next_numeraire: price(then, "1"),
        next_representation: exact(then),
        next_policy: NextPolicy::Carry,
    }
}

/// How standings are calculated. The name P, the domains with their weights, the shares in `masses`, the own base, the margin
/// and the rungs between 1 and 0 are yours. Copy the rest (´tab:pnapi:yours´).
fn standing_rules(now: &Key) -> StandingRules {
    let ratios = |numbers: &[&str]| numbers.iter().map(|number| ratio(now, number)).collect::<Vec<_>>();
    // The shares of a family total one over all domains. Here there is only the domain X.
    let share = |family| Mass {
        family: declared(family),
        domain: key(Key::DOMAIN, "X"),
        value: ratio(now, "1"),
    };
    let coordinate = |name| Coordinate {
        family: declared("Opinion"),
        name: declared(name),
        lower: ratio(now, "-1"),
        upper: ratio(now, "1"),
    };
    StandingRules {
        identity: declared("P"),
        families: vec![declared("Registration"), declared("Opinion")],
        masses: vec![share("Registration"), share("Opinion")],
        coordinates: vec![coordinate("polarity"), coordinate("reaction")],
        weights: vec![Named {
            name: key(Key::DOMAIN, "X"),
            value: ratio(now, "1"),
        }],
        self_base: ratio(now, "1"),
        activation: declared("ClampedModel"),
        parameters: vec![Named {
            name: declared("e"),
            value: ratio(now, "1/400"),
        }],
        gain: declared("WallGain"),
        cap_lemma: declared("ReferenceCap"),
        depth: value(now, Quantity::Count, "4"),
        depth_masses: ratios(&["1/2", "1/4", "1/8", "1/8"]),
        hop_shape: ratios(&["1", "1/2", "1/4", "1/8"]),
        rungs: ratios(&["1", "0"]),
        margin: ratio(now, "5/4"),
        thresholds: vec![
            rule("fence", LessEqual),
            rule("safety", GreaterEqual),
            rule("door", GreaterEqual),
        ],
    }
}

fn rule(name: &str, relation: Relation) -> Rule {
    Rule {
        name: declared(name),
        relation,
    }
}

/// Prices are fractions without any rounding. To round them to a grid, declare the grid here (´rem:pnapi:grid´).
fn exact(at: &Key) -> Representation {
    Representation {
        delivery: Delivery::Exact,
        boundary: at.clone(),
        unit: declared("U"),
        metric: Metric::Price,
        limit: price(at, "0"),
        relation: LessEqual,
    }
}

/// Which profile a person has, and the registration that says so.
fn anchor(person: &str, profile: &str, registration: &str) -> Anchor {
    Anchor {
        actor: key(Key::ACTOR, person),
        profile: key(Key::PROFILE, profile),
        registration: key(Key::ACT, registration),
    }
}

/// What a person has received since the beginning.
fn received(now: &Key, person: &str, number: &str) -> Gross {
    Gross {
        actor: key(Key::ACTOR, person),
        amount: amount(now, number),
    }
}

fn amount(at: &Key, number: &str) -> Value {
    value(at, Quantity::Amount(declared("U")), number)
}

fn price(at: &Key, number: &str) -> Value {
    value(at, Quantity::AmountPerAct(declared("U")), number)
}

fn ratio(at: &Key, number: &str) -> Value {
    value(at, Quantity::Ratio, number)
}

/// A number with what it counts and two dates, when it is used and when it was declared. Here both are the same.
fn value(at: &Key, quantity: Quantity, number: &str) -> Value {
    Value {
        quantity,
        boundary: at.clone(),
        vintage: at.clone(),
        number: Fraction(number.into()),
    }
}

fn boundary(name: &str) -> Key {
    key(Key::BOUNDARY, name)
}

fn declared(name: &str) -> Key {
    key(Key::DECLARATION, name)
}

/// The tag says what kind of thing the name belongs to. The name itself can be any bytes.
fn key(tag: u8, name: &str) -> Key {
    Key {
        tag,
        bytes: name.as_bytes().to_vec(),
    }
}
