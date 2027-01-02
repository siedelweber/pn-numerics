//! The one way for a case into the fence of Check (´verif:pnwidth:fence´), into its choice of the next wall
//! (´alg:pnwidth:probe´) and its price on a grid (´alg:pnwidth:select´), into its stamp sum (´verif:pnwidth:side´) and
//! into its reading of an image with given hulls (´verif:pnwidth:trial-rows´), (´verif:pnwidth:constant-form´).
//! Cases also ask for rounded ends (´verif:pnwidth:digits´), for scores (´verif:pnwidth:scores´), for one hop
//! (´verif:pnwidth:chain´), for reduced ranges (´verif:pnwidth:radii´) and for one round or the whole proof of an image
//! (´verif:pnwidth:box´) without a record. The parts of four hops are asked one by one (´conv:pnwidth:four´).
//!
//! Cases supply the declared limits and margin (´alg:pnset:margin´), (´alg:pnset:price´).
use super::super::arithmetic::Permit;
use super::super::grid::{Cuts, Halving, Search, Selection, Winner};
use super::super::values::{Cell, Choice, Hull, Image, ImageTag, Pair, Source};
pub(in crate::epoch) use super::digits::{Digits, Powers, enclose, product, quotient, sum};
pub(in crate::epoch) use super::hop::{Mass, Raw, Rolling, Score, advance, finish, pass, start};
pub(in crate::epoch) use super::image::{Claim, Map, Proved, clip, raw};
pub(in crate::epoch) use super::scores::{Roots, bases, first, join, next, raise, tilt};
use super::{
    Account, Attempt, Causes, Check, Checked, Comparison, Conclusion, Fault, Finding, Fraction, Key, Limits, Number, Part,
    Pending, Record, Relation, Reply, Support, Value, Verdict, door, trial,
};

type Examined<T> = Reply<(Vec<Finding>, Result<T, Conclusion>)>;

/// Close like the call, so that the receipt names the origin of a stop here as well (´alg:pnapi:stamp´).
fn close<F, T>(account: Account, shown: Vec<F>, result: Result<T, Conclusion>) -> Reply<(Vec<F>, Result<T, Conclusion>)> {
    let origin = result.as_ref().err().and_then(super::origin);
    account.finish((shown, result), origin)
}

