# Build both calls through the first epoch · `guide:pnfirst:epoch`

**Goal (One complete calculation)** · `goal:pnfirst:scope` Build (`ex:pncase:evaluate`) and (`ex:pncase:check`) for an empty prior catalogue, Registration and anchored single-leg Opinion, no settlements, rational amounts, inclusive minima and exact hold. Use (`def:pncase:profile`) and its controller constants with fixed floor 3/37, one domain per family, unit profiles, weights and self base, one unit hop, grid (1,0), e=1/400 and margin 5/4. Allow variable identities, multiplicities, signed coordinates, gross, positive numeraires, capacity and policy announcements, including the empty epoch.

## Ownership and types · `sec:pnfirst:types`

**Decision (One new subtree)** · `dec:pnfirst:tree` Build crate-private epoch beside the closed reference in packages/numerics/src. Re-export only calls and public data at release (`dec:pniface:facade`). Review callbacks and imports for paths to the reference or from Check to Evaluate (`def:pninside:owners`).

**Table (Exports within epoch)** · `tab:pnfirst:exports` Files below are relative to epoch/. Keep everything private except the indicated handoffs. A checked type has private construction in the module establishing its premises. Neither route accepts the other’s checked types.

|Module|Visible surface and promise|
|------|---------------------------|
|values.rs|Public passive fields below. Within epoch only, row declarations with their measure, whole-field equality, expression nodes and fault. No semantic lookup, decision or validated subject.|
|account.rs|Within epoch, one tariff for import, construction, comparison and exact work, with limits, receipts and faults.|
|leaves.rs|Within epoch, count and walk leaves and lend a row with both places and typed content. Inner lists take the current act with its supplied position and use offsets within that act. Each call chooses the projection and class of its refusals by itself and takes the reason from (`conv:pnfirst:places`).|
|ordering.rs|Within epoch, paid ordering, comparison of full keys including incidence triples and binary lookup with supplied positions. Each call chooses the rows and keys and handles repetitions and absence.|
|arithmetic/mod.rs|Within epoch, separate producer and verifier operations on Values with an exclusive account. Private producer.rs and verifier.rs above one private loan. Only these files import nrz.|
|evaluate/mod.rs|The entry `run` is visible inside epoch only. Own assessment, schedule, delivery and assembly.|
|evaluate/request.rs, evaluate/refusal.rs and evaluate/gates.rs|Within Evaluate only. Request validates causes and builds Subject with ordered indices. Refusal builds faults and their evidence. Gates computes displays and tests the write.|
|evaluate/accounts.rs|Parent alone calls account on Subject. Return Books with ledger and solvency, and on solvency Frozen with cells, sparse rows, emission and source rates.|
|evaluate/standing.rs|Parent alone calls solve on Subject and Frozen. Return Solution with hulls, width, attempts, selection, image proof and standing, or stop.|
|check.rs|The entry `run` is visible inside epoch only. Own fresh indices, incoming columns, proofs, findings and recovered state. No producer helper.|
|check/copy.rs, check/acts.rs and check/books.rs|Within Check only. The comparison of the copy, then the rules for acts, anchors and F, then all that is recovered for persons.|

**Decision (Keep both translations inside Arithmetic)** · `dec:pnfirst:access` Keep both halves in the sole nrz module. Visibility cannot prevent cross-calls. Review imports and spoil each half separately (`verif:pninside:exchange`).

**Definition (Calls and notation)** · `def:pnfirst:calls` evaluate borrows Causes, check independent Causes and Record. Each takes fresh Limits and owns its result and Receipt. The tables describe the whole offer. Introduce fields and variants only when a portion reads or produces them. Every Rust value is complete. Document decoding awaits (`open:pniface:decoder`).

**Definition (Field forms)** · `def:pnfirst:fields` Key is a byte tag then opaque bytes, compared lexicographically. Tags 0–8 denote boundary, actor, profile, act, item, domain, role, declaration and evidence. Preserve unknown tags. Natural uses ASCII digits without leading zeros except 0. Fraction permits minus for negatives and /denominator for reduced denominators above one. Exact adds ordered expression nodes on earlier indices, result last (`req:pninside:binding`). Relation is <, ≤, ≥ or >. Support is an exact Value or ordered closed rational endpoints on one subject. Omit empty evidence lists (`def:pniface:values`).

**Definition (What a Value is about)** · `def:pnfirst:subjects` Value carries number, quantity with applicable Frame unit, boundary of use and vintage of declaration. Frame supplies interpretation and rows supply keys. Counts include N,n,H,k,K, capacity differences and depth. G, D, F, residual, increment, charge np, D′, B, their totals, full standing, gross benchmarks and granularity quantum are amounts. Prices and numeraires are amounts per act. A Representation always names Frame’s amount unit. Its grid and error limit use amounts per act for Price and ratios for Wall, even at zero. Other magnitudes are ratios. Both tags are current in causes, attempts and results, with these exceptions. For u′, announced d′ and the next Representation both name the successor. The scheduled wall, its ideal update and the effective floor apply next, retaining the current declaration vintage on hold. Carried d′ applies next with current vintage. The scheduled price takes both tags of u′. When scheduled values become current inputs at the next boundary, both tags name that boundary. Wrong tags contradict the subject (`dec:pniface:association`).

**Table (Names with a meaning here)** · `tab:pnfirst:names` Use ASCII declaration Keys for these names, laws, units and editions. Each route interprets them independently. Require exact map coverage, including the coordinates of each listed family (`def:pniface:families`). In these roles a name or relation that is not listed gives Unsupported, even if a listed name is then missing. A wrong coordinate set for a listed family contradicts coverage instead.

|Place|Names|
|-----|-----|
|Mathematical edition and record form|FirstMath, FirstRecord|
|Families with their coordinates|Registration with none, Opinion with polarity and reaction|
|Leg of either family|One, from the author’s actor key as source to a person’s profile key as target and endpoint, with role Key Binary (`alg:pniface:recipients`) and position 0|
|Controller law|InterimWall (`alg:pniface:next`)|
|Activation law with its parameter, gain law, reference lemma|ClampedModel with e (`def:pnderiv:model`), WallGain (`lem:pnderiv:wall-cap`), ReferenceCap (`fact:pnderiv:reference`)|
|Comparison rules of the controller|deadband ≤, absolute-cap ≤, relative-cap ≤, floor ≥, policy ≤|
|Thresholds of the Profile|fence ≤, safety ≥, door ≥|
|Relation at an error limit|≤|

**Table (Complete input fields)** · `tab:pnfirst:input` Causes contains Frame, Entering, Present, Controller and one inline standing Profile. Any declaration key may name it. Supply complete rows including empty lists, preserving duplicates and exactly one payload per alternative. No object map or field state. The word here marks the only content of its place that this guide supports.

|Group|Fields and variants|
|-----|-------------------|
|Frame|Math and form Keys, current and successor boundaries, caller’s interpretation declaration key, overrides from name to Value (none here), amount unit, granularity Rational or Integral with its quantum (Rational here), map from actor to the keys of the person’s Profile and Registration|
|Entering|Prior and current Act lists, prior (G,D) and completed F maps by actor, persistent and new Settlement lists (only current Acts and F may have rows here)|
|Act|Identity, author, family, source, target, incidence list of (role, endpoint, unsigned 32-bit leg position), separate mandatory and contextual maps from declaration name to Value within this family, lists of referenced act and profile keys, Complete(boundary) or Incomplete(missing roles). Incomplete is unsupported here.|
|Settlement|Item, Accept, first correct completing Ratify, buyer, seller, completion boundary|
|Present|Boundary, u, w, d, count Value K with Natural magnitude, supplied price or RecoverFromProduct, charge proof by identity (here) or witness, Representation|
|Controller|Fixed (here) or witnessed ridge floor, law identity, full-strength rung Value (1 here), relative deadband, absolute and relative caps, comparison rules from name to Relation, next boundary and numeraire, next Representation, carry or an announced policy Value|
|Representation|Exact (here) with admitted forms Rational or Definition (Rational alone here) or grid with origin, quantum, allowed indices, selection and tie rules. Both bind boundary, unit, error metric Price or Wall, limit and the Relation at the limit|
|Profile|Its declaration key, coordinate names with both clipping ends by family, mass by family and domain with one row for each domain that supports the family (one here, which both families may share), weight for exactly these domains, self base, activation law and parameters by name, gain law, reference lemma (here) or domain witness, depth, depth masses and hop shape with one entry for each hop from the first, descending rung list (1,0 here), margin, thresholds from name to Relation. It lists Registration and Opinion here, for an empty epoch too.|
|Record|Form, math, full Causes copy, ordered (rung Value, mC support) attempts, Image, keyed witness list. Only a separate optional aids list of opaque byte strings may be omitted.|
|Image|Unique without payload, Trial with ordered point and image supports, or ZeroAnchor with image supports|
|Witness|Evidence key, relation, ordered operands, supports and earlier evidence keys|
|Call envelope|Full Causes and Limits, plus full Record for Check. Each limit is a required inline unsigned 64-bit maximum.|

