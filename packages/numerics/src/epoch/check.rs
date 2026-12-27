//! Independent checks in the order of (´tab:pninside:check´).
//! The record gives its copy of the causes and its attempts. Every premise comes from the caller.

use super::{
    account::{Account, Limits, Phase, Reply},
    arithmetic::verifier::{self, Number},
    values::{
        Barrier, Causes, Comparison, Conclusion, Coordinate, Entering, Fault, FaultKind, Finding, FindingState, Fraction, Frame,
        Granularity, Judgment, Key, Ledger, Mass, Metric, Named, NextPolicy, Operation, Part, Place, PriceForm, Projection,
        Quantity, Record, Relation, Rule, Schedule, Support, Tested, Value, Verdict,
    },
};

type Checked<T = ()> = Result<T, Fault>;

const fn field(field: &'static str) -> Place {
    Place {
        projection: Projection::Causes,
        field,
        row: None,
    }
}

const fn record(name: &'static str) -> Place {
    Place {
        projection: Projection::Record,
        ..field(name)
    }
}

const fn epoch(name: &'static str) -> Place {
    Place {
        projection: Projection::Epoch,
        ..field(name)
    }
}

fn at(mut place: Place, index: usize) -> Place {
    place.row = u32::try_from(index).ok();
    place
}

fn require(account: &Account, ok: bool, place: Place, reason: &'static str) -> Checked {
    if ok {
        Ok(())
    } else {
        Err(account.fault(FaultKind::InvalidRequest, place, reason))
    }
}

fn admit(account: &Account, supported: bool, place: Place, reason: &'static str) -> Checked {
    if supported {
        Ok(())
    } else {
        Err(account.fault(FaultKind::Unsupported, place, reason))
    }
}

fn kind(account: &mut Account, place: Place, key: &Key, expected: u8) -> Checked {
    account.visit()?;
    admit(account, key.tag <= Key::EVIDENCE, place, "kind")?;
    account.visit()?;
    require(account, key.tag == expected, place, "kind")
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
    // At most one finding per reached part. Stage them on the stack so a
    // refused debit never needs a larger buffer to report the stop.
    findings: [Option<Finding>; Part::Delivery as usize],
    evidence: Vec<Comparison>,
}

impl Check {
    fn finding(&mut self, place: Place, state: FindingState, reason: Option<&'static str>) {
        self.findings[self.part as usize - 1] = Some(Finding {
            part: self.part,
            place,
            state,
            reason,
            subject: None,
            evidence: std::mem::take(&mut self.evidence),
        });
    }

    fn establish(&mut self, place: Place) {
        self.finding(place, FindingState::Established, None);
    }
    fn empty(&mut self, part: Part, place: Place, why: &'static str) -> Checked {
        self.begin(part)?;
        self.vacuous(place, why)
    }
    fn vacuous(&mut self, place: Place, why: &'static str) -> Checked {
        self.account.row::<Comparison>()?;
        self.evidence.reserve_exact(1);
        self.evidence.push(Comparison::Empty(why));
        self.establish(place);
        Ok(())
    }

    fn begin(&mut self, part: Part) -> Checked {
        self.part = part;
        self.account.row::<Finding>()
    }

    fn stop(&mut self, fault: Fault) -> Conclusion {
        // A malformed row is defective even when its number might have excluded the truth.
        let state = match fault.kind {
            FaultKind::InvalidRequest => match (self.part, fault.predicate) {
                (Part::Association | Part::Declarations, "missing" | "extra")
                | (Part::Attempts, "support")
                | (Part::Association, "binding")
                | (Part::Policy, _)
                | (
                    Part::Declarations,
                    "floor" | "below floor" | "price" | "zero limit" | "successor" | "boundary" | "quantity" | "unit" | "use"
                    | "vintage" | "positive",
                ) => FindingState::Contradicted,
                _ => FindingState::Defective,
            },
            FaultKind::Unsupported
            | FaultKind::PremiseNotEstablished
            | FaultKind::ResourceExhausted(_)
            | FaultKind::BackendFailure => FindingState::Unresolved,
        };
        let reason = if matches!(fault.kind, FaultKind::ResourceExhausted(_)) {
            "limit"
        } else {
            fault.predicate
        };
        self.finding(fault.place, state, Some(reason));
        if state == FindingState::Unresolved {
            Conclusion::NotEstablished(fault)
        } else {
            Conclusion::Invalid
        }
    }

    fn verify(&mut self, causes: &Causes, recorded: &Record) -> Checked<Conclusion> {
        let account = &mut self.account;

        // A bad caller edition must not cause a walk of the (potentially much larger) record.
        self.part = Part::Association;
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
        let entries = fields(account, causes, &maps)?;
        kinds(account, &entries, recorded)?;
        if let Some(place) = maps.repeated {
            return Err(account.fault(FaultKind::InvalidRequest, place, "duplicate"));
        }
        names(account, &entries, &maps)?;
        associate(account, &entries, &recorded.causes)?;
        self.establish(record("Record.causes"));

        self.begin(Part::Declarations)?;
        declarations(&mut self.account, causes, &maps, &entries, &mut self.evidence)?;
        self.establish(field("Present.price"));

        self.begin(Part::Ledger)?;
        let ledger = empty_ledger(&mut self.account, &causes.frame)?;
        self.vacuous(epoch("Ledger"), "no authors")?;

        // With no authors there is no incoming column. The empty maximum is zero by (´alg:pnfirst:width´).
        self.empty(Part::Allocation, epoch("width"), "no authors")?;
        self.begin(Part::Attempts)?;
        self.attempt(causes, recorded)?;

        // Unique has no payload. There is no source identity to establish on either selected rung.
        self.empty(Part::Equilibrium, record("Record.image"), "no authors")?;
        self.gates(causes, &ledger)?;
        self.begin(Part::Delivery)?;
        self.deliver(causes, ledger)
    }
}

