# A second epoch · `guide:pnsecond:epoch`

**Goal (Keep the books through silence)** · `goal:pnsecond:scope` Extend [positive widths](widths.md) (`def:pnwidth:input`) to any prior catalogue of Registrations and Opinions. Whatever this guide does not name stays as it is there and in [the first epoch](first-epoch.md) (`goal:pnfirst:scope`). Both calls read the history for themselves and keep complete inline forms (`def:pnfirst:calls`). A participant wrote an act in either list, so H>0. A writer wrote a current act, so n>0. In a first epoch the two are the same people, and a test that asks for the wrong set fails only here.

## Asking the next question · `sec:pnsecond:ask`

**Table (From an answer to the next causes)** · `tab:pnsecond:ask` Carry only the ledger and the schedule that Check recovered (`dec:pniface:verification`). The old successor becomes the current boundary, here called now. The last column follows (`dec:pniface:carry`), (`def:pnfirst:subjects`).

|Field of the new causes|Source|Use and vintage|
|-----------------------|------|---------------|
|Prior acts|the old prior and current acts together, with identities, legs, references and completion unchanged|coordinates used now, vintage unchanged|
|Persistent settlements|the old persistent and new settlements together, every event unchanged (`dec:pniface:event`)|boundary unchanged|
|New settlements|one event for each handshake that completes now, also with an Accept of an earlier epoch (`alg:pntrade:later`)|now|
|P, short for `entering.prior_amounts`|for every person of the recovered ledger the closing F as G and the closing D′ as D|both now|
|Anchors|the old rows, and one for each person whose founding Registration is new|—|
|F|today’s cumulative gross of every participant, the silent included|both now|
|u, price and present Representation|numeraire and price of the schedule, and the next Representation of the old causes|both now, as they already stand|
|w and d|wall and policy of the schedule|both now, also after a hold or a carried policy|
|Current boundary and successor|the old successor and a new Key|—|
|Everything else|a declaration of its own, even where the number stays|both now, or both the new successor for next numeraire, next Representation and announced policy|

## Reading the history · `sec:pnsecond:read`

**Procedure (Dates)** · `alg:pnsecond:dates` Require both current tags on P and F. In mandatory and contextual coordinates of a prior act require current use and a vintage that is neither the current boundary nor the successor. Keys have no order in time, so neither call can ask for more, and the caller warrants every other date. Check still compares each date with the copy, because equal numbers do not make equal declarations.

**Procedure (Completion)** · `alg:pnsecond:completion` Apply (`alg:pnfirst:legs`) to both lists. A current act completes now. A prior act completed at an earlier boundary or completes now, because completion and charging answer different questions (`def:pniface:acts`), (`alg:pniface:ledger`). Only the successor is wrong there. Both families need their whole Binary leg, so Incomplete stays unsupported in both lists (`tab:pnfirst:places`). An Opinion to a Profile without an anchor or to any other node is complete all the same.

**Table (First failure)** · `tab:pnsecond:order` Keep (`tab:pnfirst:priority`), (`rule:pnfirst:competing`) and (`alg:pnfirst:finish`). Within one test take the prior acts before the current ones.

|Step|Extension in order|
|----|------------------|
|2|Kinds and repeated keys within each act list, its inner lists and P. Then an identity in both act lists, still before an unknown kind that waits|
|3|Names, forms and mandatory sets of both act lists. No `form` for a prior act or a row of P as such|
|4, copy|One test over prior acts, then current acts, then P, each as a map (`dec:pnfirst:order`). An act moved to the other list therefore shows at the prior one, missing or extra|
|4, values|First all rows of P, gross before debit, as Amounts in the frame unit. Then the coordinates of prior acts by (`alg:pnsecond:dates`)|
|4, coverage|The act of each anchor in either list, then prior authors against P, participants against the anchors, participants against F, and last act references in either list|
|4, identities|Directly before F ≥ 0 the rows of P in Actor order, each with D > 0 before G ≥ D. Directly after F ≥ 0 the range of the coordinates (`alg:pnfirst:subject`). Settings stay last|

**Table (New failures)** · `tab:pnsecond:tests` These rows extend (`tab:pnfirst:places`) and replace its rows for the same test. A field that begins with a dot belongs to P. The fields of an act follow `entering.prior` or `entering.current`, whichever list holds the act, with its position in that list, also for a sum that is too large (`tab:pnfirst:stops`). A row of P that is missing, extra or repeated stands at `entering.prior_amounts`, and `.actor` serves only the kind of its Key.

