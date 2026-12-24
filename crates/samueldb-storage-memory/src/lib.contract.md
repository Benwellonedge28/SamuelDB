---
document_id: "SDB-DOC-39C03278EEB67C11EAB8"
title: "Rust contract: crates/samueldb-storage-memory/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 214
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-memory/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-memory/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-memory/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-memory.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-39C03278EEB67C11EAB8-813FFB0E44","REQ-39C03278EEB67C11EAB8-6D2BA34116","REQ-39C03278EEB67C11EAB8-R150-01","REQ-39C03278EEB67C11EAB8-R150-02","REQ-39C03278EEB67C11EAB8-R214-01"]
test_ids: ["TEST-39C03278EEB67C11EAB8-A2E94225D0","TEST-39C03278EEB67C11EAB8-E3641F06A0","TEST-39C03278EEB67C11EAB8-765BC025D7","TEST-39C03278EEB67C11EAB8-R150-01","TEST-39C03278EEB67C11EAB8-R150-02","TEST-39C03278EEB67C11EAB8-R214-01"]
referenced_requirement_ids: ["F03"]
prior_document_sha256: "d4dbe3ad061a2aeab11f26475e5b3018540759b6eca424f1a0688025f4c717b8"
source_revision: "Rev145"
coverage_status: "R157 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "829e81e5f6a82f8af14d2b49bbef00c10330e8182c92ceb4d412f6551e9c59e3"
paired_requirement_tests: [{"requirement":"REQ-39C03278EEB67C11EAB8-R150-01","test":"TEST-39C03278EEB67C11EAB8-R150-01","status":"NotRun"},{"requirement":"REQ-39C03278EEB67C11EAB8-R150-02","test":"TEST-39C03278EEB67C11EAB8-R150-02","status":"NotRun"},{"requirement":"REQ-39C03278EEB67C11EAB8-R214-01","test":"TEST-39C03278EEB67C11EAB8-R214-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-memory/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-memory/src/lib.rs` · **Owner:** [storage-memory authority](../../../docs/implementation/crates/storage-memory.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-memory boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-memory; bind declared sibling modules (engine, snapshot, store), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Memory backing lease and physical identity (R078)

Export volatile capability only for this memory provider; deny mapped/persistent-memory claims unless separately enabled and proven for the exact target dependency closure. Do not add unsafe or offload-specific bypasses to meet performance objectives.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Volatile provider façade exports only G1-V eligible memory ownership and counted snapshot seams. Check explicit profile request before stage/open; never alias in-memory publish evidence into durable ProviderBarrier. Drain accepted readers before releasing root storage. Fixture caller asking for recoverable persistent store with volatile provider receives explicit unsupported and no newly opened substitute instance.

## Paired interface R093 · P01

[Integration rule P01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p01) · [Counterpart](../../../crates/samueldb-storage-memory/src/engine.contract.md).

P01 consumer boundary for storage-memory/src/engine: expose MemoryStore, GenerationMap and SnapshotBlob as volatile-only handles scoped to the admitted store instance. Check profile and role before obtaining owner handle, then require counted borrows for reads; no public conversion from memory success to durable barrier or writable standby. Rejected open unwinds any acquired candidate grant. Fixture explicitly requested G1-V opens and lends a same-instance reader, while an equivalent durable request is unsupported before store creation.

## Implementation acceptance R097-STORAGE-19

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VOLATILE-PROOF-NONCONVERSION: pass legitimate in-memory snapshot and root generation through exported types, then request durable ProviderBarrier or open with native writable intent. No conversion or silent switch; reject before side effect while keeping existing volatile handle valid for qualified read. A completed volatile drain returns borrowed charges once, even when attempted illegal conversions were refused.

## End-to-end schedule R101-S04-2

[Implementation schedule S04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s04) · [Step 1](../../../crates/samueldb-storage-api/src/lib.contract.md#end-to-end-schedule-r101-s04-1) · [Step 3](../../../crates/samueldb-storage-lsm/src/lib.contract.md#end-to-end-schedule-r101-s04-3). Documentary acceptance only; not executed.

S04 negative-provider boundary, phase 2: present matching volatile API surface with valid MemoryStore/GenerationMap snapshots but no durable ProviderBarrier. Explicit G1-V controls may read/count/release exact snapshot, durable request fails rather than mapping volatile completion to durable evidence. If caller abandons candidate, drain its borrowed memory before refund; never treat same-name restart as restoring snapshot.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: G1-V public provider target verifies that volatile completion, counted snapshot and new memory instance are usable under explicit volatile profile only. Independent control requests durable ProviderBarrier then restarts same named store. Unsupported durable request has no side effects; old token cannot recover pre-restart state. Any synthetic durable receipt or cross-incarnation reference blocks; successful old child read drains its own charges once.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose immutable GenerationMap/SnapshotBlob/MemoryStore vocabulary after active volatile instance ownership and checked resource grant are available, with only expressly selected G1-V port readiness. Snapshot borrow and release are counted separately from private stage lifetime. Absent durable provider must not route here silently; no persistent barrier, buffer remapping workaround or proof creation from successful volatile publication.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: explicit qualified volatile instance may expose supported immutable snapshot operations; asking durability or restart persistence fails before effect even when memory capacity ample. Close only owned staging/borrows after they drain, and never convert SnapshotBlob into durable barrier or G1-V result into synthetic D1C evidence. Choosing another admitted mode requires explicit negotiation, not facade retry.

## Master clause reconciliation R120 M39-086

[Pinned master clause M39-086](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2573-L2573) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-086). Reviewed-partial; design only, runtime NotRun.

Scope the first in-memory storage surface to explicit volatile operation and counted generation ownership, with supported safe handles only. A successful read-after-publish test while memory stays warm does not count as restart persistence; a separate restart control must reject old volatile token and separately unsupported durable admission. Preserve common port shape without exposing a synthetic barrier or fallback to this mode without explicit authorization.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: G1-V planned memory façade supports explicitly scoped volatile reads and operations only after eligible instance/resource ownership. Durable request and stale token cannot be translated to native guarantee or implicitly re-open same-name store. Keep unsupported path disabled before effect; requalify fresh named volatile instance or separately authorized durable profile, never infer persistence from surviving in-process bytes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: G1-V public memory provider implements approved storage-api with core/resource/error ownership, not WAL/checkpoint/native or host persistence. Snapshot/root facts represent volatile lifetime only; no durability conversion routine. If requested profile needs nonexistent persistent barrier, refuse at admission rather than manufacture definite success or re-route durable caller.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet VOLATILE-NO-BARRIER, NotRun: public G1-V control returns valid scoped counted snapshot and normal volatile status; deliberately request durable StoragePort proof with identical logical inputs. Independently expect unsupported before storage creation on that request, not a reskinned volatile receipt. Reviewer retains scope flags and dependency closure with zero WAL/filesystem effects and expiry handling for old instance references.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-39C03278EEB67C11EAB8-813FFB0E44 | 12 | requirement_group |
| REQ-39C03278EEB67C11EAB8-6D2BA34116 | 17 | requirement_group |
| TEST-39C03278EEB67C11EAB8-A2E94225D0 | 22 | evidence_group |
| TEST-39C03278EEB67C11EAB8-E3641F06A0 | 55 | evidence_group |
| TEST-39C03278EEB67C11EAB8-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Library root binds engine, store and snapshot modules; exposes only reviewed MemoryStore, GenerationMap, SnapshotBlob semantic façades through qualified admitted volatile port. Direct candidate internal dependency ceiling storage-api/core/resource/error. Constructors and writable backing/root mutation remain guarded and private.

Controlling and related design paths: [storage-memory.md](../../../docs/implementation/crates/storage-memory.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [engine.contract.md](engine.contract.md) · [store.contract.md](store.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired verification

**REQ-39C03278EEB67C11EAB8-R150-01.** MUST expose only explicitly reviewed façade handles and qualified G1-V operations; mere import/compile/create of a descriptor cannot allocate store, register instance, start worker, publish data, authorize read or advertise durability. No wildcard re-export of private mutable buffers, constructors, pin validators or durable ProviderBarrier conversion; unsupported required mode returns typed refusal rather than fallback.

**TEST-39C03278EEB67C11EAB8-R150-01 (NotRun; verifies REQ-39C03278EEB67C11EAB8-R150-01).** Compile minimal supported target when sources exist and inspect public surface/normal+dev+build closure. Negative fixture attempts public raw root mutation, forged snapshot from offset and conversion of volatile install evidence to durable barrier: inaccessible/refused. Positive qualified local volatile open via injected port permits counted snapshot. Import-only test instrumentation shows zero opens/reservations, no hidden I/O.

**REQ-39C03278EEB67C11EAB8-R150-02.** MUST preserve distinct lifecycle transitions in exported composition: profile and scope checked before acquisition, immutable generation and snapshot borrow tied to exact counted instance, failed admission/close drain guarded by owner. Re-export only type-safe owned handoffs, never the concrete native-provider, transaction, catalog, platform or extension authority through a helper or convenience feature.

**TEST-39C03278EEB67C11EAB8-R150-02 (NotRun; verifies REQ-39C03278EEB67C11EAB8-R150-02).** With accepted same-instance read on A, request same-label durable store, unrelated token and unqualified extra feature via façade. Each independently refuses before new allocation/borrow, no native provider invocation. Close A with held child and verify return of root backing waits for child drain; second old close cannot refund current unrelated instance B. Inspect actual activated graph for absence of unauthorized implementation edges.

### Applicability and open decisions

The lib declaration does not determine runtime profile acceptance or commit semantics; it only binds approved interfaces. No direct storage-native, WAL, transaction, platform or alternate provider dependency or native ABI workaround.

**Open before D4:** Exact public Rust export set, visibility, feature selectors and all selected compile target/host units need activation record and P-SAFE review. Runtime façade checks remain NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `engine.rs`, `lib.rs`, `snapshot.rs`, `store.rs`. There are no other existing planned source companions in this crate to select. All four planned files for volatile provider only: engine plus immutable snapshot and store owning atomic root swap. No WAL, persistent media or external provider calls. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [storage-memory.md](../../../docs/implementation/crates/storage-memory.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](engine.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [store.contract.md](store.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 214 — original writer LV5 cancellation and synthetic observation

### Synthetic LV5 observer boundary
The selected G1-V owner exports `SyntheticPublicationObserver` and inert `PublicationWitness` only through its explicit host-selected synthetic Memory constructor. Ordinary Memory construction remains unchanged. Witnesses expose only actual reached prepared/installed writer-child/root coordinates/stamp observations through the one-shot bounded latches, not a root-access token, policy, public data API, wire ABI or persistence. No external phase hook or provider dependency is selected.

**REQ-39C03278EEB67C11EAB8-R214-01.** The synthetic observer MUST be opt-in host-owned, exactly bound to one provider and preserve no-observer ordinary operation; it MUST NOT qualify an internal pause as durability or public data authority.

**TEST-39C03278EEB67C11EAB8-R214-01.** Verify default and explicit observer constructors and actual LV5 before/after evidence under the real owner; separate latch plumbing controls cannot substitute for publication evidence. See verified-file register for executed subset.
