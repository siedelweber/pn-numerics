//! Independent epochs and association controls (´tab:pnsecond:ask´), (´tab:pnsecond:order´).
use super::*;
use crate::epoch::reason::Reason;
const ROOM: u64 = 1 << 62;
pub(super) const AMPLE: Limits = Limits {
    read: ROOM,
    storage: ROOM,
    work: ROOM,
};

use Operand::{Key as K, Value as V};
use Operation::{Check, Evaluate};
use Relation::{Greater, GreaterEqual, LessEqual};
use Shown::{Both, One, Row};
use assessment::{q, test};
use fence::opened;
use inputs::{act, actor, anchor, gross, leg, name, note, profile, registration, s, t};

fn time_key() -> Key {
    key(0, "y")
}
pub(super) fn old() -> Key {
    key(0, "t")
}

pub(super) fn prior(who: &str, g: &str, d: &str) -> PriorAmounts {
    PriorAmounts {
        actor: actor(who),
        gross: gross(who, g).amount,
        debit: gross(who, d).amount,
    }
}

pub(super) fn example(id: &str) -> Causes {
    let mut c = base();
    let (past, now) = match id {
        "Start" => ("", "abc"),
        "Solo" => ("", "b"),
        "Early" => ("", "bc"),
        "Late" => ("bc", "a"),
        "Third" => ("abcd", "e"),
        "Rest" => ("b", ""),
        "Trio" => ("hbgk", "af"),
        "Quiet" | "Owing" | "Eighth" => ("abc", ""),
        _ => ("abc", "d"),
    };

    let wall = if matches!(id, "Start" | "Solo" | "Early" | "Late" | "Rest" | "Third") {
        "3/37"
    } else {
        "33/370"
    };
    sound::set_price(&mut c, wall);
    if id == "Scaled" {
        c.present.numeraire.number = fraction("2");
        supplied(&mut c).number = fraction("33/185");
    }
    if matches!(id, "Early" | "Late") {
        c.present.policy.number = fraction("2/5");
    }
    if id == "Eighth" {
        c.standing_rules.rungs.insert(1, q("1/8"));
    }
    for letter in format!("{past}{now}").chars() {
        let n = &letter.to_string();
        let mut a = match letter {
            'a' | 'e' => registration(n, "A", "PA"),
            'b' => registration(n, "B", "PB"),
            'k' => registration(n, "C", "PC"),
            _ => {
                let (writer, target, x) = match letter {
                    'f' => ("C", "A", "-1"),
                    'h' => ("C", "A", "1/2"),
                    'd' => ("B", "A", "-1"),
                    _ => ("B", "A", "1"),
                };
                opinion_inputs::opinion(&mut c, n, writer, &format!("P{target}"), x, x);
                let mut a = c.entering.current.pop().unwrap();
                a.act_references.clear();
                a.profile_references.clear();
                a
            }
        };
        if letter == 'e' {
            a.act_references.push(act("a"));
        }
        if past.contains(letter) {
            let at = if id == "Third" && letter != 'd' { key(0, "u") } else { old() };
            a.completion = Completion::Complete(if id == "LateFinish" && letter == 'c' {
                t()
            } else {
                at.clone()
            });
            for v in &mut a.mandatory {
                v.value.vintage = at.clone();
            }
            c.entering.prior.push(a);
        } else {
            c.entering.current.push(a);
        }
    }
    complete(id, c, past)
}

fn complete(id: &str, mut causes: Causes, past: &str) -> Causes {
    let amount_b = match id {
        "Rest" | "Solo" => "40/37",
        "Fall" => "799/370",
        "Between" => "93/185",
        "Scaled" => "474/185",
        _ => "80/37",
    };
    let amount_a = match id {
        "Third" => "43/37",
        "Short" | "Owing" => "29/370",
        _ => "3/37",
    };
    if id == "Trio" {
        causes.frame.anchors = vec![anchor("B", "PB", "b"), anchor("C", "PC", "k"), anchor("A", "PA", "a")];
        causes.entering.gross = vec![gross("C", "759/370"), gross("A", "329/370"), gross("B", "6/37")];
        causes.entering.prior_amounts = vec![prior("B", "6/37", "6/37"), prior("C", "70/37", "6/37")];
        return causes;
    }
    if !matches!(id, "Rest" | "Solo" | "Early") {
        causes.frame.anchors.push(anchor("A", "PA", "a"));
        causes.entering.gross.push(gross("A", amount_a));
    }
    causes.frame.anchors.push(anchor("B", "PB", "b"));
    causes.entering.gross.push(gross("B", amount_b));
    if past.contains('b') {
        let (funded, charged) = match id {
            "Rest" => ("40/37", "3/37"),
            "Third" => ("80/37", "93/370"),
            _ => ("80/37", "6/37"),
        };
        causes.entering.prior_amounts.push(prior("B", funded, charged));
    }
    if past.contains('a') {
        causes.entering.prior_amounts.push(prior("A", "3/37", "3/37"));
    }
    causes
}

pub(super) fn pair(c: &Causes, r: &Record, copy: bool) -> (Option<Fault>, Vec<Finding>, Result<(), Conclusion>) {
    let mut a = opened(Evaluate, ROOM, ROOM);
    let made = if copy {
        None
    } else {
        evaluate::request::settings(&mut a, c).err()
    };
    let (findings, end) = check::probe::settings(opened(Check, ROOM, ROOM), c, r).result;
    (made, findings, end)
}

