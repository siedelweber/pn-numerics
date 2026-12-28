//! Independent checks in the order of (´tab:pninside:check´).
//! The record gives its copy of the causes and its attempts. Every premise comes from the caller.

use std::cmp::Ordering;

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::verifier::{self, Number},
    leaves::{self, Field, Leaf, at, place},
    ordering::{Index, compare, sorted},
    values::{
        Barrier, Causes, Columns, Comparison, Conclusion, Coordinate, Fault, FaultKind, Finding, FindingState, Fraction, Frame,
        Granularity, Judgment, Key, Ledger, Mass, Metric, Named, NextPolicy, Operation, Part, Place, PriceForm, Projection,
        Quantity, Record, Relation, Rule, Schedule, Support, Tested, Value, Verdict,
    },
};

type Checked<T = ()> = Result<T, Refusal>;

struct Refusal {
    // The opening reserve covers one stop. Keep the error arm small and box only after opening.
    fault: Box<Fault>,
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

fn invalid(account: &Account, place: Place, reason: &'static str, state: FindingState) -> Refusal {
    Refusal {
        fault: Box::new(account.fault(FaultKind::InvalidRequest, place, reason)),
        state,
    }
}

fn judge(account: &Account, ok: bool, place: Place, why: &'static str, state: FindingState) -> Checked {
    ok.then_some(()).ok_or_else(|| invalid(account, place, why, state))
}

fn require(account: &Account, ok: bool, place: Place, reason: &'static str) -> Checked {
    judge(account, ok, place, reason, FindingState::Defective)
}

fn prove(account: &Account, ok: bool, place: Place, reason: &'static str) -> Checked {
    judge(account, ok, place, reason, FindingState::Contradicted)
}

fn admit(account: &Account, supported: bool, place: Place, reason: &'static str) -> Checked {
    if supported {
        Ok(())
    } else {
        Err(account.fault(FaultKind::Unsupported, place, reason).into())
    }
}

// Keep only the first inability in each pass (´rule:pnfirst:competing´).
// A debit error propagates directly, including overflow and an exhausted child loan.
#[derive(Default)]
struct Pending(Option<Fault>);

impl Pending {
    fn kind(&mut self, account: &mut Account, place: Place, key: &Key, expected: u8) -> Checked {
        account.visit()?;
        if key.tag > Key::EVIDENCE {
            self.0
                .get_or_insert_with(|| account.fault(FaultKind::Unsupported, place, "kind"));
            return Ok(());
        }
        account.visit()?;
        require(account, key.tag == expected, place, "kind")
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
    admit(account, listed, place, "edition")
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
    fn verify(&mut self, causes: &Causes, recorded: &Record) -> Checked<Conclusion> {
        let account = &mut self.account;

        // A bad caller edition must not cause a walk of the (potentially much larger) record.
        self.part = Part::Association;
        self.findings.reserve_exact(1);
        account.import(causes)?;
        account.subject(&causes.frame.interpretation, &causes.standing.identity, &causes.frame.current)?;
        account.phase(Phase::Verification);
        edition(account, field("Frame.math"), &causes.frame.math, b"FirstMath")?;
        edition(account, field("Frame.form"), &causes.frame.form, b"FirstRecord")?;
        account.phase(Phase::Preparation);
        account.import(recorded)?;
        account.phase(Phase::Verification);
        edition(account, record("Record.math"), &recorded.math, b"FirstMath")?;
        edition(account, record("Record.form"), &recorded.form, b"FirstRecord")?;
        // Keep the opening reserve free for explaining a refused row debit.
        account.row::<Finding>()?;
        let maps = Maps::index(account, causes)?;
        let entries = fields(account, causes)?;
        kinds(account, &entries, recorded, &maps)?;
        names(account, &entries, &maps)?;
        Copied {
            account,
            causes,
            copy: &recorded.causes,
        }
        .associate(&maps)?;
        self.establish(record("Record.causes"));

        self.begin(Part::Declarations, 1)?;
        declarations(&mut self.account, causes, &maps, &entries, &mut self.evidence)?;
        self.establish(field("Present.price"));

        self.begin(Part::Ledger, 1)?;
        let ledger = empty_ledger(&mut self.account, &causes.frame)?;
        self.vacuous(epoch("Ledger"), "no authors")?;

        // With no authors there is no incoming column. The empty maximum is zero by (´alg:pnfirst:width´).
        self.empty(Part::Allocation, epoch("width"), "no authors")?;
        self.begin(Part::Attempts, 1)?;
        self.attempt(causes, recorded)?;

        // Unique has no payload. There is no source identity to establish on either selected rung.
        self.empty(Part::Equilibrium, record("Record.image"), "no authors")?;
        self.capacity_and_policy(causes, &ledger)?;
        self.begin(Part::Delivery, 1)?;
        self.deliver(causes, ledger)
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

    fn finding(&mut self, place: Place, state: FindingState, reason: Option<&'static str>) -> &mut Finding {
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

    fn empty(&mut self, part: Part, place: Place, why: &'static str) -> Checked {
        self.begin(part, 1)?;
        self.vacuous(place, why)
    }

    fn vacuous(&mut self, place: Place, why: &'static str) -> Checked {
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
        let finding = self.finding(fault.place, state, Some(fault.predicate));
        finding.detail = fault.witness.take().map(super::values::Detail::Refusal);
        if state == FindingState::Unresolved {
            Conclusion::NotEstablished(*fault)
        } else {
            Conclusion::Invalid
        }
    }
}

/// Read the independent question and stop at its first decisive finding (´alg:pnfirst:finish´).
pub(super) fn run(causes: &Causes, record: &Record, limits: Limits) -> Reply<Judgment> {
    let mut check = Check::new(limits);
    // On a refused opening even one element in the findings vector would allocate.
    let conclusion = match check.account.open() {
        Ok(()) => check.verify(causes, record).unwrap_or_else(|refusal| check.stop(refusal)),
        Err(fault) => Conclusion::NotEstablished(fault),
    };
    check.account.reply(Judgment {
        reached: check.part,
        findings: check.findings,
        conclusion,
    })
}

/// The keyed lists of one side in key order. Each row keeps its supplied position.
struct Maps<'a> {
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
        let profile = &causes.standing;
        Ok(Self {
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
    for pair in rows.rows().windows(2) {
        account.visit()?;
        if compare(account, rows.key(pair[0].1), rows.key(pair[1].1))?.is_eq() {
            let place = project(account, pair[1])?[0].place;
            return Err(invalid(account, place, "duplicate", FindingState::Defective));
        }
    }
    Ok(())
}

const FAMILIES: &[&str] = &["Registration", "Opinion"];

enum Expectation<'a> {
    Free,
    Allowed(&'static [&'static str]),
    Same(&'a Key, &'static str),
}

use Expectation::{Allowed, Free, Same};

enum Held<'a> {
    /// Remove this alternative when admitting acts to expose every unfinished arm.
    Later,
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
}

struct Entry<'a> {
    place: Place,
    held: Held<'a>,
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
        Field::Override(_)
        | Field::AnchorActor(_)
        | Field::AnchorProfile(_)
        | Field::AnchorRegistration(_)
        | Field::PriorAmount(_)
        | Field::CompletedActor(_)
        | Field::CompletedAmount(_)
        | Field::Persistent(_)
        | Field::New(_)
        | Field::Prior(_)
        | Field::ActIdentity(_)
        | Field::ActAuthor(_)
        | Field::ActFamily(_)
        | Field::ActSource(_)
        | Field::ActTarget(_)
        | Field::ActCompletion(_)
        | Field::LegRole(_)
        | Field::LegEndpoint(_)
        | Field::LegPosition(_)
        | Field::MandatoryName(_)
        | Field::MandatoryValue(_)
        | Field::ContextualName(_)
        | Field::ContextualValue(_)
        | Field::ActReference(_)
        | Field::ProfileReference(_) => Held::Later,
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
        Field::Boundary(key) | Field::RepresentationBoundary(key) => K(key, boundary, Same(now, "boundary")),
        Field::NextBoundary(key) | Field::NextRepresentationBoundary(key) => K(key, boundary, Same(next, "boundary")),
        Field::RepresentationUnit(key) | Field::NextRepresentationUnit(key) => K(key, decl, Same(&frame.unit, "unit")),
        Field::MassDomain(key) | Field::WeightName(key) => K(key, Key::DOMAIN, Free),
        Field::Family(key) | Field::CoordinateFamily(key) | Field::MassFamily(key) => K(key, decl, Allowed(FAMILIES)),
        Field::Law(key) => K(key, decl, Allowed(&["InterimWall"])),
        Field::Activation(key) => K(key, decl, Allowed(&["ClampedModel"])),
        Field::Gain(key) => K(key, decl, Allowed(&["WallGain"])),
        Field::Lemma(key) => K(key, decl, Allowed(&["ReferenceCap"])),
        Field::ParameterName(key) => K(key, decl, Allowed(&["e"])),
        Field::Numeraire(value) | Field::Price(PriceForm::Supplied(value)) => V(value, Price(&frame.unit), now, None),
        Field::NextNumeraire(value) => V(value, Price(&frame.unit), next, None),
        Field::NextPolicy(NextPolicy::Announced(value)) => V(value, Ratio, next, None),
        Field::RepresentationLimit(value) => V(value, error(&causes.present.representation.metric), now, None),
        Field::NextLimit(value) => V(value, error(&causes.controller.next_representation.metric), next, None),
        Field::Wall(value) | Field::Policy(value) | Field::Floor(value) => V(value, Ratio, now, None),
        Field::Capacity(value) => V(value, Count, now, None),
        Field::Depth(value) => V(value, Count, now, Some("1")),
        Field::Full(value)
        | Field::SelfBase(value)
        | Field::Upper(value)
        | Field::MassValue(value)
        | Field::Weight(value)
        | Field::DepthMass(value)
        | Field::Hop(value) => V(value, Ratio, now, Some("1")),
        Field::Lower(value) => V(value, Ratio, now, Some("-1")),
        Field::Rung(value) => V(value, Ratio, now, Some(if leaf.place.row == Some(0) { "1" } else { "0" })),
        Field::Deadband(value) => V(value, Ratio, now, Some("1/20")),
        Field::AbsoluteCap(value) => V(value, Ratio, now, Some("1/100")),
        Field::RelativeCap(value) => V(value, Ratio, now, Some("1/10")),
        Field::Margin(value) => V(value, Ratio, now, Some("5/4")),
        Field::Parameter(value) => V(value, Ratio, now, Some("1/400")),
        Field::RuleRelation(relation) | Field::ThresholdRelation(relation) => Held::Relation(relation),
        Field::RepresentationMetric(metric) | Field::NextMetric(metric) => Held::Metric(metric),
        Field::RepresentationEndpoint(relation) | Field::NextEndpoint(relation) => Held::Endpoint(relation),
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
        entries.push(Entry { place: leaf.place, held });
        Ok(())
    })?;
    Ok(entries)
}

