//! Work out an epoch of the Peer Network, or check what somebody else worked out.
//!
//! In the Peer Network people register, give opinions on each other and on things, and buy and sell. Each such act costs its
//! author something and carries influence. The network moves in fixed steps, called **epochs**. For each epoch it has to be
//! settled
//!
//! - what everybody has received, what they have paid for their acts and what is left,
//! - what **standing** everybody has, a weighted average of what is left per act, their own and that of the people whose
//!   influence reaches them,
//! - whether the new acts may be written, and
//! - what an act costs in the next epoch.
//!
//! This library answers two questions about one epoch:
//!
//! - [`evaluate`]: how does it come out? You give the facts and get the answer, with a [`Record`] for others to check.
//! - [`check`]: is a given record right? You give the record and the facts as you know them yourself.
//!
//! If you write epochs, call both. If you want to check a published one, call `check` alone.
//!
//! # First steps
//!
//! 1. Add `pn-numerics` to your program as a Git dependency on one commit of its
//!    [repository](https://github.com/siedelweber/pn-numerics). It is on no registry, and its code is under
//!    `AGPL-3.0-only`. It is built and tested with a nightly compiler, which `rust-toolchain.toml` there selects. An
//!    earlier state also compiled with stable Rust 1.101.0, but the tests have not run on that version.
//! 2. Copy the example at [`evaluate`] and run it. It takes one person through two epochs. In
//!    [a program outside the library](https://github.com/siedelweber/pn-numerics/blob/main/packages/numerics/tests/epoch.rs)
//!    a sender and a receiver go through the same epochs, with a record written by hand and one refusal of each kind that
//!    an input can cause.
//! 3. In the example replace what the function `facts` holds by your own facts: who acted, what came in and what is in
//!    force. Each of them refers to a **boundary**, the point in time at which an epoch is settled. You name boundaries
//!    with keys of your own, first that of this epoch and that of the next in [`Frame::current`] and
//!    [`Frame::successor`]. Both calls work on Rust values, so reading a file or a message is up to you.
//! 4. Say in [`Limits`] what you are willing to spend. Start with `read: 1 << 20, storage: 1 << 26, work: 1 << 35`, as the
//!    example does. If one of them is too small, the answer names it. An epoch of a hundred people takes seconds and not
//!    milliseconds. The figures stand in [Calling the library].
//! 5. If each answer has to name the build that gave it, set `PN_NUMERICS_REVISION` to the commit of this library and
//!    `PN_NUMERICS_TOOLCHAIN` to your compiler when you compile. Every [`Receipt`] then shows both.
//!
//! This is the whole way from the facts to a checked answer:
//!
//! ```
//! use pn_numerics::*;
//!
//! /// The record to hand on, with the books and the terms that the next epoch starts from.
//! fn settle(facts: &Causes, limits: Limits) -> Result<(Record, Ledger, Schedule), String> {
//!     let record = match evaluate(facts, limits).result {
//!         Evaluation::Delivered { record, .. } => record,
//!         Evaluation::Stopped { fault, .. } => return Err(explain(&fault)),
//!         other => return Err(format!("{other:?}")),
//!     };
//!     // Whoever gets the record does this with facts of their own, never with those inside it.
//!     let judgment = check(facts, &record, limits).result;
//!     match judgment.conclusion {
//!         Conclusion::Valid { ledger, schedule, .. } => Ok((*record, *ledger, *schedule)),
//!         other => Err(format!("{other:?} {:?}", judgment.findings.last())),
//!     }
//! }
//!
//! fn explain(fault: &Fault) -> String {
//!     format!("{} {:?}: {}", fault.place.field, fault.place.row, fault.reason.sentence())
//! }
//! ```
//!
//! Three things are easy to miss:
//!
//! - **A record holds no schedule.** `settle` drops the one from `evaluate` and returns the one from `check`. If somebody
//!   sends you a schedule along with a record, compare it with the one that `check` gives back. `check` never sees what was
//!   sent along, so it cannot warn you of a wrong price there.
//! - **Your history is yours to keep.** The next epoch asks for every earlier act with its date, and the registrations are
//!   among them. A [`Ledger`] names only the acts of its own epoch and gives no dates. So keep the acts yourself, those of
//!   [`Entering::prior`] and those of [`Entering::current`].
//! - **A record always names the strengths that were tried.** A strength says how much standing acts back on influence.
//!   Where the facts alone fix every standing to a single point, as with one person, the image is [`Image::Unique`], and
//!   `check` needs [`Record::attempts`] even then. `evaluate` fills it in.
//!
//! # What the answer means
//!
//! | `evaluate` says | Meaning | What to do |
//! | --- | --- | --- |
//! | [`Delivered`](Evaluation::Delivered) | The epoch may be written, and the next price is known. | Hand on the record. Go on with what `check` gives back for it. |
//! | [`Rejected`](Evaluation::Rejected) | The facts are in order, but these acts may not be written. | Look in the [`Assessment`] for the comparison that did not pass. |
//! | [`Undelivered`](Evaluation::Undelivered) | The epoch may be written, but no next price follows. | Read the [`Barrier`]. |
//! | [`Stopped`](Evaluation::Stopped) | There is no answer. | Read the [`Fault`]. |
//!
//! | `check` says | Meaning | What to do |
//! | --- | --- | --- |
//! | [`Valid`](Conclusion::Valid) | The record follows from your facts. | Go on with the ledger, standings and schedule given here, and nothing else. |
//! | [`Invalid`](Conclusion::Invalid) | A mistake is proved, in the record or in the facts, or these acts may not be written. | Go no further with this epoch. Read the last [`Finding`]. |
//! | [`Undelivered`](Conclusion::Undelivered) | The epoch may be written, but no next price follows. | Read the [`Barrier`]. |
//! | [`NotEstablished`](Conclusion::NotEstablished) | `check` could not decide. This says nothing against the record. | Read the last [`Finding`] and the [`Fault`], and ask again once the cause is gone. |
//!
//! More answers can join these. Treat one that you do not know like `Stopped` and go no further.
//!
//! # How to read a refusal
//!
//! A [`Fault`] says where, why and what to do. `place` follows the names of the fields from [`Causes`] on and gives the
//! position in the list, counted from zero. `reason` has a short code for a program and a sentence for a person. Compare it with
//! a constant such as [`Reason::MISSING`]. `witness` shows what is wrong, and `kind` says who can do something about it.
//!
//! Suppose the second row of `prior_amounts` gives its debit as `01`. Then `evaluate` stops at
//! `entering.prior_amounts.debit`, row 1, with the code `spelling`. The witness shows `01`, and the kind is
//! [`InvalidRequest`](FaultKind::InvalidRequest), so it is for you to correct.
//!
//! In `check` the last finding says the same about the step that decided. Each call stops at the first refusal, so
//! correcting it can uncover another.
//!
//! # Where to read on
//!
//! You write [`Causes`] and [`Limits`], and their fields lead to every other type that you fill in. You hand on a [`Record`]
//! and take a [`Ledger`] and a [`Schedule`] into the next epoch. The other types explain an answer.
//!
//! - [Calling the library] says which settings are yours, how to go on to the next epoch, how to choose limits and which
//!   mistakes no answer shows.
//! - [The nineteen families of acts](https://github.com/siedelweber/pn-numerics/blob/main/docs/guides/families.md) says what
//!   each kind of act consists of, and
//!   [buying and selling](https://github.com/siedelweber/pn-numerics/blob/main/docs/guides/settlement.md) what a completed
//!   sale needs.
//!
//! This version knows one pair of editions, `FirstMath` for the calculation and `FirstRecord` for the record. Both go into
//! [`Frame`].
//!
//! [Calling the library]: https://github.com/siedelweber/pn-numerics/blob/main/docs/guides/facade.md

