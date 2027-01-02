//! Supplied positions and literal predicates (´conv:pnfirst:places´).
use super::super::account::{Phase, Receipt};
use super::*;
use crate::epoch::reason::Reason;
use Part::*;
use inputs::input;
use replay::recovered;

pub(super) struct Row {
    pub id: &'static str,
    pub eval: &'static str,
    pub check: &'static str,
    pub field: &'static str,
    pub offsets: &'static [Option<u32>],
    pub operand: &'static str,
    pub word: &'static str,
}
impl Row {
    pub(super) const fn new(
        id: &'static str,
        eval: &'static str,
        check: &'static str,
        field: &'static str,
        offsets: &'static [Option<u32>],
        operand: &'static str,
        word: &'static str,
    ) -> Self {
        Self {
            id,
            eval,
            check,
            field,
            offsets,
            operand,
            word,
        }
    }
    pub(super) fn part(&self) -> Part {
        match self.check {
            "OK" | "Barrier" | "Open" | "Size N" => Delivery,
            "M2" | "U2" | "C3" | "U3" | "Bind" => Association,
            "C4" | "M4" | "U4" => Declarations,
            "L(A)" | "L(B)" | "L(C)" | "L(AB)" | "Size L(A)" | "Size L(B)" | "Size L" => Ledger,
            "Size H(A)" | "Size H(B)" => Allocation,
            "E(A)" | "E(B)" | "Size E(A)" => Equilibrium,
            "MT" | "XT" | "CT" | "Size T" => Attempts,
            "K" => Capacity,
            "P" => Policy,
            "S(A)" | "S(B)" | "S(C)" => Safety,
            "O" => Door,
            x => panic!("missing part {x}"),
        }
    }
    /// The person whom the code of Check names.
    pub(super) fn subject(&self) -> Option<Key> {
        let (_, who) = self.check.strip_suffix(')')?.split_once('(')?;
        Some(inputs::actor(who))
    }
    /// Whether Check ends at an image or a gate that fails or at a barrier behind all of them.
    pub(super) fn fails(&self) -> bool {
        matches!(self.check, "K" | "P" | "O" | "Barrier" | "Open")
            || ["L(", "E(", "S("].iter().any(|part| self.check.starts_with(part))
    }
    pub(super) fn accepts(&self, p: Place) {
        let projection = if self.field.starts_with("Epoch.") {
            Projection::Epoch
        } else if self.field.starts_with("record.") {
            Projection::Record
        } else {
            Projection::Causes
        };
        assert_eq!(p.projection, projection);
        assert_eq!(p.field, self.field);
        assert!(self.offsets.contains(&p.row), "expected {:?}, found {p:?}", self.offsets);
    }
}

