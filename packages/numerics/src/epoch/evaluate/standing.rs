//! Reach from frozen sources, then the image at zero width (´alg:pnfirst:width´), (´alg:pnfirst:image´).
//! At a positive width the fence and then a constant image or a proved trial (´alg:pnwidth:verdict´).
use super::super::values::{Cell, FaultKind, Fraction, Hull, Key, Pair, Source, Standing};
use super::accounts::{Edge, Frozen};
use super::fence::{FENCE, fence};
use super::hop::Mass as TrialMass;
use super::producer::Number;
use super::propose::{Map, constant, outgoing, propose, trial};
use super::{
    Account, Attempt, Epoch, FUNDS, Fault, Image, Input, Ledger, Phase, Place, Quantity, RangeSupport, Solution, Subject,
    Support, Value, Verdict, at, calculate, current, literal, place, producer, rows, zero,
};

fn order(a: &mut Account, left: &Value, right: &Value) -> Result<std::cmp::Ordering, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let x = producer::read(loc, &left.number, a)?;
    let y = producer::read(loc, &right.number, a)?;
    producer::order(loc, &x, &y, a)
}

type Ends<'a> = (&'a Value, &'a Value);

// Read the previous hop throughout. The diagonal carries an arrival even through a silent relay (´alg:pnwidth:reach´).
pub(in crate::epoch) fn reach(a: &mut Account, hops: usize, sources: &[Source], edges: &[Edge]) -> Result<Vec<Hull>, Fault> {
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    let loc = place(Epoch, "Epoch.width");
    let nil = literal(a, loc, "0")?;
    let mut ends = rows::<Option<Ends<'_>>>(a, sources.len())?;
    let mut incoming = rows::<Option<Ends<'_>>>(a, sources.len())?;
    for source in sources {
        a.visit()?;
        let b = producer::read(loc, &source.emission.number, a)?;
        let emits = producer::order(loc, &b, &nil, a)?.is_gt();
        ends.push(emits.then_some((&source.rate, &source.rate)));
    }
    for _ in 0..hops {
        a.visit()?;
        incoming.clear();
        for pair in &ends {
            a.visit()?;
            incoming.push(*pair);
        }
        for edge in edges {
            a.visit()?;
            if let Some(sent) = ends[edge.from] {
                incoming[edge.to] = Some(include(a, incoming[edge.to], sent)?);
            }
        }
        std::mem::swap(&mut ends, &mut incoming);
    }
    let mut hulls = rows::<Hull>(a, sources.len())?;
    for (source, pair) in sources.iter().zip(ends) {
        a.visit()?;
        // What stays at home has the person's own rate. An emitter has it already by the diagonal (´arg:pnwidth:reach´).
        let (least, greatest) = include(a, pair, (&source.rate, &source.rate))?;
        hulls.push(Hull {
            actor: a.keep(&source.actor)?,
            least: a.keep(least)?,
            greatest: a.keep(greatest)?,
        });
    }
    Ok(hulls)
}

// The first arrival at an empty place supplies both ends (´alg:pnwidth:reach´).
fn include<'a>(a: &mut Account, pair: Option<Ends<'a>>, (low, high): Ends<'a>) -> Result<Ends<'a>, Fault> {
    let Some((least, greatest)) = pair else {
        return Ok((low, high));
    };
    let least = if order(a, low, least)?.is_lt() { low } else { least };
    let greatest = if order(a, high, greatest)?.is_gt() { high } else { greatest };
    Ok((least, greatest))
}

// The largest difference over all hulls. None stands for zero, also without authors (´alg:pnwidth:join´).
pub(super) fn width(a: &mut Account, hulls: &[Hull]) -> Result<Option<Number>, Fault> {
    let loc = place(Epoch, "Epoch.width");
    let mut widest = None;
    for hull in hulls {
        a.visit()?;
        let low = producer::read(loc, &hull.least.number, a)?;
        let high = producer::read(loc, &hull.greatest.number, a)?;
        if producer::order(loc, &low, &high, a)?.is_lt() {
            let span = producer::difference(loc, &high, &low, a)?;
            let wider = match &widest {
                Some(previous) => producer::order(loc, &span, previous, a)?.is_gt(),
                None => true,
            };
            if wider {
                widest = Some(span);
            }
        }
    }
    Ok(widest)
}

