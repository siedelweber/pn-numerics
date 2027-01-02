# Calling the library · `guide:pnapi:calls`

**Overview (Two questions)** · `preview:pnapi:use` An epoch is one of the fixed steps in which the Peer Network settles what its acts cost, who stands where and what an act costs next. `pn_numerics` answers two questions about one epoch. `evaluate` takes the facts and says who stands where, whether the epoch may be written and what an act costs next. `check` takes the same facts and a record and says whether the record is right. Whoever writes an epoch calls both. Whoever checks a published one calls `check` alone. Start from (`listing:pnapi:example`), put your own facts in place of the example’s (`tab:pnapi:yours`) and do what (`tab:pnapi:outcomes`) says for the answer. The rest is for looking things up. See (`tab:pnapi:pieces`) for the remaining work.

**Definition (The two calls)** · `def:pnapi:calls` `Causes` are the facts that determine an epoch. `Record` is the claim about it that somebody else can check. `Limits` say what you are willing to spend. Each call borrows its inputs unchanged and returns a `Reply`, which holds the answer as `result` and the bill as `receipt`. Neither reads a file, a clock or the environment (`rule:practice:library-ambient-inputs`), (`def:pnfirst:calls`).

**Listing (The two functions)** · `listing:pnapi:calls`

```text
pub fn evaluate(causes: &Causes, limits: Limits) -> Reply<Evaluation>
pub fn check(causes: &Causes, record: &Record, limits: Limits) -> Reply<Judgment>
```

**Procedure (Read the answer)** · `alg:pnapi:read` Match `result` of Evaluate and `result.conclusion` of Check. Only Delivered gives you a record to hand on, and only Valid gives you something to carry into the next epoch (`dec:pniface:verification`). A record holds no schedule. If one was sent along, compare it with the one in Valid, because Check never sees it (`cex:pncase:wall`). After every other outcome nothing moves forward. Do not take another price or go on with the old schedule (`dec:pniface:undelivered`), (`dec:pniface:stop`). Treat an outcome that you do not know in the same way.

**Table (Eight outcomes)** · `tab:pnapi:outcomes`

|Call|Outcome|What it says|What to do|
|----|-------|------------|----------|
|Evaluate|`Delivered`|Every gate passed and the next price is known.|Hand on the record. Keep the schedule only to compare it with Check’s.|
|Evaluate|`Rejected`|The facts are in order, but the epoch may not be written.|Look in the assessment for the comparison that did not pass.|
|Evaluate|`Undelivered`|Every gate passed, but no next price follows.|Read the `Barrier` (`rem:pnapi:grid`).|
|Evaluate|`Stopped`|There is no answer.|Read the fault (`alg:pnapi:diagnosis`).|
|Check|`Valid`|The record follows from your facts.|Carry on its ledger, standings and schedule, and nothing else (`alg:pnapi:carry`).|
|Check|`Invalid`|A defect is proved, in the record or in the facts themselves.|Do not write the epoch. Read the last finding.|
|Check|`Undelivered`|Every gate passed, but no next price follows.|Read the `Barrier`.|
|Check|`NotEstablished`|Check could not decide. This is no verdict on the record, however good the findings look so far.|Read the last finding and the fault, and ask again once the cause is gone.|

## Two epochs of one person · `sec:pnapi:example`

**Example (One registration and a silent epoch)** · `ex:pnapi:example` A registers at t and pays 3/37 out of a gross of 40/37, so 1 remains. Nobody else writes. A has standing 1, W=0 and the wall holds (`alg:pnfirst:hold`). At v nobody acts, and the checked books and schedule of t have become facts (`dec:pniface:carry`). Read `main` and `epoch` first, then `facts`. In `controller` and `standing` the comments say which settings your network declares and which ones you copy. If your own epoch does not get through, the program prints the answer that stopped it. Here both sides know the same facts, so `facts` serves both. In use each side builds them from its own records. Comparing the standings by equality works because all of them are exact here. In general compare each claim on its own terms (`tab:pniface:verification`). The documentation of `evaluate` runs this program as a doctest (`verif:pnapi:boundary`). In packages/numerics/tests/epoch.rs a sender and a receiver go through the same two epochs outside the library, with a record by hand, a wrong wall beside a right record and one refusal of each class that an input reaches.

