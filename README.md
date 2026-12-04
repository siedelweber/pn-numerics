# Peer Network numerics · `guide:practice:overview`

**Goal (An answer with its reasons)** · `goal:practice:answer-with-reasons` pn-numerics explains what the Peer Network needs from certified numerics and how public contributions to nrz serve that need. Its readers are the consumer's maintainers, reviewers of contributions and those choosing the next contribution. They need a route from a proposed capability to its mathematical purpose, evidence and limits (`dec:practice:responsibilities`), not merely a list of issues.

**Decision (A name for the subject)** · `dec:practice:repository-name` The repository is named pn-numerics for the Peer Network's numerics as contributed through nrz, beside pn-transport for transport. The name identifies what it holds rather than who happens to conduct the work (`goal:practice:answer-with-reasons`).

**Fact (Present state)** · `fact:practice:present-state` This repository contains its documentary foundation and the examined [numerics concept set](docs/concepts/numerics/README.md), with licences and label-checking declarations. Begin with (`guide:pnnum:concept`); its completion and owned open decisions are recorded in (`rec:pnnum:completion`). No numerical implementation or release is supplied here.

## The shared numerical work · `sec:practice:subject`

**Motivation (One reviewed evaluator)** · `mot:practice:shared-evaluator` The consumer needs numerical evidence it can check. nrz owns the exact-arithmetic checker and the verification bar for changes to it. Contributing the evaluator there lets its maintainers examine one shared implementation, rather than leaving the consumer to maintain a private numerical layer. This is the reason for the boundary in (`dec:practice:responsibilities`), not a claim that every needed capability is already available.

**Decision (Responsibilities)** · `dec:practice:responsibilities` peer-network-rs owns its mathematical requests, their composition, application admission and dependency pin. nrz owns its evaluators, checkers, numerical contracts and acceptance of contributions. This repository owns the explanation of the consumer need and the proposed contribution path between them (`mot:practice:shared-evaluator`). It neither admits a consumer integration nor changes nrz's contract by describing one; its further contents remain (`open:practice:code-home`).

**Scenario (A capability and its consumer)** · `scenario:practice:available-and-admitted` A prepared evaluator can be merged in nrz while the consumer still pins an earlier revision or lacks the evidence needed to admit its route. A contribution's availability and its use by the consumer therefore answer different questions. The concept must connect them through the relevant source revision and call path (`dec:practice:responsibilities`), while a passing label check establishes neither (`obs:practice:linter-boundary`).

**Caveat (Scope of the offer)** · `cav:practice:repository-boundary` An account of contributions does not certify network uniqueness, establish a numerical law, or promise that a finite allowance will decide every valid question. Such conclusions need their own premises and evidence. The concept states those boundaries before any mechanism is designed (`def:practice:document-stages`), in service of (`goal:practice:answer-with-reasons`).

## How it grows · `sec:practice:growth`

**Decision (A shared documentary practice)** · `dec:practice:import-practice` Import the documentary practice from elements-oracle rather than invent another one, preserving labels where the statement is the same. A common vocabulary lets the related repositories discuss kinds, evidence and completion without translating their process. Adapt the subject and responsibilities to contributions through nrz (`dec:practice:responsibilities`); the import and licences are recorded in (`credit:practice:import-origin`).

**Outlook (From meaning to implementation)** · `outlook:practice:development-order` The work grows through concepts, designs and guides (`rule:practice:development-order`). Completion means more than files existing (`crit:practice:finished-set`). Document homes are fixed by (`dec:practice:concept-homes`); any further repository content remains (`open:practice:code-home`). These introductory documents finish none of those stages.

**Note (Changing this repository)** · `rem:practice:contributing-route` [CONTRIBUTING.md](CONTRIBUTING.md) explains how to change the work while keeping its reasons visible (`guide:practice:contributing`). The insight in [AGENTS.md](AGENTS.md), that choosing a statement's kind is part of understanding it, applies to this prose as much as to the domain documents (`intuit:foundation:kind-is-the-thinking`).

**Fact (Licences)** · `fact:practice:licences` First-party code is licensed under AGPL-3.0-only in [LICENSE-CODE](LICENSE-CODE). First-party documentation is dedicated under CC0-1.0 in [LICENSE-DOCS](LICENSE-DOCS).

**Credit (Imported documentation)** · `credit:practice:import-origin` The documentary practice, AGENTS.md, licence texts and checking declarations are adapted from [elements-oracle at 7ef7ff6bdb114a16f0329732725b8465776f4fcf](https://github.com/siedelweber/elements-oracle/tree/7ef7ff6bdb114a16f0329732725b8465776f4fcf), whose documentation is CC0-1.0. Its practice credits peer-network-rs's CC0 documentation; this repository renews that registry directly at the revision in (`fact:practice:imported-registry`). The first-party scope of (`fact:practice:licences`) does not turn imported text into this repository's authorship.
