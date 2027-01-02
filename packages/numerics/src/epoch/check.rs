//! Independent checks in the order of (´tab:pninside:check´).
//! The record gives its copy of the causes and its attempts. Every premise comes from the caller.
//! The comparison of the copy stands in copy.rs, the rules for acts in acts.rs, one attempt at a positive width in
//! fence.rs, the rows of an image in trial.rs, their proof in image.rs, the scores for it in scores.rs, the hops in hop.rs
//! and their arithmetic in digits.rs, the ranges of the standings after it in recover.rs, the choice of the next wall in
//! price.rs, the price on a grid in grid.rs, the stamp sum and the door in door.rs and all else that is calculated for
//! persons in books.rs.

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::verifier::{self, Number},
    leaves::{self, Field, Leaf, at, place},
    ordering::{Index, compare, sorted},
    values::{
        Act, ActField, Anchor, Attempt, Barrier, Causes, Choice, Columns, Comparison, Completion, Conclusion, Coordinate,
        DeliveryTag, Detail, Fault, FaultKind, Finding, FindingState, Fraction, Frame, Granularity, Gross, Ideal, Image,
        ImageTag, Judgment, Key, Ledger, Mass, Metric, Named, NextPolicy, Operand, Operation, Origin, Pair, Part, Place,
        PriceForm, Projection, Quantity, RangeSupport, Record, Relation, Rule, Schedule, Settlement, Shown, Standing, Support,
        Tested, Value, Verdict, Witness,
    },
};
use crate::epoch::reason::Reason;
use acts::FAMILIES;
use copy::{Copied, within};

mod acts;
mod books;
mod copy;
mod digits;
mod door;
mod fence;
mod grid;
mod hop;
mod image;
pub(super) mod price;
#[cfg(test)]
pub(super) mod probe;
mod recover;
mod scores;
mod trial;

type Checked<T = ()> = Result<T, Refusal>;

pub(super) struct Refusal {
    // The opening reserve covers one stop. Keep the error arm small and box only after opening.
    pub(super) fault: Box<Fault>,
    state: FindingState,
}

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Self {
        // Import and arithmetic can reject malformed input. Only Check can disprove a claim.
        let state = match fault.kind {
            FaultKind::InvalidRequest => FindingState::Defective,
            FaultKind::Unsupported
            | FaultKind::PremiseNotEstablished
            | FaultKind::ResourceExhausted(_)
            | FaultKind::PrecisionExhausted(_)
            | FaultKind::Interrupted
            | FaultKind::BackendFailure => FindingState::Unresolved,
        };
        Self {
            fault: Box::new(fault),
            state,
        }
    }
}

fn field(name: &'static str) -> Place {
    place(Projection::Causes, name)
}

fn record(name: &'static str) -> Place {
    place(Projection::Record, name)
}

fn epoch(name: &'static str) -> Place {
    place(Projection::Epoch, name)
}

fn invalid(account: &Account, place: Place, reason: Reason, state: FindingState) -> Refusal {
    Refusal {
        fault: Box::new(account.fault(FaultKind::InvalidRequest, place, reason)),
        state,
    }
}

fn judge(account: &Account, ok: bool, place: Place, why: Reason, state: FindingState) -> Checked {
    ok.then_some(()).ok_or_else(|| invalid(account, place, why, state))
}

fn prove(account: &Account, ok: bool, place: Place, reason: Reason) -> Checked {
    judge(account, ok, place, reason, FindingState::Contradicted)
}

// Only a mistake of Check itself leads here. It proves nothing against the caller or the record (´tab:pnfirst:stops´).
fn mistake(account: &Account, place: Place) -> Refusal {
    account.fault(FaultKind::BackendFailure, place, Reason::IDENTITY).into()
}

// Import has refused every list with more rows than a place can count (´alg:pnfirst:account´).
fn position(index: usize) -> u32 {
    u32::try_from(index).expect("offset of an imported row")
}

fn refusal(
    account: &mut Account,
    place: Place,
    why: Reason,
    state: FindingState,
    within: Option<ActField>,
    shown: Shown,
) -> Refusal {
    let mut error = if state == FindingState::Unresolved {
        Refusal::from(account.fault(FaultKind::Unsupported, place, why))
    } else {
        invalid(account, place, why, state)
    };
    error.fault.witness = Some(Box::new(Witness { within, shown }));
    error
}

fn one(account: &mut Account, place: Place, why: Reason, state: FindingState, key: &Key) -> Checked {
    account.row::<Witness>()?;
    let key = account.keep(key)?;
    Err(refusal(account, place, why, state, None, Shown::One(Operand::Key(key))))
}

fn repeated(account: &mut Account, place: Place, left: usize, right: usize, within: Option<ActField>) -> Checked {
    if within.is_none() {
        account.row::<Witness>()?;
    }
    let a = left.min(right);
    let b = left.max(right);
    let shown = Shown::Positions(position(a), position(b));
    Err(refusal(
        account,
        place,
        Reason::DUPLICATE,
        FindingState::Defective,
        within,
        shown,
    ))
}

fn unsupported(account: &mut Account, place: Place, why: Reason, choice: Operand) -> Checked {
    account.row::<Witness>()?;
    Err(refusal(
        account,
        place,
        why,
        FindingState::Unresolved,
        None,
        Shown::One(choice),
    ))
}

// Keep only the first inability in each pass (´rule:pnfirst:competing´).
// A debit error propagates directly, including overflow and an exhausted child loan.
#[derive(Default)]
struct Pending(Option<Fault>);

impl Pending {
    fn kind(&mut self, account: &mut Account, place: Place, key: &Key, expected: u8) -> Checked {
        account.visit()?;
        if !key.known() {
            if self.0.is_none() {
                account.row::<Witness>()?;
                let shown = Shown::One(Operand::Key(account.keep(key)?));
                self.0 = Some(*refusal(account, place, Reason::KIND, FindingState::Unresolved, None, shown).fault);
            }
            return Ok(());
        }
        account.visit()?;
        let any = expected == ANY_NODE && matches!(key.tag, Key::PROFILE | Key::ITEM | Key::CHAT..=Key::CONTENT);
        if key.tag != expected && !any {
            return one(account, place, Reason::KIND, FindingState::Defective, key);
        }
        Ok(())
    }

    // Read a supplied number of the record. One that is too large waits and gives nothing back.
    fn parse(&mut self, account: &mut Account, point: Place, text: &Fraction) -> Checked<Option<Number>> {
        match verifier::read(point, text, account) {
            Ok(value) => Ok(Some(value)),
            Err(fault) if fault.reason == Reason::SIZE && fault.place == point => {
                if self.0.is_none() {
                    self.0 = Some(with_number(account, fault, text)?);
                }
                Ok(None)
            }
            Err(fault) => Err(with_number(account, fault, text)?.into()),
        }
    }

    fn finish(self, account: &Account) -> Checked {
        match self.0 {
            Some(fault) => Err(account.at_stop(fault).into()),
            None => Ok(()),
        }
    }
}

fn edition(account: &mut Account, place: Place, key: &Key, known: &[u8]) -> Checked {
    account.visit()?;
    let listed = key.tag == Key::DECLARATION && account.equal(&key.bytes, known)?;
    if !listed {
        return one(account, place, Reason::EDITION, FindingState::Unresolved, key);
    }
    Ok(())
}

// The account reserves the first diagnostic at opening. A stop cannot require another debit
// to explain the refused debit (´alg:pnfirst:account´).
struct Check {
    account: Account,
    part: Part,
    findings: Vec<Finding>,
    // The person and the comparisons of the next finding, which takes both with it.
    subject: Option<Key>,
    evidence: Vec<Comparison>,
}

impl Check {
    // Association and Declarations precede the ledger (´alg:pnwidth:settings´).
    fn through_settings<'a>(&mut self, causes: &'a Causes, recorded: &Record) -> Checked<Maps<'a>> {
        let account = &mut self.account;

        // A bad caller edition must not cause a walk of the (potentially much larger) record.
        self.part = Part::Association;
        self.findings.reserve_exact(1);
        account.import(causes)?;
        account.subject(
            &causes.frame.interpretation,
            &causes.standing_rules.identity,
            &causes.frame.current,
        )?;
        account.phase(Phase::Verification);
        edition(account, field("frame.math"), &causes.frame.math, b"FirstMath")?;
        edition(account, field("frame.form"), &causes.frame.form, b"FirstRecord")?;
        account.phase(Phase::Preparation);
        account.import(recorded)?;
        account.phase(Phase::Verification);
        edition(account, record("record.math"), &recorded.math, b"FirstMath")?;
        edition(account, record("record.form"), &recorded.form, b"FirstRecord")?;
        // Keep the opening reserve free for explaining a refused row debit.
        account.row::<Finding>()?;
        let maps = Maps::index(account, causes)?;
        let entries = fields(account, causes)?;
        kinds(account, causes, &entries, recorded, &maps)?;
        acts::forms(account, causes)?;
        names(account, &entries, &maps)?;
        Copied {
            account,
            causes,
            copy: &recorded.causes.0,
        }
        .associate(&maps)?;
        self.establish(record("record.causes"));

        self.begin(Part::Declarations, 1)?;
        declarations(&mut self.account, causes, &maps, &entries, &mut self.evidence)?;
        self.establish(field("present.price"));

        Ok(maps)
    }

    fn verify(&mut self, causes: &Causes, recorded: &Record) -> Checked<Conclusion> {
        let maps = self.through_settings(causes, recorded)?;
        let recovered = self.books(causes, &maps)?;
        let start = self.findings.len();
        self.begin(Part::Allocation, recovered.ledger.authors.len() + 1)?;
        let profile = factors(&mut self.account, causes, &maps)?;
        let (points, width) = self.allocate(causes, &recovered, &profile)?;
        let (selected, q) = self.attempts(causes, recorded, width.as_ref())?;
        let positive = selected.number.0 != "0";
        // The certificate and the recovery take the same published end (´rule:pnwidth:published´).
        let certificate = Value { number: q, ..selected };
        self.begin(Part::Equilibrium, recovered.ledger.authors.len().max(1))?;
        let required = match (&width, positive) {
            (None, _) => ImageTag::Unique,
            (Some(_), true) => ImageTag::Trial,
            (Some(_), false) => ImageTag::ZeroAnchor,
        };
        // The personal findings of Allocation own the hulls and stand before its closing one (´alg:pnwidth:join´).
        let hulls = self.findings[start..].iter().map_while(|finding| match &finding.detail {
            Some(Detail::Allocation { hull, .. }) => Some(hull.as_ref()),
            _ => None,
        });
        trial::read(
            &mut self.account,
            &mut self.subject,
            &mut self.evidence,
            &recorded.image,
            required,
            &causes.frame.current,
            hulls,
        )?;
        let strength = (&selected.number, &profile);
        let standing = match &recorded.image {
            Image::Unique => self.equilibrium(causes, &recovered, &points)?,
            Image::Trial(rows) => self.read_standings(causes, &recovered, start, rows, strength, Some(&certificate.number))?,
            Image::ZeroAnchor(rows) => self.read_standings(causes, &recovered, start, rows, strength, None)?,
        };
        self.capacity_and_policy(causes, &recovered.ledger)?;
        self.gates(causes, &recovered, &standing, &certificate)?;
        self.begin(Part::Delivery, 1)?;
        let limits = price::Limits::from(causes);
        let choice = match width {
            Some(width) => self.choose(
                causes.standing_rules.depth_masses.len(),
                &width.into_fraction(),
                &causes.present.wall,
                &limits,
            )?,
            None => self.zero_width(&causes.present.wall, &causes.controller.floor, &limits)?,
        };
        match choice {
            Choice::Undecided(evidence) => {
                self.finding(field("present.wall"), FindingState::Unresolved, Some(Reason::BRANCH));
                Ok(Conclusion::Undelivered {
                    barrier: Barrier {
                        reason: Reason::BRANCH,
                        evidence,
                    },
                })
            }
            decided => self.deliver(causes, recovered.ledger, standing, decided),
        }
    }

    fn new(limits: Limits) -> Self {
        Self {
            account: Account::new(Operation::Check, limits),
            part: Part::Opening,
            findings: Vec::new(),
            subject: None,
            evidence: Vec::new(),
        }
    }

    fn finding(&mut self, place: Place, state: FindingState, reason: Option<Reason>) -> &mut Finding {
        self.findings.push_mut(Finding {
            part: self.part,
            place,
            state,
            reason,
            subject: self.subject.take(),
            evidence: std::mem::take(&mut self.evidence),
            detail: None,
        })
    }

    fn establish(&mut self, place: Place) {
        self.finding(place, FindingState::Established, None);
    }

    fn empty(&mut self, part: Part, place: Place, why: Reason) -> Checked {
        self.begin(part, 1)?;
        self.vacuous(place, why)
    }

    fn vacuous(&mut self, place: Place, why: Reason) -> Checked {
        self.witness(Comparison::Empty(why))?;
        self.establish(place);
        Ok(())
    }

    // A part knows its number of findings when it begins (´alg:pnfirst:findings´). Pay for all of them, then make
    // room for all of them. So each part moves the earlier findings at most once.
    fn begin(&mut self, part: Part, count: usize) -> Result<(), Fault> {
        self.part = part;
        let paid = (0..count).try_for_each(|_| self.account.row::<Finding>());
        // The opening has paid for the one finding that reports a refused payment.
        self.findings.reserve_exact(if paid.is_ok() { count } else { 1 });
        paid
    }

    fn witness(&mut self, mut comparison: Comparison) -> Checked {
        if let (Some(key), Comparison::Tested(test)) = (&self.subject, &mut comparison) {
            test.subject = Some(self.account.keep(key)?);
        }
        witness(&mut self.account, &mut self.evidence, comparison)
    }

    fn stop(&mut self, Refusal { mut fault, state }: Refusal) -> Conclusion {
        *fault = self.account.at_stop(*fault);
        let finding = self.finding(fault.place, state, Some(fault.reason));
        finding.detail = fault.witness.take().map(Detail::Refusal);
        if state == FindingState::Unresolved {
            Conclusion::NotEstablished { fault: *fault }
        } else {
            Conclusion::Invalid
        }
    }
}

