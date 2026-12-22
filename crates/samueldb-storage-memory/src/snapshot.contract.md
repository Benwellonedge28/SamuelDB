---
document_id: "SDB-DOC-272B0C4D5CAE9AD87DDC"
title: "Rust contract: crates/samueldb-storage-memory/src/snapshot.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 167
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-memory/src/snapshot.rs"
contract_level: 4
design_path: "crates/samueldb-storage-memory/src/snapshot.contract.md"
implementation_path: "crates/samueldb-storage-memory/src/snapshot.rs"
parent_contract: "docs/implementation/crates/storage-memory.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-272B0C4D5CAE9AD87DDC-813FFB0E44","REQ-272B0C4D5CAE9AD87DDC-597B06EE15","REQ-272B0C4D5CAE9AD87DDC-R150-01","REQ-272B0C4D5CAE9AD87DDC-R150-02","REQ-272B0C4D5CAE9AD87DDC-R156-01","REQ-272B0C4D5CAE9AD87DDC-R156-02","REQ-272B0C4D5CAE9AD87DDC-R157-01","REQ-272B0C4D5CAE9AD87DDC-R164-01","REQ-272B0C4D5CAE9AD87DDC-R167-01"]
test_ids: ["TEST-272B0C4D5CAE9AD87DDC-77582D9E24","TEST-272B0C4D5CAE9AD87DDC-E40261D091","TEST-272B0C4D5CAE9AD87DDC-R150-01","TEST-272B0C4D5CAE9AD87DDC-R150-02","TEST-272B0C4D5CAE9AD87DDC-R156-01","TEST-272B0C4D5CAE9AD87DDC-R156-02","TEST-272B0C4D5CAE9AD87DDC-R157-01","TEST-272B0C4D5CAE9AD87DDC-R164-01","TEST-272B0C4D5CAE9AD87DDC-R167-01"]
referenced_requirement_ids: ["F03"]
prior_document_sha256: "ac04149d020661c709ed710117143141b47f03febc889a46e5588e8655cc33a4"
source_revision: "Rev145"
coverage_status: "R167 Q0 scoped D4 handoff and adjacent design boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3d7be5d4dc625470077722bfed1ace7f45cde9a9a9bd7abd8584bf725ced4c35"
paired_requirement_tests: [{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R150-01","test":"TEST-272B0C4D5CAE9AD87DDC-R150-01","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R150-02","test":"TEST-272B0C4D5CAE9AD87DDC-R150-02","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R156-01","test":"TEST-272B0C4D5CAE9AD87DDC-R156-01","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R156-02","test":"TEST-272B0C4D5CAE9AD87DDC-R156-02","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R157-01","test":"TEST-272B0C4D5CAE9AD87DDC-R157-01","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R164-01","test":"TEST-272B0C4D5CAE9AD87DDC-R164-01","status":"NotRun"},{"requirement":"REQ-272B0C4D5CAE9AD87DDC-R167-01","test":"TEST-272B0C4D5CAE9AD87DDC-R167-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-memory/src/snapshot.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-memory/src/snapshot.rs` · **Owner:** [storage-memory authority](../../../docs/implementation/crates/storage-memory.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized immutable volatile root and reservation yield a scoped snapshot plus coherent in-process stamp.

This file operates inside the storage-memory boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin only the current coherent in-process root and read it as immutable. There is no redo or durable metadata.

## Failure and safety
Refuse stale, invalid or resource-starved pins without publishing a snapshot.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interruption before authority publication retains previous verified view
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V volatile snapshot scope (R060)

The handle holds incarnation, frontier, immutable catalog/root identity, allowed transaction/scope and pin lease. It reads only exact bound bytes and descriptor, never upgrades to a new root or borrows a live unrelated read. End/Drop releases exactly one reference plus pin charge; the root's retained charge is released only on actual last reference. Recheck current transaction ownership and applicable rights before returning a page; stale or closed cursor/handle refuses before object existence is disclosed. A detached or reopened process cannot resolve an old handle. For an older root of six resource units pinned in a pool of ten, new root of six cannot qualify as “replacing” older root; first reserve it, or fail without altering the pinned snapshot. No durable metadata, redo, or restart continuity belongs to this profile.

## Memory backing lease and physical identity (R078)

Retain exact root/version and registered liveness of owned backing for the full duration of authorized reads. An expired parent stops new work without reclaiming child-held bytes. Do not mint a snapshot from reused process address or old handle after restart.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Volatile snapshot admission receives exact publication pointer and scope under the same owner fence. Acquire a counted dependency before releasing the publication view, then expose only that root to child operations. Cancellation revokes fresh child reads and preserves outstanding borrowers' charge until drained. Fixture old pinned root still returns old exact value after writer publishes successor, even though later new readers see the new value.

## Paired interface R090 · B08

[Integration rule B08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b08) · [Counterpart](../../../crates/samueldb-storage-memory/src/store.contract.md).

B08 consumer of storage-memory/src/store: select and count an exact eligible immutable root under publication/retention arbitration before admitting child reads; release observed but unpinned references on race loss. Last counted owner cannot release while borrowed children drain. Fixture a reader admitted before successful successor publication returns old value; a stale token alone cannot re-admit that root after restart or expiry.

## Implementation acceptance R095-STORAGE-08

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VOLATILE-PIN-ACCOUNTING: hold two child scans on one admitted G1-V snapshot, cancel parent after successor publish, and finish one child before other. Fresh admissions through closed parent refuse; first completed child cannot release last generation retention. Second drains exact final charge once. New eligible snapshots may observe successor but never recover old volatile state from a restart token.

## End-to-end schedule R099-S03-3

[Implementation schedule S03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s03) · [Step 1](../../../crates/samueldb-storage-memory/src/engine.contract.md#end-to-end-schedule-r099-s03-1) · [Step 2](../../../crates/samueldb-storage-memory/src/store.contract.md#end-to-end-schedule-r099-s03-2). Documentary acceptance only; not executed.

S03 observational read, phase 3: maintain counted old R snapshot from before attempt and create fresh admitted snapshot after qualified decision. In fault both show R; control fresh sees both k1/k2 and old sees R. Drop parent while child mid-read, releasing last retention only when child drains. Restart to instance B rejects A snapshot token without restoring either volatile state or its old receipt.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

At the shared acquisition fence capture one immutable (incarnation, frontier, catalog epoch) plus counted retention. Test R0 acquired before create, R1 after create but before write and R2 after write, so each sees only the complete appropriate binding/value. Drop parent while child holds R1, verify retained charge through final drain, and deny raw token reuse across epochs/transactions without resurrecting an absent pin.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume atomic G1-V published volatile root and counted resource/instance ownership from sibling engine/store through declared same-crate boundary. Count exact root dependency before exposing scoped immutable read; transact publication remains external to snapshot. On close fence new borrows and then drain children. Token alone cannot preserve root after expiry/restart, and available memory never qualifies an unsupported durable snapshot.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: counted exact live snapshot protects its original generation; expired token or closed parent refuses new admission but accepted child reads must retain protection until drain. Release only final verified borrower, not on repeated cancel. Fresh request may acquire an independently qualified current snapshot, never resume old cursor at a new cut or represent pre-restart memory as restored data.

## Master clause reconciliation R117 M12-016

[Pinned master clause M12-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L631-L631) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-016). Reviewed-partial; design only, runtime NotRun.

Count immutable backing shared by multiple volatile generations separately from logical lease count: retiring one owner may reduce borrower count, not release backing bytes still owned by another qualified generation. Cancelled handles drain before resource refund, with old instance closure distinct from a restart/new instance. Report pressure/exhaustion before fresh admission; G1-V has no durable snapshot persistence or forced drop of live protection.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: G1-V snapshot eligibility starts at a counted exact immutable root/cut under current admitted volatile instance. A token alone, retained bytes or identical label after process restart cannot establish reopen or durable charge. Expired admission refuses future child work; already authorized reads retain protection until drain, with no jump to latest snapshot or persistence advertising.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: existing core scoped identity, storage-api and resource lease accounting bind one volatile generation to its counted borrowers. Do not import WAL, checkpoint or native providers to support restart or derive persistent snapshot guarantees from memory layout. A stale owner or expired pin denies new use while children drain; terminal publication and persistence promises remain outside G1-V snapshot surface.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet VOLATILE-TWO-BORROWS, NotRun: hold two counted snapshot borrowers over old volatile generation while owner installs successor, then cancel parent and drain only first child. Independent count shows extra old-root charge still required until second drains. Reviewer verifies valid old borrow reads unchanged data, no fresh admission through expired token and exactly one final accounting release; G1-V does not promise restart availability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L4: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: Failure and safety | Review section |
| Security | L15: Failure and safety | Review section |
| Errors | L15: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R122 | Review section |
| Observability | L57: G1-V first-build evidence R102 | Review section |
| Testing | L20: Observable acceptance | Review section |
| Acceptance criteria | L20: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-272B0C4D5CAE9AD87DDC-813FFB0E44 | 12 | requirement_group |
| REQ-272B0C4D5CAE9AD87DDC-597B06EE15 | 15 | requirement_group |
| TEST-272B0C4D5CAE9AD87DDC-77582D9E24 | 20 | evidence_group |
| TEST-272B0C4D5CAE9AD87DDC-E40261D091 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Current authoritative immutable volatile root captured with complete stamp, authorized transaction/incarnation/scope, checked retention/pin metadata → counted SnapshotBlob and child borrow(s) with exact bound root/descriptor/frontier/epoch. Parent terminal/fence closes fresh child admission; active child owns its admitted lease until final release.

Controlling and related design paths: [storage-memory.md](../../../docs/implementation/crates/storage-memory.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [engine.contract.md](engine.contract.md) · [store.contract.md](store.contract.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md) · [iterator.contract.md](../../samueldb-storage-api/src/iterator.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

### Normative behaviour and paired verification

**REQ-272B0C4D5CAE9AD87DDC-R150-01.** MUST capture and count the exact immutable root before exposing a snapshot, using the same acquisition/publication agreement as engine/store so frontier, catalog epoch, descriptor and data cannot come from separate roots. Check transaction/scope and pin eligibility before protected metadata/row lookup; a cursor or token alone is neither live ownership nor permission to reopen a root.

**TEST-272B0C4D5CAE9AD87DDC-R150-01 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R150-01).** R0 pins genesis. Owner publishes relation creation at (frontier 1, epoch 1); R1 pins exact created but empty relation. Owner publishes data at (frontier 2, epoch 1); R2 reads new row, while R1 sees no row and R0 cannot bind relation at genesis. At injected acquisition race, every successful pin must observe an entire one of the qualified adjacent cuts, never mixed descriptor and data. Present R1 token as another tenant/transaction or after expiration and prove no object-existence leak or lookup and no fresh retention.

**REQ-272B0C4D5CAE9AD87DDC-R150-02.** MUST separate parent snapshot lease, child work and shared backing lifetime. Closing/canceling/expiring parent fences new children and releases only its own valid reference/metadata; already admitted child retains the old immutable root until actual drain. Reclaim backing exactly once after last legitimate owner releases, not based on elapsed time, cancellation alone, stale callback, fresh same-name incarnation or new-root creation.

**TEST-272B0C4D5CAE9AD87DDC-R150-02 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R150-02).** Hold old root with parent and two active children under a known measured backing charge and three leases; publish successor. Cancel parent and attempt new child (refuse), drain first old child and verify second still returns old exact value, old backing not refunded. Drain last child and assert old backing charge refunded once if no other root owner remains; repeat old close callback, current root charges unchanged. Restart same configuration and present expired child token: no restored data/receipt or new admission. Record lease metadata and backing charge separately.

### Applicability and open decisions

Snapshot lifetime is a local volatile provider retention mechanism. It does not own MVCC logical visibility selection, transaction scheduling, policy decisions, cursor authorization semantics or backup/PITR; it serves already authorized pinned root and exact child references. No durable pin or restart history.

**Open before D4:** Reviewed Safe Rust lease/refcount and fencing signatures with resource accounting, authorization freshness and typed cursor/transaction scope integration require qualification. Concurrent acquisition, cancellation and final-drop tests are NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Concrete scoped pin and borrow protocol

An opaque non-Copy ReadPin owns instance, root ID and pin ID, bound transaction, effective scope revision and captured coherent stamp; ids are private checked types, not returned raw handles. Each admitted child operation receives a distinct non-Copy BorrowId registered against that exact pin and root under the same instance mutex. Reserve pin/borrow registry capacity and any output buffer capacity first using the approved resource seam. Atomically recheck live gate, current authorization evidence, requested transaction and applicable deadline under the mutex before marking new pin/borrow; record exact count before releasing the gate. A root is retained by current designation, live pin entries, and each still-undrained admitted child borrow. End/expire/revoke/close marks pin closed to new use and invalidates continuations; existing borrow continues only to drain or return a previously authorized result under final output check. It cannot make a new borrow or disclose after its scope or lane is fenced. Under gate copy bounded granted sections into owned buffers; only owned copy leaves guard. Public read result goes through owning transaction scope check at release, never references to root storage.

End consumes external token; duplicate internal cleanup checks exact registry identity and updates only once. Last drain removes closed pin and borrow entries, decrements root dependencies using checked arithmetic and transfers eligible retired payload to cleanup outside mutex. No numeric refcount can stand in for an actual registered owner; no Arc/atomic reference counts or implicit clone. A canceled page releasing its own buffer/lease is not permission to release any other pin. Drop fallback may request bounded exact cleanup only outside guard; no user drop/callback while locked. On poison/inconsistent accounting, fence unavailable and keep unresolved protection until safe host destruction/qualified internal disposal; do not infer a decrement or clamp underflow.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](engine.contract.md) · [snapshot.contract.md](../../samueldb-mvcc/src/snapshot.contract.md) · [retention.contract.md](../../samueldb-mvcc/src/retention.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-272B0C4D5CAE9AD87DDC-R156-01.** Pin and child borrow admission MUST assign unique checked identity and retain exact root before exposing any data; End/expiry MUST fence new use but not prematurely remove still-borrowed root.

**TEST-272B0C4D5CAE9AD87DDC-R156-01 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R156-01).** NotRun — Pin old root R10 then admit child B, publish R11, End parent while B paused. New page continuation refuses; retained R10 charge stays until B finishes/drains. Duplicate old End cannot decrement R11.

**REQ-272B0C4D5CAE9AD87DDC-R156-02.** Read copy MUST expose only owned qualified data and final scope-check result, never an escaping root reference.

**TEST-272B0C4D5CAE9AD87DDC-R156-02 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R156-02).** NotRun — Copy first granted chunk then revoke view before result delivery; no page emitted, canceled borrow drains exactly once and current unrelated reader remains valid.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

A child's counted borrow protects backing until drain but grants no right to disclose after parent close/cancellation/expiry/revocation. Final public output authorization and close/fence race through the same instance gate: authorized transfer must linearize while exact parent pin and operation are still eligible, same scope/grant and fresh deadline, and the whole pre-reserved page is ready. If close/fence wins first, discard buffered result, do not advance public continuation or expose partial result. If transfer already wins, the known authorized completed page is not retroactively erased by later cancellation; any following page requires new current eligibility. Mark closed parent no-new-borrows immediately; retain parent pin record and its accounting dependency while children still registered, then atomically remove/debit exact child records and closed parent once its last child drains. Do not substitute an arithmetic refcount for the actual registered record set. The provider physical copy is not this public delivery point; the transaction owner commits the scoped output transfer through the checked gate.

Controlling design references: [engine.contract.md](engine.contract.md) · [snapshot.contract.md](../../samueldb-mvcc/src/snapshot.contract.md) · [retention.contract.md](../../samueldb-mvcc/src/retention.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-272B0C4D5CAE9AD87DDC-R157-01.** Buffered result MUST cross the owner final output gate before parent close/fence to be delivered; a counted child alone MUST NOT permit post-close disclosure.

**TEST-272B0C4D5CAE9AD87DDC-R157-01 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R157-01).** NotRun: child copies full old-root page while parent open; block before output gate, End parent then resume. No page/continuation delivery, old root and pin accounting remain until child drain. Control output gate wins first, page accepted once and later close forbids further page.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. The memory owner MUST bind each bounded internal traversal to the admitted read lease and existing typed key comparator; do not expose an external cursor or use a guessed RowID order. Late failure must discard the staged output. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-272B0C4D5CAE9AD87DDC-R164-01.** The memory owner MUST bind each bounded internal traversal to the admitted read lease and existing typed key comparator; do not expose an external cursor or use a guessed RowID order. Late failure must discard the staged output.

**TEST-272B0C4D5CAE9AD87DDC-R164-01 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R164-01).** During internal walk writer publishes a new key. The pinned traversal yields only old keys in existing admitted key order; inject a late read error and return no rows or continuation.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](engine.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md).

**REQ-272B0C4D5CAE9AD87DDC-R167-01.** Snapshot provider MUST enforce counted exact physical ReadBorrow identity and immutable view-relative traversal, never evaluate a typed comparator, mint Exhausted, or allow public release. Core public fence orders local End/Close/revocation with final transfer; provider backing guard drains afterward outside that fence. No independently changing provider authorization permitted in this Q0.

**TEST-272B0C4D5CAE9AD87DDC-R167-01 (NotRun; verifies REQ-272B0C4D5CAE9AD87DDC-R167-01).** NotRun: With a held old snapshot, provider presents exact opaque member order (-1,2,256 encoded by owner) without comparing bytes. Core Ends before finish then delays provider drain; exact old backing retained until drain but zero output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
