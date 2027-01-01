//! Both projections of the event lists (´tab:pntrade:tests´).
use super::*;

pub(super) fn list(c: &mut Causes, old: bool) -> &mut Vec<Settlement> {
    if old {
        &mut c.entering.persistent_settlements
    } else {
        &mut c.entering.new_settlements
    }
}
fn path(old: bool, tail: &str) -> String {
    let which = if old { "persistent" } else { "new" };
    format!("Entering.{which}-settlements{tail}")
}
fn wrong(c: &Causes, old: bool, tail: &str, why: &str, p: Proof) {
    stop(c, &record(c), &path(old, tail), Some(0), why, p);
}
fn two(expected: Key, actual: Key) -> Proof {
    (None, change(K(expected), K(actual)))
}
fn role(a: &str, b: &str) -> Proof {
    two(actor(a), actor(b))
}
fn family(a: &str, b: &str) -> Proof {
    two(name(a), name(b))
}
fn dates(a: &str, b: &str) -> Proof {
    two(date(a), date(b))
}
fn kind(s: &mut Settlement, i: usize) -> (&'static str, Proof) {
    let (tail, x, k) = match i {
        0 => (".accept", &mut s.accept, key(4, "a")),
        1 => (".ratify", &mut s.ratify, key(4, "r")),
        2 => (".item", &mut s.item, key(14, "I")),
        3 => (".seller", &mut s.seller, profile("S")),
        4 => (".buyer", &mut s.buyer, profile("B")),
        _ => (".boundary", &mut s.boundary, act("v")),
    };
    *x = k.clone();
    (tail, one(k))
}

