---
document_id: "SDB-DOC-9157C4B8783313DDD548"
title: "Rust contract: examples/distributed/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "examples/distributed/src/main.rs"
contract_level: 4
design_path: "examples/distributed/src/main.contract.md"
implementation_path: "examples/distributed/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9157C4B8783313DDD548-813FFB0E44","REQ-9157C4B8783313DDD548-6D2BA34116","REQ-9157C4B8783313DDD548-R154-01","REQ-9157C4B8783313DDD548-R154-02"]
test_ids: ["TEST-9157C4B8783313DDD548-A2E94225D0","TEST-9157C4B8783313DDD548-BD8C88C062","TEST-9157C4B8783313DDD548-83E15902D6","TEST-9157C4B8783313DDD548-R154-01","TEST-9157C4B8783313DDD548-R154-02"]
referenced_requirement_ids: ["F29","F30","F31","F77"]
prior_document_sha256: "08a8af2e14bf26a8f4b905f6a33c55a2ea931361af24d863acb501ca47ce8a4b"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d036913106568ce421161f94c492b85b722ec41676eb9e602c2ecdff989d6118"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9157C4B8783313DDD548-813FFB0E44","REQ-9157C4B8783313DDD548-6D2BA34116"],"dependency":["TEST-9157C4B8783313DDD548-83E15902D6"],"verification":["TEST-9157C4B8783313DDD548-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-9157C4B8783313DDD548-R154-01","test":"TEST-9157C4B8783313DDD548-R154-01","status":"NotRun"},{"requirement":"REQ-9157C4B8783313DDD548-R154-02","test":"TEST-9157C4B8783313DDD548-R154-02","status":"NotRun"}]
---

# Rust contract: examples/distributed/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/distributed/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md), [F77](../../../docs/implementation/features/F77.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Strong only valid quorum/applied frontier, scoped stale is explicit and fenced previous authority refuses.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Simulate two enrolled participants; committed decision with only one participant applied does not admit a completed coordinated strong read. Once both apply under a certified cut, show both effects together. Decision quorum loss yields unavailable or in-doubt, not unrequested stale fallback.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Demonstrate a fictional two-shard atomic write adding A=4,B=6 under one coordinated decision. With only A applied, acknowledge no complete strong read despite known commit, then with both proven apply read total 10. Use event schedule and label simulator output; no deployment, no automatic stale substitution.

## Paired interface R092 · V04

[Integration rule V04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v04) · [Counterpart](../../../tests/integration/distributed_faults.contract.md).

V04 operator half: demonstrate two current balances 8 and 2, then transfer 4 once to obtain 4 and 6. If scripted B pending, report verified decision only and no complete balances; after positive coverage report exact pair (4,6), not just total 10. Never auto-grant a stale mode; identify synthetic schedule and profile.

## Implementation acceptance R095-TESTS-27

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B27 setup: scripted named ranges start counts 5 and 4, exact committed move 2 yields 3 and 6 when both apply. Pause after first participant apply and show no complete strong read, no automatic stale fallback. Resume validated other apply and output exact pair; clean simulator state and expose separate decision and read-cut status with no replication qualification claim.

## End-to-end schedule R101-V04-1

[Implementation schedule V04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v04) · [Step 2](../../../tests/fault/network_partition.contract.md#end-to-end-schedule-r101-v04-2) · [Step 3](../../../tests/integration/distributed_faults.contract.md#end-to-end-schedule-r101-v04-3). Documentary acceptance only; not executed.

V04 setup: two participants A/B with balances (9,1), synthetic admitted move 3 to B. Independent reference records target (6,4) only after exact decision closure plus both visible applied coordinates; old cut remains (9,1). Emit simulator label and planned partition hook before any presentation. NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R101-V04-1 sign-off requires simulator target/proof-kind and fixed old pair (9,1), expected complete new pair (6,4), separately recorded participant application and strong read gating. Half-apply (6,1) must not display successful complete result and stale label is not automatic fallback. Missing actual controlled partition or final visibility observer yields Incomplete; illustrative text alone is NotRun.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Keep this optional target out of G1-V. Before wiring a documentary simulator example, qualify synthetic topology fixture and scoped decision/read surface through samueldb-distributed/src/transaction.rs and samueldb-distributed/src/query.rs. Show enrolled→decision→per-participant applied→read closure in owner order; onboarding consumes separate disposition/visibility evidence. Missing apply/closure support leaves explicit unsupported path, no network listener, no fabricated distributed readiness.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V04-1: known decision before B's apply permits not-ready strong read, not completed balance. Reached output (6,1) as complete rather than exact old (9,1) or proved new (6,4) is Fail. Missing synthetic partition or current closure witness is Incomplete, and no qualified DT1 means Unsupported. Preserve simulated event trace, clear only owned simulator state, and rerun fresh schedule rather than reconnecting any external nodes.

## Master clause reconciliation R119 M43-003

[Pinned master clause M43-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2859-L2859) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m43-003). Reviewed-partial; design only, runtime NotRun.