pub(super) fn success(c: &Causes, r: &Record, copy: bool) {
    let mut want = replay::opening();
    want[1].evidence = verdict::declaration_evidence(c);
    assert_eq!(pair(c, r, copy), (None, want, Ok(())));
}

const P: &str = "entering.prior_amounts";
const G: &str = "entering.prior_amounts.gross";
const D: &str = "entering.prior_amounts.debit";
const ROOT: &str = "frame.anchors";
const F: &str = "entering.gross";
const OLD: &str = "entering.prior";
const NEW: &str = "entering.current";
const SIGN: &str = "entering.prior.mandatory";
const NOTE: &str = "entering.prior.contextual";
const DONE: &str = "entering.prior.completion";
const LEGS: &str = "entering.prior.incidence";

type Stop = (&'static str, Option<u32>, &'static str, Shown);

// The inner row that the sheet names beside a field. Only these fields have one.
fn location(field: &str, id: &str, copy: bool) -> Option<ActField> {
    let reference = |offset, key| Some(ActField::Reference { offset, key });
    match field.rsplit_once("entering.").map_or(field, |(_, tail)| tail) {
        "prior.mandatory" | "current.mandatory" | "prior.contextual" => Some(opinion_evidence::coordinate(match id {
            "NewNote" | "NewNoteNext" | "OldNote" | "NoteDate" => "note",
            "NewReaction" | "OldAsNew" | "NoSign" => "reaction",
            _ => "polarity",
        })),
        "prior.act_references" | "current.act_references" => reference(0, act(if copy { "a" } else { "z" })),
        "prior.profile_references" => reference(u32::from(id == "ProfileTwice"), profile("PA")),
        tail if tail.starts_with("prior.incidence") => Some(ActField::Leg(match id {
            "Role" => Incidence {
                role: key(6, "T"),
                ..leg("PA", 0)
            },
            "Endpoint" => leg("PB", 0),
            "TwoLegs" | "Position" => leg("PA", 1),
            _ => leg("PA", 0),
        })),
        _ => None,
    }
}

// A difference of the copy stands at the same field behind `record.causes.` (´conv:pnfirst:prefix´).
fn stands(at: Place, copy: bool, field: &str, rows: &[Option<u32>]) {
    let found = if copy {
        (at.projection, at.field.strip_prefix("record.causes.").unwrap_or_default())
    } else {
        (at.projection, at.field)
    };
    let projection = if copy { Projection::Record } else { Projection::Causes };
    assert_eq!(found, (projection, field));
    assert!(rows.contains(&at.row), "{at:?} expected {rows:?}");
}

fn verify(id: &str, c: &Causes, r: &Record, (field, row, reason, shown): Stop) {
    let copy = reason == "binding";
    let (made, findings, end) = pair(c, r, copy);
    let early = matches!(reason, "duplicate" | "kind" | "name" | "form" | "binding") || (field == SIGN && reason == "missing");
    let unresolved = matches!(reason, "size" | "name" | "form") || id == "Unknown";
    let (state, kind) = if unresolved {
        (FindingState::Unresolved, FaultKind::Unsupported)
    } else if matches!(reason, "duplicate" | "spelling" | "kind") {
        (FindingState::Defective, FaultKind::InvalidRequest)
    } else {
        (FindingState::Contradicted, FaultKind::InvalidRequest)
    };
    let origin = if reason == "size" { Origin::Backend } else { Origin::Input };
    let part = if early { Part::Association } else { Part::Declarations };
    let rows = match id {
        "OwnListFirst" => vec![row, Some(3)],
        "PastTwice" | "RowTwice" => vec![row, Some(2)],
        _ => vec![row],
    };
    let witness = Witness {
        within: location(field, id, copy),
        shown,
    };

    let (last, before) = findings.split_last().unwrap();
    assert_eq!(before, &replay::opening()[..usize::from(!early)]);
    stands(last.place, copy, field, &rows);
    assert_eq!(
        (last.part, last.reason.map(Reason::code), last.state),
        (part, Some(reason), state)
    );
    assert_eq!(last.subject, None);
    // How many of the ten comparisons have passed by then. The tenth is the error limit, behind the bindings.
    let passed = match reason {
        "positive" if row == Some(0) => 5,
        "positive" => 3,
        "order" => 4,
        "range" | "anchor" | "boundary" | "target" | "endpoint" | "position" | "source" => 9,
        _ if field == LEGS && !copy => 9,
        _ => 0,
    };
    let mut evidence = verdict::declaration_evidence(&example("Return"));
    evidence.truncate(passed);
    if let Shown::Compared(failed) = &witness.shown {
        evidence.extend_from_slice(failed);
    }
    assert_eq!(last.evidence, evidence);

    if let Some(f) = made {
        stands(f.place, false, field, &rows);
        assert_eq!(
            (f.operation, f.kind, f.origin, f.reason.code()),
            (Evaluate, kind, origin, reason)
        );
        assert_eq!(f.witness.as_deref(), Some(&witness));
    } else {
        assert!(copy);
    }
    if unresolved {
        let Err(Conclusion::NotEstablished { fault: f }) = end else {
            panic!("{end:?}")
        };
        assert_eq!(
            (f.kind, f.origin, f.place, f.reason.code(), f.witness),
            (kind, origin, last.place, reason, None)
        );
    } else {
        assert_eq!(end, Err(Conclusion::Invalid));
    }
    // In Check the comparison stands in the evidence, so beside a range the witness names the coordinate alone.
    let shown = match reason {
        "positive" | "order" => vec![],
        "range" => vec![Witness { shown: Row, ..witness }],
        // The guide leaves open which side of a leg that differs is named first.
        _ if id == "Leg" => vec![
            witness,
            Witness {
                within: Some(ActField::Leg(leg("PA", 1))),
                shown: Both {
                    expected: None,
                    actual: Some(Operand::Position(1)),
                },
            },
        ],
        _ => vec![witness],
    };
    match &last.detail {
        None => assert_eq!(shown, []),
        Some(Detail::Refusal(w)) => assert!(shown.contains(w), "{w:?}"),
        other => panic!("{other:?}"),
    }
}

