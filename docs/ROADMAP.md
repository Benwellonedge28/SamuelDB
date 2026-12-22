---
document_id: "SDB-DOC-0D96796E2B2A475D618F"
title: "SamuelDB implementation roadmap"
document_type: "master-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/ROADMAP"
contract_level: 0
design_path: "docs/ROADMAP.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0D96796E2B2A475D618F-R156-01","REQ-0D96796E2B2A475D618F-R166-01"]
test_ids: ["TEST-0D96796E2B2A475D618F-R156-01","TEST-0D96796E2B2A475D618F-R166-01"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "c09e73ea692076ea5d8e40c62f089caaaa0439a8b100dc410e537ef449682176"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c6b26a54616c8819e68e24f3c578cda314157c66dbd04957a2e5214dda9787eb"
coverage_review: {"role":"master-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-0D96796E2B2A475D618F-R156-01","test":"TEST-0D96796E2B2A475D618F-R156-01","status":"NotRun"},{"requirement":"REQ-0D96796E2B2A475D618F-R166-01","test":"TEST-0D96796E2B2A475D618F-R166-01","status":"NotRun"}]
---

# SamuelDB implementation roadmap

**Revision 144 · design only.** SamuelDB will start as a small, exact database that can be verified end to end. It will then add durability, interfaces, replication and richer models through separate readiness gates. We will not build every planned crate in advance or call a capability ready just because it is documented.