**Listing (From t through v)** · `listing:pnapi:example`

```rust
use pn_numerics::*;
use Relation::{GreaterEqual as Ge, LessEqual as Le};

fn main() {
    let (books, next) = epoch(None);
    let (later, _) = epoch(Some((&books, &next)));
    assert!(later.acts.is_empty());
    assert_eq!(later.total.debit.number.0, "3/37");
}

// Propose an epoch, check the record and return only what Check recovered.
fn epoch(last: Option<(&Ledger, &Schedule)>) -> (Ledger, Schedule) {
    let made = evaluate(&facts(last), limits());
    let (assessment, proposed, record) = match made.result {
        Evaluation::Delivered { assessment: a, schedule: b, record: c, .. } => (a, b, c),
        other => panic!("{other:?}"),
    };
    // Never pass `&record.causes.0` here. That would compare the record with itself.
    let checked = check(&facts(last), &record, limits());
    let (books, people, next) = match checked.result.conclusion {
        Conclusion::Valid { ledger: a, standing: b, schedule: c, .. } => (a, b, c),
        other => panic!("{other:?} {:?}", checked.result.findings.last()),
    };
    // Compare what came from Evaluate with what Check recovered, and drop it.
    let AfterSolvency::Judged(gates) = &assessment.admission else { panic!("no standings") };
    assert_eq!(assessment.ledger, *books);
    assert_eq!(gates.solution.standing, people);
    assert_eq!(proposed, next);
    assert_eq!(books.total.balance.number.0, "1");
    assert_eq!(next.price.number.0, "3/37");
    (*books, *next)
}

fn limits() -> Limits {
    Limits { read: 1 << 20, storage: 1 << 26, work: 1 << 35 }
}

// Yours: who acted, what came in and what is in force.
fn facts(last: Option<(&Ledger, &Schedule)>) -> Causes {
    let names = if last.is_none() { ["t", "v"] } else { ["v", "x"] };
    let [now, then] = names.map(|name| k(Key::BOUNDARY, name));
    let amount = |n: &str| value(&now, Quantity::Amount(d("U")), n);
    let ratio = |n: &str| value(&now, Quantity::Ratio, n);
    let (person, profile) = (k(Key::ACTOR, "A"), k(Key::PROFILE, "PA"));
    let registration = Act {
        identity: k(Key::ACT, "a"), author: person.clone(), family: d("Registration"),
        source: person.clone(), target: profile.clone(),
        incidence: vec![Incidence {
            role: k(Key::ROLE, "Binary"), endpoint: profile.clone(), position: 0,
        }],
        mandatory: vec![], contextual: vec![], act_references: vec![], profile_references: vec![],
        completion: Completion::Complete(k(Key::BOUNDARY, "t")),
    };
    let mut entering = Entering {
        prior: vec![], current: vec![registration], prior_amounts: vec![],
        gross: vec![Gross { actor: person.clone(), amount: amount("40/37") }],
        persistent_settlements: vec![], new_settlements: vec![],
    };
    let mut present = Present {
        boundary: now.clone(), numeraire: price(&now, "1"), wall: ratio("3/37"),
        price: PriceForm::Supplied(price(&now, "3/37")), policy: ratio("1/2"),
        capacity: value(&now, Quantity::Count, "4"), representation: exact(&now),
    };
    // From the second epoch on, the checked books and schedule are facts with today’s date.
    if let Some((books, next)) = last {
        entering.prior.append(&mut entering.current);
        entering.prior_amounts = books.authors.iter().map(|row| PriorAmounts {
            actor: row.actor.clone(),
            gross: amount(&row.columns.gross.number.0),
            debit: amount(&row.columns.debit.number.0),
        }).collect();
        present.numeraire = next.numeraire.clone();
        present.price = PriceForm::Supplied(next.price.clone());
        present.wall = ratio(&next.wall.number.0);
        present.policy = ratio(&next.policy.number.0);
    }
    Causes {
        frame: Frame {
            math: d("FirstMath"), form: d("FirstRecord"),
            current: now.clone(), successor: then.clone(),
            interpretation: d("I"), unit: d("U"), granularity: Granularity::Rational,
            overrides: vec![],
            anchors: vec![Anchor { actor: person, profile, registration: k(Key::ACT, "a") }],
        },
        entering, present, controller: controller(&now, &then), standing_rules: standing(&now),
    }
}

// How the price moves. Both caps and the deadband are those of your network, and the four fields that begin with `next_` are
// yours. Copy the rest.
fn controller(now: &Key, then: &Key) -> Controller {
    let ratio = |n: &str| value(now, Quantity::Ratio, n);
    Controller {
        law: d("InterimWall"), floor: ratio("3/37"), full_strength: ratio("1"),
        deadband: ratio("1/20"), absolute_cap: ratio("1/100"), relative_cap: ratio("1/10"),
        rules: vec![rule("deadband", Le), rule("absolute-cap", Le), rule("relative-cap", Le),
                    rule("floor", Ge), rule("policy", Le)],
        next_boundary: then.clone(), next_numeraire: price(then, "1"),
        next_representation: exact(then), next_policy: NextPolicy::Carry,
    }
}

// How standings are calculated. The name P is yours. The domains with their weights, the shares, which total one in each
// family, the own base, a margin from 5/4 on and the rungs between 1 and 0 are those of your network. Copy the rest.
fn standing(now: &Key) -> StandingRules {
    let ratio = |n: &str| value(now, Quantity::Ratio, n);
    let families = vec![d("Registration"), d("Opinion")];
    StandingRules {
        identity: d("P"),
        masses: families.iter().map(|family| Mass {
            family: family.clone(), domain: k(Key::DOMAIN, "X"), value: ratio("1"),
        }).collect(),
        families,
        coordinates: ["polarity", "reaction"].map(|name| Coordinate {
            family: d("Opinion"), name: d(name), lower: ratio("-1"), upper: ratio("1"),
        }).to_vec(),
        weights: vec![Named { name: k(Key::DOMAIN, "X"), value: ratio("1") }],
        self_base: ratio("1"), activation: d("ClampedModel"),
        parameters: vec![Named { name: d("e"), value: ratio("1/400") }],
        gain: d("WallGain"), cap_lemma: d("ReferenceCap"),
        depth: value(now, Quantity::Count, "4"),
        depth_masses: vec![ratio("1/2"), ratio("1/4"), ratio("1/8"), ratio("1/8")],
        hop_shape: vec![ratio("1"), ratio("1/2"), ratio("1/4"), ratio("1/8")],
        rungs: vec![ratio("1"), ratio("0")], margin: ratio("5/4"),
        thresholds: vec![rule("fence", Le), rule("safety", Ge), rule("door", Ge)],
    }
}

fn k(tag: u8, name: &str) -> Key { Key { tag, bytes: name.as_bytes().to_vec() } }
fn d(name: &str) -> Key { k(Key::DECLARATION, name) }
fn rule(name: &str, relation: Relation) -> Rule { Rule { name: d(name), relation } }
fn value(at: &Key, quantity: Quantity, n: &str) -> Value {
    Value { quantity, boundary: at.clone(), vintage: at.clone(), number: Fraction(n.into()) }
}
fn price(at: &Key, n: &str) -> Value { value(at, Quantity::AmountPerAct(d("U")), n) }
fn exact(at: &Key) -> Representation {
    Representation {
        delivery: Delivery::Exact, boundary: at.clone(), unit: d("U"),
        metric: Metric::Price, limit: price(at, "0"), relation: Le,
    }
}
```

