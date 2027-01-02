# The nineteen families of acts · `guide:pnacts:families`

**Goal (All families)** · `goal:pnacts:scope` Extend [the second epoch](second-epoch.md) (`guide:pnsecond:epoch`) from Registration and Opinion to all families of (`tab:pnacts:families`). When an Accept or a Ratify counts for the other person stands in [buying and selling](settlement.md) (`guide:pntrade:settlement`). Whatever this guide does not name stays as it is there, in [positive widths](widths.md) and in [the first epoch](first-epoch.md). An epoch that declares and uses only Registration and Opinion keeps its answers except those of (`tab:pnacts:changed`), and importing a row costs what it did (`tab:pnfirst:charges`). Looking a family up among more names can cost a little more work, and every call builds the indices of the events even if both lists are empty (`verif:pntrade:cost`). So a limit that was just enough can end with `limit`. An epoch that uses any other family declares Accept and Ratify too, even if nobody sells anything (`dec:pnacts:declared`). No number of such an epoch depends on their rows.

## What an act looks like · `sec:pnacts:input`

**Table (All families)** · `tab:pnacts:families` This table extends (`tab:pnfirst:names`). It joins the network’s [layouts](https://github.com/siedelweber/peer-network-rs/blob/69badaa8881ecde17785311f64be5332af2611aa/packages/act-profile/src/lib.rs) and its [table of ends](https://github.com/siedelweber/peer-network-rs/blob/69badaa8881ecde17785311f64be5332af2611aa/packages/graph/README.md), ``tab:formation:registration-census``, with (`def:pniface:families`), (`alg:pniface:allocation`) and (`recall:pniface:routing`). The first column holds the exact names. A binary family has one leg, with the role Binary at position 0. A paired family has two, A at position 0 and T at position 1. Any means each of the eight kinds of nodes in (`conv:pnacts:node`). An Actor, tag 1, is none of them, and only Accept and Ratify end at one. Coordinates stand in the order in which they are added, shown in the cell and looked for when one is missing. Shared means one cell for all acts with the same key, and own means a cell for each act (`alg:pnfirst:cells`). A dash at the end keeps the cell with its author.

|Family|Binary or A ends at|T ends at|Mandatory coordinates|Cell|Can reach|
|------|-------------------|---------|---------------------|----|---------|
|Registration|own Profile|—|—|own|—|
|Opinion|any|—|polarity, reaction|shared|the person of a Profile|
|Reference|any|any|enthusiasm, effort|shared|the person of a Profile at T|
|Invitation|Chat|Profile|urgency, formality|shared|the person of the Profile at T|
|Publish|any|—|attachment|own|—|
|Owner|any|—|attachment|own|—|
|Affinity|any|—|association, attraction|own|—|
|Join Request|any|—|urgency, formality|own|—|
|Tag|any|Type|relevance, confidence|own|—|
|Review|any|Comment|enthusiasm, effort|own|—|
|Send|Chat|Message|importance|own|—|
|Bid|Item|Offer|generosity, urgency|own|—|
|Participant|Chat|Chat|interactivity, responsibility|own|—|
|Withdraw|any|—|—|own|—|
|Rescind|any|—|—|own|—|
|Leave|any|—|—|own|—|
|De-invite|Chat|Profile|—|own|—|
|Accept|Actor|—|comfort, equity|own|buyer through the event|
|Ratify|Actor|—|comfort, equity|own|seller through the event|

**Decision (Two families or all)** · `dec:pnacts:declared` The standing rules declare either Registration and Opinion alone, as before, or every family of (`tab:pnacts:families`). They have to declare all as soon as an act of either list, `standing_rules.families` with its coordinates or `standing_rules.masses` names one of the others, even in an empty epoch. A family is declared by its row in `standing_rules.families`, both clipping ends for each of its coordinates and shares totalling one. All may share one domain (`dec:pnfirst:settings`). So a forgotten family shows at once and not only when somebody first uses it, and no default stands in for it (`def:pniface:subject`). If several are missing, name the first of the table, with `missing` at a place like `standing_rules.families[Reference]`. A missing family is coverage and a missing mass a sum failure, both in step 4 (`tab:pnfirst:priority`). So Check shows them after the comparison of the copy, under Declarations and price. So a coordinate out of its range or a missing leg shows after a missing family and before a missing mass. A declared family that lacks one of its coordinates fails earlier, in step 3 (`conv:pnfirst:clips`).

**Argument (One contribution per cell)** · `arg:pnacts:domains` With the unit weights of (`def:pniface:charter`), a family with shares xᵢ contributes the factor Σᵢ 1·xᵢ = 1 to each of its cells (`alg:pniface:allocation`). Thus shares 1/3 and 2/3 on two permitted domains give exactly the same base entries as one unit share. The diagonal keeps its own unit as well. This explains why neither route needs a domain loop in transport. It does not permit replacing the declaration. Support, nonnegativity and unit sum still matter (`def:pniface:profile`), and Check binds the original rows (`dec:pniface:association`). With weights 1 and 2 the same split would give 5/3.

**Convention (Kinds of nodes)** · `conv:pnacts:node` Beside Profile 2 and Item 4 a Key can have six more tags (`def:pnfirst:fields`). 10 is a Chat, 11 a Type, 12 a Comment, 13 a Message, 14 an Offer and 15 a Content. These eight are all the nodes that the network lets an Opinion end at ``def:formation:opinion``. 9 and everything above 15 stay unknown, so a ninth kind would show as unsupported and not pass as one of the eight. The caller gives each node its own kind. It keeps different nodes apart in the bytes too, their namespace included. So both calls notice two exchanged ends wherever the table names different kinds for them, and never take another node for a person. Whether the network admits this node in this place is for the caller to warrant (`arg:pniface:joins`).

**Decision (Where any is wider than the network)** · `dec:pnacts:any` An Opinion, a Review at A and a Reference at both ends may end at any of the eight in the network too. For Publish, Owner, Affinity, Join Request, Withdraw, Rescind and Leave it admits a single kind, and at the A of a Tag only what it calls taggable. The table still says any there, because a kind named too narrowly refuses a lawful act, while one named too widely only leaves a test to the network (`arg:pniface:joins`). The cells of these families stay with their author whatever they end at, so no number depends on it. The table names a kind where that lets a call notice two exchanged ends, and for a Registration, which is always for a Profile.

**Table (Earlier answers that change)** · `tab:pnacts:changed` These answers change for somebody who uses only Registration and Opinion too. Both calls first took a Profile alone as the end of an Opinion and so refused lawful acts (`tab:pnfirst:priority`). If only one of target and leg is such a node, `endpoint` shows instead (`tab:pnfirst:places`). Every other known kind stays misplaced there. A misplaced Key of a new kind is a proved defect now, so it no longer waits behind a repeated row (`rule:pnfirst:competing`). In the last row both calls now name the first family of (`tab:pnacts:families`), as Check did before. No other answer changes, except that a limit which was just enough can end with `limit`. Both calls pay a little more Work for the same acts, and Check more storage too (`tab:pnfirst:charges`).

|Supplied|Place|Answer before|Answer now|
|--------|-----|-------------|----------|
|Item|Target and leg of an Opinion|InvalidRequest with `kind`, in Check invalid|The act counts, and its cell stays with the author at the same weight|
|One of the six new kinds|Target and leg of an Opinion|Unsupported with `kind`, in Check not established|The same as for an Item|
|One of the six new kinds|Any place that wants another kind, such as the target of a Registration|Unsupported with `kind`, in Check not established|InvalidRequest with `kind`, in Check invalid|
|Neither Registration nor Opinion|The rows of `standing_rules.families`|`missing`, in Evaluate at `standing_rules.families[Opinion]`|`missing` at `standing_rules.families[Registration]`|

**Convention (Two legs in one act)** · `conv:pnacts:legs` The source of every act is its author. The target is the end of its last leg, as a whole Key. The second leg begins where the first one ends, so the end of A stands only once. No field could show a wrong join, and the caller checks it. The network [admits both legs together](https://github.com/siedelweber/peer-network-rs/blob/69badaa8881ecde17785311f64be5332af2611aa/packages/graph/src/formation.rs) and refuses a [body](https://github.com/siedelweber/peer-network-rs/blob/69badaa8881ecde17785311f64be5332af2611aa/packages/act-profile/src/v3.rs) that lacks one. So Incomplete stays unsupported (`alg:pnsecond:completion`), and a Complete act without one of its legs is a defect. An act with two legs pays one charge and gives one stamp (`alg:pniface:ledger`).

**Convention (Values beside the mandatory ones)** · `conv:pnacts:values` Relevance of an Invitation and continuity of a Participant are contextual. No call requires them, and a supplied one only binds the copy (`alg:pnfirst:subject`). Relevance of a Tag is mandatory. Both calls test every mandatory value against [−1,1]. The network has narrower bounds for some, such as a confidence that may not be negative. Those are its own tests (`arg:pniface:joins`), and an answer does not show that they hold.

**Procedure (Cells and where they go)** · `alg:pnacts:recipient` Form cells by (`alg:pnfirst:cells`) over both lists (`alg:pnsecond:cells`). The values in every cell are dated now, those of a single earlier act included. For the three shared families follow (`alg:pnfirst:recipient`) with the target of the act. Look up its whole Key, tag included. An anchor only ever names a Profile, so an Opinion or a Reference to any other node stays at home without a test of its own. For Accept and Ratify use (`alg:pntrade:events`). Every remaining family stays at home, even with positive coordinates and a registered person’s Profile as target. There a cell weighs the same as it would outward (`dec:pnfirst:weights`). A De-invite is a family of its own and takes back no Invitation.

## Which defect comes first · `sec:pnacts:legs`

**Table (Tests of a paired act)** · `tab:pnacts:tests` These rows extend (`tab:pnsecond:order`) and stand in order. Field and position follow (`tab:pnsecond:tests`). A new binary family is tested like an Opinion, with the kinds and names of its own row. For either, A and T are unlisted roles. In step 2 test the target of every act before its legs, also where there is a single leg, because a wrong node then usually stands at both. In a paired act a leg whose role Key is neither A nor T leaves its end untested in step 2, because no column says what has to stand there. Where no order is given each call keeps its own, also between two acts (`alg:pnfirst:priority`).

|Step|Failed test|Field|Evidence|Reason|
|----|-----------|-----|--------|------|
|2|Target of another kind than T may end at|`.target`|the Key|`kind`|
|2|End of A or T of another kind than its column allows|`.incidence.endpoint`|the Key|`kind`|
|2|A whole triple repeated|`.incidence`|both positions|`duplicate`|
|3|Role other than A or T, Binary included|`.incidence.role`|the triple|`name`|
|4, identities|No leg A|`.incidence`|the role A as a Key|`missing`|
|4, identities|Several legs A|`.incidence`|the second of them in key order|`extra`|
|4, identities|No leg T|`.incidence`|the role T as a Key|`missing`|
|4, identities|Several legs T|`.incidence`|the second of them in key order|`extra`|
|4, identities|T ends elsewhere than at the target|`.incidence.endpoint`|the triple and the target|`endpoint`|
|4, identities|A at another position than 0, then T at another than 1|`.incidence.position`|the triple|`position`|

**Convention (A missing leg shows only its role)** · `conv:pnacts:missing` A missing Binary leg shows the whole triple, because target and position are known (`tab:pnfirst:places`). Nothing in the act says where a missing A would end. So for A and for T alike show the role alone. The tests of step 4 follow those of completion and source (`alg:pnfirst:legs`).

**Convention (Coordinates too many or missing)** · `conv:pnacts:names` In step 3 a name too many comes before a missing one, in an act as in the coordinates that the standing rules declare. Of several missing ones name the first in (`tab:pnacts:families`). Both calls do so for an Opinion already. Which of several surplus names a call shows is its own choice. An addition that is too large names the coordinate as its column (`tab:pnfirst:stops`).

**Convention (Legs in the copy)** · `conv:pnacts:copy` Check compares the legs of an act as a map by whole triples (`dec:pnfirst:order`), so their stored order means nothing. A changed leg is one triple missing and one too many. Check shows either of the two, with `binding` at `.incidence` (`conv:pnfirst:prefix`). It compares the target before the legs.

## Two epochs by hand · `sec:pnacts:cases`

**Example (Two paths to one person)** · `ex:pnacts:two` Take boundary t of (`ex:pnsecond:causes`) with its settings, but declare all families on one domain and set K=5 and the gross amounts of A and B to 3/37 and 160/37. Keep the Registrations a and b. B writes three more acts that all complete at t. c invites PA through Chat C with (1,1) and the contextual relevance 0. d is a Reference through R to PA with (1,1/4), where R is a Content. e is a Publish with target PA and attachment 1/4, which like the Affinity of (`tab:pnacts:variants`) is no lawful act of the network and only tests for a wrong rule.

**Table (The books of this epoch)** · `tab:pnacts:ledger` G, D and N are zero and u is one. The price is 3/37. The three benchmarks are payment, wall and door. The capacity of five binds.

|Actor|F|n|np|B|H|Rate|Emission|Benchmarks|
|-----|-|-|--|-|-|----|--------|----------|
|A|3/37|1|3/37|0|1|0|0|3/37, 6/37, 43/74|
|B|160/37|4|12/37|4|4|1|1|12/37, 24/37, 86/37|
|Total|163/37|5|15/37|4|5|—|—|—|

**Calculation (Three weights that differ)** · `calc:pnacts:two` c weighs 1 and d √(1·1/4)=1/2, and both go to A. e weighs 1/4 and stays with B, like the Registration b and the self base. So the base rows are (2,0) and (3/2,9/4), and on each hop 3/5 of what B holds stays there. W is 1 at the wall of (`calc:pnsecond:first`), so strength one fails and zero is selected. B keeps (3/5)/2+(3/5)²/4+(3/5)³/8+(3/5)⁴/8=1083/2500. The final counts are (2042,1083)/625 and the amounts (1417,1083)/625. This gives the standings 1417/2042 for A and 1 for B, reduced and full. The five stamps add up to 9585/2042, with mean 1917/2042 and headroom 2240/1021. If any of the cells c, d and e goes the other way, A gets another standing.

**Verification (Both calls on this epoch)** · `verif:pnacts:two` Require the cells of c, d and e with recipients and signed values by name, then the numbers above enclosed by Evaluate (`alg:pnwidth:constant-out`). For Check by hand supply the attempt (1,[7,8]) and ZeroAnchor A [69/100,7/10], B [1,1]. The stamps then add up to a value in [469,470]/100. Both writers clear wall and door even at the lower ends, and only B covers another charge. W, wall and declared limits are those of (`ex:pnsecond:first`), so `cap` again gives 33/370 as next wall and price. Require delivery and a valid recovery of both records.

**Table (One mistake at a time)** · `tab:pnacts:variants` Change one thing in (`ex:pnacts:two`) on both sides. Both calls can make the same mistake, so compare each with the answer here. Ledger, W and declarations stay in the five rows after the first, so the scores of B alone decide the standing. Once the causes are accepted and the cells compared, these five may stop at `bases` with b=32 (`alg:pnwidth:bases`), the least b at which a root can be asked (`alg:pnwidth:once`). There B gives 3/2 to A and keeps 9/4 in the first two of them, 1 and 11/4 in the next two, and 1 and 2 in the last.

|Change|Right answer|Mistake that gives another|
|------|------------|--------------------------|
|None|A stands at 1417/2042|With e at the root √(1/4) it is 17703/25895, with d at the product 1/4 it is 160025/236857, with e sent to A 128212/178837|
|e has attachment −1/4|Ledger and standings stay|A weight that keeps its sign gives 71775/100336|
|e is an Affinity to PA with (1/4,1/4)|Ledger and standings stay|Sending every cell with two positive coordinates to a person gives 128212/178837|
|d and its T end at a Content with the bytes of PA|d stays with B, and A stands at 83722/134347|A lookup without the tag leaves 1417/2042|
|d is an Opinion with (1,1/4) on a Content with the bytes of PA|The same as in the row above|A call that still wants a Profile gives `kind`, and a lookup without the tag leaves 1417/2042|
|d is that Opinion, and e takes it back as the same one with (−1,−1/4)|d and e form one cell with (0,0) at B, and A stands at 160/241|Two cells at B give 803/1315|
|Declare only Registration and Opinion|`missing` at `standing_rules.families[Reference]`|A default for an undeclared family gives an answer|

**Example (Taking back an Invitation)** · `ex:pnacts:withdraw` Take both epochs of (`ex:pnsecond:causes`) and declare all families. In place of the Opinions c and d let B invite PA through Chat C, with the same pairs (1,1) and then (−1,−1) and the contextual relevance 0 and then 1. Every number of (`tab:pnsecond:ledger`), (`ex:pnsecond:first`) and (`ex:pnsecond:second`) stays. So do both hand records, apart from their copies. At v c and d form one cell with (0,0) that stays with B. Dates and relevance are no part of its key.

**Table (When nothing is taken back)** · `tab:pnacts:withdraw` Change the second epoch of (`ex:pnacts:withdraw`) as follows.

|Change at v|Answer|
|-----------|------|
|d goes through another Chat|c and d are two cells. c reaches A, d weighs 1 at home, B’s base row is (1,3) and W=707/1110.|
|d is a De-invite through C to PA, without coordinates|The same numbers, although both legs are those of c|
|c and d are References through R to PA without relevance, and d stores T before A|One cell with (0,0) again|

**Verification (Acts that look the same)** · `verif:pnacts:one` Let a person write one Registration and several Publish acts to one target that differ only in their identity. Require a cell for each act and from `bases` at b=4 the following score at home, self base included. No question goes to nrz. Also give the cells of the first row to the search of Evaluate and require 7/2 there. A root in its place would only give a worse start and show in no verdict.

**Table (Scores at home)** · `tab:pnacts:one`

|Attachments|Cells|Score|Mistake that gives another|
|-----------|-----|-----|--------------------------|
|−3/4, −3/4|3|7/2|Added up and clipped they give 3|
|−3/4, 0|3|11/4|A zero that weighs one gives 15/4|
|−1/3, −1/3, −1/3|4|[11/4,13/4], from [10,11]/32 for each|Added before rounding they give 3 alone|

**Table (First refusals of an Invitation)** · `tab:pnacts:refusals` Change c of (`ex:pnacts:two`) on both sides, unless the row says otherwise. Repeat them at the next boundary, where c is a prior act.

|Change|Answer|
|------|------|
|Repeat A|`duplicate`|
|Add a second A to Chat B, stored last|`extra` with the triple that ends at C, the second in key order|
|Omit A, or omit T|`missing` with the role A, or with the role T|
|Let T end at a Chat, at position 0|`kind`|
|Let the target alone be a Chat|`kind` at `.target`|
|Let T end at PB, at position 0|`endpoint`|
|Let T end at PA, at position 0|`position`|
|Give T the role Binary and omit urgency|`name`|
|Give T the role Binary and let it end at a Chat|`name`, because this end stays untested|
|Omit urgency|`missing`|
|Call urgency effort|`extra`|
|In the copy alone take another Chat, or another relevance|`binding`|
|In the copy alone store T before A|The answer stays|

**Verification (Every row of the table)** · `verif:pnacts:rows` Take one act of each family in turn, and once more at the next boundary as a prior act. There its cell stays and its values are dated now (`alg:pnacts:recipient`). Reverse the stored order of its coordinates for the same answer. Omit a name, if it has any, for `missing` and add a foreign one for `extra`. A confidence of −1/2 in a Tag still gives an answer, and −2 gives `range`. A leg T with a role of one byte and an end of two bytes has three fields. On each projection it costs 51 read bytes and three work to import (`tab:pnfirst:charges`).

## Building side by side · `sec:pnacts:build`

**Table (Pieces)** · `tab:pnacts:pieces` Sizes estimate lines as in (`tab:pnsecond:pieces`). The weights need no other piece and nothing of the second epoch, because their controls supply finished cells. The shared row goes before reading and cells. Each route writes its own table of families, since a shared one would share its mistakes (`arg:pniface:independence`). After that reading and cells can go side by side. Each call refuses the new families at its entry until its whole path passes. Accept and Ratify come after that by (`tab:pntrade:pieces`). Last run both records crosswise and all earlier cases again.

|Piece|Program|Tests|First control|
|-----|-------|-----|-------------|
|Weights, for each route. Evaluate: `bases` and `freeze` of the search. Check: `weight` and `bases`|20–50|80–120|(`tab:pnacts:one`)|
|Shared. Six tags in values.rs, all legs in `CellKey`, `cells` and `compare_cell` of ordering.rs|40–90|60–120|Two References that differ in T alone get two cells. Only a private control shows this, as in 3a of (`tab:pnfirst:controls`), because a tested T follows from the target. A single leg costs what it did|
|Reading, for each route. Evaluate: `expect`, `forms`, `declarations`, `act_coordinates`, `profile_coverage`, `supporting_domains`, `incidence`. Check: `answer`, `kinds`, `names`, `coverage`, `mandatory`, `legs_and_targets`|180–280|200–350|(`tab:pnacts:refusals`), in Check with the copy|
|Cells, for each route. Evaluate: `groups`, `fold`, `recipient`, `allocation`. Check: `runs`, `fold`, `cell`|40–90|120–220|(`ex:pnacts:withdraw`) before any standing|
|Cases from this guide alone|—|900–1,600|(`tab:pnacts:variants`), (`tab:pnacts:withdraw`) and (`verif:pnacts:rows`)|
