# Buying and selling · `guide:pntrade:settlement`

**Goal (A sale counts for both)** · `goal:pntrade:scope` Extend [the nineteen families](families.md) (`guide:pnacts:families`) by the two lists of events. A buyer writes a Bid for an Item, the seller answers with an Accept, and the buyer confirms with a Ratify. These three acts are a handshake. The network finds out that a handshake is complete and hands over one event for it (`dec:pniface:event`). Both calls compare the event with its acts. They send its Accept to the buyer and its Ratify to the seller, and every other Accept and Ratify stays with its author. Whatever this guide does not name stays as it is there.

## What an event says · `sec:pntrade:input`

**Convention (A waiting Accept is complete)** · `conv:pntrade:complete` The act and the handshake have dates of their own. The completion of an Accept dates this act. The boundary of the event dates the handshake, which completes together with its Ratify. So an Accept that nobody has ratified yet is a Complete act without an event. It pays, counts and stays with its author. `Incomplete` means an act that lacks a leg and stays unsupported (`conv:pnacts:legs`). Acts that look like a complete handshake without an event are no defect. Both calls treat such an Accept as waiting and report nothing. Without an event an Accept or a Ratify has to pass only the tests of every act. It need not name a Bid or an Accept, and the person at its end need not be registered.

**Convention (References carry no role)** · `conv:pntrade:links` The act references of an act hold every act that it names, whether as a cause, as the one it settles or as the one it accepts. Only a citation that does not count is left out (`alg:pnfirst:coverage`). Each key stands once (`dec:pnfirst:order`), and nothing says which is which. So an Accept may name several Bids beside the one it settles, and a Ratify several Bids and Accepts. The Accept of a resale names the Ratify of the sale before. None of this is a defect. Both calls ask two questions only. Does the Ratify name the Accept of its event? Do both name a Bid of this buyer for this Item? The network completes a handshake only if these citations count, so they are there in every lawful event.

**Decision (No field names the Bid)** · `dec:pntrade:bid` Where both acts name several Bids of the buyer, no call can say which one is meant. It need not, because no number depends on the Bid or the Item. A wrong Item passes only if the two acts share another Bid of the same buyer for it. A Bid in the event would show a wrong Item beside the right Bid, but not both wrong together. It would cost a seventh key in every event, with one-byte keys 17 more read bytes and one more work on each projection. A role beside each reference would cost more, because every act of every family would carry it (`def:pniface:acts`). If each of two Ratifies names both Accepts, two events can also exchange them unseen. No cell then goes elsewhere, because the seller and the buyer are compared with both acts.

**Table (Who answers what)** · `tab:pntrade:trust` The calls test what acts and events show together. Everything else follows from records that they do not receive (`arg:pniface:joins`).

|Question|Answered by|
|--------|-----------|
|Accept and Ratify in the catalogue, of their families, each in one event only|both calls|
|Seller and buyer as author and target of both acts|both calls|
|Boundary of the event against its list and the completion of both acts|both calls|
|Accept named by the Ratify, and a Bid of the buyer for the Item named by both|both calls|
|Seller and buyer the same person|nobody, because both cells are then at home either way|
|Which of several Bids is meant, and whether it was written in time|the network, and no number depends on it|
|Which citations of an act count|the network, and it hands over no others (`alg:pnfirst:coverage`)|
|State of the Item and its title, batches and the order of causes|the network|
|Which Ratify is correct, and which of several is the first|the network|
|An event that is missing, or was dropped since the last epoch|the network. Check notices only that copy and causes differ.|

## Which defect comes first · `sec:pntrade:tests`

**Table (Tests of an event)** · `tab:pntrade:tests` These rows extend (`tab:pnsecond:order`) and stand in order. A field that begins with a dot belongs to an event and follows `entering.persistent_settlements` or `entering.new_settlements`, with the position of the event in that list. The fields are `.accept`, `.ratify`, `.item`, `.seller`, `.buyer` and `.boundary`. In step 2 finish each row for both lists, the persistent one first, before the next row begins. Test the kinds of the events in one pass with those of the acts, after both act lists and before any repeated key. Their own repeated keys come after the test for an identity in both act lists. In step 4 go through the persistent events and then the new ones, each list in the order of the Accept keys, and finish all rows for one event before the next. Only a missing link shows at an act and not at the event. The Ratify of a new event can be a prior act that completes only now (`alg:pnsecond:completion`), so the list of the event does not say in which act list its Ratify stands. Evidence with two parts shows first what has to stand there and then what was supplied (`conv:pnfirst:evidence`).