**Explanation (What is yours)** · `expl:pnapi:yours` Caps, deadband, margin, domains, weights, shares, own base and the strengths between 1 and 0 are taken as your network declares them (`guide:pnset:settings`). One that is out of its range contradicts the rules of the network and is refused as InvalidRequest (`tab:pnset:tests`). For the other settings there is one supported choice (`dec:pnfirst:settings`), (`tab:pnfirst:names`). Another one is refused as Unsupported, and so is a margin between 1 and 5/4. That says something about this release and nothing against your epoch.

**Table (Yours and to copy)** · `tab:pnapi:yours`

|Group|Yours|Copy as it stands|
|-----|-----|-----------------|
|`frame`|both boundaries, the interpretation, the unit, one anchor for each person with their Profile and Registration|`FirstMath`, `FirstRecord`, `Rational`, no overrides|
|`entering`|everything (`alg:pnapi:causes`)|—|
|`present`|numeraire, wall from 3/37 upwards, policy, capacity, representation. The price is numeraire times wall.|—|
|`controller`|deadband from 0 to below 1, absolute cap above 0, relative cap above 0 and below 1 (`tab:pnset:tests`), next boundary, numeraire, representation and policy|law, floor, full strength, all rules|
|`standing_rules`|its identity, domains with weights from 0 on, shares from 0 on that total one in each family (`conv:pnset:support`), own base above 0, margin from 5/4 on (`cav:pnset:margin`), strengths between 1 and 0 in descending order (`alg:pnwidth:rungs`)|everything else. List the two families of the example or all nineteen (`tab:pnacts:families`).|

