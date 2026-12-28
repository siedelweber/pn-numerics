//! Cause edits applied separately to both supplied lists (´dec:pnfirst:order´).
use super::*;
use inputs::{act, actor, identities, name, note, profile, registration, s};
use large::zeros;

fn opinion(c: &mut Causes, id: &str, author: &str, target: &str, polarity: &str, reaction: &str) {
    let mut row = registration(id, author, target);
    row.family = name("Opinion");
    row.mandatory = vec![note("polarity", polarity), note("reaction", reaction)];
    row.act_references = vec![act("a"), act("b")];
    row.profile_references = vec![profile("PA"), profile("PB")];
    c.entering.current.push(row);
}

fn member<'a>(c: &'a mut Causes, id: &str) -> &'a mut Act {
    c.entering.current.iter_mut().find(|row| row.identity == act(id)).unwrap()
}

fn order(c: &mut Causes, ids: &[&str]) {
    assert_eq!(ids.len(), c.entering.current.len());
    c.entering.current = ids.iter().map(|id| member(c, id).clone()).collect();
}

#[rustfmt::skip]
pub(super) fn parent(id: &str) -> &'static str {
    match id {
        "F1" | "F2" | "F3" | "F4" | "F5" | "F6" | "F7" | "F8" | "F9" | "F10" | "F11" | "F12" | "F13" | "F14" | "F15" | "F16" | "F18" | "F20" | "F21" | "F22" | "F23" | "H-P4" | "H-P5" | "H-P6" | "H-P7" | "H-P19" | "H-P20" | "H-P26" | "H-P27" | "H-X1" | "H-X3" | "H-X4" | "H-X6" | "H-X7" | "H-X9" => "H1",
        "F32" | "F25" | "F33" => "F24",
        "H-P1" | "H-P2" | "H-P3" | "H-P21" => "U2",
        "H-P8" | "H-P9" | "H-P10" | "H-P22" | "H-P23" => "U1",
        "H-P11" | "H-P12" | "H-P13" | "H-P14" | "H-P15" | "H-P17" | "H-P18" | "H-P24" => "F27",
        "H-P16" => "F29",
        "H-P25" => "S14",
        "H-X2" | "H-X5" => "H11",
        _ => "R",
    }
}

pub(super) fn sides(id: &str, c: &mut Causes, r: &mut Record) {
    match id {
        "H11" => {
            order(&mut r.causes, &["b", "a", "e", "c", "d"]);
            member(&mut r.causes, "c").act_references = vec![act("b"), act("a")];
            member(&mut r.causes, "d").profile_references = vec![profile("PB"), profile("PA")];
        }
        "H16" => member(&mut r.causes, "d").mandatory.reverse(),
        "H-P10" => r.attempts.clear(),
        "H-P21" => member(&mut r.causes, "c").mandatory.push(note("reaction", "1")),
        "H-P22" => member(&mut r.causes, "c").mandatory[1].value.number = fraction("0"),
        "H-X1" => member(&mut r.causes, "c").mandatory[1].value.number = fraction("-1/2"),
        "H-X2" => drop(member(&mut r.causes, "d").mandatory.remove(1)),
        "H-X3" => member(&mut r.causes, "c").mandatory[0].value.number = fraction("3/2"),
        "H-X4" => {
            member(&mut r.causes, "c").mandatory[0].value.number = fraction("0");
            member(&mut r.causes, "c").mandatory[1].value.number = fraction("1");
        }
        "H-X5" => {
            order(&mut r.causes, &["c", "a", "b", "e", "d"]);
            member(&mut r.causes, "c").mandatory[1].value.number = fraction("1/2");
        }
        "H-X6" => member(&mut r.causes, "c").contextual.push(note("reaction", "0")),
        "H-X7" => member(&mut r.causes, "c").mandatory[1].value.vintage = s(),
        "H-X9" => member(c, "c").mandatory[0].value.number = fraction("3/2"),
        _ => {}
    }
}