/// What the receipt says about a question left open. A proof and a refutation have no origin (´alg:pnapi:stamp´).
fn origin(conclusion: &Conclusion) -> Option<Origin> {
    match conclusion {
        Conclusion::NotEstablished { fault } => Some(fault.origin),
        _ => None,
    }
}

/// Read the independent question and stop at its first decisive finding (´alg:pnfirst:finish´).
pub(crate) fn run(causes: &Causes, record: &Record, limits: Limits) -> Reply<Judgment> {
    let mut check = Check::new(limits);
    // On a refused opening even one element in the findings vector would allocate.
    let conclusion = match check.account.open() {
        Ok(()) => check.verify(causes, record).unwrap_or_else(|refusal| check.stop(refusal)),
        Err(fault) => Conclusion::NotEstablished { fault },
    };
    let origin = origin(&conclusion);
    check.account.finish(
        Judgment {
            reached: check.part,
            findings: check.findings,
            conclusion,
        },
        origin,
    )
}

/// The keyed lists of one side in key order. Each row keeps its supplied position.
struct Maps<'a> {
    anchors: Index<'a, Anchor>,
    gross: Index<'a, Gross>,
    prior: Index<'a, Act>,
    amounts: Index<'a, super::values::PriorAmounts>,
    acts: Index<'a, Act>,

    // The events of either list by Accept, and again by Ratify, since each of the two names one event alone
    // (´tab:pntrade:tests´). The copy is never asked for the latter.
    persistent: Index<'a, Settlement>,
    fresh: Index<'a, Settlement>,
    old_ratify: Index<'a, Settlement>,
    new_ratify: Index<'a, Settlement>,

    rules: Index<'a, Rule>,
    families: Index<'a, Key>,
    coordinates: Index<'a, Coordinate>,
    weights: Index<'a, Named>,
    masses: Index<'a, Mass>,
    parameters: Index<'a, Named>,
    thresholds: Index<'a, Rule>,
}

impl<'a> Maps<'a> {
    fn index(account: &mut Account, causes: &'a Causes) -> Checked<Self> {
        let profile = &causes.standing_rules;
        Ok(Self {
            anchors: sorted(account, &causes.frame.anchors, |row| (&row.actor, None))?,
            gross: sorted(account, &causes.entering.gross, |row| (&row.actor, None))?,
            prior: sorted(account, &causes.entering.prior, |row| (&row.identity, None))?,
            amounts: sorted(account, &causes.entering.prior_amounts, |row| (&row.actor, None))?,
            acts: sorted(account, &causes.entering.current, |row| (&row.identity, None))?,
            persistent: sorted(account, &causes.entering.persistent_settlements, |row| (&row.accept, None))?,
            fresh: sorted(account, &causes.entering.new_settlements, |row| (&row.accept, None))?,
            old_ratify: sorted(account, &causes.entering.persistent_settlements, |row| (&row.ratify, None))?,
            new_ratify: sorted(account, &causes.entering.new_settlements, |row| (&row.ratify, None))?,
            rules: sorted(account, &causes.controller.rules, |row| (&row.name, None))?,
            families: sorted(account, &profile.families, |key| (key, None))?,
            coordinates: sorted(account, &profile.coordinates, |row| (&row.family, Some(&row.name)))?,
            weights: sorted(account, &profile.weights, |row| (&row.name, None))?,
            masses: sorted(account, &profile.masses, |row| (&row.family, Some(&row.domain)))?,
            parameters: sorted(account, &profile.parameters, |row| (&row.name, None))?,
            thresholds: sorted(account, &profile.thresholds, |row| (&row.name, None))?,
        })
    }

    // Asked of the caller alone. In the copy a repeated row is a difference (´dec:pnfirst:order´).
    fn unique(&self, account: &mut Account) -> Checked {
        acts::unique(account, self)?;
        distinct(account, &self.rules, leaves::rules)?;
        distinct(account, &self.families, leaves::families)?;
        distinct(account, &self.coordinates, leaves::coordinates)?;
        distinct(account, &self.weights, leaves::weights)?;
        distinct(account, &self.masses, leaves::masses)?;
        distinct(account, &self.parameters, leaves::parameters)?;
        distinct(account, &self.thresholds, leaves::thresholds)
    }
}

/// Project one supplied row with its original offset and fixed leaf count.
type Project<'a, T, const N: usize> = fn(&mut Account, (usize, &'a T)) -> Result<[Leaf<'a>; N], Fault>;

fn distinct<'a, T, const N: usize>(account: &mut Account, rows: &Index<'a, T>, project: Project<'a, T, N>) -> Checked {
    unrepeated(account, rows, |account, row| Ok(project(account, row)?[0].place))
}

// Equal keys are neighbours in the index. The place is that of the later row.
fn unrepeated<'a, T>(
    account: &mut Account,
    rows: &Index<'a, T>,
    place: impl Fn(&mut Account, (usize, &'a T)) -> Checked<Place>,
) -> Checked {
    for pair in rows.rows().windows(2) {
        account.visit()?;
        if compare(account, rows.key(pair[0].1), rows.key(pair[1].1))?.is_eq() {
            let place = place(account, pair[1])?;
            return repeated(account, place, pair[0].0, pair[1].0, None);
        }
    }
    Ok(())
}

/// Expected where an act may end at any of the eight kinds of nodes (´conv:pnacts:node´). No known Key has this tag.
const ANY_NODE: u8 = u8::MAX;

enum Expectation<'a> {
    Free,
    Allowed(&'static [&'static str]),
    Same(&'a Key, Reason),
}

use Expectation::{Allowed, Free, Same};

