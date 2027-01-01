//! Work out an epoch of the Peer Network, or check what somebody else worked out.
//!
//! [`evaluate`] takes the facts of an epoch and says how it comes out. [`check`] takes the facts and a [`Record`] and says
//! whether the record is right.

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
/// Read `main` and `epoch` first, then `facts`, which holds what you replace by your own. `controller` and `standing` are
/// settings to copy.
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
/// // To copy: how the price moves. Only the four fields that begin with `next_` are yours.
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
/// // To copy: how standings are calculated. Only the names P and X and the inner rungs are yours.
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