**Definition (Record)** · `def:pnfirst:record` Require FirstMath and FirstRecord, full Causes copy, one attempt at rung one on ratio mC, Unique and no binding witnesses. Exact zero and [0,0] mean the same support. Reject extra binding payloads. Skip optional aids even if malformed (`dec:pniface:optional-aids`).

**Convention (How a comparison is written)** · `conv:pnfirst:comparisons` In both answers a comparison names the person it concerns, if any. It holds both operands with their supports, the relation and pass, fail or indecisive. An exact operand is its own support. An inequality keeps its operands in the order in which this guide writes it, as in B ≥ 0. Decide an equality by comparing the operands directly, because their difference can be larger than nrz accepts for one number. If it fails, show whichever of ≤ and ≥ fails, with the supplied operand on the left or, if none is supplied, the one that this guide writes first. A pass over an empty set names its reason in place of operands.

**Table (Owned output types)** · `tab:pnfirst:output` Every section carries its subject and either its data or the reason why it is inapplicable (`def:pniface:results`). Outside the record’s copy lists of acts, cells and persons stand in key order, a Registration’s cell by its act (`dec:pniface:association`). The caller compares ledger, standing and schedule of both answers, including order, quantities, dates and exact or ranged form (`dec:pniface:verification`). No result variant turns a stopped computation into evidence.

|Type|Fields or alternatives|
|----|----------------------|
|Evaluation|Stopped with Fault and labelled diagnostics (a list of Findings, possibly empty), rejected with Assessment, gates passed without delivery with Assessment and Barrier, or delivered with Assessment, Schedule and Record|
|Assessment|Ledger, solvency by author, capacity, signed slack, policy, balance comparison by person, benchmarks by writer (payment, wall and door) and the fields after solvency|
|After solvency|Solution, certificate, act stamps, stamp sum, optional mean, headroom, writer safety, door and both standing comparisons by person, or the single reason `solvency`|
|Ledger|Charges (act, author and present price with vintage), columns by actor and totals of the same eleven columns, all zero without authors|
|Columns|Prior gross G, prior debit D, prior count N, residual G−D, increment F−G, added n, charge np, gross F, debit D′, balance B and count H|
|Solution|Cells, sources and hulls by actor, W (exact whenever its point is known), attempted rungs and supports, selected rung, image evidence and standing by actor|
|Cell|Member acts, recipient Actor and weight term. Each Registration has one, with its author as recipient.|
|Source and hull|Rate, emission and home, which is the diagonal with the self base, then least and greatest contributing rate|
|Standing|Reduced r and full ur, both exact whenever the point is known, as always at width zero|
|Stamp|Current act and its author’s reduced standing|
|Schedule|Effective boundary, numeraire, wall and price pair, floor, policy, branch, ideal update|
|Barrier|Completed undecided branch or proved impossible delivery, with predicate and evidence|
|Judgment|Findings, the unvisited suffix, an optional sharper remark and exactly one of valid with recovered Ledger, standing of every person and Schedule, invalid, gates passed without delivery with Barrier, or not established with Fault or missing premise|
|Finding|Part, key or range, subject (a person, none for a closing finding), dependencies, state, comparisons as evidence, and what the part recovered (`tab:pnfirst:findings`) or the witness of its refusal. Check’s own attempt and delivery evidence stands here.|
|State of a finding|Established, contradicted, defective, unresolved with cause or inapplicable with reason. For supports distinguish contained, refuted, defective and unable.|
|Limits|Three finite unsigned 64-bit maxima for bytes read, storage charged and work|
|Fault|InvalidRequest, Unsupported, PremiseNotEstablished, ResourceExhausted, Interrupted or BackendFailure, with operation, subject and field, phase, predicate, cause, available witness and accounting context including category, limit, known spend and requested increment when known|
|Receipt|Operation, subject index when known, phase, implementation, dependency, toolchain, cause and per-category known or unavailable usage with provenance, fresh or reused status, preparation, production and verification subtotals and included children. First tariff uses one fixed (read, storage, work) triple per phase and their sum including all exact child work, fresh state and no reuse|

## Run a bounded call · `sec:pnfirst:run`

**Decision (Deterministic traversal)** · `dec:pnfirst:order` Compare maps by full key after sorting indices. This includes acts, settlements, anchors, F, coordinates, weights, masses, parameters, thresholds, rules and witnesses. Pair acts by identity and compare their inner lists only within the pair. The key of a leg is its whole triple, ordered by role, endpoint and position, so a changed leg is one missing and one extra. Compare source and target separately. Compare act references and profile references as two separate maps keyed by the referenced Key. Each is a set, so a permutation changes no link (`dec:pniface:association`). In the caller’s causes reject duplicate map keys and a key repeated within either reference list (`def:pniface:subject`). In the copy alone any repetition is an association difference. Preserve rung, attempt, depth and node order and compare every other list by position. Compare all binding fields including interpretation, units, vintages, canonical bytes and operand indices (`dec:pniface:association`).

**Procedure (First refusal)** · `alg:pnfirst:priority` Finish each step of (`tab:pnfirst:priority`) before the next, except that the caller’s causes are imported whole right after the opening (`alg:pnfirst:account`). Import the record’s copy of Causes under limits, but use it only for comparison in step 4. Never validate it separately. Where no precedence is given, each route chooses its own deterministic order. But both test the two representations, limits included, before they multiply the present price, because a size that cannot be calculated must not hide a proved defect (`rule:pnfirst:competing`). Report the test that actually failed (`dec:pniface:stop`) with the place and reason of (`conv:pnfirst:places`). Operational stops preempt unproved conclusions.

**Convention (One place and one reason for each failed test)** · `conv:pnfirst:places` Both calls report the same failed test at the same place and with the same literal reason. Tests that apply to every field stand in (`tab:pnfirst:reasons`), those of lists and acts in (`tab:pnfirst:places`), those of declarations, evidence and gates in (`tab:pnfirst:tests`) and stops in (`tab:pnfirst:stops`). A test with a row of its own in the last three follows that row. A place is the projection, group and field of (`tab:pnfirst:input`) with the position of the row in the supplied list, counted from zero. In Frame and Entering a row is one place, except that every field of an act has its own. What stands beside a refusal is settled in (`conv:pnfirst:evidence`). The part that Check names stands in (`alg:pnfirst:finish`), and what an established finding shows in (`tab:pnfirst:findings`).

**Convention (What a refusal shows)** · `conv:pnfirst:evidence` The evidence column of a table names it. Both operands, both ends and every comparison are comparisons of numbers with their relation (`conv:pnfirst:comparisons`). Everything else is the witness of the refusal, which has nothing to do with the Witness rows of a record (`tab:pnfirst:input`). Expected and actual, both Keys and both boundaries are pairs without a relation, first what has to stand there and then what was supplied. Both positions are offsets in the supplied list, the smaller one first, and never the position inside a leg. A single item stands as it was supplied, or as it is required if it is missing. Inside an act the witness also says which row is meant, a leg by its triple, a coordinate by family and name and a reference by offset and key. If the column names only these, nothing more is shown, and with a dash nothing at all.

**Convention (Where the evidence stands)** · `conv:pnfirst:witness` In Evaluate the fault carries comparisons and witness alike. In Check the finding that ends the check carries them, the comparisons in its list and the rest as its witness, and the fault beside it has no witness. That finding also keeps its own comparisons that had already been decided. Pay for all of it before building it (`dec:pnfirst:charges`).