**Procedure (Put in your own facts)** · `alg:pnapi:causes` Give each Key the tag of its kind and your own bytes, and write each number as a reduced fraction (`def:pnfirst:fields`). Give each Value what it counts, the boundary at which it is used and the one at which it was declared (`def:pnfirst:subjects`). Supply every act with the legs, coordinates and references of its family (`tab:pnacts:families`) and one event for every completed sale (`dec:pniface:event`). `gross` holds what each person has received since the beginning, also of those who are silent now (`tab:pnsecond:ask`). An empty list says that there is nothing. If you do not know, find out before you ask, because nothing is filled in for you (`def:pniface:subject`). Nothing is sorted, dropped or repaired either. Only `aids` can hold anything without effect (`dec:pniface:optional-aids`). If your facts stand in a document, reading it is still your part (`open:pniface:decoder`).

**Remark (A good epoch without a next price)** · `rem:pnapi:grid` With `Delivery::Exact` an epoch ends Undelivered with `no exact price` whenever its next wall would come from the gain itself, because nothing proves that value rational (`dec:pniface:undelivered`). A wall that holds or moves to the floor or a cap has an exact price. To go on from epoch to epoch declare a grid of allowed prices, now and for the next boundary (`alg:pnwidth:declare`).

## The next epoch · `sec:pnapi:next`

**Procedure (Carry the answer on)** · `alg:pnapi:carry` Take the ledger and the schedule out of Valid and go through (`tab:pnsecond:ask`), which names the source and the date of every new field. The earlier acts come from your own history with their dates, the Registration of each person among them, because the ledger names only the acts of its own epoch. Give the opening amounts, wall and policy today’s date. A coordinate of an earlier act is used today and keeps the vintage at which it was declared (`alg:pnsecond:dates`). Keep the record together with its two editions, because they say how to read it (`dec:pniface:versions`).

**Warning (Mistakes that no answer shows)** · `warn:pnapi:silent` Valid says that the record follows from the causes that you passed. It does not say that they are the real history (`arg:pniface:joins`), (`inv:meaning:caller-authority`). Each of the following mistakes can pass both calls.

**Table (What to do instead)** · `tab:pnapi:silent`

|Mistake|Why nobody notices|Do this instead|
|-------|------------------|---------------|
|Check called with `record.causes.0`, or with causes copied from the record|The copy is compared with itself.|Build the causes from your own records.|
|Ledger or schedule taken from Evaluate or from a page beside the record|Check sees only the causes and the record.|Carry what Valid returned. Compare every copy with it, report a difference and discard the copy (`dec:pniface:verification`).|
|An act or a completed sale missing on both sides|Unless something refers to it, the rest is a history of its own (`tab:pntrade:refusals`).|Supply everything that the network admitted.|
|A wrong gross or a wrong earlier date on both sides|It fits another possible history (`tab:pnsecond:variants`), (`alg:pnsecond:dates`).|Keep amounts and dates with their source.|

## Choosing limits · `sec:pnapi:limits`

**Procedure (Without knowing the size)** · `alg:pnapi:limits` A limit says what you are willing to spend and not what the epoch needs. One that is too small ends the call with `limit` and never makes an answer wrong (`inv:resources:truth-not-budget`). One that is too large costs nothing by itself (`tab:pnfirst:charges`). So start from (`tab:pnapi:limits`). After `limit` read the category in the fault, raise that one and ask again with the same causes. `requested` is the one step that did not fit and not what the rest of the call needs. Each call has its own account (`def:pniface:limits`), so limits meant for the other one do no harm beyond such a stop. Neither call has a default or guesses from the number of people, because only you know what you can spare.

