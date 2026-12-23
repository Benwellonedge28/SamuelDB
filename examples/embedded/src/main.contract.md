---
document_id: "SDB-DOC-0D78C1C262BB59D75B1A"
title: "Rust contract: examples/embedded/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 26
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "examples/embedded/src/main.rs"
contract_level: 4
design_path: "examples/embedded/src/main.contract.md"
implementation_path: "examples/embedded/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0D78C1C262BB59D75B1A-813FFB0E44","REQ-0D78C1C262BB59D75B1A-6D2BA34116","REQ-0D78C1C262BB59D75B1A-R149-01","REQ-0D78C1C262BB59D75B1A-R149-02","REQ-0D78C1C262BB59D75B1A-R158-01","REQ-0D78C1C262BB59D75B1A-R159-01","REQ-0D78C1C262BB59D75B1A-R160-01","REQ-0D78C1C262BB59D75B1A-R164-01","REQ-0D78C1C262BB59D75B1A-R165-01","REQ-0D78C1C262BB59D75B1A-R166-01","REQ-0D78C1C262BB59D75B1A-R167-01","REQ-0D78C1C262BB59D75B1A-R168-01","REQ-0D78C1C262BB59D75B1A-R169-01","REQ-0D78C1C262BB59D75B1A-R170-01","REQ-0D78C1C262BB59D75B1A-R171-01","REQ-0D78C1C262BB59D75B1A-R172-01","REQ-0D78C1C262BB59D75B1A-R189-01","REQ-0D78C1C262BB59D75B1A-R193-01","REQ-0D78C1C262BB59D75B1A-R194-01","REQ-0D78C1C262BB59D75B1A-R195-01","REQ-0D78C1C262BB59D75B1A-R213-01","REQ-0D78C1C262BB59D75B1A-R216-01","REQ-0D78C1C262BB59D75B1A-R218-01","REQ-0D78C1C262BB59D75B1A-R219-01","REQ-0D78C1C262BB59D75B1A-R219-AGG-01","REQ-0D78C1C262BB59D75B1A-R220-GROUP-01","REQ-0D78C1C262BB59D75B1A-R220-ORDER-01","REQ-0D78C1C262BB59D75B1A-R221-01","REQ-0D78C1C262BB59D75B1A-R221-K1-01"]
test_ids: ["TEST-0D78C1C262BB59D75B1A-A2E94225D0","TEST-0D78C1C262BB59D75B1A-4F0E64211D","TEST-0D78C1C262BB59D75B1A-3C46EDE415","TEST-0D78C1C262BB59D75B1A-R149-01","TEST-0D78C1C262BB59D75B1A-R149-02","TEST-0D78C1C262BB59D75B1A-R158-01","TEST-0D78C1C262BB59D75B1A-R159-01","TEST-0D78C1C262BB59D75B1A-R160-01","TEST-0D78C1C262BB59D75B1A-R164-01","TEST-0D78C1C262BB59D75B1A-R165-01","TEST-0D78C1C262BB59D75B1A-R166-01","TEST-0D78C1C262BB59D75B1A-R167-01","TEST-0D78C1C262BB59D75B1A-R168-01","TEST-0D78C1C262BB59D75B1A-R169-01","TEST-0D78C1C262BB59D75B1A-R170-01","TEST-0D78C1C262BB59D75B1A-R171-01","TEST-0D78C1C262BB59D75B1A-R172-01","TEST-0D78C1C262BB59D75B1A-R189-01","TEST-0D78C1C262BB59D75B1A-R193-01","TEST-0D78C1C262BB59D75B1A-R194-01","TEST-0D78C1C262BB59D75B1A-R195-01","TEST-0D78C1C262BB59D75B1A-R213-01","TEST-0D78C1C262BB59D75B1A-R216-01","TEST-0D78C1C262BB59D75B1A-R218-01","TEST-0D78C1C262BB59D75B1A-R219-01","TEST-0D78C1C262BB59D75B1A-R219-AGG-01","TEST-0D78C1C262BB59D75B1A-R220-GROUP-01","TEST-0D78C1C262BB59D75B1A-R220-ORDER-01","TEST-0D78C1C262BB59D75B1A-R221-01","TEST-0D78C1C262BB59D75B1A-R221-K1-01"]
referenced_requirement_ids: ["F01","F03","F20"]
prior_document_sha256: "bfee87d6072de03c0a8827b420815739c7a9aa362e89d493325238ae32cf1096"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4d383c2bee800d0db4491f2bd7b1465a1b3ede532403a3f2b59604ac032cc111"
paired_requirement_tests: [{"requirement":"REQ-0D78C1C262BB59D75B1A-R149-01","test":"TEST-0D78C1C262BB59D75B1A-R149-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R149-02","test":"TEST-0D78C1C262BB59D75B1A-R149-02","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R158-01","test":"TEST-0D78C1C262BB59D75B1A-R158-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R159-01","test":"TEST-0D78C1C262BB59D75B1A-R159-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R160-01","test":"TEST-0D78C1C262BB59D75B1A-R160-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R164-01","test":"TEST-0D78C1C262BB59D75B1A-R164-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R165-01","test":"TEST-0D78C1C262BB59D75B1A-R165-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R166-01","test":"TEST-0D78C1C262BB59D75B1A-R166-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R167-01","test":"TEST-0D78C1C262BB59D75B1A-R167-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R168-01","test":"TEST-0D78C1C262BB59D75B1A-R168-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R169-01","test":"TEST-0D78C1C262BB59D75B1A-R169-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R170-01","test":"TEST-0D78C1C262BB59D75B1A-R170-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R171-01","test":"TEST-0D78C1C262BB59D75B1A-R171-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R172-01","test":"TEST-0D78C1C262BB59D75B1A-R172-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R189-01","test":"TEST-0D78C1C262BB59D75B1A-R189-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R193-01","test":"TEST-0D78C1C262BB59D75B1A-R193-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R194-01","test":"TEST-0D78C1C262BB59D75B1A-R194-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R195-01","test":"TEST-0D78C1C262BB59D75B1A-R195-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R213-01","test":"TEST-0D78C1C262BB59D75B1A-R213-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R216-01","test":"TEST-0D78C1C262BB59D75B1A-R216-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R218-01","test":"TEST-0D78C1C262BB59D75B1A-R218-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R219-01","test":"TEST-0D78C1C262BB59D75B1A-R219-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R219-AGG-01","test":"TEST-0D78C1C262BB59D75B1A-R219-AGG-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R220-GROUP-01","test":"TEST-0D78C1C262BB59D75B1A-R220-GROUP-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R220-ORDER-01","test":"TEST-0D78C1C262BB59D75B1A-R220-ORDER-01","status":"NotRun"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R221-01","test":"TEST-0D78C1C262BB59D75B1A-R221-01","status":"Pass"},{"requirement":"REQ-0D78C1C262BB59D75B1A-R221-K1-01","test":"TEST-0D78C1C262BB59D75B1A-R221-K1-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Existing host candidate is design scoped; actual qualified embedded target and persistence provider not run."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited G1-V host only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Other durable and optional host branches must retain their independently selected profile-specific contracts; no wider runtime or backend selection. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["SDL-K1-local: D4 scoped; runtime NotRun","G1-V host: D4 scoped; runtime NotRun"]
r213_owner_approved_scope: "G1-V embedded host only; Platform and Storage API direct normal edges; runtime evidence separately recorded"
r213_prior_document_sha256: "c7979138480ece160d1c5e60f9b5e620257d9559bb219b0019ecf20f90eafccf"
r221_integrated_host_review: {"join_document":"0e7976019eaedcbe13aae03413391f7f55d659f1852e22bfab7de78ca5b74487","k1_document":"e7496c2dc7ee06b5868a6336350b5806c648e14c9c05ac03dc02cc923995c48b","scope":"Prior body and both selected owner clauses preserved; reciprocal mixed host selection refused; local fixture evidence distinct from CI/production."}
---

# Rust contract: examples/embedded/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/embedded/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
No-network cold create and restart sample: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Qualified persistent profile reopens exact rows; explicit memory profile never claims durable state.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Show G1-V commit visible to a fresh reader but not a reader pinned before it. Label success volatile; recreate a clean instance without fabricating durable recovery. An unavailable persistent-provider mode is shown separately as unsupported.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Run two explicitly created memory instances under separately admitted handles. Commit id=3 in first at local nonzero frontier; second remains empty at genesis, even if process/discovery labels match. Close first with no durable outcome. A request for persistent capabilities to either refuses before a storage provider call, with no fallback.

## Paired interface R089 · V01

[Integration rule V01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#v01) · [Counterpart](../../../crates/samueldb-testkit/src/database.contract.md).

V01 observation half paired with testkit/database: I returns K=7 at frontier 1; J reports Missing at frontier 0. Pass an I snapshot handle to J and require scoped refusal with unchanged J pin count. Then open a local J reader and get positive Missing result, contrasting true authorized absence with denied inspection. Emit time-independent control order and no durable storage provider calls.

## Implementation acceptance R095-TESTS-26

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B26 setup: G1-V licensed by exact synthetic local profile only, instantiate E1 at genesis and commit k=9. Close before attempting reuse through E2 with same display label; E2 is fresh empty and stale E1 handle refuses. Report E1 CommittedVolatile, zero persistence/receipt and explicit unavailable D1 mode if requested. Dispose E1 pin before reclamation, not before any reader releases.

## End-to-end schedule R100-V01-1

[Implementation schedule V01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v01) · [Step 2](../../../tests/integration/resource_isolation.contract.md#end-to-end-schedule-r100-v01-2) · [Step 3](../../../tests/integration/database_lifecycle.contract.md#end-to-end-schedule-r100-v01-3). Documentary acceptance only; not executed.

V01 setup: local G1-V instance I holds an earlier authorized reader P at genesis, creates items at frontier 1, then prepares K=7 under one admitted writer. Choose deterministic synthetic charge units so proposed successor needs one unit more than current headroom while P owns retained capacity; do not rely on hardware allocator sizes. Record live owner/pin baseline and no network or durable-provider capability. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V01 store selected target and synthetic grant, runtime identity I and pin P acquisition/release checkpoints. Independent evidence expects same old root through one-unit-short refusal, then fresh successful CommittedVolatile only after exact drain. Missing hook or provider sentinels makes Incomplete; do not print Ready for D1C/WAL/network, and don't substitute documentary output for a run.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build after samueldb-core/src/database.rs exports explicit G1-V façade and samueldb-storage-memory/src/engine.rs supports scoped memory fixture; examples must use only those admitted public ports with the locked first-build target. Opening and local transaction trace use named LV fixture then validate no WAL/network/receipt before passing evidence to developer onboarding. Missing core or provider proof is unsupported/not wired; example must not contain private test hooks or persistent fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R100-V01-1: with P pinned, documented resource refusal before root switch is expected, not evidence of a broken volatile store. Reached frontier advance or durable/network access is Fail, while unobserved retained-headroom/drain control leaves Incomplete. Retain synthetic grant and scoped old/new state trace; rerun from newly opened G1-V fixture with same policy, never restart old state into the observed opposite result.

## Master clause reconciliation R120 M46-004

[Pinned master clause M46-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2906-L2906) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m46-004). Reviewed-partial; design only, runtime NotRun.

Register candidate SQLite embedded comparison only under matched explicit process-local semantics or separate labeled durability series. Preflight same exact seeded read/write workload, observed typed result/commit scope, headroom, process lifecycle and host setup. G1-V expected volatile commit and clean-instance absence cannot be compared as durable reopen with a persistent comparator; preserve admitted workload and reason any unmatched result was excluded from direct ranking.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The example is developer-facing evidence for narrow G1-V typed open, visible commit and fresh incarnation, not an additional privileged entry point. Missing qualified embedded provider or same-target measured outputs disables the executable demonstration or leaves reference output NotRun, without independently making an otherwise evidenced module verdict false. Show unsupported exact durable/network requests; do not print those as Ready.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use owned local scoped admission through samueldb-core/src/database.rs, not a hand-constructed memory-root handle, even when samueldb-storage-memory/src/engine.rs is selected. A fresh G1-V fixture can compare committed visible state; passing dormant optional config cannot enable another provider. Missing core/profile or pin evidence reports unavailable and no direct provider operation; example cannot manufacture a persisted receipt.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK15 visible demo packet: under explicitly qualified G1-V, create items then put one exact eligible row, open fresh reader and display typed value and CommittedVolatile identity. Attempt access through old instance token after close/new instance and show refusal, not durable restore. Record requested/effective capabilities, demo target, stable observed frontier and zero external network/persistence calls; illustrative text alone remains NotRun.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0D78C1C262BB59D75B1A-813FFB0E44 | 12 | requirement_group |
| REQ-0D78C1C262BB59D75B1A-6D2BA34116 | 17 | requirement_group |
| TEST-0D78C1C262BB59D75B1A-A2E94225D0 | 22 | evidence_group |
| TEST-0D78C1C262BB59D75B1A-4F0E64211D | 55 | evidence_group |
| TEST-0D78C1C262BB59D75B1A-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Public synthetic embedding example shows explicit G1-V volatile scope, typed create and staged read/write under admitted memory provider, then close and fresh reopen. Durable sample branch remains separately qualified; this example does not configure host keys, storage or listeners.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [database_builder.contract.md](../../../crates/samueldb-core/src/database_builder.contract.md) · [object.contract.md](../../../crates/samueldb-catalog/src/object.contract.md) · [schema.contract.md](../../../crates/samueldb-schema/src/schema.contract.md).

### Normative behaviour and paired verification

**REQ-0D78C1C262BB59D75B1A-R149-01.** MUST initialize only explicit volatile profile with injected approved provider and synthetic principal/grant, then show simple relation or KV creation and exact typed row. No hardcoded Vimbai consumer, persistent host state, SQL grammar or remote fallback.

**TEST-0D78C1C262BB59D75B1A-R149-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R149-01).** Create items(Integer key, nullable Decimal price) as its own create-only transaction; commit frontier 1/epoch 1. New writer inserts wide Integer 9007199254740993 and Decimal 12.30; commit frontier 2/epoch 1; public typed read returns exact key and normalized 12.3. Old reader still sees preserved snapshot.

**REQ-0D78C1C262BB59D75B1A-R149-02.** MUST report scope/profile refusals and distinguish close/reopen of volatile from actual durable restart. Example cannot claim data survives destruction of volatile incarnation, and later durable demonstration needs verified independent G2 proof.

**TEST-0D78C1C262BB59D75B1A-R149-02 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R149-02).** Try required durable request against volatile provider: explicit Unsupported, no implicit downgrade. Close first handle then explicitly open a fresh volatile instance, frontier/epoch 0, old row/handles not accessible. If durable demo is unavailable report unsupported rather than using volatile behaviour as persistence result.

### Applicability and open decisions

Example remains a consumer of Core/registry/catalog/schema/transaction authority; no new engine, schema owner or release authority.

**Open before D4:** Actual public API/manifest direct edge list, qualified build target and executable reference demo remain open.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### G1-V example cleanup order
The synthetic embedding example owns a sequential demonstration of the approved public adapter, not a database implementation or alternate grant. Use R149's create-only and data-only transactions; retain genesis/old snapshot while showing its prior view and use a newly admitted reader for the committed exact row. End each reader explicitly and settle its independent children before asking for Closed. If demonstrating active-child Close use the separate DrainIncomplete branch, stop all admissions and complete cleanup of that original incarnation before requesting its final Closed observation. Abort a separate unpublished writer only through the owner-proof-backed AbortedVolatile operation. A new explicit volatile instance is a separate genesis, never a reopen/restore of earlier data. The public example reports actual typed outcomes or refusal, not a scripted success; source, host target and runtime evidence remain NotRun.

Controlling design references: [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [lifecycle.contract.md](../../../crates/samueldb-core/src/lifecycle.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database_lifecycle.contract.md](../../../tests/integration/database_lifecycle.contract.md).

**REQ-0D78C1C262BB59D75B1A-R158-01.** The embedding example MUST close only after proved owner drain, or display DrainIncomplete and preserve the original fenced cleanup obligation.

**TEST-0D78C1C262BB59D75B1A-R158-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R158-01).** NotRun: run the example holding an old reader with a live independent child; observe DrainIncomplete at the chosen deadline, no new admission, then End and child drain followed by Closed. A freshly opened instance has genesis frontier and does not expose prior items.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Any eventual durable example must pass explicit D1C profile, retain requested mode and original root identity through open/recovery, and report the actual observed result from the approved owner API. Do not print persistent success from a volatile fixture or a golden byte check. No real provider use is requested here.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-0D78C1C262BB59D75B1A-R159-01.** MUST distinguish requested/selected profile and report durable readiness only for an independently qualified exact D1C run.

**TEST-0D78C1C262BB59D75B1A-R159-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R159-01).** Proposed NotRun: synthetic example receives a successful G1-V result and a blocked D1C provider result; output shows two distinct outcomes and never prints durable Ready.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Optional first ID1 synthetic embedding demonstration
Under the distinct selected mode3 design cell and qualified provider only, inject the documented private local root/fence through existing host assembly and public durable port; no direct private WAL writes or test fixture bypass. Create a fresh synthetic store and use authorized exact declaration path; observe qualified ObjectID2 reservation, inject a failed create in a distinct verification fixture, and demonstrate after verified restart that original scope remains unresolved or authorized original terminal only, with next eligible new create ID3. Keep unqualified physical provider branch explicit Unsupported/NotRun, no fallback to G1-V, no production data, no actual run. G1-V demo and five shared test names stay unchanged, separate feature invocations.