#[rustfmt::skip]
fn edit(id:&str,input:&mut Causes)->Stop{
    let anchors=&mut input.frame.anchors;
    let entry=&mut input.entering;
    let prior_funds=&mut entry.prior_amounts;
    let prior=&mut entry.prior;
    let current=&mut entry.current;
    let funds=&mut entry.gross;
    let zero=||fraction("0");
    let keys=|key_a,right| operands::both(K(key_a),K(right));
    let use_old=||keys(t(),old());
    let key_a=||One(K(actor("A")));
    let other=||One(K(actor("C")));
    let fresh=||anchor("C","PC","a");
    let pa=||profile("PA");
    let nil=||gross("A","0").amount;
    let positive=|who|Shown::Compared(vec![test(Some(actor(who)),nil(),Greater,nil(),false)]);
    let opinion=|x:Key|One(K(x));
    let add_note=|acts:&mut Vec<Act>,at|{let mut value=note("note","2");value.value.vintage=at; acts[2].contextual.push(value);};
    let across=|acts:&mut Vec<Act>|acts[0].identity=act("c");
    let absent=||One(K(act("z")));
    let incomplete=||Completion::Incomplete(vec![key(6,"Binary")]);
    let row=Some(1);
    let at=Some(2);
    let first=Some(0);
    match id{
        "Across"|"TwiceFirst"|"KindWaits"=>{across(current);if id=="TwiceFirst"{prior_funds[1].debit.number=zero();}
            if id=="KindWaits"{prior_funds[1].actor.tag=9;} (NEW,first,"duplicate",Shown::Positions(2,0))}
        "NoPast"|"PastFirst"=>{prior_funds.pop();if id=="PastFirst"{anchors.remove(0);} (P,None,"missing",key_a())}
        "NewPast"=>{prior_funds.push(self::prior("A","0","0"));(P,row,"extra",key_a())}
        "NoRoot"=>{anchors.remove(0);(ROOT,None,"missing",key_a())}
        "SpareRoot"|"AnchorsFirst"=>{anchors.push(fresh());if id=="AnchorsFirst"{funds.remove(0);} (ROOT,at,"extra",other())}
        "WrongRoot"=>{anchors[0].registration=act("b");(ROOT,first,"anchor",One(K(act("b"))))}
        "NoFunds"|"FundsFirst"=>{funds.remove(0);if id=="FundsFirst"{current[0].act_references.push(act("z"));}(F,None,"missing",key_a())}
        "SpareFunds"=>{funds.push(gross("C","0"));(F,at,"extra",other())}
        "ZeroDebit"|"DebitFirst"=>{prior_funds[1].debit.number=zero();if id=="DebitFirst"{prior_funds[1].gross.number=fraction("-1/370");}(D,row,"positive",positive("A"))}
        "LowGross"|"PersonFirst"|"BeforeSettings"=>{prior_funds[1].gross.number=zero();if id=="PersonFirst"{prior_funds[0].debit.number=zero();}
            if id=="BeforeSettings"{input.standing_rules.rungs[0]=q("2");}(G,row,"order",Shown::Compared(vec![test(Some(actor("A")),nil(),GreaterEqual,gross("A","3/37").amount,false)]))}
        "PastKind"=>{prior_funds[1].actor=pa();("entering.prior_amounts.actor",row,"kind",One(K(pa())))}
        "PastTwice"=>{prior_funds.push(prior_funds[1].clone());(P,row,"duplicate",Shown::Positions(1,2))}
        "PastText"=>{prior_funds[1].debit.number=fraction("01");(D,row,"spelling",One(Operand::Number(fraction("01"))))}
        "PastUnit"=>{prior_funds[1].debit.quantity=Quantity::Amount(name("Z"));(D,row,"unit",keys(name("U"),name("Z")))}
        "PastRatio"=>{prior_funds[1].gross.quantity=Quantity::Ratio;(G,row,"quantity",operands::both(Operand::Quantity(Quantity::Amount(name("U"))),Operand::Quantity(Quantity::Ratio)))}
        "NewSign"|"NewReaction"=>{let slot=usize::from(id=="NewReaction");let date=if slot==0{t()}else{s()};prior[2].mandatory[slot].value.vintage=date.clone();(SIGN,at,"vintage",opinion(date))}
        "NewNote"|"NewNoteNext"=>{let date=if id=="NewNote"{t()}else{s()};add_note(prior,date.clone());(NOTE,at,"vintage",opinion(date))}
        "OldUse"=>{prior[2].mandatory[0].value.boundary=old();(SIGN,at,"use",use_old())}
        "OldNote"=>{add_note(prior,old());prior[2].contextual[0].value.boundary=old();(NOTE,at,"use",use_old())}
        "OldTotal"|"SizeWaits"|"TotalsFirst"=>{prior_funds[1].debit.vintage=old();if id=="SizeWaits"{prior_funds[1].gross.number=fraction(&base::power(4096));}
            if id=="TotalsFirst"{prior[2].mandatory[0].value.vintage=t();}(D,row,"vintage",use_old())}
        "DebitUse"=>{prior_funds[0].debit.boundary=old();(D,first,"use",use_old())}
        "GrossDate"=>{prior_funds[1].gross.vintage=old();(G,row,"vintage",use_old())}
        "GrossUse"|"ValuesFirst"=>{prior_funds[0].gross.boundary=old();if id=="ValuesFirst"{prior_funds.pop();}(G,first,"use",use_old())}
        "OldFunds"=>{funds[0].amount.vintage=old();(F,first,"vintage",use_old())}
        "OldWall"=>{input.present.wall.vintage=old();("present.wall",None,"vintage",use_old())}
        "OldPolicy"=>{input.present.policy.vintage=old();("present.policy",None,"vintage",use_old())}
        "OldAsNew"=>{current[0].mandatory[1].value.vintage=old();("entering.current.mandatory",first,"vintage",use_old())}
        "NewLate"=>{current[0].completion=Completion::Complete(old());("entering.current.completion",first,"boundary",use_old())}
        "TooLate"=>{prior[2].completion=Completion::Complete(s());(DONE,at,"boundary",One(K(s())))}
        "Name"=>{prior[2].family=name("j");("entering.prior.family",at,"name",One(K(name("j"))))}
        "Role"=>{prior[2].incidence[0].role=key(6,"T");("entering.prior.incidence.role",at,"name",Row)}
        "Unfinished"=>{prior[0].completion=incomplete();(DONE,first,"form",One(Operand::Completion(incomplete())))}
        "SignTwice"=>{let x=&mut prior[2].mandatory;x.push(x[0].clone());(SIGN,at,"duplicate",Shown::Positions(0,2))}
        "ProfileTwice"=>{prior[2].profile_references=vec![pa(),pa()];("entering.prior.profile_references",at,"duplicate",Shown::Positions(0,1))}
        "NoSign"=>{prior[2].mandatory.pop();(SIGN,at,"missing",Row)}
        "Outside"=>{let dated=|n|Value{vintage:old(),..q(n)};prior[2].mandatory[0].value.number=fraction("2");(SIGN,at,"range",Shown::Compared(vec![test(None,dated("2"),LessEqual,dated("1"),false)]))}
        "NoLeg"=>{prior[2].incidence.clear();(LEGS,at,"missing",Row)}
        "TwoLegs"=>{prior[2].incidence.push(leg("PA",1));(LEGS,at,"extra",Row)}
        "Endpoint"=>{prior[2].incidence[0].endpoint=profile("PB");("entering.prior.incidence.endpoint",at,"endpoint",One(K(pa())))}
        "Position"=>{prior[2].incidence[0].position=1;("entering.prior.incidence.position",at,"position",Row)}
        "OtherProfile"=>{let mut key_a=registration("i","A","PB");key_a.completion=Completion::Complete(old());prior.push(key_a);("entering.prior.target",Some(3),"target",keys(pa(),profile("PB")))}
        "NoLink"=>{prior[2].act_references.push(act("z"));("entering.prior.act_references",at,"missing",Row)}
        "NoNewLink"=>{current[0].act_references.push(act("z"));("entering.current.act_references",first,"missing",Row)}
        "Unknown"=>{prior_funds[1].actor.tag=9;("entering.prior_amounts.actor",row,"kind",One(K(key(9,"A"))))}
        "OwnListFirst"=>{across(current);prior.push(prior[1].clone());(OLD,row,"duplicate",Shown::Positions(1,3))}
        "FormFirst"=>{prior[2].mandatory.pop();current[0].completion=incomplete();("entering.current.completion",first,"form",One(Operand::Completion(incomplete())))}
        "OldFirst"=>{prior[2].source=actor("A");current[0].source=actor("A");("entering.prior.source",at,"source",keys(actor("B"),actor("A")))}
        "GrossFirst"=>{prior_funds[1].debit.vintage=old();prior_funds[1].gross.boundary=old();(G,row,"use",use_old())}
        "Big"=>{let value=base::power(4096);prior_funds[1].gross.number=fraction(&value);(G,row,"size",One(Operand::Number(fraction(&value))))}
        "RootsFirst"=>{prior_funds.pop();anchors[0].registration=act("z");(ROOT,first,"missing",absent())}
        "LeastMissing"=>{*prior_funds=vec![self::prior("C","3/37","3/37")];(P,None,"missing",key_a())}
        "LeastAnchor"=>{*anchors=vec![fresh()];(ROOT,None,"missing",key_a())}
        "LeastFunds"|"LeastNew"=>{*funds=vec![gross("C","3/37")];(F,None,"missing",key_a())}
        "LeastSurplus"=>{for who in ["E","C"]{prior_funds.push(self::prior(who,"3/37","3/37"));}(P,Some(3),"extra",other())}
        "BeforeFunds"=>{prior_funds[0].debit.number=zero();funds[0].amount.number=fraction("-1/370");(D,first,"positive",positive("B"))}
        _=>panic!("{id}")
    }
}