#![deny(unnameable_types, missing_docs)]

mod backend;
#[expect(dead_code, reason = "Some epoch helpers serve only the internal cases and probes")]
mod epoch;
mod evidence;
mod exact;
mod fragments;
mod legacy;
mod preparation;

#[cfg(test)]
mod tests;

/// What a dependent can write and what it cannot reach (´verif:pnapi:boundary´). Only the doctests read this module.
///
/// The examples on the public pages write every other type that an input or a record can hold.
///
/// ```
/// use pn_numerics::*;
///
/// fn sale([accept, ratify]: [Key; 2], item: Key, [seller, buyer]: [Key; 2], boundary: Key) -> Settlement {
///     Settlement { accept, ratify, item, seller, buyer, boundary }
/// }
///
/// fn grid(origin: Value, quantum: Value, selection: Key, tie: Key) -> Delivery {
///     Delivery::Grid(Box::new(Grid { origin, quantum, selection, tie }))
/// }
///
/// fn zero(actor: Key, range: RangeSupport) -> Image {
///     Image::ZeroAnchor(vec![ZeroRow { actor, range }])
/// }
/// ```
///
/// The code E0603 says that the module is there and private. Any other error fails the test.
///
/// ```compile_fail,E0603
/// use pn_numerics::epoch;
/// ```
///
/// ```compile_fail,E0603
/// use pn_numerics::backend;
/// ```
///
/// ```compile_fail,E0603
/// use pn_numerics::legacy;
/// ```
#[cfg(doctest)]
mod boundary {}

