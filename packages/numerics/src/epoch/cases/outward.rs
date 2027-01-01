//! Outward Opinions, at width zero and at an open hull (´alg:pnwidth:cases´).
use super::*;
use registrations::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // R · +c A→PB(1,1)
    Row::new("Q1", "OK", "OK", "", &[None], "–", ""),
    // Q1 · order acts = c,b,a; order F = B,A; order anchors = B,A; order c.mandatory = reaction,polarity; c.acts = [b,a]; c.profiles = [PB,PA]
    Row::new("Q2", "OK", "OK", "", &[None], "–", ""),
    // R · acts + c C→PC; acts + d D→PD; anchors + C→PC,c; anchors + D→PD,d; +e A→PB(1/2,1); +f A→PC(1,1/3); +g B→PC(1,1); +h A→PD(-1,1); F A = 160/37; F B = 80/37; F + C 40/37; F + D 77/37; K = 8; order acts = h,g,f,e,d,c,b,a; order F = D,C,B,A; order anchors = B,A,D,C
    Row::new("Q3", "OK", "OK", "", &[None], "–", ""),
    // R · +c A→PB(1,1); +d A→PB(1,0); +e A→PB(-1,1); d.acts = [a]; e.acts = [a,b,c]; F A = 160/37; K = 5; order acts = e,d,b,a,c; order F = B,A
    Row::new("Q4", "OK", "OK", "", &[None], "–", ""),
    // Q1 · rename profiles PA→PB, PB→PA; c.x = 1/2; u = 2; p = 6/37; F A = 160/37; F B = 80/37; order acts = b,c,a; order F = B,A; copy: order acts = a,b,c; copy: order F = A,B; copy: order anchors = B,A; copy: order c.mandatory = reaction,polarity
    Row::new("Q31", "OK", "OK", "", &[None], "–", ""),
    // Q1 · F A = 6/37
    Row::new("Q5", "rejects S(A), O", "S(A)", "present.wall", &[None], "A: 0 ≥ 3/37", "safety"),
    // Q10 · F A = 9/37
    Row::new("Q6", "rejects S(A), O", "S(A)", "present.wall", &[None], "A: 0 ≥ 3/37", "safety"),
    // R · +c B→PA(1/2,1/3); F B = 6/37; order F = B,A
    Row::new("Q7", "rejects S(B)", "S(B)", "present.wall", &[None], "B: 0 ≥ 3/37", "safety"),
    // Q2 · F A = 9/37; F B = 9/74; copy: order acts = a,b,c; copy: order F = A,B; copy: order anchors = A,B; copy: c.acts = [a,b]; copy: c.profiles = [PA,PB]; copy: order c.mandatory = polarity,reaction
    Row::new("Q8", "rejects S(A), S(B), O", "S(A)", "present.wall", &[None], "A: 3/74 ≥ 3/37", "safety"),
    // Q1 · F B = 3/37
    Row::new("Q9", "OK", "OK", "", &[None], "–", ""),
    // R · +c A→PB(1,0); +d A→PB(0,1); order acts = d,b,a,c; order anchors = B,A
    Row::new("Q10", "OK", "OK", "", &[None], "–", ""),
    // Q10 · order acts = b,a,d,c; d.y = 1/100
    Row::new("Q11", "OK", "OK", "", &[None], "–", ""),
    // R · acts + c C→PC; anchors + C→PC,c; +d A→PB(1,1); +e B→PC(1,1); F A = 154/37; F B = 80/37; F + C 40/37; K = 5
    Row::new("Q12", "OK", "OK", "", &[None], "–", ""),
    // Q12 · F A = 9/37
    Row::new("Q13", "rejects S(A)", "S(A)", "present.wall", &[None], "A: 3/74 ≥ 3/37", "safety"),
    // Q12 · rename actors A→C, C→A
    Row::new("Q14", "OK", "OK", "", &[None], "–", ""),
    // Q12 · e.source = C; e.author = C; e.target = PB; e.endpoint = PB; F A = 80/37; F B = 77/37; F C = 228/37; order acts = e,d,c,b,a; order F = B,C,A; order anchors = C,A,B
    Row::new("Q15", "OK", "OK", "", &[None], "–", ""),
    // Q12 · e.source = A; e.author = A; F A = 120/37; F B = 77/37; F C = 114/37; order acts = e,d,c,b,a; order F = C,B,A; order anchors = B,C,A
    Row::new("Q16", "OK", "OK", "", &[None], "–", ""),
    // Q16 · rename actors B→C, C→B
    Row::new("Q17", "OK", "OK", "", &[None], "–", ""),
    // Q12 · +f C→PA(1,1); F A = 80/37; F B = 154/37; F C = 228/37; K = 6; order acts = f,e,d,c,b,a; order F = B,A,C; order anchors = C,B,A
    Row::new("Q18", "OK", "OK", "", &[None], "–", ""),
    // Q14 · F B = 154/37; F C = 302/37
    Row::new("Q33", "OK", "OK", "", &[None], "–", ""),
    // Q15 · F B = 114/37; F C = 154/37
    Row::new("Q38", "OK", "OK", "", &[None], "–", ""),
    // Q16 · F B = 40/37
    Row::new("Q39", "OK", "OK", "", &[None], "–", ""),
    // Q10 · K = 3
    Row::new("Q19", "rejects K", "K", "present.capacity", &[None], "4 ≤ 3", "capacity"),
    // Q10 · d = 1/20
    Row::new("Q20", "rejects P", "P", "present.policy", &[None], "3/37 ≤ 1/20", "policy"),
    // Q10 · record: attempts = []
    Row::new("Q30", "as Q10", "MT", "record.attempts", &[Some(0)], "1", "missing"),
    // Q10 · record: support = [0,0]
    Row::new("Q10-Zero", "as Q10", "CT", "record.attempts.support", &[Some(0)], "0 ≤ fence passes, fence ≤ 0 fails", "support"),
    // Q10 · F A = 8/37
    Row::new("Q21", "as H-P18", "L(A)", "entering.gross", &[Some(0)], "A: -1/37 ≥ 0", "solvency"),
    // Q10 · copy: order acts = b,c,d,a; copy: c.y = 1
    Row::new("Q22", "as Q10", "Bind", "record.causes.entering.current.mandatory", &[Some(1)], "Opinion reaction V(0) versus V(1)", "binding"),
    // Q10 · +e B→PA({1/10^632},0); +f B→PA({1/(10^632+1)},0); K = 6; order acts = f,d,e,b,a,c; order F = B,A; order anchors = A,B
    Row::new("Q23", "Size", "Size H(B)", "entering.current.mandatory", &[Some(0)], "add polarity", "size"),
    // Q2 · acts + c
    Row::new("Q24", "M2", "M2", "entering.current", &[Some(0), Some(3)], "c at 0,3", "duplicate"),
    // Q19 · d.mandatory - reaction
    Row::new("Q26", "C3", "C3", "entering.current.mandatory", &[Some(0)], "Opinion reaction", "missing"),
    // Q20 · d.mandatory - reaction
    Row::new("Q27", "C3", "C3", "entering.current.mandatory", &[Some(0)], "Opinion reaction", "missing"),
    // Q6 · d.mandatory - reaction
    Row::new("Q28", "C3", "C3", "entering.current.mandatory", &[Some(0)], "Opinion reaction", "missing"),
    // Q21 · d.mandatory - reaction
    Row::new("Q29", "C3", "C3", "entering.current.mandatory", &[Some(0)], "Opinion reaction", "missing"),
    // F29 · +e A→PB({1/10^632},0); +f A→PB({1/(10^632+1)},0); order F = B,A
    Row::new("Q34", "Size", "Size H(A)", "entering.current.mandatory", &[Some(5)], "add polarity", "size"),
    // F27 · c.target = PC; c.endpoint = PC; d.target = PC; d.endpoint = PC; +e A→PB({1/10^632},0); +f A→PB({1/(10^632+1)},0); K = 6
    Row::new("Q35", "Size", "Size H(A)", "entering.current.mandatory", &[Some(5)], "add polarity", "size"),
    // S14 · F A = {9*(4*10^1231+1)/37}; +c A→PB({1/10^632},0); +d A→PB({1/(10^632+1)},0)
    Row::new("Q36", "Size", "Size H(B)", "entering.gross", &[Some(1)], "divide rate", "size"),
    // F27 · b.source = A
    Row::new("Q37", "C4", "C4", "entering.current.source", &[Some(1)], "B versus A", "source"),
    // Q1 · K = 2
    Row::new("H-P9", "rejects K", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    // Q1 · record: attempts = []
    Row::new("H-P10", "as Q1", "MT", "record.attempts", &[Some(0)], "1", "missing"),
    // F27 · c.target = PC; c.endpoint = PC; d.target = PC; d.endpoint = PC; +e A→PB(1,1); K = 5
    Row::new("H-P14", "Size", "Size H(A)", "entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // F29 · +e A→PB(1,1); K = 5; order F = B,A
    Row::new("H-P16", "Size", "Size H(B)", "entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // Q1 · copy: c.y = 0
    Row::new("H-P22", "as Q1", "Bind", "record.causes.entering.current.mandatory", &[Some(2)], "Opinion reaction V(1) versus V(0)", "binding"),
];

/// The failed comparison that a row states as text, such as *A: 0 ≥ 3/37* or *3 ≤ 2*. With a question mark behind it the
/// comparison is open.
pub(super) fn comparison(row: &Row) -> Comparison {
    use assessment::{aggregate, amount, count, unit};
    let (text, verdict) = match row.operand.strip_suffix(" ?") {
        Some(text) => (text, Verdict::Indecisive),
        None => (row.operand, Verdict::Fail),
    };
    let (subject, pair) = match text.split_once(": ") {
        Some((who, pair)) => (Some(inputs::actor(who)), pair),
        None => (None, text),
    };
    let (relation, sign) = if pair.contains('≥') {
        (Relation::GreaterEqual, " ≥ ")
    } else {
        (Relation::LessEqual, " ≤ ")
    };
    let (left, right) = pair.split_once(sign).unwrap();
    let value = |n| match row.word {
        "capacity" => exact(count(n)),
        "solvency" => exact(amount(&unit(row.id), n)),
        _ => aggregate(n),
    };
    Comparison::Tested(Tested {
        subject,
        left: value(left),
        relation,
        right: value(right),
        verdict,
    })
}

/// Claim: Both calls use four hops. Behind a proved image and the gates an open row delivers the capped price.
/// Evidence: Compare both answers and every finding with the literal rows (´tab:pnwidth:cases´) (´alg:pnwidth:cases´).
/// ´test:unit:outward´
#[test]
fn outward() {
    registrations::every(ROWS);
}
