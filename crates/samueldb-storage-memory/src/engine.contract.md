---
document_id: "SDB-DOC-A1008B3C9304725C9F08"
title: "Rust contract: crates/samueldb-storage-memory/src/engine.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 216
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-memory/src/engine.rs"
contract_level: 4
design_path: "crates/samueldb-storage-memory/src/engine.contract.md"
implementation_path: "crates/samueldb-storage-memory/src/engine.rs"
parent_contract: "docs/implementation/crates/storage-memory.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A1008B3C9304725C9F08-9E73E878F3","REQ-A1008B3C9304725C9F08-6D2BA34116","REQ-A1008B3C9304725C9F08-R150-01","REQ-A1008B3C9304725C9F08-R150-02","REQ-A1008B3C9304725C9F08-R155-01","REQ-A1008B3C9304725C9F08-R156-01","REQ-A1008B3C9304725C9F08-R156-02","REQ-A1008B3C9304725C9F08-R157-01","REQ-A1008B3C9304725C9F08-R157-02","REQ-A1008B3C9304725C9F08-R167-01","REQ-A1008B3C9304725C9F08-R214-01","REQ-A1008B3C9304725C9F08-R215-01","REQ-A1008B3C9304725C9F08-R216-01"]
test_ids: ["TEST-A1008B3C9304725C9F08-A2E94225D0","TEST-A1008B3C9304725C9F08-E5D679EA71","TEST-A1008B3C9304725C9F08-R150-01","TEST-A1008B3C9304725C9F08-R150-02","TEST-A1008B3C9304725C9F08-R155-01","TEST-A1008B3C9304725C9F08-R156-01","TEST-A1008B3C9304725C9F08-R156-02","TEST-A1008B3C9304725C9F08-R157-01","TEST-A1008B3C9304725C9F08-R157-02","TEST-A1008B3C9304725C9F08-R167-01","TEST-A1008B3C9304725C9F08-R214-01","TEST-A1008B3C9304725C9F08-R215-01","TEST-A1008B3C9304725C9F08-R216-01"]
referenced_requirement_ids: ["F03","P099"]
prior_document_sha256: "d4e4532a72f466578ed1b9835df8df8a72dc05d610112dace664c2251f1fef32"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d162cd8fca9cc530b074ac0ee23ffdfbf7c955641c74984f5f5a1b9e8870a4bf"
paired_requirement_tests: [{"requirement":"REQ-A1008B3C9304725C9F08-R150-01","test":"TEST-A1008B3C9304725C9F08-R150-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R150-02","test":"TEST-A1008B3C9304725C9F08-R150-02","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R155-01","test":"TEST-A1008B3C9304725C9F08-R155-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R156-01","test":"TEST-A1008B3C9304725C9F08-R156-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R156-02","test":"TEST-A1008B3C9304725C9F08-R156-02","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R157-01","test":"TEST-A1008B3C9304725C9F08-R157-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R157-02","test":"TEST-A1008B3C9304725C9F08-R157-02","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R167-01","test":"TEST-A1008B3C9304725C9F08-R167-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R214-01","test":"TEST-A1008B3C9304725C9F08-R214-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R215-01","test":"TEST-A1008B3C9304725C9F08-R215-01","status":"NotRun"},{"requirement":"REQ-A1008B3C9304725C9F08-R216-01","test":"TEST-A1008B3C9304725C9F08-R216-01","status":"NotRun"}]
r215_prior_document_sha256: "cee6e6db8acfba32bed1eb3afd3a59139b279c46b0d0a901142b6458b1546e9b"
r216_prior_document_sha256: "d1a60b5b14ce625646a12532ed885aba965a84894b1a62d0dd49ef1b128184c9"
---

# Rust contract: crates/samueldb-storage-memory/src/engine.rs