fn exact(a: &mut Account, value: &Value) -> Result<Support, Fault> {
    Ok(Support::Exact(Box::new(a.copy(value)?)))
}

const RUNG: Place = place(Epoch, "Epoch.rung");

fn ratio(a: &mut Account, now: &Key, loc: Place, text: &'static str) -> Result<Value, Fault> {
    let n = literal(a, loc, text)?;
    a.value(&Quantity::Ratio, now, now, n.into_fraction())
}

// The sole attempt stands at rung one with both ends of its product (´alg:pnwidth:choose´).
fn attempt(a: &mut Account, now: &Key, ends: Pair) -> Result<Attempt, Fault> {
    a.row::<RangeSupport>()?;
    let range = RangeSupport {
        quantity: Quantity::Ratio,
        boundary: a.keep(now)?,
        vintage: a.keep(now)?,
        lower: ends.lower,
        upper: ends.upper,
    };
    a.row::<Attempt>()?;
    Ok(Attempt {
        rung: ratio(a, now, RUNG, "1")?,
        mc: Support::Range(Box::new(range)),
    })
}

// Attempt and selection come first on either rung (´alg:pnwidth:release´). The selection is derived once more from the
// verdict, so a rung that went another way than its verdict stops here. The phase stays open for what follows.
pub(super) fn verify_attempt(
    a: &mut Account,
    s: &Subject<'_>,
    solution: &Solution,
    pair: &Pair,
    verdict: &Verdict,
) -> Result<(), Fault> {
    a.phase(Phase::Verification);
    let [out] = solution.attempts.as_slice() else {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    };
    a.visit()?;
    let Support::Range(range) = &out.mc else {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    };
    let now = &s.causes.frame.current;
    let unit = ratio(a, now, FENCE, "1")?;
    let rung = if *verdict == Verdict::Pass { "1" } else { "0" };
    let selected = ratio(a, now, FENCE, rung)?;
    if !a.same(&out.rung, &unit)?
        || !a.same(&solution.rung, &selected)?
        || !a.same(&range.quantity, &unit.quantity)?
        || !a.same(&range.boundary, &unit.boundary)?
        || !a.same(&range.vintage, &unit.vintage)?
        || !a.same(&range.lower, &pair.lower)?
        || !a.same(&range.upper, &pair.upper)?
    {
        return Err(a.fault(FaultKind::BackendFailure, FENCE, "identity"));
    }
    Ok(())
}

pub(super) fn solve(a: &mut Account, subject: &Subject<'_>, frozen: Frozen, ledger: &Ledger) -> Result<Solution, Fault> {
    let now = &subject.causes.frame.current;
    let hulls = reach(a, subject.depth(), &frozen.sources, &frozen.edges)?;
    if let Some(w) = width(a, &hulls)? {
        return anchored(a, subject, frozen, ledger, hulls, w);
    }
    let standing = image(a, subject, &hulls)?;
    let nil = zero(a, &Quantity::Ratio, now, now)?;
    let loc = place(Epoch, "Epoch.width");
    let ends = Pair {
        lower: literal(a, loc, "0")?.into_fraction(),
        upper: literal(a, loc, "0")?.into_fraction(),
    };
    let attempt = attempt(a, now, ends)?;
    let rung = a.keep(&attempt.rung)?;
    Ok(Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: exact(a, &nil)?,
        attempts: vec![attempt],
        rung,
        image: Image::Unique,
    })
}