**Table (Three limits)** · `tab:pnapi:limits`

|Limit|Counts|Set it to|First try up to 100 writers|Charged there|
|-----|------|---------|---------------------------|-------------|
|`read`|bytes of the input|the largest input that you accept|`1 << 20`|calculate it (`calc:pnapi:read`)|
|`storage`|bytes, charged from above and not measured|the memory that you can spare|`1 << 26`|22,261,845 and 23,074,403|
|`work`|units of the tariff, not seconds|the time that you will wait|`1 << 35`|14,842,186,521 and 14,806,089,986|

**Explanation (Where the figures come from)** · `expl:pnapi:figures` The last column gives Evaluate and then Check for the largest timed epoch, with 100 writers, one Registration and one Opinion each and no history. They took 17.20 and 16.64 seconds, so that machine did about 0.9 billion units of work in a second. It was shared and under load, and each epoch ran once (`rec:evidence:epoch-times`). A longer history, other strengths, a harder comparison or another round can cost more, so this is a first try and no bound.

**Calculation (Bytes read)** · `calc:pnapi:read` Each field costs 16 bytes and its text (`tab:pnfirst:charges`). With keys of 32 bytes an act with two legs, two coordinates and four references costs 1,042 bytes, and the anchor, gross and opening amounts of a person cost 708. Everything else in the example costs 3,762, and 10,181 with all nineteen families. Each further share of a family costs 96 bytes and its texts, each further weight 80. So 10 KiB and another KiB for each act and each person, past or present, are ample for Evaluate. Check reads the causes and their copy in the record, so double that and add the evidence of the record.

**Explanation (Read the receipt)** · `expl:pnapi:receipt` `usage` is the sum of `phases`, which are preparation, production and verification in this order. Work already includes `child_work`, the part spent by the exact arithmetic (`tab:pnfirst:charges`). Every figure is a charge of the tariff named beside it and no measurement. `Usage` is a type of its own, so that a bill cannot be passed as a limit. The receipt proves nothing about the numbers (`def:pniface:receipts`).

## Reading a refusal · `sec:pnapi:refusal`

**Procedure (Find what was refused)** · `alg:pnapi:diagnosis` After Stopped read the `Fault`. It has the `place`, the `reason` and the `witness`. In Check always read the last finding, which has the same three. A fault in NotEstablished repeats place and reason and adds class and spending, but no witness (`conv:pnfirst:witness`). Only a call whose limits do not even cover the opening has no finding. Read `reason.code()` for the short word and `reason.sentence()` for what is wrong and what to do. Read the optional `reason` of a finding the same way, also where a comparison had nothing to compare. The place follows field names. A bracket holds the missing key, including both family and name for a coordinate. At `standing_rules.masses` it holds the family whose shares do not total one. The record copy starts at `record.causes`. `row` is the position in your list, counted from zero, and `within` names the leg, coordinate or reference inside an act. Each call stops at the first refusal, so correcting it can uncover another. `reached` says how far Check came (`alg:pnfirst:findings`). The exact tests stand in (`tab:pnfirst:reasons`), (`tab:pnfirst:places`), (`tab:pnfirst:tests`), (`tab:pnfirst:stops`), (`tab:pnsecond:tests`), (`tab:pnacts:tests`), (`tab:pntrade:tests`), (`tab:pnset:tests`) and (`tab:pnwidth:price`).

**Explanation (Whose turn it is)** · `expl:pnapi:class` The kind of a fault says who can do something. InvalidRequest means that the facts are malformed or contradict each other. Correct them. Unsupported means that they may be right, but this release cannot calculate them. ResourceExhausted names the limit to raise. PrecisionExhausted names a bound inside the library, so more work alone need not help. Interrupted means that the arithmetic broke off. Ask again. PremiseNotEstablished is not in use yet. BackendFailure is a mistake of the library. Nothing in your facts cures it, so report it with the causes, the record and the receipt.