**Convention (Places in the copy and in an attempt)** · `conv:pnfirst:prefix` A difference of the record’s copy is reported at `Record.causes.` followed by the caller’s field, with the position in the copy, or in the caller’s list if the copy lacks the row. It shows a pair, the caller’s field as expected and the copy’s as actual, a Value always whole. If only one side has the row, the other side stays empty. The side that has it shows the key of the row, of two Keys the first. A leg shows instead the position from its triple, a coordinate its Value and a row without a key its Value too. A leg that differs stands at its act’s `.incidence`, because its whole triple is its key. The fields of an attempt are `Record.attempts.rung`, `Record.attempts.support` and, for the number at an end of a range, `Record.attempts.support.low` or `Record.attempts.support.high`.

**Table (Tests of every field)** · `tab:pnfirst:reasons` Report these at the field that fails, with the position of its row and for a repeated key of either row. Inside an act the position is that of the act.

|Failed test|Evidence|Reason|
|-----------|--------|------|
|Edition that is not FirstMath or FirstRecord|the Key|`edition`|
|Kind that is unknown or stands in the wrong place|the Key|`kind`|
|Key repeated in a map or in a list of references|both positions|`duplicate`|
|Name that is not listed (`tab:pnfirst:names`)|the Key|`name`|
|Relation that is not listed (`tab:pnfirst:names`)|the relation|`relation`|
|Alternative that this guide does not support|the alternative|`form`|
|Setting with another number or length of its list (`dec:pnfirst:settings`)|the supplied number or list length|`setting`|
|Quantity of a Value|expected and actual|`quantity`|
|Unit of a Value or Representation|expected and actual|`unit`|
|Boundary at which a Value is used|expected and actual|`use`|
|Vintage of a Value|expected and actual|`vintage`|
|Spelling of a number|the number|`spelling`|
|Supplied number too large|the number|`size`|
|Difference between the copy and the caller’s causes|expected and actual, or the side that exists (`conv:pnfirst:prefix`)|`binding`|

**Table (Tests of lists and acts)** · `tab:pnfirst:places` A field that begins with a dot belongs to an act and follows `Entering.current`. An act has the fields `.identity`, `.author`, `.family`, `.source`, `.target`, `.incidence`, `.mandatory`, `.contextual`, `.act-references`, `.profile-references` and `.completion`, and a leg inside `.incidence` has `.role`, `.endpoint` and `.position`. A whole act that is missing, extra or repeated stands at `Entering.current` with its position (`conv:pnfirst:prefix`), and `.identity` serves only the kind of its Key.

|Failed test|Field|Position|Evidence|Reason|
|-----------|-----|--------|--------|------|
|Author without an anchor or without a row of F|`Frame.anchors` or `Entering.F`|none|the author|`missing`|
|Anchor or row of F for somebody who wrote no current act|`Frame.anchors` or `Entering.F`|the row|its actor|`extra`|
|Row in a list that has to be empty here|`Frame.overrides`, `Entering.prior`, `Entering.prior-amounts`, `Entering.persistent-settlements` or `Entering.new-settlements`|the row|override name, act identity, actor or settlement Item|`form`|
|F below zero|`Entering.F`|the row|both operands|`nonnegative`|
|Anchor that names an absent act|`Frame.anchors`|the anchor|the key of the act|`missing`|
|Anchor whose act has another family, author or target|`Frame.anchors`|the anchor|the key of the act|`anchor`|
|Profile with two anchors|`Frame.anchors`|either anchor|both positions|`anchor`|
|Family that is not listed|`.family`|the act|the family|`name`|
|Opinion in portions 2 and 3a|`.family`|the act|the family|`form`|
|Incomplete|`.completion`|the act|the missing roles|`form`|
|Completion at another boundary|`.completion`|the act|both boundaries|`boundary`|
|Source that is not the author|`.source`|the act|both Keys|`source`|
|Registration for a Profile that its author’s anchor does not name|`.target`|the act|both Keys|`target`|
|No leg at all|`.incidence`|the act|the required triple|`missing`|
|One of several legs that is not the required triple|`.incidence`|the act|the extra triple|`extra`|
|Role that is not listed|`.incidence.role`|the act|the triple|`name`|
|Endpoint of a single leg that is not the target|`.incidence.endpoint`|the act|the triple and the target|`endpoint`|
|Position of a single leg other than 0|`.incidence.position`|the act|the triple|`position`|
|Mandatory coordinate missing|`.mandatory`|the act|family and name|`missing`|
|Mandatory coordinate that the family does not have|`.mandatory`|the act|family and name|`extra`|
|Mandatory value outside [−1,1]|`.mandatory`|the act|family, name and both operands|`range`|
|Reference to an absent act|`.act-references`|the act|offset and key|`missing`|

**Table (Tests of declarations, evidence and gates)** · `tab:pnfirst:tests`

|Failed test|Field|Position|Evidence|Reason|
|-----------|-----|--------|--------|------|
|Rule, threshold, parameter, family or coordinate not declared|its list with the name in brackets, as in `Controller.rules[deadband]`|none|—|`missing`|
|Declared coordinate that the family does not have|`Profile.clips.coordinates`|the coordinate|family and name|`extra`|
|Mass for a domain without a weight|`Profile.masses`|the mass|the domain|`missing`|
|Weight for a domain without a mass|`Profile.weights`|the weight|the domain|`extra`|
|Family with no mass or with several|its list with the name in brackets, as in `Profile.masses[Opinion]`|none|—|`setting`|
|Successor equal to the current boundary|`Frame.successor`|none|both Keys|`successor`|
|Boundary of Present, Controller or a Representation that is not Frame’s|that boundary|none|both Keys|`boundary`|
|Numeraire not above zero|`Present.u` or `Controller.next-u`|none|both operands|`positive`|
|Fixed floor other than 3/37|`Controller.floor`|none|both operands|`floor`|
|Wall below the floor|`Present.w`|none|both operands|`below floor`|
|Price other than uw|`Present.price`|none|both operands|`price`|
|Error limit other than zero|`Present.representation.limit` or `Controller.next-representation.limit`|none|both operands|`zero limit`|
|Attempt missing|`Record.attempts`|0|the required rung Value|`missing`|
|Attempt too many|`Record.attempts`|1|the extra rung Value|`extra`|
|Rung other than one|`Record.attempts.rung`|0|the failed comparison, or both Values without a relation if the rung is too large for nrz|`rung`|
|Lower end of a support above the upper|`Record.attempts.support`|0|both ends|`order`|
|Support that excludes zero|`Record.attempts.support`|0|both comparisons|`support`|
|Author with a negative balance|`Entering.F`|the author’s row|both operands|`solvency`|
|More current acts than K|`Present.K`|none|both operands|`capacity`|
|Wall above the policy|`Present.d`|none|both operands|`policy`|
|Writer below the wall|`Present.w`|none|the writer and both operands|`safety`|
|Stamps below the door|`Present.d`|none|both operands|`door`|
|Floor target outside the hold|`Present.w`|none|both comparisons|`hold`|
|Next policy below the next wall|`Controller.policy` if announced, `Present.d` if carried|none|both operands|`next policy`|

**Table (Stops)** · `tab:pnfirst:stops` A calculation beyond what nrz accepts for one number is Unsupported (`dec:pninside:classify`). Only where the row asks for them, name the operation `add`, `subtract`, `multiply` or `divide` and the column, which is the field of the answer being filled, in lowercase with hyphens as in `prior-gross`, `balance`, `rate` or `stamp-sum`. Category, debit and cause are fields of the fault itself (`tab:pnfirst:output`). The two calls calculate differently. One can stop at another operation or column than the other, or finish where the other stops. If both stop at the same calculation, class, part, place and reason agree. The last five rows test a call against itself. Only its own mistake can fail them, so they give BackendFailure. The same class with `identity`, at the field that it serves, is due if a call counts other than k acts or no longer finds a row that it has found before.