Controlling design references: [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [object_id.contract.md](../../../crates/samueldb-catalog/src/object_id.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-0D78C1C262BB59D75B1A-R160-01.** The example MUST use the exact approved mode3 injected public authority to observe identity non-reuse without direct storage mutation or implicit volatile fallback.

**TEST-0D78C1C262BB59D75B1A-R160-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R160-01).** NotRun: provision unqualified host then request mode3; refuse without opening root. Separately qualified synthetic host reserves ID2, fail create and verify original scoped result/recovered H2; subsequent distinct approved create receives ID3.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Proposed Q0-only branch opens synthetic G1-V using existing host path, seeds and commits typed relation with owner operations, begins a fresh admitted read, calls the native Query typed method and observes exactly one complete ordered result. Host owns explicit End and Close; query owns attempt/cursor cleanup. No SQL text, private storage fixture injection or file writes.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-query/src/lib.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-0D78C1C262BB59D75B1A-R164-01.** The Q0 example MUST exercise only the public typed host and Query owners, including one Read End after either result or refusal.

**TEST-0D78C1C262BB59D75B1A-R164-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R164-01).** NotRun: commit keys 256, -1, 2 in non-order then invoke Q0, confirm [-1,2,256], end via owner once; a budget-starved rerun produces no prefix.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

