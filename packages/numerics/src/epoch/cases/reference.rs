//! Both calls against the closed calculation on the same first epoch (´verif:pnfirst:reference´).
//! Whatever stands under the name `reference` was calculated by the closed code from the projected question. No expected
//! number comes from the hand cases, which judge the same calls on their own, and none from the other new call. The closed
//! code has no anchor. So only at an open hull its gates start from the standings of the hand cases.
use super::*;
use crate::exact::value::{NumericContext, units::BurnAmount};
use crate::preparation::epoch as old;
use nrz_cas::{
    Rational,
    limits::{Budget, Limits},
};
use old::compiler::{CompileError, OrdinaryPrepared, compile_ordinary};
use old::folding::CellError;
use old::gates::{FailedGate, GateError, GateOperands, Gates, SolvedRound};
use old::ledger::LedgerError;
use old::recipients::RecipientError;
use old::schedules::{Effective, ScheduleError};
use old::support::SupportError;
use projection::{cash, numeraire, project, sequence, text};
use std::collections::{BTreeMap, BTreeSet};

mod projection;

// The policy of S10 is a literal of 2467 bytes with two components of 4093 bits. Those of S3 and S4 are half as long.
pub(super) fn bounds() -> Limits {
    Limits {
        work: 200_000_000,
        literal_bytes: 4096,
        ..Limits::default()
    }
}

fn context() -> NumericContext {
    NumericContext::new(bounds(), nrz_accuracy::Limits::new(1000, 1000)).unwrap()
}

fn sum<'a>(terms: impl Iterator<Item = &'a str>) -> String {
    let mut budget = Budget::new(bounds()).unwrap();
    let zero = Rational::parse("0", &mut budget).unwrap();
    let total = terms.fold(zero, |total, term| {
        let term = Rational::parse(term, &mut budget).unwrap();
        total.add(&term, &mut budget).unwrap()
    });
    total.exact_string(&mut budget).unwrap()
}

fn failed(comparison: &Comparison) -> bool {
    matches!(comparison, Comparison::Tested(test) if test.verdict == Verdict::Fail)
}