#[rustfmt::skip]
pub(super) const ROWS: &[Row] = &[
    // B · acts + a A→PA; acts + b B→PB; anchors + A→PA,a; anchors + B→PB,b; F + A 80/37; F + B 40/37
    Row::new("R", "OK", "OK", "", &[None], "–", ""),
    // R · acts - b; anchors - B; F - B
    Row::new("V1", "OK", "OK", "", &[None], "–", ""),
    // R · acts - a; anchors - A; F - A
    Row::new("V2", "OK", "OK", "", &[None], "–", ""),
    // R · acts + c C→PC; anchors + C→PC,c; F + C 6/37
    Row::new("V3", "OK", "OK", "", &[None], "–", ""),
    // R · F A = 40/37; F B = 80/37
    Row::new("V4", "OK", "OK", "", &[None], "–", ""),
    // R · F A = 43/74; F B = 43/74
    Row::new("V5", "OK", "OK", "", &[None], "–", ""),
    // R · F B = 6/37
    Row::new("V6", "OK", "OK", "", &[None], "–", ""),
    // R · F A = 114/37
    Row::new("V7", "OK", "OK", "", &[None], "–", ""),
    // R · F B = 10/37
    Row::new("V8", "OK", "OK", "", &[None], "–", ""),
    // R · caller: order acts = b,a
    Row::new("V9", "OK", "OK", "", &[None], "–", ""),
    // R · copy: order F = B,A
    Row::new("V10", "OK", "OK", "", &[None], "–", ""),
    // R · caller: order anchors = B,A
    Row::new("V11", "OK", "OK", "", &[None], "–", ""),
    // V3 · caller: order acts = c,a,b; caller: order anchors = B,C,A; caller: order F = C,B,A
    Row::new("V12", "OK", "OK", "", &[None], "–", ""),
    // R · rename actors A→B, B→A
    Row::new("V13", "OK", "OK", "", &[None], "–", ""),
    // R · rename acts a→b, b→a
    Row::new("V14", "OK", "OK", "", &[None], "–", ""),
    // R · rename profiles PA→PB, PB→PA
    Row::new("V15", "OK", "OK", "", &[None], "–", ""),
    // R · anchor A = PB,b; anchor B = PA,a; a.author = B; a.source = B; b.author = A; b.source = A
    Row::new("V16", "OK", "OK", "", &[None], "–", ""),
    // R · copy: order anchors = B,A; copy: order acts = b,a; caller: order F = B,A
    Row::new("V17", "OK", "OK", "", &[None], "–", ""),
    // V5 · rename acts a→A, b→B; rename profiles PA→A, PB→B
    Row::new("V18", "OK", "OK", "", &[None], "–", ""),
    // V3 · rename actors A→C, C→B, B→A; order acts = b,c,a
    Row::new("V19", "OK", "OK", "", &[None], "–", ""),
    // R · rename unit U→V; F A = 80; F B = 40; u = 37; p = 3; u′ = 37
    Row::new("V20", "OK", "OK", "", &[None], "–", ""),
    // R · rename unit U→V; F A = 800; F B = 400; u = 370; p = 30; u′ = 370
    Row::new("V21", "OK", "OK", "", &[None], "–", ""),
    // R · u′ = 37
    Row::new("V22", "OK", "OK", "", &[None], "–", ""),
    // R · u = 2; p = 6/37; F A = 160/37; F B = 80/37
    Row::new("V23", "OK", "OK", "", &[None], "–", ""),
    // R · K = 2
    Row::new("V24", "OK", "OK", "", &[None], "–", ""),
    // R · d′ = 3/37
    Row::new("V25", "OK", "OK", "", &[None], "–", ""),
    // R · record: support = [0,2]
    Row::new("V26", "OK", "OK", "", &[None], "–", ""),
    // R · rename unit U→V
    Row::new("V27", "OK", "OK", "", &[None], "–", ""),
    // R · F A = 40/37
    Row::new("V28", "OK", "OK", "", &[None], "–", ""),
    // R · a.profiles = [PZ]
    Row::new("D25", "OK", "OK", "", &[None], "–", ""),
    // V3 · acts + e B→PB; e.acts = [a,b,c]; e.profiles = [PA,PB,PC]; u = 2; p = 6/37; u′ = 3; d = 4/5; K = 5;
    // F A = 43/37; F B = 234/37; F C = 12/37; order acts = e,a,b,c; order anchors = B,C,A; order F = C,A,B;
    // copy: e.acts = [c,a,b]; copy: e.profiles = [PC,PA,PB]
    Row::new("W1", "OK", "OK", "", &[None], "–", ""),
    // R · a.acts = [b]; b.acts = [a]
    Row::new("W4", "OK", "OK", "", &[None], "–", ""),
    // R · acts + c A→PA; c.acts = [a]
    Row::new("P1", "OK", "OK", "", &[None], "–", ""),
    // P1 · F A = 117/37
    Row::new("P2", "OK", "OK", "", &[None], "–", ""),
    // P1 · c.acts = []
    Row::new("P3", "OK", "OK", "", &[None], "–", ""),
    // P1 · anchor A.act = c
    Row::new("P4", "OK", "OK", "", &[None], "–", ""),
    // P1 · copy: order acts = c,b,a
    Row::new("P5", "OK", "OK", "", &[None], "–", ""),
    // P1 · K = 2
    Row::new("P6", "rejects K", "K", "present.capacity", &[None], "3 ≤ 2", "capacity"),
    // P1 · F A = 4/37
    Row::new("P7", "rejects L(A)", "L(A)", "entering.gross", &[Some(0)], "A: -2/37 ≥ 0", "solvency"),
    // P1 · c.target = PB; c.endpoint = PB
    Row::new("P8", "C4", "C4", "entering.current.target", &[Some(2)], "PA versus PB", "target"),
    // P1 · copy: acts - c
    Row::new("P9", "as P1", "Bind", "record.causes.entering.current", &[Some(2)], "c versus absent", "binding"),
    // P1 · c.acts = [a,b]; c.profiles = [PA,PB]; copy: c.acts = [b,a]; copy: c.profiles = [PB,PA]
    Row::new("A10", "OK", "OK", "", &[None], "–", ""),
    // P1 · F A = 43/37; d = 7/10
    Row::new("J7", "rejects O", "O", "present.policy", &[None], "2 ≥ 21/10", "door"),
    // J7 · d = 2/3
    Row::new("J8", "OK", "OK", "", &[None], "–", ""),
    // P7 · order F = B,A
    Row::new("J17", "rejects L(A)", "L(A)", "entering.gross", &[Some(1)], "A: -2/37 ≥ 0", "solvency"),
    // R · F A = 2/37
    Row::new("N1", "rejects L(A)", "L(A)", "entering.gross", &[Some(0)], "A: -1/37 ≥ 0", "solvency"),
    // R · F B = 2/37
    Row::new("N2", "rejects L(B)", "L(B)", "entering.gross", &[Some(1)], "B: -1/37 ≥ 0", "solvency"),
    // R · F A = 0
    Row::new("N3", "rejects L(A)", "L(A)", "entering.gross", &[Some(0)], "A: -3/37 ≥ 0", "solvency"),
    // R · K = 1
    Row::new("N4", "rejects K", "K", "present.capacity", &[None], "2 ≤ 1", "capacity"),
    // R · d = 1/20
    Row::new("N5", "rejects P", "P", "present.policy", &[None], "3/37 ≤ 1/20", "policy"),
    // R · F A = 3/37
    Row::new("N6", "rejects S(A)", "S(A)", "present.wall", &[None], "A: 0 ≥ 3/37", "safety"),
    // R · F B = 4/37
    Row::new("N7", "rejects S(B)", "S(B)", "present.wall", &[None], "B: 1/37 ≥ 3/37", "safety"),
    // R · F A = 4/37; F B = 4/37
    Row::new("N8", "rejects S(A), S(B), O", "S(A)", "present.wall", &[None], "A: 1/37 ≥ 3/37", "safety"),
    // R · F A = 6/37; F B = 6/37
    Row::new("N9", "rejects O", "O", "present.policy", &[None], "6/37 ≥ 1", "door"),
    // R · d′ = 1/20
    Row::new("N10", "Barrier", "Barrier", "controller.next_policy", &[None], "3/37 ≤ 1/20", "next policy"),
    // R · F B = 3/37
    Row::new("N11", "rejects S(B)", "S(B)", "present.wall", &[None], "B: 0 ≥ 3/37", "safety"),
    // N11 · F A = 3/37; F B = 80/37
    Row::new("N12", "rejects S(A)", "S(A)", "present.wall", &[None], "A: 0 ≥ 3/37", "safety"),
    // N1 · K = 1; d = 1/20
    Row::new("C6", "rejects L(A), K, P", "L(A)", "entering.gross", &[Some(0)], "A: -1/37 ≥ 0", "solvency"),
    // N8 · K = 1; d = 1/20
    Row::new("C7", "rejects K, P, S(A), S(B), O", "K", "present.capacity", &[None], "2 ≤ 1", "capacity"),
    // N8 · d = 1/20
    Row::new("C8", "rejects P, S(A), S(B), O", "P", "present.policy", &[None], "3/37 ≤ 1/20", "policy"),
    // R · rename actors A→B, B→AB; F B = 2/37; F AB = 1/37
    Row::new("W6", "rejects L(AB), L(B)", "L(AB)", "entering.gross", &[Some(1)], "AB: -2/37 ≥ 0", "solvency"),
    // R · a.endpoint = PB
    Row::new("D01", "C4", "C4", "entering.current.incidence.endpoint", &[Some(0)], "(Binary,PB,0) versus PA", "endpoint"),
    // R · b.target = PA
    Row::new("D02", "C4", "C4", "frame.anchors", &[Some(1)], "b", "anchor"),
    // R · a.target = PB; a.endpoint = PB
    Row::new("D03", "C4", "C4", "frame.anchors", &[Some(0)], "a", "anchor"),
    // R · b.source = A
    Row::new("D04", "C4", "C4", "entering.current.source", &[Some(1)], "B versus A", "source"),
    // R · a.author = B
    Row::new("D05", "C4", "C4", "frame.anchors", &[Some(0)], "A", "extra"),
    // R · b.position = 1
    Row::new("D06", "C4", "C4", "entering.current.incidence.position", &[Some(1)], "(Binary,PB,1)", "position"),
    // R · a.role = Other
    Row::new("D07", "U3", "U3", "entering.current.incidence.role", &[Some(0)], "(Other,PA,0)", "name"),
    // R · b.endpoint = (1,B)
    Row::new("D08", "M2", "M2", "entering.current.incidence.endpoint", &[Some(1)], "(1,B) in (Binary,(1,B),0)", "kind"),
    // R · a.role = (7,Binary)
    Row::new("D09", "M2", "M2", "entering.current.incidence.role", &[Some(0)], "(7,Binary) in ((7,Binary),PA,0)", "kind"),
    // R · b.role = (9,Binary)
    Row::new("D10", "U2", "U2", "entering.current.incidence.role", &[Some(1)], "(9,Binary) in ((9,Binary),PB,0)", "kind"),
    // R · a.completion = Complete(s)
    Row::new("D11", "C4", "C4", "entering.current.completion", &[Some(0)], "t versus s", "boundary"),
    // R · b.completion = Incomplete[Binary]
    Row::new("D12", "U3", "U3", "entering.current.completion", &[Some(1)], "[Binary]", "form"),
    // R · b.mandatory + polarity 1
    Row::new("D13", "C3", "C3", "entering.current.mandatory", &[Some(1)], "Registration polarity", "extra"),
    // R · a.mandatory + Other 0
    Row::new("D14", "C3", "C3", "entering.current.mandatory", &[Some(0)], "Registration Other", "extra"),
    // R · a.family = Other
    Row::new("D15", "U3", "U3", "entering.current.family", &[Some(0)], "Other", "name"),
    // R · b.target = (1,B)
    Row::new("D16", "M2", "M2", "entering.current.target", &[Some(1)], "(1,B)", "kind"),
    // R · a.identity = (1,a)
    Row::new("D17", "M2", "M2", "entering.current.identity", &[Some(0)], "(1,a)", "kind"),
    // R · b.author = (2,B)
    Row::new("D18", "M2", "M2", "entering.current.author", &[Some(1)], "(2,B)", "kind"),
    // R · a.legs + (Binary,PA,1)
    Row::new("D19", "C4", "C4", "entering.current.incidence", &[Some(0)], "(Binary,PA,1)", "extra"),
    // R · a.legs + (Binary,PA,0)
    Row::new("D20", "M2", "M2", "entering.current.incidence", &[Some(0)], "(Binary,PA,0) at offsets 0,1", "duplicate"),
    // R · anchor A.act = b; anchor B.act = a
    Row::new("D21", "C4", "C4", "frame.anchors", &[Some(0), Some(1)], "b or a", "anchor"),
    // R · anchor A.profile = PB; anchor B.profile = PA
    Row::new("D22", "C4", "C4", "frame.anchors", &[Some(0), Some(1)], "a or b", "anchor"),
    // R · anchor A.act = z
    Row::new("D23", "C4", "C4", "frame.anchors", &[Some(0)], "z", "missing"),
    // R · b.acts = [z]
    Row::new("D24", "C4", "C4", "entering.current.act_references", &[Some(1)], "offset 0, z", "missing"),
    // R · anchor B.act = a
    Row::new("D26", "C4", "C4", "frame.anchors", &[Some(1)], "a", "anchor"),
    // R · anchor A.profile = PZ
    Row::new("D27", "C4", "C4", "frame.anchors", &[Some(0)], "a", "anchor"),
    // R · anchors - B
    Row::new("D28", "C4", "C4", "frame.anchors", &[None], "B", "missing"),
    // R · anchors + A→PA,a
    Row::new("D29", "M2", "M2", "frame.anchors", &[Some(0), Some(2)], "A at 0,2", "duplicate"),
    // R · anchor A.act = (2,a)
    Row::new("D30", "M2", "M2", "frame.anchors", &[Some(0)], "(2,a)", "kind"),
    // R · anchor B.profile = (3,PB)
    Row::new("D31", "M2", "M2", "frame.anchors", &[Some(1)], "(3,PB)", "kind"),
    // R · acts + a
    Row::new("D32", "M2", "M2", "entering.current", &[Some(0), Some(2)], "a at 0,2", "duplicate"),
    // R · acts - b
    Row::new("D33", "C4", "C4", "frame.anchors", &[Some(1)], "b", "missing"),
    // R · F - A
    Row::new("D34", "C4", "C4", "entering.gross", &[None], "A", "missing"),
    // R · F + C 0
    Row::new("D35", "C4", "C4", "entering.gross", &[Some(2)], "C", "extra"),
    // R · F + B 40/37
    Row::new("D36", "M2", "M2", "entering.gross", &[Some(1), Some(2)], "B at 1,2", "duplicate"),
    // R · F B = -1/37
    Row::new("D37", "C4", "C4", "entering.gross", &[Some(1)], "B: -1/37 ≥ 0", "nonnegative"),
    // R · F A = 160/74
    Row::new("D38", "M4", "M4", "entering.gross", &[Some(0)], "160/74", "spelling"),
    // V20 · F B.unit = U
    Row::new("D39", "C4", "C4", "entering.gross", &[Some(1)], "V versus U", "unit"),
    // R · F A.use = s
    Row::new("D40", "C4", "C4", "entering.gross", &[Some(0)], "t versus s", "use"),
    // R · F B.vintage = s
    Row::new("D41", "C4", "C4", "entering.gross", &[Some(1)], "t versus s", "vintage"),
    // R · F A.quantity = ratio
    Row::new("D42", "C4", "C4", "entering.gross", &[Some(0)], "amount versus ratio", "quantity"),
    // V20 · p = 3/37
    Row::new("D43", "C4", "C4", "present.price", &[None], "3/37 ≥ 3", "price"),
    // V20 · u′.unit = U
    Row::new("D44", "C4", "C4", "controller.next_numeraire", &[None], "V versus U", "unit"),
    // R · b.endpoint = PA
    Row::new("D45", "C4", "C4", "entering.current.incidence.endpoint", &[Some(1)], "(Binary,PA,0) versus PB", "endpoint"),
    // R · a.endpoint = PB; a.legs + (Binary,PA,1)
    Row::new("D46", "C4", "C4", "entering.current.incidence", &[Some(0)], "(Binary,PB,0) or (Binary,PA,1)", "extra"),
    // R · a.acts = [b]; b.acts = [z]
    Row::new("J9", "C4", "C4", "entering.current.act_references", &[Some(1)], "offset 0, z", "missing"),
    // R · a.acts = [z]; b.acts = [a]
    Row::new("J10", "C4", "C4", "entering.current.act_references", &[Some(0)], "offset 0, z", "missing"),
    // R · a.legs = []
    Row::new("J12", "C4", "C4", "entering.current.incidence", &[Some(0)], "(Binary,PA,0)", "missing"),
    // R · a.legs + (Binary,PB,0)
    Row::new("J18", "C4", "C4", "entering.current.incidence", &[Some(0)], "(Binary,PB,0)", "extra"),
    // Q1 · c.mandatory - reaction
    Row::new("U2", "C3", "C3", "entering.current.mandatory", &[Some(2)], "Opinion reaction", "missing"),
    // Q1 · c.target = (1,B)
    Row::new("U9", "M2", "M2", "entering.current.target", &[Some(2)], "(1,B)", "kind"),
    // Q1 · c.endpoint = (1,A)
    Row::new("U10", "M2", "M2", "entering.current.incidence.endpoint", &[Some(2)], "(1,A) in (Binary,(1,A),0)", "kind"),
    // R · a.family = Other; a.target = (4,i)
    Row::new("U3", "U3", "U3", "entering.current.family", &[Some(0)], "Other", "name"),
    // R · prior + z A→PA
    Row::new("U4", "C4", "C4", "entering.prior_amounts", &[None], "A", "missing"),
    // R · prior_amounts + A 1 1
    Row::new("U5", "C4", "C4", "entering.prior_amounts", &[Some(0)], "A", "extra"),
    // R · persistent_settlements + x y i B A t
    Row::new("U6", "C4", "C4", "entering.persistent_settlements.accept", &[Some(0)], "x", "missing"),
    // R · new_settlements + x y i B A t
    Row::new("U7", "C4", "C4", "entering.new_settlements.accept", &[Some(0)], "x", "missing"),
    // R · overrides + w 1
    Row::new("U8", "U3", "U3", "frame.overrides", &[Some(0)], "w", "form"),
    // R · anchors + C→PC,a
    Row::new("A1", "C4", "C4", "frame.anchors", &[Some(2)], "C", "extra"),
    // A1 · F + C 0
    Row::new("A2", "C4", "C4", "frame.anchors", &[Some(2)], "C", "extra"),
    // R · anchor B.profile = PA; b.target = PA; b.endpoint = PA
    Row::new("A3", "C4", "C4", "frame.anchors", &[Some(0), Some(1)], "PA at 0,1", "anchor"),
    // B · F + A 0
    Row::new("A4", "C4", "C4", "entering.gross", &[Some(0)], "A", "extra"),
    // B · anchors + A→PA,a
    Row::new("A5", "C4", "C4", "frame.anchors", &[Some(0)], "a", "missing"),
    // P1 · c.acts = [a,b,a]
    Row::new("A6", "M2", "M2", "entering.current.act_references", &[Some(2)], "a at offsets 0,2", "duplicate"),
    // R · a.contextual + note 1; a.contextual + memo 1; a.contextual + note 2
    Row::new("A7", "M2", "M2", "entering.current.contextual", &[Some(0)], "Registration note at offsets 0,2", "duplicate"),
    // R · a.contextual + polarity 1
    Row::new("A8", "OK", "OK", "", &[None], "–", ""),
    // R · a.contextual + note 2
    Row::new("A9", "OK", "OK", "", &[None], "–", ""),
    // R · a.profiles = [PA,PB,PA]
    Row::new("A11", "M2", "M2", "entering.current.profile_references", &[Some(0)], "PA at offsets 0,2", "duplicate"),
    // R · a.contextual + note 02
    Row::new("A13", "M4", "M4", "entering.current.contextual", &[Some(0)], "Registration note, 02", "spelling"),
    // W1 · e.acts = [a,b,z]
    Row::new("W3", "C4", "C4", "entering.current.act_references", &[Some(0)], "offset 2, z", "missing"),
    // V3 · anchor C.profile = PA; c.target = PA; c.endpoint = PA
    Row::new("W5", "C4", "C4", "frame.anchors", &[Some(0), Some(2)], "PA at 0,2", "anchor"),
    // R · copy: F A = 40/37; copy: F B = 80/37
    Row::new("X1", "as R", "Bind", "record.causes.entering.gross", &[Some(0), Some(1)], "A 80/37 versus 40/37 or B 40/37 versus 80/37", "binding"),
    // R · copy: anchor A.act = b; copy: anchor B.act = a
    Row::new("X2", "as R", "Bind", "record.causes.frame.anchors", &[Some(0), Some(1)], "A→PA,a versus A→PA,b or B→PB,b versus B→PB,a", "binding"),
    // R · copy: anchor A.profile = PB; copy: anchor B.profile = PA
    Row::new("X3", "as R", "Bind", "record.causes.frame.anchors", &[Some(0), Some(1)], "A→PA,a versus A→PB,a or B→PB,b versus B→PA,b", "binding"),
    // R · copy: a.author = B; copy: b.author = A
    Row::new("X4", "as R", "Bind", "record.causes.entering.current.author", &[Some(0), Some(1)], "A versus B or B versus A", "binding"),
    // R · copy: a.source = B; copy: b.source = A
    Row::new("X5", "as R", "Bind", "record.causes.entering.current.source", &[Some(0), Some(1)], "A versus B or B versus A", "binding"),
    // R · copy: a.target = PB; copy: b.target = PA
    Row::new("X6", "as R", "Bind", "record.causes.entering.current.target", &[Some(0), Some(1)], "PA versus PB or PB versus PA", "binding"),
    // R · copy: a.endpoint = PB; copy: b.endpoint = PA
    Row::new("X7", "as R", "Bind", "record.causes.entering.current.incidence", &[Some(0), Some(1)], "(Binary,PA,0) versus absent or absent versus (Binary,PB,0) or (Binary,PB,0) versus absent or absent versus (Binary,PA,0)", "binding"),
    // R · copy: a.role = Other
    Row::new("X8", "as R", "Bind", "record.causes.entering.current.incidence", &[Some(0)], "(Binary,PA,0) versus absent or absent versus (Other,PA,0)", "binding"),
    // R · copy: b.position = 1
    Row::new("X9", "as R", "Bind", "record.causes.entering.current.incidence", &[Some(1)], "(Binary,PB,0) versus absent or absent versus (Binary,PB,1)", "binding"),
    // R · copy: b.acts = [z]
    Row::new("X10", "as R", "Bind", "record.causes.entering.current.act_references", &[Some(1)], "absent versus z at offset 0", "binding"),
    // R · copy: a.profiles = [PB]
    Row::new("X11", "as R", "Bind", "record.causes.entering.current.profile_references", &[Some(0)], "absent versus PB at offset 0", "binding"),
    // R · copy: a.completion = Complete(s)
    Row::new("X12", "as R", "Bind", "record.causes.entering.current.completion", &[Some(0)], "Complete(t) versus Complete(s)", "binding"),
    // R · copy: acts + a
    Row::new("X13", "as R", "Bind", "record.causes.entering.current", &[Some(2)], "a repeated", "binding"),
    // R · copy: F - B
    Row::new("X14", "as R", "Bind", "record.causes.entering.gross", &[Some(1)], "B versus absent", "binding"),
    // R · copy: b.contextual + note 1
    Row::new("X15", "as R", "Bind", "record.causes.entering.current.contextual", &[Some(1)], "absent versus Registration note V(1)", "binding"),
    // R · copy: a.mandatory + polarity 0
    Row::new("X16", "as R", "Bind", "record.causes.entering.current.mandatory", &[Some(0)], "absent versus Registration polarity V(0)", "binding"),
    // R · caller: F A = 40/37; caller: F B = 80/37
    Row::new("X17", "as V4", "Bind", "record.causes.entering.gross", &[Some(0), Some(1)], "A 40/37 versus 80/37 or B 80/37 versus 40/37", "binding"),
    // R · caller: b.endpoint = PA
    Row::new("X18", "as D45", "Bind", "record.causes.entering.current.incidence", &[Some(1)], "(Binary,PA,0) versus absent or absent versus (Binary,PB,0)", "binding"),
    // R · caller: acts + a
    Row::new("X19", "M2", "M2", "entering.current", &[Some(0), Some(2)], "a at 0,2", "duplicate"),
    // V20 · copy: F B.unit = U
    Row::new("X20", "as V20", "Bind", "record.causes.entering.gross", &[Some(1)], "B unit V versus U", "binding"),
    // V5 · copy: anchor A = PB,b; copy: anchor B = PA,a
    Row::new("X21", "as V5", "Bind", "record.causes.frame.anchors", &[Some(0), Some(1)], "A→PA,a versus A→PB,b or B→PB,b versus B→PA,a", "binding"),
    // R · a.acts = [b,z]; copy: a.acts = [z,b]
    Row::new("X22", "C4", "C4", "entering.current.act_references", &[Some(0)], "offset 1, z", "missing"),
    // N4 · record: attempts = []
    Row::new("X23", "as N4", "MT", "record.attempts", &[Some(0)], "1", "missing"),
    // V6 · record: support = [1,2]
    Row::new("X24", "as V6", "CT", "record.attempts.support", &[Some(0)], "1 ≤ 0 fails, 0 ≤ 2 passes", "support"),
    // N11 · copy: a.author = B; copy: b.author = A
    Row::new("X25", "as N11", "Bind", "record.causes.entering.current.author", &[Some(0), Some(1)], "A versus B or B versus A", "binding"),
    // A9 · copy: a.contextual note = 1
    Row::new("A12", "as A9", "Bind", "record.causes.entering.current.contextual", &[Some(0)], "note 2 versus 1", "binding"),
    // R · copy: a.author = B
    Row::new("J1", "as R", "Bind", "record.causes.entering.current.author", &[Some(0)], "A versus B", "binding"),
    // R · copy: a.identity = z
    Row::new("J2", "as R", "Bind", "record.causes.entering.current", &[Some(0)], "a versus absent or absent versus z", "binding"),
    // R · copy: b.family = Opinion
    Row::new("J3", "as R", "Bind", "record.causes.entering.current.family", &[Some(1)], "Registration versus Opinion", "binding"),
    // A10 · copy: c.acts = [b]
    Row::new("J4", "as A10", "Bind", "record.causes.entering.current.act_references", &[Some(2)], "a at offset 0 versus absent", "binding"),
    // A10 · copy: c.profiles = [PB,PZ]
    Row::new("J5", "as A10", "Bind", "record.causes.entering.current.profile_references", &[Some(2)], "PA at offset 0 versus absent or absent versus PZ at offset 1", "binding"),
    // A9 · b.contextual + note 2; copy: b.contextual note = 1
    Row::new("J6", "as A9", "Bind", "record.causes.entering.current.contextual", &[Some(1)], "note 2 versus 1", "binding"),
    // A10 · copy: c.acts = [b,a,b]
    Row::new("J11", "as A10", "Bind", "record.causes.entering.current.act_references", &[Some(2)], "b repeated at offset 2", "binding"),
    // W1 · copy: e.profiles = [PA,PB,PD]
    Row::new("W2", "as W1", "Bind", "record.causes.entering.current.profile_references", &[Some(0)], "PC at offset 2 versus absent or absent versus PD at offset 2", "binding"),
    // R · copy: order acts = b,a; copy: b.position = 1
    Row::new("W7", "as R", "Bind", "record.causes.entering.current.incidence", &[Some(0)], "(Binary,PB,0) versus absent or absent versus (Binary,PB,1)", "binding"),
    // R · copy: order F = B,A; copy: F B = 1
    Row::new("W8", "as R", "Bind", "record.causes.entering.gross", &[Some(0)], "B 40/37 versus 1", "binding"),
    // R · a.role = (9,Binary); b.author = (2,B)
    Row::new("C1", "M2", "M2", "entering.current.author", &[Some(1)], "(2,B)", "kind"),
    // R · a.role = (9,Binary)
    Row::new("J13", "U2", "U2", "entering.current.incidence.role", &[Some(0)], "(9,Binary) in ((9,Binary),PA,0)", "kind"),
    // R · a.role = (9,Binary); acts + b
    Row::new("C2", "M2", "M2", "entering.current", &[Some(1), Some(2)], "b at 1,2", "duplicate"),
    // R · F A = {10^2470}; F B.vintage = s
    Row::new("C3", "C4", "C4", "entering.gross", &[Some(1)], "t versus s", "vintage"),
    // R · F A = {10^2470}
    Row::new("J14", "U4", "U4", "entering.gross", &[Some(0)], "2471 bytes", "size"),
    // R · F A = {10^2470}; F A.vintage = s
    Row::new("C4", "C4", "C4", "entering.gross", &[Some(0)], "t versus s", "vintage"),
    // R · F A = {10^2470}; anchors - B
    Row::new("C5", "U4", "U4", "entering.gross", &[Some(0)], "2471 bytes", "size"),
    // R · u = {1/(10^1232+1)}; b.position = 1
    Row::new("C9", "C4", "C4", "entering.current.incidence.position", &[Some(1)], "(Binary,PB,1)", "position"),
    // R · u = {1/(10^1232+1)}
    Row::new("C11", "U4", "U4", "present.price", &[None], "–", "size"),
    // R · margin = 3/2; b.position = 1
    Row::new("C10", "C4", "C4", "entering.current.incidence.position", &[Some(1)], "(Binary,PB,1)", "position"),
    // R · F A = 1; F B = {2+1/(10^1232+1)}
    Row::new("S1", "Size", "Size L(B)", "entering.gross", &[Some(1)], "subtract balance", "size"),
    // R · F A = {40/37+1/10^632}; F B = {40/37+1/(10^632+1)}
    Row::new("S2", "Size", "Size L", "entering.gross", &[None], "add gross at B", "size"),
    // R · F A = {80/37+1/10^632}; d = {1/2+1/(10^632+1)}
    Row::new("S3", "OK", "OK", "", &[None], "–", ""),
    // V1 · u = {1+1/10^632}; p = {3/37+3/(37*10^632)}; F A = {80/37+80/(37*10^632)}; d = {1/2+1/(10^632+3)}
    Row::new("S4", "Size", "OK", "entering.gross", &[Some(0)], "multiply benchmark door", "size"),
    // V1 · u = {4*10^1231+1}; p = {3*(4*10^1231+1)/37}; F A = {(4*10^1231+5)/5}; d = 3/37
    Row::new("S5", "Size", "Size H(A)", "entering.gross", &[Some(0)], "divide rate", "size"),
    // R · u = {4*10^1231+2}; p = {3*(4*10^1231+2)/37}; F A = {8*10^1230+1}; F B = {8*10^1230+2}; d = 3/37
    Row::new("S6", "OK", "OK", "", &[None], "–", ""),
    // R · F A = {2+1/(10^1232+1)}; F B = 0
    Row::new("S7", "Size", "Size L(A)", "entering.gross", &[Some(0)], "subtract balance", "size"),
    // R · F A = 0; F B = {2+1/(10^1232+1)}
    Row::new("S8", "as S1", "L(A)", "entering.gross", &[Some(0)], "A: -3/37 ≥ 0", "solvency"),
    // R · u = {37*⌊2^4096/(20*2^1365*(2^1365+1))⌋}; p = {3*⌊2^4096/(20*2^1365*(2^1365+1))⌋};
    // F A = {6*⌊2^4096/(20*2^1365*(2^1365+1))⌋+1/2^1365}; F B = {6*⌊2^4096/(20*2^1365*(2^1365+1))⌋+1/(2^1365+1)};
    // d = 3/37
    Row::new("S9", "OK", "OK", "", &[None], "–", ""),
    // R · F A = 40/37; d = {1-1/(10^1232+1)}
    Row::new("S10", "Size", "OK", "entering.gross", &[Some(0), Some(1)], "add benchmark door", "size"),
    // S1 · K = 1
    Row::new("S11", "Size", "Size L(B)", "entering.gross", &[Some(1)], "subtract balance", "size"),
    // S4 · u′ = {1/(10^1232+1)}
    Row::new("S12", "as S4", "Size N", "controller.next_numeraire", &[None], "–", "size"),
    // R · coordinates + Registration polarity; thresholds + zz ≥
    Row::new("C12", "U3", "U3", "standing_rules.thresholds", &[Some(3)], "zz", "name"),
    // R · coordinates + Registration polarity; present relation = <
    Row::new("C13", "U3", "U3", "present.representation", &[None], "<", "relation"),
    // R · F - A; anchors - B
    Row::new("C14", "C4", "C4", "frame.anchors", &[None], "B", "missing"),
    // R · b.acts = [z]; F + C 0
    Row::new("C15", "C4", "C4", "entering.gross", &[Some(2)], "C", "extra"),
    // R · anchors + C→PC,a; F - A
    Row::new("C16", "C4", "C4", "frame.anchors", &[Some(2)], "C", "extra"),
    // R · anchor B.profile = PA
    Row::new("D47", "C4", "C4", "frame.anchors", &[Some(1)], "b", "anchor"),
    // R · masses - Registration
    Row::new("D48", "C4", "C4", "standing_rules.masses[Registration]", &[None], "0 ≥ 1", "range"),
    // R · b.completion = Incomplete[(1,Binary)]
    Row::new("U11", "M2", "M2", "entering.current.completion", &[Some(1)], "(1,Binary)", "kind"),
    // R · b.completion = Incomplete[(9,Binary)]
    Row::new("U12", "U2", "U2", "entering.current.completion", &[Some(1)], "(9,Binary)", "kind"),
    // R · a.family = (9,Registration); a.source = (2,PA)
    Row::new("U13", "U2", "U2", "entering.current.family", &[Some(0)], "(9,Registration)", "kind"),
    // V3 · acts + d D→PD; acts + e E→PE; anchors + D→PD,d; anchors + E→PE,e; F A = 13/12; F B = 13/12; F C = 13/12;
    // F + D 13/12; F + E 13/12; K = 5; w = 1/12; p = 1/12; d = {(10^1233+3)/12}
    Row::new("S13", "rejects O", "O", "present.policy", &[None], "–", "door"),
    // V3 · rename acts a→b, b→d, c→e; acts + a A→PA; a.acts = [b]; F B = 43/37; F C = 9/37; u = 2; p = recover;
    // K = 5; order acts = e,b,d,a; order anchors = B,C,A; order F = C,A,B
    Row::new("W9", "rejects S(C), O", "S(C)", "present.wall", &[None], "C: 3/74 ≥ 3/37", "safety"),
    // W9 · F C = 5/37
    Row::new("W10", "rejects L(C)", "L(C)", "entering.gross", &[Some(0)], "C: -1/37 ≥ 0", "solvency"),
    // W9 · F A = 160/37; F C = 80/37
    Row::new("W11", "OK", "OK", "", &[None], "–", ""),
    // V3 · rename acts a→m, c→e; acts + a A→PA; a.acts = [m]; a.contextual + note 2; F A = 2; F B = 1/2;
    // F C = 240/703; u = 2; w = 60/703; p = 120/703; d = 1/4; u′ = 3/2; order acts = e,m,b,a; order anchors = B,C,A;
    // order F = B,C,A
    Row::new("W12", "OK", "OK", "", &[None], "–", ""),
    // R · copy: acts + z A→PA
    Row::new("X26", "as R", "Bind", "record.causes.entering.current", &[Some(2)], "absent versus z", "binding"),
    // W12 · copy: order acts = a,b,e,m; copy: a.contextual note = 1
    Row::new("X27", "as W12", "Bind", "record.causes.entering.current.contextual", &[Some(0)], "note 2 versus 1", "binding"),
    // W12 · copy: order acts = a,b,e,m
    Row::new("X28", "as W12", "OK", "", &[None], "–", ""),
    // R · u = {4*10^1231+1}; p = {3*(4*10^1231+1)/37}; F A = {3*(4*10^1231+1)/37}; F B = {(4*10^1231+5)/5}; d = 3/37
    Row::new("S14", "Size", "Size H(B)", "entering.gross", &[Some(1)], "divide rate", "size"),
    // V1 · acts + c A→PA; c.acts = [a]; u = {37/(6*10^1232+1)}; p = {3/(6*10^1232+1)}; F A = {117/(6*10^1232+1)}; d = 3/37
    Row::new("S15", "Size", "Size E(A)", "entering.gross", &[Some(0)], "multiply full", "size"),
    // R · u = 111/4; p = 9/4; F A = {(3375*10^1229+25)/(15*10^1231+7)}; F B = {(3375*10^1229+16)/(15*10^1231+7)}; order F = B,A
    Row::new("S16", "Size", "Size H(A)", "entering.gross", &[Some(1)], "divide emission", "size"),
    // S16 · F A = {(3375*10^1229+17)/(15*10^1231+7)}
    Row::new("S17", "Size", "Size H(A)", "entering.gross", &[Some(1)], "divide rate", "size"),
    // R · record: support = [0,1]
    Row::new("V29", "OK", "OK", "", &[None], "–", ""),
    // R · a.mandatory + polarity 1; a.mandatory + polarity 1
    Row::new("A14", "M2", "M2", "entering.current.mandatory", &[Some(0)], "Registration polarity at offsets 0,1", "duplicate"),
    // R · copy: a.mandatory + polarity 1; copy: a.mandatory + polarity 1
    Row::new("X29", "as R", "Bind", "record.causes.entering.current.mandatory", &[Some(0)], "absent versus Registration polarity V(1)", "binding"),
];