|Step|Failed test|Field|Evidence|Reason|
|----|-----------|-----|--------|------|
|2, after the act lists|Kind other than act, act, item, actor, actor and boundary, in the order of the fields|that field|the Key|`kind`|
|2|Accept repeated within a list|`.accept` of either event|both positions|`duplicate`|
|2|Ratify repeated within a list|`.ratify` of either event|both positions|`duplicate`|
|2|Accept in both lists|`.accept` of the new event|the persistent position, then the new one|`duplicate`|
|2|Ratify in both lists|`.ratify` of the new event|the persistent position, then the new one|`duplicate`|
|4, identities, after the legs of all acts|Accept that is in neither act list|`.accept`|the Key|`missing`|
|4|Accept that is an act of another family|`.accept`|both families|`family`|
|4|Ratify that is in neither act list|`.ratify`|the Key|`missing`|
|4|Ratify that is an act of another family|`.ratify`|both families|`family`|
|4|Seller other than the author of the Accept, then than the target of the Ratify|`.seller`|both Actors|`party`|
|4|Buyer other than the author of the Ratify, then than the target of the Accept|`.buyer`|both Actors|`party`|
|4|New event at another boundary than the current one|`.boundary`|the supplied boundary alone|`boundary`|
|4|Persistent event at the current boundary or the successor|`.boundary`|the supplied boundary alone|`boundary`|
|4|Boundary other than the completion of the Ratify|`.boundary`|both boundaries|`boundary`|
|4|Persistent event whose Accept completes now|`.boundary`|the completion of the Accept, then the boundary|`boundary`|
|4|Ratify that does not name the Accept|`entering.prior.act_references` or `entering.current.act_references`, whichever list holds the Ratify, at its position there|the Accept|`missing`|
|4|No Bid that both acts name, that the buyer wrote and whose leg A ends at the Item|`.item`|the Item|`bid`|

**Procedure (Around these tests)** · `alg:pntrade:order` Step 3 no longer gives `form` for an event. After the comparison of P, Check compares the persistent and then the new events with the copy, each list as a map by Accept like P (`conv:pnfirst:prefix`). An event that only one side has stands at its list and shows its Accept. An event moved to the other list therefore shows at the persistent one. In an event that both sides have, a changed field stands at its own place. Class and part of a refusal follow (`tab:pnfirst:priority`) and (`alg:pnfirst:finish`), and no person is named. The price product comes after the last event. An event that passes adds nothing to a finding. It shows only in the recipient of a cell.

## Who receives · `sec:pntrade:route`

**Procedure (From event to recipient)** · `alg:pntrade:events` Each Accept and each Ratify is a cell of its own (`alg:pnfirst:cells`). Look up its identity among the events of both lists. An Accept that an event names goes to the buyer of this event, and a Ratify that an event names goes to the seller. Each goes only if both of its own coordinates are positive (`alg:pniface:recipients`), whatever the signs of the other. Every other Accept and Ratify stays with its author at the same weight, also a further Ratify of the same Accept. Never choose a Ratify in the call, not even the one with the least key, and never take the target of an act for its recipient. Seller and buyer have both written acts, as only a registered person can ``def:graph:registration``, so coverage has already asked for their anchors (`tab:pnsecond:order`).

**Procedure (When an old Accept starts to count)** · `alg:pntrade:later` Look up the recipient anew in every epoch (`alg:pnsecond:cells`). An Accept of an earlier epoch whose event is new leaves its author only now. Its weight stays, and it pays nothing again (`alg:pnsecond:books`). From then on the event is persistent (`tab:pnsecond:ask`), and the cell keeps going to the same person.

**Verification (Pay for six keys)** · `verif:pntrade:cost` An event pays for its six fields and no longer for one leaf, in the causes and in the copy alike. With one-byte keys one event costs 6·17=102 read bytes and six work on each projection, and storage for the row and six bytes of keys (`tab:pnfirst:charges`). Pay also for each index, lookup and comparison. Compare the leaves with import and repeat one short on each limit (`verif:pnsecond:cost`). An epoch without events pays a little for them too. Each call builds one index by Accept and one by Ratify for each of the two lists, Check also for the copy, and Check one more for the cells. An empty index costs one work and the storage of its row. Whoever declares all families pays for the rows of Accept and Ratify like for all others, and a name that is no family is compared with two more.