**Example (Ten changes to a history)** · `ex:pnapi:ten` Start from Return in the history cases and change causes and copy alike. The fields start at `entering`. Evaluate stops in preparation with InvalidRequest and origin Input, or with Unsupported where the last column has U. Check ends Invalid after a finding that is Defective (D) or Contradicted (C), and NotEstablished with the same kind and origin after an Unresolved one (U). The first three fail at Association and the others at Declarations (`tab:pnsecond:order`).

**Table (Places, reasons and witnesses)** · `tab:pnapi:ten`

|Case|Field|Row|Reason|Shown|Finding and origin|
|----|-----|---|------|-----|------------------|
|Across|current|0|duplicate|positions 2 in prior and 0 in current|D Input|
|PastKind|prior_amounts.actor|1|kind|Profile PA|D Input|
|Unknown|prior_amounts.actor|1|kind|tag 9 on A|U Input|
|NoPast|prior_amounts|—|missing|Actor A|C Input|
|ZeroDebit|prior_amounts.debit|1|positive|A, 0 > 0 fails|C Input|
|LowGross|prior_amounts.gross|1|order|A, 0 ≥ 3/37 fails|C Input|
|PastText|prior_amounts.debit|1|spelling|`01`|D Input|
|PastUnit|prior_amounts.debit|1|unit|expected U, actual Z|C Input|
|NewSign|prior.mandatory|2|vintage|Opinion polarity, current boundary `0`|C Input|
|Big|prior_amounts.gross|1|size|decimal digits of 2⁴⁰⁹⁶|U Backend|

**Example (A difference before a wrong date)** · `ex:pnapi:copy` In AfterCopy both sides give the old polarity today’s vintage, and the copy alone has another debit. Check compares the copy first. The last finding is Contradicted at Association with `binding` at `record.causes.entering.prior_amounts.debit`, row 1. It shows the two whole Values, 3/37 as expected and 1/370 as actual, and that alone gives Invalid (`conv:pnfirst:prefix`).

**Example (All limits zero)** · `ex:pnapi:opening` Opening asks for 131072 bytes of storage and one unit of work. Both calls refuse storage first, at Epoch `account` without a row, with `limit`, ResourceExhausted, origin Limit and phase Preparation. Limit and spending are zero and 131072 is requested. Evaluate answers Stopped and Check NotEstablished with Opening as the part reached, both without findings. The receipt names no subject yet (`alg:pnfirst:account`).

## Reference · `sec:pnapi:reference`

**Convention (Reading the names)** · `conv:pnapi:names` Causes, Frame, Entering and Record keep their names from (`def:pniface:subject`), (`def:pniface:record`). Frame holds the boundaries and the interpretation, Entering what comes in, history and new facts together, Present what is in force and Controller how it moves. The `standing_rules` field holds the StandingRules used to calculate standings. It is not the Profile of a person, which is a Key with its own tag. `admission` in the assessment holds what can be judged only once everybody can pay. Aids are hints that neither call reads. The Subject of a receipt names the interpretation, the settings and the boundary of the question.

**Convention (Construction)** · `conv:pnapi:make` All fields of the types in (`tab:pnapi:surface`) are public except those of Reason, which `code` and `sentence` give, and everything that Causes, Record and Limits contain can be written by hand. So Check can read a record of another implementation. Where both ends of every hull are equal, as with a single person, its image is `Unique`. Even then `attempts` has to name the strengths that were tried, because they decide which one counts. Equality compares what is written and replaces no check. The fields are not listed here. (`listing:pnapi:example`) shows nearly all that a caller writes, and the code holds every one, where the compiler keeps it true. A second list would go stale with the next kind of act.

**Table (Public types)** · `tab:pnapi:surface`