#[rustfmt::skip]
pub(super) const FIELDS: &[(&str,&str,&str,&[Option<u32>])] = &[
    ("I1", "frame.anchors", "record.causes.frame.anchors", &[Some(1)]),
    ("I2", "frame.anchors", "record.causes.frame.anchors", &[Some(1)]),
    ("I3", "frame.anchors", "record.causes.frame.anchors", &[Some(1)]),
    ("I4", "entering.gross", "record.causes.entering.gross", &[Some(1)]),
    ("I5", "entering.gross", "record.causes.entering.gross", &[Some(1)]),
    ("I6", "entering.gross", "record.causes.entering.gross", &[Some(1)]),
    ("I7", "entering.gross", "record.causes.entering.gross", &[Some(1)]),
    ("I8", "entering.current.identity", "record.causes.entering.current", &[Some(1)]),
    ("I9", "entering.current.author", "record.causes.entering.current.author", &[Some(1)]),
    ("I10", "entering.current.family", "record.causes.entering.current.family", &[Some(1)]),
    ("I11", "entering.current.source", "record.causes.entering.current.source", &[Some(1)]),
    ("I12", "entering.current.target", "record.causes.entering.current.target", &[Some(1)]),
    ("I13", "entering.current.incidence.role", "record.causes.entering.current.incidence", &[Some(1)]),
    ("I14", "entering.current.incidence.endpoint", "record.causes.entering.current.incidence", &[Some(1)]),
    ("I15", "entering.current.completion", "record.causes.entering.current.completion", &[Some(1)]),
    ("I16", "entering.current.act_references", "record.causes.entering.current.act_references", &[Some(0)]),
    ("I17", "entering.current.profile_references", "record.causes.entering.current.profile_references", &[Some(0)]),
    ("I18", "entering.current.contextual", "record.causes.entering.current.contextual", &[Some(1)]),
    ("I19", "entering.current.contextual", "record.causes.entering.current.contextual", &[Some(1)]),
    ("I20", "entering.current.contextual", "record.causes.entering.current.contextual", &[Some(1)]),
    ("I21", "entering.current.mandatory", "record.causes.entering.current.mandatory", &[Some(1)]),
    ("I22", "entering.gross", "record.causes.entering.gross", &[Some(1)]),
    ("I23", "entering.current.contextual", "record.causes.entering.current.contextual", &[Some(1)]),
    ("I24", "frame.overrides", "record.causes.frame.overrides", &[Some(0)]),
    ("I25", "entering.prior", "record.causes.entering.prior", &[Some(0), Some(1)]),
    ("I26", "entering.prior_amounts", "record.causes.entering.prior_amounts", &[Some(0), Some(1)]),
    ("I27", "entering.persistent_settlements", "record.causes.entering.persistent_settlements", &[Some(0)]),
    ("I28", "entering.new_settlements", "record.causes.entering.new_settlements", &[Some(0)]),
    ("I29", "entering.current.mandatory", "record.causes.entering.current.mandatory", &[Some(3)]),
    ("I30", "entering.current.mandatory", "record.causes.entering.current.mandatory", &[Some(3)]),
    ("I31", "entering.current.mandatory", "record.causes.entering.current.mandatory", &[Some(3)]),
    ("I32", "entering.current.mandatory", "record.causes.entering.current.mandatory", &[Some(3)]),
];
fn problem(row: &Row, id: &str, part: Part, place: Place, word: &str, witness: Option<&Witness>) {
    let expected = match row.word {
        // The coordinate that is shown decides between the two.
        "missing or extra" if witness.is_some_and(|w| w.within == Some(opinion_evidence::coordinate("Other"))) => "extra",
        "missing or extra" => "missing",
        only => only,
    };
    assert_eq!(word, expected, "{id} reason");
    row.accepts(place);
    assert_eq!(part, row.part());
    if id == "D48" {
        assert_eq!(
            witness.unwrap().shown,
            Shown::Compared(vec![assessment::test(
                None,
                ratio("0", &inputs::t()),
                Relation::GreaterEqual,
                ratio("1", &inputs::t()),
                false
            )])
        );
        return;
    }
    if row.operand == "–" {
        assert!(witness.is_none(), "{id} {witness:?}");
        return;
    }
    let w = witness.unwrap_or_else(|| panic!("{id} expected {}", row.operand));
    if let Some(expected) = operands::inside(id) {
        assert_eq!(w.within, Some(expected));
    }
    if matches!(id, "I29" | "I30" | "I31") {
        opinion_evidence::field(id, row.operand, w);
        return;
    }
    if id.starts_with('I') {
        operands::field(id, row.operand, w);
        return;
    }
    if opinion_evidence::matches(id, w) || operands::compare(id, place, w) {
        return;
    }
    match id {
        "D46" => operands::surplus_leg(w),
        "S1" | "S2" | "S4" | "S5" | "S7" | "S10" | "S11" | "S14" | "S15" | "S16" | "S17" => {
            operands::calculation(id, &w.shown);
        }
        _ => panic!("{id} has no operand expectation for {w:?}"),
    }
}