/// Claim: The same six fields must agree with either history (´tab:pntrade:tests´).
/// Evidence: Move one end, party, completion or common Bid at a time.
/// ´claim:pntrade:settlement-tests´
/// ´test:unit:settlement-tests´
#[test]
#[rustfmt::skip]
fn settlement_tests() {
    let mut runs=Runs::default();
    for (id,old,i) in [("Sale",false,0),("Later",true,4)] {
        let c=epoch(id);
        let mut row=|label,field,why,p,edit:fn(&mut Settlement,&mut Act,&mut Act)|runs.row(label,||{
            let mut input=c.clone();
            let s=&mut list(&mut input,old)[0];
            let mut a=c.entering.prior[3].clone();
            let mut r=ca(&mut c.clone(),old,i).clone();
            edit(s,&mut a,&mut r);
            input.entering.prior[3]=a;*ca(&mut input,old,i)=r;
            wrong(&input,old,field,why,p);
        });
        row("UnknownKind",".item","kind",one(key(9,"I")),|s,_,_|s.item=key(9,"I"));
        row("NoAccept",".accept","missing",one(act("j")),|s,_,_|s.accept=act("j"));
        row("OtherAccept",".accept","family",family("Accept","Ratify"),|s,_,_|std::mem::swap(&mut s.accept,&mut s.ratify));
        row("NoRatify",".ratify","missing",one(act("l")),|s,_,_|s.ratify=act("l"));
        row("OtherRatify",".ratify","family",family("Ratify","Bid"),|s,_,_|s.ratify=act("b"));
        row("OtherRatify",".ratify","family",family("Ratify","Accept"),|s,_,_|s.ratify=act("a"));
        row("PartiesTurned",".seller","party",role("S","B"),|s,_,_|std::mem::swap(&mut s.seller,&mut s.buyer));
        row("OtherSeller",".seller","party",role("S","C"),|s,_,r|{s.seller=actor("C");target(r,actor("C"));});
        row("SellerEnd",".seller","party",role("B","S"),|_,_,r|target(r,actor("B")));
        row("OtherBuyer",".buyer","party",role("B","C"),|s,a,_|{s.buyer=actor("C");target(a,actor("C"));});
        row("BuyerEnd",".buyer","party",role("S","B"),|_,a,_|target(a,actor("S")));
        row("NoBid",".item","bid",one(node("I")),|_,_,r|links(r,"a"));
        row("NoBid",".item","bid",one(node("I")),|_,a,_|links(a,""));
        row("OtherItem",".item","bid",one(key(4,"J")),|s,_,_|s.item=key(4,"J"));
        for (label,adjacent) in [("OtherKind",false),("FieldsInOrder",true)]{
            runs.row(label,||for j in 0..6-usize::from(adjacent){
                let mut t=c.clone();let s=&mut list(&mut t,old)[0];
                let (tail,p)=kind(s,j);if adjacent{kind(s,j+1);}
                wrong(&t,old,tail,"kind",p);
            });
        }
        let bid=|t:&Causes|wrong(t,old,".item","bid",one(node("I")));
        runs.row("OthersBid",||{let mut t=c.clone();write(&mut t.entering.prior[2],"S");bid(&t);});
        runs.row("BidsApart",||{let mut t=c.clone();t.entering.prior.push(letter("e",&t.frame.current,&date("t"),false));links(ca(&mut t,old,i),"ea");bid(&t);});
        runs.row("NotABid",||{let mut t=c.clone();let b=&mut t.entering.prior[2];b.family=name("Tag");b.target=node("Y");b.incidence[1].endpoint=node("Y");b.mandatory=named("Tag","1 1");
            for x in &mut b.mandatory{x.value.boundary=t.frame.current.clone();x.value.vintage=date("t");}bid(&t);});
        runs.row("NoLink",||for (a,r) in [("b","b"),("b",""),("br","b")]{
            let mut t=c.clone();links(&mut t.entering.prior[3],a);links(ca(&mut t,old,i),r);
            refuse(&t,old,i,"act-references","missing",one(act("a")));
        });
    }
    runs.row("NoLink",||for (id,old,i) in [("OldRatify",true,4),("Stored",false,1)]{
        let mut c=receive::changed(id,"Sale");links(ca(&mut c,old,i),"b");
        refuse(&c,old,i,"act-references","missing",one(act("a")));
    });
    let bad=|c:&Causes,old,p|wrong(c,old,".boundary","boundary",p);
    runs.row("NewDate",||for d in ["t","x"]{let mut c=epoch("Sale");list(&mut c,false)[0].boundary=date(d);bad(&c,false,one(date(d)));});
    runs.row("OldDate",||{let mut c=epoch("Sale");move_list(&mut c,false);bad(&c,true,one(date("v")));
        let mut c=epoch("Later");list(&mut c,true)[0].boundary=date("y");bad(&c,true,one(date("y")));});
    runs.row("RatifyDate",||for (id,old,d) in [("Sale",false,"t"),("Later",true,"x")]{
        let mut c=epoch(id);move_list(&mut c,old);list(&mut c,!old)[0].boundary=date(d);bad(&c,!old,dates("v",d));
    });
    runs.row("AcceptDate",||{let mut c=epoch("Later");c.entering.current.push(letter("c",&date("x"),&date("x"),false));list(&mut c,true)[0].accept=act("c");bad(&c,true,dates("x","v"));
        let mut c=epoch("Later");c.entering.prior[3].completion=Completion::Complete(date("x"));bad(&c,true,dates("x","v"));});
    runs.finish();
}

fn move_list(c: &mut Causes, old: bool) {
    let e = list(c, old).pop().unwrap();
    list(c, !old).push(e);
}
fn twice(c: &mut Causes, old: bool) {
    let rows = list(c, old);
    rows.push(rows[0].clone());
}