**G1-V seam:** For G1-V, publish a coherent root/frontier only after full reservation; pin old roots until their last reader closes. Never mint a durable receipt. [Profile contract](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-memory/src/engine.rs` · **Owner:** [storage-memory authority](../../../docs/implementation/crates/storage-memory.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Explicit eligible volatile context and an admitted allocation grant yield a fresh in-process root. Provider state never grants core readiness on its own.

This file operates inside the storage-memory boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify the volatile capability before allocation. Initialize a new empty incarnation at frontier and catalog epoch zero; no durable recovery exists here.

## Failure and safety
Refuse a required persistence capability before allocating any memory store. Failed or canceled staging leaves the live root unchanged.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupted readiness never accepts writes early
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V root and root allocation (R060)

Private Root contains exact incarnation, logical frontier, catalog epoch, immutable descriptor map and immutable scoped ordered typed row map. Pin current root atomically with its full stamp. Prepare an unpublished candidate under owned grants; a simple full copy is allowed, no partial mutation of an old root. Final publication checks same incarnation, expected root identity, writer owner, active policy and cancellation inside one serialization boundary; replace exactly one coherent root. No fallible allocations, callbacks or post-publication semantic checks can decide to claim abort from that step.

Keep authority with the transaction coordinator: this provider returns installed volatile root evidence only and cannot mint commit class or receipts. Any read pin retains root and its tally until actual final reference release; many pins do not re-charge allocation itself (but charge pin metadata). Discard failed staging without reclaiming required old root. For a store with an old reader plus current root under capacity, reserve all candidate bytes before building; only if accepted can move charges to the root and keep old pinned until release. Tests use observed charge and two coherent readers.

## Memory backing lease and physical identity (R078)

Memory profile advertises volatile even if backing allocator could map persistent medium. Refuse durable open/ACK without separate platform/profile proof. No cache hit, swap, process restart or synced metadata lifts G1-V durability guarantees.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-043](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-043).

Compare offered memory grants, peak charge and retained/pinned memory under same-cut bounded trials independently of host headline RAM. A heap average cannot establish headroom when admissions failed due to pins; record refusal and retain existing admitted guarantees. The volatile G1-V provider cannot satisfy a durable request when memory is plentiful.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

G1-V open consumes explicit volatile profile and qualified memory grant, allocates private store state, then publishes readiness only after instance registration and scoped admission. A durable request refuses before creation rather than negotiating down. Shutdown fences new roots before draining readers and accounting remaining memory. A restart of the same configuration never validates an old instance's cursor token as a durable receipt.

## Paired interface R091 · H07

[Integration rule H07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h07) · [Counterpart](../../../crates/samueldb-storage-api/src/instance.contract.md).

H07 consumer of storage-api/src/instance: after checking G1-V and its bounded memory grant, bind volatile operations to exact registered instance before exposing its store. On closing, reject stale instance tokens and wait for already admitted reads before returning memory charges. Fixture reused name with old callback is refused without mutating the new root; no durable fallback/ACK arises from successful memory admission.

## Paired interface R093 · P01

[Integration rule P01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p01) · [Counterpart](../../../crates/samueldb-storage-memory/src/lib.contract.md).

P01 provider counterpart to storage-memory/src/lib: qualify explicit G1-V, validate the memory grant and register the exact instance before returning a façade-ready handle. If readiness fails, close the already-reserved candidate after borrowers drain without advertising support. An old handle cannot re-admit after restart by matching a store name. Fixture current volatile reader works while a reused pre-restart SnapshotBlob token cannot become a new reader or durable receipt.

## Implementation acceptance R097-STORAGE-18

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VOLATILE-NEW-INSTANCE: start explicit G1-V twice with identical configured store name, dropping first instance after all protected readers drain. New reads under fresh admission can qualify; stale request identity cannot recover old row/receipt as durable evidence. Refuse an otherwise identical durable request before capacity allocation. Old-budget refund must not affect new admission’s independently tracked resources.

## End-to-end schedule R099-S03-1

[Implementation schedule S03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s03) · [Step 2](../../../crates/samueldb-storage-memory/src/store.contract.md#end-to-end-schedule-r099-s03-2) · [Step 3](../../../crates/samueldb-storage-memory/src/snapshot.contract.md#end-to-end-schedule-r099-s03-3). Documentary acceptance only; not executed.

S03 admission, phase 1: admit explicit G1-V and exact scoped memory grant, then register instance A. Control gives sufficient memory to candidate writer; fault grant fits one edited value but not immutable replacement for both edits. Refuse durable equivalent requests before allocation. Stage grants attach to instance A and do not authorize persistence or ability to resume after restart.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

For first-build qualification inject a separately observed pre-switch construction failure and record zero new root/frontier, old reader intact and exactly one released/reusable writer after its stage drains. Under complete construction and valid scope, all typed updates become visible only through one coherent root swap; no persistent or network provider call. Capture observed before/after roots, preparation allocation checkpoint and admitted capability set separately from caller result.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: after storage-api vocabulary and resource grant accounting, bind a safe memory provider in explicit G1-V composition, create immutable volatile root and return only qualified memory operations. Snapshot owner borrows and releases memory as scoped by the provider; transaction authority remains outside the provider. Do not build WAL, durable barriers, native filesystem or persistent fallback into this engine's initial feature closure.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: explicit G1-V with qualified bounded memory and current instance may admit volatile operations. Durable requirement or stale instance refuses without store/writer substitution; supported reads may drain exact old borrows after fence. Retry only through fresh authorized volatile instance where applicable, never use previous instance tokens to claim durable recovery or revive an ambiguous live operation under new identity.

## Master clause reconciliation R119 M12-043

[Pinned master clause M12-043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L664-L664) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-043). Reviewed-partial; design only, runtime NotRun.

Count observed available memory relative to the admitted grant after reservations, held snapshot backing and outstanding native work relevant to the same bounded scope, not process RSS or host free memory by itself. Classify pressure from retained borrowers separately from allocation deficit or unqualified provider. Evidence may affect future admissions or recommendations; never withdraw protection from an existing volatile snapshot to satisfy reported headroom.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: G1-V is the first volatile memory-provider cut, beginning only after explicit profile, Safe Rust closure, scoped resource grant and exact instance admission are proved. Mark volatile operation separately from recovery/durable receipt support. Exhausted resources or retired incarnation refuse admission before new state; drain existing borrowers and never replace a durable request with a memory store.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: G1-V engine may implement StoragePort using core/resource/error and Safe Rust bounded memory; no WAL, concrete native provider, platform persistence or transaction dependency may be introduced to widen semantics. Missing memory context, scope or explicit volatile admission refuses open. Private volatile root readiness cannot supply durable evidence or trigger a lower-mode retry by default.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable prerequisite exclusion G1V-NOT-D1C, NotRun: use identical simple typed logical workload in explicitly volatile G1-V and requested durable mode. Independent reviewer expects first admitted under bounded volatile grant only; provider hit trace of invalid durable attempt must show no newly opened volatile store or claimed durability. Restart volatile control and test stale handle rejection separately, not as D1C receipt validation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L85: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R122 | Review section |
| Observability | L73: G1-V first-build evidence R102 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A1008B3C9304725C9F08-9E73E878F3 | 14 | requirement_group |
| REQ-A1008B3C9304725C9F08-6D2BA34116 | 17 | requirement_group |
| TEST-A1008B3C9304725C9F08-A2E94225D0 | 22 | evidence_group |
| TEST-A1008B3C9304725C9F08-E5D679EA71 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Scoped explicit G1-V request + current registered incarnation eligibility + admitted memory resource context → fully accounted private volatile root candidate; only registered qualified instance offers current-root port. Once bound, takes owner-approved publication candidate and exact expected current incarnation/root/writer/policy/cancel state at final serialization boundary → installed volatile root evidence. Transaction owner alone classifies CommittedVolatile and frontend lifecycle owner exposes readiness.

Controlling and related design paths: [storage-memory.md](../../../docs/implementation/crates/storage-memory.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [store.contract.md](store.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [instance.contract.md](../../samueldb-storage-api/src/instance.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md).

### Normative behaviour and paired verification

**REQ-A1008B3C9304725C9F08-R150-01.** MUST complete scope/profile/instance admission before publishing a memory handle, and specifically reject required durability before reservation or store creation. Build genesis root privately with frontier 0, catalog epoch 0, empty immutable descriptor and typed row maps; no filesystem, WAL, external listener, checkpoint token, durable barrier or network identity. On losing exact registration, retire only that candidate under its own lease; do not reset registered instance or refund funds owned by another admission.

**TEST-A1008B3C9304725C9F08-R150-01 (NotRun; verifies REQ-A1008B3C9304725C9F08-R150-01).** Mock two same-label admissions A and B with equal displayed configuration. Reject durable-required A before store or grant hooks. Independently admit volatile A and observe (0,0) with exact fresh incarnation; inject registration failure for B candidate while A has pinned reader. No B-ready handle; all B private allocations reclaimed when drained; A root, pin and charge unchanged. After explicit close/drain of A, independently open fresh B; A token refused before row lookup even if addresses/config reused. Record no durable/persistent operations.

**REQ-A1008B3C9304725C9F08-R150-02.** MUST publish exactly one coherent immutable root at the existing serialized owner boundary, rechecking expected incarnation/root, exact current writer identity and policy, cancellation, and complete reservation. Prepare all fallible memory before final compare/swap; no allocation or user callback inside switch. A known successful switch remains installed if cancellation arrives subsequently; provider returns evidence of that physical volatile installation, not a logical receipt, durable class, or authority to decide abort after switch.

**TEST-A1008B3C9304725C9F08-R150-02 (NotRun; verifies REQ-A1008B3C9304725C9F08-R150-02).** Start root R at frontier 2/epoch 1, pin old read. Stage two typed edits and preallocate metadata. Inject cancel observed just before final check: R remains, both edits invisible, exact private cleanup. Repeat under valid fresh writer and grant; pause immediately after one coherent root switch before output, trigger cancellation. New reader sees both edits with frontier 3/epoch 1 while old pin still sees R; coordinator must preserve known volatile result. Stale expected R or wrong writer cannot overwrite successor; observe zero work after rejection, no durable receipt or second swap.

### Applicability and open decisions

G1-V alone uses this provider seam; memory backing, swap, cache and same process identifier cannot qualify durable mode. The engine is a consumer of injected scope and publication evidence—not a transaction, catalog, policy, storage-native or registry implementation dependency. Owner-approved explicit volatile result is distinct from durable resolution.

**Open before D4:** Exact synchronization primitive, allocator/fallible preallocation strategy, registered instance token and owner-bound publication signatures require Safe Rust and reviewed dependency/target qualification; runtime scheduling, allocation failure and cut visibility tests remain NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

For G1-V the R087 phrase 'publishes readiness' means provider-local initialization evidence for the exact registered volatile instance and coherent genesis root, not public database Ready. Only the owning core admission path may establish Ready after independently matching the explicit profile, scope, incarnation and grant. Failure between provider initialization and core admission closes the provisional instance and drains its owned resources; it cannot leave an ordinary handle. Never emit durable recovery or receipt evidence.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [instance.contract.md](../../samueldb-storage-api/src/instance.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-A1008B3C9304725C9F08-R155-01.** The memory engine MUST return provider-local initialization evidence, and MUST NOT return or advertise public Ready merely upon successful instance registration.

**TEST-A1008B3C9304725C9F08-R155-01 (NotRun; verifies REQ-A1008B3C9304725C9F08-R155-01).** NotRun: initialize volatile genesis with valid grant and registration, invalidate caller scope before core admission; observe a private initialization success but no ordinary database handle, zero writer admissions, and one drained provisional instance.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Approved G1-V reference synchronization and immutable root slot decision

Use a host-owned in-process Instance with one standard-library safe Mutex<State> per admitted incarnation. The host supplies the backing object and scoped borrows through the injected provider; an opaque database token has its own owner-authorized incarnation, not an address. No self-referential owning handle or Arc/Box allocation is required. State contains Open/Closing/Closed/Unavailable gate, current slot identity, writer ownership, cancel flags, prequalified scope revision, separately typed checked counters, root arena, pin and borrow registries, and the owner-bound reservation transfer records. The private conceptual RootId/PinId/BorrowId/WriterId/OverlayGeneration/Frontier/CatalogEpoch are disjoint checked u64 ordinal domains; native storage and count conversion to usize is checked. No semantic cap on database size, rows, or number of operations is introduced; finite physical representability/credit failure is explicit. Object and field identities stay with catalog, not these counters. Never reuse an allocated public-capable ordinal; a vacant arena index may be reused only with a different checked ID.

Use an indexed Vec of optional slots, each carrying root ID, immutable root payload and exact coherent stamp, root-owned capacity charge, phase PrivatePrepared/Current/Retired, and checked dependency count (current designation is separate). Lookup uses index+ID+incarnation and checks the registry; no raw indices or addresses escape. Slot payload is immutable once prepared. A private PreparedRoot is nonduplicable evidence of a fully built slot plus expected current root and active writer owner, scope, prospective stamp, reserved charge-transfer identity. Only the transaction owner may request final publication through the injected provider seam; no callback into transaction/resource/security under lock. Private root is not serving. All decisions about logical authorization and outcome remain transaction/core owner, checked current gate evidence must be provided before entry and still match under mutex. In-process root change and read admission share this mutex. Final locked section uses only checked scalar comparisons, selection of existing slots, state assignments and a prequalified infallible move of accounting ownership; no allocation, user callback, I/O or fallible error construction; only the qualified bounded local monotonic tick read is permitted at this final check. It selects the prepared root and marks old current retired, changes exact complete stamp and installed evidence in one linearization. Provider's private InstalledVolatile carries incarnation, root ID, frontier and catalog epoch only; transaction owner supplies previously reserved volatile result, never a durable receipt.

Use a single protected state, no nested per-slot locks for G1-V. Resource/security adapters qualify/obtain evidence outside mutex; one prequalified injected bounded nonallocating local monotonic-clock read supplies the current tick at the final admission/publication/output check inside the gate (not arbitrary callback). Validate monotonic tick against latest accepted sample, refuse on regression or unavailable trustworthy sample; never use stale cached deadline evidence. The local primitive cannot allocate, I/O, reenter, or change authority. Internal preparation may enter mutex to inspect or install reserved arena capacity, copy a bounded already reserved chunk, or stage ledger entries, but not make external calls; expensive validation, typed comparison and copy computation run outside while owning appropriate counted pin. Multiple readers can independently compute on owned data outside lock; no borrowed references to payload escape the guard. Same process scope supports native scoped threading where full types qualify; this is not a lock-free or multiwriter claim. Mutex poisoning/unproved invariant fences the incarnation Unavailable; do not use poison recovery to restore Ready or reclaim uncertain ownership. Cleanup only under proved ownership or host destruction after all safe borrows drain.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [store.contract.md](store.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-A1008B3C9304725C9F08-R156-01.** Provider MUST select exactly one owner-qualified immutable slot and coherent stamp under the same safe instance mutex that protects pin admission, with no fallible allocation, callback or I/O at the publication step.

**TEST-A1008B3C9304725C9F08-R156-01 (NotRun; verifies REQ-A1008B3C9304725C9F08-R156-01).** NotRun — Instrument allocation/callback/provider calls at swap; stage create under prior slot R1 and pin reader immediately before and immediately after. Exactly R1/old cut and R2/new cut appear, allocation/callback/I/O zero at gate; private slot never serves.

**REQ-A1008B3C9304725C9F08-R156-02.** Slot lookup MUST bind exact incarnation, physical index and nonreused typed ID; poisoned or mismatched ownership MUST refuse without fabricated ready state.

**TEST-A1008B3C9304725C9F08-R156-02 (NotRun; verifies REQ-A1008B3C9304725C9F08-R156-02).** NotRun — Retire slot S1, drain and reuse its index for S2; deliver stale S1 pin/cleanup to same index and detect ID mismatch. Separate injected poisoned mutex path cannot expose S2 or create another writer.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

**Independent gate-order reconciliation.** In synthetic local G1-V, the admitted instance gate is the linearization point for application of local authority changes (cancel, close, policy/grant epoch narrowing, expiry). The host/owning policy/resource authority supplies the checked proposed revision outside the gate; applying it to that exact incarnation enters the same mutex and either marks old grant/revision noneligible for future use and output or fences the instance. Do not report a local revocation/narrowing as effective before owner acknowledgement of that gate update. A previously admitted grant/evidence value is never itself a current authority observation: at final admission, publication and output compare the exact currently installed gate revision, owner-bound grant/generation, cancellation and fresh qualified local clock observation; if grant is expired, revoked, or revision differs, refuse before switch/output. This does not qualify external or distributed live revocation: if the selected host cannot establish the local ordering, do not admit that configuration. No security/resource callback from locked section. Prepare resource-owner transfer authorization and complete checked ledger deltas before the gate; the slot update changes only its pre-reserved local owner/ticket location, not a second resource ledger. That move preserves one live held ticket throughout. Global held capacity never returns to pool at switch; actual release acknowledgement proceeds only after proven cleanup outside lock.

The physical provider implements the R157 VolatileStorePort additions exactly: begin_members registers a nonduplicable counted child ReadBorrow against the same active root/pin/instance, inventory_len and member_shape expose only the immutable structural inventory to the authorized adapter, copy_member uses child borrow plus checked ordinal/offset; end_members is exact cleanup. Writer base access uses its already-counted pin; no second root pin is created. discard_prepared consumes the exact private unpublished prepared slot and transfers it to cleanup or fences retained obligation; publish consumption owns its resulting cleanup on failure, not caller duplicate disposal. close_admission and retire_instance return owner DrainObservation; Closed only after all exact child/pin/writer/prepared and cleanup obligations have drained, otherwise DrainIncomplete, and no reopening. Scope/clock/authorization always rechecked under existing gate before new traversal/copy or output. Internal opaque maintenance-copy is authorized only for constructing complete successor root under exact write permit and resource grant, never a consumer-visible read permission. The provider does not infer logical types, names or key order from structural metadata. MemberAccessScope selects only exact authorized object/partition or existing admitted catalog-binder metadata; view-relative immutable count/ordinals are private to adapter. Full immutable-root maintenance-copy is owner-internal only under exact live writer, admitted instance/root/deadline, resource and root preparation authority: preserve untouched opaque members without decoding them or disclosing through user results. Refusal of required maintenance-copy stops root replacement. Count/shape evidence for a narrower view cannot establish whole-root completion.

Controlling design references: [context.contract.md](../../samueldb-core/src/context.contract.md) · [lifecycle.contract.md](../../samueldb-core/src/lifecycle.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [transaction.contract.md](../../samueldb-storage-api/src/transaction.contract.md).

**REQ-A1008B3C9304725C9F08-R157-01.** G1-V local authority change and final publication/output MUST observe one ordered current gate revision; a prepared ticket move MUST preserve held capacity and cannot invoke external owner accounting under lock.

**TEST-A1008B3C9304725C9F08-R157-01 (NotRun; verifies REQ-A1008B3C9304725C9F08-R157-01).** NotRun: pause prepared writer at revision 5 with live ticket, apply owner-accepted local revocation through same gate to revision 6, then resume. Assert no publication or hidden output, old root/ticket held until private cleanup; control switch before revocation yields known volatile commit and no resource refund at switch.

**REQ-A1008B3C9304725C9F08-R157-02.** Memory provider MUST implement the scoped child-borrow and private prepared-slot disposal seam with exact counted ownership and no unproved Closed or resource release.

**TEST-A1008B3C9304725C9F08-R157-02 (NotRun; verifies REQ-A1008B3C9304725C9F08-R157-02).** NotRun: Acquire writer base and its child borrow, form one private prepared candidate; cancel before publish and discard the prepared token once. Close fences admission with outstanding child and returns DrainIncomplete, further copy refuses and old root remains accounted. End child and release writer/pin; retire reports Closed only after all retained cleanup is settled. No second discard or duplicate grant refund.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md).

**REQ-A1008B3C9304725C9F08-R167-01.** Memory engine MUST use backing guard solely for pin/child registry, immutable checked copy and exact drain. Any Q0-relevant local authorization change must take effect at Core’s sole logical gate first; provider notification/cleanup follows outside it. A provider/host with independently mutable disclosure authority must be refused for Q0. Provider may refuse work on physical faults and retains cleanup evidence, but cannot end or authorize logical release; no provider call under final gate.

**TEST-A1008B3C9304725C9F08-R167-01 (NotRun; verifies REQ-A1008B3C9304725C9F08-R167-01).** NotRun: Race Core local invalidation against finish while backing guard is deliberately busy: logical winner obeys Core gate order without nested waits; independently mutable fake provider authorization refuses initial Q0 admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 214 — original writer LV5 cancellation and synthetic observation

### Same-gate cancellation and explicit LV5 synthetic observer
The new `cancel_writer` operation matches Core's exact original active child/instance/scope and provider's recorded live writer/base pin. If the original writer is Open, use current provider gate eligibility/fresh synthetic tick and deadline, then mark Cancelled under the publication mutex; if already Cancelled or Published and exact original scope is still valid, return the corresponding known physical observation. A foreign or stale control refuses without sampling another owner's clock. Existing writer reads/borrow/staging and final publish check exact owner, scope, current gate and clock before checking cancellation, then elapsed deadline. Final publication checks prepared/base/writer identities, samples fresh tick, observes cancellation before deadline and atomically sets writer Published together with current root designation. No fallible callback, allocation, resource settlement or owner drop between those assignments. A canceled candidate is detached via the original consumed prepared token and settled outside gate; inability to settle fences and retains uncertainty. A post-swap cancellation cannot undo or reclassify the known installation.

Host verification may explicitly bind one `SyntheticPublicationObserver` using `MemoryStore::new_with_observer`; default construction has none. Observer has two independent fixed one-shot before/after latches and an explicit positive host-selected operational wait. The constructor reserves an unbound observer first, then claims the provider owner; a failed provider claim rolls back only its own invisible observer reservation. Arming requires the bound observer; no recycling used latch. Before latch records an actual exact prepared token/root/writer event under short metadata check, releases the provider mutex, then waits outside it. After latch records exact actual installed root/stamp after the designation mutex is released and before result delivery. Neither latch provides semantic authority, arbitrary callback or fake root. Controller and publisher waits are bounded; an abandoned/failed pre-switch latch refuses and follows original cleanup, while any after-switch observer failure cannot turn a known physical install into abort. Observations are inert synthetic metadata, not data access or a persistent audit API.

**REQ-A1008B3C9304725C9F08-R214-01.** The Memory provider MUST arbitrate cancel versus root swap at the original owner mutex and preserve known post-swap results; an explicit synthetic observer MUST pause only on actual prepared/installed events outside that mutex with bounded one-shot binding.

**TEST-A1008B3C9304725C9F08-R214-01.** Use actual named LV5 before/after latch delivery through the real Core and Transaction path; exact original child/writer/root, old versus new snapshots, consumed staged backing and stale control are independently observed. Separately verify latch binding, duplicate arm/release and timeout plumbing without crediting them as effect proof. See verified-file register for executed subset.


## Revision 215 — Shared Resource clock identity

**REQ-A1008B3C9304725C9F08-R215-01.** Memory MUST use the exact borrowed Resource-owned SyntheticClock input, not create a second sample or substitute a different clock. Existing host construction and Memory namespace re-export retain identical behavior; MAX means unavailable, fresh atomic tick reads remain under the physical gate. The re-export uses the existing Memory-to-Resource edge, without new dependencies. Q0 Core adoption remains separate.

**TEST-A1008B3C9304725C9F08-R215-01 (NotRun for complete production contract).** Scoped baseline regression: execute real host cancellation, read deadline and publication tests through the existing clock alias. Verify that unavailable or regressing samples refuse and the existing owner remains exact. See register for actual run; shared Core-Q0 release qualification is NotRun.


## Revision 216 — Original Memory clock and failed member drain

**REQ-A1008B3C9304725C9F08-R216-01.** Memory MUST validate exact read permit, pin, original instance/child and physical scope under its provider gate before returning its original Resource-owned clock reference, checked relative operation deadline limited by original pin lifetime and actual current monotonic floor. The proof of failed member-borrow absence observes exact pin registry and no retained member on that pin; foreign/mismatched/inactive owner refuses. Do not inspect another pin, manufacture an EOF result, renew the first Core deadline or authorize logical output.

**TEST-A1008B3C9304725C9F08-R216-01 (NotRun for complete production contract).** Run the actual static Q0 owner path and separate baseline LV5/cancellation tests. Current source refusal/expired pin or postscan clock fault produces no candidate result; existing provider operation contracts and original writer behavior are retained.