pub use epoch::account::Limits;
pub use epoch::account::Phase;
pub use epoch::account::Receipt;
pub use epoch::account::Reply;
pub use epoch::account::Usage;
pub use epoch::reason::Reason;
pub use epoch::values::Act;
pub use epoch::values::ActField;
pub use epoch::values::Admission;
pub use epoch::values::AfterSolvency;
pub use epoch::values::Aids;
pub use epoch::values::Anchor;
pub use epoch::values::Assessment;
pub use epoch::values::Attempt;
pub use epoch::values::AuthorColumns;
pub use epoch::values::Barrier;
pub use epoch::values::Benchmarks;
pub use epoch::values::Category;
pub use epoch::values::Causes;
pub use epoch::values::Cell;
pub use epoch::values::Charge;
pub use epoch::values::Claimed;
pub use epoch::values::Columns;
pub use epoch::values::Comparison;
pub use epoch::values::Completion;
pub use epoch::values::Conclusion;
pub use epoch::values::Controller;
pub use epoch::values::Coordinate;
pub use epoch::values::Delivery;
pub use epoch::values::DeliveryTag;
pub use epoch::values::Detail;
pub use epoch::values::Entering;
pub use epoch::values::Evaluation;
pub use epoch::values::Exhausted;
pub use epoch::values::Fault;
pub use epoch::values::FaultKind;
pub use epoch::values::Finding;
pub use epoch::values::FindingState;
pub use epoch::values::Fraction;
pub use epoch::values::Frame;
pub use epoch::values::GainComparison;
pub use epoch::values::Granularity;
pub use epoch::values::Grid;
pub use epoch::values::Gross;
pub use epoch::values::Hull;
pub use epoch::values::Ideal;
pub use epoch::values::Image;
pub use epoch::values::ImageTag;
pub use epoch::values::Incidence;
pub use epoch::values::InverseIdeal;
pub use epoch::values::Judgment;
pub use epoch::values::Key;
pub use epoch::values::Ledger;
pub use epoch::values::Mass;
pub use epoch::values::Metric;
pub use epoch::values::Named;
pub use epoch::values::NextPolicy;
pub use epoch::values::Operand;
pub use epoch::values::Operation;
pub use epoch::values::Origin;
pub use epoch::values::Part;
pub use epoch::values::Personal;
pub use epoch::values::Place;
pub use epoch::values::Present;
pub use epoch::values::PriceForm;
pub use epoch::values::PriorAmounts;
pub use epoch::values::Projection;
pub use epoch::values::Quantity;
pub use epoch::values::RangeSupport;
pub use epoch::values::Record;
pub use epoch::values::Relation;
pub use epoch::values::Representation;
pub use epoch::values::Rule;
pub use epoch::values::Schedule;
pub use epoch::values::Settlement;
pub use epoch::values::Shown;
pub use epoch::values::Solution;
pub use epoch::values::Source;
pub use epoch::values::Stamp;
pub use epoch::values::Standing;
pub use epoch::values::StandingRules;
pub use epoch::values::Subject;
pub use epoch::values::Support;
pub use epoch::values::Tested;
pub use epoch::values::Thresholds;
pub use epoch::values::TrialRow;
pub use epoch::values::Value;
pub use epoch::values::Verdict;
pub use epoch::values::Witness;
pub use epoch::values::ZeroRow;