## Two epochs by hand · `sec:pntrade:cases`

**Example (A sale waits)** · `ex:pntrade:wait` Take the boundaries t, v and x and the settings of (`ex:pnsecond:causes`), with K=4, and declare all families on one domain (`dec:pnacts:declared`). At t the seller S and the buyer B each register their own Profile. B writes the Bid b with (1,1), whose leg A ends at Item I and whose leg T ends at Offer O. S answers with the Accept a to B, which names b and has (1/4,1/4). Each act completes when it is written. Both lists of events are empty.

**Example (The sale completes)** · `ex:pntrade:reply` Write the causes at v by (`tab:pnsecond:ask`). B writes two Ratifies to S, r with (1,1) and s with (1/2,1/2). Both name b and a, and r has the smaller key. Write an event as (Accept, Ratify, Item), with seller S, buyer B and the current boundary if nothing else is said. The new list holds (a,r,I). Now a goes to B, r goes to S, and s stays with B. The weights 1/4, 1 and 1/2 differ, so that an exchange of any two shows in the standings.

**Table (Both ledgers)** · `tab:pntrade:ledger` Amounts are multiples of 1/37. Each act costs 3 in both epochs. The last column gives Evaluate’s three gross benchmarks for writers, payment, wall and door.

|At|Actor|G|D|N|F|n|np|D′|B|H|Rate|Benchmarks|
|--|-----|-|-|-|-|-|--|--|-|-|----|----------|
|t|S|0|0|0|43|2|6|6|37|2|1/2|6, 12, 43|
|t|B|0|0|0|80|2|6|6|74|2|1|6, 12, 43|
|v|S|43|6|2|43|0|0|6|37|2|1/2|—|
|v|B|80|6|2|160|2|6|12|148|4|1|12, 24, 86|

**Calculation (Standing while it waits)** · `calc:pntrade:wait` No cell travels, so the base rows at t are (9/4,0) and (0,3) in the order S, B. Both emissions are 1 and W=0. The standings are the rates 1/2 and 1, with attempt (1,[0,0]) and the image Unique. The four stamps add up to 3, with mean 3/4, headroom 1 and slack 0. Safety and door pass, and wall and price hold at 3/37.

**Calculation (Standing after the sale)** · `calc:pntrade:reply` At v the base rows are (2,1/4) and (1,7/2). s weighs √½·√½, and √½ is no fraction. So `bases` gives a narrow range for every sum that s enters, here around 7/2 (`alg:pnwidth:bases`). In each hop S keeps 8/9 of its part and gets 2/9 of the part of B. Both hulls are [1/2,1], so W=1/2. This halves the fence of (`calc:pnsecond:first`) to about 3.66, so strength one fails and zero is selected. Of a total L with the part y at S the next hop leaves 2L/9+2y/3 there. Start with L=6 and y=2 for counts and with L=5 and y=1 for amounts, and mix the four results with (1/2,1/4,1/8,1/8). The counts are (242,244)/81 and the amounts (523,692)/243. The standings are 523/726 for S and 173/183 for B, reduced and full. Only B writes. The two stamps add up to 346/183, with mean 173/183, headroom 163/183 and slack 2.

**Verification (Both calls on both epochs)** · `verif:pntrade:pair` Require delivery at t and v and a valid recovery of both records. At v give Check also a record by hand with the attempt (1,[3,4]) and ZeroAnchor S [72,73]/100 and B [94,95]/100. Its stamps add up to a value in [188,190]/100, and safety and door pass at the lower ends too. T is 32/75 and lies below both gains of (`ex:pnsecond:first`), so `cap` again gives 33/370 as next wall and price. Judge each record on its own support (`rule:pnwidth:handoff`). Store r and s, and the prior acts, in the other order for the same answer.

**Table (One wrong rule at a time)** · `tab:pntrade:mistakes` These are the standings at v if a call breaks one rule. Both calls can break the same one, so compare each with the first row and not only with the other call.

|Mistake|S|B|
|-------|-|-|
|None|523/726|173/183|
|s goes to S in place of r|80463/123626|181977/191302|
|r and s both go to S|140785/185246|121655/129682|
|a stays with S|15886/22447|1|
|r stays with B|1/2|27505/28766|
|a and r exchange their weights|13583/21498|61417/68502|
|a goes to the seller and r to the buyer|1/2|1|
|a pays and counts a second time|18742/34373|6371/7141|