/// What one of the two calls says about an epoch, read from its own reply only.
#[derive(Default)]
struct Answer<'a> {
    acts: Vec<(&'a str, u64)>,
    prices: Vec<&'a Value>,
    authors: Vec<&'a AuthorColumns>,
    totals: Vec<&'a Columns>,
    people: Vec<(Vec<&'a Cell>, &'a Source, &'a Hull)>,
}

impl<'a> Answer<'a> {
    fn evaluated(ledger: &'a Ledger, solution: &'a Solution) -> Self {
        let cells = |actor: &Key| solution.cells.iter().filter(|cell| cell.author == *actor).collect();
        let people = solution.sources.iter().zip(&solution.hulls);
        let paid = &ledger.acts;
        Self {
            acts: paid.iter().map(|row| (text(&row.author), sequence(&row.act))).collect(),
            prices: paid.iter().map(|row| &row.price).collect(),
            authors: ledger.authors.iter().collect(),
            totals: vec![&ledger.total],
            people: people.map(|(source, hull)| (cells(&source.actor), source, hull)).collect(),
        }
    }

    // The findings stand also where Check stops later. Its ledger with the prices comes only with a valid answer.
    fn checked(judgment: &'a Judgment) -> Self {
        let mut answer = Self::default();
        for finding in &judgment.findings {
            match &finding.detail {
                Some(Detail::Ledger { account, acts }) => {
                    let actor = text(&account.actor);
                    answer.acts.extend(acts.iter().map(|act| (actor, sequence(act))));
                    answer.authors.push(account.as_ref());
                }
                Some(Detail::Totals(total)) => answer.totals.push(total.as_ref()),
                Some(Detail::Allocation { cells, source, hull }) => {
                    answer.people.push((cells.iter().collect(), source.as_ref(), hull.as_ref()));
                }
                _ => {}
            }
        }
        if let Conclusion::Valid { ledger, .. } = &judgment.conclusion {
            answer.prices.extend(ledger.acts.iter().map(|row| &row.price));
            answer.totals.push(&ledger.total);
        }
        answer
    }

    fn agree(mut self, reference: &OrdinaryPrepared) {
        let view = &reference.view;
        let price = reference.last_price.price();
        self.acts.sort_unstable();
        let debits = view.ledger.debits.keys();
        let debits: Vec<_> = debits.map(|id| (id.author.as_str(), id.sequence)).collect();
        assert_eq!(self.acts, debits);
        for paid in self.prices {
            assert_eq!(cash(paid), (price.exact(), price.unit()));
        }
        assert_eq!(self.authors.len(), view.ledger.balances.len());
        for row in self.authors {
            columns(&row.columns, Some(text(&row.actor)), reference);
        }
        for total in self.totals {
            columns(total, None, reference);
        }

        assert_eq!(self.people.len(), view.support.sources.len());
        let folded: usize = self.people.iter().map(|(cells, ..)| cells.len()).sum();
        assert_eq!(folded, view.recipients.len());
        for (cells, source, hull) in self.people {
            let actor = text(&source.actor);
            let given = &view.support.sources[actor];
            assert_eq!(
                (&source.rate.number.0, &source.emission.number.0),
                (&given.reduced_rate, &given.emission)
            );
            let range = &view.support.ranges[actor];
            assert_eq!(text(&hull.actor), actor);
            assert_eq!(
                (&hull.least.number.0, &hull.greatest.number.0),
                (&range.minimum, &range.maximum)
            );
            // The self base makes the entry at home positive, a recipient the one that goes outward.
            let mut reached = BTreeSet::from([actor.to_owned()]);
            for cell in cells {
                let twin = view
                    .recipients
                    .iter()
                    .find(|row| {
                        let members = row.cell.members.iter().map(|id| id.sequence);
                        members.eq(cell.acts.iter().map(sequence))
                    })
                    .expect("a cell of the same acts");
                assert_eq!(text(&cell.author), twin.cell.identity.author);
                assert_eq!(text(&cell.recipient), twin.recipient);
                let coordinates: BTreeMap<_, _> = cell
                    .coordinates
                    .iter()
                    .map(|row| (text(&row.name).to_owned(), row.value.number.0.clone()))
                    .collect();
                assert_eq!(coordinates, twin.cell.coordinates);
                reached.insert(text(&cell.recipient).to_owned());
            }
            assert_eq!(reached, view.support.by_depth[&1][actor]);
        }
    }
}

// The columns of one author or, without an address, the totals. Only amounts returned by the reference are added.
fn columns(found: &Columns, address: Option<&str>, reference: &OrdinaryPrepared) {
    let ledger = &reference.view.ledger;
    let mine = |author: &str| address.is_none_or(|address| address == author);
    let amounts = |rows: &BTreeMap<String, BurnAmount>| {
        let own = rows.iter().filter(|(author, _)| mine(author));
        sum(own.map(|(_, amount)| amount.exact()))
    };
    let own = ledger.debits.iter().filter(|(id, _)| mine(&id.author));
    let debit = sum(own.map(|(_, debit)| debit.charged().exact()));
    let last = ledger.snapshots.last().unwrap();
    let unit = reference.last_price.price().unit();
    for (value, number) in [
        (&found.gross, amounts(&last.gross)),
        (&found.increment, amounts(&last.increment)),
        (&found.charge, debit.clone()),
        (&found.debit, debit),
        (&found.balance, amounts(&ledger.balances)),
    ] {
        assert_eq!(cash(value), (number.as_str(), unit));
    }
    let own = ledger.counts.iter().filter(|(author, _)| mine(author));
    let count = own.map(|(_, count)| count.0).sum::<u64>().to_string();
    assert_eq!((&found.new_count.number.0, &found.count.number.0), (&count, &count));
}

fn effective(boundary: u64, wall: &str, nu: &Value, policy: &Value) -> Result<Effective, ScheduleError> {
    let nu = numeraire(nu, &mut context());
    let mut budget = Budget::new(bounds()).unwrap();
    old::values::effective(boundary, wall, &policy.number.0, &nu, &mut budget)
}

// Mean and headroom, or the gate that refuses. Each author has the range that the closed support has found, or at an open
// hull the standing that the record by hand claims.
fn gates(id: &str, reference: &OrdinaryPrepared, now: &Effective) -> Result<[(String, String); 2], GateError> {
    let recovered = write::open(id).then(|| amounts::numbers(id));
    let sequence: Vec<_> = reference.view.ledger.debits.keys().cloned().collect();
    let ranges = reference.view.support.ranges.iter();
    let standing: BTreeMap<_, _> = ranges
        .map(|(actor, range)| {
            let span = recovered.as_ref().map(|numbers| whole::ends(numbers.stamp(actor)));
            let point = span.map(|ends| ends[0].to_owned());
            let lower = point.clone().unwrap_or_else(|| range.minimum.clone());
            let upper = span.map_or_else(|| range.maximum.clone(), |ends| ends[1].to_owned());
            (actor.clone(), crate::evidence::solve::Bounds { lower, upper })
        })
        .collect();
    let operands = GateOperands {
        prepared: reference,
        sequence: Some(&sequence),
        effective: old::gates::Effective {
            wall: &now.wall,
            policy_floor: &now.policy_floor,
        },
    };
    let round = SolvedRound {
        precision: 64,
        standing: &standing,
    };
    let mut rounds = Gates::begin(&operands, bounds())?.finish(&[round])?;
    let found = rounds.pop().expect("the only round");
    Ok([found.epoch, found.headroom].map(|range| (range.lower, range.upper)))
}

// The closed gates know the policy, the safety of a person and the mean, and nothing of a capacity.
fn judged(id: &str, assessment: &Assessment, reference: &OrdinaryPrepared, now: Result<Effective, ScheduleError>) {
    let AfterSolvency::Judged(admission) = &assessment.admission else {
        panic!("{assessment:?}")
    };
    Answer::evaluated(&assessment.ledger, &admission.solution).agree(reference);
    let refused = matches!(now, Err(ScheduleError::ScheduleValidity));
    assert_eq!(failed(&assessment.policy), refused);
    // A policy below the wall ends the closed way here, and without acts it has no mean.
    let (Ok(now), Some(mean)) = (now, &admission.mean) else {
        return;
    };
    let point = |support: &Support| match support {
        Support::Exact(value) => (value.number.0.clone(), value.number.0.clone()),
        Support::Range(range) => (range.lower.0.clone(), range.upper.0.clone()),
    };
    let found = gates(id, reference, &now);
    // The closed gates have no room for the sum of S9, the headroom of S3 and the product 5d of S13.
    if matches!(id, "S3" | "S9" | "S13") {
        assert!(matches!(found, Err(GateError::Arithmetic(_))), "{found:?}");
        return;
    }
    // The closed adapter still visits the floor behind a failed capacity test.
    let expected = if matches!(id, "TrialFirst" | "TrialRoot" | "WideSupport" | "NoAttempt") {
        Err(GateError::Indecisive(old::gates::Comparison::EpochPolicy))
    } else if admission.safety.iter().any(|row| failed(&row.comparison)) {
        Err(GateError::Failed(FailedGate::IndividualSafety))
    } else if failed(&admission.door) {
        Err(GateError::Failed(FailedGate::EpochPolicy))
    } else {
        Ok([point(mean), point(&admission.headroom)])
    };
    assert_eq!(found, expected);
}

// The closed controller takes the width by hand and the previous wall from the closed ledger. Its two caps meet at 1/10
// (´calc:pnwidth:prices´).
fn controller(id: &str, causes: &Causes, reference: &OrdinaryPrepared) -> crate::evidence::controller::Attempt {
    use crate::tests::preparation::controller as fixture;
    let rules = &causes.controller;
    assert_eq!(rules.floor.number.0, "3/37");
    let mut question = fixture::input();
    question.width = write::width(id).into();
    question.cumulative_tilt = "15/8".into();
    // At W=4/75 the target is 4, with both ends of the bracket below the floor. At the widths without an arm the target
    // lies between 16/225 and 4, or the floor is used directly.
    let close = matches!(id, "Sharp" | "SettledStraddle");
    let (low, high, stop, reductions) = match question.width.as_str() {
        "4/75" => ("1/32", "1/16", "1/16", 7),
        // Sharp straddles the band edge at 80 bits. The old code must prove strict signs at both ends of a bracket inside
        // the band. The high end is H - 2⁻⁹² (´verif:pnwidth:overlap´).
        _ if id == "Sharp" => (
            "1/12",
            "77990222474978957318644825927/916075629071181403425351925760",
            "1/32",
            5,
        ),
        // The target lies right above the floor, inside the band.
        _ if id == "SettledStraddle" => ("3/37", "1/12", "1/32", 5),
        "64/465" => ("1/16", "1/8", "1/8192", 5),
        "3" => ("1/2", "2", "1/64", 5),
        _ => ("1/16", "1", "1/1024", 5),
    };
    question.bracket.lower = low.into();
    question.bracket.upper = high.into();
    question.stopping_width = stop.into();
    question.previous = reference.last_price.wall().exact().into();
    question.deadband.clone_from(&rules.deadband.number.0);
    question.absolute_cap = "1/100".into();
    question.relative_cap = "1/10".into();
    question.delivery = crate::evidence::controller::Delivery::ExactRational;
    let mut policy = fixture::policy(if close { 96 } else { 16 });
    let bounds = policy.enclosure.as_mut().unwrap();
    bounds.refinement.reduction_ceiling = reductions;
    if question.width == "4/75" || close {
        bounds.refinement.term_ceiling = 256;
        bounds.refinement.grid_ceiling = 256;
        bounds.operation.work = 10_000_000_000;
        bounds.store.work = bounds.operation.work;
        question.maximum_work = bounds.operation.work;
        policy.maximum_work = bounds.operation.work;
    }
    crate::preparation::controller::evaluate(&policy, &question, None)
        .unwrap_or_else(|e| panic!("{id} {e:?}"))
        .record
        .attempts
        .pop()
        .unwrap()
}

fn successor(id: &str, causes: &Causes, reference: &OrdinaryPrepared) -> Result<(Effective, &'static str), ScheduleError> {
    use crate::evidence::controller::Relation::Above;
    let rules = &causes.controller;
    let attempt = controller(id, causes, reference);
    let path = attempt.branches.expect("a decided proposal");
    let branch = if path.deadband != Above {
        "hold"
    } else if path.floor != Above && path.absolute_cap != Above && path.relative_cap != Above {
        "floor"
    } else {
        "cap"
    };
    let policy = match &rules.next_policy {
        NextPolicy::Carry => &causes.present.policy,
        NextPolicy::Announced(policy) => policy,
    };
    effective(2, attempt.delivered.as_ref().unwrap(), &rules.next_numeraire, policy).map(|p| (p, branch))
}

fn price_pair(next: &Schedule, (successor, branch): &(Effective, &'static str)) {
    assert_eq!(next.branch.bytes, branch.as_bytes());
    let nu = successor.numeraire.amount();
    assert_eq!(cash(&next.numeraire), (nu.exact(), nu.unit()));
    assert_eq!(cash(&next.price), (successor.charge.as_str(), nu.unit()));
    assert_eq!(next.wall.number.0, successor.wall);
    let Ideal::Rational(value) = &next.ideal else {
        panic!("expected a rational ideal");
    };
    assert_eq!(value.number.0, successor.wall);
    assert_eq!(next.policy.number.0, successor.policy_floor);
}

fn unpaid(address: &str, evaluation: &Evaluation, judgment: &Judgment) {
    let Evaluation::Rejected(assessment) = evaluation else {
        panic!("{evaluation:?}")
    };
    let first = assessment.solvency.iter().find(|row| failed(&row.comparison));
    assert_eq!(first.map(|row| text(&row.actor)), Some(address));
    assert_eq!(judgment.conclusion, Conclusion::Invalid);
    let last = judgment.findings.last().unwrap();
    assert_eq!((last.part, last.subject.as_ref().map(text)), (Part::Ledger, Some(address)));
}

// At an open hull the answers by hand stand for the calls. `first_verdicts` and `outward` compare them with both calls in
// every field, and to ask again would cost each gain once more and show nothing else.
fn at_open_hull(id: &str, causes: &Causes, reference: &OrdinaryPrepared, now: Result<Effective, ScheduleError>) {
    use crate::evidence::controller::Stage;
    let row = registrations::named(id);
    Answer::checked(&replay::recovered(id)).agree(reference);
    judged(id, &assessment::assessment(id), reference, now);
    match row.check {
        "OK" => price_pair(&assessment::schedule(id), &successor(id, causes, reference).unwrap()),
        "Barrier" => refused(id, causes, reference),
        // The closed controller encloses the inverse or the overlap and delivers neither as an exact number.
        "Open" if row.word == "target" => {
            let path = controller(id, causes, reference);
            assert!(path.delivered.is_none());
            assert_eq!(path.stopped_at, Some(Stage::Delivery));
            let step = path.branches.unwrap();
            assert_eq!(step.ideal, step.proposal);
        }
        "Open" => {
            let path = controller(id, causes, reference);
            assert!(path.delivered.is_none());
            assert_eq!(path.stopped_at, Some(Stage::Deadband));
        }
        _ => {}
    }
}

fn refused(id: &str, causes: &Causes, reference: &OrdinaryPrepared) {
    let next = successor(id, causes, reference);
    assert!(matches!(next, Err(ScheduleError::ScheduleValidity)), "{next:?}");
}

fn compare(id: &str) {
    let (causes, record) = inputs::input(id);
    let mut numeric = context();
    let question = project(&causes, &mut numeric);
    let reference = compile_ordinary(&question, &mut numeric, bounds(), u64::MAX);
    let present = &causes.present;
    if let Ok(reference) = &reference {
        let open = reference.view.support.ranges.values().any(|range| range.width != "0");
        assert_eq!(open, write::open(id), "{id}");
        if open {
            let now = effective(1, reference.last_price.wall().exact(), &present.numeraire, &present.policy);
            at_open_hull(id, &causes, reference, now);
            return;
        }
    }

    let evaluation = evaluate::run(&causes, AMPLE).result;
    let judgment = check::run(&causes, &record, AMPLE).result;
    let reference = match reference {
        Ok(reference) => reference,
        Err(CompileError::Ledger(LedgerError::InsufficientBalance { address, boundary: 1 })) => {
            unpaid(&address, &evaluation, &judgment);
            return;
        }
        Err(error) => {
            // Its two coordinates of 4096 bits have no projection.
            let absent = CompileError::Recipients(RecipientError::Cells(CellError::Representation));
            assert_eq!((id, error), ("H15", absent));
            return;
        }
    };
    Answer::checked(&judgment).agree(&reference);
    let now = effective(1, reference.last_price.wall().exact(), &present.numeraire, &present.policy);
    match (&evaluation, &judgment.conclusion) {
        // In S4 and S10 Evaluate has no room for a benchmark, which nobody else shows, and the closed gates pass
        // (´alg:pnfirst:views´).
        (Evaluation::Stopped { fault, .. }, Conclusion::Valid { schedule: next, .. }) => {
            assert_eq!(fault.predicate.code(), "size");
            assert!(gates(id, &reference, &now.unwrap()).is_ok());
            price_pair(next, &successor(id, &causes, &reference).unwrap());
        }
        (Evaluation::Rejected(assessment), Conclusion::Invalid) => judged(id, assessment, &reference, now),
        (Evaluation::Undelivered { assessment, .. }, Conclusion::Undelivered { .. }) => {
            judged(id, assessment, &reference, now);
            refused(id, &causes, &reference);
        }
        (
            Evaluation::Delivered {
                assessment, schedule, ..
            },
            Conclusion::Valid { schedule: next, .. },
        ) => {
            judged(id, assessment, &reference, now);
            let successor = successor(id, &causes, &reference).unwrap();
            price_pair(schedule, &successor);
            price_pair(next, &successor);
        }
        other => panic!("{other:?}"),
    }
}

/// Claim: On the empty epoch and on every row that Check accepts, that a gate refuses or that stops behind its fence, each
/// call by itself agrees with the closed calculation (´verif:pnfirst:reference´).
/// Evidence: Acts, prices, columns, folded cells, recipients, positive entries, rates, emission, hulls, refusals, the branch
/// and the next price are compared as text with the replies of the closed code. At an open hull these are the answers by hand,
/// which other tests compare with both calls. Rows with the Evaluate answer of another row are left out, and so is S6,
/// whose books alone cost the closed ledger more than its whole allowance.
/// ´test:unit:reference-common´
#[test]
fn reference_common() {
    let mut runs = Runs::default();
    runs.row("B", || compare("B"));
    let rows = registrations::ROWS.iter().chain(opinions::ROWS);
    for row in rows.chain(outward::ROWS).chain(write::ROWS) {
        let answered = matches!(row.eval, "OK" | "Barrier" | "Open");
        let common = answered || row.eval.starts_with("rejects") || (row.eval, row.check) == ("Size", "OK");
        if common && row.id != "S6" {
            runs.row(row.id, || compare(row.id));
        }
    }
    runs.finish();
}

/// Claim: Each budget cuts its own work. Returning a partial view at zero products
/// or accepting a record without work would erase the stop (´verif:pnfirst:reference´).
/// Evidence: Q1 crosses the product and work cuts. S4 parses only with the larger literal allowance.
/// ´test:unit:reference-stops´
#[test]
fn reference_stops() {
    let (causes, copy) = inputs::input("Q1");
    let mut numeric = context();
    let projection = project(&causes, &mut numeric);
    assert!(matches!(
        compile_ordinary(&projection, &mut numeric, bounds(), 0),
        Err(CompileError::Support(SupportError::Products))
    ));
    let mut small = NumericContext::new(Limits::default(), nrz_accuracy::Limits::new(1000, 1000)).unwrap();
    let literal = inputs::input("S4").0.present.numeraire.number;
    assert!(matches!(
        small.literal(&literal.0),
        Err(crate::exact::value::NumericError::Backend(_))
    ));
    assert!(context().literal(&literal.0).is_ok());
    let low = super::Limits { work: 0, ..AMPLE };
    let evaluation = evaluate::run(&causes, low);
    let Evaluation::Stopped { fault: f, .. } = evaluation.result else {
        panic!("Evaluate delivered")
    };
    limits::exhausted(&f, &evaluation.receipt, Category::Work, low);
    let judgment = check::run(&causes, &copy, low);
    let Conclusion::NotEstablished(f) = judgment.result.conclusion else {
        panic!("Check decided")
    };
    limits::exhausted(&f, &judgment.receipt, Category::Work, low);
}