|Failed test|Field|Position|Evidence|Reason|
|-----------|-----|--------|--------|------|
|Act identity in both lists, even with another content|`entering.current`|the current row|the prior position first, even if it is the larger, then the current one|`duplicate`|
|Prior author without a row of P|`entering.prior_amounts`|none|the author|`missing`|
|Row of P for somebody without a prior act|`entering.prior_amounts`|the row|its actor|`extra`|
|Participant without an anchor or without a row of F|`frame.anchors` or `entering.gross`|none|the participant|`missing`|
|Anchor or row of F for somebody without an act in either list|`frame.anchors` or `entering.gross`|the row|its actor|`extra`|
|D not above zero|`.debit`|the row|D > 0|`positive`|
|G below D|`.gross`|the row|G ≥ D|`order`|
|Prior coordinate with the current or the successor boundary as vintage|`entering.prior.mandatory` or `entering.prior.contextual`|the act|family, name and the supplied vintage alone|`vintage`|
|Prior act completed at the successor|`entering.prior.completion`|the act|the supplied boundary alone|`boundary`|

**Convention (People in the new failures)** · `conv:pnsecond:defects` Of several missing people name the one with the least Key. If nobody is missing, name the surplus row with the least Key. The two comparisons of P (`def:pniface:entering`) name their person like F ≥ 0 (`conv:pnfirst:comparisons`), and Check lists those that pass directly before F ≥ 0 in Declarations and price (`tab:pnfirst:findings`). Together they leave no negative G. A difference G−D or F−G too large to calculate stands like every column at the person’s row of `entering.gross`. If several columns of a person are too large, each call names the one that it calculates first (`tab:pnfirst:stops`).

## Calculating with both lists · `sec:pnsecond:calculate`

**Table (Who counts where)** · `tab:pnsecond:who` Each result covers everybody in the set beside it and nobody else. The last two rows say when a reason stands in place of a test.

|Result or reason|Covers|
|----------------|------|
|Ledger columns, solvency, source, hull, W, standing and the three displays (`alg:pnfirst:views`)|every participant|
|G, D and N|prior authors, with zeros for a participant without a prior act|
|n, k, charges, stamps, sum, mean, headroom and door|current acts|
|Acts in a person’s Ledger finding|this person’s current acts, possibly none|
|Members of a cell|acts of both lists|
|Safety and gross benchmarks|writers|
|Every `no authors`, and `no acts` at the certificate|an epoch without participants|
|`no acts` at safety and door|an epoch without current acts|

**Procedure (Two counts)** · `alg:pnsecond:books` Count N and n apart and use (`alg:pnfirst:books`). D already holds the charge of every earlier act, also of one that completes now, so charge current acts alone. F−G may be negative, which is a matter of history and no defect here (`def:pniface:entering`). Test solvency at n=0 too, because F can have fallen below D in silence.

**Procedure (Cells across the boundary)** · `alg:pnsecond:cells` Each route puts the two lists together itself and keeps list and row with every member, because a row alone no longer names an act. Fold by (`alg:pnfirst:cells`), within a cell in the order of identity across both lists, and clip only the whole sum, since separate folds lose cancellations (`alg:pniface:allocation`). Date the folded coordinates now. Look up the recipient anew among all anchors, because the Registration of an old target may be new (`alg:pniface:recipients`).

**Procedure (No stamp for silence)** · `alg:pnsecond:gates` A silent person has a standing and no stamp. They enter neither the sum nor k, and neither safety nor the door tests them (`alg:pniface:gates`). Their rate still widens hulls, so W, fence and schedule depend on them. At k=0 run every other part as usual, also the certificate as long as anybody participates, because a selected strength needs its proof without new acts too. Only safety and door then rest on `no acts`.

**Verification (Pay for each reading)** · `verif:pnsecond:cost` Apply (`tab:pnfirst:charges`) to prior acts and P as to current acts, so that no prior row costs one leaf any more. An imported row of P for A with unit U, both tags v and G=D=3/37 has one key and twice five fields (amount tag, unit, use, vintage, text). With single-byte keys that adds 11 work and 176+15=191 read bytes, and storage for the row and 15 payload bytes. An act costs the same in either list. With single-byte keys and no references a Registration takes 15 work and 240+24=264 read bytes, and an Opinion with both signs 1 and no contextual value 25 work and 400+41=441. Names such as Binary or polarity are paid at full length, and a Ratio has no unit to pay for. Compare the leaves with import on both projections. Lengthen only an earlier act’s unreferenced identity by one byte for one extra read byte in Evaluate and two in Check. Repeat one short on each limit (`alg:pnfirst:account`).

