//! Released cells in first-member order (´tab:pnfirst:output´).
use super::*;
use inputs::{act, actor, note};

pub(super) fn cell(who: &str, members: &[&str], recipient: &str, xy: Option<(&str, &str)>) -> Cell {
    let coordinates = match xy {
        Some((x, y)) => vec![note("polarity", x), note("reaction", y)],
        None => vec![],
    };
    Cell {
        author: actor(who),
        acts: members.iter().map(|name| act(name)).collect(),
        recipient: actor(recipient),
        coordinates,
    }
}

// The Registrations of R and behind them one cell of Opinions by A, which stays with A.
fn beside(members: &[&str], polarity: &str, reaction: &str) -> Vec<Cell> {
    vec![
        cell("A", &["a"], "A", None),
        cell("B", &["b"], "B", None),
        cell("A", members, "A", Some((polarity, reaction))),
    ]
}

pub(super) fn cells(id: &str) -> Option<Vec<Cell>> {
    if let Some(row) = wire::find(id) {
        return Some(row.cells());
    }
    Some(match id {
        "H-P9" => return cells("Q1"),
        "WallFloorCoin" => vec![
            cell("B", &["a"], "B", None),
            cell("A", &["b"], "A", None),
            cell("B", &["c"], "A", Some(("1", "1"))),
        ],
        "H1" => beside(&["c"], "1", "0"),
        "H2" => beside(&["c", "d"], "0", "1"),
        "H3" => beside(&["c"], "-1", "-1/2"),
        "H4" => beside(&["c"], "-1", "1/2"),
        "H5" | "H6" => beside(&["c"], "1", "1"),
        "H7" => beside(&["c", "d"], "1", "0"),
        "H8" => beside(&["c", "d", "e"], "1", "-1"),
        "H9" => vec![
            cell("A", &["a", "c"], "A", Some(("1", "0"))),
            cell("A", &["b"], "A", None),
            cell("B", &["d"], "B", None),
        ],
        "H10" => vec![
            cell("A", &["a"], "A", None),
            cell("A", &["c", "d"], "A", Some(("0", "0"))),
            cell("A", &["e"], "A", Some(("1", "1/3"))),
        ],
        "H11" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("B", &["c"], "B", Some(("1/3", "-1/2"))),
            cell("A", &["d"], "A", Some(("1/2", "1/3"))),
            cell("A", &["e"], "A", Some(("-1/2", "1"))),
        ],
        "H12" => beside(&["c", "d", "e"], "0", "1"),
        "H13" => beside(&["c", "d"], "-1", "0"),
        "H14" => beside(&["c", "d"], "0", "-1"),
        "H15" => beside(&["c", "d"], "0", "0"),
        "H16" => beside(&["c", "d"], "1/6", "-1/2"),
        "H17" => vec![
            cell("A", &["a"], "A", None),
            cell("B", &["b"], "B", None),
            cell("A", &["c"], "A", Some(("1", "0"))),
            cell("A", &["d"], "A", None),
        ],
        _ => return outward_cells::cells(id),
    })
}
