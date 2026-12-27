# Build both calls through the first epoch · `guide:pnfirst:epoch`

**Goal (One complete calculation)** · `goal:pnfirst:scope` Build (`ex:pncase:evaluate`) and (`ex:pncase:check`) for an empty prior catalogue, Registration and anchored single-leg Opinion, no settlements, rational amounts, inclusive minima and exact hold. Use (`def:pncase:profile`) and its controller constants with fixed floor 3/37, one domain per family, unit profiles, weights and self base, one unit hop, grid (1,0), e=1/400 and margin 5/4. Allow variable identities, multiplicities, signed coordinates, gross, positive numeraires, capacity and policy announcements, including the empty epoch.

## Ownership and types · `sec:pnfirst:types`

**Decision (One new subtree)** · `dec:pnfirst:tree` Build crate-private epoch beside the closed reference in packages/numerics/src. Re-export only calls and public data at release (`dec:pniface:facade`). Review callbacks and imports for paths to the reference or from Check to Evaluate (`def:pninside:owners`).

**Table (Exports within epoch)** · `tab:pnfirst:exports` Files below are relative to epoch/. Keep everything private except the indicated handoffs. A checked type has private construction in the module establishing its premises. Neither route accepts the other’s checked types.

|Module|Visible surface and promise|
|------|---------------------------|
|values.rs|Public passive fields below. Within epoch only, row declarations with their measure, whole-field equality, expression nodes, account and fault. No semantic lookup, decision or validated subject.|
|arithmetic/mod.rs|Within epoch, separate producer and verifier operations on Values with an exclusive account. Private producer.rs and verifier.rs above one private loan. Only these files import nrz.|
|evaluate/mod.rs|Parent sees run. Private validation produces Subject with checked causes, ordered indices, schedule and profile. Own gates, delivery and assembly.|
|evaluate/accounts.rs|Parent alone calls account on Subject. Return Books with ledger and solvency, and on solvency Frozen with cells, sparse rows, emission and source rates.|
|evaluate/standing.rs|Parent alone calls solve on Subject and Frozen. Return Solution with hulls, width, attempts, selection, image proof and standing, or stop.|
|check.rs|Parent sees run. Own fresh indices, incoming columns, proofs, findings and recovered state. No producer helper.|

**Decision (Keep both translations inside Arithmetic)** · `dec:pnfirst:access` Keep both halves in the sole nrz module. Visibility cannot prevent cross-calls. Review imports and spoil each half separately (`verif:pninside:exchange`).

**Definition (Calls and notation)** · `def:pnfirst:calls` evaluate borrows Causes, check independent Causes and Record. Each takes fresh Limits and owns its result and Receipt. The tables describe the whole offer. Introduce fields and variants only when a portion reads or produces them. Every Rust value is complete. Document decoding awaits (`open:pniface:decoder`).

**Definition (Field forms)** · `def:pnfirst:fields` Key is a byte tag then opaque bytes, compared lexicographically. Tags 0–8 denote boundary, actor, profile, act, item, domain, role, declaration and evidence. Preserve unknown tags. Natural uses ASCII digits without leading zeros except 0. Fraction permits minus for negatives and /denominator for reduced denominators above one. Exact adds ordered expression nodes on earlier indices, result last (`req:pninside:binding`). Relation is <, ≤, ≥ or >. Support is an exact Value or ordered closed rational endpoints on one subject. Omit empty evidence lists (`def:pniface:values`).

**Definition (What a Value is about)** · `def:pnfirst:subjects` Value carries number, quantity with applicable Frame unit, boundary of use and vintage of declaration. Frame supplies interpretation and rows supply keys. Counts include k, K and depth. G,D,F and granularity quantum are amounts. Prices and numeraires are amounts per act. A Representation always names Frame’s amount unit. Its grid and error limit use amounts per act for Price and ratios for Wall, even at zero. Other magnitudes are ratios. Both tags are current in causes, attempts and results, with these exceptions. For u′, announced d′ and the next Representation both name the successor. The scheduled wall, its ideal update and the effective floor apply next, retaining the current declaration vintage on hold. Carried d′ applies next with current vintage. The scheduled price takes both tags of u′. When scheduled values become current inputs at the next boundary, both tags name that boundary. Wrong tags contradict the subject (`dec:pniface:association`).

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
|Frame|Math and form tags, current and successor boundaries, caller’s interpretation declaration key, overrides from name to Value (none here), amount unit, granularity Rational or Integral with its quantum (Rational here), map from actor to the keys of the person’s Profile and Registration|
|Entering|Prior and current Act lists, prior (G,D) and completed F maps by actor, persistent and new Settlement lists (only current Acts and F may have rows here)|
|Act|Identity, author, family, source, target, incidence (role, endpoint, leg position), mandatory and contextual coordinate maps of Values, lists of referenced act and profile keys, Complete(boundary) or Incomplete(missing roles). Incomplete is unsupported here.|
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