#[rustfmt::skip]
pub(super) fn edit(id: &str, c: &mut Causes) {
    match id {
        "H1" => opinion(c, "c", "A", "PB", "1", "0"),
        "H2" => {
            opinion(c, "c", "A", "PB", "0", "1");
            opinion(c, "d", "A", "PB", "0", "1");
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        "H3" => opinion(c, "c", "A", "PB", "-1", "-1/2"),
        "H4" => opinion(c, "c", "A", "PB", "-1", "1/2"),
        "H5" => opinion(c, "c", "A", "PA", "1", "1"),
        "H6" => opinion(c, "c", "A", "PC", "1", "1"),
        "H7" => {
            opinion(c, "c", "A", "PB", "1", "1");
            opinion(c, "d", "A", "PB", "1", "-1");
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        "H8" => {
            opinion(c, "c", "A", "PB", "1", "1");
            opinion(c, "d", "A", "PB", "1", "-1");
            opinion(c, "e", "A", "PB", "-1", "-1");
            c.entering.completed[0].amount.number = fraction("160/37");
            c.present.capacity.number = fraction("5");
            order(c, &["e", "b", "d", "a", "c"]);
        }
        "H9" => {
            identities(c, &["b", "d"]);
            opinion(c, "a", "A", "PB", "1", "0");
            opinion(c, "c", "A", "PB", "1", "0");
            member(c, "a").act_references = vec![act("b"), act("d")];
            member(c, "c").act_references = vec![act("b"), act("d")];
            order(c, &["d", "c", "b", "a"]);
        }
        "H10" => {
            drop(c.entering.current.remove(1));
            drop(c.frame.anchors.remove(1));
            drop(c.entering.completed.remove(1));
            opinion(c, "c", "A", "PA", "1/2", "1");
            opinion(c, "d", "A", "PA", "-1/2", "-1");
            opinion(c, "e", "A", "PC", "1", "1/3");
            member(c, "c").act_references = vec![act("a")];
            member(c, "d").act_references = vec![act("a"), act("c")];
            member(c, "e").act_references = vec![act("a")];
            member(c, "c").profile_references = vec![profile("PA")];
            member(c, "d").profile_references = vec![profile("PA")];
            member(c, "e").profile_references = vec![profile("PC")];
            c.entering.completed[0].amount.number = fraction("234/37");
        }
        "H11" => {
            opinion(c, "c", "B", "PC", "1/3", "-1/2");
            opinion(c, "d", "A", "PC", "1/2", "1/3");
            opinion(c, "e", "A", "PB", "-1/2", "1");
            c.entering.completed[0].amount.number = fraction("83/37");
            c.entering.completed[1].amount.number = fraction("117/37");
            c.present.capacity.number = fraction("5");
            order(c, &["e", "d", "b", "c", "a"]);
            c.entering.completed.reverse();
        }
        "H12" => {
            opinion(c, "c", "A", "PB", "0", "1");
            opinion(c, "d", "A", "PB", "0", "1");
            opinion(c, "e", "A", "PB", "0", "-1");
            c.entering.completed[0].amount.number = fraction("160/37");
            c.present.capacity.number = fraction("5");
        }
        "H13" => {
            opinion(c, "c", "A", "PB", "-1", "0");
            opinion(c, "d", "A", "PB", "-1", "0");
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        "H14" => {
            opinion(c, "c", "A", "PB", "0", "-1");
            opinion(c, "d", "A", "PB", "0", "-1");
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        "H15" => {
            opinion(c, "c", "A", "PB", HALF_STEP, "0");
            opinion(c, "d", "A", "PB", NEG_HALF_STEP, "0");
            c.entering.completed[0].amount.number = fraction("83/37");
            order(c, &["d", "b", "c", "a"]);
        }
        "H16" => {
            opinion(c, "c", "A", "PB", "-1/3", "1/4");
            opinion(c, "d", "A", "PB", "1/2", "-3/4");
            member(c, "c").contextual.push(note("reaction", "2"));
            member(c, "d").act_references = vec![act("c")];
            member(c, "c").mandatory.reverse();
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        "H17" => {
            opinion(c, "c", "A", "PB", "1", "0");
            c.entering.current.push(registration("d", "A", "PA"));
            member(c, "d").act_references = vec![act("a")];
            c.entering.completed[0].amount.number = fraction("83/37");
        }
        _ => fault(id, c),
    }
}

#[rustfmt::skip]
fn fault(id: &str, c: &mut Causes) {
    match id {
        "F1" => drop(member(c, "c").mandatory.remove(0)),
        "F2" => drop(member(c, "c").mandatory.remove(1)),
        "F3" => member(c, "c").mandatory.push(note("Other", "0")),
        "F4" => member(c, "c").mandatory.push(note("polarity", "1")),
        "F5" => c.entering.current.push(c.entering.current[2].clone()),
        "F6" => member(c, "c").mandatory[0].value.number = fraction("3/2"),
        "F7" => member(c, "c").mandatory[0].value.number = fraction("-4/3"),
        "F8" => member(c, "c").mandatory[1].value.number = fraction("5/4"),
        "F9" => member(c, "c").mandatory[1].value.number = fraction("-7/6"),
        "F10" | "H-P3" => member(c, "c").mandatory[0].value.number = fraction("2/2"),
        "F11" => member(c, "c").mandatory[1].value.quantity = Quantity::Count,
        "F12" => member(c, "c").mandatory[0].value.boundary = s(),
        "F13" => member(c, "c").mandatory[1].value.vintage = s(),
        "F14" => member(c, "c").mandatory[0].value.number = fraction(TOO_WIDE),
        "F15" => member(c, "c").mandatory[1].value.number = oversized(),
        "F16" => member(c, "c").incidence[0].endpoint = profile("PA"),
        "F18" => c.frame.anchors[0].registration = act("c"),
        "F20" => {
            member(c, "c").contextual.push(note("reaction", "1"));
            member(c, "c").contextual[0].value.boundary = s();
        }
        "F21" => {
            drop(member(c, "c").mandatory.remove(0));
            member(c, "c").contextual.push(note("polarity", "1"));
        }
        "F22" => member(c, "c").mandatory[0].name = key(8, "polarity"),
        "F23" => member(c, "c").mandatory[1].name = key(9, "reaction"),
        "F32" => drop(member(c, "d").mandatory.remove(1)),
        "F24" => {
            opinion(c, "c", "A", "PB", "1", "0");
            opinion(c, "d", "A", "PB", "0", "1");
            order(c, &["d", "b", "a", "c"]);
            c.frame.anchors.reverse();
        }
        "F25" => c.entering.completed[0].amount.number = fraction("9/37"),
        "F26" => {
            opinion(c, "c", "B", "PA", "1/2", "1/3");
            c.entering.completed[1].amount.number = fraction("6/37");
            c.entering.completed.reverse();
        }
        "F27" => {
            opinion(c, "c", "A", "PB", SMALL, "0");
            opinion(c, "d", "A", "PB", NEIGHBOR, "0");
        }
        "F28" => {
            opinion(c, "c", "A", "PB", "0", SMALL);
            opinion(c, "d", "A", "PB", "0", NEIGHBOR);
            order(c, &["d", "b", "a", "c"]);
        }
        "F29" => {
            opinion(c, "c", "B", "PA", SMALL, "0");
            opinion(c, "d", "B", "PA", NEIGHBOR, "0");
        }
        "F33" => {
            order(c, &["b", "a", "d", "c"]);
            member(c, "d").mandatory[1].value.number = fraction("1/100");
        }
        _ => competition(id, c),
    }
}

#[rustfmt::skip]
fn competition(id: &str, c: &mut Causes) {
    match id {
        "H-P1" => member(c, "c").target = actor("B"),
        "H-P2" => member(c, "c").incidence[0].role = key(6, "Other"),
        "H-P4" => {
            member(c, "c").mandatory[0].value.number = fraction(TOO_WIDE);
            member(c, "c").mandatory[1].value.number = fraction("2/2");
        }
        "H-P5" => {
            member(c, "c").mandatory[0].value.number = fraction("2");
            member(c, "c").mandatory[1].value.number = fraction("-2");
        }
        "H-P6" => member(c, "c").mandatory.clear(),
        "H-P7" => {
            member(c, "c").mandatory[0].value.number = fraction("3/2");
            opinion(c, "d", "A", "PB", "-1/2", "0");
        }
        "H-P8" => member(c, "c").source = actor("B"),
        "H-P9" => c.present.capacity.number = fraction("2"),
        "H-P11" => {
            opinion(c, "e", "A", "PB", NEG_SMALL, "0");
            c.present.capacity.number = fraction("5");
            order(c, &["e", "c", "a", "b", "d"]);
        }
        "H-P12" => {
            member(c, "c").mandatory[1].value.number = fraction(SMALL);
            member(c, "d").mandatory[1].value.number = fraction(NEIGHBOR);
            member(c, "c").mandatory.reverse();
            member(c, "d").mandatory.reverse();
        }
        "H-P13" => {
            member(c, "c").mandatory[1].value.number = fraction(SMALL);
            member(c, "d").mandatory[1].value.number = fraction(NEIGHBOR);
            member(c, "d").mandatory[0].value.number = fraction("0");
            opinion(c, "e", "A", "PB", NEIGHBOR, "0");
            c.present.capacity.number = fraction("5");
        }
        "H-P14" => {
            member(c, "c").target = profile("PC");
            member(c, "c").incidence[0].endpoint = profile("PC");
            member(c, "d").target = profile("PC");
            member(c, "d").incidence[0].endpoint = profile("PC");
            opinion(c, "e", "A", "PB", "1", "1");
            c.present.capacity.number = fraction("5");
        }
        "H-P15" => {
            member(c, "c").target = profile("P0");
            member(c, "c").incidence[0].endpoint = profile("P0");
            member(c, "d").target = profile("P0");
            member(c, "d").incidence[0].endpoint = profile("P0");
            opinion(c, "e", "A", "PB", "1", "1");
            c.present.capacity.number = fraction("5");
        }
        "H-P16" => {
            opinion(c, "e", "A", "PB", "1", "1");
            c.present.capacity.number = fraction("5");
            c.entering.completed.reverse();
        }
        "H-P17" => {
            member(c, "c").mandatory[0].value.number = fraction("1");
            member(c, "c").mandatory[1].value.number = fraction(SMALL);
            member(c, "d").mandatory[0].value.number = fraction("1");
            member(c, "d").mandatory[1].value.number = fraction(NEIGHBOR);
        }
        "H-P18" => c.entering.completed[0].amount.number = fraction("8/37"),
        "H-P19" => {
            member(c, "c").mandatory[0].value.number = fraction(TOO_WIDE);
            member(c, "c").mandatory[0].value.boundary = s();
            order(c, &["c", "a", "b"]);
        }
        "H-P20" => {
            member(c, "c").mandatory[0].value.number = fraction(TOO_WIDE);
            member(c, "c").mandatory[1].value.number = oversized();
        }
        "H-P23" => member(c, "c").family = key(7, "Other"),
        "H-P24" => {
            member(c, "c").mandatory[0].value.number = fraction("3/2");
            member(c, "d").mandatory[0].value.number = fraction("-1/2");
            member(c, "c").mandatory[1].value.number = fraction(SMALL);
            member(c, "d").mandatory[1].value.number = fraction(NEIGHBOR);
            order(c, &["d", "b", "a", "c"]);
        }
        "H-P25" => {
            c.entering.completed[0].amount.number = fraction(large::P25_A);
            opinion(c, "c", "A", "PB", "1", "1");
        }
        "H-P26" => {
            member(c, "c").mandatory[0].value.number = fraction("3/2");
            member(c, "c").act_references = vec![act("a"), act("b"), act("z")];
        }
        "H-P27" => {
            drop(member(c, "c").mandatory.remove(1));
            member(c, "c").mandatory.push(note("Other", "0"));
        }
        _ => {}
    }
}

// 2^4096 has one bit more than a component may have (´req:pnfirst:reserve´).
pub(super) const TOO_WIDE: &str = concat!(
    "1044388881413152506691752710716624382579964249047383780384233483283953907971557456848826811934997558",
    "3408901067144392628379875734381857936072632360878513652779459569765437099983403615901343837183144280",
    "7001185594622637631883939771274567233468434458661749680790870580370407128404874011860911446797778359",
    "8029006686938976881787785946905630190260940599579453432823469303026696443059025015972399867714215541",
    "6938355598852914863182379144344967340878118726394964751001890413490084170616750936683338505510329720",
    "8826955076998361636941193301521379682583718809183365675122131849284636812555022599830041234478486259",
    "5674492194617023806505913245610825731835380087608622102834270197698202313169017678006675195485079921",
    "6364193702853751247840149071591354599827905133996115517942711068311340905842728842797915548497829543",
    "2353451706522326906139490598769300212296339568778287894844061600741294567491982305057164237715481632",
    "1380631045902916136926708342856440730447899971901781465763473223850267253059899795996090799469201774",
    "6248177184498674556592501783290704731194331655508075682218465717463732968849128195203174570024409266",
    "1691087414838507841192980452298185733897764810312608590300130241346718972667321649151113160292078173",
    "8033436090243804708340403154190336",
);

// 1/2^4095, whose denominator has 4096 bits.
macro_rules! half_step {
    () => {
        concat!(
            "1/52219444070657625334587635535831219128998212452369189019211674164197695398577872842441340596749877",
            "9170445053357219631418993786719092896803631618043925682638972978488271854999170180795067191859157214",
            "0350059279731131881594196988563728361673421722933087484039543529018520356420243700593045572339888917",
            "9901450334346948844089389297345281509513047029978972671641173465151334822152951250798619993385710777",
            "0846917779942645743159118957217248367043905936319748237550094520674504208530837546834166925275516486",
            "0441347753849918081847059665076068984129185940459168283756106592464231840627751129991502061723924312",
            "9783724609730851190325295662280541286591769004380431105141713509884910115658450883900333759774253996",
            "0818209685142687562392007453579567729991395256699805775897135553415567045292136442139895777424891477",
            "1617672585326116345306974529938465010614816978438914394742203080037064728374599115252858211885774081",
            "6069031552295145806846335417142822036522394998595089073288173661192513362652994989799804539973460088",
            "7312408859224933727829625089164535236559716582775403784110923285873186648442456409760158728501220463",
            "3084554370741925392059649022614909286694888240515630429515006512067335948633366082457555658014603908",
            "69016718045121902354170201577095168",
        )
    };
}
const HALF_STEP: &str = half_step!();
const NEG_HALF_STEP: &str = concat!("-", half_step!());

// 10^632 and its successor have no common factor. Each has 2100 bits, but the sum of 1/10^632 and
// 1/(10^632 + 1) needs a denominator of 4199 (´req:pnfirst:reserve´).
const SMALL: &str = concat!("1/1", zeros!(600), "00000000000000000000000000000000");
const NEG_SMALL: &str = concat!("-1/1", zeros!(600), "00000000000000000000000000000000");
const NEIGHBOR: &str = concat!("1/1", zeros!(600), "00000000000000000000000000000001");