**Table (Other epochs)** · `tab:pntrade:variants` Change the two epochs on both sides as each row says. Except in the first three rows W is zero and the standings are the rates. They would hide a wrong recipient there, so compare the cells first.

|Change|Right answer|Mistake that it shows|
|------|------------|---------------------|
|At v the event is (a,s,I), because the network found r incorrect, for instance by the order of causes|s goes to S and r stays with B. The standings are 80463/123626 and 181977/191302.|A call that chooses the least Ratify itself sends r.|
|In both epochs a has comfort −1/4|a stays with S at weight 1/4, and r still goes to S. The standings at v are 15886/22447 and 1.|One sign test for the whole handshake keeps r at home too.|
|At v r is a prior act that was written at t and completes only now. The old debit of B is 9/37, and s alone is current.|(a,r,I) is a new event all the same. a goes to B and r to S. B pays only for s, so debits, balances, counts and standings are those at v (`tab:pntrade:ledger`), (`calc:pntrade:reply`), with one stamp and slack 3.|A call that looks for the Ratify of a new event among the acts of today refuses a lawful epoch. One that takes the completion for the day of writing charges r twice.|
|At t a and its leg end at an Actor C who has no anchor|No defect. a waits and stays with S, and the answer is that of (`calc:pntrade:wait`).|A call that looks for the person at the end of an Accept without an event refuses a lawful epoch.|
|At x, with wall and price 33/370, B writes the Ratify q with (1,1). It names b and a and has a smaller key than r. F=(800,2003)/370|(a,r,I) is persistent with boundary v, and q and s stay with B. Debits (60,153)/370, balances (2,5), counts (2,5), one stamp 1, slack 3, headroom 1/2. `floor` gives 3/37 as in (`ex:pnsecond:second`).|A call that chooses anew in every epoch sends q.|
|At t S also writes the Accept c of b with (1/4,1/4) and a larger key than a, and B writes r, which names b and a, and s, which names b and c. Two new events (a,r,I) and (c,s,I), K=7, F=(120,160)/37|a and c go to B, r and s go to S. Base rows (2,1/2) and (3/2,3), debits (9,12)/37, balances and counts (3,4), seven stamps 1, slack 0, headroom 7/2, hold|With Item or Bid as the key one sale is lost.|
|The row above, and c also names r, and s also names a|The same answer|A call that wants a single Accept in a Ratify refuses a lawful epoch.|
|At t B also writes the Bid e with (1,1) for Item J to O, and r. Both a and r name b and e. One new event (a,r,I), K=6, F=(80,160)/37|a goes to B and r to S. Base rows (2,1/4) and (1,4), debits (6,12)/37, balances and counts (2,4), six stamps 1, slack 0, headroom 3, hold. With J in the event the answer is the same.|A call that wants a single Bid in an Accept refuses a lawful epoch.|
|At t B also writes r, but with (0,1). One new event (a,r,I), K=5, F=(6,120)/37|a goes to B, but S has emission 0 and sends nothing. r stays with B at weight 0. Debits (6,9)/37, balances (0,3), counts (2,3), standings (0,1). Sum 3 and mean 3/5 pass the door, and only the safety of S fails. So Evaluate rejects, and Check gives invalid. With 5/37 for S solvency fails first.|The mean hides a seller who cannot carry the sale.|
|At t only B registers and writes b, with F=80/37. At v S registers and writes a, and B writes r. F=(80,120)/37|At t B has balance and count 2. At v debits (6,9)/37, balances and counts (2,3), three stamps 1, slack 1, headroom 3/2, hold. Both a and r travel.|A call that looks among the anchors of the last epoch does not find S.|
|At t B alone registers, bids, accepts and ratifies, each act directed to B or to B’s Profile, except b. F=160/37|All cells stay with B. Debit 12/37, balance and count 4, four stamps 1, slack 0, headroom 2, hold|A call that wants two different parties refuses. Whether the network admits this is not for the calls to say.|

**Table (First refusals of an event)** · `tab:pntrade:refusals` Change (`ex:pntrade:reply`) at v on both sides, unless the row says otherwise.