/// Claim: An earlier list changes both the participants and the tests of dates (´tab:pnsecond:tests´).
/// Evidence: Each edit removes a required row, changes a field or puts a later failure in front.
/// ´claim:pnsecond:history-orders´
/// ´test:unit:history-orders´
#[test]
fn history_orders() {
    let mut runs = Runs::default();
    // One string for each table of the sheet, the line of a row that has several under a name of its own.
    let people = "Across NoPast NewPast NoRoot SpareRoot WrongRoot NoFunds SpareFunds ZeroDebit LowGross PastKind PastTwice \
        PastText PastUnit PastRatio";
    let dates = "NewSign NewReaction NewNote NewNoteNext OldUse OldNote OldTotal DebitUse GrossDate GrossUse OldFunds OldWall \
        OldPolicy OldAsNew NewLate TooLate";
    let acts = "Name Role Unfinished SignTwice ProfileTwice NoSign Outside NoLeg TwoLegs Endpoint Position OtherProfile NoLink \
        NoNewLink";
    let first = "TwiceFirst KindWaits Unknown OwnListFirst FormFirst OldFirst GrossFirst TotalsFirst SizeWaits Big ValuesFirst \
        RootsFirst PastFirst AnchorsFirst FundsFirst LeastMissing LeastAnchor LeastFunds LeastNew LeastSurplus DebitFirst \
        PersonFirst BeforeFunds BeforeSettings";
    for id in [people, dates, acts, first].into_iter().flat_map(str::split_whitespace) {
        runs.row(id, || {
            let mut c = example(match id {
                "OldWall" => "Rest",
                "NewPast" | "LeastNew" => "Late",
                _ => "Return",
            });
            let want = edit(id, &mut c);
            verify(id, &c, &record(&c), want);
        });
    }
    for (id, edit) in [("LinkBack", 0), ("LinkForward", 1), ("TwoDays", 2)] {
        runs.row(id, || {
            let mut c = example("Return");
            match edit {
                0 => c.entering.current[0].act_references.push(act("b")),
                1 => c.entering.prior[2].act_references.push(act("d")),
                _ => c.entering.prior[2].mandatory[0].value.vintage = time_key(),
            }
            success(&c, &record(&c), false);
        });
    }
    runs.finish();
}

