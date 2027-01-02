//! The epochs and events of (´tab:pntrade:tests´).
use super::*;
use Operand::Key as K;
use Shown::{Both, One, Positions, Row};
use defects::{Proof, bounds, ca, change, coord, incident, leg, one, refuse, small};
use history::prior;
use inputs::{anchor, profile};

mod books;
mod costs;
mod events;
mod receive;

fn stop(c: &Causes, r: &Record, field: &str, at: Option<u32>, why: &str, proof: Proof) {
    defects::stop(c, r, why, &[(field.to_owned(), at, proof)]);
}

fn date(x: &str) -> Key {
    key(0, x)
}
fn event(a: &str, r: &str, d: &str) -> Settlement {
    Settlement {
        accept: act(a),
        ratify: act(r),
        item: node("I"),
        seller: actor("S"),
        buyer: actor("B"),
        boundary: date(d),
    }
}
fn target(a: &mut Act, x: Key) {
    a.target = x.clone();
    a.incidence[0].endpoint = x;
}
fn write(a: &mut Act, who: &str) {
    a.author = actor(who);
    a.source = actor(who);
}
fn links(a: &mut Act, names: &str) {
    a.act_references = names.chars().map(|n| act(&n.to_string())).collect();
}
#[rustfmt::skip]
fn attributes(id:char)->(&'static str,&'static str){
    match id {
        'h'|'k'|'g'=>("Registration",""),   'b'|'e'=>("Bid","1 1"),
        'a'|'c'=>("Accept","1/4 1/4"),       'u'=>("Accept","1/16 1/16"),
        'r'|'q'=>("Ratify","1 1"),           's'=>("Ratify","1/2 1/2"),
        'd'=>("Ratify","1 1/4"),             'm'=>("Withdraw",""),
        'n'=>("Rescind",""),                  _=>panic!("{id}"),
    }
}

#[rustfmt::skip]
fn letter(id:&str,day:&Key,written:&Key,pair:bool)->Act {
    let (writer,end,refs)=match id {
        "h"=>("S",profile("S"),""),
        "k"=>("B",profile("B"),""),
        "g"=>("C",profile("C"),""),
        "a"|"c"=>("S",actor("B"),"b"),
        "s" if pair=>("B",actor("S"),"bc"),
        "r"|"s"|"q"=>("B",actor("S"),"ba"),
        "m"=>("B",node("I"),"b"),
        "n"=>("S",node("I"),"ba"),
        "u"=>("B",actor("C"),"er"),
        "d"=>("C",actor("B"),"eu"),
        _=>("B",node("O"),""),
    };
    let (family,xy)=attributes(id.chars().next().unwrap());
    let mut a=if family=="Registration"{registration(id,writer,writer)}
        else{row(id,family,if family=="Bid"{"I O"}else{"I"},xy)};
    write(&mut a,writer);
    if a.incidence.len()==1 {target(&mut a,end);}
    links(&mut a,refs);
    a.completion=Completion::Complete(written.clone());
    for x in &mut a.mandatory { x.value.boundary=day.clone();x.value.vintage=written.clone(); }
    a
}

// Set both dates on the declarations, including the representation limits.
#[rustfmt::skip]
fn dates(c:&mut Causes,day:&Key,next:&Key) {
    let set=|v:&mut Value,at:&Key|{v.boundary=at.clone();v.vintage=at.clone();};
    c.frame.current=day.clone();
    c.frame.successor=next.clone();
    set(supplied(c),day);
    let (present,controller,standing)=(&mut c.present,&mut c.controller,&mut c.standing_rules);
    present.boundary=day.clone();
    present.representation.boundary=day.clone();
    controller.next_boundary=next.clone();
    controller.next_representation.boundary=next.clone();
    for v in [&mut controller.next_numeraire,&mut controller.next_representation.limit]{set(v,next);}
    for v in [
        &mut present.numeraire,&mut present.wall,&mut present.policy,&mut present.capacity,&mut present.representation.limit,
        &mut controller.floor,&mut controller.full_strength,&mut controller.deadband,&mut controller.absolute_cap,
        &mut controller.relative_cap,&mut standing.self_base,&mut standing.depth,&mut standing.margin,
    ]{set(v,day);}
    for x in &mut standing.coordinates{set(&mut x.lower,day);set(&mut x.upper,day);}
    for x in &mut standing.masses{set(&mut x.value,day);}
    for x in standing.weights.iter_mut().chain(&mut standing.parameters){set(&mut x.value,day);}
    for v in standing.depth_masses.iter_mut().chain(&mut standing.hop_shape).chain(&mut standing.rungs){set(v,day);}
    for x in &mut c.entering.gross{set(&mut x.amount,day);}
    for x in &mut c.entering.prior_amounts{set(&mut x.gross,day);set(&mut x.debit,day);}
}