/// What a fault repeats from its receipt. At an open hull and at a benchmark its origin and its phase are fixed as well.
fn repeats(row: &Row, f: &Fault, r: &Receipt) {
    assert_eq!(
        (f.operation, f.phase, f.spent, f.child_work),
        (r.operation, r.phase, r.usage, r.child_work)
    );
    if write::open(row.id) || matches!(row.id, "S4" | "S10") {
        let origin = if row.word == "size" { Origin::Backend } else { Origin::Input };
        let phase = match f.operation {
            Operation::Evaluate => Phase::Production,
            Operation::Check => Phase::Verification,
        };
        assert_eq!((f.origin, f.phase), (origin, phase), "{}", row.id);
    }
}

fn fault(row: &Row, f: &Fault, r: &Receipt) {
    repeats(row, f, r);
    if row.word != "size" {
        assert_eq!(f.origin, Origin::Input);
    }
    let kind = if matches!(row.eval, "M2" | "C3" | "M4" | "C4") {
        FaultKind::InvalidRequest
    } else {
        FaultKind::Unsupported
    };
    assert_eq!(f.kind, kind);
    problem(row, row.id, row.part(), f.place, f.reason.code(), f.witness.as_deref());
}

fn refusal(row: &Row, c: &Causes, j: &Judgment, r: &Receipt) {
    assert_eq!(
        j.reached,
        row.part(),
        "{} expected {} {}, found {:?}",
        row.id,
        row.check,
        row.word,
        j.conclusion
    );
    let (last, previous) = j.findings.split_last().expect("deciding finding");
    if row.check.starts_with('U') || row.check.starts_with("Size") {
        let Conclusion::NotEstablished { fault: f } = &j.conclusion else {
            panic!("expected unresolved {j:?}")
        };
        assert_eq!(f.kind, FaultKind::Unsupported);
        repeats(row, f, r);
        assert_eq!(f.place, last.place);
        assert_eq!(f.reason.code(), row.word);
        assert_eq!(f.witness, None, "the finding shows it");
        assert_eq!(last.state, FindingState::Unresolved);
    } else {
        assert_eq!(j.conclusion, Conclusion::Invalid);
        let state = if matches!(row.check, "M2" | "M4" | "MT" | "XT") {
            FindingState::Defective
        } else {
            FindingState::Contradicted
        };
        assert_eq!(last.state, state);
    }
    deciding(row, c, last);
    compare_prefix(c, previous, &established(row));
}

