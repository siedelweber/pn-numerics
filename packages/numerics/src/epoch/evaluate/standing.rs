//! One hop from immutable sources, then the image at zero width (´alg:pnfirst:width´), (´alg:pnfirst:image´).
use super::super::values::{FaultKind, Hull, Source, Standing};
use super::accounts::{Edge, Frozen};
use super::{
    Account, Attempt, Epoch, FUNDS, Fault, Image, Input, Quantity, RangeSupport, Solution, Subject, Support, Value, at,
    calculate, current, literal, place, producer, rows, zero,
};

fn order(a: &mut Account, left: &Value, right: &Value) -> Result<std::cmp::Ordering, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let x = producer::read(loc, &left.number, a)?;
    let y = producer::read(loc, &right.number, a)?;
    producer::order(loc, &x, &y, a)
}

// Only source rates travel. Incoming extrema never become senders (´arg:pniface:extrema´).
pub(super) fn hop(a: &mut Account, sources: &[Source], edges: &[Edge]) -> Result<Vec<Hull>, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let nil = literal(a, loc, "0")?;
    let one = literal(a, loc, "1")?;
    let mut sends = rows::<bool>(a, sources.len())?;
    let mut ends = rows::<Option<(&Value, &Value)>>(a, sources.len())?;
    for source in sources {
        a.visit()?;
        let b = producer::read(loc, &source.emission.number, a)?;
        let emits = producer::order(loc, &b, &nil, a)?.is_gt();
        let retains = producer::order(loc, &b, &one, a)?.is_lt();
        sends.push(emits);
        a.visit()?;
        let home = producer::read(loc, &source.home.number, a)?;
        let diagonal = emits && producer::order(loc, &home, &nil, a)?.is_gt();
        ends.push((retains || diagonal).then_some((&source.rate, &source.rate)));
    }
    for edge in edges {
        a.visit()?;
        if sends[edge.from] && producer::order(loc, &edge.weight, &nil, a)?.is_gt() {
            let rate = &sources[edge.from].rate;
            if let Some((low, high)) = &mut ends[edge.to] {
                if order(a, rate, low)?.is_lt() {
                    *low = rate;
                }
                if order(a, rate, high)?.is_gt() {
                    *high = rate;
                }
            } else {
                ends[edge.to] = Some((rate, rate));
            }
        }
    }
    let mut hulls = rows::<Hull>(a, sources.len())?;
    for (source, pair) in sources.iter().zip(ends) {
        a.visit()?;
        let (least, greatest) = pair.ok_or_else(|| a.fault(FaultKind::BackendFailure, loc, "identity"))?;
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            least: a.keep(least)?,
            greatest: a.keep(greatest)?,
        });
    }
    Ok(hulls)
}

// A positive diameter anywhere proves positive width without a subtraction (´alg:pnfirst:width´).
fn singleton(a: &mut Account, hull: &Hull) -> Result<(), Fault> {
    if !order(a, &hull.least, &hull.greatest)?.is_eq() {
        return Err(a.fault(FaultKind::Unsupported, place(Epoch, "Epoch.width"), "width"));
    }
    Ok(())
}

fn exact(a: &mut Account, value: &Value) -> Result<Support, Fault> {
    Ok(Support::Exact(Box::new(a.copy(value)?)))
}

pub(super) fn solve(a: &mut Account, subject: &Subject<'_>, frozen: Frozen) -> Result<Solution, Fault> {
    let frame = &subject.causes.frame;
    let hulls = hop(a, &frozen.sources, &frozen.edges)?;
    let standing = image(a, subject, &hulls)?;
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

pub(super) fn image(a: &mut Account, subject: &Subject<'_>, hulls: &[Hull]) -> Result<Vec<Standing>, Fault> {
    for hull in hulls {
        a.visit()?;
        singleton(a, hull)?;
    }
    let mut standing = rows::<Standing>(a, hulls.len())?;
    for (hull, (i, _)) in hulls.iter().zip(subject.maps.funding.rows()) {
        a.visit()?;
        let location = at(place(Input, FUNDS), *i);
        let rate = producer::read(location, &hull.least.number, a)?;
        let amount = calculate(a, "multiply", "full", None, |a| {
            producer::product(location, &subject.u, &rate, a)
        })?;
        a.row::<Value>()?;
        let full = current(a, subject, &subject.quantities.amount, &amount)?;
        standing.push(Standing {
            actor: a.keep(&hull.actor)?,
            reduced: exact(a, &hull.least)?,
            full: Support::Exact(Box::new(full)),
        });
    }
    Ok(standing)
}