// Hand the arguments on and do nothing else with them (´alg:pnapi:entry´).
/// Work out an epoch from its facts.
///
/// `result` holds the answer, and the [first page](crate) says what each one means. `receipt` holds the bill, also for a
/// call that stopped. Nothing but the arguments is read. Nothing in them is sorted, dropped, repaired or filled in, and an
/// empty list says that there is nothing.
///
/// # Example
///
/// A person registers, has received 40/37 and pays 3/37 for the act, so 1 remains. In the next epoch nobody acts. Each
/// epoch goes through both calls, and the second one starts from what [`check`] gave back for the first.
///
/// Read `main` and `epoch` first, then `facts`, which holds what you replace by your own. In `controller` and `standing` the
/// comments say which settings your network declares and which ones you copy.
///
/// ```
/// use pn_numerics::*;
/// use Relation::{GreaterEqual as Ge, LessEqual as Le};
///
/// fn main() {
///     let (books, next) = epoch(None);
///     let (later, _) = epoch(Some((&books, &next)));
///     assert!(later.acts.is_empty());
///     assert_eq!(later.total.debit.number.0, "3/37");
/// }
///
/// // Propose an epoch, check the record and return only what Check recovered.
/// fn epoch(last: Option<(&Ledger, &Schedule)>) -> (Ledger, Schedule) {
///     let made = evaluate(&facts(last), limits());
///     let (assessment, proposed, record) = match made.result {
///         Evaluation::Delivered { assessment: a, schedule: b, record: c, .. } => (a, b, c),
///         other => panic!("{other:?}"),
///     };
///     // Never pass `&record.causes.0` here. That would compare the record with itself.
///     let checked = check(&facts(last), &record, limits());
///     let (books, people, next) = match checked.result.conclusion {
///         Conclusion::Valid { ledger: a, standing: b, schedule: c, .. } => (a, b, c),
///         other => panic!("{other:?} {:?}", checked.result.findings.last()),
///     };
///     // Compare what came from Evaluate with what Check recovered, and drop it.
///     let AfterSolvency::Judged(gates) = &assessment.admission else { panic!("no standings") };
///     assert_eq!(assessment.ledger, *books);
///     assert_eq!(gates.solution.standing, people);
///     assert_eq!(proposed, next);
///     assert_eq!(books.total.balance.number.0, "1");
///     assert_eq!(next.price.number.0, "3/37");
///     (*books, *next)
/// }
///
/// fn limits() -> Limits {
///     Limits { read: 1 << 20, storage: 1 << 26, work: 1 << 35 }
/// }
///
/// // Yours: who acted, what came in and what is in force.
/// fn facts(last: Option<(&Ledger, &Schedule)>) -> Causes {
///     let names = if last.is_none() { ["t", "v"] } else { ["v", "x"] };
///     let [now, then] = names.map(|name| k(Key::BOUNDARY, name));
///     let amount = |n: &str| value(&now, Quantity::Amount(d("U")), n);
///     let ratio = |n: &str| value(&now, Quantity::Ratio, n);
///     let (person, profile) = (k(Key::ACTOR, "A"), k(Key::PROFILE, "PA"));
///     let registration = Act {
///         identity: k(Key::ACT, "a"), author: person.clone(), family: d("Registration"),
///         source: person.clone(), target: profile.clone(),
///         incidence: vec![Incidence {
///             role: k(Key::ROLE, "Binary"), endpoint: profile.clone(), position: 0,
///         }],
///         mandatory: vec![], contextual: vec![], act_references: vec![], profile_references: vec![],
///         completion: Completion::Complete(k(Key::BOUNDARY, "t")),
///     };
///     let mut entering = Entering {
///         prior: vec![], current: vec![registration], prior_amounts: vec![],
///         gross: vec![Gross { actor: person.clone(), amount: amount("40/37") }],
///         persistent_settlements: vec![], new_settlements: vec![],
///     };
///     let mut present = Present {
///         boundary: now.clone(), numeraire: price(&now, "1"), wall: ratio("3/37"),
///         price: PriceForm::Supplied(price(&now, "3/37")), policy: ratio("1/2"),
///         capacity: value(&now, Quantity::Count, "4"), representation: exact(&now),
///     };
///     // From the second epoch on, the checked books and schedule are facts with today’s date.
///     if let Some((books, next)) = last {
///         entering.prior.append(&mut entering.current);
///         entering.prior_amounts = books.authors.iter().map(|row| PriorAmounts {
///             actor: row.actor.clone(),
///             gross: amount(&row.columns.gross.number.0),
///             debit: amount(&row.columns.debit.number.0),
///         }).collect();
///         present.numeraire = next.numeraire.clone();
///         present.price = PriceForm::Supplied(next.price.clone());
///         present.wall = ratio(&next.wall.number.0);
///         present.policy = ratio(&next.policy.number.0);
///     }
///     Causes {
///         frame: Frame {
///             math: d("FirstMath"), form: d("FirstRecord"),
///             current: now.clone(), successor: then.clone(),
///             interpretation: d("I"), unit: d("U"), granularity: Granularity::Rational,
///             overrides: vec![],
///             anchors: vec![Anchor { actor: person, profile, registration: k(Key::ACT, "a") }],
///         },
///         entering, present, controller: controller(&now, &then), standing_rules: standing(&now),
///     }
/// }
///
/// // How the price moves. Both caps and the deadband are those of your network, and the four fields that begin with `next_` are
/// // yours. Copy the rest.
/// fn controller(now: &Key, then: &Key) -> Controller {
///     let ratio = |n: &str| value(now, Quantity::Ratio, n);
///     Controller {
///         law: d("InterimWall"), floor: ratio("3/37"), full_strength: ratio("1"),
///         deadband: ratio("1/20"), absolute_cap: ratio("1/100"), relative_cap: ratio("1/10"),
///         rules: vec![rule("deadband", Le), rule("absolute-cap", Le), rule("relative-cap", Le),
///                     rule("floor", Ge), rule("policy", Le)],
///         next_boundary: then.clone(), next_numeraire: price(then, "1"),
///         next_representation: exact(then), next_policy: NextPolicy::Carry,
///     }
/// }
///
/// // How standings are calculated. The name P is yours. The domains with their weights, the shares, which total one in each
/// // family, the own base, a margin from 5/4 on and the rungs between 1 and 0 are those of your network. Copy the rest.
/// fn standing(now: &Key) -> StandingRules {
///     let ratio = |n: &str| value(now, Quantity::Ratio, n);
///     let families = vec![d("Registration"), d("Opinion")];
///     StandingRules {
///         identity: d("P"),
///         masses: families.iter().map(|family| Mass {
///             family: family.clone(), domain: k(Key::DOMAIN, "X"), value: ratio("1"),
///         }).collect(),
///         families,
///         coordinates: ["polarity", "reaction"].map(|name| Coordinate {
///             family: d("Opinion"), name: d(name), lower: ratio("-1"), upper: ratio("1"),
///         }).to_vec(),
///         weights: vec![Named { name: k(Key::DOMAIN, "X"), value: ratio("1") }],
///         self_base: ratio("1"), activation: d("ClampedModel"),
///         parameters: vec![Named { name: d("e"), value: ratio("1/400") }],
///         gain: d("WallGain"), cap_lemma: d("ReferenceCap"),
///         depth: value(now, Quantity::Count, "4"),
///         depth_masses: vec![ratio("1/2"), ratio("1/4"), ratio("1/8"), ratio("1/8")],
///         hop_shape: vec![ratio("1"), ratio("1/2"), ratio("1/4"), ratio("1/8")],
///         rungs: vec![ratio("1"), ratio("0")], margin: ratio("5/4"),
///         thresholds: vec![rule("fence", Le), rule("safety", Ge), rule("door", Ge)],
///     }
/// }
///
/// fn k(tag: u8, name: &str) -> Key { Key { tag, bytes: name.as_bytes().to_vec() } }
/// fn d(name: &str) -> Key { k(Key::DECLARATION, name) }
/// fn rule(name: &str, relation: Relation) -> Rule { Rule { name: d(name), relation } }
/// fn value(at: &Key, quantity: Quantity, n: &str) -> Value {
///     Value { quantity, boundary: at.clone(), vintage: at.clone(), number: Fraction(n.into()) }
/// }
/// fn price(at: &Key, n: &str) -> Value { value(at, Quantity::AmountPerAct(d("U")), n) }
/// fn exact(at: &Key) -> Representation {
///     Representation {
///         delivery: Delivery::Exact, boundary: at.clone(), unit: d("U"),
///         metric: Metric::Price, limit: price(at, "0"), relation: Le,
///     }
/// }
/// ```
pub fn evaluate(causes: &Causes, limits: Limits) -> Reply<Evaluation> {
    epoch::evaluate::run(causes, limits)
}

