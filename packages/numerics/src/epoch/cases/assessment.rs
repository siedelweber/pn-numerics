//! Independent amount, solution and schedule projections (´tab:pnfirst:output´).
use super::*;
use Relation::{GreaterEqual, LessEqual};
use amounts::{Numbers, Person, numbers};
use inputs::{act, actor, s, t};

pub(super) fn test(who: Option<Key>, a: Value, relation: Relation, b: Value, pass: bool) -> Comparison {
    Comparison::Tested(Tested {
        subject: who,
        left: exact(a),
        relation,
        right: exact(b),
        verdict: if pass { Verdict::Pass } else { Verdict::Fail },
    })
}
pub(super) fn q(n: &str) -> Value {
    ratio(n, &t())
}
pub(super) fn count(n: &str) -> Value {
    base::value(Quantity::Count, n, &t(), &t())
}
pub(super) fn point(n: &str) -> Support {
    exact(q(n))
}
/// An exact number, or both ends of a range with a colon between them (´def:pnwidth:aggregates´).
pub(super) fn aggregate(n: &str) -> Support {
    n.split_once(':')
        .map_or_else(|| point(n), |(lower, upper)| write::range(lower, upper))
}
/// The same as an amount (´alg:pnwidth:recover´).
pub(super) fn full(unit: &Key, n: &str) -> Support {
    let mut support = aggregate(n);
    let quantity = Quantity::Amount(unit.clone());
    match &mut support {
        Support::Exact(value) => value.quantity = quantity,
        Support::Range(range) => range.quantity = quantity,
    }
    support
}
/// A standing against a number. The two ends of a range decide by themselves (´alg:pnwidth:write´).
fn minimum(who: &str, standing: &str, n: &str, pass: bool) -> Comparison {
    let verdict = if standing.contains(':') {
        whole::at_most(n, standing)
    } else if pass {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    Comparison::Tested(Tested {
        subject: Some(actor(who)),
        left: aggregate(standing),
        relation: GreaterEqual,
        right: point(n),
        verdict,
    })
}
/// The door of Evaluate with the mean on the left, or that of Check with the sum (´alg:pnwidth:door-test´).
pub(super) fn door(data: &Numbers, left: &str, right: &str) -> Comparison {
    Comparison::Tested(Tested {
        subject: None,
        left: aggregate(left),
        relation: GreaterEqual,
        right: point(right),
        verdict: data.door_verdict(),
    })
}
pub(super) fn amount(unit: &Key, n: &str) -> Value {
    base::value(Quantity::Amount(unit.clone()), n, &t(), &t())
}
fn columns(unit: &Key, [gross, added, debit, balance]: [&str; 4]) -> Columns {
    let cash = |n| amount(unit, n);
    Columns {
        prior_gross: cash("0"),
        prior_debit: cash("0"),
        prior_count: count("0"),
        residual: cash("0"),
        increment: cash(gross),
        new_count: count(added),
        charge: cash(debit),
        gross: cash(gross),
        debit: cash(debit),
        balance: cash(balance),
        count: count(added),
    }
}
pub(super) fn unit(id: &str) -> Key {
    key(7, if matches!(id, "V20" | "V21" | "V27") { "V" } else { "U" })
}
pub(super) fn wall(id: &str) -> &'static str {
    if let Some(row) = write::terms(id) {
        return row[0];
    }
    if let Some(wall) = whole::wall(id) {
        return wall;
    }
    match id {
        "GridCap" | "TrueEquality" | "ForeignWidth" | "Weight" => "41/500",
        "S13" => "1/12",
        "W12" => "60/703",
        "BigWall" => numbers(id).policy,
        _ => "3/37",
    }
}

pub(super) fn price(id: &str) -> &'static str {
    if let Some(row) = write::terms(id) {
        return row[1];
    }
    match id {
        "GridCap" | "TrueEquality" | "ForeignWidth" | "Weight" => "41/250",
        "S4" | "S12" => large::S4_P,
        "Q36" | "H-P25" | "S5" | "S14" => large::S5_P,
        "S15" => large::S15_P,
        "S16" | "S17" => "9/4",
        "S6" => large::S6_P,
        "S9" => large::S9_P,
        "V20" | "LargeUnit" => "3",
        "V21" => "30",
        "Q31" | "V23" | "W1" | "W9" | "W10" | "W11" => "6/37",
        "W12" => "120/703",
        // The debit of B, who has one act.
        "BigWall" | "LongMean" | "Policy" => numbers(id).people[1].books[2],
        _ if whole::epoch(id).is_some() => numbers(id).people[1].books[2],
        _ => wall(id),
    }
}