/// Claim: Every earlier test wins even across lists (´tab:pntrade:tests´).
/// Evidence: Put a second fault immediately before or after a competing row.
/// ´claim:pntrade:settlement-order´
/// ´test:unit:settlement-order´
#[test]
#[rustfmt::skip]
fn settlement_order() {
    let mut runs=Runs::default();
    let sale=||epoch("Sale");
    let split=||epoch("Split");
    let dup=|c:&Causes,old,tail,i,j|{
        let at:&[_]=if (i,j)==(0,1){&[Some(0),Some(1)]}else{&[Some(0)]};
        defects::stop(c,&record(c),"duplicate",&at.iter().map(|&i0|(path(old,tail),i0,(None,Positions(i,j)))).collect::<Vec<_>>());
    };
    let item=|c:&Causes,old|wrong(c,old,".item","bid",one(key(4,"J")));
    runs.row("ActsFirst",||for (id,old) in [("Sale",false),("Later",true)]{let mut c=epoch(id);list(&mut c,old)[0].item=key(14,"I");target(&mut c.entering.current[0],profile("S"));refuse(&c,false,0,"target","kind",one(profile("S")));});
    runs.row("KindsFirst",||{let mut c=sale();list(&mut c,false)[0].item=key(14,"I");c.entering.prior.push(c.entering.prior[1].clone());wrong(&c,false,".item","kind",one(key(14,"I")));});
    runs.row("OldKindFirst",||{let mut c=split();list(&mut c,true)[0].item=key(14,"I");list(&mut c,false)[0].accept=key(4,"c");wrong(&c,true,".item","kind",one(key(14,"I")));});
    runs.row("UnknownWaits",||{let mut c=split();let s=&mut list(&mut c,false)[0];s.item=key(9,"I");s.ratify=act("r");dup(&c,false,".ratify",0,0);});
    runs.row("RatifyTwice",||for (id,old) in [("Sale",false),("Later",true)]{let mut c=epoch(id);list(&mut c,old).push(event("j","r","v"));dup(&c,old,".ratify",0,1);});
    runs.row("InBothLists",||{
        let mut c=sale();list(&mut c,true).push(event("a","r","t"));dup(&c,false,".accept",0,0);
        for (a,r,f) in [("a","s",".accept"),("c","r",".ratify")]{let mut c=split();list(&mut c,true).insert(0,event("j","q","t"));list(&mut c,false)[0]=event(a,r,"v");dup(&c,false,f,1,0);}
    });
    runs.row("ActTwiceFirst",||for (id,old,d,at) in [("Sale",false,"v",2),("Later",true,"x",1)]{
        let mut c=epoch(id);c.entering.current.push(letter("a",&date(d),&date(d),false));twice(&mut c,old);
        stop(&c,&record(&c),"Entering.current",Some(at),"duplicate",(None,Positions(3,at)));
    });
    runs.row("OldTwiceFirst",||{let mut c=split();twice(&mut c,true);twice(&mut c,false);dup(&c,true,".accept",0,1);});
    runs.row("TestByTest",||{let mut c=split();list(&mut c,true).push(event("j","r","t"));list(&mut c,false).push(event("c","l","v"));dup(&c,false,".accept",0,1);});
    runs.row("WithinFirst",||{let mut c=split();list(&mut c,false).insert(0,event("a","s","v"));dup(&c,false,".ratify",0,1);});
    runs.row("LegsFirst",||for (id,old,i) in [("Sale",false,1),("Later",true,0)]{
        let mut c=epoch(id);list(&mut c,old)[0].accept=act("j");let x=c.entering.current[i].incidence.remove(0);refuse(&c,false,i,"incidence","missing",leg(x));
    });
    runs.row("PriceLast",||{let mut c=sale();list(&mut c,false)[0].item=key(4,"J");supplied(&mut c).number=fraction("4/37");item(&c,false);});
    runs.row("OldEventFirst",||{
        let mut c=split();list(&mut c,true)[0].item=key(4,"J");list(&mut c,false)[0].accept=act("j");item(&c,true);
        let mut c=split();list(&mut c,true)[0].accept=act("j");list(&mut c,false)[0].item=key(4,"J");wrong(&c,true,".accept","missing",one(act("j")));
    });
    runs.row("EventsByAccept",||for (id,old,last) in [("Pair",false,"t"),("Carried",true,"v")]{
        let mut c=epoch(id);*list(&mut c,old)=vec![event("c","r","t"),event("a","s",last)];refuse(&c,old,6,"act-references","missing",one(act("a")));
    });
    runs.row("WholeEvent",||for at in [0,1]{
        let mut c=epoch("Pair");let v=list(&mut c,false);v[0].item=key(4,"J");v[1].ratify=act("l");if at==1{v.reverse();}
        stop(&c,&record(&c),&path(false,".item"),Some(at),"bid",one(key(4,"J")));
    });
    runs.row("AcceptFirst",||{let mut c=sale();let s=&mut list(&mut c,false)[0];s.accept=act("b");s.ratify=act("l");wrong(&c,false,".accept","family",family("Accept","Bid"));});
    runs.row("RatifyFirst",||{let mut c=sale();let s=&mut list(&mut c,false)[0];s.ratify=act("b");s.seller=actor("B");wrong(&c,false,".ratify","family",family("Ratify","Bid"));});
    runs.row("AuthorFirst",||{
        let mut c=sale();list(&mut c,false)[0].seller=actor("C");target(&mut c.entering.current[0],actor("B"));wrong(&c,false,".seller","party",role("S","C"));
        let mut c=sale();list(&mut c,false)[0].buyer=actor("C");target(&mut c.entering.prior[3],actor("S"));wrong(&c,false,".buyer","party",role("B","C"));
        let mut c=sale();list(&mut c,false)[0].buyer=actor("S");target(&mut c.entering.current[0],actor("B"));wrong(&c,false,".seller","party",role("B","S"));
    });
    runs.row("PartyFirst",||{let mut c=sale();list(&mut c,false)[0].boundary=date("t");target(&mut c.entering.prior[3],actor("S"));wrong(&c,false,".buyer","party",role("S","B"));});
    runs.row("RatifyDateFirst",||{let mut c=epoch("Later");list(&mut c,true)[0].boundary=date("t");c.entering.prior[3].completion=Completion::Complete(date("x"));wrong(&c,true,".boundary","boundary",dates("v","t"));});
    runs.finish();
}