// The frozen order binds each mass to its actor and hull on either rung (´alg:pnwidth:join-four´).
fn anchored(
    a: &mut Account,
    s: &Subject<'_>,
    frozen: Frozen,
    ledger: &Ledger,
    hulls: Vec<Hull>,
    w: Number,
) -> Result<Solution, Fault> {
    let now = &s.causes.frame.current;
    let (pair, verdict) = fence(a, s.depth(), &w, &s.wall)?;
    let count = hulls.len();
    let mut actors = rows::<&Key>(a, count)?;
    let mut masses = rows::<TrialMass<'_>>(a, count)?;
    let mut bounds = rows::<Pair>(a, count)?;
    for ((source, author), hull) in frozen.sources.iter().zip(&ledger.authors).zip(&hulls) {
        a.visit()?;
        a.visit()?;
        a.visit()?;
        actors.push(&author.actor);
        masses.push(TrialMass {
            balance: &author.columns.balance.number,
            count: &author.columns.count.number,
            emission: &source.emission.number,
        });
        bounds.push(Pair {
            lower: a.keep(&hull.least.number)?,
            upper: a.keep(&hull.greatest.number)?,
        });
    }
    let mut cells = rows::<&Cell>(a, frozen.cells.len())?;
    for cell in &frozen.cells {
        a.visit()?;
        cells.push(cell);
    }
    // The accepted masses in their order, one for each hop (´alg:pnwidth:map-four´).
    let mut hops = rows::<Fraction>(a, s.depth())?;
    for mass in &s.causes.standing.depth_masses {
        a.visit()?;
        hops.push(a.keep(&mass.number)?);
    }
    let map = Map {
        hops: &hops,
        actors: &actors,
        cells: &cells,
        masses: &masses,
        u: &s.causes.present.numeraire.number,
        wall: &s.causes.present.wall.number,
    };
    // A failure and a settled straddle both select zero (´tab:pnwidth:choose´).
    let (rung, accepted) = if verdict == Verdict::Pass {
        ("1", propose(a, &map, &bounds, &pair.upper)?)
    } else {
        ("0", constant(a, &map, &bounds)?)
    };
    let image = trial(a, now, &actors, &accepted)?;
    let expected = recovered(a, s, &actors, &accepted.ranges)?;
    let mut standing = rows::<Standing>(a, count)?;
    for row in &expected {
        a.visit()?;
        standing.push(a.keep(row)?);
    }
    let ends = a.keep(&pair)?;
    let attempt = attempt(a, now, ends)?;
    let solution = Solution {
        cells: frozen.cells,
        sources: frozen.sources,
        hulls,
        standing,
        width: point(a, now, &Quantity::Ratio, w)?,
        attempts: vec![attempt],
        rung: ratio(a, now, RUNG, rung)?,
        image,
    };
    verify_attempt(a, s, &solution, &pair, &verdict)?;
    // The fence of rung zero is that zero itself (´arg:pnwidth:constant-path´).
    let q = if verdict == Verdict::Pass {
        &pair.upper
    } else {
        &solution.rung.number
    };
    outgoing(a, now, &actors, q, &bounds, &accepted, &solution.image)?;
    a.phase(Phase::Verification);
    compare_rows(a, &solution.standing, expected.iter())?;
    a.phase(Phase::Production);
    Ok(solution)
}

// Only at width zero, where each hull is a single point (´alg:pnfirst:image´).
pub(super) fn image(a: &mut Account, subject: &Subject<'_>, hulls: &[Hull]) -> Result<Vec<Standing>, Fault> {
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

const ANCHOR: Place = place(Epoch, "Epoch.anchor");

pub(super) fn point(a: &mut Account, now: &Key, quantity: &Quantity, n: Number) -> Result<Support, Fault> {
    a.row::<Value>()?;
    Ok(Support::Exact(Box::new(a.value(quantity, now, now, n.into_fraction())?)))
}

// Equal ends come as one number. The row around the box pays for the tag and pointer, and the digits were paid when they
// were calculated. The value behind the pointer and its dates are left (´tab:pnfirst:charges´).
pub(super) fn support(
    a: &mut Account,
    now: &Key,
    quantity: &Quantity,
    lower: Number,
    upper: Option<Number>,
) -> Result<Support, Fault> {
    let Some(upper) = upper else {
        return point(a, now, quantity, lower);
    };
    a.row::<RangeSupport>()?;
    Ok(Support::Range(Box::new(RangeSupport {
        quantity: a.keep(quantity)?,
        boundary: a.keep(now)?,
        vintage: a.keep(now)?,
        lower: lower.into_fraction(),
        upper: upper.into_fraction(),
    })))
}

// Compare the complete supports, including their tags and dates (´alg:pnwidth:release´).
pub(super) fn compare_rows<'a>(
    a: &mut Account,
    rows: &[Standing],
    expected: impl ExactSizeIterator<Item = &'a Standing>,
) -> Result<(), Fault> {
    if rows.len() != expected.len() {
        return Err(a.fault(FaultKind::BackendFailure, ANCHOR, "identity"));
    }
    for (row, original) in rows.iter().zip(expected) {
        a.visit()?;
        a.visit()?;
        if !a.same(row, original)? {
            return Err(a.fault(FaultKind::BackendFailure, ANCHOR, "identity"));
        }
    }
    Ok(())
}