**Table (Owned output types)** · `tab:pnfirst:output` Every section carries its subject and either the applicable data or an inapplicability reason (`def:pniface:results`). A comparison holds both operands with their supports, relation and pass, fail or indecisive. An exact operand is its own support. A pass over an empty set names that reason in place of operands. No result variant turns a stopped computation into evidence.

|Type|Fields or alternatives|
|----|----------------------|
|Evaluation|Stopped with Fault and labelled diagnostics (a list of Findings, possibly empty), rejected with Assessment, gates passed without delivery with Assessment and Barrier, or delivered with Assessment, Schedule and Record|
|Assessment|Ledger, Solution, individual solvency, capacity with binding, slack count or excess, policy and certificate findings, act stamps, sum, optional mean, headroom, writer safety, door, participation triples and writer benchmark triples|
|Ledger|Act to author, price and vintage. Actor rows with G,D,N,F,n, prior residual, increment, current charge, outgoing gross and debit, balance B and count H. Totals by quantity|
|Solution|Actor hulls, W, attempts with findings, selected rung, image evidence, ordered reduced and full standing supports|
|Schedule|Effective boundary, numeraire, wall and price pair, floor, policy, branch, ideal update, selection and delivery witnesses|
|Barrier|Completed undecided branch or proved impossible delivery, with predicate and evidence|
|Judgment|Findings and exactly one of valid with recovered Ledger, standing supports and Schedule, invalid, gates passed without delivery with Barrier, or not established with Fault or missing premise|
|Finding|Part, key or range, dependencies, expected relation, supplied or recovered value, evidence or counterexample. Established, contradicted, defective, unresolved with cause or inapplicable with reason. Distinguish contained, refuted, defective and unable for supports. Mark unvisited suffix separately. Optional sharper remark outside findings|
|Limits|Three finite unsigned 64-bit maxima for bytes read, storage charged and work|
|Fault|InvalidRequest, Unsupported, PremiseNotEstablished, ResourceExhausted, Interrupted or BackendFailure, with operation, subject and field, phase, predicate, cause, available witness and accounting context including category, limit, known spend and requested increment when known|
|Receipt|Operation, subject index when known, phase, implementation, dependency, toolchain, cause and per-category known or unavailable usage with provenance, fresh or reused status, preparation, production and verification subtotals and included children. First tariff uses one fixed (read, storage, work) triple per phase and their sum including all exact child work, fresh state and no reuse|

## Run a bounded call · `sec:pnfirst:run`

**Decision (Deterministic traversal)** · `dec:pnfirst:order` Compare maps by full key after sorting indices. This includes acts, settlements, anchors, coordinates, weights, masses, parameters, thresholds, rules and witnesses. Reject duplicate map keys. In the record’s copy of Causes a repeated row counts as a difference instead. Compare incidence by role, endpoint and leg. Preserve rung, attempt, depth and node order and compare every other list by position. Compare all binding fields including interpretation, units, vintages, canonical bytes and operand indices (`dec:pniface:association`).

**Procedure (First refusal)** · `alg:pnfirst:priority` Finish each step before the next. Import the record’s copy of Causes under limits, but use it only for comparison in step 4. Never validate it separately. Where the table gives no precedence, each route chooses its own deterministic order. Report the actual place and failed predicate (`dec:pniface:stop`). A place is the projection, group and field of (`tab:pnfirst:input`) with the keys or position of its row. Operational stops preempt unproved conclusions.

**Table (Priority on both routes)** · `tab:pnfirst:priority`