A separate Q0 example may compose the existing host-owned synthetic volatile Read admission and explicitly selected query feature; no build activation here and no direct Query dependency is granted merely by examples. Validate owner-approved graph before implementation. No durable provider or frontend.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-query/src/lib.contract.md).

**REQ-0D78C1C262BB59D75B1A-R165-01.** Example MUST handle construction/end of borrowed Read at host scope and demonstrate exhaustive result handling, not leak a private cursor or retry an unknown transfer.

**TEST-0D78C1C262BB59D75B1A-R165-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R165-01).** NotRun: Under qualified example cell, run old-snapshot read then End before publication and observe no result. On success host ends its own Read after receiving one complete batch; no SQL/SDL/index/durable component loaded.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

First example retains Core-hosted borrowed ReadTxn private handle and composes only the pre-registered Transaction extension against it. Pass the lifetime-bound Transaction-port wrapper into Query; never forward raw ReadToken, permit or forged witness. End Read at host after success/error and required drain. No storage/network/provider dispatch beyond independently selected existing volatile G1-V host.

Controlling design references: [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-0D78C1C262BB59D75B1A-R166-01.** Example MUST request Q0 opt-in before constructing assembly, use the exact bound adapter and demonstrate read/end ownership without mimicking owner proofs.

**TEST-0D78C1C262BB59D75B1A-R166-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R166-01).** NotRun: Host Q0 startup asks for wrong bound adapter or disabled feature; refuse before scan. Valid host opens original Read, executes one projection, ends once. Try using wrapper after borrowed Read lifetime: compile-negative.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Use existing embedded target and explicit Q0 opt-in only. Host fixture records independent expected binding and result, actual attempt/scan/transfer owner observations, and final user-visible outcome separately. Drive End or scope fence only through already admitted owner lifecycle route; ordinary caller cannot mutably end live borrowed Read out from under port. After releasing wrapper, host owns exactly one Read disposition; unresolved child drain stays with its original owner, not falsely closed or cleaned. No fresh read to repair unknown handoff.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [lib.contract.md](../../../crates/samueldb-query/src/lib.contract.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md).