fn charges(id: &str, data: &Numbers, u: &Key) -> Vec<Charge> {
    let mut acts = Vec::new();
    for &(a, owner, _) in data.stamps {
        acts.push(Charge {
            act: act(a),
            author: actor(owner),
            price: base::value(Quantity::AmountPerAct(u.clone()), price(id), &t(), &t()),
        });
    }
    if data.stamps.is_empty() {
        let pairs = match id {
            "Q21" | "H-P18" => &[("a", "A"), ("b", "B"), ("c", "A"), ("d", "A")][..],
            "P7" | "J17" => &[("a", "A"), ("b", "B"), ("c", "A")][..],
            "W10" => &[("a", "A"), ("b", "A"), ("d", "B"), ("e", "C")][..],
            "W6" => &[("a", "B"), ("b", "AB")][..],
            "S5" => &[("a", "A")][..],
            _ => &[("a", "A"), ("b", "B")][..],
        };
        for &(a, owner) in pairs {
            acts.push(Charge {
                act: act(a),
                author: actor(owner),
                price: base::value(Quantity::AmountPerAct(u.clone()), price(id), &t(), &t()),
            });
        }
    }
    acts
}

fn solvency(p: &Person, u: &Key, n: &str, pass: bool) -> Personal {
    Personal {
        actor: actor(p.who),
        comparison: test(Some(actor(p.who)), amount(u, p.books[3]), GreaterEqual, amount(u, n), pass),
    }
}

pub(super) fn assessment(id: &str) -> Assessment {
    filled(id, &numbers(id), None)
}

/// The assessment with these books. Behind a Trial stands the upper end of its fence.
pub(super) fn filled(id: &str, data: &Numbers, fence: Option<&str>) -> Assessment {
    let u = unit(id);
    let mut ledger = Ledger {
        acts: charges(id, data, &u),
        authors: vec![],
        total: columns(&u, data.totals),
    };
    let mut balances = vec![];
    let mut benchmarks = vec![];
    let mut tests = vec![];
    for p in &data.people {
        ledger.authors.push(AuthorColumns {
            actor: actor(p.who),
            columns: columns(&u, p.books),
        });
        tests.push(solvency(p, &u, "0", p.passes[0]));
        balances.push(Personal {
            actor: actor(p.who),
            comparison: test(
                Some(actor(p.who)),
                amount(&u, p.books[3]),
                GreaterEqual,
                base::value(Quantity::AmountPerAct(u.clone()), price(id), &t(), &t()),
                p.passes[1],
            ),
        });
        benchmarks.push(Benchmarks {
            actor: actor(p.who),
            payment: amount(&u, p.amounts[0]),
            wall: amount(&u, p.amounts[1]),
            door: amount(&u, p.amounts[2]),
        });
    }
    let admission = if data.stamps.is_empty() {
        AfterSolvency::Insolvent
    } else {
        AfterSolvency::Judged(Box::new(admission(id, data, &u, fence)))
    };
    Assessment {
        ledger,
        solvency: tests,
        balances,
        benchmarks,
        admission,
        slack: count(data.slack),
        capacity: test(
            None,
            count(data.totals[1]),
            LessEqual,
            count(data.capacity),
            data.capacity_holds(),
        ),
        policy: test(None, q(wall(id)), LessEqual, q(data.policy), data.policy_holds()),
    }
}

fn solution(id: &str, data: &Numbers, u: &Key, fence: Option<&str>) -> Solution {
    let mut sources = vec![];
    let mut hulls = vec![];
    let mut standing = vec![];
    let cells = opinion_cells::cells(id).unwrap_or_else(|| {
        data.stamps
            .iter()
            .map(|&(id, a, _)| Cell {
                author: actor(a),
                acts: vec![act(id)],
                recipient: actor(a),
                coordinates: vec![],
            })
            .collect()
    });
    for p in &data.people {
        let [rate, amount, emission] = p.standing;
        let a = actor(p.who);
        sources.push(Source {
            actor: a.clone(),
            rate: q(rate),
            emission: q(emission),
        });
        let [least, greatest] = outward_books::ends(id, p.who, rate);
        hulls.push(Hull {
            actor: a.clone(),
            lower: q(least),
            upper: q(greatest),
        });
        standing.push(Standing {
            actor: a,
            reduced: aggregate(data.stamp(p.who)),
            full: full(u, amount),
        });
    }
    let mut attempts = record(&base()).attempts;
    if let Some(range) = write::fresh(id, Operation::Evaluate) {
        attempts[0].support = range;
    }
    Solution {
        cells,
        sources,
        hulls,
        standing,
        width: point(write::width(id)),
        attempts,
        rung: q(if write::open(id) && fence.is_none() { "0" } else { "1" }),
        image: if wire::anchored(id) { wire::hand(data) } else { Image::Unique },
    }
}