|You|Types|
|---|-----|
|write|`Causes`, `Frame`, `Anchor`, `Named`, `Granularity`, `Entering`, `Act`, `Incidence`, `Completion`, `PriorAmounts`, `Gross`, `Settlement`, `Present`, `PriceForm`, `Controller`, `Rule`, `Relation`, `NextPolicy`, `Representation`, `Delivery`, `Grid`, `Metric`, `StandingRules`, `Coordinate`, `Mass`, `Value`, `Quantity`, `Fraction`, `Key`, `Limits`|
|hand on|`Record`, `Claimed`, `Attempt`, `Support`, `RangeSupport`, `Image`, `TrialRow`, `ZeroRow`, `Aids`|
|decide by|`Reply`, `Evaluation`, `Judgment`, `Conclusion`, `Barrier`, `Fault`, `FaultKind`, `Exhausted`, `Category`|
|carry on|`Ledger`, `Charge`, `AuthorColumns`, `Columns`, `Standing`, `Schedule`, `Ideal`, `InverseIdeal`|
|look into|`Assessment`, `AfterSolvency`, `Admission`, `Solution`, `Cell`, `Source`, `Hull`, `Stamp`, `Personal`, `Thresholds`, `Benchmarks`, `Comparison`, `Tested`, `GainComparison`, `Verdict`, `Finding`, `FindingState`, `Part`, `Place`, `Reason`, `Projection`, `Detail`, `Witness`, `ActField`, `Shown`, `Operand`, `DeliveryTag`, `ImageTag`, `Origin`, `Operation`, `Phase`, `Subject`, `Receipt`, `Usage`|

**Convention (Room for change)** · `conv:pnapi:extend` Mark Reply `must_use` and all enums, output-only structs and variants with named fields `non_exhaustive`. Then a new family, reason, variant or output field breaks no caller who stops at an unknown outcome and reads output fields by name. Removing or renaming a field or variant, changing its type or adding a required input field breaks callers. For an input that is intended. Whoever builds Causes learns from the compiler that another fact is needed, where a silent default would answer for them (`def:pniface:subject`). Treat an unfamiliar reason as information and never as proof. Changes of meaning and of the record’s grammar are a separate matter and need an edition of their own. Neither the version of the package nor the compiler nor the arithmetic revision selects one (`dec:pniface:versions`).

## For the builder · `sec:pnapi:inside`

**Procedure (One path in)** · `alg:pnapi:entry` Re-export the listed types one by one from private modules, without a glob. Each public function hands its arguments to `run` of its module, passing Limits as it is. Do no work on the inputs outside the account. In particular do not sort, filter acts, cap references or test the settings in a common constructor. That could lose a lawful second reference or make both routes accept the same wrong rule (`arg:pniface:independence`). Leave checked values, field walkers, Key tests, accounts, arithmetic questions, choices and probes private (`tab:pnfirst:exports`). Begin the crate page with what an epoch is, for a reader who knows nothing of this repository. Then show the two functions, the shortest way to a checked answer, the outcomes, how to read a refusal and the supported pair of editions (`dec:pniface:versions`). Show the example with `evaluate`, because on the crate page its length would hide the rest.

**Convention (What the public types carry)** · `conv:pnapi:changes` The types of (`tab:pnapi:surface`) stand in `epoch/values.rs`, `epoch/account.rs` and `epoch/reason.rs` with the fields, derived traits and tag constants that they keep in public. Each type and each field has a sentence that says what its name does not, such as the kind of a Key or the values that this release supports. The labels of a public item stand in an ordinary comment above that sentence, because on the rendered page they look like links and lead nowhere. ActField points into an act. What a witness shows is called Shown, because the evidence of a finding are its comparisons and Evidence is a tag. Origin names the source of a fault. Its Backend is the arithmetic, whose revision stands on the receipt as `dependency`. Limits and Usage have the same three fields and are two types. Limits has no default, because neither call has one (`alg:pnapi:limits`). In a Receipt `origin` is absent unless a fault left the question open, and `implementation` and `toolchain` are absent unless whoever built the library stated them (`alg:pnapi:stamp`).

**Procedure (Keep the fault codes with the arithmetic)** · `alg:pnapi:private` Keep `fault_class` and `FaultClass` in `epoch/arithmetic` beside the two halves. `backend`, which belongs to the old calculation, takes them from there as long as it exists. Do not simply drop them, although all three arms in each half continue in the same way. They name every fault code of the dependency. Without them one arm would answer for every Invalid and every Exhausted, and a code added by another pin would get the same answer unseen. That does not meet (`inv:dependency:admitted-pin`), (`arg:pnextract:remainder`). Each half keeps its own translation (`dec:pninside:fault`), and the old calculation and its comparisons stay as they are (`dec:pniface:facade`).