|Order|Decision|
|-----|--------|
|1|Open. Read caller math and form before record headers. Unknown edition pair gives Unsupported.|
|2|Bounded import, shape, kinds and duplicate map keys. Unknown kind is Unsupported. A known kind misplaced is malformed.|
|3|An unlisted name or relation (`tab:pnfirst:names`) or an unsupported form gives Unsupported. Only then does a missing rule or threshold or a wrong coordinate set contradict coverage.|
|4|Check first compares the full copy against the caller’s causes (`dec:pnfirst:order`). Any difference, including an extra or repeated row, contradicts association. Both routes check spelling and subject of every caller Value before any setting (`dec:pnfirst:settings`). Both also test coverage, required bounds and identities (`alg:pnfirst:subject`). A fixed floor other than 3/37 contradicts (`def:pniface:declarations`).|
|Effect|Malformed or contradictory causes give InvalidRequest and on proof invalid in Check. Unsupported stops Evaluate and gives not established in Check. Width and hold apply only when reached.|

**Decision (Settings with one supported choice)** · `dec:pnfirst:settings` In step 4 compare every number in the Profile, the number of supporting domains per family, the grid and hop lists and the Controller’s full-strength rung, deadband and caps with (`goal:pnfirst:scope`). Any difference in these settings gives Unsupported, even margin zero or grid (1). Equality establishes the required bounds. Test those bounds explicitly when a guide admits more choices (`tab:pninside:subject`). This scope test precedes the gates and concerns declarations only. A wrong rung in the record’s attempt is no setting but defective evidence (`alg:pnfirst:attempt`).

**Procedure (Start before trusting sizes)** · `alg:pnfirst:account` Start fresh. Before each event check overflow (Unsupported), then read, storage and work, committing all or none. Open before input. If opening fails use a fixed allocation-free slot with Receipt, category, limit, zero spend and requested debit. Evaluate stops ResourceExhausted. Check returns not established, opening unresolved and remainder unvisited. Both calls charge import to preparation. Evaluate also charges its tests of the subject there, derivation to production and any evidence checks to verification. Check charges everything after import to verification, findings included. Name plan, tariff, crate and pin. Mark compiler unavailable in the call and record it at verification (`def:pniface:receipts`).

**Decision (A tariff and no measurement)** · `dec:pnfirst:charges` One declaration defines each row and its measure, also for outputs. Pay before allocation including failed work. Never refund. This bounds requested buffers, excluding stack and allocator overhead, subject to (`req:pnfirst:reserve`). Report tariff separately from unmeasured usage.

**Table (Charges)** · `tab:pnfirst:charges` Limits cost nothing beyond the opening. Count every other root and every list element once as a row. Flatten nested fields. Count each leaf, list header and alternative tag that the portion has introduced once, then its active payload. No extra bytes for tags beyond their field charge. A Key including tag is one field plus its bytes. No presence charge. Prepay fields before reading lengths and payloads before data, headers included once. Size means compiled row, any payload behind a pointer and owned text and key bytes. Charge each built index, lookup visit and field comparison. Compare by payload length or compiled scalar size. Sorting prepays comparisons at maximum key length. Count retained text once.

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

**Procedure (Arithmetic entries)** · `alg:pnfirst:arithmetic` Each half checks ASCII grammar before nrz, then parses and requires byte-identical printing (crates/cas/src/number.rs:721,528). Reject zero denominator, noncanonical spelling and wrong Natural form. Excess size is Unsupported. Each half selects and reads its own direct calls (`dec:pninside:exact`), excluding zero divisors. No shared action translation.

## Reconstruct the answer · `sec:pnfirst:calculation`

**Procedure (Two readings)** · `alg:pnfirst:subject` Each route checks (`req:pninside:subject`), (`goal:pnfirst:scope`), legs, family coverage, reference cap (`fact:pnderiv:reference`), units and one nonnegative F per actor. An anchor names the Registration that this actor wrote for this Profile. Every act key to which a row refers must name a supplied act (`def:pniface:acts`). Require distinct current and successor keys and exact boundary agreement throughout. The caller warrants adjacency. Require positive u,u′, floor ≤ w, p=uw and exact prices with a zero limit in either metric. A nonzero limit contradicts Exact (`def:pniface:delivery`). Leave w ≤ d for gates.