// The record's copy is compared and never judged (´dec:pnfirst:order´). The compiler does not
// notice a list that `associate` leaves out.
struct Copied<'a> {
    account: &'a mut Account,
    causes: &'a Causes,
    copy: &'a Causes,
}

impl<'a> Copied<'a> {
    fn associate(&mut self, own: &Maps<'a>) -> Checked {
        for (present, field) in [
            (!self.copy.frame.overrides.is_empty(), "Record.causes.Frame.overrides"),
            (!self.copy.frame.anchors.is_empty(), "Record.causes.Frame.anchors"),
            (!self.copy.entering.current.is_empty(), "Record.causes.Entering.current"),
            (!self.copy.entering.prior.is_empty(), "Record.causes.Entering.prior"),
            (
                !self.copy.entering.prior_amounts.is_empty(),
                "Record.causes.Entering.prior-amounts",
            ),
            (!self.copy.entering.completed.is_empty(), "Record.causes.Entering.F"),
            (
                !self.copy.entering.persistent_settlements.is_empty(),
                "Record.causes.Entering.persistent-settlements",
            ),
            (
                !self.copy.entering.new_settlements.is_empty(),
                "Record.causes.Entering.new-settlements",
            ),
        ] {
            if present {
                return Err(invalid(
                    self.account,
                    at(record(field), 0),
                    "binding",
                    FindingState::Contradicted,
                ));
            }
        }
        let copy = Maps::index(self.account, self.copy)?;
        let left = leaves::singles(self.account, self.causes)?;
        let right = leaves::singles(self.account, self.copy)?;
        self.bind(&left, &right)?;
        self.paired(&own.rules, &copy.rules, leaves::rules)?;
        self.paired(&own.families, &copy.families, leaves::families)?;
        self.paired(&own.coordinates, &copy.coordinates, leaves::coordinates)?;
        self.paired(&own.weights, &copy.weights, leaves::weights)?;
        self.paired(&own.masses, &copy.masses, leaves::masses)?;
        self.paired(&own.parameters, &copy.parameters, leaves::parameters)?;
        self.paired(&own.thresholds, &copy.thresholds, leaves::thresholds)?;
        let (own, copy) = (&self.causes.standing, &self.copy.standing);
        self.listed(&own.depth_masses, &copy.depth_masses, leaves::depth_masses)?;
        self.listed(&own.hop_shape, &copy.hop_shape, leaves::hop_shape)?;
        self.listed(&own.rungs, &copy.rungs, leaves::rungs)
    }

    // The caller repeats no key. So at the first two keys that differ the lesser row stands alone.
    fn paired<T, const N: usize>(&mut self, own: &Index<'a, T>, copy: &Index<'a, T>, project: Project<'a, T, N>) -> Checked {
        for step in 0..own.rows().len().max(copy.rows().len()) {
            self.account.visit()?;
            let alone = match (own.rows().get(step), copy.rows().get(step)) {
                (Some(&left), Some(&right)) => match compare(self.account, own.key(left.1), copy.key(right.1))? {
                    Ordering::Equal => {
                        let (left, right) = (project(self.account, left)?, project(self.account, right)?);
                        self.bind(&left, &right)?;
                        continue;
                    }
                    Ordering::Less => left,
                    Ordering::Greater => right,
                },
                (Some(&row), None) | (None, Some(&row)) => row,
                (None, None) => break,
            };
            let place = project(self.account, alone)?[0].copy;
            return Err(invalid(self.account, place, "binding", FindingState::Contradicted));
        }
        Ok(())
    }