#[rustfmt::skip]
fn epoch(id:&str)->Causes {
    let mut c=now();
    let (today,next,limit,past,current,seller,buyer)=match id {
        "Wait"=>("t","v","4","","hkba","43/37","80/37"),
        "Sale"|"NoEvent"|"Other"|"Negative"=>("v","x","4","hkba","rs","43/37","160/37"),
        "Later"=>("x","y","4","hkbars","q","80/37","2003/370"),
        "Pair"|"Again"=>("t","v","7","","hkbacrs","120/37","160/37"),
        "Split"=>("v","x","4","hkbar","cs","120/37","160/37"),
        "Carried"=>("x","y","4","hkbarcs","q","120/37","200/37"),
        "Start"=>("t","v","4","","kb","","80/37"),
        "Empty"=>("t","v","4","","","",""),
        "Both"=>("t","v","6","","hkbear","80/37","160/37"),
        "Zero"=>("t","v","5","","hkbar","6/37","120/37"),
        "Short"=>("t","v","5","","hkbar","5/37","120/37"),
        "Self"=>("t","v","4","","kbar","","160/37"),
        "Join"=>("v","x","4","kb","har","80/37","120/37"),
        "Resale"=>("t","v","9","","hkgbearud","43/37","160/37"),
        _=>panic!("{id}"),
    };
    let (day,tomorrow)=(date(today),date(next));
    c.present.capacity=count(limit);
    if id=="Later"{sound::set_price(&mut c,"33/370");}
    c.frame.anchors.clear();
    let ingress=&mut c.entering;
    ingress.gross.clear();
    for (who,entry,sum) in [("S","h",seller),("B","k",buyer),("C","g",if id=="Resale"{"120/37"}else{""})] {
        if !sum.is_empty(){c.frame.anchors.push(anchor(who,who,entry));ingress.gross.push(gross(who,sum));}
    }
    let paired=matches!(id,"Pair"|"Again"|"Split"|"Carried");
    let today_act=|code:char|letter(&code.to_string(),&day,&day,paired);
    ingress.current=current.chars().map(today_act).collect();
    ingress.prior=past.chars().map(|code|{
        let recent=matches!((id,code),("Later",'r'|'s')|("Carried",'c'|'s'));
        letter(&code.to_string(),&day,&date(if recent{"v"}else{"t"}),paired)
    }).collect();
    ingress.prior_amounts=match id{
        "Later"=>vec![prior("B","160/37","12/37"),prior("S","43/37","6/37")],
        "Split"=>vec![prior("B","120/37","9/37"),prior("S","80/37","6/37")],
        "Carried"=>vec![prior("B","160/37","12/37"),prior("S","120/37","9/37")],
        "Join"=>vec![prior("B","80/37","6/37")],
        _ if !past.is_empty()=>vec![prior("B","80/37","6/37"),prior("S","43/37","6/37")],
        _=>vec![],
    };
    let sale=event("a","r",today);
    match id{
        "Wait"|"NoEvent"|"Empty"|"Start"=>{},
        "Other"=>ingress.new_settlements.push(event("a","s","v")),
        "Later"=>ingress.persistent_settlements.push(event("a","r","v")),
        "Pair"|"Again"=>{ingress.new_settlements=vec![sale,event("c","s","t")];if id=="Again"{links(&mut ingress.current[4],"br");links(&mut ingress.current[6],"bac");}},
        "Split"=>{ingress.persistent_settlements.push(event("a","r","t"));ingress.new_settlements.push(event("c","s","v"));},
        "Carried"=>ingress.persistent_settlements=vec![event("a","r","t"),event("c","s","v")],
        "Both"=>{ingress.current[3].incidence[0].endpoint=key(4,"J");links(&mut ingress.current[4],"be");links(&mut ingress.current[5],"bea");ingress.new_settlements.push(sale);},
        "Self"=>{write(&mut ingress.current[2],"B");target(&mut ingress.current[3],actor("B"));ingress.new_settlements.push(Settlement{seller:actor("B"),..sale});},
        "Resale"=>{write(&mut ingress.current[4],"C");ingress.new_settlements=vec![sale,Settlement{seller:actor("B"),buyer:actor("C"),..event("u","d","t")}];},
        _=>ingress.new_settlements.push(sale),
    }
    if id=="Negative"{ingress.prior[3].mandatory[0].value.number=fraction("-1/4");}
    if matches!(id,"Zero"|"Short"){ingress.current[4].mandatory[0].value.number=fraction("0");}
    dates(&mut c,&day,&tomorrow);
    c
}

