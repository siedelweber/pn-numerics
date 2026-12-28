//! Opinions that stay with the author (´tab:pnfirst:controls´).
use super::*;
use registrations::Row;

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // H1 · R · +c A→PB(1,0)
    Row::new("H1", "OK", "OK", "", &[None], "–", ""),
    // H2 · R · +c A→PB(0,1); +d A→PB(0,1); F A = 83/37
    Row::new("H2", "OK", "OK", "", &[None], "–", ""),
    // H3 · R · +c A→PB(-1,-1/2)
    Row::new("H3", "OK", "OK", "", &[None], "–", ""),
    // H4 · R · +c A→PB(-1,1/2)
    Row::new("H4", "OK", "OK", "", &[None], "–", ""),
    // H5 · R · +c A→PA(1,1)
    Row::new("H5", "OK", "OK", "", &[None], "–", ""),
    // H6 · R · +c A→PC(1,1)
    Row::new("H6", "OK", "OK", "", &[None], "–", ""),
    // H7 · R · +c A→PB(1,1); +d A→PB(1,-1); F A = 83/37
    Row::new("H7", "OK", "OK", "", &[None], "–", ""),
    // H8 · R · +c A→PB(1,1); +d A→PB(1,-1); +e A→PB(-1,-1); F A = 160/37; K = 5; order acts = e,b,d,a,c
    Row::new("H8", "OK", "OK", "", &[None], "–", ""),
    // H9 · R · rename acts a→b, b→d; +a A→PB(1,0); +c A→PB(1,0); a.acts = [b,d]; c.acts = [b,d]; order acts = d,c,b,a
    Row::new("H9", "OK", "OK", "", &[None], "–", ""),
    // H10 · R · acts - b; anchors - B; F - B; +c A→PA(1/2,1); +d A→PA(-1/2,-1); +e A→PC(1,1/3); c.acts = [a]; d.acts = [a,c]; e.acts = [a]; c.profiles = [PA]; d.profiles = [PA]; e.profiles = [PC]; F A = 234/37
    Row::new("H10", "OK", "OK", "", &[None], "–", ""),
    // H11 · R · +c B→PC(1/3,-1/2); +d A→PC(1/2,1/3); +e A→PB(-1/2,1); F A = 83/37; F B = 117/37; K = 5; order acts = e,d,b,c,a; order F = B,A; copy: order acts = b,a,e,c,d; copy: c.acts = [b,a]; copy: d.profiles = [PB,PA]
    Row::new("H11", "OK", "OK", "", &[None], "–", ""),
    // H12 · R · +c A→PB(0,1); +d A→PB(0,1); +e A→PB(0,-1); F A = 160/37; K = 5
    Row::new("H12", "OK", "OK", "", &[None], "–", ""),
    // H13 · R · +c A→PB(-1,0); +d A→PB(-1,0); F A = 83/37
    Row::new("H13", "OK", "OK", "", &[None], "–", ""),
    // H14 · R · +c A→PB(0,-1); +d A→PB(0,-1); F A = 83/37
    Row::new("H14", "OK", "OK", "", &[None], "–", ""),
    // H15 · R · +c A→PB({1/2^4095},0); +d A→PB({-1/2^4095},0); F A = 83/37; order acts = d,b,c,a
    Row::new("H15", "OK", "OK", "", &[None], "–", ""),
    // H16 · R · +c A→PB(-1/3,1/4); +d A→PB(1/2,-3/4); c.contextual + reaction 2; d.acts = [c]; order c.mandatory = reaction,polarity; copy: order d.mandatory = reaction,polarity; F A = 83/37
    Row::new("H16", "OK", "OK", "", &[None], "–", ""),
    // H17 · R · +c A→PB(1,0); acts + d A→PA; d.acts = [a]; F A = 83/37
    Row::new("H17", "OK", "OK", "", &[None], "–", ""),
    // F1 · H1 · c.mandatory - polarity
    Row::new("F1", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion polarity", "missing"),
    // F2 · H1 · c.mandatory - reaction
    Row::new("F2", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion reaction", "missing"),
    // F3 · H1 · c.mandatory + Other 0
    Row::new("F3", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion Other", "extra"),
    // F4 · H1 · c.mandatory + polarity 1
    Row::new("F4", "M2", "M2", "Entering.current.mandatory", &[Some(2)], "Opinion polarity at offsets 0,2", "duplicate"),
    // F5 · H1 · acts + c
    Row::new("F5", "M2", "M2", "Entering.current", &[Some(2), Some(3)], "c at 2,3", "duplicate"),
    // F6 · H1 · c.x = 3/2
    Row::new("F6", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity 3/2 ≤ 1", "range"),
    // F7 · H1 · c.x = -4/3
    Row::new("F7", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity -1 ≤ -4/3", "range"),
    // F8 · H1 · c.y = 5/4
    Row::new("F8", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction 5/4 ≤ 1", "range"),
    // F9 · H1 · c.y = -7/6
    Row::new("F9", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction -1 ≤ -7/6", "range"),
    // F10 · H1 · c.x = 2/2
    Row::new("F10", "M4", "M4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity, 2/2", "spelling"),
    // F11 · H1 · c.y.quantity = count
    Row::new("F11", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction, ratio versus count", "quantity"),
    // F12 · H1 · c.x.use = s
    Row::new("F12", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity, t versus s", "use"),
    // F13 · H1 · c.y.vintage = s
    Row::new("F13", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction, t versus s", "vintage"),
    // F14 · H1 · c.x = {2^4096}
    Row::new("F14", "U4", "U4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity, 1234 bytes", "size"),
    // F15 · H1 · c.y = {10^2470}
    Row::new("F15", "U4", "U4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction, 2471 bytes", "size"),
    // F16 · H1 · c.endpoint = PA
    Row::new("F16", "C4", "C4", "Entering.current.incidence.endpoint", &[Some(2)], "(Binary,PA,0) versus PB", "endpoint"),
    // F18 · H1 · anchor A.act = c
    Row::new("F18", "C4", "C4", "Frame.anchors", &[Some(0)], "c", "anchor"),
    // F20 · H1 · c.contextual + reaction 1; c.contextual reaction.use = s
    Row::new("F20", "C4", "C4", "Entering.current.contextual", &[Some(2)], "Opinion reaction, t versus s", "use"),
    // F21 · H1 · c.mandatory - polarity; c.contextual + polarity 1
    Row::new("F21", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion polarity", "missing"),
    // F22 · H1 · c.mandatory polarity.name = (8,polarity)
    Row::new("F22", "M2", "M2", "Entering.current.mandatory", &[Some(2)], "(8,polarity)", "kind"),
    // F23 · H1 · c.mandatory reaction.name = (9,reaction)
    Row::new("F23", "U2", "U2", "Entering.current.mandatory", &[Some(2)], "(9,reaction)", "kind"),
    // F32 · F24 · d.mandatory - reaction
    Row::new("F32", "C3", "C3", "Entering.current.mandatory", &[Some(0)], "Opinion reaction", "missing"),
    // F24 · R · +c A→PB(1,0); +d A→PB(0,1); order acts = d,b,a,c; order anchors = B,A
    Row::new("F24", "Out", "Out H(A)", "Entering.current.target", &[Some(3)], "B", "outward"),
    // F25 · F24 · F A = 9/37
    Row::new("F25", "Out", "Out H(A)", "Entering.current.target", &[Some(3)], "B", "outward"),
    // F26 · R · +c B→PA(1/2,1/3); F B = 6/37; order F = B,A
    Row::new("F26", "Out", "Out H(B)", "Entering.current.target", &[Some(2)], "A", "outward"),
    // F27 · R · +c A→PB({1/10^632},0); +d A→PB({1/(10^632+1)},0)
    Row::new("F27", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // F28 · R · +c A→PB(0,{1/10^632}); +d A→PB(0,{1/(10^632+1)}); order acts = d,b,a,c
    Row::new("F28", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(0)], "add reaction", "size"),
    // F29 · R · +c B→PA({1/10^632},0); +d B→PA({1/(10^632+1)},0)
    Row::new("F29", "Size", "Size H(B)", "Entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // F33 · F24 · order acts = b,a,d,c; d.y = 1/100
    Row::new("F33", "Out", "Out H(A)", "Entering.current.target", &[Some(3)], "B", "outward"),
    // P1 · U2 · c.target = (1,B)
    Row::new("H-P1", "M2", "M2", "Entering.current.target", &[Some(2)], "(1,B)", "kind"),
    // P2 · U2 · c.role = Other
    Row::new("H-P2", "U3", "U3", "Entering.current.incidence.role", &[Some(2)], "(Other,PB,0)", "name"),
    // P3 · U2 · c.x = 2/2
    Row::new("H-P3", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion reaction", "missing"),
    // P4 · H1 · c.x = {2^4096}; c.y = 2/2
    Row::new("H-P4", "M4", "M4", "Entering.current.mandatory", &[Some(2)], "Opinion reaction, 2/2", "spelling"),
    // P5 · H1 · c.x = 2; c.y = -2
    Row::new("H-P5", "C4", "C4", "Entering.current.mandatory", &[Some(2), Some(2)], "Opinion polarity 2 ≤ 1 or Opinion reaction -1 ≤ -2", "range"),
    // P6 · H1 · c.mandatory = []
    Row::new("H-P6", "C3", "C3", "Entering.current.mandatory", &[Some(2), Some(2)], "Opinion polarity or Opinion reaction", "missing"),
    // P7 · H1 · c.x = 3/2; +d A→PB(-1/2,0)
    Row::new("H-P7", "C4", "C4", "Entering.current.mandatory", &[Some(2)], "Opinion polarity 3/2 ≤ 1", "range"),
    // P8 · U1 · c.source = B
    Row::new("H-P8", "C4", "C4", "Entering.current.source", &[Some(2)], "A versus B", "source"),
    // P9 · U1 · K = 2
    Row::new("H-P9", "Out", "Out H(A)", "Entering.current.target", &[Some(2)], "B", "outward"),
    // P10 · U1 · record: attempts = []
    Row::new("H-P10", "Out", "Out H(A)", "Entering.current.target", &[Some(2)], "B", "outward"),
    // P11 · F27 · +e A→PB({-1/10^632},0); K = 5; order acts = e,c,a,b,d
    Row::new("H-P11", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(4)], "add polarity", "size"),
    // P12 · F27 · c.y = {1/10^632}; d.y = {1/(10^632+1)}; order c.mandatory = reaction,polarity; order d.mandatory = reaction,polarity
    Row::new("H-P12", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // P13 · F27 · c.y = {1/10^632}; d.y = {1/(10^632+1)}; d.x = 0; +e A→PB({1/(10^632+1)},0); K = 5
    Row::new("H-P13", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(3)], "add reaction", "size"),
    // P14 · F27 · c.target = PC; c.endpoint = PC; d.target = PC; d.endpoint = PC; +e A→PB(1,1); K = 5
    Row::new("H-P14", "Out", "Out H(A)", "Entering.current.target", &[Some(4)], "B", "outward"),
    // P15 · F27 · c.target = P0; c.endpoint = P0; d.target = P0; d.endpoint = P0; +e A→PB(1,1); K = 5
    Row::new("H-P15", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(3)], "add polarity", "size"),
    // P16 · F29 · +e A→PB(1,1); K = 5; order F = B,A
    Row::new("H-P16", "Out", "Out H(A)", "Entering.current.target", &[Some(4)], "B", "outward"),
    // P17 · F27 · c.x = 1; c.y = {1/10^632}; d.x = 1; d.y = {1/(10^632+1)}
    Row::new("H-P17", "Size", "Size H(A)", "Entering.current.mandatory", &[Some(3)], "add reaction", "size"),
    // P18 · F27 · F A = 8/37
    Row::new("H-P18", "rejects L(A)", "L(A)", "Entering.F", &[Some(0)], "A: -1/37 ≥ 0", "solvency"),
    // P19 · H1 · c.x = {2^4096}; c.x.use = s; order acts = c,a,b
    Row::new("H-P19", "C4", "C4", "Entering.current.mandatory", &[Some(0)], "Opinion polarity, t versus s", "use"),
    // P20 · H1 · c.x = {2^4096}; c.y = {10^2470}
    Row::new("H-P20", "U4", "U4", "Entering.current.mandatory", &[Some(2), Some(2)], "Opinion polarity, 1234 bytes or Opinion reaction, 2471 bytes", "size"),
    // P21 · U2 · copy: c.mandatory + reaction 1
    Row::new("H-P21", "C3", "C3", "Entering.current.mandatory", &[Some(2)], "Opinion reaction", "missing"),
    // P22 · U1 · copy: c.y = 0
    Row::new("H-P22", "as U1", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2)], "Opinion reaction V(1) versus V(0)", "binding"),
    // P23 · U1 · c.family = Other
    Row::new("H-P23", "U3", "U3", "Entering.current.family", &[Some(2)], "Other", "name"),
    // P24 · F27 · c.x = 3/2; d.x = -1/2; c.y = {1/10^632}; d.y = {1/(10^632+1)}; order acts = d,b,a,c
    Row::new("H-P24", "C4", "C4", "Entering.current.mandatory", &[Some(3)], "Opinion polarity 3/2 ≤ 1", "range"),
    // P25 · S14 · F A = {6*(4*10^1231+1)/37}; +c A→PB(1,1)
    Row::new("H-P25", "Size", "Size H(B)", "Entering.F", &[Some(1)], "divide rate", "size"),
    // P26 · H1 · c.x = 3/2; c.acts = [a,b,z]
    Row::new("H-P26", "C4", "C4", "Entering.current.act-references", &[Some(2)], "offset 2, z", "missing"),
    // P27 · H1 · c.mandatory - reaction; c.mandatory + Other 0
    Row::new("H-P27", "C3", "C3", "Entering.current.mandatory", &[Some(2), Some(2)], "Opinion reaction or Opinion Other", "missing or extra"),
    // X1 · H1 · copy: c.y = -1/2
    Row::new("H-X1", "as H1", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2)], "Opinion reaction V(0) versus V(-1/2)", "binding"),
    // X2 · H11 · copy: d.mandatory - reaction
    Row::new("H-X2", "as H11", "Bind", "Record.causes.Entering.current.mandatory", &[Some(4)], "Opinion reaction V(1/3) versus absent", "binding"),
    // X3 · H1 · copy: c.x = 3/2
    Row::new("H-X3", "as H1", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2)], "Opinion polarity V(1) versus V(3/2)", "binding"),
    // X4 · H1 · copy: c.x = 0; copy: c.y = 1
    Row::new("H-X4", "as H1", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2), Some(2)], "Opinion polarity V(1) versus V(0) or Opinion reaction V(0) versus V(1)", "binding"),
    // X5 · H11 · copy: order acts = c,a,b,e,d; copy: c.y = 1/2
    Row::new("H-X5", "as H11", "Bind", "Record.causes.Entering.current.mandatory", &[Some(0)], "Opinion reaction V(-1/2) versus V(1/2)", "binding"),
    // X6 · H1 · copy: c.contextual + reaction 0
    Row::new("H-X6", "as H1", "Bind", "Record.causes.Entering.current.contextual", &[Some(2)], "Opinion reaction absent versus V(0)", "binding"),
    // X7 · H1 · copy: c.y.vintage = s
    Row::new("H-X7", "as H1", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2)], "Opinion reaction V(0) versus (0,ratio,no unit,t,s)", "binding"),
    // X9 · H1 · caller: c.x = 3/2
    Row::new("H-X9", "as F6", "Bind", "Record.causes.Entering.current.mandatory", &[Some(2)], "Opinion polarity V(3/2) versus V(1)", "binding"),
];

/// Claim: Both calls report folded cells in act order and refuse outward allocation.
/// Evidence: Compare ledger, allocation, findings and delivered records (´alg:pnfirst:cells´).
/// ´test:unit:opinions´
#[test]
fn opinions() {
    let mut runs = Runs::default();
    for row in ROWS {
        runs.row(row.id, || {
            let (c, r) = inputs::input(row.id);
            let mut calls = Runs::default();
            registrations::pair_row(&mut calls, row, &c, &r);
            calls.finish();
        });
    }
    runs.finish();
}