## Taking back an Opinion · `sec:pnsecond:pair`

**Example (The causes)** · `ex:pnsecond:causes` The boundaries are t, v and x in succession, with one amount unit U, u=u′=1, Exact with Price error limit zero, K=4, policy 1/2 carried and (`def:pncase:profile`) with (1,0). At t both lists of history are empty and w=p=3/37. A and B register PA and PB in a and b, and in c B gives PA polarity and reaction (1,1). At v these three are prior, and the only current act is d, the same Opinion with (−1,−1). Source equals author, one Binary leg goes to the target at position zero, completion is at writing, and there are no references or contextual values. Each Actor is anchored to their Registration throughout. Use (v,t) for c’s coordinates and (v,v) for d’s. Write the causes at v by (`tab:pnsecond:ask`) with F unchanged. Each record copies its causes under the same editions and omits aids (`def:pnwidth:record`).

**Table (Both ledgers)** · `tab:pnsecond:ledger` All amounts are multiples of 1/370. The acts a, b and c cost 30 each at t, and d alone costs 33 at v. Counts are integers. The last column gives Evaluate’s three gross benchmarks in the same scale.

|Use|Actor|G|D|N|G−D|F−G|n|np|F|D′|B|H|Benchmarks|
|---|-----|-|-|-|---|---|-|--|-|--|-|-|----------|
|t|A|0|0|0|0|30|1|30|30|30|0|1|30,60,215|
|t|B|0|0|0|0|800|2|60|800|60|740|2|60,120,430|
|t|Total|0|0|0|0|830|3|90|830|90|740|3|—|
|v|A|30|30|1|0|0|0|0|30|30|0|1|—|
|v|B|800|60|2|740|0|1|33|800|93|707|3|93,192,648|
|v|Total|830|90|3|740|0|1|33|830|123|707|4|—|

**Calculation (First standing)** · `calc:pnsecond:first` Rates and emissions are both (0,1) in the order A,B, and the base rows are (2,0) and (1,2). B reaches both and A only itself, which gives the hulls [0,1] and [1,1] and W=1. Multiply (`calc:pnwidth:gain`) by 75/16. At b=32 the enclosing neighbours have numerators 31427275053 and 31427275054, so strength one fails and zero is selected with q=0. At zero B keeps 41/81, the weighted sum of the first four powers of 2/3 (`calc:pncase:shares`). Final counts (161,82)/81 and amounts (80,82)/81 give the standings (80/161,1), full and reduced. Expect enclosing ranges under (`alg:pnwidth:constant-out`).

**Example (First delivery)** · `ex:pnsecond:first` For Check by hand supply one attempt (1,[7,8]) and ZeroAnchor A [49/100,1/2], B [1,1]. Both writers clear safety. Only B covers another charge. B clears both thresholds. A’s hand range touches the door, but Evaluate’s narrow range proves A below it. The true stamps sum to 402/161 with mean 134/161 and headroom 321/322. On the hand ranges the bounds are [249/100,5/2], [83/100,5/6] and [99/100,1]. The door passes, and slack is 1. At T=16/75 the gains at 63/740 and 33/370 both exceed 1 (`calc:pnwidth:probes`), and the step 3/370 exceeds 3/740. Thus `cap` gives ideal, wall and price 33/370 (`tab:pnwidth:probe`).

**Example (Second delivery)** · `ex:pnsecond:second` The cell of c and d stays at B with coordinates (0,0). The base rows (2,0) and (0,2) leave each alone. Emissions (0,1), counts (1,3) and amounts (0,707/370) give singleton hulls, the standings 0 and 707/1110, and W=0. Record one attempt (1,[0,0]) and Unique. B alone has a safety test, a stamp and another charge covered. All three displays fail for A and pass for B. Slack is 3. Sum and mean 707/1110 pass with headroom 76/555. The floor lies below 627/7400, and 33/370−33/3700=297/3700 lies below the floor. Thus `floor` gives ideal, wall and price 3/37.

