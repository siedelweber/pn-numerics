//! Independent ledger, recipient and score columns (´tab:pntrade:trust´).
use super::*;
use history_books::cash as money;

// The acts of both lists as supplied. Only the destinations name who receives in place of the author.
#[rustfmt::skip]
pub(super) fn recipients(c:&Causes,old:&str,today:&str,destinations:&str,values:&str,scores:&str)->Vec<Cell>{
    let d=&c.frame.current;
    let mut want=Vec::new();
    for x in old.chars().chain(today.chars()) {
        let id=&x.to_string();
        let (f,xy)=attributes(x);
        let from=match x{
            'e' if today.contains('g')=>"C", 'a' if today=="kbar"=>"B",
            'g'|'d'=>"C", 'h'|'a'|'c'|'n'=>"S", _=>"B",
        };
        let to=destinations.split_whitespace().find(|z|z.starts_with(x)).map_or(from,|z|&z[1..]);
        let numbers=values.split(", ").find(|z|z.starts_with(x)).map_or(xy,|z|&z[2..]);
        let mut cell=cell(id,f,numbers,to);
        cell.author=actor(from);
        for coord in &mut cell.coordinates{coord.value.boundary=d.clone();coord.value.vintage=d.clone();}
        want.push(cell);
    }
    want.sort_by_key(|x|x.acts[0].clone());
    check_cells(c,&want);
    spread::sale_bases(if today.contains('g'){"BCS"}else if today.contains('h')||old.contains('h'){"BS"}else{"B"},&want,scores);
    want
}

fn ledger(c: &Causes, rows: &[(&str, [i32; 3])]) {
    let (book, findings) = ledgers(c);
    let day = &c.frame.current;
    let number = |x: i32| base::value(Quantity::Count, &x.to_string(), day, day);
    assert_eq!(book.authors.len(), rows.len());
    for (i, &(who, [n, debit, total])) in rows.iter().enumerate() {
        let Some(Detail::Ledger { account, .. }) = &findings[i + 2].detail else {
            panic!()
        };
        for author in [&book.authors[i], account.as_ref()] {
            let x = &author.columns;
            assert_eq!(author.actor, actor(who));
            assert_eq!(x.new_count, number(n));
            assert_eq!(x.count, number(total));
            let expected = Value {
                boundary: day.clone(),
                vintage: day.clone(),
                ..money(debit)
            };
            assert_eq!(x.debit, expected);
        }
    }
}

pub(super) fn changed(id: &str, start: &str) -> Causes {
    let mut c = epoch(start);
    let e = &mut c.entering;
    match id {
        "Stranger" if start == "Wait" => target(&mut e.current[3], actor("C")),
        "Stranger" => target(&mut e.current[0], actor("C")),
        "Loose" => {
            links(&mut e.prior[3], "");
            links(&mut e.current[0], "");
        }
        "TwoBids" => {
            e.prior.insert(3, letter("e", &date("v"), &date("t"), false));
            links(&mut e.prior[4], "be");
            links(&mut e.current[0], "eab");
            e.prior_amounts[0].debit.number = fraction("9/37");
        }
        "BidLate" => {
            e.prior.remove(2);
            e.current.push(letter("b", &date("v"), &date("v"), false));
            e.prior_amounts[0].debit.number = fraction("3/37");
        }
        "OldRatify" => {
            let mut r = e.current.remove(0);
            for n in &mut r.mandatory {
                n.value.vintage = date("t");
            }
            e.prior.push(r);
            e.prior[3].completion = Completion::Complete(date("v"));
            e.prior_amounts[0].debit.number = fraction("9/37");
        }
        "Swapped" => {
            for r in &mut e.current[5..] {
                links(r, "bac");
            }
            e.new_settlements = vec![event("a", "s", "t"), event("c", "r", "t")];
        }
        "Stored" => {
            e.prior.reverse();
            e.prior[1].incidence.reverse();
            e.current.reverse();
        }
        "ByName" => {
            e.prior[3].mandatory[1].value.number = fraction("1/16");
            e.current[0].mandatory[1].value.number = fraction("1/4");
            e.prior[3].mandatory.reverse();
            e.current[0].mandatory.reverse();
        }
        "SecondWaits" => e.new_settlements.clear(),
        "Silent" => e.current.clear(),
        "Cancel" => e.current = ["m", "n"].map(|x| letter(x, &date("x"), &date("x"), false)).to_vec(),
        "Split" | "Carried" | "Resale" => {}
        _ => panic!("{id}"),
    }
    c
}