|Failed test|Field|Position|Evidence|Reason|
|-----------|-----|--------|--------|------|
|Present price too large to calculate|`Present.price`|none|—|`size`|
|Hold too large to calculate|`Present.w`|none|—|`size`|
|Next price too large to calculate|`Controller.next-u`|none|—|`size`|
|An author’s charge np, debit, balance, emission, rate, standing or benchmark too large|`Entering.F`|the author’s row|operation, column or benchmark|`size`|
|Total of the ledger too large|`Entering.F`|none|operation, column and Actor key at which the sum stopped|`size`|
|Stamp sum too large|`Entering.current`|none|operation, column and Actor key at which the sum stopped (`alg:pninside:stamp-size`)|`size`|
|Mean, headroom or door product too large|`Entering.current`|none|operation and column (for kf, `headroom` in Evaluate and `door` in Check)|`size`|
|Read, storage or work spent|`account`, or for work lent to nrz the field that it serves|none, or the row of that field if any|category and debit|`limit`|
|Account beyond 64 bits|`account`|none|—|`u64 overflow`|
|List with more rows than a place can count|`account`|none|—|`row position`|
|Length of a result beyond 64 bits|the field that it serves|the row if any|the operation|`text length`|
|Division by zero|the field that it serves|the row if any|the operation|`nonzero divisor`|
|Any other refusal by nrz|the field that it serves|the row if any|the cause|`nrz refusal`|
|The two balances of Check differ|`Entering.F`|the author’s row|expected and actual|`identity`|
|Schedule of Evaluate for another boundary or with another wall|`Epoch.schedule`|none|expected and actual|`hold`|
|Schedule of Evaluate with its wall below its floor|`Epoch.schedule.floor`|none|the failed comparison|`floor`|
|Schedule of Evaluate with a price other than u′w|`Epoch.schedule.price`|none|the failed comparison|`identity`|
|Schedule of Evaluate with a step above a cap|`Epoch.schedule.wall`|none|the failed comparison|`cap`|

**Table (Priority on both routes)** · `tab:pnfirst:priority`

|Order|Decision|
|-----|--------|
|1|Open. Read caller math and form before record headers. An edition is its whole Key, tag and bytes. An unknown pair gives Unsupported, and nothing in an unknown form is judged.|
|2|Bounded import, shape, kinds and repeated keys, also inside an act (`dec:pnfirst:order`). Test the kinds of missing roles in an incomplete act. The list is no map, so a repeated role gives no `duplicate`. A row in a list that has to be empty is imported but not tested here, because its presence alone gives `form` in step 3. Unknown kind is Unsupported. A known kind misplaced or a duplicate is malformed. Only a listed family fixes the kinds of source, target and endpoint, so they stay untested in an act of any other.|
|3|An unlisted name, role or relation (`tab:pnfirst:names`) or an unsupported form gives Unsupported. Unsupported forms include an Opinion act in portions 2 and 3a, Incomplete and any override, prior row or Settlement. Only then does a missing rule or threshold or a wrong mandatory coordinate set, declared or in an act, contradict coverage.|
|4, copy|Check alone compares the full copy with the caller’s causes (`dec:pnfirst:order`). Any difference, including an extra or repeated row, contradicts association.|
|4, values|Subject and spelling of every caller Value.|
|4, coverage|Families, masses, weights, parameters, anchors, F and act references (`alg:pnfirst:coverage`).|
|4, identities|Bounds and identities (`alg:pnfirst:subject`), bindings and legs (`alg:pnfirst:legs`), the price product last. A fixed floor other than 3/37 contradicts (`def:pniface:declarations`).|
|4, settings|The supported choices (`dec:pnfirst:settings`), last so that an unsupported setting cannot hide a proved defect (`dec:pniface:judgment`).|
|Effect|Malformed or contradictory causes give InvalidRequest and on proof invalid in Check, respectively defective or contradicted. Malformed are only a `duplicate`, a misplaced `kind` and a wrong `spelling`. Unsupported stops Evaluate and gives not established in Check. Width and hold apply only when reached.|

**Rule (Competing refusals)** · `rule:pnfirst:competing` An inability must not hide a proved defect (`dec:pniface:judgment`). So remember an unknown kind until step 2 ends and a number too large until all values of step 4 are read, and go on with the other tests, the dates of that number included. Report a defect found on the way. Without one return the first inability remembered before going further. Only refusals of supplied numbers and kinds wait like this, those of an attempt included (`alg:pnfirst:attempt`). A calculation that is too large ends the call where it arises, because no later defeat is proved yet. A spent limit, an overflowing account or an interruption stops at once. Step 3 differs, because an unlisted name leaves open which names have to be there.

**Decision (Settings with one supported choice)** · `dec:pnfirst:settings` In step 4 compare every number in the Profile, the number of supporting domains per family, the grid and hop lists and the Controller’s full-strength rung, deadband and caps with (`goal:pnfirst:scope`). Any difference in these settings gives Unsupported, even margin zero, grid (1) or a listed family without a mass row. Equality establishes the required bounds. Test those bounds explicitly when a guide admits more choices (`tab:pninside:subject`). This scope test precedes the gates and concerns declarations only. A wrong rung in the record’s attempt is no setting but defective evidence (`alg:pnfirst:attempt`).

**Procedure (Start before trusting sizes)** · `alg:pnfirst:account` Start fresh. Before each event check overflow (Unsupported), then read, storage and work, committing all or none. A list of more than 2³² rows is such an overflow once its header is paid, because a place holds a row number in 32 bits. Open before input. If opening fails use a fixed allocation-free slot with Receipt, category, limit, zero spend and requested debit. Evaluate stops ResourceExhausted. Check returns not established, opening unresolved and remainder unvisited. After the opening import the caller’s causes whole, then name the subject in the reply, and only then test them, the edition included. An earlier stop names no subject. Check imports the whole record once the caller’s edition is recognized, and only then tests the record’s own edition. Both calls charge import and this naming to preparation. Evaluate also charges its tests of the subject there, derivation to production and any evidence checks to verification. Check charges everything else after the opening to verification, findings included. Name plan, tariff, crate and pin. Mark compiler unavailable in the call and record it at verification (`def:pniface:receipts`).

**Decision (A tariff and no measurement)** · `dec:pnfirst:charges` One declaration defines each row and its measure, also for outputs. Pay before allocation including failed work. A refusal needs its evidence, so if that exceeds a limit the answer is `limit` (`tab:pnfirst:stops`). Never refund. This bounds requested buffers, excluding stack and allocator overhead, subject to (`req:pnfirst:reserve`). Report tariff separately from unmeasured usage.

**Table (Charges)** · `tab:pnfirst:charges` Limits cost nothing beyond the opening. Count every other root and every list element once as a row. Flatten nested fields. An act pays five leading Keys, five list headers and, for Complete, a tag and boundary. Each leg pays three fields separately. Include every child row in the leaf count on each projection, but count a row in a list that has to be empty as one leaf. Count each leaf, list header and alternative tag that the portion has introduced once, then its active payload. No extra bytes for tags beyond their field charge. A Key including tag is one field plus its bytes. No presence charge. Prepay fields before reading lengths and payloads before data. Pay for list headers once on import and never compare them. Size means compiled row, any payload behind a pointer and owned text and key bytes. Charge each built index, lookup visit and field comparison. Compare by payload length or compiled scalar size. Sorting prepays comparisons at maximum key length. Count retained text once.

|Event|Bytes read|Storage charged|Work|
|-----|----------|---------------|----|
|Opening a call, its limits included|0|131,072|1|
|Importing a row of the input|16 for each field, plus its texts and keys|row size|1 for each field|
|Building a row, such as an author, act, cell, finding or part of the answer|0|row size less prepaid text|1|
|Visiting a row or an edge|0|0|1|
|Comparing two fields or keys|0|0|started 64-byte blocks of the longer one, at least 1|
|Ordering n rows|0|0|n times the bit length of n such comparisons|
|Exact call including conversions|0|retained result text length|nrz work including failure|

**Requirement (One exact operation at a time)** · `req:pnfirst:reserve` Each exact call opens one fresh nrz budget and lends it all remaining work. Both halves share this step (`dec:pninside:arithmetic`). Set component bits 4096, intermediate bits 8192, literal bytes 2470, other ceilings default. The shared loan runs the supplied operation without dispatch. Return nrz’s answer or fault unchanged. Reconcile once even on failure, reporting caller limit and spend alongside child usage. Prepay copied results and keep no nrz object for a later call. Opening splits equally between fixed overhead and sequential exact scratch. Before reliance measure peak requested bytes externally for parsing, printing and all six operations including near-limit successes and refusals. Record operands, peaks, pin, locked dependencies, compiler and reproduction here. Repeat on pin change (`verif:dependency:pin`).