fn deciding(row: &Row, c: &Causes, last: &Finding) {
    let detail = match &last.detail {
        Some(Detail::Refusal(w)) => Some(w.as_ref()),
        None => None,
        Some(other) => panic!("{} refuses with {other:?}", row.id),
    };
    let mut before = last.evidence.as_slice();
    if row.check == "CT" {
        assert_eq!(last.reason.map(Reason::code), Some(row.word));
        row.accepts(last.place);
        assert_eq!(detail, None);
        // Both ends are compared. A support that excludes the range is not asked for its rung.
        let attempt = replay::attempt(row.id, write::support(row.id));
        assert_eq!(last.evidence, attempt.evidence[..2], "{}", row.id);
        before = &[];
    } else if row.word == "range" || matches!(row.id, "D37" | "D43") {
        // Check lists the failed comparison as evidence. Only a range has a witness beside it, which names the
        // coordinate (´conv:pnfirst:witness´).
        let (failed, others) = last.evidence.split_last().expect("failed comparison");
        assert_eq!(
            detail.map(|w| &w.shown),
            (row.word == "range" && row.id != "D48").then_some(&Shown::Row)
        );
        let comparison = Witness {
            within: detail.and_then(|w| w.within.clone()),
            shown: Shown::Compared(vec![failed.clone()]),
        };
        problem(
            row,
            row.id,
            last.part,
            last.place,
            last.reason.unwrap().code(),
            Some(&comparison),
        );
        before = others;
    } else {
        problem(row, row.id, last.part, last.place, last.reason.unwrap().code(), detail);
    }
    assert_eq!(last.subject, row.subject(), "{} deciding subject", row.id);
    // Beside its reason the finding keeps what it had decided before (´conv:pnfirst:witness´).
    match row.part() {
        // The comparison with pH decides the emission even if it fails.
        Allocation if row.operand != "divide rate" => {
            let people = amounts::numbers(row.id).people;
            let own = |p: &&amounts::Person| last.subject == Some(inputs::actor(p.who));
            let source = people.iter().find(own).expect("the author");
            let emission = replay::emission(row.id, source, source.passes[1]);
            assert_eq!(before, [emission], "{} keeps", row.id);
        }
        // At a rate nothing of this person is decided yet, and what was decided for others belongs to their own
        // findings. Stops within the attempt and hop precede their comparisons.
        Association | Allocation | Attempts | Equilibrium => assert!(before.is_empty(), "{} {before:?}", row.id),
        // The declarations are compared in one order, so a refusal keeps the beginning of the whole list.
        Declarations => {
            let whole = verdict::declaration_evidence(c);
            assert!(whole.starts_with(before), "{} {before:?}", row.id);
        }
        _ => {
            let holds = |x: &Comparison| matches!(x, Comparison::Tested(t) if t.verdict == Verdict::Pass);
            assert!(before.iter().all(holds), "{} {before:?}", row.id);
        }
    }
}