fn admission(id: &str, data: &Numbers, u: &Key, fence: Option<&str>) -> Admission {
    let mut safety = vec![];
    let mut thresholds = vec![];
    let mut stamps = vec![];
    let floor = if data.policy_holds() { data.policy } else { wall(id) };
    for p in &data.people {
        let compare = |n: &str, pass| minimum(p.who, data.stamp(p.who), n, pass);
        let wall = compare(wall(id), p.passes[2]);
        safety.push(Personal {
            actor: actor(p.who),
            comparison: wall.clone(),
        });
        thresholds.push(Thresholds {
            actor: actor(p.who),
            wall,
            door: compare(floor, p.passes[3]),
        });
    }
    for &(a, owner, n) in data.stamps {
        stamps.push(Stamp {
            act: act(a),
            author: actor(owner),
            reduced: aggregate(n),
        });
    }
    let [sum, mean, headroom, _] = data.door;
    Admission {
        solution: solution(id, data, u, fence),
        certificate: test(None, q(fence.unwrap_or("0")), LessEqual, q("1"), true),
        stamps,
        stamp_sum: aggregate(sum),
        mean: Some(aggregate(mean)),
        headroom: aggregate(headroom),
        safety,
        thresholds,
        door: door(data, mean, floor),
    }
}

pub(super) fn schedule(id: &str) -> Schedule {
    if let Some(row) = wire::find(id) {
        return wire::schedule(row);
    }
    let data = numbers(id);
    let (n, announced) = match id {
        "V20" | "V22" => ("37", ""),
        "V21" => ("370", ""),
        "W1" | "DoorPasses" => ("3", ""),
        "W12" => ("3/2", ""),
        "V25" => ("1", "3/37"),
        "N10" => ("1", "1/20"),
        _ => write::terms(id).map_or(("1", ""), |[_, _, _, next, policy, _]| (next, policy)),
    };
    let next = |x| base::value(Quantity::AmountPerAct(unit(id)), x, &s(), &s());
    let carried = |x| base::value(Quantity::Ratio, x, &s(), &t());
    let (branch, ideal) = match write::base_id(id) {
        "Lead" | "Three" | "Equal" | "Announce" | "Carry" => ("cap", "451/5000"),
        "Near" | "Touch" | "Reach" => ("floor", "3/37"),
        "ZeroByTenth" => ("cap", "171/2000"),
        "ZeroByHundredth" | "Short" => ("cap", "49/100"),
        "Double" => ("cap", "21/100"),
        "Down" | "Twice" => ("cap", "9/100"),
        "TargetFirst" => ("cap", "11/100"),
        _ if write::open(id) && id.starts_with('Q') => ("cap", "33/370"),
        _ => ("hold", wall(id)),
    };
    // A grid moves the wall and leaves the ideal update (´alg:pnwidth:schedule´).
    let [branch, ideal, wall] = declared::find(id).map_or([branch, ideal, ideal], |row| row.3);
    // Only a hold keeps the date of the wall and of the floor (´alg:pnwidth:schedule´).
    let changed = |v| if branch == "hold" { carried(v) } else { ratio(v, &s()) };
    Schedule {
        boundary: s(),
        numeraire: next(n),
        wall: changed(wall),
        price: next(data.next_price),
        floor: changed("3/37"),
        policy: if announced.is_empty() {
            carried(data.policy)
        } else {
            ratio(announced, &s())
        },
        branch: key(7, branch),
        ideal: if branch == "inverse" {
            Ideal::Inverse(Box::new(InverseIdeal {
                quantity: Quantity::Ratio,
                boundary: s(),
                vintage: s(),
                gain: key(7, "WallGain"),
                bleed: fraction("1/400"),
                target: fraction(ideal),
            }))
        } else {
            Ideal::Rational(changed(ideal))
        },
    }
}
