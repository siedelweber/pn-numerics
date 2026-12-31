//! Exact matrix powers for the untilted map (´def:pnnum:standing-map´). Entry i,j transports a unit from i to j.
//! The rows give reduced balances, counts, emissions and directed scores before normalization.
use super::*;
use whole::{less, op};

type Matrix = Vec<Vec<String>>;
const FOUR: &[&str] = &["1/2", "1/4", "1/8", "1/8"];

fn powers(mut rows: Matrix, weights: &[&str]) -> (Matrix, Vec<Vec<String>>) {
    let n = rows.len();
    let square =
        |entry: &mut dyn FnMut(usize, usize) -> String| (0..n).map(|i| (0..n).map(|j| entry(i, j)).collect()).collect::<Matrix>();
    for r in &mut rows {
        let total = r.iter().fold(String::from("0"), |x, y| op(&x, '+', y));
        for x in r {
            *x = op(x, '/', &total);
        }
    }
    let mut power = rows.clone();
    let mut mix = square(&mut |_, _| "0".into());
    let mut first = vec![];
    for m in weights {
        first.push(power[0].clone());
        mix = square(&mut |i, j| op(&mix[i][j], '+', &op(m, '*', &power[i][j])));
        power = square(&mut |i, j| (0..n).fold(String::from("0"), |v, k| op(&v, '+', &op(&power[i][k], '*', &rows[k][j]))));
    }
    (mix, first)
}

fn reference(
    balances: &str,
    counts: &str,
    unit: &str,
    price: &str,
    edges: &str,
    masses: &[&str],
) -> (Vec<String>, Vec<[String; 2]>, String) {
    let count = counts.split_ascii_whitespace().collect::<Vec<_>>();
    let n = count.len();
    let money = balances
        .split_ascii_whitespace()
        .map(|b| op(b, '/', unit))
        .collect::<Vec<_>>();
    let amount = money.iter().map(String::as_str).collect::<Vec<_>>();
    let rates = (0..n).map(|i| op(amount[i], '/', count[i])).collect::<Vec<_>>();
    let emit = rates
        .iter()
        .map(|rate| {
            let share = op(&op(rate, '*', unit), '/', price);
            if less(&share, "1") { share } else { "1".into() }
        })
        .collect::<Vec<_>>();
    let mut rows = vec![vec![String::from("0"); n]; n];
    for (i, r) in rows.iter_mut().enumerate() {
        r[i] = "2".into();
    }
    for edge in edges.split_ascii_whitespace() {
        let [i, j] = edge.as_bytes()[..2] else { unreachable!() };
        let cell = &mut rows[usize::from(i - b'A')][usize::from(j - b'A')];
        *cell = op(cell, '+', edge.get(2..).filter(|x| !x.is_empty()).unwrap_or("1"));
    }
    let (mix, _) = powers(rows, masses);
    // For strictly positive masses, a positive entry records reach including all shorter paths.
    let mut width = "0".to_owned();
    let hulls = (0..n)
        .map(|j| {
            let (mut low, mut high) = (&rates[j], &rates[j]);
            for (i, row) in mix.iter().enumerate() {
                if emit[i] != "0" && row[j] != "0" {
                    if less(&rates[i], low) {
                        low = &rates[i];
                    }
                    if less(high, &rates[i]) {
                        high = &rates[i];
                    }
                }
            }
            let span = op(high, '-', low);
            if less(&width, &span) {
                width = span;
            }
            [low.clone(), high.clone()]
        })
        .collect();
    let rates = (0..n)
        .map(|j| {
            let incoming = |v: &[&str]| {
                let keep = op(&op("1", '-', &emit[j]), '*', v[j]);
                (0..n).fold(keep, |sum, i| op(&sum, '+', &op(&op(v[i], '*', &emit[i]), '*', &mix[i][j])))
            };
            op(&incoming(&amount), '/', &incoming(&count))
        })
        .collect();
    (rates, hulls, width)
}

/// Claim: Dense products transport the emitted counts and retain the rest (´def:pnnum:standing-map´).
/// Evidence: Powers checked before mixing, old one-step answers before partial emission and relays, each with the width.
/// ´test:unit:wire-reference´
#[test]
fn wire_reference() {
    let mut runs = Runs::default();
    runs.row("OneUnit", || {
        let (s, rows) = powers(
            ["2 1 0 0", "0 2 1 0", "0 0 2 1", "0 0 0 1"]
                .map(|v| v.split(' ').map(str::to_owned).collect())
                .to_vec(),
            FOUR,
        );
        assert_eq!(
            rows.iter().map(|r| r.join(" ")).collect::<Vec<_>>(),
            ["2/3 1/3 0 0", "4/9 4/9 1/9 0", "8/27 4/9 2/9 1/27", "16/81 32/81 8/27 1/9"]
        );
        assert_eq!(s[0], ["41/81", "31/81", "5/54", "1/54"]);
    });
    #[rustfmt::skip]
    let inputs = [
        ("OneHop","2 0","2 1","3/37","AB","1 2/5","1"),
        ("OneHop","71/37 1","3 1","3/37","AB","71/111 91/111","40/111"),
        ("OneHop","4 2 1","2 2 1","3/37","AB BC","2 4/3 1","1"),
        ("OneHop","3/37 2 1","2 2 1","3/37","AB BC","3/74 299/370 1","71/74"),
        ("OneHop","2 2 6","2 1 2","3/37","AB CB","1 2 3","2"),
        ("OneHop","3 2 3","3 1 1","3/37","AB AC","1 11/7 15/7","2"),
        ("OneHop","2 4 6","2 2 2","3/37","AB BC CA","5/3 5/3 8/3","2"),
        ("OneHop","1 4 8","1 2 2","3/37","CB BA","7/5 8/3 4","2"),
        ("OneHop","2 3 4","2 1 2","3/37","AB CB","1 15/7 2","2"),
        ("OneHop","3 1 3","3 1 1","3/37","AB AC","1 1 15/7","2"),
        ("FourHops","12 2 0","2 2 1","3/37","AB BC","6 227/72 188/179","6"),
        ("FourHops","120 0 0 0 1","2 2 2 2 1","3/37","AB BC CD DE","60 465/28 300/59 660/659 384/325","60"),
        ("FourHops","2 0 4","2 2 2","3/37","AB BC CA","279/196 123/319 246/133","2"),
        ("FourHops","4 2 0","2 2 2","3/37","AB BC CA","246/133 279/196 123/319","2"),
        ("FourHops","3/37 2 1","2 2 1","3/37","AB BC","3/74 6161/8362 11941/12580","71/74"),
    ];
    for (row, b, n, f, edges, want, width) in inputs {
        runs.row(row, || {
            let masses: &[&str] = if row == "OneHop" { &["1"] } else { FOUR };
            let (rates, _, found) = reference(b, n, "1", f, edges, masses);
            assert_eq!((rates.join(" ").as_str(), found.as_str()), (want, width));
        });
    }
    runs.finish();
}


pub(super) fn contains([lo, hi]: [&str; 2], real: &str, limit: &str) {
    assert!(!less(hi, lo) && !less(limit, &op(hi, '-', lo)), "{lo}..{hi}");
    assert!(!less(real, lo) && !less(hi, real), "{real} outside {lo}..{hi}");
}