|Change|Answer|
|------|------|
|Give the event an Offer as Item|`kind` at `.item`|
|Do the same, and let target and leg of r end at the Profile of S|`kind` at `entering.current.target`, because the acts come before the events|
|Put the event with boundary t into the persistent list as well|`duplicate` at `entering.new_settlements.accept`|
|Add a new event with r and an absent Accept|`duplicate` at `.ratify`, before the absent act shows|
|Give the new event twice|`duplicate` at `.accept` of either, before the repeated Ratify|
|Put an event with r, an absent Accept and the boundary t into the persistent list|`duplicate` at `entering.new_settlements.ratify`|
|Declare every family but Accept and Ratify, here or in (`ex:pnacts:two`), where nobody sells anything|`missing` at `standing_rules.families[Accept]`|
|Omit only the masses of these two, here or there|`range` at `standing_rules.masses[Accept]`, 0 ≥ 1 fails (`tab:pnset:tests`)|
|Name an absent act as Accept|`missing` at `.accept`|
|Name r as Accept and a as Ratify|`family` at `.accept` with Accept and Ratify|
|Name an absent act as Ratify|`missing` at `.ratify`|
|Name b as Ratify|`family` at `.ratify` with Ratify and Bid|
|Exchange seller and buyer|`party` at `.seller` with S and B|
|Let target and leg of r end at B|`party` at `.seller` with B and S|
|Give the event C as buyer, and let target and leg of a end at C|`party` at `.buyer` with B and C|
|Let target and leg of a end at S|`party` at `.buyer` with S and B|
|Give the event the boundary t|`boundary` with t alone|
|Move the event to the persistent list as it is|`boundary` with v alone|
|Move it there with boundary t|`boundary` with v and t|
|At x of (`tab:pntrade:variants`) give the persistent event the successor of x|`boundary` with this successor alone|
|At x of (`tab:pntrade:variants`) let S write the Accept c of b to B, and give the persistent event c in place of a|`boundary` with x and v|
|Remove a from the references of r|`missing` at `entering.current.act_references` of r with a|
|Do the same where r is a prior act and completes now (`tab:pntrade:variants`)|`missing` at `entering.prior.act_references` of r with a, although the event is new|
|Remove b from the references of r|`bid` at `.item` with I|
|Give the event another Item|`bid` at `.item` with this Item|
|In the two sales of (`tab:pntrade:variants`) exchange r and s in the events|`missing` at `entering.current.act_references` of s with a|
|Omit the event in the copy alone|`binding` at the new list with a expected|
|Move the event to the persistent list in the copy alone|`binding` at the persistent list with a supplied|
|In the two sales reverse the events in the copy alone|The answer stays.|
|Omit the event on both sides|An answer with the standings 1/2 and 1 and W=0. Nothing in it shows the omission.|

## Building side by side · `sec:pntrade:build`

**Table (Pieces)** · `tab:pntrade:pieces` All five are built, and both calls take every family. Sizes estimate lines as in (`tab:pnacts:pieces`), those of a route for each of the two. The shared row goes first. The tests of an event are a function of their own over finished acts, so they need no family table, and the cases need this guide alone. These three can be built while the families before are still being finished. Until its whole path passes, each call still answers an event with `form` and the names Accept and Ratify with `name`, in an act as in the declarations. Until then it takes the seventeen families before these two for all (`dec:pnacts:declared`). Afterwards replace the controls for these answers. In the same step give every earlier Profile that declares all families the rows of Accept and Ratify at the end, with their four coordinates and two masses. So no earlier position moves, and the first missing family stays the same. Last run both records crosswise and all earlier cases again.

|Piece|Program|Tests|First control|Waits for|
|-----|-------|-----|-------------|---------|
|Shared. The six fields for each list in leaves.rs, the Accept first in values.rs|40–80|80–140|(`verif:pntrade:cost`)|—|
|Step 4 for each route. Called in Evaluate after `bindings`, in Check after `legs_and_targets`|110–190|180–300|(`tab:pntrade:refusals`) from `.accept` on, with acts handed over privately|the shared row|
|Cases from this guide alone|—|700–1,100|(`tab:pntrade:mistakes`), (`tab:pntrade:variants`) and (`tab:pntrade:refusals`)|—|
|Reading for each route, with the two last rows of its table of families. Evaluate: `expect`, `kinds_and_duplicates`, `forms`, `declarations`. Check: `answer`, `kinds`, `names`, `coverage`, `index`, and `associate` for the copy|70–130|120–220|The rest of (`tab:pntrade:refusals`), in Check with the copy|reading in (`tab:pnacts:pieces`)|
|Cells for each route. Evaluate: `recipient`, `allocation`. Check: `cell`|30–60|80–150|(`ex:pntrade:reply`) before any standing|cells in (`tab:pnacts:pieces`)|