**REQ-0D78C1C262BB59D75B1A-R167-01.** MUST keep ordinary host cleanup outside borrowed port and never equate a move/close request with observed successful delivery or drain.

**TEST-0D78C1C262BB59D75B1A-R167-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R167-01).** Proposed NotRun: normal host wrapper finishes and drops before End, observes one scoped result. Owner scope-loss schedule before finish yields no result and retained pending cleanup; a test cannot qualify by illegally calling mutable End from caller while borrowed port is alive.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. Leave existing Q0-only no-SQL branch unchanged. Only the separately admitted SQL0-Q0 host invocation may accept one bounded text statement and typed ordered arguments against the already authorized pinned descriptor/borrowed ReadTxn. Host selects request before dispatch, never creates Read from text, never reopens on syntax/bind/unsupported refusal, and owns one End outside borrowed frontend wrapper. Compare independently expected typed ordered result and refusal phase; host reports actual observed outcome, not ready merely on successful parse. No SQL0 wide/SDL, protected/durable, W1 or server behavior.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-0D78C1C262BB59D75B1A-R168-01.** MUST keep SQL0-Q0 host demonstration distinct from native Q0 and prohibit read acquisition or replacement caused by parse/bind/refusal.

**TEST-0D78C1C262BB59D75B1A-R168-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R168-01).** Proposed NotRun: existing no-SQL Q0 host rejects textual request, separate candidate binds supported text to original checked Read, and unsupported suffix fails atomically with no secondary Read; wrapper ends before host disposes original ownership.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Prospective separately opted-in SDL-Q0 only over the existing qualified volatile Q0 borrowed Read. Preserve older SDL-0, SQL0-Q0, native Q0 and all published vectors, authority, graphs and byte formats; no implementation or runtime evidence. Use separate explicitly requested SDL-Q0 host only if actual selected target/feature compilation independently admitted. Keep native Q0 and separate SQL0-Q0 branches unchanged; do not attempt SDL fallback after a SQL failure. The host supplies one existing preauthorized pinned descriptor and borrowed ReadTxn, explicit exact edition and separate case-sensitive named typed declarations. Parser cannot open/reacquire Read or observe absent foreign names; only actual Q0 final owner result can be returned, and host Ends its original Read after the wrapper is dropped subject to actual owner drain. No state changes, writer promotion, durable/server or other language mode inferred.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [110-sdl-reference-cases.md](../../../docs/implementation/110-sdl-reference-cases.md) · [sdl_conformance.contract.md](../../../tests/integration/sdl_conformance.contract.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-0D78C1C262BB59D75B1A-R169-01.** MUST demonstrate explicit SDL-Q0 opt-in and exactly original borrow/ownership, distinct from native/SQL and from parser success.

**TEST-0D78C1C262BB59D75B1A-R169-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R169-01).** Proposed NotRun: disabled or wrong-language host intent refuses before dispatch, then eligible named-parameter SDL candidate returns exact independently expected scoped rows. Repeat with ORDER suffix and observe no Query attempt or fallback, host retains its original read disposition.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. Only a separately admitted sqlj1-local host invocation may provide one preauthorized borrowed Read scope and two exact allowed local roles. Do not issue new read on text, missing role or each right iteration; no fallback from a rejected join to SQL0-Q0 or SDL-Q0 or durable mode. Host compares independently expected result with actual Q0-derived owner transfer of one complete joined batch after both role obligations drain. End borrowed Read once after wrapper release and known obligations; a pending drain is not successful close.