**Procedure (Stamp the receipt)** · `alg:pnapi:stamp` Supply the build facts explicitly at compilation. Set `PN_NUMERICS_REVISION` to the full implementation revision and `PN_NUMERICS_TOOLCHAIN` to the compiler release, commit and target. Give the package version, the full source revision of this library as implementation, compiler release, commit and target as toolchain, the exact revision of the arithmetic dependency and the tariff with its plan, such as `first-epoch/tariff-1`. Require the two optional stamps for a release and compare them with the build record. Leave them absent on a local build. Read nothing from the caller’s environment (`rule:practice:library-ambient-inputs`). Use the same constants after a failed opening. Give the last phase, the subject once imported, `fresh=true` and the fault’s origin for Stopped or NotEstablished, otherwise no origin. Every counter is accounting under the tariff. Never fill an unavailable one with zero (`def:pniface:receipts`).

**Verification (Try both sides of the boundary)** · `verif:pnapi:boundary` Add these controls to (`dec:pnadmit:entry`). Run (`listing:pnapi:example`) as a doctest, which sees only what a dependent sees, and construct there by hand every type that an input or a record can hold. Let one `compile_fail` doctest each try to import `epoch`, `backend` and `legacy`, and name the error E0603 that it has to meet, because otherwise a module that was renamed would pass as a private one. The probes need no such control. They exist only in the crate’s own test build, which no dependent ever sees. For a type that leaks through a field, a field of a field, a bound or a return type rely on the compiler, which follows public signatures at every depth. There are three sorts. A `pub(crate)` type fails already as `private_interfaces` or `private_bounds`, because the workspace denies warnings. A type that is plainly `pub` in a private module, as many of the old calculation are, passes both. Add `unnameable_types` to the denied lints for it, which is silent unless asked for. A type of the arithmetic library is public where it comes from and passes all three. Cargo’s `public-dependency` with the lint `exported_private_dependencies` catches it, but reports the old calculation too. So as long as that stands here, read the list of implementations by hand. Allowing the lint on the old modules alone would let it guard the rest already now, at the price of an unstable switch of Cargo in the entry. Compare the names in the crate’s documentation with (`tab:pnapi:surface`). Then put in a leak of each sort on purpose, in an inner field and as a return type, and also a `From` of an arithmetic type, and require each to be caught. Build the two calls without the moved modules to find a private dependency. Repeat the arithmetic fault controls, and compare result and bill of each public call with its private one, (`ex:pnapi:opening`), (`tab:pnapi:ten`), (`ex:pnapi:copy`) and an epoch that both calls finish included. Recheck the fixed opening reserve (`req:pnfirst:reserve`).

**Verification (Before use)** · `verif:pnapi:settings` The declarations above are rational and have one domain. The published caps, deadband, margin and numeraire run through both calls in the rows Defaults and Published of (`tab:pnset:pieces`), beside weights and shares made up for the purpose. Before anybody relies on the input types, write the network’s own domain weights, integral quantum, rounding and price grid into them and see what does not fit (`def:pniface:declarations`), (`open:pnfirst:later`). A declaration that can be written need not be supported. Repeat the example with the network’s declarations and measure its bills anew. This admits no reader for documents (`req:pniface:document`), (`req:pniface:decoder`).

**Convention (Independent facts and extensible answers)** · `conv:pnapi:copy` The copy in a record is a `Claimed` around its Causes and does not turn into Causes by itself. So whoever compares a record with itself has to write that they do. Valid, Delivered, Stopped, Rejected, Undelivered, NotEstablished and Allocation have named fields, so that callers can take the parts they need. A place follows the names of the fields, so that a reader finds it without a table. A Reason holds a code for programs and a sentence for people. Each public constant pairs the two, so the compiler catches a code without a sentence, and a caller can compare a reason with `Reason::MISSING`. The name of a constant is its code in capitals. Only the library makes one.

**Table (Building the calls)** · `tab:pnapi:pieces` This piece is missing, and its size estimates changed Rust lines with documentation and tests. The two calls from a crate outside now stand in packages/numerics/tests/epoch.rs (`rec:coverage:fault-classes`).

|Piece|Where|Lines|Needs|
|-----|-----|-----|-----|
|Rehearsal with the network’s declarations|the example with other settings, and its bills|100–180|the network’s settings|