/// The findings that Check has established before the row stops it.
fn established(row: &Row) -> Vec<Finding> {
    if row.part() <= Declarations {
        let mut findings = replay::opening();
        findings.truncate(usize::from(row.part() == Declarations));
        return findings;
    }
    let base = row.eval.strip_prefix("as ").unwrap_or(row.id);
    let mut findings = match row.check {
        "Size E(A)" => replay::before_stop(base),
        "Size L(B)" | "Size L" | "Size H(A)" | "Size H(B)" => replay::books(row.id),
        "Size N" => recovered(row.id).findings,
        "MT" | "XT" | "CT" | "Size T" => recovered(base).findings,
        _ => recovered("R").findings,
    };
    findings.retain(|f| {
        if f.part != row.part() {
            return f.part < row.part();
        }
        // The total of S2 stops after every person, the balance of B after A.
        match row.check {
            // Keep the established selection before a surplus (´alg:pnwidth:prefix´).
            "XT" => true,
            "Size L" => f.subject.is_some(),
            "Size L(B)" => f.subject == Some(inputs::actor("A")),
            _ => false,
        }
    });
    findings
}

pub(super) fn compare_prefix(c: &Causes, found: &[Finding], expected: &[Finding]) {
    assert_eq!(found.len(), expected.len(), "findings {found:?}");
    for (f, w) in found.iter().zip(expected) {
        // What these two parts compare follows from the causes. Everything else stands in the expected finding.
        match f.part {
            Declarations => verdict::declarations(c, &f.evidence),
            Delivery if w.evidence.is_empty() => verdict::delivery_evidence(c, f.state == FindingState::Established, &f.evidence),
            _ => assert_eq!(f.evidence, w.evidence, "{:?} {:?}", w.part, w.subject),
        }
        let rest = Finding {
            evidence: w.evidence.clone(),
            ..f.clone()
        };
        assert_eq!(rest, *w, "{:?} {:?}", w.part, w.subject);
    }
}