Use a deterministic synthetic committed transfer across A/B, then stop B after durable prepare or after local apply in two independent control runs. A process restart with same peer display label is not current proof. Surface original coordinator decision and per-peer apply recovery separately, permit exact coordinated read only at proved complete frontier, and label demo/simulator evidence rather than infer production survivability.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later documentary DT1 profile demonstration requiring qualified synthetic topology, authenticated verified decisions, applied participant and complete read cut evidence. If absent, keep example explicitly NotRun or Unsupported and never show materialized partial pairs as complete. A simulator can illustrate behavior but cannot qualify network deployment, regional failover or replication provider implementation.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Under approved isolated simulator, request claimed decision and coordinated read through samueldb-distributed/src/transaction.rs and samueldb-distributed/src/query.rs. Expected old/new balances are independent annotations, not privileged direct shard writes or represented deployment. Missing quorum/apply/closure witness leaves no strong completion and cannot light up routes or listener; label simulator and optional exact capabilities explicitly.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR02 fixture: exact synthetic two-participant move (9,1)→(6,4) after one decision and both applications. Pause after A applies; independent read-cut oracle refuses half state (6,1) as complete despite known final decision. Retain admitted topology, term and participant cut/applied evidence, and label simulation rather than qualified deployment. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9157C4B8783313DDD548-813FFB0E44 | 12 | requirement_group |
| REQ-9157C4B8783313DDD548-6D2BA34116 | 17 | requirement_group |
| TEST-9157C4B8783313DDD548-A2E94225D0 | 22 | evidence_group |
| TEST-9157C4B8783313DDD548-BD8C88C062 | 55 | evidence_group |
| TEST-9157C4B8783313DDD548-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Demonstrate a fictional two-shard atomic write adding A=4,B=6 under one coordinated decision. With only A applied, acknowledge no complete strong read despite known commit, then with both proven apply read total 10. Use event schedule and label simulator output; no deployment, no automatic stale substitution. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-9157C4B8783313DDD548-813FFB0E44, REQ-9157C4B8783313DDD548-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Under approved isolated simulator, request claimed decision and coordinated read through samueldb-distributed/src/transaction.rs and samueldb-distributed/src/query.rs. Expected old/new balances are independent annotations, not privileged direct shard writes or represented deployment. Missing quorum/apply/closure witness leaves no strong completion and cannot light up routes or listener; label simulator and optional exact capabilities explicitly.; existing IDs TEST-9157C4B8783313DDD548-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: R101-V04-1: known decision before B's apply permits not-ready strong read, not completed balance. Reached output (6,1) as complete rather than exact old (9,1) or proved new (6,4) is Fail. Missing synthetic partition or current closure witness is Incomplete, and no qualified DT1 means Unsupported. Preserve simulated event trace, clear only owned simulator state, and rerun fresh schedule rather than reconnecting any external nodes. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: WR02 fixture: exact synthetic two-participant move (9,1)→(6,4) after one decision and both applications. Pause after A applies; independent read-cut oracle refuses half state (6,1) as complete despite known final decision. Retain admitted topology, term and participant cut/applied evidence, and label simulation rather than qualified deployment. NotRun.; existing IDs TEST-9157C4B8783313DDD548-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9157C4B8783313DDD548-813FFB0E44, REQ-9157C4B8783313DDD548-6D2BA34116 and existing verification identifiers TEST-9157C4B8783313DDD548-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic event schedule and independently qualified two-shard scope → labelled observed strong-read/decision outcome.

Controlling and related design paths: [distributed_faults.contract.md](../../../tests/integration/distributed_faults.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [distributed.contract.md](../../../crates/samueldb-query/src/execution/distributed.contract.md).

### Normative behaviour and paired acceptance

**REQ-9157C4B8783313DDD548-R154-01.** MUST distinguish decision from complete strong read until all qualifying shard apply evidence arrives

**TEST-9157C4B8783313DDD548-R154-01 (NotRun; verifies REQ-9157C4B8783313DDD548-R154-01).** NotRun: Script committed transfer from A=8 B=2 to A=4 B=6; with B pending report decision only, after both applied exact pair (4,6).

**REQ-9157C4B8783313DDD548-R154-02.** MUST never substitute stale read or simulate live deployment to rescue an incomplete sample

**TEST-9157C4B8783313DDD548-R154-02 (NotRun; verifies REQ-9157C4B8783313DDD548-R154-02).** NotRun: With required shard evidence missing request strong read, assert no ordinary result and no implicit stale mode or real node/network activation.

### Applicability and remaining decisions

Fictional isolated simulation; ownership and durable distributed decisions remain public authority.

**Open before D4:** Exact shard apply/read oracle and observed profile qualification remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