**Procedure (Whole charges)** · `alg:pnfirst:books` For proved new authors set G=D=N=0. Count every identity once including cancellations. Accounts forms residual G−D, increment F−G, charge np, debit D′=D+np, balance B=F−D′ and H=N+n>0. Total columns, checking Σn=k. Check collects identities per author and reconciles (G−D)+(F−G)−Σp with F−D′. Test B ≥ 0 per author. Failure defeats solvency and blocks transport (`alg:pniface:ledger`). Certificate, stamps, safety and door are then inapplicable for that reason.

**Procedure (Two organizations of the same cells)** · `alg:pnfirst:cells` Group by author, family, source, target and role-labelled incidence. Accounts accumulates rows. Check sorts, scans equal runs and gathers columns. Preserve identities and multiplicities. Start diagonals at one. Registrations add one at home. Sum signed Opinion coordinates before clipping each to [−1,1]. For clipped x,y add √|xy| once, outward only for both positive and complete anchored target. Otherwise keep at home. Store terms including zeros. One positive term proves positivity (`alg:pninside:allocation`).

**Procedure (Width before any trial)** · `alg:pnfirst:width` Freeze rates B/(uH) and emissions b=min(1,B/(pH)). Standing sends rate extrema over positive edges for b>0 and retains home for b<1. Check scans incoming columns independently with the same eligibility. W is maximum hull width or zero without authors (`arg:pniface:extrema`). Positive W awaits the next guide.

**Procedure (Attempt and selection)** · `alg:pnfirst:attempt` For W=0 finite gain gives mC=0. From grid (1,0) emit only (1,[0,0]). Check requires exactly one rung-one row. Missing, repeated or malformed rows are defective. Excluding zero refutes support. After containment, upper ≤1 selects one, otherwise the straddle selects zero without another attempt (`dec:pniface:width`).

**Argument (One rate needs no map)** · `arg:pnfirst:image` Each contributor at rate r brings balance ur times its count because both travel in identical shares. The positive self base keeps a positive count at home even under full emission. With no emission all stays home. Thus each singleton gives r at every rung, even across clusters with different rates (`cor:pnnum:residual-cases`).

**Procedure (Read the standing off the hull)** · `alg:pnfirst:image` Require nonempty singleton hulls. Check verifies B=uHr per source. Return r and ur. No activation, normalized weights, transported masses, trial or residual enter production here (`def:pniface:record`).

**Procedure (Assess the write)** · `alg:pnfirst:gates` Test capacity k≤K on counts and policy w≤d separately, in Evaluate also after insolvency. After certification stamp current acts by reduced standing. Evaluate returns sum (`alg:pninside:stamp-size`), mean and headroom over kf for f=max(w,d). Check compares its recovered sum directly to kf. Require each writer ≥w and mean ≥f. Empty gives zero sum and headroom, absent mean, no writer test and vacuous door pass (`alg:pniface:gates`). Until (`req:pninside:door-space`) exists, ordinary overflow stops without verdict.

**Procedure (Displays only in Evaluate)** · `alg:pnfirst:views` Return binding for equality, slack K−k below capacity and excess above. Compare each actor’s B with p and standing with w and f separately. For each writer return D′, D′+uHw and D′+uHf as exact values. These displays never decide delivery (`def:pniface:participation`).

**Procedure (Exact hold)** · `alg:pnfirst:hold` Only after passing gates test the floor target. Evaluate requires |3/37−w|≤w/20. Check places the floor in [19w/20,21w/20]. Outside is Unsupported here. On `hold`, the name of this branch, the change is zero and ideal update v=w. Return successor wall w′=w, floor, policy and p′=u′w with zero error. Test w′≤d′ or report impossible delivery (`alg:pniface:next`).

**Procedure (Close independently)** · `alg:pnfirst:finish` Evaluate rejects insolvency or failed gates including w>d with Assessment. Only delivery yields a record. Check records actual operands and grounds for every reached part (`dec:pniface:verification`), including valid answers. Return one finding for each part, required attempt and gate, by author where a part has several. Where a part has nothing to test, as on an empty epoch, establish it with that reason, but individual safety is inapplicable without acts. Every other part, such as capacity, policy, the attempt and delivery, still needs its own test. After the opening, attribute every refusal up to and including the comparison of the copy to Association and every later one in step 4 to Declarations and price (`tab:pnfirst:priority`). Name the offending projection and part. Distinguish defective form from contradicted claim and record containment separately from selection. At first decisive defect, exclusion or defeated gate return invalid and name the unvisited suffix (`tab:pninside:check`). Otherwise inability gives not established, completed nondelivery a Barrier. Only valid releases recovered ledger, standing and schedule.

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

