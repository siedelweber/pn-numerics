//! The one way for a case into the fence of Check, whose state is private to this module (´verif:pnwidth:fence´).
use super::{Account, Attempt, Check, Conclusion, Finding, Limits, Number, Part, Reply};

/// W and the wall, or both ends of a pair that is rounded already and their b.
pub(in crate::epoch) enum Question {
    Whole(Number, Number),
    Rounded((Number, Number), u32),
}

/// The findings, and beside them whether rung one is selected, the call for the next precision or the end.
pub(in crate::epoch) type Judged = (Vec<Finding>, Result<Option<bool>, Conclusion>);

/// The account is open already, and the attempt and its ends are read. A stop ends here as in every call of Check.
pub(in crate::epoch) fn ask(account: Account, question: Question, row: &Attempt, ends: (&Number, &Number)) -> Reply<Judged> {
    let mut check = Check {
        account,
        part: Part::Attempts,
        ..Check::new(Limits::default())
    };
    let result = match question {
        Question::Whole(width, wall) => check.fence(&width, &wall, row, ends).map(Some),
        Question::Rounded(pair, bits) => check.contain(pair, row, ends, bits),
    }
    .map_err(|refusal| check.stop(refusal));
    assert!(check.evidence.is_empty(), "a comparison is left for a later finding");
    check.account.reply((check.findings, result))
}
