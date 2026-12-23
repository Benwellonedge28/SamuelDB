---
document_id: "SDB-DOC-A62829745A06017DCCD1"
title: "Rust contract: crates/samueldb-storage-api/src/instance.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/instance.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/instance.contract.md"
implementation_path: "crates/samueldb-storage-api/src/instance.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A62829745A06017DCCD1-813FFB0E44","REQ-A62829745A06017DCCD1-6D2BA34116","REQ-A62829745A06017DCCD1-R150-01","REQ-A62829745A06017DCCD1-R150-02","REQ-A62829745A06017DCCD1-R159-01","REQ-A62829745A06017DCCD1-R160-01","REQ-A62829745A06017DCCD1-R162-01","REQ-A62829745A06017DCCD1-R163-01","REQ-A62829745A06017DCCD1-R223-01","REQ-A62829745A06017DCCD1-R224-01"]
test_ids: ["TEST-A62829745A06017DCCD1-A2E94225D0","TEST-A62829745A06017DCCD1-FEAEA5B23F","TEST-A62829745A06017DCCD1-765BC025D7","TEST-A62829745A06017DCCD1-R150-01","TEST-A62829745A06017DCCD1-R150-02","TEST-A62829745A06017DCCD1-R159-01","TEST-A62829745A06017DCCD1-R160-01","TEST-A62829745A06017DCCD1-R162-01","TEST-A62829745A06017DCCD1-R163-01","TEST-A62829745A06017DCCD1-R223-01","TEST-A62829745A06017DCCD1-R224-01"]
referenced_requirement_ids: ["F03","F09","F49","F79"]
prior_document_sha256: "92356d05ed0a1b2b04b32d9e7831dac978e70f1061ae1fa4cc38e43a1d19fb62"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "714dcab2e8df1fdac808efb7b0179d199617f1030e13ead7b3c974eda0468013"
paired_requirement_tests: [{"requirement":"REQ-A62829745A06017DCCD1-R150-01","test":"TEST-A62829745A06017DCCD1-R150-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R150-02","test":"TEST-A62829745A06017DCCD1-R150-02","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R159-01","test":"TEST-A62829745A06017DCCD1-R159-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R160-01","test":"TEST-A62829745A06017DCCD1-R160-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R162-01","test":"TEST-A62829745A06017DCCD1-R162-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R163-01","test":"TEST-A62829745A06017DCCD1-R163-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R223-01","test":"TEST-A62829745A06017DCCD1-R223-01","status":"NotRun"},{"requirement":"REQ-A62829745A06017DCCD1-R224-01","test":"TEST-A62829745A06017DCCD1-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/instance.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/instance.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped host/store generation and lifecycle evidence → typed service instance reference

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep runtime instance identity separate from persisted store ID and writer epoch; retire with fence

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleInstance or Unsupported when host identity cannot qualify

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Restart with new writer generation cannot reuse stale authority
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Bind provider, store lineage and opening incarnation. Retirement fences new admission but keeps eligible old pins until release. Reject delayed old-instance operations even if host, path and stored generation happen to match.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Instance registration binds provider instance, store lineage, role and grant; publish a reference only after validating all four. On close first fence future uses under that incarnation, then drain admitted owner-bound handles before releasing their reference charge. Fixture reopening with same provider name and store ID but a new runtime incarnation rejects the prior callback without releasing replacement instance capacity.

## Paired interface R091 · H07

[Integration rule H07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h07) · [Counterpart](../../../crates/samueldb-storage-memory/src/engine.contract.md).

H07 producer to storage-memory/src/engine: provide owner-registered instance incarnation/fence for explicit volatile mode while keeping runtime identity separate from persisted store identity. Retirement closes fresh admission before outstanding borrows drain. Fixture re-open under same name and same store identifier has a different instance; a delayed old callback cannot attach a new lease or free replacement charge.

## Implementation acceptance R095-STORAGE-05

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate INSTANCE-RETIREMENT: start a qualified child read, fence future admission, then issue an old callback after close and a new generation opens. Old callback may drain only its owned old work; it cannot access replacement or release its capacity. Confirm old pins drop once final original operation drains. Same store reference across opens is not proof of runtime instance equality.

## End-to-end schedule R101-S03-2

[Implementation schedule S03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s03) · [Step 1](../../../crates/samueldb-storage-api/src/config.contract.md#end-to-end-schedule-r101-s03-1) · [Step 3](../../../crates/samueldb-storage-api/src/iterator.contract.md#end-to-end-schedule-r101-s03-3). Documentary acceptance only; not executed.

S03 instance binding, phase 2: compare approved configuration G and instance authority before handing a new counted root dependency to reader. Positive control operation already admitted under G remains pinned; fault late callback after replacement or failed reacquisition cannot get new scope by spelling or generation equality alone. Drain exactly old owned borrowers and never refund a successor lease's capacity.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: at scoped provider lifecycle target record exact incarnation, child-borrow count and charged bytes per owner while old instance closes with one operation outstanding and a new same-name instance opens. Independently scripted final callback belongs only to old generation. Displacing new state, opening old fresh work, or crediting the new reservation blocks signoff. Control old borrower drains and releases original owner once.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: derive runtime instance evidence from the qualified port, core scoped identity and existing resource owners before exposing any operation handle. Keep provider incarnation distinct from persisted store. Bind accepted children and fence before retirement, then give composing callers only countable scoped reference. Native storage, replay readiness and transaction decisions are outside this crate; stale callback cannot attach to restarted same-name instance or refund new resources.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: registered current instance qualifies scoped handle use; retired incarnation forbids new work even when replacement has same store ID. Delayed callback drains only matching old borrowers and cannot release new generation credits. Retry after refusal requires newly admitted handle/context, not relabeling old callback. Preserve original potentially effected owner operation for resolution separately from instance retirement.

## Master clause reconciliation R120 M39-093

[Pinned master clause M39-093](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2582-L2582) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-093). Reviewed-partial; design only, runtime NotRun.

Restart tests must independently distinguish store lineage continuity from runtime-instance replacement. Reopen same logical store and reuse display name, then invoke delayed pre-restart cancellation and progress callbacks; neither may consume a fresh grant, release a new pin or prove old operation completed. Match older unresolved owner evidence only through exact authorized resolution, and record open incarnation separately from callback-visible name or descriptor reuse.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: explicit G1-V memory or D1C native handle requires active admitted instance and exact scope, separate from persisted same-name store. Retired/stale callback stops new operation and can drain only its own former grants. Requalify current instance and role before fresh admissions; unresolved previous effects need their original resolution, not new instance substituting old outcome evidence.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: derive incarnation-scoped references from owner-approved port and core/resource accounting. Do not import composition to decide readiness, nor database or transaction implementations to interpret original effects. Retired instance may drain its borrowers while current admission remains forbidden; resolving potentially accepted operations requires their original qualified decision owner, not successful re-registration with same store name.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet RETIRED-BORROWER-CALLBACK, NotRun: start old-instance scoped child read, close new admissions and open same named persisted store with new incarnation, then return delayed old callback. Independent event ledger expects only exact old borrower releases, no fresh use or credit refund to new instance. Keep unresolved previous effect evidence separate from instance health. Reviewer verifies effective fence and exact outstanding counters.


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
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/instance.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A62829745A06017DCCD1-813FFB0E44 | 12 | requirement_group |
| REQ-A62829745A06017DCCD1-6D2BA34116 | 17 | requirement_group |
| TEST-A62829745A06017DCCD1-A2E94225D0 | 22 | evidence_group |
| TEST-A62829745A06017DCCD1-FEAEA5B23F | 55 | evidence_group |
| TEST-A62829745A06017DCCD1-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Typed identity of a scoped provider opening: provider ID + exact runtime incarnation/generation + store lineage/root binding + qualified role and admitted grant. Distinct from persisted store identity, writer fence epoch, object ID or display/path name. Provides live references and retirement state, never a replacement mutable authority.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [engine.contract.md](engine.contract.md) · [capability.contract.md](capability.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired verification

**REQ-A62829745A06017DCCD1-R150-01.** MUST bind all required identity, role, current opening generation and grant evidence before yielding a usable instance reference. Compare exact scope and identity prior to protected work; same path, same store ID or numerically equal epoch is not evidence that reopened provider is the same incarnation or authority.

**TEST-A62829745A06017DCCD1-R150-01 (NotRun; verifies REQ-A62829745A06017DCCD1-R150-01).** Open synthetic G1-V A and B independently with equal configured labels and both frontier 0. Invoke B with A instance handle: refuse before object inspection. Close A and reopen fresh C under same settings; old A callback fails even if ordinal or scope display matches; B remains valid.

**REQ-A62829745A06017DCCD1-R150-02.** MUST close new admissions on retirement/fence loss, retain existing eligible pins/operations until drain, then release only the retiring incarnation’s own references and grant. Do not transfer a stale mutation or old delayed release to replacement instance; same persisted lineage never permits delayed generation reuse.

**TEST-A62829745A06017DCCD1-R150-02 (NotRun; verifies REQ-A62829745A06017DCCD1-R150-02).** Under qualified D1C fixture, lose fence for instance I1 while one admitted I/O remains. Prevent further mutation, require drain or qualified proof I/O can no longer alter root before releasing its writer protection. Reopen I2 after proper acquisition; late I1 completion/release cannot free I2 grant or create valid evidence for I2.

### Applicability and open decisions

G1-V opening incarnation and handles are process-local only, with no durable store or exported idempotency identity. D1C persisted lineage and qualified writer lease additionally apply; composition owns selected provider/active route.

**Open before D4:** Concrete identity token construction, invalidation/drain protocol and host fencing proof need review; no persistent ID encoding or new generation limit decided here.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-A62829745A06017DCCD1-R159-01.** An instance that loses the current binding before activation MUST remain private and refuse new borrows; exact held handles and reservations remain owned until drained or proven inactive.

**TEST-A62829745A06017DCCD1-R159-01 (NotRun; verifies REQ-A62829745A06017DCCD1-R159-01).** NotRun: Interrupt qualification after acquiring a root handle and before exposing the instance; revoke its generation while a read is pending. No public instance, one resource release after drain.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-A62829745A06017DCCD1-R160-01.** Writable readiness MUST require agreed bootstrap, native profile and current scoped fence; mode3, mode1/2 and G1-V MUST be explicitly bound and never substituted. Unknown reservation admission leaves durable writes fenced under original scope.

**TEST-A62829745A06017DCCD1-R160-01 (NotRun; verifies REQ-A62829745A06017DCCD1-R160-01).** NotRun: Discover an old mode2 root through a candidate mode3 request and verify refusal with neither rewrite nor G1-V fallback; then inject mode3 lost-receipt state and verify the new instance remains private.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Provider instance evidence MUST bind fresh isolated staging and a distinct output identity to the owning operation; it cannot provision a store or attach a writer fence to restored StoreID. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-A62829745A06017DCCD1-R162-01.** Provider instance evidence MUST bind fresh isolated staging and a distinct output identity to the owning operation; it cannot provision a store or attach a writer fence to restored StoreID.

**TEST-A62829745A06017DCCD1-R162-01 (NotRun; verifies REQ-A62829745A06017DCCD1-R162-01).** Offer source live instance as evidence for target staging with identical StoreID; refuse alias and leave root unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Keep opaque live physical-instance reference bound to current StoreID, provider generation, trusted authority scope and separately qualified custody epoch for admitted protected profile. Transfer only same live reference through recovery/inspection; detached digest, copied report and historical key/version metadata convey no live authority. Unknown drain or owner effect keeps prior obligation until independent qualified discharge, without pretending protected process loss disposed durable state.

Controlling design references: [engine.contract.md](engine.contract.md) · [transaction.contract.md](transaction.contract.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-A62829745A06017DCCD1-R163-01.** MUST reject mismatched instance/authority/custody scope even if logical IDs and byte digest agree.

**TEST-A62829745A06017DCCD1-R163-01 (NotRun; verifies REQ-A62829745A06017DCCD1-R163-01).** Proposed NotRun: two synthetic readiness observations share StoreID and structural hash but refer to different fenced runtime instances; no adoption of the substituted instance.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-A62829745A06017DCCD1-R223-01.** PhysicalBinding compares exact original live Core attempt/store/incarnation/provider/generation, same grant and original operation, distinct physical object ID and checked extent and ordered sequence. This is inert correspondence; actual provider validates its current physical fence and namespace before raw calls.

**TEST-A62829745A06017DCCD1-R223-01 (NotRun in documentary design; verifies REQ-A62829745A06017DCCD1-R223-01).** Actual registered synthetic Core Reserve fixture binds a known original and exact extent; mismatched length/physical provider-fence loss cannot dispatch valid work.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Rev224 — shared durable owner handoff

**REQ-A62829745A06017DCCD1-R224-01.** PhysicalBinding admits original live Reserve/Write or complete Commit-phase attempt only (never Stage or Read) with original operation, same grant, checked extent and exact scope. Actual native provider rechecks independent current physical binding and fence.

**TEST-A62829745A06017DCCD1-R224-01 (NotRun in design; verifies REQ-A62829745A06017DCCD1-R224-01).** Test actual consuming D1C lifecycle and old one-call profiles; stage cannot reach durable submission, original commit scope retained. Actual independent local verification in separate register. No production storage qualification.