**Table (First controls)** · `tab:pnfirst:controls` The number names the portion that adds the row (`tab:pnfirst:portions`).

|Path|Outside expectation and defect exposed|
|----|--------------------------------------|
|1. Empty (`ex:pncase:empty`)|Both recover empty ledger, wall, floor and price 3/37 next, ideal 3/37, with their tags. Require all findings and verification spend from Check. Evaluate has no mean, zero headroom, four free places. Double only u′, then only price doubles on both. Announce 1/20 for impossible delivery on both. In every delivered case compare Evaluate’s ledger, standing and schedule with Check’s, as a caller must (`dec:pniface:verification`). A wall changed to 1/10 beside the record fails only there (`cex:pncase:wall`).|
|1. Numbers and exact halves|For −3/7 and 1/5 require sum −8/35, difference −22/35, product −3/35, quotient −15/7, negation 3/7 and strict order, reversed order on exchange and equality on self. Refuse 2/2, 01, +1, -0, 1/0, 1e200 and non-ASCII digits as malformed, also as rung or endpoint of an attempt. Check lent exhaustion against caller totals.|
|1. Priority|Combine unknown edition, misplaced known kind, unknown activation and 2/2. Remove each in turn. Kind 9 in step 2 and settings outside scope (`dec:pnfirst:settings`) are Unsupported. Require place and reason.|
|1. Association|Accept arbitrary interpretation and profile names, a domain of its own for each family and permuted rules, thresholds and masses. In the copy alone change a vintage or the interpretation, substitute an unknown law or duplicate a row. Each fails association. Change w vintage in both for invalid subject. Malformed optional aids change nothing.|
|1. Declarations|Accept both metrics and both price forms. Then one at a time and in both copies spoil each kind, name, relation, constant, quantity, unit, tag, spelling and equality that the steps of (`tab:pnfirst:priority`) check, and require its place and reason from both calls. This includes limit, representation boundary, p, successor distinctness, announced vintage, positive u and u′, w below the floor, another floor, a Profile mass, missing reaction or threshold, doubled rule, Registration coordinate and missing final zero. A check that no case challenges can be absent from both routes unnoticed. Also try two supporting domains for Opinion, each of weight one and mass 1/2. Expect Unsupported even though the masses sum to one.|
|1. Gates|K=0 binds. With w=1/10 and p=uw outside hold scope both calls answer Unsupported. There d<w still gives rejection and invalid, and a repeated attempt still gives defective evidence before delivery.|
|1. Attempts and support|Require only (1,[0,0]) from Evaluate and accept exact zero too. Delete or repeat the attempt for defective evidence with the unvisited parts named (`cex:pncase:duplicate`). Change record edition for inability and rung, endpoint order or endpoint subject for defect. Challenge a trial payload and a binding witness once representable. Substitute [1,2] for refutation or [0,2] for established containment and zero selection with the same answer. A reader silently narrowing the range chooses the wrong rung.|
|1. Limits|Two one-byte Keys and an empty list header cost 3×16+2=50 read, compiled row size plus two storage and three work (`tab:pnfirst:charges`). Test both calls. With zero limits require opening refusal on storage with 131,072 requested and zero spent. Charge all header reads and compare a bound map by field. Fix no total of a whole call in advance, because it depends on the layout of the types. Lengthen only the interpretation key by one byte, in causes and copy alike. Require one more byte read in Evaluate and two in Check. Read the usage of an ample run. With each maximum at that usage the answer is the same, and with one unit less the call names that category and releases nothing. Repeat after an unrelated call. Use the same test for the larger epochs.|
|1. Opening allowance|Require at compile time that reply, receipt and first finding together fit into 65,536 bytes. For the half that belongs to nrz require a recorded count at the pinned revision of at most 65,536 (`req:pnfirst:reserve`). If either is exceeded, raise the allowance and the tariff revision.|
|2. Registrations|Use the first two rows of (`listing:pncase:acts`) with the gross amounts of (`def:pncase:inputs`). Require charges 3/37 each, balances (77/37,1), counts one, standing (77/37,1), sum 114/37, mean 57/37, headroom 77/37, two free places and benchmarks (3/37,6/37,43/74) for both. The unequal standings show exchanged persons and a fixed answer of one, which the full epoch cannot. End a leg at the other person, exchange the Registrations of two anchors and refer to an absent act, one at a time. Require place and reason from both calls.|
|2. Units and negative answers|Scale amounts and both numeraires by 37 and require unchanged reduced results and price 3 in the new unit. A stale unit cannot pass. Give A 2/37 for insolvency with no transport, capacity and policy still reported. Set K to two then one for binding then failed capacity. Set d below w for a failed policy gate.|
|2. Routing|Spoil only one half’s subtraction of total debit from gross and run both calls on the fixed record. Only its route may change (`verif:pninside:exchange`).|
|3. Ledger and rows|Use (`def:pncase:inputs`) in the order of (`listing:pncase:acts`) and reversed. Require charges (6/37,3/37), B=H=(2,1), emission one, rows (2,1),(0,2), columns (2,0),(1,2), W=0, standing (1,1), sum 3, mean 1, headroom 3/2, one free place and benchmarks (6/37,12/37,43/37) and (3/37,6/37,43/74). Duplicate c or drop its reaction and require a named defect on complete input.|
|3. Signs and folding|Zero reaction leaves one zero home cell and rows (2,0),(0,2) (`ex:pncase:zero`). For signed cancellation (`ex:pncase:parallel`) give A gross 83/37 and require the same rows, standing (2/3,1), mean 3/4 and binding capacity. Testing the two acts one by one would give width 1/3.|
|3. Extrema and a stop|Set A’s F to 6/37. A retains rate zero and exports nothing, B stays at one and W is zero. The write then fails A’s safety and the door with mean 1/3. A false exported edge would create width one. Stop Check at its first hop visit (`ex:pncase:stop`).|
|4. Expression halves|Run (`verif:pninside:binding`) and the individual exchanges of (`verif:pninside:exchange`). Change schema, reverse endpoints or substitute a neighbour’s certificate. Require no trusted bound. Interrupt and inject an unknown fault. Require Interrupted and BackendFailure respectively. A changed success flag cannot decide an inequality.|
|4. Transport|Require the strict per-person bounds of (`verif:pninside:shares`) on both routes. Replace the tilt with zero on one side at a time. Totals still agree but the bounds fail.|