/// Claim: Both families require a single actor and two named numbers (´tab:pnacts:families´).
/// Evidence: Change either projection alone, at each end of the history.
/// ´claim:pntrade:sale-columns´
/// ´test:unit:sale-columns´
#[test]
#[rustfmt::skip]
fn sale_columns() {
    let mut runs=Runs::default();
    for (epoch_name,old,i,f,x,written) in [
        ("Wait",false,3,"Accept","B","t"),("Sale",true,3,"Accept","B","t"),
        ("Sale",false,0,"Ratify","S","v"),("Later",true,4,"Ratify","S","v"),
    ]{
        let base=epoch(epoch_name);
        let fail=|c:&Causes,tail,reason,p:Proof|refuse(c,old,i,tail,reason,p);
        let amount=|s|Value{vintage:date(written),..ratio(s,&base.frame.current)};
        let mut run=|id,edit:&dyn Fn(&mut Act)->(&'static str,&'static str,Proof)|runs.row(id,||{
            let mut c=base.clone();
            let (tail,reason,p)=edit(ca(&mut c,old,i));
            fail(&c,tail,reason,p);
        });
        run("NoLeg",&|a|("incidence","missing",leg(a.incidence.remove(0))));
        run("TwoLegs",&|a|{let mut l=a.incidence[0].clone();l.position=1;a.incidence.push(l.clone());("incidence","extra",leg(l))});
        run("OtherEnd",&|a|{a.incidence[0].endpoint=a.author.clone();("incidence.endpoint","endpoint",incident(a.incidence[0].clone(),One(K(a.target.clone()))))});
        run("OtherPlace",&|a|{a.incidence[0].position=1;("incidence.position","position",leg(a.incidence[0].clone()))});
        for tag in (0..=16).filter(|i|*i!=1){
            run("EndKind",&|a|{target(a,key(tag,x));("target","kind",one(key(tag,x)))});
        }
        run("OneAlone",&|a|{a.target=profile(x);("target","kind",one(profile(x)))});
        run("OneAlone",&|a|{a.incidence[0].endpoint=profile(x);("incidence.endpoint","kind",incident(a.incidence[0].clone(),One(K(profile(x)))))});
        for role in ["A","T"]{
            run("OtherRole",&|a|{let l=&mut a.incidence[0];l.role=key(6,role);("incidence.role","name",leg(l.clone()))});
        }
        for (j,n) in ["comfort","equity"].into_iter().enumerate(){
            run("Less",&|a|{a.mandatory.remove(j);("mandatory","missing",coord(f,n))});
            for v in ["2","-2"]{
                run("Outside",&|a|{a.mandatory[j].value.number=fraction(v);("mandatory","range",bounds(f,n,v,amount))});
            }
        }
        run("None",&|a|{a.mandatory.clear();("mandatory","missing",coord(f,"comfort"))});
        run("More",&|a|{a.mandatory.push(Named{name:name("effort"),value:amount("1")});("mandatory","extra",coord(f,"effort"))});
    }
    runs.finish();
}