// Hand the arguments on and do nothing else with them (´alg:pnapi:entry´).
/// Check a record against the facts as you know them yourself.
///
/// Take `causes` from your own sources. The copy inside the record is the writer’s, and with that one the record would only
/// be compared with itself. [`Conclusion::Valid`] says that the record follows from the facts that you passed. It does not
/// say that they are what really happened.
///
/// # Example
///
/// A record is a plain value, so you can also put together one that another program has written. This one claims a strength
/// with bounds and a proposed standing for each person. Only `check` tells whether such a record is right.
///
/// ```
/// use pn_numerics::*;
///
/// fn claim(facts: Causes, strength: Value, bound: RangeSupport, rows: Vec<TrialRow>) -> Record {
///     Record {
///         form: facts.frame.form.clone(),
///         math: facts.frame.math.clone(),
///         causes: Claimed(facts),
///         attempts: vec![Attempt { rung: strength, support: Support::Range(Box::new(bound)) }],
///         image: Image::Trial(rows),
///         aids: Aids(None),
///     }
/// }
///
/// // The bounds on the result measure the same thing at the same boundary as the proposed standing.
/// fn row(actor: Key, point: Value, lower: &str, upper: &str) -> TrialRow {
///     let range = RangeSupport {
///         quantity: point.quantity.clone(),
///         boundary: point.boundary.clone(),
///         vintage: point.vintage.clone(),
///         lower: Fraction(lower.into()),
///         upper: Fraction(upper.into()),
///     };
///     TrialRow { actor, point, range }
/// }
/// ```
pub fn check(causes: &Causes, record: &Record, limits: Limits) -> Reply<Judgment> {
    epoch::check::run(causes, record, limits)
}
