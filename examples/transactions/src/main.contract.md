---
document_id: "SDB-DOC-BDEE9270A0AA199377B1"
title: "Rust contract: examples/transactions/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "examples/transactions/src/main.rs"
contract_level: 4
design_path: "examples/transactions/src/main.contract.md"
implementation_path: "examples/transactions/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BDEE9270A0AA199377B1-813FFB0E44","REQ-BDEE9270A0AA199377B1-6D2BA34116","REQ-BDEE9270A0AA199377B1-R150-01","REQ-BDEE9270A0AA199377B1-R150-02","REQ-BDEE9270A0AA199377B1-R165-01","REQ-BDEE9270A0AA199377B1-R193-01","REQ-BDEE9270A0AA199377B1-R195-01","REQ-BDEE9270A0AA199377B1-R196-01","REQ-BDEE9270A0AA199377B1-R237-01"]
test_ids: ["TEST-BDEE9270A0AA199377B1-A2E94225D0","TEST-BDEE9270A0AA199377B1-E3641F06A0","TEST-BDEE9270A0AA199377B1-765BC025D7","TEST-BDEE9270A0AA199377B1-R150-01","TEST-BDEE9270A0AA199377B1-R150-02","TEST-BDEE9270A0AA199377B1-R165-01","TEST-BDEE9270A0AA199377B1-R193-01","TEST-BDEE9270A0AA199377B1-R195-01","TEST-BDEE9270A0AA199377B1-R196-01","TEST-BDEE9270A0AA199377B1-R237-01"]
referenced_requirement_ids: ["F11","F12","F13","F76"]
prior_document_sha256: "0eb6c1e1fda218f6bb31bb6b3ab50428e338e14d533b56a98d9607a837530185"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cee972bb4f0deef775d8a8987c258aa21cefd97850f5ff3a970ee6d5284e8ac5"
paired_requirement_tests: [{"requirement":"REQ-BDEE9270A0AA199377B1-R150-01","test":"TEST-BDEE9270A0AA199377B1-R150-01","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R150-02","test":"TEST-BDEE9270A0AA199377B1-R150-02","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R165-01","test":"TEST-BDEE9270A0AA199377B1-R165-01","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R193-01","test":"TEST-BDEE9270A0AA199377B1-R193-01","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R195-01","test":"TEST-BDEE9270A0AA199377B1-R195-01","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R196-01","test":"TEST-BDEE9270A0AA199377B1-R196-01","status":"NotRun"},{"requirement":"REQ-BDEE9270A0AA199377B1-R237-01","test":"TEST-BDEE9270A0AA199377B1-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified parent/savepoint or nested transaction, durable receipt resolution and host example."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Nested transactions, savepoints, durable/outcome receipts and distributed effects remain unapproved"}
approved_design_scopes: ["EXAMPLE-TRANSACTIONS-G1V: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/transactions/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/transactions/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F76](../../../docs/implementation/features/F76.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed transaction fixture with root staging and outcome resolution: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** No child truth before root, retriable conflicts and original receipt after lost response.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Stage k=1 at root, overwrite with k=2 under a savepoint, then roll back that savepoint. A pinned outside reader sees neither provisional value; a fresh reader after root commit sees 1. Demonstrate durability-dependent receipt resolution only under a separately qualified mode.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With a separately qualified savepoint profile, set root state x=1 and y=2, then child writes x=3 and is rolled back. Outside pin sees neither new value before root decision; after commit new read sees (1,2), not (3,2). Print admission, child rollback and root outcome separately; do not fabricate receipt on volatile profile.

## Paired interface R093 · V02

[Integration rule V02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#v02) · [Counterpart](../../../crates/samueldb-testkit/src/transactions.contract.md).

V02 caller half paired with testkit/transactions: show G1-V stage cancellation before publication leaves both row keys absent, versus cancellation after publication reports CommittedVolatile and both present. Demonstrate optional savepoint only as separately qualified behavior or explicit unsupported, not implicit SDL-W1 functionality. Print effect category and no durable receipt at either volatile boundary; label nonimplemented example as fixture when represented without execution.

## Implementation acceptance R097-TESTS-05

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D05 positive: G1-V one writer stages x=4,y=6, separate reader pins older cut, successful switch yields exact pair only to fresh reader. Negative cancelled before switch leaves old values and no new frontier; separate after-switch cancellation cannot rewrite CommittedVolatile. Finish with zero durable receipts, terminal status and release of owned writer charge, not a claim of qualified savepoints.

## End-to-end schedule R101-V03-1

[Implementation schedule V03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v03) · [Step 2](../../../tests/fault/serializable_predicate_fences.contract.md#end-to-end-schedule-r101-v03-2) · [Step 3](../../../tests/integration/transaction_boundaries.contract.md#end-to-end-schedule-r101-v03-3). Documentary acceptance only; not executed.

V03 setup: documentary qualified LOCAL-OCC1 fixture, common cut contains logical keys a/b both enabled. Two admitted concurrent transactions read predicate count 2, then stage disjoint disables. Independent serial reference allows at most one disable when second observes count 1 and abstains or is rejected on stale read. Distinct from default single-writer G1-V; unavailable controller reports unsupported. NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V03-1 bind separately qualified LOCAL-OCC1 mode, frozen two-enabled-record setup and deterministic role/order of A/B validations. Independent serial oracle accepts at most one disabling effect; fresh second proposal sees count 1 and may abstain. If competing publication or stale-validation event unobserved, classify Incomplete; default single-writer G1-V is not evidence of optimistic multiwriter qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire default local example only to samueldb-core/src/database.rs and samueldb-transaction/src/commit.rs after exact named volatile profile and typed mutation fixture. Show old pin, one publish and fresh visibility in order. LOCAL-OCC1/savepoint illustration waits for actual qualified protocol through samueldb-transaction/src/isolation.rs or samueldb-transaction/src/savepoint.rs. Developer onboarding consumes scoped terminal kind; absent optional owner blocks its example mode with no fabricated concurrency or receipt.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V03-1: stale second LOCAL-OCC1 disable refusal or fresh count-one abstention is expected. Reached second effect under original stale count is Fail; absent race/authoritative validation evidence is Incomplete. Single-writer G1-V does not substitute; unavailable capability is Unsupported. Preserve finite serial outcome reference and charge ledger, release isolated staged intent, rerun original common-cut case with needed hooks.

## Master clause reconciliation R117 M42-009

[Pinned master clause M42-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2848-L2848) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m42-009). Reviewed-partial; design only, runtime NotRun.

Savepoint example owner must keep optional admitted savepoint profile separate from G1-V and SDL-W1. In supported control stage parent k=1, child k=2, release child into parent, then abort root; outside readers never see either value and nested release consumes no root position. Compare rollback-to-savepoint variant preserving prior parent draft, unqualified feature refusal and actual charge release after final owner drain.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Show only earned G1-V CommittedVolatile and no durable receipts when base target evidence is complete; runner/transaction owner must observe actual coherent switch and refusal. Savepoints and LOCAL-OCC1 remain separately qualified demonstrations; absent support prints Unsupported rather than emulating inside example. Requalify after owner/profile/isolation changes and label unrun reference walkthrough accurately, not verified demo output.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Request the declared profile through samueldb-core/src/database.rs and observe outcomes owned by samueldb-transaction/src/commit.rs; optional samueldb-transaction/src/savepoint.rs is not assumed. No manual edits of provider state or helper code that relabels cancellation as durable Abort. Missing admitted feature surfaces Unsupported; post-switch volatile outcome remains CommittedVolatile even if demonstration path was cancelled.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP05 transactions worksheet: take a writer that may stage child values only in a separately admitted savepoint example mode; otherwise demonstrate unsupported without emulating savepoint. Qualified savepoint control rolls back staged k=2 to root draft k=1, then committed fresh reader sees 1 and pre-root reader remains unchanged. Keep profile tokens, per-stage acceptance and outside visibility separate; G1-V base qualifies no savepoint/durable receipt. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BDEE9270A0AA199377B1-813FFB0E44 | 12 | requirement_group |
| REQ-BDEE9270A0AA199377B1-6D2BA34116 | 17 | requirement_group |
| TEST-BDEE9270A0AA199377B1-A2E94225D0 | 22 | evidence_group |
| TEST-BDEE9270A0AA199377B1-E3641F06A0 | 55 | evidence_group |
| TEST-BDEE9270A0AA199377B1-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Synthetic public transaction example consumes scoped admitted G1-V handle, typed object and finite budgets; exercises private overlay, mutually exclusive writer, successful commit and abort. Separate optional durable receipt and concurrency examples require independent qualified paths.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [state.contract.md](../../../crates/samueldb-transaction/src/state.contract.md) · [engine.contract.md](../../../crates/samueldb-storage-memory/src/engine.contract.md).

### Normative behaviour and paired verification

**REQ-BDEE9270A0AA199377B1-R150-01.** MUST use existing Core/Transaction public interfaces respecting one active writer, private overlay and atomic publication. No invented storage shortcut or implicit savepoint/durable profile. Print typed statuses rather than imply durable effect.

**TEST-BDEE9270A0AA199377B1-R150-01 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R150-01).** Create typed KV at frontier 1, W stages two values, read from W and old reader, verify W sees stage while old reader sees absence. Commit one frontier 2 with unchanged epoch, fresh reader sees both exact values. Attempt W2 while W active gives Busy.

**REQ-BDEE9270A0AA199377B1-R150-02.** MUST explicitly demonstrate abort/private resource cleanup and post-publication cancellation distinction; no retry-as-new or historical volatile resolution. No optional concurrency/savepoint capability silently enabled.

**TEST-BDEE9270A0AA199377B1-R150-02 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R150-02).** W stages key3 and aborts, new reader absent and frontier unchanged; W3 commits key3 then cancel observed after switch, output known volatile success. Close and reopen fresh incarnation, no durable receipt or restored prior value.

### Applicability and open decisions

Example is an authorized consumer only; no commit, storage, journal or policy authority, no Vimbai hardcoding.

**Open before D4:** The exact public API, reviewed target direct edges and implemented example execution remain open.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. The transactions example path has no selected target in the current local graph. A later explicit owner-admitted mode3 demonstration must distinguish reservation-only burned allocation, child staged effect, terminal abort/commit, unknown original disposition and logical publication. No generic retry under another key or claims of physical durability by example. Keep prior volatile fixture meanings.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [75-d1c-implementation-gates.md](../../../docs/implementation/75-d1c-implementation-gates.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md).

**REQ-BDEE9270A0AA199377B1-R165-01.** MUST distinguish original owner outcome and allocation-only evidence in a separately admitted example.

**TEST-BDEE9270A0AA199377B1-R165-01 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R165-01).** Proposed NotRun: synthetic create reservation is accepted and terminal evidence unavailable; report unknown, no visible row or committed result and no second identity.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Parent and child operation identities and receipt stages are carried separately; demonstration cannot manufacture durable outcomes. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F11.md](../../../docs/implementation/features/F11.md) · [F12.md](../../../docs/implementation/features/F12.md) · [F13.md](../../../docs/implementation/features/F13.md) · [F76.md](../../../docs/implementation/features/F76.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-BDEE9270A0AA199377B1-R193-01.** A child result MUST not be displayed as committed root effect and original identity must be retained after response loss.

**TEST-BDEE9270A0AA199377B1-R193-01 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R193-01).** Stage A=7 under root, child stages B=9 then abort child. Before root decision external read unchanged; after commit only A=7. Drop commit reply and resolve original operation; compare one root receipt and no B effect. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified parent/savepoint or nested transaction, durable receipt resolution and host example..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Open only volatile G1-V, construct through same reusable owner factory, stage two independent relation rows under one admitted writer and demonstrate coherent publish or none using an external immutable read. No nested savepoint or durable unknown-outcome retry in this branch. Proposed exact package samueldb-example-transactions, existing binary name transactions, path src/main.rs in examples/transactions/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-BDEE9270A0AA199377B1-R195-01.** Example MUST preserve one writer and single coherent publication; a canceled private stage must not advance the frontier or imply durable outcome.