**Fact (Opening exact scratch)** · `fact:pnfirst:opening-scratch` At nrz 2628abd36f8b700c60a35e5a9134b7f7c8ed2367, an external counting allocator measured live requested bytes around parsing two operands, one operation and exact printing. The standalone source has SHA-256 cd885d8b8c6ede9db528c503b02b33b68f98af38882cc40441a8a2822235e206 and its Cargo.lock blob is 91dbeecd33a4bbb5c56bdac1e90f7be0a134269c. The lock selects nrz-cas 0.1.0 at that pin, num-bigint 0.4.8, num-complex 0.4.6, num-integer 0.1.47, num-rational 0.4.2, num-traits 0.2.19, petgraph 0.8.3, fixedbitset 0.5.9, hashbrown 0.15.5 and 0.17.2, indexmap 2.14.2, equivalent 1.0.3, foldhash 0.1.5, autocfg 1.5.1, serde and serde_core and serde_derive 1.0.229, proc-macro2 1.0.107, quote 1.0.47, syn 3.0.10 and unicode-ident 1.0.27. The compiler was rustc 1.103.0-nightly, commit 087137af9877bea8fb2762d1d50d3930e220acb5 dated 2026-12-26, x86_64-unknown-linux-gnu. For a decimal length n, the operands were (9 repeated n−1 followed by 7)/(8 repeated n−1 followed by 9) and the negative of (8 repeated n−1 followed by 3)/(9 repeated n−1 followed by 1). Recreate the standalone source from this method with a counting GlobalAlloc outside the repository, build it with `cargo +nightly build --release --locked --offline`, and invoke its binary separately for parse-print, add, sub, mul, div, neg and compare with n=616 and 1233. Set work and arithmetic_steps to u64::MAX/4, component_bits=4096, intermediate_bits=8192 and literal_bytes=2470. Reset the peak to live bytes immediately before the budget and two parses. This measures requested bytes, not allocator overhead or a universal maximum.

**Table (Observed exact scratch)** · `tab:pnfirst:opening-scratch` The completed pair and the near-limit pair bound the observed live requested bytes for these operations; they do not prove a maximum for all admitted operands (`fact:pnfirst:opening-scratch`).

|Operation|Peak bytes at n=616|Result at n=616|Peak bytes at n=1233|Result at n=1233|
|---------|------------------:|---------------|-------------------:|----------------|
|parse and print|6,220|complete|12,444|complete|
|add|12,434|complete|6,168|IntermediateBits refusal|
|subtract|11,271|complete|7,192|IntermediateBits refusal|
|multiply|11,268|complete|9,752|ComponentBits refusal|
|divide|11,271|complete|10,264|IntermediateBits refusal|
|negate|6,649|complete|12,298|complete|
|compare|2,320|complete|4,624|complete|

**Procedure (Arithmetic entries)** · `alg:pnfirst:arithmetic` Each half checks the ASCII grammar of a number at any length, before its size and before nrz, then parses and requires byte-identical printing (crates/cas/src/number.rs:721,528). Reject zero denominator, noncanonical spelling and wrong Natural form. Excess size is Unsupported. Whether a fraction is reduced shows only after parsing, so an unreduced one that is too large counts as too large. Each half selects and reads its own direct calls (`dec:pninside:exact`), excluding zero divisors. No shared action translation.

## Reconstruct the answer · `sec:pnfirst:calculation`

**Procedure (Coverage before identities)** · `alg:pnfirst:coverage` First find the act that each anchor names among the current acts. Then, without history, require the authors of the current acts to be exactly the keys of the anchors and next exactly the keys of F (`def:pniface:entering`). Every act reference names a current act. A missing or surplus row and a reference to an absent act contradict coverage (`tab:pnfirst:places`). A profile reference needs no anchor, because a person without one is not registered and that is no defect (`alg:pniface:recipients`). Nothing here tests chronology or cycles, which belong to formation (`def:pniface:acts`).

**Procedure (Bindings and legs)** · `alg:pnfirst:legs` First compare every anchor with the Registration it names. Its family, author and target must be Registration, the anchor’s person and the anchor’s Profile. Then compare the anchors with each other. No two share a Profile, since the recipient must be unique (`alg:pniface:recipients`). Last check each act for completion at the current boundary, source equal to author and the single leg of (`tab:pnfirst:names`), and each Registration for its author’s anchored Profile as target. Whatever differs contradicts the supplied facts.