const SALE: &str = "BB ^7/2, BS 1, SB 1/4, SS 2";
const TWO: &str = "BB 3, BS ^3/2, SB 1/2, SS 2";
const IDLE: &str = "BB ^9/2, SS 9/4";
const NORMAL: [[i32; 3]; 2] = [[2, 120, 4], [0, 60, 2]];
/// Claim: Only the named acts travel, each on its own list (´alg:pntrade:events´).
/// Evidence: Hold positions, order, references and persons apart, then resell.
/// ´claim:pntrade:sale-recipients´
/// ´test:unit:sale-recipients´
#[test]
#[rustfmt::skip]
fn sale_recipients() {
    let mut runs=Runs::default();
    let mut row=|id,start,past,current,to,totals:[[i32;3];2],scores|runs.row(id,||{
        let c=changed(id,start);good(&c);
        ledger(&c,&[("B",totals[0]),("S",totals[1])]);
        recipients(&c,past,current,to,if id=="ByName"{"a 1/4 1/16, r 1 1/4"}else{""},scores);
    });
    row("Stranger","Wait","","hkba","",[[2,60,2],[2,60,2]],"BB 3, SS 9/4");
    row("Stranger","NoEvent","hkba","rs","",NORMAL,IDLE);
    row("Loose","NoEvent","hkba","rs","",NORMAL,IDLE);
    row("TwoBids","Sale","hkbea","rs","aB rS",[[2,150,5],[0,60,2]],"BB ^9/2, BS 1, SB 1/4, SS 2");
    row("BidLate","Sale","hka","rsb","aB rS",[[3,120,4],[0,60,2]],SALE);
    row("OldRatify","Sale","hkbar","s","aB rS",[[1,120,4],[0,60,2]],SALE);
    row("Swapped","Pair","","hkbacrs","aB cB rS sS",[[4,120,4],[3,90,3]],TWO);
    row("Stored","Sale","abkh","sr","aB rS",NORMAL,SALE);
    row("ByName","Sale","hkba","rs","aB rS",NORMAL,"BB ^7/2, BS 1/2, SB 1/8, SS 2");
    row("Split","Split","hkbar","cs","aB cB rS sS",[[1,120,4],[1,90,3]],TWO);
    row("SecondWaits","Split","hkbar","cs","aB rS",[[1,120,4],[1,90,3]],"BB ^7/2, BS 1, SB 1/4, SS 9/4");
    row("Carried","Carried","hkbarcs","q","aB cB rS sS",[[1,150,5],[0,90,3]],"BB 4, BS ^3/2, SB 1/2, SS 2");
    row("Silent","Later","hkbars","","aB rS",[[0,120,4],[0,60,2]],SALE);
    row("Cancel","Later","hkbars","mn","aB rS",[[1,153,5],[1,93,3]],"BB ^9/2, BS 1, SB 1/4, SS 3");
    runs.row("Resale",||{let c=epoch("Resale");good(&c);ledger(&c,&[("B",[4,120,4]),("C",[3,90,3]),("S",[2,60,2])]);
        recipients(&c,"","hkgbearud","aB rS uC dB","","BB 3, BC 1/16, BS 1, CB 1/2, CC 3, SB 1/4, SS 2");});
    runs.finish();
}

/// Claim: Only two strictly positive signs send a completed act (´tab:pntrade:trust´).
/// Evidence: Vary one or both signs on one side at a time.
/// ´claim:pntrade:sale-signs´
/// ´test:unit:sale-signs´
#[test]
#[rustfmt::skip]
fn sale_signs() {
    let mut runs=Runs::default();
    let mut sign=|id,letter:&str,xy,to,scores|runs.row(id,||{
        let mut c=epoch("Sale");let (old,i,f)=if letter=="a"{(true,3,"Accept")}else{(false,0,"Ratify")};
        let a=ca(&mut c,old,i);for (n,x) in a.mandatory.iter_mut().zip(named(f,xy)){n.value.number=x.value.number;}
        good(&c);ledger(&c,&[("B",NORMAL[0]),("S",NORMAL[1])]);
        recipients(&c,"hkba","rs",to,&format!("{letter} {xy}"),scores);
    });
    let keep="BB ^4, SB 1/4, SS 2";
    sign("OneSign","a","1/4 -1","rS","BB ^7/2, BS 1, SS 5/2");
    sign("OneSign","r","1 -1/4","aB",keep);
    sign("OneSign","r","-1/4 1","aB",keep);
    sign("BothMinus","a","-1/4 -1/4","rS","BB ^7/2, BS 1, SS 9/4");
    sign("BothMinus","r","-1 -1/4","aB",keep);
    sign("Nought","a","1/4 0","rS","BB ^7/2, BS 1, SS 2");
    sign("Nought","a","0 1/4","rS","BB ^7/2, BS 1, SS 2");
    sign("Nought","r","1 0","aB","BB ^7/2, SB 1/4, SS 2");
    runs.finish();
}