enum Held<'a> {
    Delivery(&'a DeliveryTag),
    Excluded(&'a Key),
    Position(u32),
    Complete(&'a Completion),
    /// A Key whose kind a listed family fixes, with its act. The tag only tells the source, the target and the end of a
    /// leg apart, as Actor, Profile and Role.
    Conditional(&'a Key, Option<&'a Act>, u8),
    Key(&'a Key, u8, Expectation<'a>),
    Value(&'a Value, Magnitude<'a>, &'a Key, Option<&'static str>),
    Relation(&'a Relation),
    Endpoint(&'a Relation),
    Metric(&'a Metric),
    /// An alternative without content, such as Carry. Two of them in one field would compare as equal.
    Bare,
}

/// What a value measures. A price is an amount per act in the unit of the frame.
#[derive(Clone, Copy)]
enum Magnitude<'a> {
    Count,
    Ratio,
    Price(&'a Key),
    Money(&'a Key),
}

struct Entry<'a> {
    place: Place,
    leaf: Leaf<'a>,
    held: Held<'a>,
}

// The setting at this place of a list over four hops (´def:pniface:charter´). A longer list, also that of the copy, has
// none beyond them. The caller's then stops at its length before a number is compared (´alg:pnwidth:settings´).
fn hop_setting(leaf: &Leaf<'_>, four: [&'static str; 4]) -> Option<&'static str> {
    four.get(leaf.place.row? as usize).copied()
}

fn conditional<'a>(causes: &'a Causes, leaf: &Leaf<'_>, key: &'a Key) -> Held<'a> {
    let old = leaf.prior_child() || matches!(leaf.field, Field::PriorSource(_) | Field::PriorTarget(_));
    let list = if old {
        &causes.entering.prior
    } else {
        &causes.entering.current
    };
    let act = leaf.place.row.and_then(|row| list.get(row as usize));
    let tag = match leaf.field {
        Field::ActSource(_) | Field::PriorSource(_) => Key::ACTOR,
        Field::LegEndpoint(_) => Key::ROLE,
        _ => Key::PROFILE,
    };
    Held::Conditional(key, act, tag)
}

// Only the two ends have one supported number (´alg:pnwidth:fixed´).
fn rung_setting(leaf: &Leaf<'_>, length: usize) -> Option<&'static str> {
    match leaf.place.row {
        Some(0) => Some("1"),
        Some(i) if i as usize + 1 == length => Some("0"),
        _ => None,
    }
}

/// What the guide lets each leaf hold (´tab:pnfirst:input´). A new leaf does not compile without an answer.
fn answer<'a>(causes: &'a Causes, leaf: &Leaf<'a>) -> Held<'a> {
    use Held::{Key as K, Value as V};
    use Magnitude::{Count, Price, Ratio};
    let (frame, boundary, decl) = (&causes.frame, Key::BOUNDARY, Key::DECLARATION);
    let (now, next) = (&frame.current, &frame.successor);
    let error = |metric: &Metric| match metric {
        Metric::Price => Price(&frame.unit),
        Metric::Wall => Ratio,
    };
    match leaf.field {
        Field::Override(row) => Held::Excluded(&row.name),
        Field::PersistentItem(x) | Field::NewItem(x) => K(x, Key::ITEM, Free),
        Field::PersistentBoundary(x) | Field::NewBoundary(x) => K(x, boundary, Free),
        Field::AnchorActor(x)
        | Field::PriorActor(x)
        | Field::GrossActor(x)
        | Field::PriorAuthor(x)
        | Field::ActAuthor(x)
        | Field::PersistentSeller(x)
        | Field::PersistentBuyer(x)
        | Field::NewSeller(x)
        | Field::NewBuyer(x) => K(x, Key::ACTOR, Free),
        Field::AnchorProfile(x) | Field::ProfileReference(x) => K(x, Key::PROFILE, Free),
        Field::AnchorRegistration(x)
        | Field::PriorIdentity(x)
        | Field::ActIdentity(x)
        | Field::ActReference(x)
        | Field::PersistentAccept(x)
        | Field::PersistentRatify(x)
        | Field::NewAccept(x)
        | Field::NewRatify(x) => K(x, Key::ACT, Free),
        Field::PriorFamily(x) | Field::ActFamily(x) => K(x, decl, Allowed(FAMILIES)),
        Field::PriorSource(x) | Field::PriorTarget(x) | Field::ActSource(x) | Field::ActTarget(x) | Field::LegEndpoint(x) => {
            conditional(causes, leaf, x)
        }
        Field::PriorCompletion(x) | Field::ActCompletion(x) => Held::Complete(x),
        Field::LegRole(x) => K(x, Key::ROLE, Free),
        Field::LegPosition(x) => Held::Position(*x),
        Field::MandatoryName(x) | Field::ContextualName(x) => K(x, decl, Free),
        Field::PriorGross(x) | Field::PriorDebit(x) | Field::GrossAmount(x) => V(x, Magnitude::Money(&frame.unit), now, None),
        Field::MandatoryValue(x) | Field::ContextualValue(x) => V(x, Ratio, now, None),
        Field::RepresentationDelivery(x) | Field::NextDelivery(x) => Held::Delivery(x.tag()),
        Field::Granularity(Granularity::Rational)
        | Field::Price(PriceForm::RecoverFromProduct)
        | Field::NextPolicy(NextPolicy::Carry) => Held::Bare,
        Field::Math(key)
        | Field::Form(key)
        | Field::Interpretation(key)
        | Field::Unit(key)
        | Field::Identity(key)
        | Field::CoordinateName(key)
        | Field::RuleName(key)
        | Field::ThresholdName(key) => K(key, decl, Free),
        Field::Current(key) | Field::Successor(key) => K(key, boundary, Free),
        Field::Boundary(key) | Field::RepresentationBoundary(key) => K(key, boundary, Same(now, Reason::BOUNDARY)),
        Field::NextBoundary(key) | Field::NextRepresentationBoundary(key) => K(key, boundary, Same(next, Reason::BOUNDARY)),
        Field::RepresentationUnit(key) | Field::NextRepresentationUnit(key) => K(key, decl, Same(&frame.unit, Reason::UNIT)),
        Field::MassDomain(key) | Field::WeightName(key) => K(key, Key::DOMAIN, Free),
        Field::Family(key) | Field::CoordinateFamily(key) | Field::MassFamily(key) => K(key, decl, Allowed(FAMILIES)),
        Field::RepresentationSelection(key) | Field::NextSelection(key) => K(key, decl, Allowed(&["nearest"])),
        Field::RepresentationTie(key) | Field::NextTie(key) => K(key, decl, Allowed(&["wall-then-lower"])),
        Field::Law(key) => K(key, decl, Allowed(&["InterimWall"])),
        Field::Activation(key) => K(key, decl, Allowed(&["ClampedModel"])),
        Field::Gain(key) => K(key, decl, Allowed(&["WallGain"])),
        Field::Lemma(key) => K(key, decl, Allowed(&["ReferenceCap"])),
        Field::ParameterName(key) => K(key, decl, Allowed(&["e"])),
        Field::Numeraire(value) | Field::Price(PriceForm::Supplied(value)) => V(value, Price(&frame.unit), now, None),
        Field::NextNumeraire(value) => V(value, Price(&frame.unit), next, None),
        Field::NextPolicy(NextPolicy::Announced(value)) => V(value, Ratio, next, None),
        Field::RepresentationLimit(value) | Field::RepresentationOrigin(value) | Field::RepresentationQuantum(value) => {
            V(value, error(&causes.present.representation.metric), now, None)
        }
        Field::NextLimit(value) | Field::NextOrigin(value) | Field::NextQuantum(value) => {
            V(value, error(&causes.controller.next_representation.metric), next, None)
        }
        Field::Capacity(value) => V(value, Count, now, None),
        Field::Depth(value) => V(value, Count, now, Some("4")),
        Field::DepthMass(value) => V(value, Ratio, now, hop_setting(leaf, ["1/2", "1/4", "1/8", "1/8"])),
        Field::Hop(value) => V(value, Ratio, now, hop_setting(leaf, ["1", "1/2", "1/4", "1/8"])),
        Field::Full(value) | Field::Upper(value) => V(value, Ratio, now, Some("1")),
        Field::Lower(value) => V(value, Ratio, now, Some("-1")),
        Field::Rung(value) => V(value, Ratio, now, rung_setting(leaf, causes.standing_rules.rungs.len())),
        Field::Wall(value)
        | Field::Policy(value)
        | Field::Floor(value)
        | Field::SelfBase(value)
        | Field::MassValue(value)
        | Field::Weight(value)
        | Field::Deadband(value)
        | Field::AbsoluteCap(value)
        | Field::RelativeCap(value) => V(value, Ratio, now, None),
        Field::Margin(value) => V(value, Ratio, now, Some("5/4")),
        Field::Parameter(value) => V(value, Ratio, now, Some("1/400")),
        Field::RuleRelation(relation) | Field::ThresholdRelation(relation) => Held::Relation(relation),
        Field::RepresentationMetric(metric) | Field::NextMetric(metric) => Held::Metric(metric),
        Field::RepresentationRelation(relation) | Field::NextRelation(relation) => Held::Endpoint(relation),
    }
}

// Every leaf comes from the walk, so none can be answered and then forgotten.
fn fields<'a>(account: &mut Account, causes: &'a Causes) -> Checked<Vec<Entry<'a>>> {
    let count = leaves::count(account, causes)?;
    for _ in 0..count {
        account.row::<Entry<'_>>()?;
    }
    let mut entries = Vec::with_capacity(count);
    leaves::walk(account, causes, |_, leaf| {
        let held = answer(causes, &leaf);
        entries.push(Entry {
            place: leaf.place,
            held,
            leaf,
        });
        Ok(())
    })?;
    Ok(entries)
}

type Subject<'a> = (&'a Quantity, &'a Key, &'a Key);

fn subject(value: &Value) -> Subject<'_> {
    (&value.quantity, &value.boundary, &value.vintage)
}

fn range_subject(range: &RangeSupport) -> Subject<'_> {
    (&range.quantity, &range.boundary, &range.vintage)
}

fn support_subject(support: &Support) -> Subject<'_> {
    match support {
        Support::Exact(value) => subject(value),
        Support::Range(range) => range_subject(range),
    }
}

fn value_kinds(
    pending: &mut Pending,
    account: &mut Account,
    place: Place,
    (quantity, boundary, vintage): Subject<'_>,
) -> Checked {
    if let Quantity::Amount(unit) | Quantity::AmountPerAct(unit) = quantity {
        pending.kind(account, place, unit, Key::DECLARATION)?;
    }
    pending.kind(account, place, boundary, Key::BOUNDARY)?;
    pending.kind(account, place, vintage, Key::BOUNDARY)
}

// The witness of a leaf inside an act also names its leg, coordinate or reference (´tab:pnfirst:reasons´).
fn located(account: &mut Account, causes: &Causes, leaf: &Leaf<'_>, mut error: Refusal) -> Refusal {
    if let Some(witness) = &mut error.fault.witness {
        match within(account, causes, leaf, leaf.place) {
            Ok(row) => witness.within = row,
            Err(stop) => return stop,
        }
    }
    error
}

// Step 2 after the import. An unknown kind waits for the repeated keys too (´rule:pnfirst:competing´).
fn kinds(account: &mut Account, causes: &Causes, entries: &[Entry<'_>], recorded: &Record, maps: &Maps<'_>) -> Checked {
    let mut pending = Pending::default();
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        let first = pending.0.is_none();
        let result = (|| -> Checked {
            match &entry.held {
                Held::Delivery(_)
                | Held::Excluded(_)
                | Held::Position(_)
                | Held::Relation(_)
                | Held::Endpoint(_)
                | Held::Metric(_)
                | Held::Bare => {}
                Held::Complete(Completion::Complete(key)) => pending.kind(account, place, key, Key::BOUNDARY)?,
                Held::Complete(Completion::Incomplete(keys)) => {
                    for key in keys {
                        account.visit()?;
                        pending.kind(account, place, key, Key::ROLE)?;
                    }
                }
                Held::Conditional(key, act, tag) => {
                    let Some(act) = act else {
                        return Err(mistake(account, place));
                    };
                    // Only a listed family fixes these kinds, and a name is listed as a declaration (´tab:pnfirst:priority´).
                    if act.family.tag == Key::DECLARATION
                        && let Some(row) = acts::family(account, acts::TABLE, &act.family)?
                    {
                        let expected = match *tag {
                            Key::ACTOR => Some(Key::ACTOR),
                            Key::ROLE => {
                                let Some(leg) = entry.leaf.inner.and_then(|i| act.incidence.get(i as usize)) else {
                                    return Err(mistake(account, place));
                                };
                                acts::end(account, row, &leg.role)?
                            }
                            _ => Some(row.last.unwrap_or(row.first)),
                        };
                        if let Some(expected) = expected {
                            pending.kind(account, place, key, expected)?;
                        }
                    }
                }
                Held::Key(key, tag, _) => pending.kind(account, place, key, *tag)?,
                Held::Value(source, ..) => value_kinds(&mut pending, account, place, subject(source))?,
            }
            Ok(())
        })();
        if let Err(stop) = result {
            return Err(located(account, causes, &entry.leaf, stop));
        }
        if first
            && entry.leaf.inner.is_some()
            && let Some(fault) = pending.0.take()
        {
            let refusal = located(account, causes, &entry.leaf, fault.into());
            if refusal.fault.reason != Reason::KIND {
                return Err(refusal);
            }
            pending.0 = Some(*refusal.fault);
        }
    }
    // Attempts have an early key check, but their numbers can only be judged once width is known.
    for (index, row) in recorded.attempts.iter().enumerate() {
        account.visit()?;
        let row_place = |name| at(record(name), index);
        value_kinds(&mut pending, account, row_place("record.attempts.rung"), subject(&row.rung))?;
        value_kinds(
            &mut pending,
            account,
            row_place("record.attempts.support"),
            support_subject(&row.support),
        )?;
    }
    trial::keys(account, &recorded.image, &mut pending, |account| maps.unique(account))?;
    pending.finish(account)
}