/// Like the Trial row entry, with the form already proved (´alg:pnwidth:trial-values´).
fn examine<T>(account: Account, question: impl FnOnce(&mut Check) -> Checked<T>) -> Examined<T> {
    let mut check = Check {
        account,
        ..Check::new(Limits::default())
    };
    let answer = check
        .begin(Part::Equilibrium, 1)
        .map_err(Into::into)
        .and_then(|()| question(&mut check));
    let result = answer.map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

/// One round alone, without a precision for the hulls and without pairs for a missing scalar.
pub(in crate::epoch) fn judge(
    account: Account,
    now: &Key,
    b: Option<u32>,
    claims: &[Claim<'_>],
    own: Option<&[Pair]>,
) -> Examined<bool> {
    examine(account, |check| check.judge(now, b, claims, own))
}

/// The caller has opened the account and reserved the scratch (´alg:pnwidth:reserve´).
pub(in crate::epoch) fn prove(
    account: Account,
    now: &Key,
    map: &Map<'_>,
    hulls: &[Pair],
    trial: Option<(&Fraction, &[Fraction], &Fraction)>,
    claims: &[Claim<'_>],
) -> Examined<Proved> {
    examine(account, |check| check.prove(now, map, hulls, trial, claims))
}

/// Read an image in both of its parts with the functions of the call and end where its proof would begin
/// (´alg:pnwidth:constant-form´). The account is open already. Only the call can show that it asks for the right tag and
/// that its hulls are those of Allocation.
pub(in crate::epoch) fn image(
    account: Account,
    image: &Image,
    required: ImageTag,
    now: &Key,
    hulls: &[Hull],
) -> Reply<(Vec<Finding>, Result<(), Conclusion>)> {
    let mut check = Check {
        account,
        ..Check::new(Limits::default())
    };
    let result = (|| -> Checked {
        check.begin(Part::Association, 1)?;
        let mut pending = Pending::default();
        trial::keys(&mut check.account, image, &mut pending, |_| Ok(()))?;
        pending.finish(&check.account)?;
        check.begin(Part::Equilibrium, 1)?;
        trial::read(
            &mut check.account,
            &mut check.subject,
            &mut check.evidence,
            image,
            required,
            now,
            hulls.iter(),
        )
    })()
    .map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

/// Read the fault before the entry turns it into a finding (´alg:pnwidth:door-stop´).
pub(in crate::epoch) fn sum_ends(
    account: &mut Account,
    permit: &Permit,
    rows: &[(&Key, &Support, &Value)],
    k: &Value,
) -> Result<(Number, Number), Fault> {
    door::sum_ends(account, permit, rows, k).map_err(|stop| *stop.fault)
}

/// The caller has opened the account in its own phase and supplied the proved rows (´alg:pnwidth:radii´).
pub(in crate::epoch) fn recover(
    account: &mut Account,
    q: &Fraction,
    margin: &Fraction,
    rows: &[(&Pair, &Fraction, &Pair)],
) -> Result<([Fraction; 3], Vec<Pair>), Fault> {
    super::recover::recover(account, q, margin, rows).map_err(|stop| *stop.fault)
}

/// W and the wall, or both ends of a pair that is rounded already and their b.
pub(in crate::epoch) enum Question {
    Whole(Number, Number),
    Rounded((Number, Number), u32),
}

/// The findings, and beside them whether rung one is selected, the call for the next precision or the end.
pub(in crate::epoch) type Judged = (Vec<Finding>, Result<Option<bool>, Conclusion>);

/// The account is open already, and the attempt and its ends are read. The hand calculations are those of one hop
/// (´conv:pnwidth:earlier´). A stop ends here as in every call of Check.
pub(in crate::epoch) fn ask(
    account: Account,
    question: Question,
    margin: &Fraction,
    row: &Attempt,
    ends: (&Number, &Number),
) -> Reply<Judged> {
    let mut check = Check {
        account,
        part: Part::Attempts,
        ..Check::new(Limits::default())
    };
    let result = match question {
        Question::Whole(width, wall) => super::fence::Gains::new(&mut check.account, 1, &width, wall, margin)
            .and_then(|mut gains| {
                let one = super::literal(&mut check.account, super::epoch("Epoch.fence"), "1")?;
                check.fence(&mut gains, &one, row, ends, 0)
            })
            .map(Some),
        Question::Rounded(pair, bits) => check.contain(pair, row, ends, bits, 0),
    }
    .and_then(|answer| {
        if let Some(passes) = answer {
            let place = super::at(super::record("record.attempts.support"), 0);
            let selected = if passes {
                check.account.keep(&row.rung)?
            } else {
                super::zero_like(&mut check.account, place, &row.rung)?
            };
            let finding = check.finding(place, super::FindingState::Established, None);
            finding.detail = Some(super::Detail::Selected(selected));
        }
        Ok(answer)
    })
    .map_err(|refusal| check.stop(refusal));
    assert!(check.evidence.is_empty(), "a comparison is left for a later finding");
    close(check.account, check.findings, result)
}

/// The visited comparisons in order, at a stop those already paid (´conv:pnfirst:witness´), and beside them the result.
pub(in crate::epoch) type Decision<T> = Reply<(Vec<Comparison>, Result<T, Conclusion>)>;

fn decide<T>(account: Account, question: impl FnOnce(&mut Check) -> Checked<T>) -> Decision<T> {
    let mut check = Check {
        account,
        part: Part::Delivery,
        ..Check::new(Limits::default())
    };
    let result = question(&mut check);
    // A stop moves the comparisons into its finding, so they are taken first.
    let evidence = std::mem::take(&mut check.evidence);
    let result = result.map_err(|refusal| check.stop(refusal));
    close(check.account, evidence, result)
}

/// The account is open already, and the scratch of (´alg:pnwidth:reserve´) is not charged here. The causes bring the depth,
/// the caps, the deadband and the margin (´alg:pnset:price´).
pub(in crate::epoch) fn choose(account: Account, width: &Fraction, wall: &Value, causes: &Causes) -> Decision<Choice> {
    decide(account, |check| {
        let limits = super::price::Limits::from(causes);
        if width.0 == "0" {
            check.zero_width(wall, &causes.controller.floor, &limits)
        } else {
            check.choose(causes.standing_rules.depth.number.0.parse().unwrap(), width, wall, &limits)
        }
    })
}

/// Search evidence travels with the answer alone (´conv:pnwidth:cuts´).
pub(in crate::epoch) fn halve(account: Account, question: &Halving<'_>) -> Decision<Search<(Fraction, Cuts)>> {
    decide(account, |check| check.halve(question))
}

/// Keep the signed index beside the delivered pair for (´verif:pnwidth:grid´).
pub(in crate::epoch) fn select(account: Account, question: &Selection<'_>, causes: &Causes) -> Decision<Search<(Winner, Cuts)>> {
    decide(account, |check| check.select(question, &super::price::Limits::from(causes)))
}

/// The ends and exact target are read already. No wall is needed for contacts (´alg:pnwidth:compare´), and without one
/// there is no comparison to show.
pub(in crate::epoch) fn compare(
    account: Account,
    pair: Option<(&Number, &Number)>,
    relation: &Relation,
    target: &Number,
    bits: u32,
) -> Decision<Option<Verdict>> {
    decide(account, |check| {
        super::price::compare(&mut check.account, pair, relation, target, bits)
    })
}

/// The frozen rows in Actor order, without the evidence that a column of the call holds (´verif:pnwidth:reach´).
pub(in crate::epoch) fn reach(account: &mut Account, hops: usize, people: &[(&Source, &[Cell])]) -> Result<Vec<Hull>, Fault> {
    let columns: Vec<_> = people
        .iter()
        .map(|(source, cells)| super::books::supplied(source, cells))
        .collect();
    super::books::reach(account, hops, &columns, None).map_err(|error| *error.fault)
}

/// Association and Declarations of the call, with the settings of four hops and any number of strengths
/// (´alg:pnwidth:settings´). The account is open already.
pub(in crate::epoch) fn settings(account: Account, causes: &Causes, record: &Record) -> Examined<()> {
    let mut check = Check {
        account,
        ..Check::new(Limits::default())
    };
    let result = check
        .through_settings(causes, record)
        .map(|_| ())
        .map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

type Profile = (Fraction, Vec<(Key, Fraction)>);

/// With Declarations proved, borrow the same key indices used by Allocation (´alg:pnset:factors´).
pub(in crate::epoch) fn factors(account: &mut Account, causes: &Causes) -> Result<Profile, Fault> {
    let request = (|| -> Checked<_> {
        let maps = super::Maps::index(account, causes)?;
        let table = super::factors(account, causes, &maps)?;
        let mut rows = super::books::keep_list(account, table.rows.len())?;
        for (family, factor) in table.rows {
            account.visit()?;
            rows.push((account.keep(family)?, factor.into_fraction()));
        }
        Ok((account.keep(table.own)?, rows))
    })();
    request.map_err(|error| *error.fault)
}

/// Read the published prefix after Allocation on the open account (´alg:pnwidth:prefix´).
pub(in crate::epoch) fn attempts(
    account: Account,
    causes: &Causes,
    record: &Record,
    width: Option<&Fraction>,
) -> Examined<(Value, Fraction)> {
    let mut check = Check {
        account,
        part: Part::Attempts,
        ..Check::new(Limits::default())
    };
    let result = width
        .map(|w| super::verifier::read(super::epoch("Epoch.width"), w, &mut check.account))
        .transpose()
        .map_err(Into::into)
        .and_then(|width| check.attempts(causes, record, width.as_ref()))
        .map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

/// The scale of the fence alone, for a positive width that is read already (´verif:pnwidth:four-factor´).
pub(in crate::epoch) fn factor(account: &mut Account, depth: usize, width: &Number, margin: &Fraction) -> Result<Number, Fault> {
    super::fence::factor(account, depth, width, margin).map_err(|error| *error.fault)
}

/// The price calculation alone, which knows neither the verdict nor the strength (´alg:pnwidth:four-factor´).
pub(in crate::epoch) fn target(account: &mut Account, depth: usize, width: &Number, margin: &Fraction) -> Result<Number, Fault> {
    super::price::target(account, depth, width, margin).map_err(|error| *error.fault)
}

pub(in crate::epoch) fn history_runs(a: &mut Account, c: &Causes) -> Vec<Vec<(Key, bool, usize)>> {
    super::books::runs(a, &c.entering.prior, &c.entering.current)
        .ok()
        .unwrap()
        .iter()
        .map(|run| run.iter().map(|m| (m.act.identity.clone(), m.prior, m.row)).collect())
        .collect()
}

pub(in crate::epoch) fn history_books(account: Account, c: &Causes, r: &Record) -> Examined<Vec<Cell>> {
    let mut check = Check {
        account,
        ..Check::new(Limits::default())
    };
    let result = (|| -> Checked<_> {
        let maps = check.through_settings(c, r)?;
        let books = check.books(c, &maps)?;
        check.allocation(c, &books)?;
        let mut cells = vec![];
        for finding in &check.findings {
            if let Some(super::Detail::Allocation { cells: group, .. }) = &finding.detail {
                cells.extend_from_slice(group);
            }
        }
        Ok(cells)
    })()
    .map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

/// Stop at the account before allocation (´ex:pnacts:two´).
pub(in crate::epoch) fn family_ledger(account: Account, c: &Causes, r: &Record) -> Examined<super::super::values::Ledger> {
    let mut check = Check {
        account,
        ..Check::new(Limits::default())
    };
    let result = (|| -> Checked<_> {
        let maps = check.through_settings(c, r)?;
        Ok(check.books(c, &maps)?.ledger)
    })()
    .map_err(|error| check.stop(error));
    close(check.account, check.findings, result)
}

/// Scores after declaration lookup, including zero factors (´alg:pnset:bases´).
pub(in crate::epoch) fn declared_scores(
    a: &mut Account,
    c: &Causes,
    b: u32,
    actors: &[&Key],
    cells: &[&Cell],
) -> Result<Vec<Score>, Fault> {
    let maps = super::Maps::index(a, c).map_err(|e| *e.fault)?;
    let table = super::factors(a, c, &maps).map_err(|e| *e.fault)?;
    Ok(bases(a, &mut Powers::new(32), b, actors, cells, Some(&table))?.unwrap())
}

/// The hulls and W through the declarations, including a non-emitting relay (´alg:pnset:cells´).
pub(in crate::epoch) fn declared_reach(a: Account, c: &Causes, r: &Record) -> Examined<(Vec<Hull>, Option<Fraction>)> {
    let mut check = Check {
        account: a,
        ..Check::new(Limits::default())
    };
    let result = (|| -> Checked<_> {
        let maps = check.through_settings(c, r)?;
        let books = check.books(c, &maps)?;
        check.allocation(c, &books)
    })()
    .map_err(|error| check.stop(error));
    let result = result.map(|(_, width)| {
        let hulls = check.findings.iter().filter_map(|finding| match &finding.detail {
            Some(super::Detail::Allocation { hull, .. }) => Some((**hull).clone()),
            _ => None,
        });
        (hulls.collect(), width.map(Number::into_fraction))
    });
    close(check.account, check.findings, result)
}