**Recall (A profile can change)** · `recall:pnfirst:update` A person changes a profile by a further Registration for it. The [peer-network-rs inventory at 69badaa8881ecde17785311f64be5332af2611aa](https://github.com/siedelweber/peer-network-rs/blob/69badaa8881ecde17785311f64be5332af2611aa/docs/design/inventory.md) describes this beside Registration in ``rem:graph:profile-update`` and ``def:graph:registration``. The caller names the founding Registration in the anchor and warrants that it came first (`def:pniface:acts`). Both calls check the binding as supplied and never infer from list or key order which one came first.

**Procedure (Two readings)** · `alg:pnfirst:subject` Each route checks (`req:pninside:subject`), (`goal:pnfirst:scope`), reference cap (`fact:pnderiv:reference`), units and F ≥ 0 for every actor. Check the subject and spelling of both kinds of coordinate as current ratios. Only mandatory coordinates enter the sum, so only they must lie in [−1,1] (`def:pniface:families`). Contextual names are free and their values bind the copy without entering any calculation. Require distinct current and successor keys and exact boundary agreement throughout. The caller warrants adjacency. Require positive u,u′, floor ≤ w, p=uw and exact prices with a zero limit in either metric. A nonzero limit contradicts Exact (`def:pniface:delivery`). Leave w ≤ d for gates.

**Procedure (Whole charges)** · `alg:pnfirst:books` For proved new authors set G=D=N=0. Count and charge each distinct act once, including cancellations and each further Registration on the same binding (`recall:pnfirst:update`). An update may refer to the original in this epoch. It leaves the anchor intact but adds one to n, H and k because the ledger counts acts by identity. Accounts forms residual G−D, increment F−G, charge np, debit D′=D+np, balance B=F−D′ and H=N+n>0. Total columns, checking Σn=k. Check collects identities per author and reconciles (G−D)+(F−G)−Σp with F−D′. Only an internal error can make these differ (`tab:pnfirst:stops`). Test B ≥ 0 per author. Failure defeats solvency and blocks transport (`alg:pniface:ledger`). On insolvency Evaluate finishes all authors and totals and still returns capacity, slack, policy, balance comparisons and benchmarks, because these need only the ledger and the declarations. The fields after solvency (`tab:pnfirst:output`) are inapplicable for the single reason `solvency`. Check stops there (`alg:pnfirst:findings`).

**Procedure (Two organizations of the same cells)** · `alg:pnfirst:cells` The grouping key is author, family, source, target and the whole leg (role, endpoint, position). Within a key take acts in identity order. Group Opinions of one key together. Each Registration forms its own cell even on the same binding (`alg:pniface:allocation`). Accounts accumulates rows. Check sorts, scans equal runs and gathers columns. Preserve identities and multiplicities. Sum the terms of each row by recipient, starting its diagonal at one. Each Registration adds one at home, so two alone give diagonal three and no off-diagonal entry. Sum signed Opinion coordinates before clipping each to [−1,1]. For clipped x,y add √|xy| once, outward only for both positive and complete anchored target. Otherwise keep at home. Store terms including zeros. One positive term proves positivity (`alg:pninside:allocation`).

**Procedure (Width before any trial)** · `alg:pnfirst:width` Before building cells, go through all authors in Actor key order and freeze for each first the rate B/(uH) and then the emission b=min(1,B/(pH)). If a calculation stops there, the call ends at that person. In Check no finding of this part then precedes theirs, because no hull is known yet. For one hop Standing sends each rate along every positive edge of its row, including the diagonal, if b>0. Read only frozen rates so that no rate travels two hops. Include the source rate at home also if b<1. Check scans incoming columns independently with the same eligibility. In each person’s finding keep their own emission comparison, outgoing cells and source beside their incoming hull (`tab:pnfirst:findings`). W is maximum hull width or zero without authors (`arg:pniface:extrema`). Unequal ends in any hull prove W>0 without subtraction. In that case stop as Unsupported (`tab:pnfirst:priority`) before the attempt is written or read (`tab:pnfirst:findings`).

**Procedure (Attempt and selection)** · `alg:pnfirst:attempt` For W=0 finite gain gives mC=0. From grid (1,0) emit only (1,[0,0]). Check counts attempts before reading their numbers and requires exactly one row at rung one. Missing, repeated or malformed rows are defective. Read the rung and both ends in one pass of (`rule:pnfirst:competing`) before testing their order and containment, so an oversized lower end hides neither a misspelled upper end nor a wrong rung. A rung that is too large is a wrong one. Excluding zero refutes support. After containment, upper ≤1 selects one, otherwise the straddle selects zero without another attempt (`dec:pniface:width`).

**Argument (One rate needs no map)** · `arg:pnfirst:image` Each contributor at rate r brings balance ur times its count because both travel in identical shares. The positive self base keeps a positive count at home even under full emission. With no emission all stays home. Thus each singleton gives r at every rung, even across clusters with different rates (`cor:pnnum:residual-cases`).

**Procedure (Read the standing off the hull)** · `alg:pnfirst:image` Require a nonempty singleton hull for each person and take r from its common endpoint. Check verifies B=uHr for each person with this r, not with the frozen rate, which would only confirm itself. Return r and the product ur. No activation, normalized weights, transported masses, trial or residual enter production here (`def:pniface:record`).

**Procedure (Assess the write)** · `alg:pnfirst:gates` Test capacity k≤K on counts and policy w≤d separately, in Evaluate also after insolvency. With acts and a positive selection read the upper end from the selected attempt even when it can only be zero. The certificate compares that end with one by ≤ (`fence`). Only Check can reach rung zero here, through a wider support that straddles one. Zero has no attempt and its fence is exactly zero (`cor:pnnum:residual-cases`), so the certificate then holds 0 ≤ 1. After certification stamp every current act, each update included, with its author’s reduced standing r. Test r ≥ w once per writer, since those stamps agree. For k>0 and f=max(w,d) Evaluate returns the stamp sum (`alg:pninside:stamp-size`), mean sum/k and headroom sum−kf and tests mean ≥ f. Check tests its recovered sum ≥ kf. An empty epoch has sum and headroom zero, no mean and no writer test, and its door passes for the reason `no acts` (`alg:pniface:gates`). Until (`req:pninside:door-space`) exists, ordinary overflow stops without verdict.

**Procedure (Displays only in Evaluate)** · `alg:pnfirst:views` Return slack K−k as a signed count, zero when binding and −1 for one act too many. Test B ≥ p, r ≥ w and r ≥ f separately for each actor. In B ≥ p the price remains an amount per act. For each writer return D′, D′+uHw and D′+uHf as exact values. A display that is too large to calculate stops Evaluate, even where Check is valid, because an answer is complete only with all its fields (`def:pniface:results`). Such a stop is no verdict, and no display decides a gate or delivery (`def:pniface:participation`).

**Procedure (Exact hold)** · `alg:pnfirst:hold` Only after passing gates test the floor target. Evaluate requires −w/20 ≤ 3/37−w and 3/37−w ≤ w/20. Check requires 19w/20 ≤ 3/37 and 3/37 ≤ 21w/20. Outside is Unsupported here. On `hold`, the name of this branch, the change is zero and ideal update v=w. Return successor wall w′=w, floor, policy and p′=u′w with zero error. Test w′≤d′ or report impossible delivery (`alg:pniface:next`).

**Procedure (Findings in order)** · `alg:pnfirst:findings` Go through (`tab:pnfirst:findings`) from top to bottom and through persons in increasing Actor key order, successes included. A person’s finding collects their acts by identity. The first decisive defeat, such as an insolvent author, ends the check. The remaining persons of that part, its closing finding and all later parts are unvisited (`dec:pniface:verification`).

**Table (Established findings)** · `tab:pnfirst:findings` The parts follow (`tab:pninside:check`). A person stands at their row of `Entering.F`. Comparisons stand in the order given here. B ≥ pH only decides the emission and support ≤ 1 only the rung, so the finding is established even if one of these two does not pass. Where the last column shows a dash, the part needs its test even in an empty epoch.

|Part|Findings|Place|Comparisons|Recovered|Without authors or acts|
|----|--------|-----|-----------|---------|-----------------------|
|Association|one|`Record.causes`|—|—|—|
|Declarations and price|one|`Present.price`|u > 0, u′ > 0, floor ≤ w, F ≥ 0 for each person, 0 ≤ the present error limit|—|—|
|Ledger with solvency|each author, then the totals|the person, then `Epoch.Ledger`|B ≥ 0, none for the totals|columns and acts, then the totals|one at `Epoch.Ledger`, `no authors`|
|Allocation|each person, then W|the person, then `Epoch.width`|B ≥ pH, none for W|cells, source and hull, then W|one at `Epoch.width`, `no authors`|
|Attempt|one|`Record.attempts.support`, position 0|lower end ≤ 0, 0 ≤ upper end, support ≤ 1|the selected rung|—|
|Equilibrium|each person|the person|—|the standing|one at `Record.image`, `no authors`|
|Capacity|one|`Present.K`|k ≤ K|—|—|
|Policy|one|`Present.d`|w ≤ d|—|—|
|Certificate|one|`Epoch.certificate`|selected upper end ≤ 1|—|`no acts`|
|Individual safety|each writer|the person|r ≥ w|the stamps|one at `Epoch.safety`, inapplicable, `no acts`|
|Door|one|`Epoch.door`|sum ≥ kf|—|`no acts`|
|Delivery|one|`Epoch.Schedule`|19w/20 ≤ 3/37, 3/37 ≤ 21w/20, 0 ≤ the next error limit, w′ ≤ d′|—|—|

**Procedure (Close independently)** · `alg:pnfirst:finish` Evaluate rejects insolvency or failed gates including w>d with Assessment. Only delivery yields a record. Check records actual operands and grounds for every reached part (`dec:pniface:verification`), including valid answers. After the opening, attribute every refusal up to and including the comparison of the copy to Association and every later one in step 4 to Declarations and price (`tab:pnfirst:priority`). Name the offending projection and part. Distinguish defective form from contradicted claim and record containment separately from selection. Include the selected rung in the attempt finding even if a later gate fails. At first decisive defect, exclusion or defeated gate return invalid and name the unvisited suffix (`tab:pninside:check`). Otherwise inability gives not established, completed nondelivery a Barrier. With a Barrier the delivery finding is contradicted and the failed comparison w′ ≤ d′ stands last. Only valid releases recovered ledger, standing and schedule.

## Write the translations last · `sec:pnfirst:translations`

**Decision (After both calls stand)** · `dec:pnfirst:translations` Build the independent expression paths after the singleton cases. Only the private mass control uses them here. Require (`verif:pninside:binding`) and (`verif:pninside:exchange`) before positive-width reliance.

**Procedure (Build activation independently)** · `alg:pnfirst:activation` On each route form s=max(w,r), t=s/(1+s), which the model calls p, h=tanh(t), z=sigmoid(2 ln(2)t) and Q(t)=z√(h(1−h/400)). Compute Q(1) with argument one, not standing one. Use (Q(t)/Q(1)) raised to 1/4 as the activation (`def:pnderiv:model`). Keep these as closed terms and evaluate the mass terms only in the private control. Keep every root as its definition (`dec:pninside:composition`).

**Procedure (Transport both masses)** · `alg:pnfirst:transport` For control only, multiply positive off-diagonal bases by destination activation to selected power, leaving diagonals unchanged. Normalize each row to P. Transport both B and H by (1−bⱼ)Xⱼ+ΣᵢbᵢXᵢPᵢⱼ. Evaluate scatters by row. Check builds denominators across columns and gathers by column. Reuse earlier nodes within each route (`alg:pninside:transport`).

**Procedure (Expression requests)** · `alg:pnfirst:questions` Each half independently admits real declarations, ambient context without assumptions, free coordinates and ordered nodes (`req:pninside:binding`). Use strict real GeneralPower with exponent 1/2 for square root. Forward target, box, goal and separate policy unchanged to enclose or check_enclosure. Match checked request, certificate, law and schemas (`req:pninside:answer`). Check grid ceiling, presentation p+2 and width flag against width ≤ 2⁻ᵖ. Never use a stopped round. Decide only from the interval (`req:pninside:completion`). Adapter mismatch gives BackendFailure. Preserve faults (`tab:pnextract:pin-reach`).

**Decision (Finite work without search)** · `dec:pnfirst:finite` Private controls try p=16,32,64 in order, one round each until sufficient or stopped. Use width goals except x−y < 0 and signed variable < 1. Use version one, grid and term ceilings 4096 and reduction ceiling 4. When the required exponential reduction is unknown, nrz plans with the whole ceiling r (crates/cas/src/enclosure/planning.rs:16–41). The plan needs 2ʳ in a 32-bit field, so 4096 would prevent planning (crates/cas/src/enclosure/exp/sizing.rs:20). Set checking_work to zero. Generation and mandatory checking share the remaining work. Reserving it all for checking would leave none for generation (crates/cas/src/enclosure/service.rs:392 and crates/cas/src/budget.rs:1129–1133). Give the store the limits of the request’s budget (`req:pnfirst:reserve`), including the work lent to it, because nrz applies the smaller of the two (crates/cas/src/enclosure/service.rs:28,47 and crates/cas/src/budget.rs:772–783). Verify settings at the pin. Mark store memory unmetered here. Set its production tariff after (`proposal:pnplan:procedure`). Production here has only finite tables and earlier links (`req:pniface:bounded-replay`).

## Reference and controls · `sec:pnfirst:controls`

**Table (What to take from the closed tree)** · `tab:pnfirst:reference` Inclusive lines under packages/numerics/src/ at d39d6e3b26353de64824dbe07763322ae1e97a0c. E means preparation/epoch/. Reuse calculations for Evaluate only (`tab:pnparts:account`). Evidence requires separate authors for Evaluate and Check, each working without reading the other’s file. A copied misunderstanding survives agreement.

|Reference|Keep|Write anew|
|---------|----|----------|
|backend/scope.rs 134–222,244–303 and backend/mod.rs 161–195,289–384|Ordered admission, law and schema checks, explicit fault inventory|Both translations, receipt, checked request comparison, interval decisions and fault interpretation|
|E/ledger.rs 121–209|Count, add charge to debit and subtract from gross|Identity coverage, gross inputs, no marker, separate insolvency finding|
|E/folding.rs 61–102, E/recipients.rs 45–69, E/base.rs 82–163|Sum before clipping, positive pair, self term and weighted additions|Full incidence keys, anchors, cell provenance and exact root terms|
|E/support.rs 117–165,199–282|Rate, emission, retention and contributing extrema|Single-hop sparse visits and separate column proof|
|preparation/activation.rs 122–132,152–200|Reference Q, normalization and fourth root|Singleton identity, paired transport and mass controls|
|E/gates.rs 177–237, preparation/controller.rs 293–349|Endpoint relations, weighted stamps and inclusive deadband|Separate findings, exact hold and lead, policy test after selection|
|exact/value.rs 53–63|Canonical text of an exact rational beside its value|The passive field in Values, reading and writing in each half|
|No former public equivalent|The statements of (`def:pnfirst:calls`)|Values, caller association, route boundaries, independent reconstruction, record and output assembly|

**Verification (Run in dependency order)** · `verif:pnfirst:order` Before each portion a third author writing neither route fixes cases, records, charges of single rows and expected answers by hand from this guide, as rows of (`tab:pnfirst:input`) and (`tab:pnfirst:output`) that need no Rust type. Run these first against each route separately, then round trips (`rule:practice:independent-expectations`). Spoil one side at a time without switches.

**Table (First controls)** · `tab:pnfirst:controls` The number names the portion, or the piece of it, that adds the row (`tab:pnfirst:portions`).

|Path|Outside expectation and defect exposed|
|----|--------------------------------------|
|1. Empty (`ex:pncase:empty`)|Both recover empty ledger, wall, floor and price 3/37 next, ideal 3/37, with their tags. Require all findings and verification spend from Check. Evaluate has no mean, zero headroom, four free places. Double only u′, then only price doubles on both. Announce 1/20 for impossible delivery on both. In every delivered case compare Evaluate’s ledger, standing and schedule with Check’s, as a caller must (`dec:pniface:verification`). A wall changed to 1/10 beside the record fails only there (`cex:pncase:wall`).|
|1. Numbers and exact halves|For −3/7 and 1/5 require sum −8/35, difference −22/35, product −3/35, quotient −15/7, negation 3/7 and strict order, reversed order on exchange and equality on self. Refuse 2/2, 01, +1, -0, 1/0, 1e200 and non-ASCII digits as malformed, also as rung or endpoint of an attempt. Check lent exhaustion against caller totals.|
|1. Priority|Combine unknown edition, misplaced known kind, unknown activation and 2/2. Remove each in turn. Change only the edition tag to another known tag for Unsupported in step 1. Kind 9 in step 2 and settings outside scope (`dec:pnfirst:settings`) are Unsupported. Require place and reason.|
|1. Association|Accept arbitrary interpretation and profile names, a domain of its own for each family and permuted rules, thresholds and masses. In the copy alone change a vintage or the interpretation, substitute an unknown law or duplicate a row. Each fails association. Change w vintage in both for invalid subject. Malformed optional aids change nothing.|
|1. Declarations|Accept both metrics and both price forms. Then one at a time and in both copies spoil each kind, name, relation, constant, quantity, unit, tag, spelling and equality that the steps of (`tab:pnfirst:priority`) check, and require its place and reason from both calls. This includes limit, representation boundary, p, successor distinctness, announced vintage, positive u and u′, w below the floor, another floor, a Profile mass, missing reaction or threshold, doubled rule, Registration coordinate and missing final zero. A check that no case challenges can be absent from both routes unnoticed. Also try two supporting domains for Opinion, each of weight one and mass 1/2. Expect Unsupported even though the masses sum to one.|
|1. Gates|K=0 binds. With w=1/10 and p=uw outside hold scope both calls answer Unsupported. There d<w still gives rejection and invalid with rung one in the attempt finding, and a repeated attempt still gives defective evidence before delivery.|
|1. Attempts and support|Require only (1,[0,0]) from Evaluate and accept exact zero too. Delete or repeat the attempt for defective evidence with the unvisited parts named (`cex:pncase:duplicate`). Require distinct places for the lower and upper endpoints. Change record edition for inability and rung, endpoint order or endpoint subject for defect. Challenge a trial payload and a binding witness once representable. Substitute [1,2] for refutation or [0,2] for established containment and zero selection with the same answer. A reader silently narrowing the range chooses the wrong rung.|
|1. Limits|Two one-byte Keys and an empty list header cost 3×16+2=50 read, compiled row size plus two storage and three work (`tab:pnfirst:charges`). Test both calls. With zero limits require opening refusal on storage with 131,072 requested and zero spent. Charge all header reads and compare a bound map by field. Fix no total of a whole call in advance, because it depends on the layout of the types. Lengthen only the interpretation key by one byte, in causes and copy alike. Require one more byte read in Evaluate and two in Check. Read the usage of an ample run. With each maximum at that usage the answer is the same, and with one unit less the call names that category and releases nothing. Repeat after an unrelated call. Use the same test for the larger epochs.|
|1. Opening allowance|Require at compile time that reply, receipt and first finding together fit into 65,536 bytes. For the half that belongs to nrz require a recorded count at the pinned revision of at most 65,536 (`req:pnfirst:reserve`). If either is exceeded, raise the allowance and the tariff revision.|
|2. Registrations|Use the first two rows of (`listing:pncase:acts`) with the gross amounts of (`def:pncase:inputs`). Require charges 3/37 each, balances (77/37,1), counts one, standing (77/37,1), sum 114/37, mean 57/37, headroom 77/37, two free places and benchmarks (3/37,6/37,43/74) for both. The unequal standings show exchanged persons and a fixed answer of one, which the full epoch cannot. End a leg at the other person, exchange the Registrations of two anchors and refer to an absent act, one at a time. Require place and reason from both calls.|
|2. Profile update|Beside a and b let A write a third act, a Registration for PA with an identity of its own that refers to a. The anchor still names a. Require two singleton cells for A, diagonal 3, n=H=2, debit 6/37, balance 2, two stamps of 1 and with B the sum 3. Then set A’s F to 117/37. Require balance 3, reduced and full standing 3/2 for A, stamps 3/2, 3/2 and 1, sum 4 and mean 4/3. Reversing the copy changes nothing. With PB as its target and endpoint on both sides the act contradicts.|
|2. Competing refusals|Give a an unknown role tag and b a known but misplaced author tag. Both calls name b. Make the F of A too large and give the F of B a wrong vintage. Both name B (`rule:pnfirst:competing`). Without the defect of b or B each inability returns. Repeat without acts. Give the current boundary kind 9 and the successor kind 1 for `kind` at `Frame.successor`, then give w 2,471 digits and margin a wrong vintage for `vintage` at `Profile.margin`.|
|2. References and context|On the update use act references a,b and profile references PA,PB. Reverse both lists in the copy alone for agreement. Separately repeat a key in either caller list for `duplicate`. A contextual note of 2 on both sides changes no number, but changing only its copy to 1 gives `binding`.|
|2. Shared leaves|On each projection require the work for leaves and headers to equal that of import, as long as the lists that have to be empty are empty (`tab:pninside:base`). Equal inner offsets in two acts need distinct places. Change each inner field in the copy alone to expose an omitted comparison.|
|2. Units and negative answers|Scale amounts and both numeraires by 37 and require unchanged reduced results and price 3 in the new unit. A stale unit cannot pass. Give A 2/37 for insolvency with no transport. Evaluate still reports capacity and policy, Check leaves them unvisited. Set K to two then one for binding then failed capacity, with slack 0 then −1. Set d below w for a failed policy gate.|
|2. Routing|Spoil only one half’s subtraction of total debit from gross and run both calls on the fixed record. Only its route may change (`verif:pninside:exchange`).|
|3a. One hop (`alg:pnfirst:width`)|In each route privately give A, B and C rates 2, 1 and 1, full emission and positive diagonals. Add only A→B and B→C off the diagonal. Require hulls [2,2], [1,2] and [1,1] and a stop before the attempt. Reversed edges widen A in place of B, and a second hop widens C too. A test of the first or the last hull alone finds no width. With the same edges but zero emission and rate zero at A require [0,0], [1,1] and [1,1].|
|3a. Sums and groups (`alg:pnfirst:cells`)|Registrations cannot tell a sum from a count, and once the legs are tested, source and leg follow from the rest of the key. In each route privately give one person two cells at home with terms 1/2 and 0 and require diagonal 3/2. Change one part of the key at a time between two Opinions of one group and require two groups.|
|3a. Point and certificate (`alg:pnfirst:image`), (`alg:pnfirst:gates`)|A person’s own rate always lies in their own hull, so at width zero no epoch shows which of the two was read. In each route privately put another point in place of one hull. Require Evaluate to return it and B=uHr to fail in Check. In Evaluate’s private certificate test change only the selected attempt’s upper end from 1 to 2. Require that end on the left and the comparison to change from pass to fail. For the two Registrations supply [0,1] to Check and require selection one and 1 ≤ 1.|
|3a. Numbers too large (`tab:pnfirst:stops`)|Give the first of two authors balance zero and the second a rate that is too large. Both calls stop at the second with `divide` and `rate`, and Check shows no allocation for the first. After an update make only ur too large. Both name `multiply` and `full`.|
|3b. Signs and folding|Zero reaction leaves one zero home cell and rows (2,0),(0,2) (`ex:pncase:zero`). For signed cancellation (`ex:pncase:parallel`) give A gross 83/37 and require the same rows, standing (2/3,1), mean 3/4 and binding capacity. Testing the two acts one by one would give width 1/3.|
|3c. Ledger and rows|Use (`def:pncase:inputs`) in the order of (`listing:pncase:acts`) and reversed. Require charges (6/37,3/37), B=H=(2,1), emission one, rows (2,1),(0,2), columns (2,0),(1,2), W=0, standing (1,1), sum 3, mean 1, headroom 3/2, one free place and benchmarks (6/37,12/37,43/37) and (3/37,6/37,43/74). Duplicate c or drop its reaction and require a named defect on complete input.|
|3c. Extrema and a stop|Set A’s F to 6/37. A retains rate zero and exports nothing, B stays at one and W is zero. The write then fails A’s safety and the door with mean 1/3. A false exported edge would create width one. Stop Check at its first hop visit (`ex:pncase:stop`).|
|4. Expression halves|Run (`verif:pninside:binding`) and the individual exchanges of (`verif:pninside:exchange`). Change schema, reverse endpoints or substitute a neighbour’s certificate. Require no trusted bound. Interrupt and inject an unknown fault. Require Interrupted and BackendFailure respectively. A changed success flag cannot decide an inequality.|
|4. Transport|Require the strict per-person bounds of (`verif:pninside:shares`) on both routes. Replace the tilt with zero on one side at a time. Totals still agree but the bounds fail.|

**Table (Review portions in order)** · `tab:pnfirst:portions` Sizes are physical lines that a portion adds. Code means both calls and the ground that they share (`proposal:pnplan:ground`), controls mean fixtures, cases and tests. Portions 1 and 2 are measured, portions 3 and 4 are judgments. Judgment has fallen well short so far. The duties of portion 2 suggested 1,000–1,350 lines of code and 500–800 of controls, and it took more than twice the code and more than six times the controls. For portions 3 and 4 the same judgment said 1,000–1,400 lines of code. The table stretches this by the factor of portion 2, between 2.1 and 2.9, and allows 1.26 to 1.91 lines of controls for each line of code, as in portions 1 and 2. That is a warning and no measurement. The sizes in (`tab:pnwidth:controls`) rest on the same judgment. Size every portion again from its duties before its cases are written. Portion one has no rows for acts, authors, settlements, anchors or overrides and reads both family declarations. Add Registration payloads in two, Opinion payloads in three and expression nodes in four. Each portion begins with (`verif:pnfirst:order`) and keeps earlier cases green (`dec:pnadmit:entry`).

|Portion|Code|Controls|Done when|
|-------|----|--------|---------|
|1. Empty|3,474|4,361|Complete declarations, both exact halves, tariff bounds and empty answers against hand evidence (`req:pnfirst:reserve`).|
|2. Registrations|2,891|5,513|Act and anchor types, ledger, solvency, capacity, gates, displays and standing at home pass on both calls.|
|3. The Opinion|2,100–4,000|2,600–7,600|The three pieces below pass one after the other, each reviewed by itself with both calls and its cases. Both calls then answer (`goal:pnfirst:scope`), and the reference is compared (`verif:pnfirst:reference`).|
|3a. The general path|in 3|in 3|Both calls freeze the rates and emissions of all persons first, gather cells by their whole key and read hulls, width and standing from the edges and the certificate from the attempt. Opinions are still refused. A cell keeps its single act key, because nothing yet produces a cell of several acts (`def:pnfirst:calls`). With sufficient limits the results and findings stay the same, unless a rate, emission or standing is too large to calculate (`alg:pnfirst:width`), (`alg:pnfirst:image`). Charge the work actually done (`tab:pnfirst:charges`).|
|3b. Opinions that stay at home|in 3|in 3|Coordinates with their range, folding and cells of several acts pass. W is still zero.|
|3c. Opinions that go outward|in 3|in 3|Recipients, rows, columns, extrema and W pass, and a positive width is refused (`alg:pnfirst:width`).|
|4. Translations and transport|2,100–4,000|2,600–7,600|Each half passes every operation and exchange alone, and both transports keep the bounds for each person (`sec:pnfirst:translations`).|

**Verification (Compare only common claims)** · `verif:pnfirst:reference` Project the three acts into former inputs in crate tests. Verify identities, counts, units and price first. Compare debits, balances, positive base, emission, hulls and hold. Include empty, zero reaction, unpaid charge and resource stops. Record paired revision and explain differences before removal (`proposal:pnplan:comparison`).

**Open Question (Following portions)** · `open:pnfirst:later` Numerical design and verification own the extension of each route after (`proposal:pnplan:procedure`). Keep the hull handoff and the same record and result types. Continue beyond (`guide:pnwidth:widths`). Specify wider profiles and declarations, history and settlements, remaining families, ridge, further price rules, release charges, the toolchain in the receipt and external record encoding before relying on them. Rounding benchmarks up for integral frames follows there as well. Further controls and release evidence belong to (`proposal:pnplan:two-calls`). No passing fixture selects a procedure or admits a release.