#[rustfmt::skip]
fn copy_change(id:&str,input:&mut Causes)->Stop{
    let entry=&mut input.entering;
    let prior=&mut entry.prior;
    let prior_funds=&mut entry.prior_amounts;
    let (second,third)=(Some(1),Some(2));
    let absent=|k|Both{expected:Some(K(k)),actual:None};
    let added=|k|Both{expected:None,actual:Some(K(k))};
    let date=|number:Value|{let mut other=number.clone();other.vintage=old();operands::both(V(number),V(other))};
    let mut sign=q("1");sign.vintage=old();
    let mut note_before=q("2");note_before.vintage=old();
    let debit=||gross("A","3/37").amount;
    let (field,pos,shown)=match id{
        "Finish"=>{prior[2].completion=Completion::Complete(t());("entering.prior.completion",third,operands::both(Operand::Completion(Completion::Complete(old())),Operand::Completion(Completion::Complete(t()))))}
        "SignDate"=>{prior[2].mandatory[0].value.vintage=t();(SIGN,third,operands::both(V(sign),V(q("1"))))}
        "SignUse"=>{prior.reverse();prior[0].mandatory[0].value.boundary=old();(SIGN,Some(0),operands::both(V(sign),V(ratio("1",&old()))))}
        "NoteDate"=>{prior[2].contextual[0].value.vintage=time_key();let mut number=q("2");number.vintage=time_key();(NOTE,third,operands::both(V(note_before),V(number)))}
        "Link"=>{prior[2].act_references.clear();("entering.prior.act_references",third,absent(act("a")))}
        "ProfileLink"=>{prior[2].profile_references.clear();("entering.prior.profile_references",third,absent(profile("PA")))}
        "Leg"=>{prior[2].incidence[0].position=1;(LEGS,third,Both{expected:Some(Operand::Position(0)),actual:None})}
        "PolicyDate"=>{input.present.policy.vintage=old();("present.policy",None,date(q("1/2")))}
        "DebitDate"=>{prior_funds[1].debit.vintage=old();(D,second,date(debit()))}
        "GrossDate"=>{prior_funds[1].gross.vintage=old();(G,second,date(debit()))}
        "RowTwice"=>{prior_funds.push(prior_funds[1].clone());(P,second,added(actor("A")))}
        "RowGone"=>{prior_funds.pop();(P,second,absent(actor("A")))}
        "Moved"=>{entry.current.push(prior.pop().unwrap());(OLD,third,absent(act("c")))}
        "MovedBack"=>{prior.push(entry.current.pop().unwrap());(OLD,Some(3),added(act("d")))}
        "Funds"=>{entry.gross[0].amount.number=fraction("29/370");(F,Some(0),operands::both(V(debit()),V(gross("A","29/370").amount)))}
        "AfterCopy"=>{prior_funds[1].debit.number=fraction("1/370");(D,second,operands::both(V(debit()),V(gross("A","1/370").amount)))}
        _=>panic!("{id}")
    };
    (field,pos,"binding",shown)
}

