//! Six keys in either projection (´verif:pntrade:cost´).
use super::*;
use events::list;

use Operation::{Check, Evaluate};
use history::{AMPLE, import, one_short, spend};

/// Claim: Each projection pays for six independently sized keys (´verif:pntrade:cost´).
/// Evidence: One extra row measures the opaque storage increment on that side alone.
/// ´claim:pntrade:event-cost´
/// ´test:unit:event-cost´
#[test]
#[rustfmt::skip]
fn event_cost() {
    let mut runs=Runs::default();
    for (op,bytes,work,owned) in [(Evaluate,102,6,6),(Check,204,12,12)]{
        for (id,old) in [("Sale",false),("Later",true)]{
            let c=epoch(id);
            let full=import(op,c.clone());
            runs.row("Event",||{
                let mut empty=c.clone();list(&mut empty,old).clear();
                let less=import(op,empty);
                assert_eq!((full.read-less.read,full.work-less.work),(bytes,work));
                let storage=full.storage-less.storage;
                assert!(storage>owned);
                if op==Evaluate{
                    let mut extra=c.clone();
                    list(&mut extra,old).extend([event("c","s","v"),event("d","q","v"),event("f","g","v")]);
                    let more=import(op,extra);
                    assert_eq!((more.read-full.read,more.work-full.work,more.storage-full.storage),(306,18,3*storage));
                }
            });
        }
        runs.row("LongKeys",||{
            let mut c=epoch("Sale");let before=import(op,c.clone());let s=&mut list(&mut c,false)[0];
            for (i,k) in [&mut s.accept,&mut s.ratify,&mut s.item,&mut s.seller,&mut s.buyer,&mut s.boundary].into_iter().enumerate(){k.bytes.resize(i+2,b'j');}
            let after=import(op,c);let n=if op==Check{42}else{21};
            assert_eq!((after.read-before.read,after.work-before.work,after.storage-before.storage),(n,0,n));
        });
        for id in ["Later","Pair"]{runs.row("OneShort",||limit_row(op,&epoch(id)));}
    }
    runs.finish();
}

// The cost of a run is enough in each category for the same answer, and one unit less is not.
#[rustfmt::skip]
fn limit_row(op:Operation,c:&Causes) {
    let r=record(c);
    let (cost,failure)=spend(op,c.clone(),AMPLE,false);
    assert_eq!(failure,None);
    let exact=[Limits{read:cost.read,..AMPLE},Limits{storage:cost.storage,..AMPLE},Limits{work:cost.work,..AMPLE}];
    if op==Evaluate {
        let answer=evaluate::run(c,AMPLE).result;
        for room in exact{assert_eq!(evaluate::run(c,room).result,answer);}
    } else {
        let answer=check::run(c,&r,AMPLE).result;
        for room in exact{assert_eq!(check::run(c,&r,room).result,answer);}
    }
    one_short(op,c,cost);
}