    fn listed<const N: usize>(&mut self, own: &'a [Value], copy: &'a [Value], project: Project<'a, Value, N>) -> Checked {
        for (step, (left, right)) in own.iter().zip(copy).enumerate() {
            let (left, right) = (project(self.account, (step, left))?, project(self.account, (step, right))?);
            self.bind(&left, &right)?;
        }
        let shared = own.len().min(copy.len());
        if let Some(alone) = own.get(shared).or(copy.get(shared)) {
            let place = project(self.account, (shared, alone))?[0].copy;
            return Err(invalid(self.account, place, "binding", FindingState::Contradicted));
        }
        Ok(())
    }

    fn bind<const N: usize>(&mut self, own: &[Leaf<'a>; N], copy: &[Leaf<'a>; N]) -> Checked {
        for (left, right) in own.iter().zip(copy) {
            let same = same_operand(self.account, &answer(self.causes, left), &answer(self.copy, right))?;
            prove(self.account, same, right.copy, "binding")?;
        }
        Ok(())
    }
}

fn same_operand(account: &mut Account, left: &Held<'_>, right: &Held<'_>) -> Result<bool, Fault> {
    match (left, right) {
        (Held::Key(x, ..), Held::Key(y, ..)) => account.same(*x, *y),
        (Held::Value(x, ..), Held::Value(y, ..)) => account.same(*x, *y),
        (Held::Endpoint(x), Held::Endpoint(y)) | (Held::Relation(x), Held::Relation(y)) => account.same(*x, *y),
        (Held::Metric(x), Held::Metric(y)) => account.same(*x, *y),
        (Held::Bare, Held::Bare) => account.visit().map(|()| true),
        _ => Ok(false),
    }
}

type Subject<'a> = (&'a Quantity, &'a Key, &'a Key);

fn subject(value: &Value) -> Subject<'_> {
    (&value.quantity, &value.boundary, &value.vintage)
}