fn compare_check(id: &str, c: &Causes, j: &Judgment) {
    let want = replay::beside(if id == "X28" { "W12" } else { id }, &j.findings);
    assert_eq!(
        j.reached, want.reached,
        "{id} expected {:?}, found {:?}",
        want.reached, j.conclusion
    );
    assert_eq!(j.conclusion, want.conclusion, "{id} conclusion");
    compare_prefix(c, &j.findings, &want.findings);
}

fn compare_answer(id: &str, c: &Causes, result: &Evaluation) {
    assert_eq!(*result, answer(id, c, assessment::assessment(id)), "{id} Evaluate");
}

/// What Evaluate says with this assessment, whose image goes into the record.
pub(super) fn answer(id: &str, c: &Causes, assessment: Assessment) -> Evaluation {
    let a = Box::new(assessment);
    match named(if id == "L17" { "P1" } else { id }).eval {
        "Barrier" => Evaluation::Undelivered {
            assessment: a,
            barrier: replay::barrier(id),
        },
        "Open" => Evaluation::Undelivered {
            assessment: a,
            barrier: replay::undecided(id),
        },
        refused if refused.starts_with("rejects") => Evaluation::Rejected { assessment: a },
        _ => {
            let mut proof = record(c);
            if let Some(s) = write::fresh(id, Operation::Evaluate) {
                proof.attempts[0].support = s;
            }
            if let AfterSolvency::Judged(b) = &a.admission {
                proof.image = b.solution.image.clone();
            }
            Evaluation::Delivered {
                assessment: a,
                schedule: Box::new(assessment::schedule(id)),
                record: Box::new(proof),
            }
        }
    }
}

/// The row of that name in any of the tables.
pub(super) fn named(id: &str) -> &'static Row {
    ROWS.iter()
        .chain(opinions::ROWS)
        .chain(outward::ROWS)
        .chain(write::ROWS)
        .chain(door_books::ROWS)
        .chain(declared::ROWS)
        .chain(declared::MEASURED)
        .chain(whole::ROWS)
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

pub(super) fn caller(row: &Row, c: &Causes, reply: &Reply<Evaluation>) {
    if write::positive(row.id) || wire::anchored(row.id) {
        whole::compare_evaluation(row, c, reply);
        return;
    }
    verdict::receipt(c, &reply.receipt, Operation::Evaluate);
    let expected = if let Some(id) = row.eval.strip_prefix("as ") {
        named(id)
    } else {
        row
    };
    if matches!(expected.eval, "OK" | "Barrier" | "Open") || expected.eval.starts_with("rejects") {
        compare_answer(expected.id, c, &reply.result);
    } else {
        let Evaluation::Stopped {
            fault: f,
            findings: diagnostics,
        } = &reply.result
        else {
            panic!("expected {} {}, got {:?}", expected.eval, expected.word, reply.result)
        };
        fault(expected, f, &reply.receipt);
        assert!(diagnostics.is_empty() || !write::open(expected.id), "{diagnostics:?}");
        for d in diagnostics {
            assert!(d.part <= expected.part() && d.part != Part::Opening);
        }
    }
}

pub(super) fn replay_one(row: &Row, c: &Causes, reply: &Reply<Judgment>) {
    verdict::receipt(c, &reply.receipt, Operation::Check);
    if row.check == "OK" || row.fails() {
        compare_check(if row.id == "L17" { "P1" } else { row.id }, c, &reply.result);
    } else {
        refusal(row, c, &reply.result, &reply.receipt);
    }
}

pub(super) fn pair_row(runs: &mut Runs, row: &Row, c: &Causes, r: &Record) {
    let id = row.id;
    let room = write_limits::room(id, Operation::Check);
    runs.row(&format!("{id} Check"), || replay_one(row, c, &check::run(c, r, room)));
    if row.eval == "–" {
        return;
    }
    // At an open hull such a row changes only the record. The same causes would cost every gain once more.
    if let Some(same) = row.eval.strip_prefix("as ")
        && write::open(id)
    {
        runs.row(&format!("{id} causes"), || assert_eq!(*c, input(same).0));
        return;
    }
    let e = evaluate::run(c, write_limits::room(id, Operation::Evaluate));
    runs.row(&format!("{id} Evaluate"), || caller(row, c, &e));
    // An equal record would only repeat the run above.
    if let Evaluation::Delivered { record: out, .. } = &e.result
        && !write::open(id)
        && **out != *r
    {
        runs.row(&format!("{id} Check handoff"), || {
            let reply = check::run(c, out, room);
            verdict::receipt(c, &reply.receipt, Operation::Check);
            let delivered = row.eval.strip_prefix("as ").unwrap_or(id);
            let handoff = if matches!(delivered, "V26" | "V29") { "R" } else { delivered };
            let want = recovered(handoff);
            assert_eq!(reply.result.reached, want.reached);
            assert_eq!(reply.result.conclusion, want.conclusion);
            compare_prefix(c, &reply.result.findings, &want.findings);
        });
    }
}

/// Makes both calls for each row and compares them with it. A row that fails does not hide the next one.
pub(super) fn every(rows: &[Row]) {
    let mut runs = Runs::default();
    for row in rows {
        runs.row(row.id, || {
            let (c, r) = input(row.id);
            let mut calls = Runs::default();
            pair_row(&mut calls, row, &c, &r);
            calls.finish();
        });
    }
    runs.finish();
}