Controlling design references: [104-sqlj1-goldens-and-qualification.md](../../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-0D78C1C262BB59D75B1A-R170-01.** MUST demonstrate dual role custody scoped to one borrowed parent and no other profile/Read or partial result upon refusal.

**TEST-0D78C1C262BB59D75B1A-R170-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R170-01).** Proposed NotRun: original host with only one relation capability rejects join before opening either scan; explicit valid join host returns LJ01 or self-join control. Forced unconfirmed right drain withholds batch and retains actual owner cleanup.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Use existing host demonstration only if separately admitted; seed exact synthetic rows via existing public typed host, borrow its original authorized Read and pass only typed reducer list. No TEXT syntax and no new Read on refusal or challenge; aggregate cannot End caller Read. Report exact scoped one-row result with ordinal reducer descriptors only after owner-confirmed completion, drain and funded transfer; no handler recomputes mathematical or authorization proof. Host ends original Read after wrapper and outstanding obligations, not merely after observer timeout.

Controlling design references: [fixtures.contract.md](../../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../../crates/samueldb-query/src/execution/aggregation.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-0D78C1C262BB59D75B1A-R171-01.** MUST keep typed aggregate host branch distinct and observe exact ordered output or no result through existing owner gate.

**TEST-0D78C1C262BB59D75B1A-R171-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R171-01).** Proposed NotRun: host runs exact AGG-R1 with two recorded SUM result slots and commits no write through aggregate; repeat with late source failure or pending Close and prove no output and no replacement Read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Only if separately selected, use same existing host to admit one original Read and authorized group field, request typed single nullable Integer key and exact reducer list, observe whole exact signed/NULL-last groups after current owner qualification. Host neither sorts/rebalances input, restarts Read nor fills zero/default rows on error. Prior agg0-global demonstration remains separately selected and unchanged. Host Ends original Read after wrapper/owner obligations; rejected or pending drain not presumed complete.