// Each standing at the funding row of its person. The lower end is multiplied first, and equal ends once
// (´alg:pnwidth:recover´). The digits read for the product move into the reduced standing.
fn recovered(a: &mut Account, s: &Subject<'_>, actors: &[&Key], ranges: &[Pair]) -> Result<Vec<Standing>, Fault> {
    let now = &s.causes.frame.current;
    let mut standing = rows::<Standing>(a, actors.len())?;
    for ((actor, pair), (i, _)) in actors.iter().zip(ranges).zip(s.maps.funding.rows()) {
        a.visit()?;
        a.visit()?;
        a.visit()?;
        let loc = at(place(Input, FUNDS), *i);
        let scale = |a: &mut Account, end: &Fraction| -> Result<(Number, Number), Fault> {
            let rate = producer::read(loc, end, a)?;
            let full = calculate(a, "multiply", "full", None, |a| producer::product(loc, &s.u, &rate, a))?;
            Ok((rate, full))
        };
        let (rate, full) = scale(a, &pair.lower)?;
        let single = a.equal(pair.lower.0.as_bytes(), pair.upper.0.as_bytes())?;
        let upper = if single { None } else { Some(scale(a, &pair.upper)?) };
        let (upper_rate, upper_full) = upper.unzip();
        standing.push(Standing {
            actor: a.keep(*actor)?,
            reduced: support(a, now, &Quantity::Ratio, rate, upper_rate)?,
            full: support(a, now, &s.quantities.amount, full, upper_full)?,
        });
    }
    Ok(standing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::fixtures::{fraction, key, power};
    use crate::epoch::values::{Operation, Shown};

    /// Claim: Equal ends collapse on both scales, a product too large stops at its person's funding row, and the last end
    /// takes part in verification (´verif:pnwidth:standing´).
    /// Evidence: Doubling [1/2,3/4] gives [1,3/2]. At u=2⁴⁰⁹⁵ only the product of the upper end 2 is too large, and B comes
    /// first among the funds, so a place counted along the Actors shows. Altering only the last end defeats a lower-only
    /// check.
    /// ´claim:pnwidth:evaluate-full-ends´
    /// ´test:unit:evaluate-full-ends´
    #[test]
    fn evaluate_full_ends() -> Result<(), Fault> {
        let causes = super::super::tests::writers();
        let mut a = Account::new(Operation::Evaluate, super::super::tests::wide());
        let mut s = super::super::prepare(&mut a, &causes)?;
        let people = ["A", "B"].map(|id| key(Key::ACTOR, id));
        let actors = [&people[0], &people[1]];
        let ranges = |lower, upper| {
            [["1", "1"], [lower, upper]].map(|[lower, upper]| Pair {
                lower: fraction(lower),
                upper: fraction(upper),
            })
        };
        s.u = literal(&mut a, ANCHOR, "2")?;
        let original = recovered(&mut a, &s, &actors, &ranges("1/2", "3/4"))?;
        let [first, second] = original.as_slice() else {
            panic!("two persons")
        };
        for (form, number) in [(&first.reduced, "1"), (&first.full, "2")] {
            assert!(matches!(form, Support::Exact(x) if x.number == fraction(number)));
        }
        for (form, lower, upper) in [(&second.reduced, "1/2", "3/4"), (&second.full, "1", "3/2")] {
            assert!(matches!(form, Support::Range(x) if x.lower == fraction(lower) && x.upper == fraction(upper)));
        }
        s.u = Number::paid(&power(4095), &mut a)?;
        let stop = recovered(&mut a, &s, &actors, &ranges("1", "2")).unwrap_err();
        assert_eq!((stop.place, stop.predicate), (at(place(Input, FUNDS), 0), "size"));
        let product = Shown::Calculation {
            operation: "multiply",
            column: Some("full"),
            term: None,
        };
        assert_eq!(stop.witness.as_ref().map(|witness| &witness.shown), Some(&product));
        let mut sent = original.clone();
        let Support::Range(ends) = &mut sent[1].full else {
            panic!("missing full range")
        };
        ends.upper = fraction("2");
        a.phase(Phase::Verification);
        compare_rows(&mut a, &original, original.iter())?;
        let fault = compare_rows(&mut a, &sent, original.iter()).unwrap_err();
        assert_eq!((fault.place, fault.predicate), (ANCHOR, "identity"));
        Ok(())
    }
}