**Where we are:** The [pinned repository baseline](https://github.com/Benwellonedge28/SamuelDB/tree/7f3fa81720bb4f64adade9c1f4fef7de55958b6e), not a claim about other branches, contains the original design, README and license. The newer design ZIP adds [669 indexed implementation evidence worksheets](implementation/466-r135-complete-implementation-evidence-index.md), a [155-entry type catalog](implementation/472-r141-universal-data-type-catalog-and-contracts.md) and [128 CI/CD controls](implementation/467-r136-github-workflows-and-cicd-contracts.md). These are planned contracts. No Rust workspace, engine test, executable workflow, release or deployment has been verified by this roadmap. Schedule by exit evidence rather than calendar promises.

## Now: get to one demonstrable build

1. **Review the exact first-build contract.** Confirm the Safe Rust rule, ownership, G1-V admissions, coherent snapshot publication, deterministic resource and error boundaries, and exact value/row semantics. Record the master reconciliation and unresolved decisions separately from release readiness. A dispute affecting G1-V blocks that slice; an unrelated advanced capability remains queued and disabled. [Safe Rust policy](implementation/52-safe-rust-and-contract-governance.md) · [Master exception dispositions](implementation/453-r122-master-dispositions-and-qualified-release-gates.md).
2. **Land the smallest useful workspace when implementation is authorized.** Pin the toolchain and target/profile matrix. Add only the source files and paired contracts needed for the next verifiable change; do not scaffold empty crates. Prove the actual normal, test, build, generated and linked dependency closure, with no unsafe Rust or native FFI outside the approved platform boundary. Start CI with design governance, then qualify the real build; do not enable automatic publication or deployment. [Build and Safe Rust contracts](ci-cd/BUILD.md) · [Workflow adoption order](ci-cd/PIPELINE.md#adoption-order-and-acceptance).
3. **Demonstrate G1-V locally.** Explicit volatile open, seven scalar carriers, exact canonical values, typed relational and key-value operations, a native single writer and coherent pinned readers are the target. Require two adjacent wide numbers to stay distinct, reject a full row with an omitted field rather than filling it, and show a reader sees either the whole old root or the whole new root. Run LV1–LV8 and the independent arithmetic/codec goldens. Show low-budget or pre-publication cancellation leaves state unchanged. G1-V has no WAL, stable receipt, SQL, SDL, network listener, cross-instance recovery or global isolation claim. [Exact reference API](implementation/85-g1v-embedded-api-and-snapshots.md) · [Acceptance order and fixtures](implementation/88-g1v-acceptance-and-release-order.md).
4. **Give the first developer a narrow handoff.** Provide a local Safe Rust API example and exact target/profile evidence, reporting unsupported features explicitly. No persistent application data or production workload in the first demonstration. Vimbai may become the first major consumer, but neither the engine build nor its adoption requires Vimbai.

## Next and later: implementation gates

The gate identifiers below retain the [release-gate design](design/16-roadmap-compatibility.md). The original master §39 remains the broader work breakdown, while named profile requirements control what can actually qualify. Preparatory design and independent fixtures can be developed in parallel. Activation cannot skip a prerequisite.

| Gate | Deliverable and order | Evidence required to exit |
|---|---|---|
| **G0 · scoped design review** | Freeze the first slice’s ownership, types, resource/refusal rules, API and acceptance criteria. Resolve overlapping authority and incompatible interpretations. Freeze wider format suites only for the profiles that use them. | Signed-off decisions for the actual slice and a reproducible design check. Keep full master-depth P099 and final design acceptance P100 open until their own evidence exists. |
| **G1-V · volatile reference** | Do checked Integer, Decimal and Rational before encoding and model acceptance; wire typed rows/KV to one local publication authority. Qualify the first local target before adding more targets. | Locked Safe Rust closure, exact arithmetic and CV1 vectors, resource cleanup, complete rows, coherent snapshots, wrong-scope refusal and no durable/network/SQL/SDL back door. |
| **G2a · synthetic D1C** | After the local semantics are demonstrated, opt in to a synthetic embedded durable candidate: qualified native provider, WAL/crash recovery, checkpoint and authoritative receipt handling under its exact mode. | Real evidence for candidate host/barrier assumptions, restart and cut selection, independent bytes and crash-cut fixtures. An ambiguous receipt is resolved in original scope without blind retry. Synthetic D1C is not automatic qualification for production or protected data. [Typed D1C](implementation/70-d1c-typed-embedded-profile.md) · [Crash matrix](implementation/91-d1c-crash-evidence-matrix.md). |
| **G2b · durable embedded and recovery** | Qualify only the exact admitted durable profile and providers. Exercise backup capture/closure, verified restore and applicable historical recovery before users can depend on data survival. | Repeated actual restore against frozen independent cuts, correct crash outcomes, evaluated RPO/RTO, platform bounds, clear format and compatibility policy. An archive verifier or P1R1 protected read profile alone does not confer live-write or production authority. [Durable release gates](implementation/80-d1c-b1-vectors-and-release-gates.md). |
| **G3 · standalone and client interfaces** | After durable and policy prerequisites, qualify the selected authentication, authorization, tenant isolation and safe transport. Native SDL, SQL and SDK editions advance as separately opted-in interfaces over shared semantics; no parser fallback. | Document target/capability/version matrix, executable interface and policy tests, revocation during real publication, exact SDK round trip and negative checks. Protected/TLS functionality needs a compliant provider. An approved Vimbai synthetic shadow can start against a qualified profile; no real-data write cutover follows from shadow success. [AUTH1](implementation/172-auth1-permission-and-policy-decision.md) · [Wire and SDK boundaries](implementation/10-wire-sdk-and-studio.md). |
| **G4 · one replicated shard** | First prove one consensus-backed group before automatic rebalancing or multiple shards. Bind membership, configuration and term to every authority decision. | Independent partition, stale-leader, replica evidence, durable quorum, ordered local application and failover/rejoin proofs. Acknowledged replication is not proof of a client result, and a copied log is not proof of application. [Single-group handoff](implementation/380-r056-single-group-replication-handoff.md). |
| **G5 · routing, CDC and offline** | Add partition moves, verified routing epochs, distributed reads, bounded streaming, edge synchronization and authoritative reconciliation. Keep coherent cross-shard frontier and atomic distributed writes separately qualified. | Prove coverage and cut closure under relocation, explicit resume/gap and durable ACK behavior, authorized offline replay and conflict resolution, and no decision without qualified quorum. [Cross-shard contract](implementation/382-r057-cross-shard-transaction-contract.md) · [Offline settlement](implementation/390-r058-offline-settlement-contract.md) · [STREAM2 recovery](implementation/130-stream2-retention-and-recovery.md). |
| **G6 · expanded models and ecosystem** | Qualify document, graph, temporal, spatial, vector/tensor, analytics, multimodal and scientific/AI/hardware representations by family. Admit adaptive advice before approved live trials; add independently useful tooling and out-of-process clients. | Canonical representation, grants, exactness/approximation policy, cross-model consistency, compatibility, abuse-resistance and reproducible benchmarks for each claim. Inert datasets and HDL/quantum data do not authorize execution. Only enable online adaptation when invariants, current authorization and rollback are proved. [Type catalog](implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [Exact multimodal retrieval](implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Adaptive rollout](implementation/199-adaptive-promotion-and-rollback.md). |

## Execution backlog with explicit dependencies

These are proposed work packets, not issue IDs or evidence of implementation. “Depends on” is the minimum evidence needed to close that packet. Preparatory design and independent fixture drafting can start sooner; runtime activation additionally requires the relevant profile, target and provider gates from the table above. Owner labels identify responsibilities, not assigned people.

| Packet | Depends on | Owning roles | Implementation work | Definition of done |
|---|---|---|---|---|
| **D01** · G0 | — | Design and profile owner | Confirm controlling profile documents, one authority per subsystem, and which unresolved master items affect G1-V. | A reviewed G1-V inclusion/exclusion list, named owners, and scoped blocker dispositions agree with the profile docs. |
| **D02** · G0 | D01 | Type and codec owners | Agree exact Integer/Decimal/Rational state, explicit Null versus omission, typed key comparators and candidate CV1 round-trip boundaries. | An independent reference sheet covers canonical zero, adjacent wide integers, normalized decimals, fractions and noncanonical refusals. |
| **D03** · G0 | D01 | Transaction and resource owners | Agree admission, budget transfer, one native writer, pinned reader boundary and cancellation before/after publication. | A transition table identifies exactly one root switch and distinguishes resource refusal, prior valid stages, blocked publication and known volatile result. |
| **D04** · G0 | D01 | Build and CI owners | Freeze initial target/toolchain and Safe Rust authority; define Markdown-only check, approved evidence custody and first permitted runtime matrix. | Design validation rejects missing companions, unknown sources and unscoped CI proof; no executable release path is needed. |
| **V01** · G1-V | D04 | Build and platform owners | Create only the authorized minimal workspace and companion pairs. Resolve actual dependency graph, generated/build/link inputs and target closure. | Reviewer can reproduce the exact locked build and its Safe Rust evidence. A compiler result alone is insufficient. |
| **V02** · G1-V | D02, V01 | Numeric and resource owners | Implement exact reference kernels, checked spans and operation-local reservations before expensive materialization. | Arithmetic goldens preserve adjacent wide values; low budget yields typed refusal, unchanged inputs and correct scratch refund. |
| **V03** · G1-V | V02 | Codec owner | Implement only the admitted CV1 scalar and known row-sequence paths with bounded, exact consumption and pinned descriptor. | Independent bytes and refusal cases agree across admitted target; unknown tag or frame not eligible under the profile stays rejected. |
| **V04** · G1-V | D02, V01 | Catalog and model owners | Add atomic typed catalog create, required fields, explicit nullable slots and exact primary/KV comparator binding. | A complete typed row is accepted; missing slot and mixed key type refuse; descriptor published at one epoch and old readers retain old metadata. |
| **V05** · G1-V | D03, V01 | Transaction, MVCC and memory owners | Implement immutable roots, one native writer, retained-resource custody and publication transition. Use test hooks without production policy bypass. | Controlled schedules distinguish first/second writer, old/fresh pins and before/after cancel; no torn catalog/root or double release. |
| **V06** · G1-V | V03, V04, V05 | Embedded API owner | Connect explicit volatile open, scoped handles, prepared operations and deterministic read pages to the same root owner. | Typed path demonstrates exact write/read, scan, stale/cross-owner refusal and fresh empty incarnation; unsupported network and durability create no effects. |
| **V07** · G1-V | V06 | Independent verification owner | Run arithmetic/CV1 cases and LV1–LV8 on the exact approved local target, with positive and negative controls. | A reviewer signs the exact revision/target or names the failing observation. No engine call or test result is inferred from this roadmap. |
| **D11** · G2a | V07 | Storage and platform owners | Qualify the synthetic D1C root, native provider, exact mode and supported barrier semantics for the candidate host. | Explicit provider evidence on the nominated host, mismatch refusal and no fallback to volatile when durable is requested. |
| **D12** · G2a | D11 | WAL and transaction owners | Qualify complete typed log, commit/barrier sequencing and original-scope receipt resolution. | Independent record/terminal visibility agrees at tested I/O boundaries; ambiguous result remains unresolved until verified. |
| **D13** · G2a | D12 | Checkpoint and recovery owners | Reconstruct authoritative branch and outcome after crash, with exact custody for required objects. | Restart selects the verified eligible cut; a lower root cannot hide missing current evidence, and repeated recovery gives the same typed result. |
| **D14** · G2a | D13 | Independent crash verification owner | Run and retain the D1C matrix across named fault points, including lost responses and invalid tails. | Document scoped synthetic result and what it does not prove. Production data and protected writes remain unavailable. |
| **E01** · G2b | D14 | Durable profile and backup owners | Qualify the separate named durable target and its precise format/recovery inputs; prove backup capture/retention and closure. | Exact host/provider/profile evidence; a captured archive is verified only for its scoped cut, not credited as a tested restore. |
| **E02** · G2b | E01 | Restore and operator owners | Restore a named cut into a fresh authorized target and demonstrate logical bytes and exact assertions before any activation. | Verified restore plus measured data-loss and recovery-time bounds for that target. AP1/P1R1 proof alone cannot enable writes. |
| **E03** · G2b | E02 | Compatibility and release owners | Publish a scoped embedded capability/format policy only after actual exit proof and separate authorization. | Reader/writer compatibility, tested target bounds, recovery rehearsal and release proof agree; unsupported providers stay off. |
| **S01** · G3 | E03 | Security and platform owners | Qualify the standalone host/transport and current tenant, identity and authorization policy path before opening the endpoint. | Tenant isolation, revocation at publication, safe provider/transport closure and refusal controls observed on exact target. |
| **S02** · G3 | S01 | SDL, SQL and execution owners | Admit exact independent language versions/profiles over the shared type and query authorities; keep write mode separately opt-in. | Conformance outcomes bind chosen parser and policy with no fallback; read behavior gives no default write qualification. |
| **S03** · G3 | S01 | Protocol and SDK owners | Qualify typed request/response and exact value semantics, retry identity and explicit unsupported feature reporting. | A consumer can round-trip the actual supported types without narrowing; lost response resolves only through the owning qualified service. |
| **S04** · G3 | S03 | Consumer integration owner | Optionally run Vimbai or another consumer in synthetic/read-only shadow against the named qualified capability. | Independent exact-value and outcome comparison, discrepancy log, and no write cutover. Consumer ownership stays outside SamuelDB. |
| **R01** · G4 | S01 | Membership and consensus owners | Admit one group with authenticated membership, configuration and term fences. | Partition and stale-leader cases cannot create conflicting qualified commit authority; loss of quorum refuses or waits within policy. |
| **R02** · G4 | R01 | Replication and recovery owners | Separate received, durable, committed and applied evidence; rehearse rejoin and failover. | Same-frontier consistency and independently verified failover behavior, not a success claim based on bytes received. |
| **X01** · G5 | R02 | Routing and placement owners | Move or split partitions under explicit topology and range coverage proof. | No gap, overlap or mixed-generation coherent read during scoped relocation; replica placement respects named constraints. |
| **X02** · G5 | R02 | CDC and streaming owners | Qualify the exact snapshot/suffix and acknowledgment/checkpoint mode as separate profiles. | Prove authorized delivery and durable resume separately; gaps and stale consumer generations do not skip history. |
| **X03** · G5 | R02 | Offline and sync owners | Qualify scoped provisional device operations, exact reconnect and authority-checked conflict resolution. | Identical replay reuses the appropriate original outcome, altered identity does not double-apply, and expired grant does not settle. |
| **X04** · G5 | X01 | Distributed transaction and query owners | Qualify cross-group decisions and coherent frontier as explicit capabilities; no per-shard latest substitution. | All participant proofs and authorized terminal decisions are retained; failover/partition, mixed visibility and stale decision controls are exercised. |
| **M01** · G6 | V07 | Type and model owners | Prepare and independently qualify each selected additional model, representation and portable schema edition; add deployment prerequisites for the intended surface. | A catalog entry alone is not a runtime capability. Noncanonical/unsupported inputs refuse, and authorized data has exact governed semantics. |
| **M02** · G6 | M01 | Scientific, media and query owners | Qualify only the chosen scientific/multimodal/AI data and query profiles with exact typed observations, authorizations and lineage. | A matching fixture supports only the exact named profile. Inert hardware/quantum representations do not imply execution or inference. |
| **M03** · G6 | E03, M01 | Adaptive and operations owners | Start with explainable advice; require shadow, controlled trial and owner-approved promotion for adaptive physical or planning changes. | Protect exactness, isolation and authorization; benchmark on matching semantics and rehearse rollback, with no silent activation. |
| **M04** · G6 | S03, M01 | Ecosystem and release owners | Advance each authorized SDK, extension, interoperability and tooling surface independently, with reproducible delivery. | Protocol/version compatibility, independently exercised consumer fixtures and provenance; deployment remains separately authorized. |

## What can proceed in parallel

- **Start together after scoped review:** exact representation and codec oracles (D02), transaction/resource state reasoning (D03), and build/CI intake (D04). D01 is the common decision point. Do not let one lane settle another lane's normative behavior.
- **At the first authorized workspace:** V02, V04 and V05 can advance independently once their listed inputs exist. V03 follows numeric representation. V06 joins the three implementation lanes; V07 validates the integrated target rather than accepting the owners’ isolated successes as whole-engine proof.
- **After the local reference:** durability, standalone and replication follow the proven state/host prerequisites. Later language, SDK, streaming, offline and model fixtures can be prepared in parallel. Their success must be proved on the exact admitted runtime when the predecessor gate closes. No optional provider, schema edition or CI role is enabled solely because design is ready.
- **At a release boundary:** independent verification, compatibility and operations each review their own evidence. Publication requires an approved immutable artifact; environment promotion requires separate target authorization. A completed roadmap task or CI job cannot supply that authorization.

## Packet review and definition of done

1. **Record the claim:** packet ID, owner, controlling contract and edition, commit, exact target/profile, and what remains unsupported. Use **Planned / Design accepted / Implemented pending verification / Verified scoped / Blocked** as roadmap states, not engine API or CI results. Every runtime packet is unverified in this document.
2. **Make the change reviewable:** source/contract pairs, actual Safe Rust dependency closure, independent positive and negative fixtures, and measured budget/cleanup at the owned boundary. Retain the fixture identity, expected versus actual observations, any failing run, and reviewer disposition. A target not exercised remains NotRun, not “passed elsewhere.”
3. **Close only the scope proved:** record the smallest allowed consumer handoff and exact affected successor packets. A change of subject, profile, format or authority invalidates dependent proof and may need a re-run; use the [CI requalification policy](ci-cd/INVALIDATION.md). Where an operation may have taken effect, resolve its original scope before retry or rollback.
4. **Stop on substantive gaps:** unknown unsafe/link input; numerical narrowing; incorrect resource or scope handling; torn snapshots; ambiguous durable outcome without a resolution path; lost continuity; untested restore; missing release/environment approval. Record the blocked packet and the single observable needed next instead of broadening the claim or substituting a different provider.

## Handoff and review checklist for all 32 packets

The table lists artifacts to request before closing a packet. None of these runtime artifacts exists merely because the checklist is written. “Block” means keep the dependent gate closed, record a concrete missing proof and correct the earliest divergence. A stopped packet can still contribute its documentary decisions or inert fixtures to another lane.

| Packet | Evidence to hand over | Stop if | What the next packet can rely on |
|---|---|---|---|
| **D01** | Scoped decision register linking the pinned master, controlling profile documents, owner and unresolved contradictions. | Two competing owners, or disputed in-scope semantics that would change row meaning or guarantees. | A versioned inclusion/exclusion decision; unresolved later capabilities are clearly disabled. |
| **D02** | Independent canonical-value matrix with exact source operands, expected hex/value, comparator domain and malformed controls. | Same logical value has multiple admitted bytes without an explicit contract, or decimal values depend on host floating point. | Frozen candidate fixtures and declared wire scope for V02/V03; no production format freeze. |
| **D03** | Transition ledger showing admission, stage, pre-switch check, switch and cleanup for one writer and two pinned readers. | A possible unpublished attempt is reported committed, or old-reader visibility requires mutated pinned state. | Exact stop points, grant ownership and published-root assertions for V05. |
| **D04** | Initial target and toolchain proposal, planned companion inventory, allowed evidence source and candidate checkout policy. | Gate can be satisfied by missing required jobs, untrusted control code or another SHA; build/test closure unchecked. | Verified design check and selected build tuple for V01, with release and deployment disabled. |
| **V01** | Resolved normal, test, build and generated graph, checked unsafe lint coverage, link inspection and checked-in companion map. | Unknown source, external native input, unsupported feature or target, or unexplained graph edge. | Qualified source/target tuple and build evidence; no runtime result solely from a compiler exit. |
| **V02** | Run record for exact wide integer, decimal, rational, explicit rounding where named, and budget/exhaustion cases. | Silent narrowing, implicit rounding, partial output, or unchecked reservation cleanup. | Arithmetic/typed-refusal outputs and oracle provenance scoped to the admitted tuple. |
| **V03** | Raw CV1 reference and observed bytes for complete/scoped decode, canonical zeros, lengths, malformed and out-of-budget input. | Unknown plain tag becomes usable, trailing input is ignored, or envelope/refusal status masks materialized content. | Byte-exact typed value interface for V06; not a general composite or unbounded-wire claim. |
| **V04** | Descriptor/epoch trace and paired tests for full row, omitted field, explicit nullable Null, and exact key comparator. | A missing field is inferred Null/default, or a different key type/namespace resolves a row. | Immutable versioned schema and exact model input constraints for V06. |
| **V05** | Deterministic pre/post publication schedule, one active writer, old/fresh reader results and retained/scratch accounting. | A reader sees mixed root/epoch, there are two active writers, or a pinned root is reclaimed early. | One demonstrated volatile publication boundary and scoped read-pin behavior for V06. |
| **V06** | End-to-end local typed request trace for open, create, write, get, scan, cancellation, close and fresh incarnation. | Any durable receipt, file/SQL/SDL/network dispatch from G1-V, or acceptance of a stale/cross-scope handle. | An executable local demonstration for the exact profile only, plus result/charge controls for V07. |
| **V07** | Reviewer record pairing actual LV1–LV8 runs and exact vectors with independently stated expected outcomes. | Missing run, unseen negative boundary, failed exact observation or mismatch in target/profile/build. | Reviewer verdict for a volatile reference candidate; no durable or wider release claim. |
| **D11** | Synthetic mode, trusted root and admitted host/filesystem/provider facts, with exact checked barrier capabilities. | Root, mode or host evidence mismatches; provider supplies only a write response rather than qualified barrier proof. | Named synthetic provider context and admitted operations for D12, or an explicit held decision. |
| **D12** | Physical record bytes, bound terminal extent and owner barrier/receipt trace; include one lost-result branch. | Logical outcome inferred from file readability, a lower durable extent, or an ambiguous original attempt. | Independent durable/logical milestones and exact original receipt identity for D13. |
| **D13** | Selected root/lineage inventory, required replay cut and separately verified recovered logical/physical receipts. | Required object missing, newest proof incomparable, or lower slot/reconstructed data used as a substitute for original authority. | Reconstructed D1C state for the exact cut and scope only, with retained unresolved evidence. |
| **D14** | Cut-by-cut matrix for pre-write, after possible effect, barrier and restart; provider/host facts separate from synthetic faults. | No evidence for a required crash boundary, recovery relies on unapproved repair, or synthetic-only proof is treated as production. | Synthetic result and known failure limits for an independent E01 provider decision. |
| **E01** | Exact embedded target/format suite and separately verified capture cut, retention closure and archival proof. | Backup counted as restored, or verified inspect-only archive used as authority to activate a writable store. | Immutable captured input and its receipt for E02; no grant to open or promote live state. |
| **E02** | Fresh authorized target, restore drill trace, exact state comparison, and measured recovery time and committed data loss. | Unproved cut, missing/extra effects, tooling reports success without owner read-back, or recovery objectives are unmeasured. | Scope-qualified restore result and actual operational limits for E03. |
| **E03** | Release worksheet joining verified target, dependency closure, format compatibility and operator-approved publication intent. | Passing CI from another SHA, missing supported reader/writer range, or unapproved audience/destination. | Qualified embedded release candidate for the stated target; publication remains separate. |
| **S01** | Admitted standalone transport/identity/profile and paired tenant/revocation observations at output or mutation boundary. | Plaintext fallback in protected mode, cross-tenant leak, revoked/unsupported capability proceeds, or host-side trust unproved. | Named standalone environment and policy decision/transport proof for S02/S03. |
| **S02** | Per-edition language capability matrix and the exact parse-bind-dispatch/refusal trace for enabled and disabled paths. | One frontend silently substitutes another, missing policy binding, or read-only qualification used to admit writes. | Only the listed SDL/SQL features and editions; reusable type/query behavior under their nominated profiles. |
| **S03** | Typed consumer round-trip report with independent exact values and scoped lost-response/reconnect fixture where admitted. | SDK casts away precision, guesses durable outcomes, or reconnects with a different identity without resolution. | Versioned consumer contract and explicit unsupported cases for S04 and later tooling. |
| **S04** | Synthetic consumer shadow comparison and discrepancy ledger over representative exact values and outcomes. | Shadow writes production state, records real data beyond scope, or relies on consumer-specific behavior wired into the engine. | Read-only integration finding and clearly separate future permission for any live cutover. |
| **R01** | Configuration and term proofs, independent quorum oracle and observation under partition/stale leadership. | A stale leader, duplicate voter, or insufficient durable evidence can declare a conflicting outcome. | Verified single-group authority model, no credential or operation entitlement beyond that group. |
| **R02** | Rejoin/failover trace with received, durable, committed and applied evidence independently timestamped or sequenced. | Transport catch-up is reported as applied, inconsistent same-frontier roots ignored or divergent replica promoted without proof. | Nominated single-group recovery result and exact frontier custody for downstream distribution work. |
| **X01** | Routing generation, interval coverage and transfer/fence evidence for one reproducible split or move. | Overlapping routes, missing key range, owner switch inferred from copy, or stale continuation silently redirected. | Complete, nonoverlapping routing and exact continuity scope for X04. |
| **X02** | Verified snapshot/suffix fixture plus delivered, acknowledged and winning durable checkpoint records kept separately. | Gap treated as latest, late ACK advances the replacement session, or token evidence is from another scope. | Qualified named subscription/resume mode only, not exactly-once external delivery. |
| **X03** | Offline attempt identity, scoped authority expiry, original owner disposition and reconnect cursor trace. | Expired authority settles, changed replay duplicates effects, or unresolved suffix is skipped. | Authorized reconciliation proof and exact limits for this device/source/profile. |
| **X04** | Immutable participant set, authoritative decision receipts and coherent read evidence from the accepted cut. | Wait timeout becomes a guessed abort, partial visibility crosses shards, or missing quorum is promoted to success. | Qualified named cross-group atomicity and visibility only; isolation remains a separately substantiated claim. |
| **M01** | Per-family descriptor identity, compatibility mapping, canonical representation and deterministic semantic/refusal tests. | Undeclared tags, implicit lossy coercion, missing provider, or profile transfer inferred from a matching type name. | Exact admitted edition and family-specific capability, or an explicit disabled decision. |
| **M02** | Selected media/science surface, authorized lineage and independent data/operator expectations for its declared mode. | Original and derived provenance collapse, revoked results publish, or inert scientific/HDL/quantum data is treated as executable authority. | Qualified inert or query-only behavior under exact reviewed model scope; no inferred hardware execution. |
| **M03** | Explainable advice, matched workload and semantics, separately authorized trial/change intent and rehearsed rollback. | Precision, residency or durability changes silently, or a prior storage generation cannot be safely restored. | Scoped recommendation/trial/promotion evidence with rollback decision and unchanged invariants. |
| **M04** | Driver/interop conformance, immutable release and provenance records, supported versions and opt-in deployment plan. | New native FFI bypasses Safe Rust, audience or deployment target was not approved, or evidence is stale. | Independently usable supported ecosystem component, with separately governed publication and activation. |

## How to stage the first demonstration

Use these steps to decide what a developer can show at the next review. They are not release labels or calendar promises.

1. **Design review only:** submit D01–D04 with an explicit G1-V capability set and future exclusions. Confirm the required test hooks and independent numeric/row oracles before adding runtime code. Report what has been decided separately from what needs code or demonstration.
2. **Reproducible build intake:** accept the V01 target and resolved graph only after Safe Rust evidence is available. Start independent V02, V04 and V05 work from that admitted build. Prepare golden bytes, omitted-field controls and publication schedules in parallel. Do not start broad workspace scaffolding or add a network profile to obtain a demonstration.
3. **One end-to-end walkthrough:** open the admitted volatile profile, create typed items, write two exact adjacent wide-number values and compare them, try an incomplete row and prove no publication, observe old and new readers around one native writer switch, then destroy the instance and observe a new empty incarnation. Deliver the independent reference plus captured current-run evidence, not example output. The full LV1–LV8 suite still determines V07.
4. **Gate the next request:** after a valid V07 decision the next dependency is D11. Choose the exact synthetic host/provider and prove its safe barrier and root/mode evidence. If the qualified provider is not available, publish the blocker for the durable lane and keep the local profile unchanged. A failed durable open must not silently choose the volatile path.

### Review outcome to write on each packet

**Verified for the named scope:** point to immutable evidence and its accepted case IDs; disclose exclusions. **Blocked:** name the exact missing or failed observation and which successor cannot proceed. **NotRun:** report documentary work only. **Unresolved effect:** preserve original authority and intent; no retry, cleanup beyond scope, or new activation until checked. An older sign-off cannot qualify a new source, target, provider, model edition or environment; apply the [CI evidence reopening policy](ci-cd/INVALIDATION.md) and return to the last valid gate.

## Original master phase crosswalk

This maps original §39 themes to the current sequencing without redefining original completion criteria. For dependencies and exit evidence use the packets above, not the original phase number alone.

| Original phase | Current roadmap treatment |
|---|---|
| 0 · Architecture and specifications | D01–D04; settle the narrow profile and record other unresolved design separately. |
| 1 · Independent foundations | V01 plus shared resource/admission contracts wired only for the first target. |
| 2 · Numerical engine | V02 first; wider numeric families qualified separately in M01. |
| 3 · Canonical encoding and storage foundations | V03 and V05 for volatile behavior; D11/E01 for qualified native media. |
| 4 · WAL, transactions and recovery | V05 for native volatile publication; D12–D14 and E02 for durable proof. |
| 5 · Catalog, schema and data models | V04 typed first slice; M01/M02 for explicit family-by-family expansion. |
| 6 · Indexing and queries | V06 bounded typed access; S02 languages; M01/M03 qualified indexes and adaptation. |
| 7 · Embedded and standalone operation | V06/V07, E03, then S01/S03. |
| 8 · Security, governance and recovery operations | D04 Safe Rust governance, E02 restore, S01 policy and transport; later approval remains separate. |
| 9 · Distributed infrastructure | R01–R02 first; X01–X04 independently qualified. |
| 10 · Adaptive intelligence and advanced capabilities | M01–M03; keep advice, trials, publication and rollback distinct. |
| 11 · Developer ecosystem and production release | S03/M04 and release governance; native C ABI is superseded by the Safe Rust process boundary. |

**First useful handoff:** a developer who opens this package should start with D01 and the [first-build evidence packets](implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). When V07 is actually verified, the next implementation decision is whether the one durable provider has the exact evidence needed for D11, not whether the broader design has enough feature names.

## Release decisions are separate from build decisions

- **Keep public claims scoped.** Publish what was verified: exact commit, profile, platform, dependency closure, evidence and known exclusions. A green merge check, one successful target, a signed artifact, an approved deployment and a restored workload establish different facts.
- **Retain a narrow compatibility promise.** Version storage, wire, exports, schema, query semantics and extension contracts independently. C interoperability is a separately versioned process-boundary protocol, not an in-process C ABI or foreign-code bridge. Prefer exact reported refusal over silent downgrade, narrowing conversion or approximate mode.
- **Measure before setting production targets.** Record operating environment and resource bounds. For durable and distributed profiles, rehearse recovery and measure RPO/RTO; for high-precision work, report exact operand scales and resource costs. No numerical capacity or performance guarantee follows from the design.
- **Prioritize consumer independence.** A new consumer must fit the documented data model and API, not cause domain-specific accounting or application logic to enter the engine. Keep advanced deployment profiles off until their security, custody and restore evidence is independently approved.
- **Use this document to choose the next slice.** The [architecture tree](ARCHITECTURE.md) says where code belongs; the [completion matrix](implementation/163-design-completion-matrix.md) identifies outstanding evidence; the [file worksheets](implementation/466-r135-complete-implementation-evidence-index.md#all-active-file-evidence-worksheets) say how to prove it. This roadmap authorizes no repository, registry or deployment action.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Scope | L9: literal candidate | Review context |
| Ownership | L31: literal candidate | Review context |
| Does not own | L16: literal candidate | Review context |
| Requirements | L72: literal candidate | Review context |
| Definitions | L75: Packet review and definition of done | Review section |
| Design principles | L9: literal candidate | Review context |
| Invariants | L128: literal candidate | Review context |
| Architecture | L161: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L29: Execution backlog with explicit dependencies | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L82: Handoff and review checklist for all 32 packets | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L127: literal candidate | Review context |
| State management | L134: Original master phase crosswalk | Review section |
| Integration | L82: Handoff and review checklist for all 32 packets | Review section |
| Concurrency | L68: What can proceed in parallel | Review section |
| Scalability | L11: literal candidate | Review context |
| Performance | L159: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L9: literal candidate | Review context |
| Reliability | L79: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Persistence | L134: Original master phase crosswalk | Review section |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L31: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Interoperability | L72: literal candidate | Review context |
| Compliance | L9: literal candidate | Review context |
| Testing | L5: literal candidate | Review context |
| Implementation plan | L1: SamuelDB implementation roadmap | Review section |
| Acceptance criteria | L10: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
| Design decisions | L70: literal candidate | Review context |
| Risks | L10: literal candidate | Review context |
| Open issues | L9: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | L5: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### R156 approved design scope: G0 to the first G1-V target

The owner approved seven directions for the first-build design, with no authorization to implement or change the repository. Use the revised G1-V entry contract, numerical/refusal profile, concrete port, publication and planned activation graph in their owning documents. These choices retain the broad platform roadmap but narrow the first demonstration. Do not create unneeded workspace members, activate WAL/SDL/SQL/network or assert production protection; the first executable handoff cannot qualify later profiles merely through compilation.

G0 closes only after an independent review confirms the concrete named profile, approved interfaces, exact selected edges, owner authority and measurable acceptance obligations agree. D4 means the implementer can proceed from those contracts; actual locked compiler/manifest, Safe Rust closure, executed goldens and LV1–LV8, target-specific gate and runtime behavior are D5 evidence, not implied by contract reconciliation. If further unresolved design gaps remain, name these specifically, rather than reopening all seven approved directions.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](implementation/88-g1v-acceptance-and-release-order.md) · [416-r085-first-implementation-handoff.md](implementation/416-r085-first-implementation-handoff.md) · [BUILD.md](ci-cd/BUILD.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-0D96796E2B2A475D618F-R156-01.** The G0-to-G1-V handoff MUST retain separate design, build and runtime evidence dispositions; approval of these design directions cannot advance D1C or any later profile or imply implementation has begun.

**TEST-0D96796E2B2A475D618F-R156-01 (NotRun; verifies REQ-0D96796E2B2A475D618F-R156-01).** NotRun: Present the Rev156 design approval and no active source/build traces; expected readiness report lists approved scoped directions, no executed engine fixtures, no D1C qualification and no repository mutation. An evidence bundle with G1-V runtime evidence later must still lack durable or network qualifications.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [61-release-readiness-and-open-provider-gates.md](implementation/61-release-readiness-and-open-provider-gates.md) · [92-d1c-provider-qualification-dossier.md](implementation/92-d1c-provider-qualification-dossier.md).

**REQ-0D96796E2B2A475D618F-R166-01.** The roadmap MUST report design review, compiled target, observed model/provider behavior and qualified physical evidence separately. A successful synthetic typed read or archive fixture MUST NOT qualify an unexecuted profile or deployment.

**TEST-0D96796E2B2A475D618F-R166-01 (NotRun; verifies REQ-0D96796E2B2A475D618F-R166-01).** NotRun: Record a passed synthetic scalar fixture, absent provider observations and an unknown archive host; preserve three separate evidence grades without publishing an overall qualified release.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