Controlling design references: [fixtures.contract.md](../../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../../crates/samueldb-query/src/execution/aggregation.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-0D78C1C262BB59D75B1A-R172-01.** MUST report complete grouped results with original scope and ordered reducer occurrences only when actual transferred, without activating grouping from agg0-global.

**TEST-0D78C1C262BB59D75B1A-R172-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R172-01).** Proposed NotRun: native global host refuses grouped request, independently opted-in example reports G0-EXACT payload; missing last/drain run gives no groups rather than false authorized empty.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

For this future synthetic candidate use the same existing admitted volatile host and borrowed read; provide independent original typed fixture, grant and explicit cell. Invoke only typed facade; no new command, parser or user input. Ordinary example behavior unchanged; fixture outputs require actual Core transfer and independent complete proof. Reject absent profile before setup and keep actual execution NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-query/src/lib.contract.md) · [capability.contract.md](../../../crates/samueldb-core/src/capability.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-0D78C1C262BB59D75B1A-R189-01.** The proposed embedded host MUST preserve isolation of typed ordered fixtures from ordinary examples or other profile dispatch.

**TEST-0D78C1C262BB59D75B1A-R189-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R189-01).** O-30: baseline example receives no ordered selector and retains normal behavior; separately selected authorized fixture uses only the qualified local read.


## Revision 193 — Remaining source-companion contract reconciliation

Choose the profile before opening and make the example report close/reopen outcomes separately from durability. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F01.md](../../../docs/implementation/features/F01.md) · [F03.md](../../../docs/implementation/features/F03.md) · [F20.md](../../../docs/implementation/features/F20.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [database.contract.md](../../../crates/samueldb-testkit/src/database.contract.md).

**REQ-0D78C1C262BB59D75B1A-R193-01.** The example MUST distinguish a fresh volatile instance from opening the same durable instance.

**TEST-0D78C1C262BB59D75B1A-R193-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R193-01).** Write row 7, close, reopen with separately selected qualified persistent profile: row 7 and same identity expected. Under explicitly volatile profile a fresh instance does not claim preservation. Check profile and identity evidence independently of printed row. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Existing host candidate is design scoped; actual qualified embedded target and persistence provider not run..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Implement only the existing independently admitted local volatile host factory composition as first-credit branch: public Core Open/Begin/Execute/Commit/Close, transaction-owned volatile EnginePort and injected storage-memory provider selected by current Registry. Exclude test fixture dev edges from binary. The fixture has one Relation items, Integer PK and nullable Decimal price, one synthetic write and separately captured read; no query SQL, durable format, or optional host starts are implied by this branch. Earlier approved independent host branches remain intact; new SDL-K1 work is intentionally not in this amendment. Existing binary graph in the root and owner manifest is unchanged. Select only its exact named design profile with defaults off; normal target has no testkit/encoding dev-only reachability (the archive host also receives no direct digest implementation). No actual Cargo, toolchain, source or execution evidence is asserted.

Separate candidate SDL-K1-local host branch: only select the matching explicit host cell; capture a live original G1-V borrowed Read and the owner-issued authorized immutable KV descriptor before the request, supply exact edition and inert typed parameter under one admitted grant, then route the complete SDL-K1 neutral lookup through the existing semantic binder and Core/Transaction private point extension. No host parse fallback, fresh snapshot, alternative object, public Get before qualification, scan or write. Render only the single transferred exact Found(non-null Value and authorized visible version) or verified NotFound result; failure, unknown cleanup and cancellation are separate. End the original Read after returned borrows release and owner drain, no false successful Close. This does not change the previously approved G1-V branch.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](../../../crates/samueldb-storage-memory/src/engine.contract.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md).

**REQ-0D78C1C262BB59D75B1A-R194-01.** The selected embedded binary MUST make explicit volatile mode and current live instance part of the result, with no claimed durability or runtime testkit import. Separately selected K1 branch MUST preserve the original Read and private point owner, never expose interim Get or scan result.

**TEST-0D78C1C262BB59D75B1A-R194-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R194-01).** NotRun: LV1 durable-only request must refuse before provider opening; select G1-V separately, create items then insert (9007199254740993,12.30), read own exact row and normalize price to 12.3 under typed descriptor. Independently expect F/E after create 1/1 and after insert 2/1; reopen a fresh volatile instance, expect empty catalog and F0, old handle rejected. Verify real scoped owner receipts, no WAL/native provider/testkit call, and retirement accounting. K1 host candidate (NotRun): freeze original ratios namespace and K=1/3, publish newer 2/3 via a separately completed writer, execute authorized old-reader lookup under matching selector, obtain exact 1/3; wrong selected mode refuses before parser/provider and original End handled once. No broad combined profile.

**Design handoff disposition:** D4 scoped documentary handoff for inherited G1-V host only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Other durable and optional host branches must retain their independently selected profile-specific contracts; no wider runtime or backend selection. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion examples/embedded/src/main.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): SDL-K1-local; G1-V host. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md).

**REQ-0D78C1C262BB59D75B1A-R195-01.** Preserve the approved role boundary for SDL-K1-local; G1-V host; do not use its documented handoff to widen the component or assert execution.

**TEST-0D78C1C262BB59D75B1A-R195-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R195-01).** RV195-APPROVAL-main.contract.md: verify this exact role against Rev194 scope membership SDL-K1-local; G1-V host; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.