**TEST-BDEE9270A0AA199377B1-R195-01 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R195-01).** NotRun: with preexisting relation and F1/E1, stage (7,12),(9,15); hold external reader at F1; second writer returns Busy. Cancel before final check => no new rows, F1/E1, private custody disposed once. A fresh admitted writer repeats both changes and publishes F2/E1, old reader sees none, new reader sees both in exact key order. Independently compare snapshots, gate trace and no WAL or durable receipt.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Nested transactions, savepoints, durable/outcome receipts and distributed effects remain unapproved.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion examples/transactions/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXAMPLE-TRANSACTIONS-G1V. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BDEE9270A0AA199377B1-R196-01.** Preserve exact approved role examples/transactions/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BDEE9270A0AA199377B1-R196-01 (NotRun; verifies REQ-BDEE9270A0AA199377B1-R196-01).** RV196-APPROVAL: compare exact examples/transactions/src/main.contract.md membership and scope EXAMPLE-TRANSACTIONS-G1V with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Actual local transaction fixture creates relation F1/E1, stages (7,12),(9,15), second writer Busy, owner cancellation before commit refuses and terminal disposal completes, fresh reader has neither row. New separately admitted writer stages both rows and publishes one F2/E1; old pinned reader remains absent; current sorted complete result has both exact typed rows. Static completion only after owner close; no nested savepoint, durable decision or distributed write.

**REQ-BDEE9270A0AA199377B1-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-BDEE9270A0AA199377B1-R237-01 (NotRun contract register; verifies REQ-BDEE9270A0AA199377B1-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