/// Claim: A prior declaration stays in its own list and keeps both dates (´alg:pnsecond:dates´).
/// Evidence: Permutation preserves association, but moving only c to current must fail it.
/// ´claim:pnsecond:history-copies´
/// ´test:unit:history-copies´
#[test]
fn history_copies() {
    let mut runs = Runs::default();
    let rows = "Permuted Finish SignDate SignUse NoteDate Link ProfileLink Leg PolicyDate DebitDate GrossDate RowTwice RowGone \
        Moved MovedBack Funds BeforeCopy AfterCopy";
    for id in rows.split_whitespace() {
        runs.row(id, || {
            let mut c = example("Return");
            let act_c = &mut c.entering.prior[2];
            match id {
                "NoteDate" => {
                    let mut x = note("note", "2");
                    x.value.vintage = old();
                    act_c.contextual.push(x);
                }
                "Link" => act_c.act_references.push(act("a")),
                "ProfileLink" => act_c.profile_references.push(profile("PA")),
                "BeforeCopy" => {
                    act_c.mandatory.pop();
                }
                "AfterCopy" => act_c.mandatory[0].value.vintage = t(),
                _ => {}
            }
            let mut r = record(&c);
            if id == "Permuted" {
                let x = &mut r.causes.0;
                x.entering.prior[2].mandatory.reverse();
                x.entering.current[0].mandatory.reverse();
                x.entering.prior.reverse();
                x.entering.prior_amounts.reverse();
                x.entering.gross.reverse();
                x.frame.anchors.reverse();
                success(&c, &r, true);
            } else if id == "BeforeCopy" {
                r.causes.0.entering.prior_amounts[1].debit.number = fraction("1/370");
                verify("NoSign", &c, &r, (SIGN, Some(2), "missing", Row));
            } else {
                let want = copy_change(id, &mut r.causes.0);
                verify(id, &c, &r, want);
            }
        });
    }
    runs.finish();
}

// The opinion and registration helpers spell references as PA and PB.
// In these import rows the sheet counts one byte for the named key in each position.
fn priced() -> Causes {
    let mut c = example("Return");
    for a in c.entering.prior.iter_mut().chain(&mut c.entering.current) {
        a.target.bytes.remove(0);
        a.incidence[0].endpoint.bytes.remove(0);
    }
    for a in &mut c.frame.anchors {
        a.profile.bytes.remove(0);
    }
    c
}

pub(super) fn spend(op: Operation, mut c: Causes, limits: Limits, bad: bool) -> (Usage, Option<Fault>) {
    let mut r = record(&c);
    if op == Evaluate {
        if bad {
            c.frame.math.bytes.push(b'?');
        }
        let ans = evaluate::run(&c, limits);
        let fault = match ans.result {
            Evaluation::Stopped {
                fault: f,
                findings: notes,
            } => {
                if !bad {
                    assert_eq!(notes, []);
                }
                Some(f)
            }
            Evaluation::Delivered { .. } => None,
            x => panic!("{x:?}"),
        };
        (ans.receipt.usage, fault)
    } else {
        if bad {
            r.math.bytes.push(b'?');
        }
        let ans = check::run(&c, &r, limits);
        let fault = match ans.result.conclusion {
            Conclusion::NotEstablished { fault: f } => Some(f),
            Conclusion::Valid { .. } => None,
            x => panic!("{x:?}"),
        };
        (ans.receipt.usage, fault)
    }
}

// The wrong edition stops a call right behind its import, so this is what the import costs.
pub(super) fn import(op: Operation, c: Causes) -> Usage {
    let (paid, fault) = spend(op, c, AMPLE, true);
    assert_eq!(fault.unwrap().reason.code(), "edition");
    paid
}

// One unit less than a run spends stops it in that category, however ample the other limits are.
pub(super) fn one_short(op: Operation, c: &Causes, cost: Usage) {
    for (category, limits) in charges::short(cost) {
        let mut room = AMPLE;
        match category {
            Category::Read => room.read = limits.read,
            Category::Storage => room.storage = limits.storage,
            Category::Work => room.work = limits.work,
        }
        let (_, failure) = spend(op, c.clone(), room, false);
        let fault = failure.unwrap();
        let FaultKind::ResourceExhausted(x) = fault.kind else {
            panic!("{fault:?}")
        };
        assert_eq!(x.category, category);
        assert_eq!((fault.operation, fault.reason.code()), (op, "limit"));
        if fault.origin == Origin::Limit {
            assert_eq!(fault.place, fence::ACCOUNT);
        } else {
            assert_eq!((category, fault.origin), (Category::Work, Origin::Backend));
            assert_ne!(fault.place.field, "account");
        }
    }
}

