//! Cells in first identity order (´alg:pnfirst:cells´).
use super::{opinion_cells::cell, *};

#[rustfmt::skip]
pub(super) fn cells(id: &str) -> Option<Vec<Cell>> {
    Some(match write::terms(id).map_or(id, |_| "Q1") {
        "Q1" | "Q2" | "Q5" | "Q8" | "Q9" | "Straddle" | "SettledStraddle" | "HalfEmission" | "LargeUnit" | "TrialFirst" | "WideSupport"
        | "BigFull" | "BigWall" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c"], "B", Some(("1", "1"))),
        ],
        "Q3" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("D", &["d"], "D", None),
            cell("A", &["e"], "B", Some(("1/2", "1"))),
            cell("A", &["f"], "C", Some(("1", "1/3"))),
            cell("B", &["g"], "C", Some(("1", "1"))),
            cell("A", &["h"], "A", Some(("-1", "1"))),
        ],
        "Q4" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c", "d", "e"], "B", Some(("1", "1"))),
        ],
        "Q31" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c"], "B", Some(("1/2", "1"))),
        ],
        "Q6" | "Q10" | "Q19" | "Q20" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c", "d"], "B", Some(("1", "1"))),
        ],
        "Q7" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("B", &["c"], "A", Some(("1/2", "1/3"))),
        ],
        "Q11" | "RootFirst" | "SilentRoot" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c", "d"], "B", Some(("1", "1/100"))),
        ],
        "Q12" | "Q13" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("A", &["d"], "B", Some(("1", "1"))),
            cell("B", &["e"], "C", Some(("1", "1"))),
        ],
        "Q14" | "Q33" => vec![
            cell("C", &["a"], "C", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c"], "A", None),
            cell("C", &["d"], "B", Some(("1", "1"))),
            cell("B", &["e"], "A", Some(("1", "1"))),
        ],
        "Q15" | "Q38" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("A", &["d"], "B", Some(("1", "1"))),
            cell("C", &["e"], "B", Some(("1", "1"))),
        ],
        "Q16" | "Q39" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("A", &["d"], "B", Some(("1", "1"))),
            cell("A", &["e"], "C", Some(("1", "1"))),
        ],
        "Q17" => vec![
            cell("A", &["a"], "A", None),
            cell("C", &["b"], "C", None),
            cell("B", &["c"], "B", None),
            cell("A", &["d"], "C", Some(("1", "1"))),
            cell("A", &["e"], "B", Some(("1", "1"))),
        ],
        "Q18" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("A", &["d"], "B", Some(("1", "1"))),
            cell("B", &["e"], "C", Some(("1", "1"))),
            cell("C", &["f"], "A", Some(("1", "1"))),
        ],
        "ThreeHulls" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("C", &["c"], "C", None),
            cell("C", &["d"], "B", Some(("1", "1"))),
            cell("C", &["e"], "A", Some(("1", "1"))),
            cell("A", &["f"], "C", Some(("1", "1"))),
        ],
        "TrialRoot" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c"], "B", Some(("1", "1/100"))),
        ],
        _ => return None,
    })
}