**Verification (Carry)** · `verif:pnsecond:carry` At both boundaries solvency, capacity, policy, certificate 0 ≤ 1, exact error 0 ≤ 0 and lead pass, and at v D > 0 and G ≥ D for A and then for B. Require delivery, valid recovery of each emitted record and validity of each hand record on its own support. Apply (`alg:pnwidth:schedule`) with floor 3/37. Policy leaves t with (v,t) and enters v with (v,v). The old vintage in both inputs gives `vintage`, in the copy alone `binding`. Change c’s completion to v in the copy alone, which a reader who compares only coordinates would miss. Reverse the prior list for the same answer.

**Table (Isolate the mistake)** · `tab:pnsecond:variants` Use (`ex:pnsecond:causes`) except where changed. Both programs can make the same mistake, so compare each with the answer here and not only with the other.

|Change or observation|Distinguishing answer|
|---------------------|---------------------|
|At v inspect the ledger|All acts at the new price leave A at −3/370, insolvent. Without D B’s rate is 767/1110. Without N it is 707/370, and A has no count.|
|At v inspect cell and safety|Separate folds give W=707/1110. A safety test for silent A refuses a valid write.|
|Omit d at v|Both stay in the books. W=1, zero again, same standings. The certificate is 0 ≤ 1 and not `no acts`. Sum and headroom zero, no mean, slack 4. The gains at 693/7400 and 363/3700 exceed one, so the next pair is 363/3700. Dropping history at k=0 would lower the wall to 3/37.|
|Give A gross 29/370 at v only|Solvency fails for A at −1/370, although A writes nothing.|
|Keep only b at t with F=40/37, then no act and the same gross|At v B still has H=1, D′=3/37 and standing 1. Both walls hold at 3/37, and the held one needs new tags.|
|Delay a and A’s funding until v, omit d and carry policy 2/5 from t|At t c stays at B, with rate 1, W=0 and hold 3/37. At v A pays 3/37 and c reaches A, with the first map above. A’s sole stamp clears 2/5 even at 49/100, and the pair rises to 33/370. The old destination would give A zero. A row of P for A gives `extra`.|
|Repeat c as d’s identity and set A’s D to zero|The duplicate wins. Restore d for `positive`. Then take G=0 and D=3/37 for `order`. Without A’s row of P expect `missing`, although A is silent.|
|Give A’s D the vintage t|`vintage` at `entering.prior_amounts.debit` with v expected|
|Give c the vintage v on both sides, then in the copy alone|`vintage` at `entering.prior.mandatory` with v alone, then `binding`. A reader who redates both sides misses both.|
|Set c’s completion to x on both sides|`boundary` at `entering.prior.completion` with x alone|
|Let d refer to b, then on both sides to an absent act|The reference across the lists succeeds. Then `missing` at `entering.current.act_references`.|
|Give B gross 799/370 at v only|Increment −1/370 and rate 706/1110. No call can tell that this history is wrong (`arg:pniface:joins`).|

## Building in order · `sec:pnsecond:build`

**Table (Separate controls)** · `tab:pnsecond:pieces` The sizes estimate lines under `epoch` (`tab:pnfirst:portions`). The first row goes first and judges nothing. The other three need no word between them and can go side by side (`verif:pnfirst:order`). Each call refuses both lists at its entry until its own controls pass, so that no half reading answers. Even then the call already pays for every field of both, so a small limit can end with `limit` where it gave `form` before. Last run both records crosswise and the first epochs again. Their answers stay, except in three points. Check tests the range in the order of (`alg:pnfirst:subject`), so it shows more comparisons beside a `range`, and where something else fails before it, that is named instead. Evaluate names the missing person with the least Key (`conv:pnsecond:defects`), no longer the author of the least act. Both calls pay a little more without a history too, so a limit that was just enough can end with `limit`. Then measure growing prior counts at a fixed current count, with read, storage and work apart.

|Piece|Program|Tests|First control|
|-----|-------|-----|-------------|
|Leaves and places for either act list and P|90–130|100–200|Both projections (`verif:pnsecond:cost`), with equal inner offsets in different lists|
|Evaluate, `settings`, `account`, `groups`, `gates`, `displays`|400–550|500–900|(`tab:pnsecond:order`), then columns and cells against (`tab:pnsecond:ledger`)|
|Check, `settings` with the copy, `books`, `runs`, `gates`|500–700|600–1,100|The hand records, then each map of the copy reversed and changed alone|
|Cases from this guide alone|—|1,300–2,300|(`tab:pnsecond:tests`), (`tab:pnsecond:who`) and (`tab:pnsecond:variants`) row by row|