/// Claim: Each import pays for the supplied history (´verif:pnsecond:cost´).
/// Evidence: Stop at edition before interpretation, then withhold the last unit separately per limit.
/// ´claim:pnsecond:history-prices´
/// ´test:unit:history-prices´
#[test]
fn history_prices() {
    for op in [Evaluate, Check] {
        let import = |c| import(op, c);
        let full = import(priced());
        for (id, read, work, owned) in [("Total", 191, 11, 15), ("OldOpinion", 441, 25, 41)] {
            let mut c = priced();
            if id == "Total" {
                c.entering.prior_amounts.pop();
            } else {
                c.entering.prior.pop();
            }
            let (small, big) = if op == Check {
                let mut r = record(&priced());
                r.math.bytes.push(b'?');
                let mut other = r.clone();
                other.causes = crate::epoch::values::Claimed(c);
                let charge = |x: &Record| {
                    let reply = check::run(&priced(), x, AMPLE);
                    assert!(
                        matches!(reply.result.conclusion,Conclusion::NotEstablished { fault: ref f } if f.reason.code()=="edition")
                    );
                    reply.receipt.usage
                };
                (charge(&other), charge(&r))
            } else {
                (import(c), full)
            };
            assert_eq!((big.read - small.read, big.work - small.work), (read, work), "{id} {op:?}");
            assert!(big.storage > small.storage + owned);
        }
        let copies = if op == Evaluate { 1 } else { 2 };
        let mut unit = None;
        for (n, extra) in [(1, 264), (3, 792), (7, 1848)] {
            let mut c = priced();
            for x in ["i", "j", "l", "m", "n", "o", "p"].into_iter().take(n) {
                let mut i = registration(x, "B", "B");
                i.completion = Completion::Complete(old());
                c.entering.prior.push(i);
            }
            let paid = import(c);
            let rows = copies * n as u64;
            assert_eq!(
                (paid.read - full.read, paid.work - full.work),
                (copies * extra, rows * 15),
                "Grow"
            );
            let size = paid.storage - full.storage;
            assert_eq!(size, rows * *unit.get_or_insert(size / rows));
            assert!(size > rows * 24);
        }
        let mut longer = priced();
        longer.entering.prior[2].identity.bytes.push(b'c');
        let paid = import(longer);
        assert_eq!(
            (paid.read - full.read, paid.work - full.work, paid.storage - full.storage),
            (copies, 0, copies),
            "LongName"
        );
        let (cost, ok) = spend(op, priced(), AMPLE, false);
        assert_eq!(ok, None);
        one_short(op, &priced(), cost);
    }
}

// The list and the row are observations of the grouping call alone (´alg:pnsecond:cells´).
fn extra(c: &mut Causes, endpoint: &str) {
    let mut i = c.entering.prior[2].clone();
    i.identity = act("i");
    i.target = profile(endpoint);
    i.incidence[0].endpoint = profile(endpoint);
    c.entering.prior.push(i);
}

type Books = (Result<Vec<Cell>, Fault>, Vec<Finding>, Result<Vec<Cell>, Conclusion>);
pub(super) fn books(c: &Causes) -> Books {
    let made = evaluate::tests::history_books(&mut opened(Evaluate, ROOM, ROOM), c);
    let (findings, end) = check::probe::history_books(opened(Check, ROOM, ROOM), c, &record(c)).result;
    (made, findings, end)
}

/// Claim: Opinion members keep list and row through one final clipping (´alg:pnsecond:cells´).
/// Evidence: Equal and opposite signs isolate each coordinate and an absent profile keeps a separate cell.
/// ´claim:pnsecond:history-cells´
/// ´test:unit:history-cells´
#[test]
fn history_cells() {
    use opinion_cells::cell;
    for (id, x, y, recipient, signs) in [
        ("ClipLast", "1", "1", "A", ("1", "1")),
        ("OneSign", "1", "1/2", "B", ("1/2", "-1/2")),
        ("OneSign", "1/2", "1", "B", ("-1/2", "1/2")),
        ("NobodyThere", "1", "1", "B", ("0", "0")),
    ] {
        let mut c = example("Return");
        let mut cells = vec![cell("A", &["a"], "A", None), cell("B", &["b"], "B", None)];
        let prior = |k, n| (act(k), true, n);
        let mut runs = vec![vec![prior("a", 0)], vec![prior("b", 1)]];
        if id == "ClipLast" {
            extra(&mut c, "PA");
            c.entering.current[0].identity = act("j");
            runs.push(vec![prior("c", 2), prior("i", 3), (act("j"), false, 0)]);
            cells.push(cell("B", &["c", "i", "j"], recipient, Some(signs)));
        } else {
            c.entering.prior[2].mandatory[0].value.number = fraction(x);
            c.entering.prior[2].mandatory[1].value.number = fraction(y);
            c.entering.current[0].mandatory[0].value.number = fraction(if y == "1" { "-1" } else { "-1/2" });
            c.entering.current[0].mandatory[1].value.number = fraction(if x == "1" { "-1" } else { "-1/2" });
            runs.push(vec![prior("c", 2), (act("d"), false, 0)]);
            cells.push(cell("B", &["c", "d"], recipient, Some(signs)));
        }
        if id == "NobodyThere" {
            extra(&mut c, "PC");
            success(&c, &record(&c), false);
            runs.push(vec![prior("i", 3)]);
            cells.push(cell("B", &["i"], "B", Some(("1", "1"))));
        }
        runs.sort();
        for mut got in [
            evaluate::tests::history_groups(&mut opened(Evaluate, ROOM, ROOM), &c),
            check::probe::history_runs(&mut opened(Check, ROOM, ROOM), &c),
        ] {
            got.sort();
            assert_eq!(got, runs);
        }
        let (made, _, end) = books(&c);
        assert_eq!(made.unwrap(), cells);
        assert_eq!(end.unwrap(), cells);
    }
}