/// Read the independent question and stop at its first decisive finding (´alg:pnfirst:finish´).
pub(super) fn run(causes: &Causes, record: &Record, limits: Limits) -> Reply<Judgment> {
    let mut check = Check {
        account: Account::new(Operation::Check, limits),
        part: Part::Opening,
        findings: [const { None }; Part::Delivery as usize],
        evidence: Vec::new(),
    };
    // On a refused opening even one element in the findings vector would allocate.
    let conclusion = match check.account.open() {
        Err(fault) => Conclusion::NotEstablished(fault),
        Ok(()) => check.verify(causes, record).unwrap_or_else(|fault| check.stop(fault)),
    };
    let mut findings = Vec::with_capacity(check.part as usize);
    findings.extend(check.findings.into_iter().flatten());
    check.account.reply(Judgment {
        reached: check.part,
        findings,
        conclusion,
    })
}
// The physical position survives sorting so an error can point back into the supplied list.
type Rows<'a, T> = Vec<(usize, &'a T)>;
struct Maps<'a> {
    repeated: Option<Place>,
    rules: Rows<'a, Rule>,
    families: Rows<'a, Key>,
    coordinates: Rows<'a, Coordinate>,
    weights: Rows<'a, Named>,
    masses: Rows<'a, Mass>,
    parameters: Rows<'a, Named>,
    thresholds: Rows<'a, Rule>,
}

fn index<'a, T>(
    account: &mut Account,
    rows: &'a [T],
    key: impl Fn(&T) -> (&Key, Option<&Key>),
    name: &'static str,
    repeated: &mut Option<Place>,
) -> Checked<Rows<'a, T>> {
    let mut longest = 0usize;
    for row in rows {
        account.visit()?;
        account.row::<(usize, &T)>()?;
        let (first, second) = key(row);
        longest = longest.max(first.bytes.len().saturating_add(second.map_or(0, |k| k.bytes.len())));
    }
    account.order(rows.len(), longest)?;
    let mut sorted: Rows<'_, T> = rows.iter().enumerate().collect();
    sorted.sort_unstable_by_key(|(index, row)| (key(row), *index));
    for pair in sorted.windows(2) {
        account.visit()?;
        let (left, other) = key(pair[0].1);
        let (right, second) = key(pair[1].1);
        if account.same(left, right)?
            && match (other, second) {
                (Some(left_second), Some(right_second)) => account.same(left_second, right_second)?,
                _ => true,
            }
        {
            repeated.get_or_insert(at(field(name), pair[1].0));
            break;
        }
    }
    Ok(sorted)
}

impl<'a> Maps<'a> {
    fn index(account: &mut Account, causes: &'a Causes) -> Checked<Self> {
        let profile = &causes.standing;
        let mut repeated = None;
        Ok(Self {
            rules: index(
                account,
                &causes.controller.rules,
                |row| (&row.name, None),
                "Controller.rules",
                &mut repeated,
            )?,
            families: index(account, &profile.families, |k| (k, None), "Profile.clips", &mut repeated)?,
            coordinates: index(
                account,
                &profile.coordinates,
                |row| (&row.family, Some(&row.name)),
                "Profile.clips.coordinates",
                &mut repeated,
            )?,
            weights: index(
                account,
                &profile.weights,
                |row| (&row.name, None),
                "Profile.weights",
                &mut repeated,
            )?,
            masses: index(
                account,
                &profile.masses,
                |row| (&row.family, Some(&row.domain)),
                "Profile.masses",
                &mut repeated,
            )?,
            parameters: index(
                account,
                &profile.parameters,
                |row| (&row.name, None),
                "Profile.parameters",
                &mut repeated,
            )?,
            thresholds: index(
                account,
                &profile.thresholds,
                |row| (&row.name, None),
                "Profile.thresholds",
                &mut repeated,
            )?,
            repeated,
        })
    }
}

