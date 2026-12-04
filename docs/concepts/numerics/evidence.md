# The cost case and the sources behind it · `guide:pncost:evidence`

## Why preparation is worth asking for · `sec:pncost:argument`

**Argument (Pay for a law before repeating its application)** · `arg:pncost:preparation` Exact rational arithmetic carries numerator and denominator operations whose operand sizes can grow under composition: multiplying reduced fractions can multiply their denominators, while addition can require a common denominator. Repeated exact certification can therefore exceed a finite operation budget as operand sizes or repetition counts grow, making it prohibitively costly for that budget; a count of arithmetic operations alone bounds neither bit work nor elapsed time. Preparing a finite native schedule with its checked authority once, then applying it under its proven domain, moves reusable work out of repeated evaluation (`recall:pnnum:activation`), (`arg:pncontrib:retention`). The public sampled figures in (`rec:pncost:sample`) show the cost of the available certified routes against uncertified platform functions within their stated scope. They motivate examining preparation’s cost, but do not measure a gain for the consumer’s standing solve (`open:pncost:consumer-gain`).

**Open Question (The consumer-side cost gain)** · `open:pncost:consumer-gain` The consumer’s numerical owner decides the representative expressions, domains, repeated-use populations and whole-operation comparison needed to measure a benefit from prepared evaluation. No public consumer-side gain is established by the sources in this set. A performance claim for the consumer waits for that measurement, including preparation, import, native application, independent checking and composition costs, at the selected consumer and nrz revisions (`open:pnreach:migration`), (`recall:pncost:phases`).

**Record (The sampled upstream measurements)** · `rec:pncost:sample` [issue 19, comment 6858007778](https://github.com/naturrhythmuszentrum/naturrhythmuszentrum/issues/19#issuecomment-6858007778) records measurements on 2026-11-13 at nrz 5c824880b7ff2cc764d62c68a5ef159996bc8f1f, release mode, nightly-2026-11-06. Each block contains 4,096 unsorted points; each adapter/mode has one discarded warm-up process and five fresh processes pinned to one logical CPU. Disabled/enabled and compared routes are adjacent in a fixed order. The table gives the minimum and maximum of their within-process mean milliseconds per block, and the ratio of minimum mean to the same-mode platform route (`tab:pncost:sample`).

**Table (Sampled block times and platform ratios)** · `tab:pncost:sample`

|Adapter|Disabled ms|Disabled ratio|Enabled ms|Enabled ratio|
|-------|-----------|--------------|----------|-------------|
|Native sigmoid reuse|1.274–2.770|27×|11.413–14.789|209×|
|Batch sigmoid|1.633–2.951|34×|8.881–18.357|163×|
|Uncertified sigmoid|0.047–0.059|1×|0.055–0.066|1×|
|Native tanh reuse|1.943–2.623|36×|10.789–14.356|128×|
|Batch tanh|1.379–2.962|25×|8.732–14.562|103×|
|Uncertified tanh|0.055–0.092|1×|0.084–0.095|1×|

**Caveat (What the sampled times support)** · `cav:pncost:sample` The recorded one-minute load rose from 10.5 to 28.5. The source claims orders of magnitude only: disabled certified routes approximately 0.3–0.5 microseconds per point against 11–13 nanoseconds for uncertified platform functions. Native and batch are in the same broad range; enabled observation is diagnostic and materially changes their time. These platform ratios compare with uncertified functions, not with the consumer's exact evaluator, so they establish no consumer-side gain (`open:pncost:consumer-gain`). All 72 processes completed; no outlier was removed (`rec:pncost:sample`).

**Caveat (Work and time use different units)** · `cav:pncost:units` That sample's native route reports zero exact Work, its batch route 4,096 and its platform route no engine Work per iteration. Zero exact Work does not mean no native operations, invocation allowance, bytes or elapsed time. The later power member has its own schedule and application allowance, not expm1's allowance by analogy (`recall:pncontrib:power`). A changed Work tariff is likewise no measured runtime improvement (`recall:pnnum:work`), (`cav:pnnum:work-standing`).

**Recall (Measure the complete lifecycle)** · `recall:pncost:phases` nrz's docs/design/enclosed-transcendental-plans-design.md at 91e00c1831cc0c3e53a39e82295bc3cae464c4c0, ``req:nrz:transcendental-measurements`` and ``req:nrz:transcendental-observation-evidence``, distinguish cold exact preparation, warm authority reuse, lowering and import, native application, checking and lifecycle costs including release and reconstruction. [Issue 26, comment 7382263746](https://github.com/naturrhythmuszentrum/naturrhythmuszentrum/issues/26#issuecomment-7382263746) requires absent phases to be named rather than assigned zero times; that honest absence does not discharge the outstanding graph flush and warm-reimport requirement (`fact:pncontrib:measurement`). The delivered record retains further coverage limits (`open:pncontrib:measurement-completion`). No measurement is supplied by this concept and no machine timing establishes a numerical law.

**Caveat (Golden values are evidence, not universal oracles)** · `cav:pncost:goldens` Independent certified routes can produce narrow rational intervals used to check complete containment in native endpoints. They test selected values and boundary cases, while the schedule proof establishes the admitted domain. nrz's ``crit:nrz:transcendental-dyadic-power-goldens`` in the document and revision of (`recall:pncost:phases`), and docs/design/prepared-binary64-golden-values-schema.md, ``crit:nrz:golden-dyadic-power-values``, retain that distinction. Agreement with a platform function, a copied result or mere overlap is weaker evidence (`def:pnnum:enclosure`).

## Sources and their scope · `sec:pncost:sources`

**Explanation (Read the revision, not just the spelling)** · `expl:pncost:locators` The following public source identities fix this concept’s readings (`tab:pncost:sources`). Resolved PEERNETWORK citations select the exported consumer revision; nrz and oracle readings use displayed source spellings with document and full commit under (`dec:practice:dependency-readings`). Public issue readings identify the issue and comment directly; merged changes use full commit IDs. Availability claims use the pinned source rather than a floating branch or an inference from issue closure (`cav:pnnum:snapshot`). The inaccessible paper is provenance only in (`credit:pnnum:mathematical-origin`); public contract content and the local definitions and arguments supply the warrant, not its inventory labels (`rule:practice:reachable-sources`).

**Table (Source identities)** · `tab:pncost:sources`

|Source|Revision|Principal locations|
|------|--------|-------------------|
|[elements-oracle](https://github.com/siedelweber/elements-oracle/tree/7ef7ff6bdb114a16f0329732725b8465776f4fcf)|7ef7ff6bdb114a16f0329732725b8465776f4fcf|AGENTS.md, README.md, CONTRIBUTING.md, .linter/, docs/concepts/|
|peer-network-rs|4e613e117a48fb6283a9db30d579b3511655b7e3|CONTRIBUTING.md, docs/design/, Cargo.toml, packages/graph/src/numeric.rs, numeric/scope.rs, numeric/activation.rs, numeric/activation/|
|nrz at the consumer's pin|2628abd36f8b700c60a35e5a9134b7f7c8ed2367|crates/cas/src/enclosure/service.rs, producer.rs, checker.rs, derivative/, clamp.rs|
|nrz|91e00c1831cc0c3e53a39e82295bc3cae464c4c0|CONTRIBUTING.md, .linter/, docs/design/, docs/plan/backlog.md, docs/engineering/measurements.md, crates/cas/src/enclosure/service.rs, crates/cas/src/graph/lemmas/enclosure.rs|