fn omit(c: &mut Causes, i: usize) {
    c.standing_rules.families.truncate(i);
    c.standing_rules.coordinates.truncate(21 + (i - 17) * 2);
    c.standing_rules.masses.truncate(i);
}
/// Claim: Even an unused family must be declared in Full (´dec:pnacts:declared´).
/// Evidence: Remove the last rows independently of the acts.
/// ´claim:pntrade:sale-profile´
/// ´test:unit:sale-profile´
#[test]
#[rustfmt::skip]
fn sale_profile() {
    let mut runs=Runs::default();
    let gap=|c:&Causes,field|stop(c,&record(c),field,None,"missing",(None,Row));
    let setting=|c:&Causes,field,i,x|stop(c,&record(c),field,Some(i),"setting",(None,One(Operand::Number(fraction(x)))));
    for id in ["Sale","Start"]{
        runs.row("NoneOfTwo",||{let mut c=epoch(id);omit(&mut c,17);gap(&c,"standing_rules.families[Accept]");});
        runs.row("NoMass",||{let mut c=epoch(id);c.standing_rules.masses.truncate(17);stop(&c,&record(&c),"standing_rules.masses[Accept]",None,"range",defects::mass_sum("0",&c.frame.current));});
    }
    runs.row("NoMass",||{let mut c=epoch("Empty");c.standing_rules.masses.pop();stop(&c,&record(&c),"standing_rules.masses[Ratify]",None,"range",defects::mass_sum("0",&c.frame.current));});
    runs.row("RatifyMissing",||{let mut c=epoch("Empty");omit(&mut c,18);gap(&c,"standing_rules.families[Ratify]");});

    runs.row("HalfMass",||for i in [17,18]{let mut c=epoch("Empty");c.standing_rules.masses[i].value=ratio("1/2",&date("t"));stop(&c,&record(&c),if i==17{"standing_rules.masses[Accept]"}else{"standing_rules.masses[Ratify]"},None,"range",defects::mass_sum("1/2",&c.frame.current));});
    runs.row("NarrowClip",||for i in 21..=24{
        let mut c=epoch("Empty");c.standing_rules.coordinates[i].lower=ratio("0",&date("t"));setting(&c,"standing_rules.coordinates.lower",u32::try_from(i).unwrap(),"0");
        let mut c=epoch("Empty");c.standing_rules.coordinates[i].upper=ratio("1/2",&date("t"));setting(&c,"standing_rules.coordinates.upper",u32::try_from(i).unwrap(),"1/2");
    });
    runs.row("NoName",||{let mut c=epoch("Empty");c.standing_rules.coordinates.pop();gap(&c,"standing_rules.coordinates[Ratify,equity]");});
    let reference="standing_rules.families[Reference]";
    runs.row("ByAct",||for id in ["a","r"]{
        let mut c=epoch("Wait");small(&mut c.standing_rules);c.entering.current.truncate(2);
        let mut a=letter(id,&date("t"),&date("t"),false);links(&mut a,"");c.entering.current.push(a);gap(&c,reference);
    });
    runs.row("ByProfile",||for clips in [true,false]{
        let mut c=epoch("Empty");let full=c.standing_rules.clone();small(&mut c.standing_rules);
        if clips{c.standing_rules.families.push(name("Accept"));c.standing_rules.coordinates.extend_from_slice(&full.coordinates[21..23]);}
        else{c.standing_rules.masses.push(full.masses[18].clone());}
        gap(&c,reference);
    });
    runs.finish();
}