/// Claim: Both calls bind the supplied acts before recovering the books.
/// Evidence: Separate caller, record and handoff answers (´tab:pnfirst:controls´).
/// ´test:unit:registrations´
#[test]
fn registrations() {
    every(ROWS);
}
fn variants(i: usize) -> &'static [(&'static str, &'static str, &'static str)] {
    match i {
        22 | 23 | 32 => &[
            ("quantity", "C4", "quantity"),
            ("use", "C4", "use"),
            ("vintage", "C4", "vintage"),
            ("spelling", "M4", "spelling"),
            ("size", "U4", "size"),
            ("copy quantity", "Bind", "binding"),
            ("copy use", "Bind", "binding"),
            ("copy vintage", "Bind", "binding"),
            ("copy number", "Bind", "binding"),
        ],
        25..=28 => &[
            ("wrong", "M2", "kind"),
            ("unknown", "U2", "kind"),
            ("duplicate", "M2", "duplicate"),
            ("copy", "Bind", "binding"),
        ],
        24 => &[
            ("wrong", "U3", "form"),
            ("unknown", "U3", "form"),
            ("duplicate", "U3", "form"),
            ("copy", "Bind", "binding"),
        ],
        21 => &[("wrong", "M2", "kind"), ("unknown", "U2", "kind")],
        _ => &[
            ("wrong", "M2", "kind"),
            ("unknown", "U2", "kind"),
            ("copy", "Bind", "binding"),
        ],
    }
}

/// Claim: Each leaf is inspected on its own projection.
/// Evidence: Change kind and operand independently (´conv:pnfirst:places´).
/// ´test:unit:registration-fields´
#[test]
fn registration_fields() {
    let mut runs = Runs::default();
    for (index, &(id, field, copy, offsets)) in FIELDS.iter().enumerate() {
        let i = index + 1;
        field_variants(&mut runs, i, id, field, copy, offsets);
    }
    runs.finish();
}

type Change<T> = (&'static str, &'static str, fn(&mut T));

fn judged(a: &mut Assessment) -> &mut Admission {
    let AfterSolvency::Judged(admission) = &mut a.admission else {
        panic!("no solvency")
    };
    admission
}

const DISPLAYS: &[Change<Assessment>] = &[
    ("Y1", "R", |a| {
        let (first, second) = a.ledger.authors.split_at_mut(1);
        std::mem::swap(&mut first[0].columns, &mut second[0].columns);
    }),
    ("Y2", "R", |a| {
        let (first, second) = a.ledger.acts.split_at_mut(1);
        std::mem::swap(&mut first[0].author, &mut second[0].author);
    }),
    ("Y3", "R", |a| {
        let (first, second) = judged(a).solution.standing.split_at_mut(1);
        std::mem::swap(&mut first[0].reduced, &mut second[0].reduced);
        std::mem::swap(&mut first[0].full, &mut second[0].full);
    }),
    ("Y4", "R", |a| {
        let (first, second) = judged(a).stamps.split_at_mut(1);
        std::mem::swap(&mut first[0].reduced, &mut second[0].reduced);
    }),
    ("Y7", "R", |a| judged(a).stamp_sum = assessment::point("2")),
    ("Y8", "V3", |a| {
        a.ledger.authors[0].columns.new_count.number = fraction("0");
        a.ledger.authors[2].columns.new_count.number = fraction("2");
    }),
    ("Y9", "V6", |a| {
        let (first, second) = judged(a).thresholds.split_at_mut(1);
        std::mem::swap(&mut first[0].door, &mut second[0].door);
    }),
    ("Y10", "V20", |a| {
        judged(a).solution.standing[0].full = exact(assessment::amount(&key(7, "U"), "77"));
    }),
    ("Y11", "R", |a| {
        judged(a).solution.standing[0].reduced = Support::Range(Box::new(RangeSupport {
            quantity: Quantity::Ratio,
            boundary: inputs::t(),
            vintage: inputs::t(),
            lower: fraction("77/37"),
            upper: fraction("77/37"),
        }));
    }),
    ("H11 coordinates", "H11", |a| {
        judged(a).solution.cells[2].coordinates.swap(0, 1);
    }),
    ("Q1 recipient", "Q1", |a| {
        judged(a).solution.cells[2].recipient = inputs::actor("A");
    }),
];

const FINDINGS: &[Change<Judgment>] = &[
    ("Y5", "R", |j| {
        let (first, second) = j.findings[2..4].split_at_mut(1);
        std::mem::swap(&mut first[0].evidence, &mut second[0].evidence);
    }),
    ("Y6", "R", |j| j.findings.swap(14, 15)),
    ("H11 recipient", "H11", |j| {
        let Some(Detail::Allocation { cells, .. }) = &mut j.findings[5].detail else {
            panic!("no cells of A")
        };
        cells[1].recipient = inputs::actor("B");
    }),
    // Changing the upper end for C leaves the width of B and the schedule intact. Check must still bind the hull of C.
    ("Q12 hull", "Q12", |j| {
        let Some(Detail::Allocation { hull, .. }) = &mut j.findings[8].detail else {
            panic!("no hull of C")
        };
        hull.upper = assessment::q("3/2");
    }),
];

/// Claim: The comparison of every row notices a display that was changed after the call.
/// Evidence: Take the answers of both calls, change one field of each, and compare once more (´cex:pncase:wall´).
/// ´test:unit:answer-comparisons´
#[test]
fn answer_comparisons() {
    let mut runs = Runs::default();
    for &(name, id, change) in DISPLAYS {
        runs.row(name, || {
            let c = input(id).0;
            let mut shown = evaluate::run(&c, AMPLE).result;
            compare_answer(id, &c, &shown);
            let Evaluation::Delivered { assessment: a, .. } = &mut shown else {
                panic!("no delivery")
            };
            change(a);
            assert!(
                std::panic::catch_unwind(|| compare_answer(id, &c, &shown)).is_err(),
                "not noticed"
            );
        });
    }
    for &(name, id, change) in FINDINGS {
        runs.row(name, || {
            let (c, r) = input(id);
            let mut found = check::run(&c, &r, AMPLE);
            replay_one(named(id), &c, &found);
            change(&mut found.result);
            assert!(
                std::panic::catch_unwind(|| replay_one(named(id), &c, &found)).is_err(),
                "not noticed"
            );
        });
    }
    runs.finish();
}

/// Claim: Each named fixture can be examined separately.
/// Evidence: The same comparison is used with the same base and both calls (´tab:pnfirst:controls´).
#[test]
/// ´test:unit:one-registration´
#[ignore = "set PN_CASE to a registration name"]
fn one_registration() {
    let name = std::env::var("PN_CASE").unwrap();
    if let Some((i, &(id, field, copy, offsets))) = FIELDS.iter().enumerate().find(|(_, x)| x.0 == name) {
        let mut runs = Runs::default();
        field_variants(&mut runs, i + 1, id, field, copy, offsets);
        runs.finish();
        return;
    }
    let row = named(&name);
    let (c, r) = input(row.id);
    let mut runs = Runs::default();
    pair_row(&mut runs, row, &c, &r);
    runs.finish();
}

fn field_variants(
    runs: &mut Runs,
    i: usize,
    id: &'static str,
    field: &'static str,
    copy: &'static str,
    offsets: &'static [Option<u32>],
) {
    for &(mode, class, word) in variants(i) {
        runs.row(&format!("{id} {mode}"), || {
            let (c, r) = inputs::indexed(i, mode);
            let mut both = Runs::default();
            let eval = if class == "Bind" {
                match i {
                    16 | 17 => "as W1",
                    29..=32 => "as H11",
                    _ => "as R",
                }
            } else {
                class
            };
            let want = Row::new(
                id,
                eval,
                class,
                match (i, mode) {
                    (25, "wrong" | "unknown") => "entering.prior.identity",
                    (26, "wrong" | "unknown") => "entering.prior_amounts.actor",
                    _ if class == "Bind" => copy,
                    (27, _) => "entering.persistent_settlements.accept",
                    (28, _) => "entering.new_settlements.accept",
                    _ => field,
                },
                if matches!(i, 27 | 28) && mode == "duplicate" {
                    &[Some(0), Some(1)]
                } else {
                    offsets
                },
                mode,
                word,
            );
            pair_row(&mut both, &want, &c, &r);
            both.finish();
        });
    }
}