fn value_kinds(account: &mut Account, place: Place, quantity: &Quantity, boundary: &Key, vintage: &Key) -> Checked {
    if let Quantity::Amount(unit) | Quantity::AmountPerAct(unit) = quantity {
        kind(account, place, unit, Key::DECLARATION)?;
    }
    kind(account, place, boundary, Key::BOUNDARY)?;
    kind(account, place, vintage, Key::BOUNDARY)
}
// Preserve each supplied position in the canonical traversal (´dec:pnfirst:order´).
const FAMILIES: &[&str] = &["Registration", "Opinion"];
enum Expectation<'a> {
    Free,
    Allowed(&'static [&'static str]),
    Same(&'a Key, &'static str),
}
use Expectation::{Allowed, Free, Same};
enum Held<'a> {
    Key(&'a Key, u8, Expectation<'a>),
    Value(&'a Value, Quantity, &'a Key, Option<&'static str>),
    Relation(&'a Relation),
    Metric(&'a Metric),
    Price(&'a PriceForm),
    Policy(&'a NextPolicy),
}
struct Entry<'a> {
    place: Place,
    copy: &'static str,
    held: Held<'a>,
}
type Fields<'a> = Vec<Entry<'a>>;

// Both projections use this inventory. The expectations are read only on the caller's side.
macro_rules! named {
    ($fields:ident,$row:expr; $($name:literal => $held:expr;)+) => {{
        $(
            $fields.push(Entry { place:Place{row:$row,..field($name)},copy:concat!("Record.causes.",$name),held:$held });
        )+
    }};
}

fn fields<'a>(account: &mut Account, causes: &'a Causes, maps: &Maps<'a>) -> Checked<Fields<'a>> {
    use Held::{Key as K, Value as V};
    use Quantity::{Count, Ratio};
    let (frame, present, controller, profile) = (&causes.frame, &causes.present, &causes.controller, &causes.standing);
    let (now, next) = (&frame.current, &frame.successor);
    let (Granularity::Rational, Entering) = (&frame.granularity, &causes.entering);
    // Import bounded the lengths. Pay every entry before requesting one buffer.
    let mut count = 28_usize + 2 * 5; // single fields plus the two representations
    for (length, width) in [
        (maps.families.len(), 1),
        (maps.coordinates.len(), 4),
        (maps.masses.len(), 3),
        (maps.weights.len(), 2),
        (maps.parameters.len(), 2),
        (maps.rules.len(), 2),
        (maps.thresholds.len(), 2),
        (profile.depth_masses.len(), 1),
        (profile.hop_shape.len(), 1),
        (profile.rungs.len(), 1),
    ] {
        account.visit()?;
        count = length
            .checked_mul(width)
            .and_then(|rows| count.checked_add(rows))
            .ok_or_else(|| account.fault(FaultKind::Unsupported, epoch("inventory"), "u64 overflow"))?;
    }
    for _ in 0..count {
        account.row::<Entry<'_>>()?;
    }
    let mut list = Vec::with_capacity(count);
    let decl = Key::DECLARATION;
    let boundary = Key::BOUNDARY;
    named! {list,None;
        "Frame.math" => K(&frame.math, decl, Free);
        "Frame.form" => K(&frame.form, decl, Free);
        "Frame.current" => K(now, boundary, Free);
        "Frame.successor" => K(next, boundary, Free);
        "Frame.interpretation" => K(&frame.interpretation, decl, Free);
        "Frame.unit" => K(&frame.unit, decl, Free);
        "Present.boundary" => K(&present.boundary, boundary, Same(now, "boundary"));
        "Present.u" => V(&present.numeraire, Quantity::AmountPerAct(account.keep(&frame.unit)?), now, None);
        "Present.w" => V(&present.wall, Ratio, now, None);
        "Present.d" => V(&present.policy, Ratio, now, None);
        "Present.K" => V(&present.capacity, Count, now, None);
        "Present.price" => Held::Price(&present.price);
        "Controller.law" => K(&controller.law, decl, Allowed(&["InterimWall"]));
        "Controller.floor" => V(&controller.floor, Ratio, now, None);
        "Controller.full" => V(&controller.full_strength, Ratio, now, Some("1"));
        "Controller.deadband" => V(&controller.deadband, Ratio, now, Some("1/20"));
        "Controller.absolute-cap" => V(&controller.absolute_cap, Ratio, now, Some("1/100"));
        "Controller.relative-cap" => V(&controller.relative_cap, Ratio, now, Some("1/10"));
        "Controller.next-boundary" => K(&controller.next_boundary, boundary, Same(next, "boundary"));
        "Controller.next-u" => V(&controller.next_numeraire, Quantity::AmountPerAct(account.keep(&frame.unit)?), next, None);
        "Controller.policy" => Held::Policy(&controller.next_policy);
        "Profile.name" => K(&profile.identity, decl, Free);
        "Profile.self-base" => V(&profile.self_base, Ratio, now, Some("1"));
        "Profile.activation" => K(&profile.activation, decl, Allowed(&["ClampedModel"]));
        "Profile.gain" => K(&profile.gain, decl, Allowed(&["WallGain"]));
        "Profile.lemma" => K(&profile.cap_lemma, decl, Allowed(&["ReferenceCap"]));
        "Profile.depth" => V(&profile.depth, Count, now, Some("1"));
        "Profile.margin" => V(&profile.margin, Ratio, now, Some("5/4"));
    }
    representations(account, causes, &mut list)?;
    listed(causes, maps, &mut list);
    Ok(list)
}

fn representations<'a>(account: &mut Account, c: &'a Causes, list: &mut Fields<'a>) -> Checked {
    use Held::{Key as K, Value as V};
    let f = &c.frame;
    let (now, next) = (&f.current, &f.successor);
    let (p, t) = (&c.present.representation, &c.controller.next_representation);
    let quantity = |metric: &Metric, account: &mut Account| -> Checked<Quantity> {
        Ok(match metric {
            Metric::Price => Quantity::AmountPerAct(account.keep(&f.unit)?),
            Metric::Wall => Quantity::Ratio,
        })
    };
    named! {list,None;
        "Present.representation.boundary" => K(&p.boundary, Key::BOUNDARY, Same(now, "boundary"));
        "Present.representation.unit" => K(&p.unit, Key::DECLARATION, Same(&f.unit, "unit"));
        "Present.representation" => Held::Metric(&p.metric);
        "Present.representation.limit" => V(&p.limit, quantity(&p.metric, account)?, now, None);
        "Present.representation" => Held::Relation(&p.endpoint);
        "Controller.next-representation.boundary" => K(&t.boundary, Key::BOUNDARY, Same(next, "boundary"));
        "Controller.next-representation.unit" => K(&t.unit, Key::DECLARATION, Same(&f.unit, "unit"));
        "Controller.next-representation" => Held::Metric(&t.metric);
        "Controller.next-representation.limit" => V(&t.limit, quantity(&t.metric, account)?, next, None);
        "Controller.next-representation" => Held::Relation(&t.endpoint);
    }
    Ok(())
}

fn listed<'a>(c: &'a Causes, maps: &Maps<'a>, list: &mut Fields<'a>) {
    use Held::{Key as K, Value as V};
    use Quantity::Ratio;
    let now = &c.frame.current;
    let decl = Key::DECLARATION;
    for (i, key) in &maps.families {
        named! { list, u32::try_from(*i).ok(); "Profile.clips" => K(key, decl, Allowed(FAMILIES));}
    }
    for (i, r) in &maps.coordinates {
        named! {list,u32::try_from(*i).ok();
            "Profile.clips.coordinates" => K(&r.family, decl, Allowed(FAMILIES));
            "Profile.clips.coordinates" => K(&r.name, decl, Free);
            "Profile.clips.coordinates.low" => V(&r.lower, Ratio, now, Some("-1"));
            "Profile.clips.coordinates.high" => V(&r.upper, Ratio, now, Some("1"));
        }
    }
    for (i, r) in &maps.masses {
        named! {list,u32::try_from(*i).ok();
            "Profile.masses" => K(&r.family, decl, Allowed(FAMILIES));
            "Profile.masses" => K(&r.domain, Key::DOMAIN, Free);
            "Profile.masses" => V(&r.value, Ratio, now, Some("1"));
        }
    }
    for (i, r) in &maps.weights {
        named! {list,u32::try_from(*i).ok();
            "Profile.weights" => K(&r.name, Key::DOMAIN, Free);
            "Profile.weights" => V(&r.value, Ratio, now, Some("1"));
        }
    }
    for (i, r) in &maps.parameters {
        named! {list,u32::try_from(*i).ok();
            "Profile.parameters" => K(&r.name, decl, Allowed(&["e"]));
            "Profile.parameters" => V(&r.value, Ratio, now, Some("1/400"));
        }
    }
    for (i, r) in &maps.rules {
        named! {list,u32::try_from(*i).ok();
            "Controller.rules" => K(&r.name, decl, Free);
            "Controller.rules" => Held::Relation(&r.relation);
        }
    }
    for (i, r) in &maps.thresholds {
        named! {list,u32::try_from(*i).ok();
            "Profile.thresholds" => K(&r.name, decl, Free);
            "Profile.thresholds" => Held::Relation(&r.relation);
        }
    }
    let profile = &c.standing;
    for (i, value) in profile.depth_masses.iter().enumerate() {
        named! { list, u32::try_from(i).ok(); "Profile.depth-masses" => V(value, Ratio, now, Some("1"));}
    }
    for (i, value) in profile.hop_shape.iter().enumerate() {
        named! { list, u32::try_from(i).ok(); "Profile.shape" => V(value, Ratio, now, Some("1"));}
    }
    for (i, value) in profile.rungs.iter().enumerate() {
        named! { list, u32::try_from(i).ok(); "Profile.rungs" => V(value, Ratio, now, Some(if i == 0 { "1" } else { "0" }));}
    }
}

fn same_operand(a: &mut Account, left: &Held<'_>, right: &Held<'_>) -> Checked<bool> {
    use Held::{Key as K, Value as V};
    match (left, right) {
        (K(x, ..), K(y, ..)) => a.same(*x, *y),
        (V(x, ..), V(y, ..)) => a.same(*x, *y),
        (Held::Metric(x), Held::Metric(y)) => a.same(*x, *y),
        (Held::Relation(x), Held::Relation(y)) => a.same(*x, *y),
        (Held::Policy(x), Held::Policy(y)) => a.same(*x, *y),
        (Held::Price(x), Held::Price(y)) => a.same(*x, *y),
        _ => Ok(false),
    }
}

// Neither the spelling nor the kind in the record is a premise (´dec:pnfirst:order´).
fn associate(account: &mut Account, caller: &Fields<'_>, copy: &Causes) -> Checked {
    let maps = Maps::index(account, copy)?;
    let other = fields(account, copy, &maps)?;
    let mut supplied = other.iter();
    for entry in caller {
        account.visit()?;
        let absent = Place {
            field: entry.copy,
            projection: Projection::Record,
            ..entry.place
        };
        let Some(row) = supplied.next() else {
            return Err(account.fault(FaultKind::InvalidRequest, absent, "binding"));
        };
        let actual = Place {
            field: row.copy,
            projection: Projection::Record,
            ..row.place
        };
        let same = account.equal(entry.copy.as_bytes(), row.copy.as_bytes())?;
        let position = if same {
            actual
        } else {
            // Different groups can have compensating length changes. Look only at the
            // rest of this projection for the group we expected.
            let mut position = absent;
            for later in supplied.clone() {
                account.visit()?;
                if account.equal(entry.copy.as_bytes(), later.copy.as_bytes())? {
                    position = actual;
                    break;
                }
            }
            position
        };
        require(account, same, position, "binding")?;
        if !same_operand(account, &entry.held, &row.held)? {
            // In a sorted map the earlier key identifies the unpaired row.
            if let (Held::Key(x, ..), Held::Key(y, ..)) = (&entry.held, &row.held) {
                account.order(1, x.bytes.len().max(y.bytes.len()))?;
                if x < y {
                    return Err(account.fault(FaultKind::InvalidRequest, absent, "binding"));
                }
            }
            return Err(account.fault(FaultKind::InvalidRequest, actual, "binding"));
        }
    }
    account.visit()?;
    if let Some(extra) = supplied.next() {
        return Err(account.fault(
            FaultKind::InvalidRequest,
            Place {
                projection: Projection::Record,
                field: extra.copy,
                ..extra.place
            },
            "binding",
        ));
    }
    Ok(())
}

fn kinds(account: &mut Account, entries: &Fields<'_>, recorded: &Record) -> Checked {
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        match &entry.held {
            Held::Key(key, tag, _) => kind(account, place, key, *tag)?,
            Held::Relation(_) | Held::Metric(_) => {}
            operand => {
                if let Some(source) = operand.value() {
                    value_kinds(account, place, &source.quantity, &source.boundary, &source.vintage)?;
                }
            }
        }
    }
    for (place, key) in [
        (record("Record.math"), &recorded.math),
        (record("Record.form"), &recorded.form),
    ] {
        kind(account, place, key, Key::DECLARATION)?;
    }
    // Attempts have an early key check, but their numbers can only be judged once width is known.
    for (index, row) in recorded.attempts.iter().enumerate() {
        account.visit()?;
        let rung = &row.rung;
        value_kinds(
            account,
            at(record("Record.attempts.rung"), index),
            &rung.quantity,
            &rung.boundary,
            &rung.vintage,
        )?;
        let (quantity, boundary, vintage) = match &row.mc {
            Support::Exact(source) => (&source.quantity, &source.boundary, &source.vintage),
            Support::Range(source) => (&source.quantity, &source.boundary, &source.vintage),
        };
        value_kinds(
            account,
            at(record("Record.attempts.support"), index),
            quantity,
            boundary,
            vintage,
        )?;
    }
    Ok(())
}
fn known(account: &mut Account, key: &Key, choices: &[&str], place: Place) -> Checked {
    for name in choices {
        account.visit()?;
        if account.equal(&key.bytes, name.as_bytes())? {
            return Ok(());
        }
    }
    Err(account.fault(FaultKind::Unsupported, place, "name"))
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

fn names(account: &mut Account, entries: &Fields<'_>, maps: &Maps<'_>) -> Checked {
    use Relation::{GreaterEqual, LessEqual};
    for entry in entries {
        account.visit()?;
        match &entry.held {
            Held::Key(key, _, Allowed(choices)) => known(account, key, choices, entry.place)?,
            Held::Relation(relation) if entry.place.row.is_none() => {
                let same = account.same(*relation, &LessEqual)?;
                admit(account, same, entry.place, "relation")?;
            }
            _ => {}
        }
    }
    let rule = rules(
        account,
        &maps.rules,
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
        &maps.thresholds,
        "Profile.thresholds",
        [
            ("fence", LessEqual, "Profile.thresholds[fence]"),
            ("safety", GreaterEqual, "Profile.thresholds[safety]"),
            ("door", GreaterEqual, "Profile.thresholds[door]"),
        ],
    )?;
    if let Some(place) = rule {
        return Err(account.fault(FaultKind::InvalidRequest, place, "missing"));
    }
    if let Some(place) = threshold {
        return Err(account.fault(FaultKind::InvalidRequest, place, "missing"));
    }
    for (index, row) in &maps.coordinates {
        account.visit()?;
        let place = at(field("Profile.clips.coordinates"), *index);
        let allowed = account.equal(&row.family.bytes, b"Opinion")?
            && (account.equal(&row.name.bytes, b"polarity")? || account.equal(&row.name.bytes, b"reaction")?);
        require(account, allowed, place, "extra")?;
    }
    if count(account, maps.families.iter().map(|(_, k)| *k), b"Opinion")? != 0 {
        for (key, absent) in [
            (b"polarity".as_slice(), "Profile.clips[Opinion].coordinates[polarity]"),
            (b"reaction".as_slice(), "Profile.clips[Opinion].coordinates[reaction]"),
        ] {
            let present = count(account, maps.coordinates.iter().map(|(_, row)| &row.name), key)?;
            require(account, present == 1, field(absent), "missing")?;
        }
    }
    Ok(())
}

fn binding(
    account: &mut Account,
    place: Place,
    quantity: &Quantity,
    boundary: &Key,
    vintage: &Key,
    expected: &Quantity,
    at: &Key,
) -> Checked {
    if !account.same(quantity, expected)? {
        account.visit()?;
        let why = if matches!((quantity, expected), (Quantity::AmountPerAct(_), Quantity::AmountPerAct(_))) {
            "unit"
        } else {
            "quantity"
        };
        return Err(account.fault(FaultKind::InvalidRequest, place, why));
    }
    let used = account.same(boundary, at)?;
    require(account, used, place, "use")?;
    let declared = account.same(vintage, at)?;
    require(account, declared, place, "vintage")
}

fn spelled(account: &mut Account, place: Place, source: &Value, quantity: &Quantity, at: &Key) -> Checked {
    binding(
        account,
        place,
        &source.quantity,
        &source.boundary,
        &source.vintage,
        quantity,
        at,
    )?;
    if matches!(quantity, Quantity::Count) {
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

fn coverage(account: &mut Account, maps: &Maps<'_>) -> Checked {
    for (family, absent) in [
        (b"Registration".as_slice(), "Profile.clips[Registration]"),
        (b"Opinion".as_slice(), "Profile.clips[Opinion]"),
    ] {
        let listed = count(account, maps.families.iter().map(|(_, key)| *key), family)?;
        require(account, listed != 0, field(absent), "missing")?;
    }
    for (index, mass) in &maps.masses {
        account.visit()?;
        let found = count(
            account,
            maps.weights.iter().map(|(_, weight)| &weight.name),
            &mass.domain.bytes,
        )? == 1;
        require(account, found, at(field("Profile.masses"), *index), "missing")?;
    }
    for (index, weight) in &maps.weights {
        account.visit()?;
        let used = count(account, maps.masses.iter().map(|(_, mass)| &mass.domain), &weight.name.bytes)? > 0;
        require(account, used, at(field("Profile.weights"), *index), "extra")?;
    }
    account.visit()?;
    require(
        account,
        !maps.parameters.is_empty(),
        field("Profile.parameters[e]"),
        "missing",
    )
}
fn number(account: &mut Account, place: Place, value: &Value) -> Checked<Number> {
    verifier::read(place, &value.number, account)
}

fn literal(account: &mut Account, place: Place, text: &'static str) -> Checked<Number> {
    account.text(text.len())?;
    verifier::read(place, &Fraction(text.into()), account)
}

fn inclusive(account: &mut Account, place: Place, left: &Value, right: &Value) -> Checked<(bool, Comparison)> {
    let first = number(account, place, left)?;
    let second = number(account, place, right)?;
    let passes = verifier::order(place, &first, &second, account)?.is_le();
    account.row::<Comparison>()?;
    let evidence = Comparison::Tested(Tested {
        subject: None,
        left: exact(account, left)?,
        relation: Relation::LessEqual,
        right: exact(account, right)?,
        verdict: if passes { Verdict::Pass } else { Verdict::Fail },
    });
    Ok((passes, evidence))
}
impl Held<'_> {
    fn value(&self) -> Option<&Value> {
        match self {
            Self::Value(v, ..) => Some(v),
            Self::Price(PriceForm::Supplied(v)) | Self::Policy(NextPolicy::Announced(v)) => Some(v),
            _ => None,
        }
    }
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
    account.row::<Comparison>()?;
    let left = exact(account, supplied)?;
    account.row::<Value>()?;
    let number = expected.into_fraction();
    let reference = account.value(&supplied.quantity, &supplied.boundary, &supplied.vintage, number)?;
    let right = Support::Exact(Box::new(reference));
    evidence.reserve_exact(1);
    evidence.push(Comparison::Tested(Tested {
        subject: None,
        left,
        right,
        relation: if order.is_gt() {
            Relation::LessEqual
        } else {
            Relation::GreaterEqual
        },
        verdict: Verdict::Fail,
    }));
    Err(account.fault(FaultKind::InvalidRequest, place, reason))
}

// Exact equality implies zero error in either metric because the numeraire is positive.
fn zero_error(account: &mut Account, place: Place, limit: &Value) -> Checked<Comparison> {
    let zero = literal(account, place, "0")?.into_fraction();
    let measured = account.value(&limit.quantity, &limit.boundary, &limit.vintage, zero)?;
    let (_, comparison) = inclusive(account, place, &measured, limit)?;
    Ok(comparison)
}

fn declarations(
    account: &mut Account,
    causes: &Causes,
    maps: &Maps<'_>,
    entries: &Fields<'_>,
    evidence: &mut Vec<Comparison>,
) -> Checked {
    let frame = &causes.frame;
    let present = &causes.present;
    let controller = &causes.controller;
    // A late misspelling outranks an early unsupported setting (´tab:pnfirst:priority´).
    for entry in entries {
        account.visit()?;
        let place = entry.place;
        match &entry.held {
            Held::Value(value, q, at, _) => spelled(account, place, value, q, at)?,
            Held::Price(PriceForm::Supplied(value)) => {
                let price = Quantity::AmountPerAct(account.keep(&frame.unit)?);
                spelled(account, place, value, &price, &frame.current)?;
            }
            Held::Policy(NextPolicy::Announced(value)) => spelled(account, place, value, &Quantity::Ratio, &frame.successor)?,
            _ => {}
        }
    }
    coverage(account, maps)?;
    for entry in entries {
        account.visit()?;
        if let Held::Key(x, _, Same(expected, reason)) = &entry.held {
            let correct = account.same(*x, *expected)?;
            require(account, correct, entry.place, reason)?;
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
    require(account, different, field("Frame.successor"), "successor")?;
    let zero = literal(account, field("Present.u"), "0")?;
    for (name, value) in [
        ("Present.u", &present.numeraire),
        ("Controller.next-u", &controller.next_numeraire),
    ] {
        let place = field(name);
        let operand = number(account, place, value)?;
        let positive = verifier::order(place, &operand, &zero, account)?.is_gt();
        let current = exact(account, value)?;
        account.row::<Value>()?;
        let zero_number = literal(account, place, "0")?.into_fraction();
        let amount = account.value(&value.quantity, &value.boundary, &value.vintage, zero_number)?;
        let base = Support::Exact(Box::new(amount));
        account.row::<Comparison>()?;
        evidence.reserve_exact(1);
        evidence.push(Comparison::Tested(Tested {
            subject: None,
            left: current,
            relation: Relation::Greater,
            right: base,
            verdict: if positive { Verdict::Pass } else { Verdict::Fail },
        }));
        require(account, positive, place, "positive")?;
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
    let (enough, comparison) = inclusive(account, field("Present.w"), &controller.floor, &present.wall)?;
    evidence.reserve_exact(1);
    evidence.push(comparison);
    require(account, enough, field("Present.w"), "below floor")?;
    let wall = number(account, field("Present.w"), &present.wall)?;
    let place = field("Present.price");
    let numeraire = number(account, field("Present.u"), &present.numeraire)?;
    let price = verifier::product(place, &wall, &numeraire, account)?;
    if let PriceForm::Supplied(value) = &present.price {
        identity(account, evidence, place, value, price, "price")?;
    }
    let comparison = zero_error(account, place, &present.representation.limit)?;
    evidence.reserve_exact(1);
    evidence.push(comparison);
    settings(account, causes, maps, entries)
}

fn settings(account: &mut Account, causes: &Causes, maps: &Maps<'_>, entries: &Fields<'_>) -> Checked {
    for (family, mass) in [
        (b"Registration".as_slice(), "Profile.masses[Registration]"),
        (b"Opinion".as_slice(), "Profile.masses[Opinion]"),
    ] {
        let domains = count(account, maps.masses.iter().map(|(_, mass)| &mass.family), family)?;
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
            self.tested(lhs, rhs, if pass { Verdict::Pass } else { Verdict::Fail })?;
        }
        Ok(below && above)
    }

    fn tested(&mut self, left: Support, right: Support, verdict: Verdict) -> Checked {
        self.account.row::<Comparison>()?;
        self.evidence.reserve_exact(1);
        self.evidence.push(Comparison::Tested(Tested {
            subject: None,
            left,
            relation: Relation::LessEqual,
            right,
            verdict,
        }));
        Ok(())
    }

    fn attempt(&mut self, causes: &Causes, recorded: &Record) -> Checked {
        let account = &mut self.account;
        let current = &causes.frame.current;
        let at_row = |name| at(record(name), 0);
        let place = at_row("Record.attempts.support");
        account.visit()?;
        let Some(row) = recorded.attempts.first() else {
            return Err(account.fault(FaultKind::InvalidRequest, at_row("Record.attempts"), "missing"));
        };
        account.visit()?;
        require(
            account,
            recorded.attempts.len() == 1,
            at(record("Record.attempts"), 1),
            "extra",
        )?;
        let rung = at_row("Record.attempts.rung");
        spelled(account, rung, &row.rung, &Quantity::Ratio, current)?;
        // The line above has already checked the spelling and subject.
        let full = account.equal(row.rung.number.0.as_bytes(), b"1")?;
        require(account, full, rung, "rung")?;

        let (low, high) = match &row.mc {
            Support::Exact(value) => {
                spelled(account, place, value, &Quantity::Ratio, current)?;
                (&value.number, &value.number)
            }
            Support::Range(range) => {
                binding(
                    account,
                    place,
                    &range.quantity,
                    &range.boundary,
                    &range.vintage,
                    &Quantity::Ratio,
                    current,
                )?;
                (&range.lower, &range.upper)
            }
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
        require(&self.account, contained, place, "support")?;
        let account = &mut self.account;
        let upper = verifier::read(place, high, account)?;
        let passes = verifier::order(place, &upper, &ceiling, account)?.is_le();
        let right = computed(account, current, ceiling)?;
        let supplied = account.keep(&row.mc)?;
        account.row::<Comparison>()?;
        let selection = Comparison::Tested(Tested {
            subject: None,
            left: supplied,
            relation: Relation::LessEqual,
            right,
            verdict: if passes { Verdict::Pass } else { Verdict::Indecisive },
        });
        self.evidence.reserve_exact(1);
        self.evidence.push(selection);
        self.establish(place);
        Ok(())
    }

    fn gates(&mut self, causes: &Causes, ledger: &Ledger) -> Checked {
        self.begin(Part::Capacity)?;
        let present = &causes.present;
        let place = field("Present.K");
        let (pass, evidence) = inclusive(&mut self.account, place, &ledger.count, &present.capacity)?;
        self.evidence.reserve_exact(1);
        self.evidence.push(evidence);
        require(&self.account, pass, place, "capacity")?;
        self.establish(place);

        self.begin(Part::Policy)?;
        let place = field("Present.d");
        let (pass, evidence) = inclusive(&mut self.account, place, &present.wall, &present.policy)?;
        self.evidence.reserve_exact(1);
        self.evidence.push(evidence);
        require(&self.account, pass, place, "policy")?;
        self.establish(place);

        // The entire required prefix and unique image were established above. There are no stamps.
        self.empty(Part::Certificate, epoch("certificate"), "no acts")?;
        self.begin(Part::Safety)?;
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
        self.evidence.reserve_exact(1);
        self.evidence.push(error);
        let scheduled_number = account.keep(&wall_input.number)?;
        let scheduled = account.value(&Quantity::Ratio, next, now, scheduled_number)?;
        let (policy, gate) = match &controller.next_policy {
            NextPolicy::Carry => {
                let number = account.keep(&causes.present.policy.number)?;
                (account.value(&Quantity::Ratio, next, now, number)?, field("Present.d"))
            }
            NextPolicy::Announced(announcement) => (account.keep(announcement)?, field("Controller.policy")),
        };
        let (allowed, comparison) = inclusive(&mut self.account, gate, &scheduled, &policy)?;
        if !allowed {
            let evidence = self.account.keep(&comparison)?;
            self.evidence.reserve_exact(1);
            self.evidence.push(comparison);
            self.finding(gate, FindingState::Contradicted, Some("next policy"));
            return Ok(Conclusion::Undelivered(Barrier {
                predicate: "next policy",
                evidence,
            }));
        }
        self.evidence.reserve_exact(1);
        self.evidence.push(comparison);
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
        Ok(Conclusion::Valid(Box::new(ledger), Box::new(schedule)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Account, Held, Maps, Operation, fields, run};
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

    /// Claim: Each caller field is visited once for binding (´tab:pnfirst:charges´).
    /// Evidence: Dropping a scalar changes the difference from the ten headers and three choice tags.
    /// ´claim:pnfirst:binding-covers-every-field´
    /// ´test:unit:binding-covers-every-field´
    #[test]
    fn binding_covers_every_field() {
        let mut causes = empty_causes();
        let mut import = Account::new(Operation::Check, AMPLE);
        let mut debit = Account::new(Operation::Check, AMPLE);
        for carried in [false, true] {
            if carried {
                causes.present.price = super::PriceForm::RecoverFromProduct;
                causes.controller.next_policy = super::NextPolicy::Announced(causes.present.policy.clone());
            }
            let maps = Maps::index(&mut debit, &causes).unwrap();
            let list = fields(&mut debit, &causes, &maps).unwrap();
            assert_eq!(list.len(), list.capacity());
            let mut seen = std::collections::BTreeSet::new();
            let before = debit.usage().work;
            for entry in list {
                let address = match entry.held {
                    Held::Key(x, ..) => std::ptr::from_ref(x).addr(),
                    Held::Value(x, ..) => std::ptr::from_ref(x).addr(),
                    Held::Relation(x) => std::ptr::from_ref(x).addr(),
                    Held::Metric(x) => std::ptr::from_ref(x).addr(),
                    Held::Price(x) => std::ptr::from_ref(x).addr(),
                    Held::Policy(x) => std::ptr::from_ref(x).addr(),
                };
                assert!(seen.insert(address), "{:?}", entry.place);
                match entry.held {
                    Held::Key(x, ..) => debit.import(x),
                    Held::Relation(x) => debit.import(x),
                    Held::Metric(x) => debit.import(x),
                    Held::Value(x, ..)
                    | Held::Price(super::PriceForm::Supplied(x))
                    | Held::Policy(super::NextPolicy::Announced(x)) => debit.import(x),
                    Held::Price(super::PriceForm::RecoverFromProduct) | Held::Policy(super::NextPolicy::Carry) => Ok(()),
                }
                .unwrap();
            }
            let prior = import.usage().work;
            import.import(&causes).unwrap();
            assert_eq!(import.usage().work - prior, debit.usage().work - before + 13);
        }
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
        let Conclusion::Valid(books, schedule) = reply.result.conclusion else {
            panic!("{:?}", reply.result)
        };
        assert_eq!(books.count.number.0, "0");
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