## Revision 213 — Owner-approved embedded host edge clarification

The owner's two-edge clarification authorizes this existing G1-V host to import Platform and Storage API directly, alongside the prior 11 normal host dependencies. Use Platform `VolatileHost::qualify` with exact reviewed synthetic local descriptor and `memory_provider()`; inject Storage API `BoundG1vEncoder::new` to the actual Transaction adapter over actual MemoryStore. No hidden provider, fake EnginePort, transitive import, Testkit runtime role or optional feature/command. Root Registry, synthetic clock/capacities and resource grants are explicitly local fixture inputs, not production trust qualification. Use existing Core public Open/Begin/Write/Read/Commit/End/Close and exact same root metadata projection for inert typed relation input layout; actual catalog and Security owners independently validate it.

The implemented selected synthetic branch creates items at F1/E1, stages and reads 9007199254740993 with Decimal(1230,-2) normalized to coefficient 123, exponent -1, confirms prior reader absence, actual CommittedVolatile F2/E1 and fresh reader result, ends exact owners and closes. A separately created same-label Registry/MemoryStore incarnation is empty F0/E0 and does not share authority. Required durability/network capability requests must refuse before lease acquisition with unchanged registry counts; no fallback or historical receipt. Fixed synthetic console output occurs only after both retirements; no arbitrary user payload/input, filesystem/network or persistent provider. Unknown program arguments refuse before setup. No qualified host clock or broader LV5/N10/hosted evidence is implied. All future independently selected advanced host branches remain design-only.

**REQ-0D78C1C262BB59D75B1A-R213-01.** MUST enforce the exact reviewed host-only direct-edge/feature/target boundary and preserve all earlier independent designs.

**TEST-0D78C1C262BB59D75B1A-R213-01 (separate local evidence; documentary NotRun).** Run exact selected binary with no args; compare actual typed observations (wide limbs, Decimal canonical value, old/new visibility and exact commit frontier/epoch, closed registry owners and distinct fresh identity) before fixed bounded output. Unsupported required durability/network leave lease counters unchanged. Repeat unexpected argument (nonzero, no stdout) and omitted feature (Cargo target unavailable). Actual execution evidence belongs to the separate local register; no hosted/release/durable Pass inferred.


## Revision 216 — approved static local Q0 owner integration candidate

Host assembles concrete Memory provider with original borrowed synthetic Resource clock, reviewed native Registry binding, immutable Security field policy and Transaction-owned Q0Adapter wrapping the fixed Query Q0ReferenceExecutor. The explicitly selected q0-reference branch requests TypedQuery as required before open, never silently chooses baseline. Static Q0 review carries separate fixed synthetic descriptor/artifact/executor/provider-clock labels, not production evidence. No callback selected by caller, raw page, private read token or alternate owner gate. Existing G1-V branch and unsupported durability/network refusal remain unchanged. The demonstration creates Relation, commits actual exact wide Integer key and Decimal 12.3, proves old reader and new reader separation, queries explicit projected price with exact Integer predicate over original pinned Read, emits only fixed checked completion text after both independent owners close. No semantic maximum, platform-clock qualification, persistence, external I/O beyond fixed console output or production deployment.

**REQ-0D78C1C262BB59D75B1A-R216-01.** MUST Use immutable statically reviewed Q0 composition and one complete result per request without weakening existing host scope.

**TEST-0D78C1C262BB59D75B1A-R216-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R216-01).** Run actual embedded selected cells and verify exact old/new pinned observations; wider runtime status stays NotRun.

**Independent local execution evidence (Pass, scoped to actual named checks only):** Actual local embedded binary compiled and ran in both selected G1-V and explicit q0-reference. Actual Q0 old reader produced complete empty result, later pinned reader exactly one projected normalized Decimal value 12.3. The contract does not equate this success with proof of authentication, general timing noninterference, or production static review; those are outside local fixture evidence.


## Revision 218 — local SQL0-Q0 implementation candidate

Under explicit sql0-q0, the existing single embedded executable checks textual projection against its own original old and fresh borrowed reads of the synthetic items relation, separately selected using exact name and expected stable ID. SQL syntax earns no authority, cannot create or reopen a transaction, and shares the existing Q0 result gate. The embedded fixture verifies empty old pin, exact normalized decimal 12.3 from fresh pin, and LIMIT-0 refusal before dispatch. Original host-owned End and close remain unchanged. No user-input mode, durable/server/network or other language activation.

**REQ-0D78C1C262BB59D75B1A-R218-01.** MUST preserve the exact R168 local bridge and original independent header scope.

**TEST-0D78C1C262BB59D75B1A-R218-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R218-01).** Run the existing embedded executable under its explicit sql0-q0 feature. Require verified fixed output only after both original host-owned closes, with old pinned result empty, qualified fresh projection decimal 12.3 and LIMIT 0 refused. Check prior modes separately.

**Independent local evidence (Pass, exact named execution only):** actual locked offline explicit SQL0-Q0 embedded binary emitted fixed checked output `synthetic SQL0-Q0: exact projected decimal=12.3; old pinned result empty; LIMIT refused` after existing verified G1-V/Q0 outputs and original two owner closes. No user data/network or remote result and no durable support. Earlier modes and hosted qualification remain independently scoped.


## Revision 219 — Owner-approved SDL0 integration