/// Claim: Intermediate results have their own size stops (´alg:pnsecond:books´), (´alg:pnsecond:cells´).
/// Evidence: A small net debit hides an oversized difference. Moving Y changes the list at the failure. Two acts of one
/// person cost too much together. Evaluate multiplies and Check adds, and both name `charge`.
/// ´claim:pnsecond:history-size´
/// ´test:unit:history-size´
#[test]
fn history_size() {
    let long = |digit| fraction(&format!("1/1{}{digit}", "0".repeat(631)));
    for (id, field, row, operation, column) in [
        ("Residual", F, 0, "subtract", "residual"),
        ("Increment", F, 0, "subtract", "increment"),
        ("TwoCharges", F, 0, "multiply", "charge"),
        ("OldSum", SIGN, 3, "add", "polarity"),
        ("NewSum", "entering.current.mandatory", 0, "add", "polarity"),
    ] {
        let sums = operation == "add";
        let mut c = example(if sums { "Return" } else { "Rest" });
        if sums {
            // c has X and i has Y in both rows, so a sum by lists breaks at i. By identity NewSum breaks at d.
            extra(&mut c, "PA");
            c.entering.prior[2].mandatory[0].value.number = long("0");
            c.entering.prior[3].mandatory[0].value.number = long("1");
            let new = &mut c.entering.current[0];
            new.mandatory[1].value.number = fraction("1");
            if id == "OldSum" {
                new.identity = act("j");
                new.mandatory[0].value.number = fraction("1");
            } else {
                new.mandatory[0].value.number = long("1");
            }
        } else {
            c.entering.current.push(registration("i", "B", "PB"));
            let big = base::power(4095);
            if id == "TwoCharges" {
                c.entering.current.push(registration("j", "B", "PB"));
                sound::set_price(&mut c, &big);
            } else {
                c.entering.gross[0].amount.number = fraction(&big);
                c.entering.prior_amounts[0] = prior("B", if id == "Residual" { &big } else { "34/37" }, "34/37");
            }
        }
        let (made, findings, end) = books(&c);
        let Err(Conclusion::NotEstablished { fault: stop }) = end else {
            panic!("{id} {end:?}")
        };
        let made = made.unwrap_err();
        let at = replay::place(field, Some(row));
        for f in [&made, &stop] {
            assert_eq!(
                (f.kind, f.reason.code(), f.origin, f.place),
                (FaultKind::Unsupported, "size", Origin::Backend, at),
                "{id}"
            );
        }
        let witness = |word| Witness {
            within: None,
            shown: Shown::Calculation {
                step: word,
                column: Some(column),
                term: None,
            },
        };
        assert_eq!(made.witness.as_deref(), Some(&witness(operation)), "{id}");
        let last = findings.last().unwrap();
        assert_eq!(
            (&last.subject, last.place, last.reason.map(Reason::code), last.state),
            (&Some(actor("B")), at, Some("size"), FindingState::Unresolved)
        );
        let own = if id == "TwoCharges" { "add" } else { operation };
        assert_eq!(last.detail, Some(Detail::Refusal(Box::new(witness(own)))));
        if sums {
            assert_eq!(last.part, Part::Allocation);
            assert_eq!(findings.iter().filter(|x| x.part == Part::Allocation).count(), 1);
            let amount = |n| gross("B", n).amount;
            assert_eq!(
                last.evidence,
                [test(
                    Some(actor("B")),
                    amount("707/370"),
                    GreaterEqual,
                    amount("66/185"),
                    true
                )]
            );
        }
    }
}

/// Claim: The public routes preserve each answer and its entire receipt (´verif:pnapi:boundary´).
/// Evidence: Compare both replies with the internal calls at opening, on an epoch that both finish, on the ten edits and on
/// a conflicting copy. Refusals alone would not show a change to a finished answer.
/// ´claim:pnapi:public-replies´
/// ´test:unit:public-replies´
#[test]
fn public_replies() {
    fn compare(c: &Causes, r: &Record, limits: Limits) {
        assert_eq!(crate::evaluate(c, limits), evaluate::run(c, limits));
        assert_eq!(crate::check(c, r, limits), check::run(c, r, limits));
    }

    let original = example("Return");
    let empty = Limits {
        read: 0,
        storage: 0,
        work: 0,
    };
    compare(&original, &record(&original), empty);

    let Evaluation::Delivered { record: own, .. } = evaluate::run(&original, AMPLE).result else {
        panic!("Return has a next price")
    };
    let judged = check::run(&original, &own, AMPLE).result.conclusion;
    assert!(matches!(judged, Conclusion::Valid { .. }), "{judged:?}");
    compare(&original, &own, AMPLE);

    let edits = "Across PastKind Unknown NoPast ZeroDebit LowGross PastText PastUnit NewSign Big";
    for id in edits.split_whitespace() {
        let mut c = original.clone();
        drop(edit(id, &mut c));
        compare(&c, &record(&c), AMPLE);
    }

    let mut c = original;
    c.entering.prior[2].mandatory[0].value.vintage = t();
    let mut r = record(&c);
    drop(copy_change("AfterCopy", &mut r.causes.0));
    compare(&c, &r, AMPLE);
}

/// Claim: Full Check binds the vintage even when the number agrees (´alg:pnsecond:dates´).
/// Evidence: Redate the debit and the polarity in opposite directions and require both dates before any books appear.
/// ´test:unit:history-claims´
#[test]
fn history_claims() {
    let c = example("Return");
    for id in ["DebitDate", "SignDate"] {
        let mut r = record(&c);
        let (field, row, reason, shown) = copy_change(id, &mut r.causes.0);
        let answer = check::run(&c, &r, AMPLE).result;
        assert_eq!(answer.conclusion, Conclusion::Invalid);
        assert_eq!(answer.reached, Part::Association);
        let [last] = answer.findings.as_slice() else {
            panic!("{:?}", answer.findings)
        };
        stands(last.place, true, field, &[row]);
        assert_eq!(last.part, Part::Association);
        assert_eq!(
            (last.state, last.reason.map(Reason::code)),
            (FindingState::Contradicted, Some(reason))
        );
        let witness = Witness {
            within: location(field, id, true),
            shown,
        };
        assert_eq!(last.detail, Some(Detail::Refusal(Box::new(witness))));
    }
}