**Table (Review portions in order)** · `tab:pnfirst:portions` Estimates include controls. Portion one admits empty catalogues and reads both family declarations. Add Registration payloads in two, Opinion payloads in three and expression nodes in four. Each portion begins with (`verif:pnfirst:order`) and keeps earlier cases green (`dec:pnadmit:entry`).

|Portion|Lines|Done when|
|-------|-----|---------|
|1. Empty|2100–2600|Complete declarations, both exact halves, tariff bounds and empty answers against hand evidence (`req:pnfirst:reserve`).|
|2. Registrations|800–1150|Act and anchor types, ledger, solvency, capacity, gates, displays and standing at home pass on both calls.|
|3. The Opinion|850–1250|Folding, recipients, rows, columns and extrema pass. Both calls answer (`goal:pnfirst:scope`), and the reference is compared (`verif:pnfirst:reference`).|
|4. Translations and transport|850–1250|Each half passes every operation and exchange alone, and both transports keep the bounds for each person (`sec:pnfirst:translations`).|

**Verification (Compare only common claims)** · `verif:pnfirst:reference` Project the three acts into former inputs in crate tests. Verify identities, counts, units and price first. Compare debits, balances, positive base, emission, hulls and hold. Include empty, zero reaction, unpaid charge and resource stops. Record paired revision and explain differences before removal (`proposal:pnplan:comparison`).

**Open Question (Following portions)** · `open:pnfirst:later` Numerical design and verification own the extension of each route after (`proposal:pnplan:procedure`). Keep the hull handoff and the same record and result types. Specify positive-width search and refinement, gain bounds, residual recovery, zero-anchor images, multihop transport, wider profiles and declarations, history and settlements, remaining families, ridge, moving wall, price grids, optional remarks, release charges, the toolchain in the receipt and external record encoding before relying on them. Rounding benchmarks up for integral frames and candidates for rational roots follow there as well. Further controls and release evidence belong to (`proposal:pnplan:two-calls`). No passing fixture selects a procedure or admits a release.
