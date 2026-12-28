//! With only Registrations the positive home diagonal makes each hull a point (´alg:pnfirst:image´).
use super::accounts::Frozen;
use super::{
    Account, Attempt, Epoch, FUNDS, Fault, Hull, Image, Input, Quantity, RangeSupport, Solution, Standing, Subject, Support,
    Value, at, calculate, current, literal, place, producer, rows, zero,
};

fn exact(a: &mut Account, value: &Value) -> Result<Support, Fault> {
    Ok(Support::Exact(Box::new(a.copy(value)?)))
}

pub(super) fn solve(a: &mut Account, subject: &Subject<'_>, frozen: Frozen) -> Result<Solution, Fault> {
    let frame = &subject.causes.frame;
    let mut hulls = rows::<Hull>(a, frozen.sources.len())?;
    let mut standing = rows::<Standing>(a, frozen.sources.len())?;
    for (source, (i, _)) in frozen.sources.iter().zip(subject.maps.funding.rows()) {
        a.visit()?;
        let location = at(place(Input, FUNDS), *i);
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            least: a.keep(&source.rate)?,
            greatest: a.keep(&source.rate)?,
        });
        let rate = producer::read(location, &source.rate.number, a)?;
        let amount = calculate(a, "multiply", "full", None, |a| {
            producer::product(location, &subject.u, &rate, a)
        })?;
        a.row::<Value>()?;
        let full = current(a, subject, &subject.quantities.amount, &amount)?;
        standing.push(Standing {
            actor: a.keep(&source.actor)?,
            reduced: exact(a, &source.rate)?,
            full: Support::Exact(Box::new(full)),
        });
    }
    // A singleton has zero diameter. With no actors the same width gives the same attempt.
    let zero_width = zero(a, &Quantity::Ratio, &frame.current, &frame.current)?;
    a.row::<RangeSupport>()?;
    let bound = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: a.keep(&frame.current)?,
        vintage: a.keep(&frame.current)?,
        lower: literal(a, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
        upper: literal(a, place(Epoch, "Epoch.width"), "0")?.into_fraction(),
    };
    let one = literal(a, place(Epoch, "Epoch.rung"), "1")?;
    a.row::<Attempt>()?;
    let attempt = Attempt {
        rung: a.value(&Quantity::Ratio, &frame.current, &frame.current, one.into_fraction())?,
        mc: Support::Range(Box::new(bound)),
    };
    let rung = a.keep(&attempt.rung)?;
    let solution = Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: exact(a, &zero_width)?,
        attempts: vec![attempt],
        rung,
        image: Image::Unique,
    };
    Ok(solution)
}