fn support_subject(support: &Support) -> Subject<'_> {
    match support {
        Support::Exact(value) => subject(value),
        Support::Range(range) => (&range.quantity, &range.boundary, &range.vintage),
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

// Step 2 after the import. An unknown kind waits for the repeated keys too (´rule:pnfirst:competing´).
fn kinds(account: &mut Account, entries: &[Entry<'_>], recorded: &Record, maps: &Maps<'_>) -> Checked {
    let mut pending = Pending::default();
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        match &entry.held {
            Held::Later => admit(account, false, place, "form")?,
            Held::Key(key, tag, _) => pending.kind(account, place, key, *tag)?,
            Held::Relation(_) | Held::Endpoint(_) | Held::Metric(_) | Held::Bare => {}
            Held::Value(source, ..) => value_kinds(&mut pending, account, place, subject(source))?,
        }
    }
    // Attempts have an early key check, but their numbers can only be judged once width is known.
    for (index, row) in recorded.attempts.iter().enumerate() {
        account.visit()?;
        let row_place = |name| at(record(name), index);
        value_kinds(&mut pending, account, row_place("Record.attempts.rung"), subject(&row.rung))?;
        value_kinds(
            &mut pending,
            account,
            row_place("Record.attempts.support"),
            support_subject(&row.mc),
        )?;
    }
    maps.unique(account)?;
    pending.finish(account)
}

fn known(account: &mut Account, key: &Key, choices: &[&str], place: Place) -> Checked {
    for name in choices {
        account.visit()?;
        if account.equal(&key.bytes, name.as_bytes())? {
            return Ok(());
        }
    }
    Err(account.fault(FaultKind::Unsupported, place, "name").into())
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
                admit(account, correct, at(field(field_name), *index), "relation")?;
                found = true;
                break;
            }
        }
        admit(account, found, at(field(field_name), *index), "name")?;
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
            Held::Key(key, _, Allowed(choices)) => known(account, key, choices, entry.place)?,
            Held::Endpoint(relation) => {
                let same = account.same(*relation, &LessEqual)?;
                admit(account, same, entry.place, "relation")?;
            }
            _ => {}
        }
    }
    let rule = rules(
        account,
        maps.rules.rows(),
        "Controller.rules",
        [
            ("deadband", LessEqual, "Controller.rules[deadband]"),
            ("absolute-cap", LessEqual, "Controller.rules[absolute-cap]"),
            ("relative-cap", LessEqual, "Controller.rules[relative-cap]"),
            ("floor", GreaterEqual, "Controller.rules[floor]"),
            ("policy", LessEqual, "Controller.rules[policy]"),
        ],
    )?;
    let threshold = rules(
        account,
        maps.thresholds.rows(),
        "Profile.thresholds",
        [
            ("fence", LessEqual, "Profile.thresholds[fence]"),
            ("safety", GreaterEqual, "Profile.thresholds[safety]"),
            ("door", GreaterEqual, "Profile.thresholds[door]"),
        ],
    )?;
    if let Some(place) = rule {
        return Err(invalid(account, place, "missing", FindingState::Contradicted));
    }
    if let Some(place) = threshold {
        return Err(invalid(account, place, "missing", FindingState::Contradicted));
    }
    for (index, row) in maps.coordinates.rows() {
        account.visit()?;
        let place = at(field("Profile.clips.coordinates"), *index);
        let allowed = account.equal(&row.family.bytes, b"Opinion")?
            && (account.equal(&row.name.bytes, b"polarity")? || account.equal(&row.name.bytes, b"reaction")?);
        prove(account, allowed, place, "extra")?;
    }
    if count(account, maps.families.rows().iter().map(|(_, k)| *k), b"Opinion")? != 0 {
        for (key, absent) in [
            (b"polarity".as_slice(), "Profile.clips[Opinion].coordinates[polarity]"),
            (b"reaction".as_slice(), "Profile.clips[Opinion].coordinates[reaction]"),
        ] {
            let present = count(account, maps.coordinates.rows().iter().map(|(_, row)| &row.name), key)?;
            prove(account, present == 1, field(absent), "missing")?;
        }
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
    let (quantity, boundary, vintage) = subject;
    account.visit()?;
    match (quantity, expected) {
        (Quantity::Count, Magnitude::Count) | (Quantity::Ratio, Magnitude::Ratio) => {}
        (Quantity::AmountPerAct(unit), Magnitude::Price(wanted)) => {
            let correct = account.same(unit, wanted)?;
            judge(account, correct, place, "unit", state)?;
        }
        _ => return Err(invalid(account, place, "quantity", state)),
    }
    let used = account.same(boundary, at)?;
    judge(account, used, place, "use", state)?;
    let declared = account.same(vintage, at)?;
    judge(account, declared, place, "vintage", state)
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

fn coverage(account: &mut Account, causes: &Causes, maps: &Maps<'_>) -> Checked {
    for (family, absent) in [
        (b"Registration".as_slice(), "Profile.clips[Registration]"),
        (b"Opinion".as_slice(), "Profile.clips[Opinion]"),
    ] {
        let listed = count(account, maps.families.rows().iter().map(|(_, key)| *key), family)?;
        prove(account, listed != 0, field(absent), "missing")?;
    }
    for (index, mass) in maps.masses.rows() {
        account.visit()?;
        if maps.weights.find(account, (&mass.domain, None))?.is_none() {
            let place = at(field("Profile.masses"), *index);
            return Err(invalid(account, place, "missing", FindingState::Contradicted));
        }
    }
    // The full mass key is already unique. This lookup asks only whether any family uses the domain.
    let domains = sorted(account, &causes.standing.masses, |mass| (&mass.domain, None))?;
    for (index, weight) in maps.weights.rows() {
        account.visit()?;
        let used = domains.find(account, (&weight.name, None))?.is_some();
        prove(account, used, at(field("Profile.weights"), *index), "extra")?;
    }
    account.visit()?;
    prove(
        account,
        !maps.parameters.rows().is_empty(),
        field("Profile.parameters[e]"),
        "missing",
    )
}

fn number(account: &mut Account, place: Place, value: &Value) -> Result<Number, Fault> {
    verifier::read(place, &value.number, account)
}

fn literal(account: &mut Account, place: Place, text: &'static str) -> Result<Number, Fault> {
    account.text(text.len())?;
    verifier::read(place, &Fraction(text.into()), account)
}

fn witness(account: &mut Account, evidence: &mut Vec<Comparison>, comparison: Comparison) -> Checked {
    account.row::<Comparison>()?;
    evidence.reserve_exact(1);
    evidence.push(comparison);
    Ok(())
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
    let passes = match relation {
        Relation::Greater => order.is_gt(),
        Relation::LessEqual => order.is_le(),
        Relation::Less => order.is_lt(),
        Relation::GreaterEqual => order.is_ge(),
    };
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
    reason: &'static str,
) -> Checked {
    let actual = number(account, place, supplied)?;
    let order = verifier::order(place, &actual, &expected, account)?;
    if order.is_eq() {
        return Ok(());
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
    Err(invalid(account, place, reason, FindingState::Contradicted))
}

// Exact equality implies zero error in either metric because the numeraire is positive.
fn zero_error(account: &mut Account, place: Place, limit: &Value) -> Checked<Comparison> {
    let zero = literal(account, place, "0")?.into_fraction();
    let measured = account.value(&limit.quantity, &limit.boundary, &limit.vintage, zero)?;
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
    subjects_and_spelling(account, entries)?;
    coverage(account, causes, maps)?;
    bounds_and_identities(account, causes, entries, evidence)?;
    settings(account, causes, maps, entries)
}

fn subjects_and_spelling(account: &mut Account, entries: &[Entry<'_>]) -> Checked {
    let mut pending = Pending::default();
    // A late misspelling outranks an early unsupported setting (´tab:pnfirst:priority´).
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        if let Held::Value(value, magnitude, at, _) = &entry.held {
            judge_subject(account, place, subject(value), *magnitude, FindingState::Contradicted, at)?;
            // Only a supplied number outside the reader's range can wait.
            // Account overflow is also Unsupported (´tab:pnfirst:stops´).
            match spelling(account, place, value, *magnitude) {
                Ok(()) => {}
                Err(fault @ Fault { predicate: "size", .. }) if fault.place == place => {
                    pending.0.get_or_insert(fault);
                }
                Err(fault) => return Err(fault.into()),
            }
        }
    }
    pending.finish(account)
}

fn bounds_and_identities(
    account: &mut Account,
    causes: &Causes,
    entries: &[Entry<'_>],
    evidence: &mut Vec<Comparison>,
) -> Checked {
    let (frame, present, controller) = (&causes.frame, &causes.present, &causes.controller);
    for entry in entries {
        account.visit()?;
        if let Held::Key(x, _, Same(expected, reason)) = &entry.held {
            let correct = account.same(*x, *expected)?;
            prove(account, correct, entry.place, reason)?;
        }
    }
    for (place, value) in [
        ("Present.representation.limit", &present.representation.limit),
        ("Controller.next-representation.limit", &controller.next_representation.limit),
    ] {
        let zero = literal(account, field(place), "0")?;
        identity(account, evidence, field(place), value, zero, "zero limit")?;
    }
    let different = !account.same(&frame.current, &frame.successor)?;
    prove(account, different, field("Frame.successor"), "successor")?;
    for (name, value) in [
        ("Present.u", &present.numeraire),
        ("Controller.next-u", &controller.next_numeraire),
    ] {
        let place = field(name);
        account.row::<Value>()?;
        let zero = literal(account, place, "0")?.into_fraction();
        let base = account.value(&value.quantity, &value.boundary, &value.vintage, zero)?;
        let (positive, comparison) = compare_values(account, place, value, Relation::Greater, &base)?;
        witness(account, evidence, comparison)?;
        prove(account, positive, place, "positive")?;
    }
    let fixed = literal(account, field("Controller.floor"), "3/37")?;
    identity(
        account,
        evidence,
        field("Controller.floor"),
        &controller.floor,
        fixed,
        "floor",
    )?;
    let (enough, comparison) = compare_values(
        account,
        field("Present.w"),
        &controller.floor,
        Relation::LessEqual,
        &present.wall,
    )?;
    witness(account, evidence, comparison)?;
    prove(account, enough, field("Present.w"), "below floor")?;
    let wall = number(account, field("Present.w"), &present.wall)?;
    let place = field("Present.price");
    let numeraire = number(account, field("Present.u"), &present.numeraire)?;
    let price = verifier::product(place, &wall, &numeraire, account)?;
    if let PriceForm::Supplied(value) = &present.price {
        identity(account, evidence, place, value, price, "price")?;
    }
    let comparison = zero_error(account, place, &present.representation.limit)?;
    witness(account, evidence, comparison)?;
    Ok(())
}

fn settings(account: &mut Account, causes: &Causes, maps: &Maps<'_>, entries: &[Entry<'_>]) -> Checked {
    for (family, mass) in [
        (b"Registration".as_slice(), "Profile.masses[Registration]"),
        (b"Opinion".as_slice(), "Profile.masses[Opinion]"),
    ] {
        let domains = count(account, maps.masses.rows().iter().map(|(_, mass)| &mass.family), family)?;
        account.visit()?;
        admit(account, domains == 1, field(mass), "setting")?;
    }
    let profile = &causes.standing;
    for (name, size, required) in [
        ("Profile.rungs", profile.rungs.len(), 2),
        ("Profile.depth-masses", profile.depth_masses.len(), 1),
        ("Profile.shape", profile.hop_shape.len(), 1),
    ] {
        account.visit()?;
        admit(account, size == required, field(name), "setting")?;
    }
    for entry in entries {
        account.visit()?;
        if let Held::Value(value, _, _, Some(setting)) = &entry.held {
            // The complete value pass has already checked the spelling and subject.
            let fits = account.equal(value.number.0.as_bytes(), setting.as_bytes())?;
            admit(account, fits, entry.place, "setting")?;
        }
    }
    Ok(())
}

fn empty_ledger(account: &mut Account, frame: &Frame) -> Checked<Ledger> {
    // Entering has no rows. Both books therefore start at zero and there is no debit.
    account.row::<Ledger>()?;
    let amount = Quantity::Amount(account.keep(&frame.unit)?);
    let mut zero = |quantity: &Quantity| {
        let zero = literal(account, epoch("Ledger"), "0")?;
        account.value(quantity, &frame.current, &frame.current, zero.into_fraction())
    };
    Ok(Ledger {
        acts: Vec::new(),
        authors: Vec::new(),
        total: Columns {
            prior_gross: zero(&amount)?,
            prior_debit: zero(&amount)?,
            prior_count: zero(&Quantity::Count)?,
            residual: zero(&amount)?,
            increment: zero(&amount)?,
            added: zero(&Quantity::Count)?,
            charge: zero(&amount)?,
            gross: zero(&amount)?,
            debit: zero(&amount)?,
            balance: zero(&amount)?,
            count: zero(&Quantity::Count)?,
        },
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

    fn attempt(&mut self, causes: &Causes, recorded: &Record) -> Checked {
        let account = &mut self.account;
        let current = &causes.frame.current;
        let at_row = |name| at(record(name), 0);
        let place = at_row("Record.attempts.support");
        account.visit()?;
        let Some(row) = recorded.attempts.first() else {
            return Err(invalid(
                account,
                at_row("Record.attempts"),
                "missing",
                FindingState::Defective,
            ));
        };
        account.visit()?;
        require(
            account,
            recorded.attempts.len() == 1,
            at(record("Record.attempts"), 1),
            "extra",
        )?;
        let rung = at_row("Record.attempts.rung");
        judge_subject(
            account,
            rung,
            subject(&row.rung),
            Magnitude::Ratio,
            FindingState::Defective,
            current,
        )?;
        spelling(account, rung, &row.rung, Magnitude::Ratio)?;
        let full = account.equal(row.rung.number.0.as_bytes(), b"1")?;
        require(account, full, rung, "rung")?;

        judge_subject(
            account,
            place,
            support_subject(&row.mc),
            Magnitude::Ratio,
            FindingState::Defective,
            current,
        )?;
        let (low, high) = match &row.mc {
            Support::Exact(value) => {
                verifier::read(place, &value.number, account)?;
                (&value.number, &value.number)
            }
            Support::Range(range) => (&range.lower, &range.upper),
        };
        let lower = verifier::read(at_row("Record.attempts.support.low"), low, account)?;
        let upper = verifier::read(at_row("Record.attempts.support.high"), high, account)?;
        let ordered = verifier::order(place, &lower, &upper, account)?.is_le();
        require(account, ordered, place, "order")?;

        // Width is zero and the declared gain cap is finite. Thus zero is an independent identity
        // for mC, even when the supplied range is wider (´alg:pnfirst:attempt´).
        let zero = literal(account, place, "0")?;
        let ceiling = literal(account, place, "1")?;
        // Do not silently narrow the supplied range before judging its upper end.
        let contained = self.bounded(place, current, lower, zero, upper)?;
        prove(&self.account, contained, place, "support")?;
        let account = &mut self.account;
        let upper = verifier::read(place, high, account)?;
        let passes = verifier::order(place, &upper, &ceiling, account)?.is_le();
        let right = computed(account, current, ceiling)?;
        let supplied = account.keep(&row.mc)?;
        let selection = Comparison::Tested(Tested {
            subject: None,
            left: supplied,
            relation: Relation::LessEqual,
            right,
            verdict: if passes { Verdict::Pass } else { Verdict::Indecisive },
        });
        self.witness(selection)?;
        // The finding row already includes its inline detail. A straddle selects zero, which has no attempt.
        let selected = if passes {
            self.account.keep(&row.rung)?
        } else {
            let zero = literal(&mut self.account, place, "0")?.into_fraction();
            self.account.value(&Quantity::Ratio, current, current, zero)?
        };
        let finding = self.finding(place, FindingState::Established, None);
        finding.detail = Some(super::values::Detail::Selected(selected));
        Ok(())
    }

    fn capacity_and_policy(&mut self, causes: &Causes, ledger: &Ledger) -> Checked {
        self.begin(Part::Capacity, 1)?;
        let present = &causes.present;
        let place = field("Present.K");
        let (pass, evidence) = compare_values(
            &mut self.account,
            place,
            &ledger.total.count,
            Relation::LessEqual,
            &present.capacity,
        )?;
        self.witness(evidence)?;
        prove(&self.account, pass, place, "capacity")?;
        self.establish(place);

        self.begin(Part::Policy, 1)?;
        let place = field("Present.d");
        let (pass, evidence) = compare_values(&mut self.account, place, &present.wall, Relation::LessEqual, &present.policy)?;
        self.witness(evidence)?;
        prove(&self.account, pass, place, "policy")?;
        self.establish(place);

        // The entire required prefix and unique image were established above. There are no stamps.
        self.empty(Part::Certificate, epoch("certificate"), "no acts")?;
        self.begin(Part::Safety, 1)?;
        self.finding(epoch("safety"), FindingState::Inapplicable, Some("no acts"));

        // There is no mean. Both the recovered stamp sum and k times the threshold vanish.
        self.empty(Part::Door, epoch("door"), "no acts")
    }

    fn deliver(&mut self, causes: &Causes, ledger: Ledger) -> Checked<Conclusion> {
        let controller = &causes.controller;
        let wall_input = &causes.present.wall;
        let next = &causes.frame.successor;
        let now = &causes.frame.current;
        let place = field("Present.w");
        // Test the two independent endpoint inequalities, including both ties (´alg:pnfirst:hold´).
        let account = &mut self.account;
        let wall = number(account, place, wall_input)?;

        let low = literal(account, place, "19/20")?;
        let high = literal(account, place, "21/20")?;
        let lower = verifier::product(place, &wall, &low, account)?;
        let upper = verifier::product(place, &wall, &high, account)?;
        let floor = number(account, place, &controller.floor)?;
        let inside = self.bounded(place, now, lower, floor, upper)?;
        admit(&self.account, inside, place, "hold")?;

        let account = &mut self.account;
        let delivery = field("Controller.next-u");
        let numeraire = number(account, delivery, &controller.next_numeraire)?;
        let price = verifier::product(delivery, &numeraire, &wall, account)?;
        // The scheduled price is the exact product, so its recovery has zero error.
        // A hold preserves the declaration vintage. Announcements alone renew the policy.
        let error = zero_error(account, delivery, &controller.next_representation.limit)?;
        self.witness(error)?;
        let account = &mut self.account;
        let scheduled_number = account.keep(&wall_input.number)?;
        let scheduled = account.value(&Quantity::Ratio, next, now, scheduled_number)?;
        let (policy, gate) = match &controller.next_policy {
            NextPolicy::Carry => {
                let number = account.keep(&causes.present.policy.number)?;
                (account.value(&Quantity::Ratio, next, now, number)?, field("Present.d"))
            }
            NextPolicy::Announced(announcement) => (account.keep(announcement)?, field("Controller.policy")),
        };
        let (allowed, comparison) = compare_values(&mut self.account, gate, &scheduled, Relation::LessEqual, &policy)?;
        if !allowed {
            let evidence = self.account.keep(&comparison)?;
            self.witness(comparison)?;
            self.finding(gate, FindingState::Contradicted, Some("next policy"));
            return Ok(Conclusion::Undelivered(Barrier {
                predicate: "next policy",
                evidence,
            }));
        }
        self.witness(comparison)?;
        let account = &mut self.account;
        account.row::<Schedule>()?;
        let floor_number = account.keep(&controller.floor.number)?;
        let floor = account.value(&Quantity::Ratio, next, now, floor_number)?;
        account.text("hold".len())?;
        let schedule = Schedule {
            boundary: account.keep(next)?,
            numeraire: account.keep(&controller.next_numeraire)?,
            wall: account.keep(&scheduled)?,
            price: account.value(&controller.next_numeraire.quantity, next, next, price.into_fraction())?,
            floor,
            policy,
            branch: Key {
                tag: Key::DECLARATION,
                bytes: b"hold".to_vec(),
            },
            ideal: scheduled,
        };
        self.establish(epoch("Schedule"));
        Ok(Conclusion::Valid(Box::new(ledger), Vec::new(), Box::new(schedule)))
    }
}

#[cfg(test)]
mod tests {
    use super::{FindingState, Quantity, run};
    use crate::epoch::fixtures::{empty_causes, empty_record};
    use crate::epoch::{
        account::Limits,
        values::{Conclusion, Part},
    };

    const AMPLE: Limits = Limits {
        read: u64::MAX,
        storage: u64::MAX,
        work: u64::MAX,
    };

    /// Claim: Association reaches every list of the causes and compares the frame unit (´dec:pnfirst:order´).
    /// Evidence: Each extra tail must fail at its own position. Skipping a list admits its altered copy.
    /// A new list without a line here fails the count.
    /// ´claim:pnfirst:binding-covers-every-field´
    /// ´test:unit:binding-covers-every-field´
    #[test]
    fn binding_covers_every_field() {
        let mut budget = super::Account::new(super::Operation::Check, AMPLE);
        assert_eq!(
            super::same_operand(&mut budget, &super::Held::Later, &super::Held::Later),
            Ok(false)
        );
        let causes = empty_causes();
        let check = |copy: &super::Record, field, row| {
            let result = run(&causes, copy, AMPLE).result;
            let finding = result.findings.last().unwrap();
            assert_eq!(finding.reason, Some("binding"), "{field}");
            assert_eq!(finding.place.field, field);
            assert_eq!(finding.place.row, row);
        };
        let mut tried = 0_u64;
        macro_rules! repeated {
            ($group:ident.$list:ident, $name:literal) => {{
                tried += 1;
                let mut copy = empty_record(&causes);
                let rows = &mut copy.causes.$group.$list;
                let index = rows.len();
                rows.push(rows.last().unwrap().clone());
                check(
                    &copy,
                    concat!("Record.causes.", $name),
                    Some(u32::try_from(index).unwrap()),
                );
            }};
        }
        repeated!(controller.rules, "Controller.rules");
        repeated!(standing.families, "Profile.clips");
        repeated!(standing.coordinates, "Profile.clips.coordinates");
        repeated!(standing.weights, "Profile.weights");
        repeated!(standing.masses, "Profile.masses");
        repeated!(standing.parameters, "Profile.parameters");
        repeated!(standing.thresholds, "Profile.thresholds");
        repeated!(standing.depth_masses, "Profile.depth-masses");
        repeated!(standing.hop_shape, "Profile.shape");
        repeated!(standing.rungs, "Profile.rungs");
        let mut sample = empty_causes();
        crate::epoch::leaves::tests::populated(&mut sample);
        macro_rules! surplus {
            ($group:ident.$list:ident, $name:literal) => {{
                let mut copy = empty_record(&causes);
                copy.causes.$group.$list.push(sample.$group.$list[0].clone());
                check(&copy, concat!("Record.causes.", $name), Some(0));
                tried += 1;
            }};
        }
        surplus!(frame.overrides, "Frame.overrides");
        surplus!(frame.anchors, "Frame.anchors");
        surplus!(entering.prior, "Entering.prior");
        surplus!(entering.current, "Entering.current");
        surplus!(entering.prior_amounts, "Entering.prior-amounts");
        surplus!(entering.completed, "Entering.F");
        surplus!(entering.persistent_settlements, "Entering.persistent-settlements");
        surplus!(entering.new_settlements, "Entering.new-settlements");
        // Counting the leaves pays one visit for each list of the causes.
        let mut lists = super::Account::new(super::Operation::Check, AMPLE);
        super::leaves::count(&mut lists, &causes).unwrap();
        assert_eq!(lists.usage().work, tried);

        let mut copy = empty_record(&causes);
        copy.causes.frame.unit.bytes.push(0);
        check(&copy, "Record.causes.Frame.unit", None);

        // Equal concatenations still have distinct list boundaries.
        let mut shifted = empty_record(&causes);
        let profile = &mut shifted.causes.standing;
        profile.hop_shape.insert(0, profile.depth_masses.remove(0));
        check(&shifted, "Record.causes.Profile.depth-masses", Some(0));
    }

    /// Claim: An empty epoch recovers the held price and preserves the held wall's vintage.
    /// Evidence: The act count, branch and pair at (´ex:pncase:empty´) expose a spurious renewal.
    /// ´claim:pnfirst:empty-epoch-recovers-the-hold´
    /// ´test:unit:empty-epoch-recovers-the-hold´
    #[test]
    fn empty_epoch_recovers_the_hold() {
        // The floor is itself the target and the present wall. With next numeraire one, price is the floor too.
        let causes = empty_causes();
        let reply = run(&causes, &empty_record(&causes), AMPLE);
        let Conclusion::Valid(books, standing, schedule) = reply.result.conclusion else {
            panic!("{:?}", reply.result)
        };
        assert_eq!(standing, []);
        assert_eq!(books.total.count.number.0, "0");
        assert_eq!(schedule.price.number.0, "3/37");
        assert_eq!(schedule.wall.boundary, causes.frame.successor);
        assert_eq!(schedule.wall.vintage, causes.frame.current);
        assert_eq!(schedule.branch.bytes, b"hold");
        assert_eq!(reply.result.reached, Part::Delivery);
        assert_eq!(reply.result.findings.len(), 12);
        let evidence = |part| {
            reply
                .result
                .findings
                .iter()
                .find(|row| row.part == part)
                .unwrap()
                .evidence
                .len()
        };
        assert_eq!(evidence(Part::Declarations), 4);
        assert_eq!(evidence(Part::Attempts), 3);
        assert_eq!(evidence(Part::Delivery), 4);
        assert_eq!(reply.result.findings.len(), reply.result.findings.capacity());
        assert!(reply.receipt.child_work > 0);
    }

    /// Claim: Coverage precedes identities and settings (´tab:pnfirst:priority´).
    /// Evidence: Each missing row competes with a later refusal. A wrong price fits even when its difference would overflow.
    /// ´claim:pnfirst:declaration-priority´
    /// ´test:unit:declaration-priority´
    #[test]
    fn declaration_priority() {
        let refusal = |causes, reason, field, row| {
            let result = run(causes, &empty_record(causes), AMPLE).result;
            assert_eq!(result.conclusion, Conclusion::Invalid);
            let finding = result.findings.last().unwrap();
            assert_eq!(finding.part, Part::Declarations);
            assert_eq!(finding.reason, Some(reason));
            assert_eq!(finding.place.field, field);
            assert_eq!(finding.place.row, row);
        };

        // The same subject error disproves a declaration but spoils an attempt.
        let mut wrong = empty_causes();
        wrong.present.capacity.quantity = Quantity::Ratio;
        let declaration = run(&wrong, &empty_record(&wrong), AMPLE).result;
        let causes = empty_causes();
        let mut recorded = empty_record(&causes);
        recorded.attempts[0].rung.quantity = Quantity::Count;
        let attempt = run(&causes, &recorded, AMPLE).result;
        for (result, state) in [(declaration, FindingState::Contradicted), (attempt, FindingState::Defective)] {
            let finding = result.findings.last().unwrap();
            assert_eq!(finding.reason, Some("quantity"));
            assert_eq!(finding.state, state);
        }

        let mut split = empty_causes();
        let mut spare = split.standing.weights[0].clone();
        spare.name.bytes = b"Y".to_vec();
        split.standing.weights.push(spare);
        split.standing.masses.retain(|mass| mass.family.bytes != b"Opinion");
        refusal(&split, "extra", "Profile.weights", Some(1));

        let mut missing = empty_causes();
        missing.standing.weights.clear();
        let super::PriceForm::Supplied(price) = &mut missing.present.price else {
            unreachable!()
        };
        price.number.0 = "4/37".into();
        refusal(&missing, "missing", "Profile.masses", Some(1));

        let mut large = empty_causes();
        let super::PriceForm::Supplied(price) = &mut large.present.price else {
            unreachable!()
        };
        price.number.0 = format!("1/1{}1", "0".repeat(1231));
        refusal(&large, "price", "Present.price", None);
    }

    /// Claim: A deferred size refusal includes subsequent work (´rule:pnfirst:competing´).
    /// Evidence: A large canonical integer reaches nrz before later values are read.
    /// Returning the early snapshot loses their work. Reclassifying size as input loses the cause.
    /// ´claim:pnfirst:deferred-spend´
    /// ´test:unit:deferred-spend´
    #[test]
    fn deferred_spend() {
        let mut causes = empty_causes();
        causes.present.wall.number.0 = "9".repeat(1300);
        let reply = run(&causes, &empty_record(&causes), AMPLE);
        let Conclusion::NotEstablished(fault) = reply.result.conclusion else {
            panic!("expected an oversized operand");
        };
        assert_eq!(fault.cause, super::super::values::Cause::Nrz);
        assert_eq!(fault.spent, reply.receipt.usage);
        assert_eq!(fault.child_work, reply.receipt.child_work);
    }

    /// Claim: A proved defect comes before an inability found earlier in the same pass (´rule:pnfirst:competing´).
    /// Evidence: A misplaced kind in the attempt, a repeated key and a wrong date each follow an inability. A pass
    /// that ends at the inability misses them. Without the defect the inability returns.
    /// ´claim:pnfirst:check-competing-refusals´
    /// ´test:unit:check-competing-refusals´
    #[test]
    fn check_competing_refusals() {
        use FindingState::{Contradicted, Defective, Unresolved};
        let last = |causes: &super::Causes, record: &super::Record, state, reason, field| {
            let result = run(causes, record, AMPLE).result;
            let finding = result.findings.last().unwrap();
            assert_eq!(finding.state, state);
            assert_eq!(finding.reason, Some(reason));
            assert_eq!(finding.place.field, field);
        };

        let mut unknown = empty_causes();
        unknown.frame.current.tag = 9;
        let mut record = empty_record(&unknown);
        last(&unknown, &record, Unresolved, "kind", "Frame.current");
        record.attempts[0].rung.vintage.tag = 1;
        last(&unknown, &record, Defective, "kind", "Record.attempts.rung");
        let rule = unknown.controller.rules[0].clone();
        unknown.controller.rules.push(rule);
        record = empty_record(&unknown);
        last(&unknown, &record, Defective, "duplicate", "Controller.rules");

        let mut large = empty_causes();
        large.present.wall.number.0 = "9".repeat(2471);
        record = empty_record(&large);
        last(&large, &record, Unresolved, "size", "Present.w");
        large.standing.margin.vintage = large.frame.successor.clone();
        record = empty_record(&large);
        last(&large, &record, Contradicted, "vintage", "Profile.margin");
    }

    /// Claim: A reference is content even when it is a key (´dec:pnfirst:order´).
    /// Evidence: Ignore the coordinate name in this test projection only. A changed reference
    /// after a permutation must name its supplied offset even when the caller's key is less.
    /// ´claim:pnfirst:reference-is-content´
    /// ´test:unit:reference-is-content´
    #[test]
    fn reference_is_content() {
        use super::{Account, Copied, Operation, leaves, sorted};
        let mut causes = empty_causes();
        causes.standing.coordinates[1].family.bytes = b"Registration".to_vec();
        let mut copy = causes.clone();
        copy.standing.coordinates.reverse();
        copy.standing.coordinates[1].name.bytes = b"zz".to_vec();
        let own = &causes.standing.coordinates;
        let rows = &copy.standing.coordinates;
        let mut account = Account::new(Operation::Check, AMPLE);
        let first = sorted(&mut account, own, |row| (&row.family, None)).unwrap();
        let second = sorted(&mut account, rows, |row| (&row.family, None)).unwrap();
        let mut reader = Copied {
            account: &mut account,
            causes: &causes,
            copy: &copy,
        };
        let Err(refusal) = reader.paired(&first, &second, leaves::coordinates) else {
            panic!("changed reference accepted");
        };
        assert_eq!(refusal.fault.predicate, "binding");
        assert_eq!(refusal.fault.place.row, Some(1));
    }

    /// Claim: A count above capacity contradicts the gate (´alg:pnfirst:gates´).
    /// Evidence: Inject a count just beyond the empty fixture's capacity. Treating a failed
    /// comparison as malformed evidence changes its state even when the verdict is still Fail.
    /// ´claim:pnfirst:capacity-contradiction´
    /// ´test:unit:capacity-contradiction´
    #[test]
    fn capacity_contradiction() {
        let causes = empty_causes();
        let mut check = super::Check::new(AMPLE);
        check.account.open().unwrap();
        let Ok(mut ledger) = super::empty_ledger(&mut check.account, &causes.frame) else {
            panic!("empty ledger refused");
        };
        ledger.total.count.number.0 = "5".into();
        let Err(refusal) = check.capacity_and_policy(&causes, &ledger) else {
            panic!("five acts admitted to four places");
        };
        assert_eq!(check.part, Part::Capacity);
        assert_eq!(refusal.state, FindingState::Contradicted);
        assert_eq!(refusal.fault.predicate, "capacity");
    }

    /// Claim: A second author in a part retains the first finding (´alg:pnfirst:findings´).
    /// Evidence: Two supplied subjects with separate comparisons precede the total, all in the room that the part
    /// has paid. Indexing the findings by part loses both author rows.
    /// ´claim:pnfirst:authors-retained´
    /// ´test:unit:authors-retained´
    #[test]
    fn authors_retained() {
        use super::{Check, Comparison, Relation, compare_values, field};
        let causes = empty_causes();
        let mut check = Check::new(AMPLE);
        check.account.open().unwrap();
        check.begin(Part::Ledger, 3).unwrap();
        let mut actor = causes.frame.current.clone();
        actor.tag = super::Key::ACTOR;
        let place = field("Entering.F");
        let value = &causes.present.capacity;
        for byte in [1, 2] {
            actor.bytes = vec![byte];
            check.subject = Some(check.account.keep(&actor).unwrap());
            let Ok((true, test)) = compare_values(&mut check.account, place, value, Relation::LessEqual, value) else {
                panic!("equal counts refused");
            };
            assert!(check.witness(test).is_ok());
            check.establish(place);
        }
        check.establish(super::epoch("Ledger"));
        assert_eq!(check.findings.len(), check.findings.capacity());
        let [first, second, total] = check.findings.as_slice() else {
            panic!("expected two authors followed by the total");
        };
        for (row, byte) in [(first, 1), (second, 2)] {
            let [Comparison::Tested(test)] = row.evidence.as_slice() else {
                panic!("expected one comparison per author");
            };
            assert_eq!(row.subject.as_ref().unwrap().bytes, [byte]);
            assert_eq!(test.subject, row.subject);
        }
        assert!(total.subject.is_none());
        assert_eq!(total.evidence.len(), 0);
    }

    /// Claim: A refusal after opening carries its witness into the deciding finding (´conv:pnfirst:places´).
    /// Evidence: Two rows with equal keys still need both positions. Losing the second, or leaving
    /// the pair on an invalid conclusion, would leave the contradiction unexplained.
    /// ´claim:pnfirst:refusal-retains-both-positions´
    /// ´test:unit:refusal-retains-both-positions´
    #[test]
    fn refusal_retains_both_positions() {
        use super::{Check, field, invalid};
        use crate::epoch::values::{Detail, Shown, Witness};
        let mut check = Check::new(AMPLE);
        check.begin(Part::Association, 1).unwrap();
        let mut refusal = invalid(
            &check.account,
            super::at(field("Entering.current"), 2),
            "duplicate",
            FindingState::Defective,
        );
        refusal.fault.witness = Some(Box::new(Witness {
            within: None,
            shown: Shown::Positions(2, 5),
        }));
        assert_eq!(check.stop(refusal), Conclusion::Invalid);
        let Some(Detail::Refusal(proof)) = &check.findings[0].detail else {
            panic!("missing refusal witness");
        };
        assert_eq!(proof.shown, Shown::Positions(2, 5));
    }

    /// Claim: A stop inside a part names the person it concerns and takes nothing from the one before (´alg:pnfirst:findings´).
    /// Evidence: The second of two authors has one comparison when a debit is refused. A finding that kept the first
    /// person or comparison shows. A payment refused halfway through a part still finds room for its own report.
    /// ´claim:pnfirst:stop-names-its-person´
    /// ´test:unit:stop-names-its-person´
    #[test]
    fn stop_names_its_person() {
        use super::{Check, Comparison, field};
        let mut actor = empty_causes().frame.current;
        actor.tag = super::Key::ACTOR;
        let mut midway = Check::new(AMPLE);
        midway.begin(Part::Safety, 2).unwrap();
        for byte in [1, 2] {
            actor.bytes = vec![byte];
            midway.subject = Some(midway.account.keep(&actor).unwrap());
            assert!(midway.witness(Comparison::Empty("test")).is_ok());
            if byte == 1 {
                midway.establish(field("Present.w"));
            }
        }
        let refused = midway.account.debit(0, u64::MAX, 0).unwrap_err();
        assert!(matches!(midway.stop(refused.into()), Conclusion::NotEstablished(_)));
        assert_eq!((midway.findings.len(), midway.findings.capacity()), (2, 2));
        assert_eq!(midway.findings[1].subject.as_ref().unwrap().bytes, [2]);
        assert_eq!(midway.findings[1].evidence.len(), 1);

        // The opening costs one work and the first of three findings another.
        let mut tight = Check::new(Limits { work: 2, ..AMPLE });
        tight.account.open().unwrap();
        let refused = tight.begin(Part::Ledger, 3).unwrap_err();
        assert!(matches!(tight.stop(refused.into()), Conclusion::NotEstablished(_)));
        assert_eq!((tight.findings.len(), tight.findings.capacity()), (1, 1));
        assert!(tight.findings[0].subject.is_none());
    }

    /// Claim: Only reached parts request finding slots (´alg:pnfirst:account´).
    /// Evidence: Inspect the list on a refused opening, a refused import and two offsetting row changes.
    /// ´claim:pnfirst:reached-findings´
    /// ´test:unit:reached-findings´
    #[test]
    fn reached_findings() {
        let causes = empty_causes();
        let recorded = empty_record(&causes);
        let stopped = run(&causes, &recorded, Limits::default()).result;
        assert_eq!(stopped.reached, Part::Opening);
        assert_eq!(stopped.findings.capacity(), 0);
        assert!(matches!(stopped.conclusion, Conclusion::NotEstablished(_)));

        let refused = run(&causes, &recorded, Limits { work: 1, ..AMPLE });
        assert!(refused.receipt.subject.is_none());
        assert_eq!(refused.result.reached, Part::Association);
        assert_eq!(refused.result.findings.capacity(), 1);

        // Offsetting omissions cannot be located from the total number of entries.
        let mut shifted = recorded;
        shifted
            .causes
            .controller
            .rules
            .retain(|rule| rule.name.bytes != b"relative-cap");
        let mut extra = shifted.causes.standing.thresholds[0].clone();
        extra.name.bytes = b"zz".to_vec();
        shifted.causes.standing.thresholds.push(extra);
        let association = run(&causes, &shifted, AMPLE).result;
        let refusal = association.findings.last().unwrap();
        assert_eq!(refusal.place.field, "Record.causes.Controller.rules");
        assert_eq!(refusal.place.row, Some(2));
        assert_eq!(association.findings.capacity(), 1);
    }
}