**REQ-0D78C1C262BB59D75B1A-R219-01.** The selected synthetic SDL text route retains the parsed source and charged frontend until lower/Query execution finishes; the neutral caller data is inert, not origin or permission proof. It preserves original selected relation, exact single pinned Q0 execution, old empty result, current exact Decimal projection and valid LIMIT refusal without scan.

**TEST-0D78C1C262BB59D75B1A-R219-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R219-01).** Run native selected embedded main and check fixed verified output; compare independently selected ordinary and SQL main.

Existing broad maturity and historical evidence remain unchanged.


## Revision 219 — approved exact typed global aggregate local candidate

Under explicit agg0-global the fixed synthetic example assembles the distinct reviewed Aggregate adapter, using aggregate row/disclosure facts and operand permission on the primary Integer field, without normal projection disclosure. Existing typed source creation and one original Read per snapshot remain host-owned. Check old empty snapshot one positional row [0, typed Null, 0, typed Null]; current single-row exact integer [1, 9007199254740993, 1, 9007199254740993] with ordinal nonnullable COUNT and nullable SUM descriptors. Checked receiver disposal and original read/close order are retained. No SQL/SDL/join/grouped/parallel/spill/durable activation and no runtime user input.

**REQ-0D78C1C262BB59D75B1A-R219-AGG-01.** MUST preserve original independently approved owner boundaries and establish exact local R171 behavior only.

**TEST-0D78C1C262BB59D75B1A-R219-AGG-01 (NotRun; verifies REQ-0D78C1C262BB59D75B1A-R219-AGG-01).** Run existing embedded binary under explicit agg0-global and require only fixed verified output after both original owner closes. Check exact typed empty and fresh aggregate descriptors and wide sums; prior G1-V/Q0/SQL host cells independently selected.

**Local observed evidence (Pass, exact selected execution):** locked offline native run under agg0-global emitted fixed `synthetic AGG0: empty [0,NULL,0,NULL]; current [1,9007199254740993,1,9007199254740993]; complete owner result` after both original owners closed. Actual separately registered aggregate-only typed rights and checked receiver release; no ordinary row projection or textual language selected. Other modes and hosted CI remain separate.


## Revision 220 — Separate native GROUP candidate

**REQ-0D78C1C262BB59D75B1A-R220-GROUP-01.** Group mode retains the original checked synthetic host and adds only its local nullable Integer bucket declaration. Phase-specific original result checks cover zero-group schema and Null-key count with exact wide Integer sum; all output after original close.

**TEST-0D78C1C262BB59D75B1A-R220-GROUP-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-0D78C1C262BB59D75B1A-R220-GROUP-01).** Actual selected embedded binary passed fixed GROUP0 line after verified original two closes.

Prior design and broad maturity remain unchanged.


## Revision 220 — Separate native ORDER candidate

**REQ-0D78C1C262BB59D75B1A-R220-ORDER-01.** ORDER1 mode uses the original selected immutable read and separately admitted rank field, projection only, fixed per-attempt staging and output grant. Existing two pinned reads verify empty old result and exact fresh normalized Decimal without hidden rank key and only print after both owner closes.

**TEST-0D78C1C262BB59D75B1A-R220-ORDER-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-0D78C1C262BB59D75B1A-R220-ORDER-01).** Actual selected embedded main emitted fixed scoped ORDER1 verified result.

Prior design and broad maturity remain unchanged.


## Revision 221 — actual local SQL-J1 selected host

**REQ-0D78C1C262BB59D75B1A-R221-01.** The selected synthetic host MUST bind only the matching ReviewedQ0JoinStaticRecord to the matching static Q0JoinAdapter and exact SqlJ1ReferenceExecutor, never fallback to projection Q0; role-specific independently granted rights, original read, statically parsed same-instance self join and checked output envelope disposal. Fixture caps are explicit resource bounds, not semantic limits. Both owner retirements and old-pin emptiness preserve the exact verified G1-V demonstration; all profile selection is build-time.

**TEST-0D78C1C262BB59D75B1A-R221-01 (Pass; verifies REQ-0D78C1C262BB59D75B1A-R221-01; scoped synthetic local runtime only).** Local actual embedded demo printed same-cut two-role self join, old pin empty and exactly 12.3 decimal projections after all original owner retirement checks; no live host, durability or production provider qualification. Historical broader statuses remain unchanged.

## R221-K1 exact selected host

**REQ-0D78C1C262BB59D75B1A-R221-K1-01.** Exact SDL-K1 synthetic host independently selects K1 registration, obtains owner-qualified original Read, creates typed KV Text→Rational, commits 1/3, checks old pinned absence and new Found with exact key/value/version, explicitly disposes privately charged point and parser and closes original owner before successful fixed output. No runtime selector, alternate provider, scan or public intermediate Get. Caller ID is an inert expectation; no raw name fallback.

**TEST-0D78C1C262BB59D75B1A-R221-K1-01 (NotRun for full acceptance).** Selected local execution and existing regressions recorded independently, no broader qualification or hosted CI claimed.


### Joint Rev221 host integration

SQL-J1 and SDL-K1 are independently selected synthetic profiles. The existing embedded manifest and main explicitly reject mixing any two optional profiles, including this pair; neither profile activates the other. The existing isolation and SDL conformance targets exercise their respective actual owner paths without adding a new target. Prior fixture semantics and separate hosted or production qualification gates remain intact.
