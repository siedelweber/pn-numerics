//! Both routes read the same questions inside their own loans (´dec:pninside:arithmetic´).
use super::super::{producer, verifier};
use super::*;

pub(super) fn ask(half: Operation, question: &Question, account: &mut Account) -> Result<Answer, Fault> {
    match half {
        Operation::Evaluate => producer::ask(question, account),
        Operation::Check => verifier::ask(question, account),
    }
}

/// A width question gives both ends or nothing, and never a comparison (´tab:pnwidth:answer´).
pub(super) fn ask_width(half: Operation, question: &Question, precision: u32, account: &mut Account) -> Result<Reading, Fault> {
    let ends = match half {
        Operation::Evaluate => producer::ask_width(question, precision, account),
        Operation::Check => verifier::ask_width(question, precision, account),
    }?;
    Ok(ends.map(|pair| (pair, None)))
}

/// The report reader ends inside admission. For a decisive report the control
/// therefore owes the same joint text debit that ask makes after its loan.
pub(super) fn admit(half: Operation, row: &Row, account: &mut Account) -> Result<Reading, Fault> {
    let question = &row.question;
    let [policy, ..] = requests::policies();
    let reading = match half {
        Operation::Evaluate => producer::admit(question, account, |cas, request, plan, loan| {
            reports::exercise(
                row,
                cas,
                request,
                plan,
                loan,
                |report, b| producer::read_report(question, request, policy, Ok(report), b),
                |certificate, schemas, b| producer::judge_certificate(question, policy, certificate, schemas, b),
            )
        }),
        Operation::Check => verifier::admit(question, account, |cas, request, plan, loan| {
            reports::exercise(
                row,
                cas,
                request,
                plan,
                loan,
                |report, b| verifier::read_report(question, request, &policy, Ok(report), b),
                |certificate, schemas, b| verifier::judge_certificate(question, &policy, certificate, schemas, b),
            )
        }),
    }?;
    if let Some((ends, _)) = &reading {
        account.text(ends.lower.0.len() + ends.upper.0.len())?;
    }
    Ok(reading)
}
