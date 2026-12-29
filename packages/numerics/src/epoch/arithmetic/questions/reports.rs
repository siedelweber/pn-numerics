//! One report per alteration (´tab:pnfirst:round´). A changed field tests the reader,
//! while only a fresh call can show what nrz actually returns.
use super::requests::{context, expression, policies};
use super::*;
use nrz_cas::{Location, Reference::Existing, domain::RegionExpr, limits::BudgetKind, proof::LemmaSchema, syntax::Operator};

/// What differs from the genuine report at p=16.
#[derive(Clone, Copy, Debug)]
pub(super) enum Change {
    /// The genuine outcome and the one put in its place.
    Outcome(EnclosureOutcome, EnclosureOutcome),
    /// The checked answer to a question that differs in this point.
    Target,
    Context,
    Coordinates,
    GoalOnly,
    /// No checked answer.
    Missing,
    Rounds(u32),
    /// Nothing, but the question was asked at p=14.
    Print,
    Flag(bool),
    /// Interrupted, with a fault that needs this much more work than was used.
    Work(u64),
}

// Build the other question in the submitted store. Inspection and the extra question
// spend the control's budget, so neither can bring the original loan to its limit.
fn neighbour(cas: &mut Cas, submitted: &EnclosureRequest, change: Change) -> EnclosureRequest {
    let b = &mut reader();
    let header = Existing(cas.expression_header(&submitted.target).unwrap());
    let mut other = submitted.clone();
    match change {
        Change::Target => {
            let operands = cas.operands(&submitted.target, b).unwrap();
            let exchanged = operands.into_iter().rev().map(Existing).collect();
            other.target = cas
                .admit(&[expression(Operator::Sub, header, exchanged)], b)
                .unwrap()
                .remove(0);
        }
        Change::Context => other.context = cas.admit(&context(&header, 0, RegionExpr::Empty), b).unwrap().remove(1),
        Change::Coordinates => {
            let [first, second] = other.coordinates.as_mut_slice() else {
                panic!("expected two coordinates")
            };
            std::mem::swap(&mut first.interval, &mut second.interval);
        }
        Change::GoalOnly => other.goal = EnclosureGoal::Width,
        _ => unreachable!(),
    }
    other
}

fn altered(change: Change, cas: &mut Cas, request: &EnclosureRequest, loan: &mut Budget) -> EnclosureReport {
    use Change::*;
    use std::mem::replace;
    let [mut policy, ..] = policies();
    if matches!(change, Print) {
        policy.precision = 14;
    }
    let mut report = cas.enclose(request, policy, loan, &mut |_| false).unwrap();
    assert!(report.resource_fault.is_none());
    match change {
        Outcome(genuine, other) => assert_eq!(replace(&mut report.outcome, other), genuine),
        Target | Context | Coordinates | GoalOnly => {
            let other = neighbour(cas, request, change);
            let fresh = cas.enclose(&other, policy, &mut reader(), &mut |_| false).unwrap();
            assert_eq!(fresh.checked.as_ref().unwrap().request(), &other);
            report.checked = fresh.checked;
        }
        Missing => assert!(report.checked.take().is_some()),
        Rounds(n) => assert_eq!(replace(&mut report.completed_rounds, n), 1),
        Print => assert_eq!(report.checked.as_ref().unwrap().certificate().presentation, 16),
        Flag(value) => assert_ne!(replace(&mut report.precision_met, value), value),
        Work(more) => {
            report.outcome = EnclosureOutcome::Interrupted;
            report.resource_fault = Some(NrzFault::exhausted(
                BudgetKind::Work,
                loan.limits().work,
                loan.usage().work + more,
                Location::new("question"),
            ));
        }
    }
    report
}

/// Change one thing in the copies of a genuine certificate and its schemas, or in the loan. The judge must
/// derive the expected law from the operands that the target reaches and pay for each visit from the loan.
fn certificate<S>(
    change: &str,
    cas: &mut Cas,
    request: &EnclosureRequest,
    loan: &mut Budget,
    judge: impl FnOnce(&EnclosureCertificate, &[LemmaSchema], &mut Budget) -> Result<bool, S>,
) -> Result<bool, S> {
    let [policy, ..] = policies();
    let report = cas.enclose(request, policy, loan, &mut |_| false).unwrap();
    let checked = report.checked.unwrap();
    let mut certificate = checked.certificate().clone();
    let mut schemas = checked.formal_schemas().to_vec();
    // The pinned tangent uses three schemas, so an unchecked middle version is visible.
    assert_eq!(
        schemas.iter().map(|s| s.name).collect::<Vec<_>>(),
        [
            "enclosure.rational-inclusion",
            "enclosure.exp-taylor",
            "enclosure.tanh-compose"
        ]
    );
    let (_, edit) = rows::CHANGES.iter().find(|(name, _)| *name == change).unwrap();
    edit(&mut certificate, &mut schemas, loan);
    judge(&certificate, &schemas, loan)
}

/// Policy, report and certificate belong to the first precision. A reader can continue,
/// give the two ends and the comparison, or return the route's private stop.
pub(super) fn exercise<S>(
    row: &Row,
    cas: &mut Cas,
    request: &EnclosureRequest,
    plan: &[RefinementPolicy; 3],
    loan: &mut Budget,
    read: impl FnOnce(EnclosureReport, &mut Budget) -> Result<Reading, S>,
    judge: impl FnOnce(&EnclosureCertificate, &[LemmaSchema], &mut Budget) -> Result<bool, S>,
) -> Result<Reading, S> {
    match row.entry {
        Entry::Q => requests::inspect(row, cas, request, plan, loan),
        Entry::R(change) => {
            let report = altered(change, cas, request, loan);
            return read(report, loan);
        }
        Entry::C(change) => {
            let accepted = certificate(change, cas, request, loan, judge)?;
            assert_eq!(Expect::Certificate(accepted), row.expect);
        }
        Entry::H | Entry::W(_) => unreachable!(),
    }
    Ok(None)
}