#[rustfmt::skip]
fn absent(x:Key)->Proof { (None,Both{expected:Some(K(x)),actual:None}) }
#[rustfmt::skip]
fn surplus(x:Key)->Proof { (None,Both{expected:None,actual:Some(K(x))}) }

/// Claim: Association compares a map by Accept and binds every field (´dec:pnfirst:order´).
/// Evidence: Reverse the map, move one key or change one projection only.
/// ´claim:pntrade:settlement-copy´
/// ´test:unit:settlement-copy´
#[test]
#[rustfmt::skip]
fn settlement_copy() {
    let mut runs=Runs::default();
    let mut row=|id,base,old,tail,proofs:Vec<Proof>,edit:fn(&mut Causes,bool)|runs.row(id,||{
        let c=epoch(base);let mut r=record(&c);edit(&mut r.causes.0,old);
        let at:&[_]=if id=="Twice"{&[Some(0),Some(1)]}else{&[Some(0)]};
        defects::stop(&c,&r,"binding",&at.iter().flat_map(|&i|proofs.iter().map(move |p|(path(old,tail),i,p.clone()))).collect::<Vec<_>>());
    });
    for (id,old) in [("Sale",false),("Later",true)]{
        row("Gone",id,old,"",vec![absent(act("a"))],|c,o|list(c,o).clear());
        row("EachField",id,old,".ratify",vec![two(act("r"),act("s"))],|c,o|list(c,o)[0].ratify=act("s"));
        row("EachField",id,old,".item",vec![two(node("I"),key(4,"J"))],|c,o|list(c,o)[0].item=key(4,"J"));
        row("EachField",id,old,".seller",vec![role("S","B")],|c,o|list(c,o)[0].seller=actor("B"));
        row("EachField",id,old,".buyer",vec![role("B","S")],|c,o|list(c,o)[0].buyer=actor("S"));
        row("EachField",id,old,".boundary",vec![dates("v","t")],|c,o|list(c,o)[0].boundary=date("t"));
    }
    row("Surplus","NoEvent",false,"",vec![surplus(act("a"))],|c,o|list(c,o).push(event("a","r","v")));
    row("Moved","Sale",true,"",vec![surplus(act("a"))],|c,_|move_list(c,false));
    row("Moved","Later",true,"",vec![absent(act("a"))],|c,_|move_list(c,true));
    row("OtherName","Sale",false,"",vec![absent(act("a")),surplus(act("j"))],|c,o|list(c,o)[0].accept=act("j"));
    row("OtherTag","Sale",false,".item",vec![two(node("I"),key(14,"I"))],|c,o|list(c,o)[0].item=key(14,"I"));
    row("Twice","Sale",false,"",vec![surplus(act("a"))],twice);
    row("PlaceInCopy","Pair",false,".ratify",vec![two(act("s"),act("r"))],|c,o|{let v=list(c,o);v.reverse();v[0].ratify=act("r");});
    runs.row("Turned",||{let c=epoch("Pair");let mut r=record(&c);list(&mut r.causes.0,false).reverse();success(&c,&r,true);});
    runs.row("AmountsFirst",||{let c=epoch("Sale");let mut r=record(&c);r.causes.0.entering.prior_amounts.pop();list(&mut r.causes.0,false).clear();
        stop(&c,&r,"Entering.prior-amounts",Some(1),"binding",absent(actor("S")));});
    runs.row("BeforeTests",||{let mut c=epoch("Sale");omit(&mut c,18);let mut r=record(&c);list(&mut r.causes.0,false).clear();stop(&c,&r,&path(false,""),Some(0),"binding",absent(act("a")));});
    runs.finish();
}