fn known(account: &mut Account, key: &Key, choices: &[&str], place: Place) -> Checked {
    for name in choices {
        account.visit()?;
        if account.equal(&key.bytes, name.as_bytes())? {
            return Ok(());
        }
    }
    one(account, place, Reason::NAME, FindingState::Unresolved, key)
}

// Remember missing entries but do not decide coverage until every supplied relation is understood.
fn rules<const N: usize>(
    account: &mut Account,
    rows: &[(usize, &Rule)],
    field_name: &'static str,
    table: [(&str, Relation, &'static str); N],
) -> Checked<Option<Place>> {
    for (index, row) in rows {
        account.visit()?;
        let mut found = false;
        for (name, relation, _) in &table {
            account.visit()?;
            if account.equal(&row.name.bytes, name.as_bytes())? {
                let correct = account.same(&row.relation, relation)?;
                if !correct {
                    unsupported(
                        account,
                        at(field(field_name), *index),
                        Reason::RELATION,
                        Operand::Relation(row.relation.clone()),
                    )?;
                }
                found = true;
                break;
            }
        }
        if !found {
            one(
                account,
                at(field(field_name), *index),
                Reason::NAME,
                FindingState::Unresolved,
                &row.name,
            )?;
        }
    }
    for (label, _, name) in table {
        if count(account, rows.iter().map(|(_, r)| &r.name), label.as_bytes())? == 0 {
            return Ok(Some(field(name)));
        }
    }
    Ok(None)
}

fn names(account: &mut Account, entries: &[Entry<'_>], maps: &Maps<'_>) -> Checked {
    use Relation::{GreaterEqual, LessEqual};
    for entry in entries {
        account.visit()?;
        match &entry.held {
            Held::Excluded(key) => return one(account, entry.place, Reason::FORM, FindingState::Unresolved, key),
            Held::Key(key, _, Allowed(choices)) => known(account, key, choices, entry.place)?,
            Held::Endpoint(relation) => {
                let same = account.same(*relation, &LessEqual)?;
                if !same {
                    return unsupported(account, entry.place, Reason::RELATION, Operand::Relation((*relation).clone()));
                }
            }
            _ => {}
        }
    }
    let rule = rules(
        account,
        maps.rules.rows(),
        "controller.rules",
        [
            ("deadband", LessEqual, "controller.rules[deadband]"),
            ("absolute-cap", LessEqual, "controller.rules[absolute-cap]"),
            ("relative-cap", LessEqual, "controller.rules[relative-cap]"),
            ("floor", GreaterEqual, "controller.rules[floor]"),
            ("policy", LessEqual, "controller.rules[policy]"),
        ],
    )?;
    let threshold = rules(
        account,
        maps.thresholds.rows(),
        "standing_rules.thresholds",
        [
            ("fence", LessEqual, "standing_rules.thresholds[fence]"),
            ("safety", GreaterEqual, "standing_rules.thresholds[safety]"),
            ("door", GreaterEqual, "standing_rules.thresholds[door]"),
        ],
    )?;
    if let Some(place) = rule {
        return Err(invalid(account, place, Reason::MISSING, FindingState::Contradicted));
    }
    if let Some(place) = threshold {
        return Err(invalid(account, place, Reason::MISSING, FindingState::Contradicted));
    }
    acts::mandatory(account, maps)?;
    for (index, row) in maps.coordinates.rows() {
        account.visit()?;
        let place = at(field("standing_rules.coordinates"), *index);
        let names = acts::listed(account, &row.family, place)?.names;
        if !acts::has(account, names, &row.name)? {
            return acts::coordinate(account, place, Reason::EXTRA, &row.family, &row.name);
        }
    }
    // Two families can have a coordinate of the same name, so each looks for its own (´conv:pnfirst:clips´).
    for row in acts::TABLE {
        account.visit()?;
        let family = acts::declared(account, row.name)?;
        if maps.families.find(account, (&family, None))?.is_none() {
            continue;
        }
        for (name, &absent) in row.names.iter().zip(row.coordinates) {
            let name = acts::declared(account, name)?;
            let found = maps.coordinates.find(account, (&family, Some(&name)))?;
            prove(account, found.is_some(), field(absent), Reason::MISSING)?;
        }
    }
    Ok(())
}

fn key_pair(account: &mut Account, place: Place, reason: Reason, state: FindingState, expected: &Key, actual: &Key) -> Checked {
    account.row::<Witness>()?;
    let shown = Shown::Both {
        expected: Some(Operand::Key(account.keep(expected)?)),
        actual: Some(Operand::Key(account.keep(actual)?)),
    };
    Err(refusal(account, place, reason, state, None, shown))
}

// The quantity with its unit and then the use, without the vintage.
fn judge_use(
    account: &mut Account,
    place: Place,
    (quantity, boundary, _): Subject<'_>,
    expected: Magnitude<'_>,
    state: FindingState,
    at: &Key,
) -> Checked {
    account.visit()?;
    match (quantity, expected) {
        (Quantity::Count, Magnitude::Count) | (Quantity::Ratio, Magnitude::Ratio) => {}
        (Quantity::Amount(unit), Magnitude::Money(wanted)) | (Quantity::AmountPerAct(unit), Magnitude::Price(wanted)) => {
            let correct = account.same(unit, wanted)?;
            if !correct {
                return key_pair(account, place, Reason::UNIT, state, wanted, unit);
            }
        }
        _ => {
            account.row::<Witness>()?;
            let wanted = match expected {
                Magnitude::Count => Quantity::Count,
                Magnitude::Ratio => Quantity::Ratio,
                Magnitude::Price(unit) => Quantity::AmountPerAct(account.keep(unit)?),
                Magnitude::Money(unit) => Quantity::Amount(account.keep(unit)?),
            };
            let shown = Shown::Both {
                expected: Some(Operand::Quantity(wanted)),
                actual: Some(Operand::Quantity(account.keep(quantity)?)),
            };
            return Err(refusal(account, place, Reason::QUANTITY, state, None, shown));
        }
    }
    let used = account.same(boundary, at)?;
    if !used {
        return key_pair(account, place, Reason::USE, state, at, boundary);
    }
    Ok(())
}

fn judge_subject(
    account: &mut Account,
    place: Place,
    subject: Subject<'_>,
    expected: Magnitude<'_>,
    state: FindingState,
    at: &Key,
) -> Checked {
    judge_use(account, place, subject, expected, state, at)?;
    let (_, _, vintage) = subject;
    let declared = account.same(vintage, at)?;
    if !declared {
        return key_pair(account, place, Reason::VINTAGE, state, at, vintage);
    }
    Ok(())
}

// A coordinate of an earlier act is used now and keeps its own date. Keys have no order in time, so only the current
// boundary and the successor can be refused (´alg:pnsecond:dates´).
fn judge_earlier(account: &mut Account, place: Place, value: &Value, expected: Magnitude<'_>, frame: &Frame) -> Checked {
    let state = FindingState::Contradicted;
    judge_use(account, place, subject(value), expected, state, &frame.current)?;
    for boundary in [&frame.current, &frame.successor] {
        if account.same(&value.vintage, boundary)? {
            return one(account, place, Reason::VINTAGE, state, &value.vintage);
        }
    }
    Ok(())
}

fn spelling(account: &mut Account, place: Place, source: &Value, quantity: Magnitude<'_>) -> Result<(), Fault> {
    if matches!(quantity, Magnitude::Count) {
        verifier::natural(place, source, account)?;
    } else {
        verifier::read(place, &source.number, account)?;
    }
    Ok(())
}

fn count<'a>(account: &mut Account, keys: impl Iterator<Item = &'a Key>, name: &[u8]) -> Checked<usize> {
    let mut total = 0_usize;
    for key in keys {
        account.visit()?;
        total += usize::from(account.equal(&key.bytes, name)?);
    }
    Ok(total)
}

// The standing rules declare the first two families alone or every one, and a third name in any of these lists asks for all
// (´dec:pnacts:declared´).
fn required_families(account: &mut Account, maps: &Maps<'_>) -> Checked<&'static [acts::Family]> {
    let keys = maps
        .catalogue()
        .map(|(_, _, act)| &act.family)
        .chain(maps.families.rows().iter().map(|(_, key)| *key))
        .chain(maps.coordinates.rows().iter().map(|(_, row)| &row.family))
        .chain(maps.masses.rows().iter().map(|(_, row)| &row.family));
    for key in keys {
        account.visit()?;
        if acts::family(account, acts::FIRST, key)?.is_none() {
            return Ok(acts::TABLE);
        }
    }
    Ok(acts::FIRST)
}

fn coverage(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for row in required_families(account, maps)? {
        let clips = maps.families.rows().iter().map(|(_, key)| *key);
        let listed = count(account, clips, row.name.as_bytes())?;
        prove(account, listed != 0, field(row.clip), Reason::MISSING)?;
    }
    // The first missing weight follows supplied order even for a zero share (´alg:pnset:read´).
    for (index, mass) in causes.standing_rules.masses.iter().enumerate() {
        account.visit()?;
        if maps.weights.find(account, (&mass.domain, None))?.is_none() {
            let place = at(field("standing_rules.masses"), index);
            return one(account, place, Reason::MISSING, FindingState::Contradicted, &mass.domain);
        }
    }
    account.visit()?;
    prove(
        account,
        !maps.parameters.rows().is_empty(),
        field("standing_rules.parameters[e]"),
        Reason::MISSING,
    )
}

fn number(account: &mut Account, place: Place, value: &Value) -> Result<Number, Fault> {
    verifier::read(place, &value.number, account)
}

fn literal(account: &mut Account, place: Place, text: &'static str) -> Result<Number, Fault> {
    account.text(text.len())?;
    verifier::read(place, &Fraction(text.into()), account)
}

// Zero in the unit and with the dates of the value that is compared with it.
fn zero_like(account: &mut Account, place: Place, value: &Value) -> Checked<Value> {
    account.row::<Value>()?;
    let zero = literal(account, place, "0")?.into_fraction();
    Ok(account.value(&value.quantity, &value.boundary, &value.vintage, zero)?)
}

fn witness(account: &mut Account, evidence: &mut Vec<Comparison>, comparison: Comparison) -> Checked {
    account.row::<Comparison>()?;
    evidence.reserve_exact(1);
    evidence.push(comparison);
    Ok(())
}

fn holds(relation: &Relation, order: std::cmp::Ordering) -> bool {
    match relation {
        Relation::Greater => order.is_gt(),
        Relation::LessEqual => order.is_le(),
        Relation::Less => order.is_lt(),
        Relation::GreaterEqual => order.is_ge(),
    }
}

fn compare_values(
    account: &mut Account,
    place: Place,
    left: &Value,
    relation: Relation,
    right: &Value,
) -> Checked<(bool, Comparison)> {
    let first = number(account, place, left)?;
    let second = number(account, place, right)?;
    let order = verifier::order(place, &first, &second, account)?;
    let passes = holds(&relation, order);
    let evidence = Comparison::Tested(Tested {
        subject: None,
        left: exact(account, left)?,
        relation,
        right: exact(account, right)?,
        verdict: if passes { Verdict::Pass } else { Verdict::Fail },
    });
    Ok((passes, evidence))
}

// The absolute difference can exceed the component bound even for two admitted
// prices. A failed directed inequality is a counterexample without subtraction.
fn identity(
    account: &mut Account,
    evidence: &mut Vec<Comparison>,
    place: Place,
    supplied: &Value,
    expected: Number,
    reason: Reason,
    state: FindingState,
) -> Checked<Number> {
    let actual = number(account, place, supplied)?;
    let order = verifier::order(place, &actual, &expected, account)?;
    if order.is_eq() {
        return Ok(expected);
    }
    let left = exact(account, supplied)?;
    account.row::<Value>()?;
    let number = expected.into_fraction();
    let reference = account.value(&supplied.quantity, &supplied.boundary, &supplied.vintage, number)?;
    let right = Support::Exact(Box::new(reference));
    witness(
        account,
        evidence,
        Comparison::Tested(Tested {
            subject: None,
            left,
            right,
            relation: if order.is_gt() {
                Relation::LessEqual
            } else {
                Relation::GreaterEqual
            },
            verdict: Verdict::Fail,
        }),
    )?;
    Err(invalid(account, place, reason, state))
}

// Exact equality implies zero error in either metric because the numeraire is positive.
fn zero_error(account: &mut Account, place: Place, limit: &Value) -> Checked<Comparison> {
    let measured = zero_like(account, place, limit)?;
    let (_, comparison) = compare_values(account, place, &measured, Relation::LessEqual, limit)?;
    Ok(comparison)
}

fn declarations(
    account: &mut Account,
    causes: &Causes,
    maps: &Maps<'_>,
    entries: &[Entry<'_>],
    evidence: &mut Vec<Comparison>,
) -> Checked {
    subjects_and_spelling(account, causes, entries)?;
    coverage(account, causes, maps)?;
    acts::coverage(account, causes, maps)?;
    bounds_and_identities(account, causes, maps, entries, evidence)?;
    descent(account, &causes.standing_rules.rungs, evidence)?;
    bounds(account, causes, maps, evidence)?;
    settings(account, causes, entries, evidence)
}

// Each strength between the two ends against zero, then against the one before it as supplied, because whether the first
// one is supported shows only later (´alg:pnwidth:rungs´).
fn descent(account: &mut Account, rungs: &[Value], evidence: &mut Vec<Comparison>) -> Checked {
    let between = rungs.len().saturating_sub(2);
    for (index, pair) in rungs.windows(2).take(between).enumerate() {
        account.visit()?;
        let place = at(field("standing_rules.rungs"), index + 1);
        let zero = zero_like(account, place, &pair[1])?;
        for (left, right) in [(&zero, &pair[1]), (&pair[1], &pair[0])] {
            let (passes, test) = compare_values(account, place, left, Relation::Less, right)?;
            if !passes {
                // The passed comparisons stand until this one is paid (´conv:pnfirst:witness´).
                witness(account, evidence, test)?;
                evidence.drain(..evidence.len() - 1);
                return Err(invalid(account, place, Reason::ORDER, FindingState::Contradicted));
            }
        }
    }
    Ok(())
}

fn subjects_and_spelling(account: &mut Account, causes: &Causes, entries: &[Entry<'_>]) -> Checked {
    let mut pending = Pending::default();
    // A late misspelling outranks an early unsupported setting (´tab:pnfirst:priority´).
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        if let Held::Value(value, magnitude, at, _) = &entry.held {
            let judged = if entry.leaf.prior_child() {
                judge_earlier(account, place, value, *magnitude, &causes.frame)
            } else {
                judge_subject(account, place, subject(value), *magnitude, FindingState::Contradicted, at)
            };
            judged.map_err(|error| located(account, causes, &entry.leaf, error))?;
            // Only a supplied number outside the reader's range can wait.
            // Account overflow is also Unsupported (´tab:pnfirst:stops´).
            match spelling(account, place, value, *magnitude) {
                Ok(()) => {}
                Err(
                    fault @ Fault {
                        reason: Reason::SIZE, ..
                    },
                ) if fault.place == place => {
                    if pending.0.is_none() {
                        let error = with_number(account, fault, &value.number)?;
                        let error = located(account, causes, &entry.leaf, error.into());
                        if error.fault.reason != Reason::SIZE {
                            return Err(error);
                        }
                        pending.0 = Some(*error.fault);
                    }
                }
                Err(fault) => {
                    let error = with_number(account, fault, &value.number)?;
                    return Err(located(account, causes, &entry.leaf, error.into()));
                }
            }
        }
    }
    pending.finish(account)
}

fn bounds_and_identities(
    account: &mut Account,
    causes: &Causes,
    maps: &Maps<'_>,
    entries: &[Entry<'_>],
    evidence: &mut Vec<Comparison>,
) -> Checked {
    let (frame, present, controller) = (&causes.frame, &causes.present, &causes.controller);
    for entry in entries {
        account.visit()?;
        if let Held::Key(x, _, Same(expected, reason)) = &entry.held {
            let correct = account.same(*x, *expected)?;
            if !correct {
                return key_pair(account, entry.place, *reason, FindingState::Contradicted, expected, x);
            }
        }
    }
    let passed = declaration(account, evidence, &present.representation, PRESENT_LIMIT, PRESENT_STEP)?;
    declaration(account, evidence, &controller.next_representation, NEXT_LIMIT, NEXT_STEP)?;
    let different = !account.same(&frame.current, &frame.successor)?;
    if !different {
        return key_pair(
            account,
            field("frame.successor"),
            Reason::SUCCESSOR,
            FindingState::Contradicted,
            &frame.current,
            &frame.successor,
        );
    }
    for (name, value) in [
        ("present.numeraire", &present.numeraire),
        ("controller.next_numeraire", &controller.next_numeraire),
    ] {
        let place = field(name);
        let base = zero_like(account, place, value)?;
        let (positive, comparison) = compare_values(account, place, value, Relation::Greater, &base)?;
        witness(account, evidence, comparison)?;
        prove(account, positive, place, Reason::POSITIVE)?;
    }
    let fixed = literal(account, field("controller.floor"), "3/37")?;
    identity(
        account,
        evidence,
        field("controller.floor"),
        &controller.floor,
        fixed,
        Reason::FLOOR,
        FindingState::Contradicted,
    )?;
    let (enough, comparison) = compare_values(
        account,
        field("present.wall"),
        &controller.floor,
        Relation::LessEqual,
        &present.wall,
    )?;
    witness(account, evidence, comparison)?;
    prove(account, enough, field("present.wall"), Reason::BELOW_FLOOR)?;
    acts::bindings(account, causes, maps, evidence)?;
    let wall = number(account, field("present.wall"), &present.wall)?;
    let place = field("present.price");
    let numeraire = number(account, field("present.numeraire"), &present.numeraire)?;
    let price = verifier::product(place, &wall, &numeraire, account)?;
    let delivered = match &present.price {
        PriceForm::Supplied(value) => identity(
            account,
            evidence,
            place,
            value,
            price,
            Reason::PRICE,
            FindingState::Contradicted,
        )?,
        PriceForm::RecoverFromProduct => price,
    };
    if let Some(grid) = present.representation.delivery.grid() {
        let place = field(PRESENT);
        let value = match present.representation.metric {
            Metric::Price => &delivered,
            Metric::Wall => &wall,
        };
        let origin = number(account, place, &grid.origin)?;
        let shift = verifier::difference(place, value, &origin, account)?;
        let quantum = number(account, place, &grid.quantum)?;
        let index = verifier::quotient(place, &shift, &quantum, account)?;
        if index.text().contains('/') {
            account.row::<Witness>()?;
            let shown = Shown::One(Operand::Number(index.into_fraction()));
            return Err(refusal(account, place, Reason::GRID, FindingState::Contradicted, None, shown));
        }
    }
    // The test belongs before identity, its passed evidence after membership (´alg:pnwidth:declarations´).
    let comparison = match passed {
        Some(test) => test,
        None => zero_error(account, place, &present.representation.limit)?,
    };
    witness(account, evidence, comparison)
}

const PRESENT: &str = "present.representation";
const NEXT: &str = "controller.next_representation";
const PRESENT_STEP: &str = "present.representation.delivery.quantum";
const NEXT_STEP: &str = "controller.next_representation.delivery.quantum";
const PRESENT_LIMIT: &str = "present.representation.limit";
const NEXT_LIMIT: &str = "controller.next_representation.limit";

/// A Grid needs a positive quantum where Exact needs a zero limit. Return the passed test of a Grid, because only that
/// of the present one is shown, and only after membership (´alg:pnwidth:declarations´).
fn declaration(
    account: &mut Account,
    evidence: &mut Vec<Comparison>,
    form: &super::values::Representation,
    limit: &'static str,
    quantum: &'static str,
) -> Checked<Option<Comparison>> {
    if let Some(grid) = form.delivery.grid() {
        let at = field(quantum);
        let zero = zero_like(account, at, &grid.quantum)?;
        let (positive, test) = compare_values(account, at, &grid.quantum, Relation::Greater, &zero)?;
        if !positive {
            witness(account, evidence, test)?;
            return Err(invalid(account, at, Reason::POSITIVE, FindingState::Contradicted));
        }
        Ok(Some(test))
    } else {
        let at = field(limit);
        let zero = literal(account, at, "0")?;
        identity(
            account,
            evidence,
            at,
            &form.limit,
            zero,
            Reason::ZERO_LIMIT,
            FindingState::Contradicted,
        )?;
        Ok(None)
    }
}

// Passed bounds add no comparison. Keep the paid prefix until both operands of a failure fit (´tab:pnset:tests´).
fn bound(
    account: &mut Account,
    evidence: &mut Vec<Comparison>,
    place: Place,
    value: &Number,
    relation: Relation,
    limit: &Number,
    now: &Key,
) -> Checked {
    if !holds(&relation, verifier::order(place, value, limit, account)?) {
        let reason = match relation {
            Relation::Greater if limit.text() == "0" => Reason::POSITIVE,
            Relation::GreaterEqual if limit.text() == "0" => Reason::NONNEGATIVE,
            _ => Reason::RANGE,
        };
        let mut operand = |n: &Number| {
            account.text(n.text().len())?;
            computed(account, now, n.clone())
        };
        let test = Tested {
            subject: None,
            left: operand(value)?,
            relation,
            right: operand(limit)?,
            verdict: Verdict::Fail,
        };
        witness(account, evidence, Comparison::Tested(test))?;
        return Err(invalid(account, place, reason, FindingState::Contradicted));
    }
    Ok(())
}

fn bounds(account: &mut Account, causes: &Causes, maps: &Maps<'_>, evidence: &mut Vec<Comparison>) -> Checked {
    use Relation::{Greater, GreaterEqual, Less};
    let c = &causes.controller;
    let now = &causes.frame.current;
    let zero = literal(account, field("controller.absolute_cap"), "0")?;
    let one = literal(account, field("controller.relative_cap"), "1")?;
    for (name, value, relation, limit) in [
        ("controller.absolute_cap", &c.absolute_cap, Greater, &zero),
        ("controller.relative_cap", &c.relative_cap, Greater, &zero),
        ("controller.relative_cap", &c.relative_cap, Less, &one),
        ("controller.deadband", &c.deadband, GreaterEqual, &zero),
        ("controller.deadband", &c.deadband, Less, &one),
        ("standing_rules.self_base", &causes.standing_rules.self_base, Greater, &zero),
        ("standing_rules.margin", &causes.standing_rules.margin, Greater, &one),
    ] {
        account.visit()?;
        let place = field(name);
        let n = number(account, place, value)?;
        bound(account, evidence, place, &n, relation, limit, now)?;
    }
    for (index, row) in maps.weights.rows() {
        account.visit()?;
        let place = at(field("standing_rules.weights"), *index);
        let weight = number(account, place, &row.value)?;
        bound(account, evidence, place, &weight, GreaterEqual, &zero, now)?;
    }
    for (index, row) in maps.masses.rows() {
        account.visit()?;
        let place = at(field("standing_rules.masses"), *index);
        let share = number(account, place, &row.value)?;
        bound(account, evidence, place, &share, GreaterEqual, &zero, now)?;
    }
    let mut rows = maps.masses.rows();
    for (_, family) in maps.families.rows() {
        account.visit()?;
        let place = mass_place(account, family)?;
        let (group, rest) = family_rows(account, family, rows)?;
        rows = rest;
        let mut total = literal(account, place, "0")?;
        for (_, mass) in group {
            account.visit()?;
            let share = number(account, place, &mass.value)?;
            // The place names the family alone, so a stop shows whose share was being added (´conv:pnset:cost´).
            total = verifier::sum(place, &total, &share, account)
                .map_err(|fault| books::stopped(account, fault, "add", None, Some(&mass.domain)))?;
        }
        bound(account, evidence, place, &total, GreaterEqual, &one, now)?;
        bound(account, evidence, place, &total, Relation::LessEqual, &one, now)?;
    }
    Ok(())
}

fn mass_place(account: &mut Account, family: &Key) -> Checked<Place> {
    let row = acts::listed(account, family, field("standing_rules.families"))?;
    Ok(field(row.mass))
}

type Shares<'a> = &'a [(usize, &'a Mass)];

// Both indices use key order, so an absent family leaves the next group untouched (´alg:pnset:factors´).
fn family_rows<'a>(account: &mut Account, family: &Key, rows: Shares<'a>) -> Checked<(Shares<'a>, Shares<'a>)> {
    let mut count = 0;
    for (_, mass) in rows {
        account.visit()?;
        if !account.same(family, &mass.family)? {
            break;
        }
        count += 1;
    }
    Ok(rows.split_at(count))
}

pub(in crate::epoch) struct Factors<'a> {
    maps: &'a Maps<'a>,
    pub own: &'a Fraction,
    pub rows: Vec<(&'a Key, Number)>,
}

impl Factors<'_> {
    // Each cell was built from the acts, so its first act and the family of that act are found again (´alg:pnset:cells´).
    // A lost row stops at the field that the question serves (´tab:pnfirst:stops´).
    fn position(&self, a: &mut Account, place: Place, cell: &super::values::Cell) -> Result<usize, Fault> {
        let lost = |a: &Account| *mistake(a, place).fault;
        let key = cell.acts.first().ok_or_else(|| lost(a))?;
        let (_, _, act) = self.maps.lookup(a, key).map_err(|stop| *stop.fault)?.ok_or_else(|| lost(a))?;
        // At most nineteen families. A scan here needs no second copy of the table.
        for (index, (family, _)) in self.rows.iter().enumerate() {
            a.visit()?;
            if a.same(*family, &act.family)? {
                return Ok(index);
            }
        }
        Err(lost(a))
    }
}

// The equal-weight shortcut uses the sum proved in Declarations (´alg:pnset:factors´).
fn factors<'a>(account: &mut Account, causes: &'a Causes, maps: &'a Maps<'a>) -> Checked<Factors<'a>> {
    // Without participants no cell asks for a factor.
    let families: &[(usize, &Key)] = if maps.gross.rows().is_empty() {
        &[]
    } else {
        maps.families.rows()
    };
    let mut result = books::keep_list(account, families.len())?;
    let mut rows = maps.masses.rows();
    for (_, family) in families {
        account.visit()?;
        let place = mass_place(account, family)?;
        let (group, rest) = family_rows(account, family, rows)?;
        rows = rest;
        let mut pairs = books::keep_list(account, group.len())?;
        let mut common = true;
        for &(index, mass) in group {
            account.visit()?;
            let (_, weight) = maps
                .weights
                .find(account, (&mass.domain, None))?
                .ok_or_else(|| mistake(account, place))?;
            if let Some(&(_, _, first)) = pairs.first() {
                common &= account.same(first, &weight.value.number)?;
            }
            pairs.push((index, mass, &weight.value.number));
        }
        let factor = if common {
            let (_, _, weight) = pairs.first().ok_or_else(|| mistake(account, place))?;
            verifier::read(place, weight, account)?
        } else {
            let mut total = literal(account, place, "0")?;
            for (index, mass, weight) in pairs {
                account.visit()?;
                let row = at(field("standing_rules.masses"), index);
                let x = number(account, row, &mass.value)?;
                let y = verifier::read(row, weight, account)?;
                let fault = |a: &mut Account, f, step| books::stopped(a, f, step, None, Some(&mass.domain));
                let term = verifier::product(row, &y, &x, account).map_err(|f| fault(account, f, "multiply"))?;
                total = verifier::sum(row, &total, &term, account).map_err(|f| fault(account, f, "add"))?;
            }
            total
        };
        result.push((*family, factor));
    }
    Ok(Factors {
        maps,
        own: &causes.standing_rules.self_base.number,
        rows: result,
    })
}

fn settings(account: &mut Account, causes: &Causes, entries: &[Entry<'_>], evidence: &mut Vec<Comparison>) -> Checked {
    // A passed test of the next Grid is not listed here (´alg:pnwidth:declarations´).
    for (limit, form, listed) in [
        (PRESENT_LIMIT, &causes.present.representation, true),
        (NEXT_LIMIT, &causes.controller.next_representation, false),
    ] {
        if let Some(grid) = form.delivery.grid() {
            let at = field(limit);
            let (supported, test) = compare_values(account, at, &grid.quantum, Relation::LessEqual, &form.limit)?;
            if listed || !supported {
                witness(account, evidence, test)?;
            }
            if !supported {
                return Err(account.fault(FaultKind::Unsupported, at, Reason::SETTING).into());
            }
        }
    }
    let profile = &causes.standing_rules;
    for (name, size, supported) in [
        ("standing_rules.rungs", profile.rungs.len(), 2..=usize::MAX),
        ("standing_rules.depth_masses", profile.depth_masses.len(), 4..=4),
        ("standing_rules.hop_shape", profile.hop_shape.len(), 4..=4),
    ] {
        account.visit()?;
        if !supported.contains(&size) {
            return unsupported(account, field(name), Reason::SETTING, Operand::Length(size));
        }
    }
    for entry in entries {
        account.visit()?;
        if let Held::Value(value, _, _, Some(setting)) = entry.held {
            // Spelling, subject and all lengths have passed (´alg:pnwidth:settings´). The setting of the margin is the
            // least one that this release supports, and any other is the one supported number (´cav:pnset:margin´).
            let fits = if matches!(entry.leaf.field, Field::Margin(_)) {
                let margin = number(account, entry.place, value)?;
                let least = literal(account, entry.place, setting)?;
                verifier::order(entry.place, &margin, &least, account)?.is_ge()
            } else {
                account.equal(value.number.0.as_bytes(), setting.as_bytes())?
            };
            if !fits {
                account.row::<Witness>()?;
                let shown = Shown::One(Operand::Number(account.keep(&value.number)?));
                return Err(refusal(
                    account,
                    entry.place,
                    Reason::SETTING,
                    FindingState::Unresolved,
                    None,
                    shown,
                ));
            }
        }
    }
    let between = profile.rungs.len().saturating_sub(2);
    for (index, rung) in profile.rungs.iter().enumerate().skip(1).take(between) {
        account.visit()?;
        let place = at(field("standing_rules.rungs"), index);
        if !supported_power(account, place, &rung.number)? {
            account.row::<Witness>()?;
            let shown = Shown::One(Operand::Number(account.keep(&rung.number)?));
            return Err(refusal(
                account,
                place,
                Reason::SETTING,
                FindingState::Unresolved,
                None,
                shown,
            ));
        }
    }
    Ok(())
}

// Descent and the fixed ends leave proper positive fractions. A dyadic exponent has the tighter limit because its
// numerator powers the last root exactly even at the finest precision (´alg:pnwidth:rungs´).
fn supported_power(a: &mut Account, place: Place, strength: &Fraction) -> Checked<bool> {
    let (top, bottom) = strength.0.split_once('/').ok_or_else(|| mistake(a, place))?;
    if digits::compare(top, "4096", a)?.is_gt() || digits::compare(bottom, "18446744073709551615", a)?.is_gt() {
        return Ok(false);
    }
    a.order(1, bottom.len())?;
    let denominator = bottom.parse::<u64>().map_err(|_| mistake(a, place))?;
    Ok(!denominator.is_power_of_two() || digits::compare(top, "23", a)?.is_le())
}

fn empty_ledger(account: &mut Account, frame: &Frame) -> Checked<Ledger> {
    // The total starts with the same eleven zeros as each new author.
    account.row::<Ledger>()?;
    Ok(Ledger {
        acts: Vec::new(),
        authors: Vec::new(),
        total: zero_columns(account, frame)?,
    })
}

fn zero_columns(account: &mut Account, frame: &Frame) -> Checked<Columns> {
    let amount = Quantity::Amount(account.keep(&frame.unit)?);
    let mut zero = |quantity: &Quantity| {
        let zero = literal(account, epoch("Epoch.ledger"), "0")?;
        account.value(quantity, &frame.current, &frame.current, zero.into_fraction())
    };
    Ok(Columns {
        prior_gross: zero(&amount)?,
        prior_debit: zero(&amount)?,
        prior_count: zero(&Quantity::Count)?,
        residual: zero(&amount)?,
        increment: zero(&amount)?,
        new_count: zero(&Quantity::Count)?,
        charge: zero(&amount)?,
        gross: zero(&amount)?,
        debit: zero(&amount)?,
        balance: zero(&amount)?,
        count: zero(&Quantity::Count)?,
    })
}

fn exact(account: &mut Account, value: &Value) -> Checked<Support> {
    Ok(Support::Exact(Box::new(account.copy(value)?)))
}

fn computed(account: &mut Account, at: &Key, number: Number) -> Checked<Support> {
    account.row::<Value>()?;
    Ok(Support::Exact(Box::new(account.value(
        &Quantity::Ratio,
        at,
        at,
        number.into_fraction(),
    )?)))
}

/// The same for a range between two calculated ends.
fn computed_range(account: &mut Account, at: &Key, lower: Number, upper: Number) -> Checked<Support> {
    account.row::<RangeSupport>()?;
    Ok(Support::Range(Box::new(RangeSupport {
        quantity: Quantity::Ratio,
        boundary: account.keep(at)?,
        vintage: account.keep(at)?,
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    })))
}

// A required attempt that is absent, or one behind the last required (´conv:pnwidth:attempt´).
fn wrong_count<T>(account: &mut Account, position: usize, why: Reason, rung: &Value) -> Checked<T> {
    account.row::<Witness>()?;
    let shown = Shown::One(Operand::Value(account.keep(rung)?));
    let place = at(record("record.attempts"), position);
    Err(refusal(account, place, why, FindingState::Defective, None, shown))
}

// Both ends and the text of the upper one. An end that is too large waits.
fn read_support<'a>(
    account: &mut Account,
    support: &'a Support,
    place: Place,
    position: usize,
) -> Checked<(Option<Number>, Option<Number>, &'a Fraction, Pending)> {
    let mut pending = Pending::default();
    let mut parse = |point: Place, text: &Fraction| pending.parse(account, point, text);
    let (low, high, end) = match support {
        Support::Exact(value) => {
            let point = parse(place, &value.number)?;
            if let Some(number) = &point {
                account.text(number.text().len())?;
            }
            (point.clone(), point, &value.number)
        }
        Support::Range(range) => (
            parse(at(record("record.attempts.support.lower"), position), &range.lower)?,
            parse(at(record("record.attempts.support.upper"), position), &range.upper)?,
            &range.upper,
        ),
    };
    Ok((low, high, end, pending))
}

fn with_number(account: &mut Account, mut fault: Fault, number: &Fraction) -> Result<Fault, Fault> {
    if matches!(fault.reason, Reason::SIZE | Reason::SPELLING) {
        account.row::<Witness>()?;
        fault.witness = Some(Box::new(Witness {
            within: None,
            shown: Shown::One(Operand::Number(account.keep(number)?)),
        }));
    }
    Ok(fault)
}

impl Check {
    // Keep the two endpoint proofs separate, even when the lower comparison fails.
    fn bounded(&mut self, place: Place, now: &Key, low: Number, target: Number, high: Number) -> Checked<bool> {
        let account = &mut self.account;
        let below = verifier::order(place, &low, &target, account)?.is_le();
        let above = verifier::order(place, &target, &high, account)?.is_le();
        let left = computed(account, now, low)?;
        let center = computed(account, now, target)?;
        let copy = account.keep(&center)?;
        let right = computed(account, now, high)?;
        for (lhs, rhs, pass) in [(left, center, below), (copy, right, above)] {
            let comparison = Comparison::Tested(Tested {
                subject: None,
                left: lhs,
                relation: Relation::LessEqual,
                right: rhs,
                verdict: if pass { Verdict::Pass } else { Verdict::Fail },
            });
            self.witness(comparison)?;
        }
        Ok(below && above)
    }

    // Read the rung and both ends in one pass, before anything is judged by them. An end that is too large hides
    // neither a misspelled other end nor a wrong rung (´alg:pnfirst:attempt´).
    fn read_attempt<'a>(
        &mut self,
        row: &'a Attempt,
        required: &Value,
        now: &Key,
        position: usize,
    ) -> Checked<(Number, Number, &'a Fraction, Number)> {
        let account = &mut self.account;
        let rung = at(record("record.attempts.rung"), position);
        let place = at(record("record.attempts.support"), position);
        judge_subject(
            account,
            rung,
            subject(&row.rung),
            Magnitude::Ratio,
            FindingState::Defective,
            now,
        )?;
        let readable = match spelling(account, rung, &row.rung, Magnitude::Ratio) {
            Ok(()) => true,
            Err(Fault {
                reason: Reason::SIZE, ..
            }) => false,
            Err(fault) => return Err(with_number(account, fault, &row.rung.number)?.into()),
        };

        judge_subject(
            account,
            place,
            support_subject(&row.support),
            Magnitude::Ratio,
            FindingState::Defective,
            now,
        )?;
        let (lower, upper, high, pending) = read_support(account, &row.support, place, position)?;
        if !readable {
            // A rung that is too large is a wrong one. nrz cannot order it, so both stand there without a relation.
            account.row::<Witness>()?;
            let shown = Shown::Both {
                expected: Some(Operand::Value(account.keep(required)?)),
                actual: Some(Operand::Value(account.keep(&row.rung)?)),
            };
            return Err(refusal(account, rung, Reason::RUNG, FindingState::Defective, None, shown));
        }
        let expected = number(account, rung, required)?;
        let strength = identity(
            account,
            &mut self.evidence,
            rung,
            &row.rung,
            expected,
            Reason::RUNG,
            FindingState::Defective,
        )?;
        pending.finish(account)?;
        // An end that was not read has ended the pass.
        let (Some(lower), Some(upper)) = (lower, upper) else {
            return Err(mistake(account, place));
        };
        Ok((lower, upper, high, strength))
    }

    // Follow the published attempts through the first that passes (´alg:pnwidth:prefix´). At any width their own upper
    // ends decide how far, and the reader only proves them (´rule:pnwidth:published´). Return the selected strength and
    // the end that the certificate tests. Both are paid before the finding that shows the selection, so only a surplus
    // row can still stop behind it (´tab:pnfirst:findings´).
    fn attempts(&mut self, causes: &Causes, recorded: &Record, width: Option<&Number>) -> Checked<(Value, Fraction)> {
        let rungs = &causes.standing_rules.rungs;
        let Some((zero, strengths)) = rungs.split_last() else {
            return Err(mistake(&self.account, field("standing_rules.rungs")));
        };
        let positive = strengths.len();
        let rows = &recorded.attempts;
        // Unequal numbers leave room for a missing or surplus row and judge nothing yet.
        self.begin(Part::Attempts, rows.len().min(positive) + usize::from(rows.len() != positive))?;
        let current = &causes.frame.current;
        let mut gains = None;
        for (position, required) in strengths.iter().enumerate() {
            self.account.visit()?;
            let Some(row) = rows.get(position) else {
                return wrong_count(&mut self.account, position, Reason::MISSING, required);
            };
            let place = at(record("record.attempts.support"), position);
            let (lower, upper, high, strength) = self.read_attempt(row, required, current, position)?;
            let account = &mut self.account;
            if verifier::order(place, &lower, &upper, account)?.is_gt() {
                let left = computed(account, current, lower)?;
                let right = computed(account, current, upper)?;
                self.witness(Comparison::Tested(Tested {
                    subject: None,
                    left,
                    relation: Relation::LessEqual,
                    right,
                    verdict: Verdict::Fail,
                }))?;
                return Err(invalid(&self.account, place, Reason::ORDER, FindingState::Defective));
            }

            let passes = if let Some(width) = width {
                let cache = if let Some(cache) = &mut gains {
                    cache
                } else {
                    let wall = number(account, field("present.wall"), &causes.present.wall)?;
                    let depth = causes.standing_rules.depth_masses.len();
                    let margin = &causes.standing_rules.margin.number;
                    gains.insert(fence::Gains::new(account, depth, width, wall, margin)?)
                };
                self.fence(cache, &strength, row, (&lower, &upper), position)?
            } else {
                self.zero_support(place, current, row, (lower, upper), high)?
            };
            if !passes && position + 1 < positive {
                self.establish(place);
                continue;
            }

            // Strength zero has no attempt, and its fence is exactly zero, its own number (´alg:pnfirst:gates´).
            let (chosen, end) = if passes { (required, high) } else { (zero, &zero.number) };
            let account = &mut self.account;
            let selected = account.keep(chosen)?;
            let q = account.keep(end)?;
            let shown = account.keep(chosen)?;
            self.finding(place, FindingState::Established, None).detail = Some(Detail::Selected(shown));
            if let Some(extra) = rows.get(position + 1) {
                self.account.visit()?;
                return wrong_count(&mut self.account, position + 1, Reason::EXTRA, &extra.rung);
            }
            return Ok((selected, q));
        }
        Err(mistake(&self.account, field("standing_rules.rungs")))
    }

    // Width is zero and the declared gain cap is finite. Thus zero is an independent identity for mC, even when the
    // supplied range is wider (´alg:pnfirst:attempt´).
    fn zero_support(
        &mut self,
        place: Place,
        current: &Key,
        row: &Attempt,
        (lower, upper): (Number, Number),
        high: &Fraction,
    ) -> Checked<bool> {
        let zero = literal(&mut self.account, place, "0")?;
        let contained = self.bounded(place, current, lower, zero, upper)?;
        prove(&self.account, contained, place, Reason::SUPPORT)?;
        // Only a support that contains zero is compared with one (´conv:pnwidth:attempt´).
        let account = &mut self.account;
        let ceiling = literal(account, place, "1")?;
        let end = Number::paid(&high.0, account)?;
        let passes = verifier::order(place, &end, &ceiling, account)?.is_le();
        let right = computed(account, current, ceiling)?;
        let supplied = match &row.support {
            Support::Exact(value) => exact(account, value)?,
            Support::Range(range) => Support::Range(Box::new(account.copy(range.as_ref())?)),
        };
        let selection = Comparison::Tested(Tested {
            subject: None,
            left: supplied,
            relation: Relation::LessEqual,
            right,
            verdict: if passes { Verdict::Pass } else { Verdict::Indecisive },
        });
        self.witness(selection)?;
        Ok(passes)
    }

    // The findings of Allocation lend their frozen rows, and the proof writes only into the evidence of the next finding.
    // They are back before a stop adds its own (´conv:pnwidth:trial-join´).
    fn read_standings(
        &mut self,
        causes: &Causes,
        books: &books::Books,
        start: usize,
        rows: &[impl trial::Row],
        strength: (&Fraction, &Factors<'_>),
        q: Option<&Fraction>,
    ) -> Checked<Vec<Standing>> {
        let findings = std::mem::take(&mut self.findings);
        let proof = self.read_map(causes, &books.ledger, &findings[start..], rows, strength, q);
        self.findings = findings;
        self.standings(causes, books, rows, &proof?)
    }

    // Lend the map its rows in Actor order, from the ledger and the findings of Allocation, with the depth masses of the
    // accepted profile, and prove every claim of the image with it (´conv:pnwidth:trial-join´), (´alg:pnwidth:join-four´).
    fn read_map(
        &mut self,
        causes: &Causes,
        ledger: &Ledger,
        findings: &[Finding],
        rows: &[impl trial::Row],
        strength: (&Fraction, &Factors<'_>),
        q: Option<&Fraction>,
    ) -> Checked<image::Proved> {
        use books::keep_list;
        let a = &mut self.account;
        // The persons below end with the rows, so the proof could not tell that somebody has none (´alg:pnwidth:read´).
        if rows.len() != ledger.authors.len() {
            return Err(mistake(a, epoch("Epoch.trial")));
        }
        let mut actors = keep_list(a, rows.len())?;
        let mut cells = keep_list(a, causes.entering.prior.len() + ledger.acts.len())?;
        let mut masses = keep_list(a, rows.len())?;
        let mut hulls = keep_list(a, rows.len())?;
        let mut images = keep_list(a, rows.len())?;
        for ((author, finding), row) in ledger.authors.iter().zip(findings).zip(rows) {
            a.visit()?;
            let Some(Detail::Allocation {
                cells: group,
                source,
                hull,
            }) = &finding.detail
            else {
                return Err(mistake(a, epoch("Epoch.trial")));
            };
            actors.push(&author.actor);
            for cell in group {
                a.visit()?;
                cells.push(cell);
            }
            masses.push(hop::Mass {
                balance: &author.columns.balance.number,
                count: &author.columns.count.number,
                emission: &source.emission.number,
            });
            hulls.push(Pair {
                lower: a.keep(&hull.lower.number)?,
                upper: a.keep(&hull.upper.number)?,
            });
            images.push(Pair {
                lower: a.keep(&row.range().lower)?,
                upper: a.keep(&row.range().upper)?,
            });
        }
        let mut claims = keep_list(a, rows.len())?;
        for (row, image) in rows.iter().zip(&images) {
            a.visit()?;
            claims.push(image::Claim {
                actor: row.actor(),
                image,
            });
        }
        let mut points = Vec::new();
        if q.is_some() {
            points = keep_list(a, rows.len())?;
            for row in rows {
                a.visit()?;
                let value = row.point().ok_or_else(|| mistake(a, epoch("Epoch.trial")))?;
                points.push(a.keep(&value.number)?);
            }
        }
        let mut hops = keep_list(a, causes.standing_rules.depth_masses.len())?;
        for mass in &causes.standing_rules.depth_masses {
            a.visit()?;
            hops.push(a.keep(&mass.number)?);
        }
        let map = image::Map {
            hops: &hops,
            actors: &actors,
            cells: &cells,
            masses: &masses,
            u: &causes.present.numeraire.number,
            wall: &causes.present.wall.number,
            strength: strength.0,
            factors: Some(strength.1),
        };
        self.prove(
            &causes.frame.current,
            &map,
            &hulls,
            q.map(|end| (end, points.as_slice(), &causes.standing_rules.margin.number)),
            &claims,
        )
    }

    fn capacity_and_policy(&mut self, causes: &Causes, ledger: &Ledger) -> Checked {
        let present = &causes.present;
        // Capacity binds the new acts k, not the cumulative count H.
        let k = &ledger.total.new_count;
        for (part, place, left, right, reason) in [
            (
                Part::Capacity,
                field("present.capacity"),
                k,
                &present.capacity,
                Reason::CAPACITY,
            ),
            (
                Part::Policy,
                field("present.policy"),
                &present.wall,
                &present.policy,
                Reason::POLICY,
            ),
        ] {
            self.begin(part, 1)?;
            self.gate(place, left, Relation::LessEqual, right, reason)?;
            self.establish(place);
        }
        Ok(())
    }

    // A cut already paid for its comparison row during selection (´conv:pnwidth:cuts´).
    fn retain(&mut self, proof: Comparison) {
        self.evidence.reserve_exact(1);
        self.evidence.push(proof);
    }

    // A stop while paying for the Barrier preserves the listed test (´conv:pnfirst:witness´).
    fn barrier(&mut self, place: Place, state: FindingState, reason: Reason) -> Checked<Conclusion> {
        let evidence = self.copy_last(place)?;
        self.finding(place, state, Some(reason));
        Ok(Conclusion::Undelivered {
            barrier: Barrier { reason, evidence },
        })
    }

    /// Exact delivers the ideal and a Grid the price that it selects. The declarations have shown F ≤ w. So the ideal
    /// and every eligible price keep the floor and both caps, and one exact call binds each pair. That leaves the error
    /// and the policy to test (´alg:pnwidth:certify´). An inverse gives no rational identity. Under Exact its last failed
    /// probe therefore ends it undecided (´tab:pnwidth:price´).
    fn deliver(&mut self, causes: &Causes, ledger: Ledger, standing: Vec<Standing>, choice: Choice) -> Checked<Conclusion> {
        use super::grid::{Branch, Inverse, Search, Selection};
        let controller = &causes.controller;
        let form = &controller.next_representation;
        let next = &causes.frame.successor;
        let (name, branch) = match &choice {
            Choice::Chosen { branch, ideal } => (branch, Branch::Rational { ideal }),
            Choice::Inverse {
                branch,
                direction,
                target,
            } => (
                branch,
                Branch::Inverse(Inverse {
                    direction: *direction,
                    target,
                }),
            ),
            Choice::Undecided(_) => return Err(mistake(&self.account, field("present.wall"))),
        };
        let (wall, price) = if let Some(grid) = form.delivery.grid() {
            let question = Selection {
                metric: &form.metric,
                origin: &grid.origin.number,
                quantum: &grid.quantum.number,
                numeraire: &controller.next_numeraire,
                wall: &causes.present.wall,
                branch,
            };
            match self.select(&question, &price::Limits::from(causes))? {
                Search::Ended(proof) => {
                    // An empty interval ends with its test of indices, an open split with one of gain.
                    let (place, state, reason) = match proof {
                        Comparison::Tested(_) => (field(NEXT), FindingState::Contradicted, Reason::GRID),
                        _ => (field("present.wall"), FindingState::Unresolved, Reason::SELECTION),
                    };
                    self.retain(proof);
                    return self.barrier(place, state, reason);
                }
                Search::Chosen((winner, cuts)) => {
                    for cut in cuts.lower.into_iter().chain(cuts.upper) {
                        self.retain(cut);
                    }
                    (winner.wall, winner.price)
                }
            }
        } else {
            let Branch::Rational { ideal } = branch else {
                return self.barrier(field("present.wall"), FindingState::Unresolved, Reason::NO_EXACT_PRICE);
            };
            let account = &mut self.account;
            let delivery = field("controller.next_numeraire");
            let wall = verifier::read(delivery, ideal, account)?;
            let numeraire = number(account, delivery, &controller.next_numeraire)?;
            let price = verifier::product(delivery, &numeraire, &wall, account)?;
            (wall.into_fraction(), price.into_fraction())
        };
        let limit = field(NEXT_LIMIT);
        let error = match form.delivery.grid() {
            Some(grid) => compare_values(&mut self.account, limit, &grid.quantum, Relation::LessEqual, &form.limit)?.1,
            None => zero_error(&mut self.account, limit, &form.limit)?,
        };
        self.witness(error)?;
        let vintage = if self.account.equal(&name.bytes, b"hold")? {
            &causes.frame.current
        } else {
            next
        };
        let scheduled = self.account.value(&Quantity::Ratio, next, vintage, wall)?;
        self.schedule(causes, ledger, standing, choice, scheduled, price)
    }

    /// The selected pair alone meets the policy test (´alg:pnwidth:certify´).
    fn schedule(
        &mut self,
        causes: &Causes,
        ledger: Ledger,
        standing: Vec<Standing>,
        choice: Choice,
        scheduled: Value,
        price: Fraction,
    ) -> Checked<Conclusion> {
        use super::values::InverseIdeal;
        let controller = &causes.controller;
        let next = &causes.frame.successor;
        let now = &causes.frame.current;
        let vintage = &scheduled.vintage;
        let account = &mut self.account;
        let (policy, gate) = match &controller.next_policy {
            NextPolicy::Carry => {
                let number = account.keep(&causes.present.policy.number)?;
                (account.value(&Quantity::Ratio, next, now, number)?, field("present.policy"))
            }
            NextPolicy::Announced(announcement) => (account.keep(announcement)?, field("controller.next_policy")),
        };
        let (allowed, comparison) = compare_values(&mut self.account, gate, &scheduled, Relation::LessEqual, &policy)?;
        self.witness(comparison)?;
        if !allowed {
            return self.barrier(gate, FindingState::Contradicted, Reason::NEXT_POLICY);
        }
        let account = &mut self.account;
        account.row::<Schedule>()?;
        let (branch, ideal) = match choice {
            Choice::Chosen { branch, ideal } => {
                let value = account.value(&Quantity::Ratio, next, vintage, ideal)?;
                (branch, Ideal::Rational(value))
            }
            Choice::Inverse { branch, target, .. } => {
                account.row::<InverseIdeal>()?;
                let bleed = "1/400";
                account.text(bleed.len())?;
                let inverse = InverseIdeal {
                    quantity: Quantity::Ratio,
                    boundary: account.keep(next)?,
                    vintage: account.keep(next)?,
                    gain: account.keep(&causes.standing_rules.gain)?,
                    bleed: Fraction(bleed.into()),
                    target,
                };
                (branch, Ideal::Inverse(Box::new(inverse)))
            }
            Choice::Undecided(_) => return Err(mistake(account, field("present.wall"))),
        };
        let floor_number = account.keep(&controller.floor.number)?;
        let floor = account.value(&Quantity::Ratio, next, vintage, floor_number)?;
        let schedule = Schedule {
            boundary: account.keep(next)?,
            numeraire: account.keep(&controller.next_numeraire)?,
            wall: scheduled,
            price: account.value(&controller.next_numeraire.quantity, next, next, price)?,
            floor,
            policy,
            branch,
            ideal,
        };
        self.establish(epoch("Epoch.schedule"));
        Ok(Conclusion::Valid {
            ledger: Box::new(ledger),
            standing,
            schedule: Box::new(schedule),
        })
    }
}

#[cfg(test)]
mod tests;
