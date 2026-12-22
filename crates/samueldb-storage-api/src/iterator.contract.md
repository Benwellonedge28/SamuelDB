---
document_id: "SDB-DOC-14FA4B971F08AD9857FD"
title: "Rust contract: crates/samueldb-storage-api/src/iterator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 170
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/iterator.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/iterator.contract.md"
implementation_path: "crates/samueldb-storage-api/src/iterator.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-14FA4B971F08AD9857FD-813FFB0E44","REQ-14FA4B971F08AD9857FD-6D2BA34116","REQ-14FA4B971F08AD9857FD-R150-01","REQ-14FA4B971F08AD9857FD-R150-02","REQ-14FA4B971F08AD9857FD-R155-01","REQ-14FA4B971F08AD9857FD-R158-01","REQ-14FA4B971F08AD9857FD-R163-01","REQ-14FA4B971F08AD9857FD-R167-01","REQ-14FA4B971F08AD9857FD-R170-01"]
test_ids: ["TEST-14FA4B971F08AD9857FD-A2E94225D0","TEST-14FA4B971F08AD9857FD-8B424E012D","TEST-14FA4B971F08AD9857FD-988B5DEC8E","TEST-14FA4B971F08AD9857FD-R150-01","TEST-14FA4B971F08AD9857FD-R150-02","TEST-14FA4B971F08AD9857FD-R155-01","TEST-14FA4B971F08AD9857FD-R158-01","TEST-14FA4B971F08AD9857FD-R163-01","TEST-14FA4B971F08AD9857FD-R167-01","TEST-14FA4B971F08AD9857FD-R170-01"]
referenced_requirement_ids: ["F03","F09","F49","F79","P099"]
prior_document_sha256: "2dc39df72798f92904fd02fefb88e0ccb946f972dc5616820b3383affeecb681"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9d558e921a8c3f3179ea0fbe33746f74d1dbd93ebefdcea6876f2ef881806886"
paired_requirement_tests: [{"requirement":"REQ-14FA4B971F08AD9857FD-R150-01","test":"TEST-14FA4B971F08AD9857FD-R150-01","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R150-02","test":"TEST-14FA4B971F08AD9857FD-R150-02","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R155-01","test":"TEST-14FA4B971F08AD9857FD-R155-01","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R158-01","test":"TEST-14FA4B971F08AD9857FD-R158-01","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R163-01","test":"TEST-14FA4B971F08AD9857FD-R163-01","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R167-01","test":"TEST-14FA4B971F08AD9857FD-R167-01","status":"NotRun"},{"requirement":"REQ-14FA4B971F08AD9857FD-R170-01","test":"TEST-14FA4B971F08AD9857FD-R170-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/iterator.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/iterator.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Snapshot handle and typed key bounds produce budgeted ordered chunks.

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind comparator, direction and generation; release exactly one owned pin on terminal state.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PreconditionFailed rejects a cursor bound to another store or comparator.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Traverse equal-prefix keys in reverse, cancel mid-chunk, and observe pin release.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound storage and immutable B-tree publication (R080)

Bind continuation to exact cut, direction, bounds, comparator and last total-order position. Advance only after complete delivery at the declared boundary; equal key prefixes crossing pages neither duplicate nor skip occurrences. Failed advance is not exhaustion.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-037), [M12-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-038).

Report locality for qualified scans as scoped aggregate ranges and reuse at a pinned layout, with point/range/direction classes distinct. Samples must identify comparator/profile and cutoff; a reverse traversal should not be recast as random access merely because physical offsets decrease. Do not log raw keys or promote a recommendation from omitted observations.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Iterator admission takes an owning scoped root pin and comparator-qualified interval with explicit direction. Check the interval before constructing its starting position, emit only a completely validated bounded chunk, and advance from the exact delivered total-order position. Terminal exhaustion, cancellation and errors close the owned cursor without freeing child I/O protection early. Fixture a failed middle chunk cannot turn into EOF or an advanced continuation.

## Paired interface R092 · P02

[Integration rule P02](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p02) · [Counterpart](../../../crates/samueldb-storage-btree/src/engine.contract.md).

P02 consumer of provider iterator context from storage-btree/src/engine for that optional qualified provider: accept snapshot, scope, comparator and direction only as one bound context, then validate complete bounded chunks before advancing delivered position. Close ownership exactly once without retiring active provider borrows. Fixture successor root with identical comparator and last key cannot resume the paused original if the original pin is unavailable; return scoped expiry/refusal rather than implicitly re-snapshot.

## Implementation acceptance R095-STORAGE-06

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DELIVERED-POSITION: under fixed scoped pin and typed order, interrupt a fully decoded chunk before caller delivery. Producer-local staged position cannot be accepted as caller continuation; retry resumes at last proved delivered position subject to scope. Position following a delivered batch may advance without duplication. Cancellation discards staged batches, releases owned resources after drain and does not consume sibling pins.

## End-to-end schedule R101-S03-3

[Implementation schedule S03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s03) · [Step 1](../../../crates/samueldb-storage-api/src/config.contract.md#end-to-end-schedule-r101-s03-1) · [Step 2](../../../crates/samueldb-storage-api/src/instance.contract.md#end-to-end-schedule-r101-s03-2). Documentary acceptance only; not executed.

S03 observed delivery, phase 3: operate bounded cursor over exact G-admitted root and interval; inject replacement before next page delivery. Existing counted pin uses old comparator/order and progresses only after complete verified delivery. New resume using no longer retainable old token fails without seeking latest; only independently qualified G+1 opens its own cursor. Cancellation drains just its child handles before releasing root charge.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: in a qualified immutable provider fixture trace decode cursor, last actually delivered total-order position, root pin ID and credit separately. Interrupt after private batch decode but before caller delivery, and calculate resume independently from last delivered expected key. Skipping undisclosed entries, silently jumping to a later pinned generation, or early child pin release blocks acceptance. Exact delivered batch and drain control must progress and release once.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: providers supply counted exact scoped root and comparator context under existing port ownership; storage-api defines bounded chunks and continuation/evidence requirements, not a provider-specific seek implementation. Validate parameters before scheduling and advance only on complete delivered chunk. Expose no unqualified snapshot reuse or semantic conversion; lost old root refuses rather than opening newest available provider position.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: delivered full ordered chunk advances exact pinned continuation; privately decoded but failed output does not advance caller cursor. Expired or mismatched pin refuses and releases only its drained borrow. Resume demands still eligible original scope or separately labeled new read, never implicit latest snapshot. Failure does not convert partial range into successful EOF or change another consumer's position.

## Master clause reconciliation R120 M14-030

[Pinned master clause M14-030](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L732-L732) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m14-030). Reviewed-partial; design only, runtime NotRun.

Snapshot pin ownership must remain counted while delivered view or child I/O still borrows it, even when parent iterator cancellation expires fresh reads. Resume evidence is not itself a new pin; admit it only by requalifying original cutoff and counted dependencies. A late callback from closed iterator can release only its owned lifetime, never another reader sharing identical snapshot contents.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: bounded scan may enter the named G1-V volatile or qualified synthetic D1C read profile only with exact authorized root pin, comparator and typed range. Lost pin or unproved complete delivery keeps continuation disabled rather than emitting successful EOF or choosing latest. Requalify original cutoff and scoped delivered position through owner; drain child reads before refunding the old pin.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: stable meaning comes from encoding/core and scope/pin ownership from supplied qualified provider and resource seam; no importing native, B-tree or CDC internals for resume. Expired/mismatched pinned position fails exact read, not an excuse to seek latest or repair sparse ranges. Provider end-of-range is good only after expected ordered delivery closes, and never establishes absolute cross-provider history.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet DECODED-NOT-DELIVERED, NotRun: privately decode ordered range chunk at original pinned root, fault before it is proved delivered and retry same qualified continuation. Independent selected-key oracle expects last delivered position unchanged and no skipped keys or fresh latest cut. Reviewer sees decoded extent versus actual handoff and draining of only current child borrowers; full completed control advances exactly once.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-013

**D1c typed scan numeric not bytes.**

- **Input and exact expected result:** D1C typed Integer keys [-2^128,-1,0,2^128,2^128+1] and requested inclusive -1, exclusive 2^128+1 yield [-1,0,2^128] in ascending numeric order. With page size 2 resume after 0 and deliver 2^128 only.
- **Scope, failure and reviewer evidence:** Review exact pinned comparator and continuation across two delivered batches. Invalidated overlay or wrong typed bound refuses, never raw full-CV1 sort or resume into later scope; no arbitrarily large scan allocation promise.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/iterator.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-14FA4B971F08AD9857FD-813FFB0E44 | 12 | requirement_group |
| REQ-14FA4B971F08AD9857FD-6D2BA34116 | 17 | requirement_group |
| TEST-14FA4B971F08AD9857FD-A2E94225D0 | 22 | evidence_group |
| TEST-14FA4B971F08AD9857FD-8B424E012D | 61 | evidence_group |
| TEST-14FA4B971F08AD9857FD-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Read cursor consumes one owned authorized immutable provider/root pin (or transaction-scoped current private overlay in G1-V), exact object/comparator/type, half-open bounds, direction/profile, operation scope plus finite page/work grant. Returns complete ordered page or typed refusal and a continuation tied to exact delivered total-order position; no logical visibility or comparator definition originates here.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md) · [engine.contract.md](engine.contract.md) · [instance.contract.md](instance.contract.md) · [error.contract.md](error.contract.md).

### Normative behaviour and paired verification

**REQ-14FA4B971F08AD9857FD-R150-01.** MUST qualify cursor against exact retained root, scope, bounds, comparator and direction before materializing page. Continue only from the completely emitted prior boundary under same generation; preserve stable total order and distinct equal-prefix keys without skip/duplicate. In minimum G1-V only defined ascending scan is admitted; reverse/other operators need named profile.

**TEST-14FA4B971F08AD9857FD-R150-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R150-01).** In G1-V scan exact integer keys -1,2,256 with page limit 2: complete pages [-1,2] then [256]. Publish key 3 under another writer after initial read; old cursor still returns only pinned 256. Reuse continuation with another transaction, different bounds/comparator or changed overlay generation: refuse, no newer values leak. A separately qualified reverse run is not baseline acceptance.

**REQ-14FA4B971F08AD9857FD-R150-02.** MUST treat failed or interrupted next page as failure, not EOF or successful partial page; never advance a reusable delivered continuation across undelivered records. On termination release exactly the cursor’s owned pin after child I/O drains; parent snapshot or another cursor retains its distinct lease.

**TEST-14FA4B971F08AD9857FD-R150-02 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R150-02).** In eligible ordered provider fixture keys aa,ab,ac, limit 1, return aa then inject short read/invalid page for ab. Report failure, do not say end or produce continuation after ab. Cancel this cursor while second cursor shares same immutable root; first own pin released after drain, second can read its own page and old root remains held.

### Applicability and open decisions

Type comparator and MVCC/transaction cursor visibility stay with governing owners. G1-V typed ascending bound semantics are admitted; later COW range proofs and reverse traversal require distinct qualification. No arbitrary opaque cursor serialization or durable scan continuation.

**Open before D4:** Exact total-order continuation representation and page delivery, pin/cancel ownership mechanism and profile-specific traversal support require source and conformance review.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

The G1-V storage iterator validates the effective page capacity before acquiring range data. If the applicable requested/effective page capacity is zero, refuse the scan at this boundary using the existing typed invalid/budget partition, with no produced page or advancing continuation; do not attempt to establish emptiness by reading unadmitted range bytes. A positive-capacity successful empty page is permitted only with an independently established complete empty range. This is operational admission, not a semantic limit on total result count. Typed bound comparison/order stays with the model/control profile and no new error code is asserted here.

Controlling design references: [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-14FA4B971F08AD9857FD-R155-01.** The G1-V iterator MUST refuse zero effective page capacity before range access and MUST NOT emit EOF, empty success or continuation advance as a substitute.

**TEST-14FA4B971F08AD9857FD-R155-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R155-01).** NotRun: under a pinned root containing one eligible key, request effective page capacity zero; verify no range-read hook, no cursor advancement, no successful empty result and unchanged existing pin; rerun with positive permitted capacity and inspect the exact one key.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

On an authorized live G1-V scan with supported profile, honor native checkpoint ordering first. A proved explicit requested page-size zero or malformed typed bound is InvalidValue; a valid positive request whose effective admitted page capacity is zero is ResourceExhausted. Neither performs a range lookup or advances a continuation. Wrong-incarnation/scope is Denied before validating bounds; known same-transaction overlay generation stale is StaleCursor after scope proof. A valid positive capacity returns complete ordered page, with More only for established continuation and Complete for proven exhaustion under the authorized pinned logical range; a failed/incomplete physical member read cannot become an empty Complete page. No persistent cursor serialization or reverse scan.

Controlling design references: [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [engine.contract.md](engine.contract.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-14FA4B971F08AD9857FD-R158-01.** A G1-V iterator MUST map explicit malformed zero request separately from zero effective grant, and MUST NOT treat insufficient work as EOF or stale cursor as wrong-scope disclosure.

**TEST-14FA4B971F08AD9857FD-R158-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R158-01).** NotRun: authorized populated range with explicit zero page size -> InvalidValue, positive requested page with zero effective grant -> ResourceExhausted, both zero range-access hooks; same-scope stale overlay cursor -> StaleCursor, foreign stale token -> Denied.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Conditional protected physical iterators expose only independently authorized immutable range observations within one selected authority/root. Preserve exact covered prefix, scope and incomplete status; no skipping unreadable authenticated records or reporting completion from logical counts. Owner validates allocation continuity. No protected data, derived counters, later receipt existence or raw provider state emitted beyond current authorized read scope. Cancel releases only iterator-owned buffers/pins, not retained evidence required by another owner.

Controlling design references: [batch.contract.md](batch.contract.md) · [engine.contract.md](engine.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md).

**REQ-14FA4B971F08AD9857FD-R163-01.** MUST preserve incomplete physical coverage under bounded iteration without silently dropping reserve-only observations.

**TEST-14FA4B971F08AD9857FD-R163-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R163-01).** Proposed NotRun: synthetic range observations 1 and 3 present while range 2 unavailable; report incomplete and no qualified authenticated prefix even if visible rows are unchanged.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Independent feasibility verdict, documentary only: existing R157 G1-V immutable scoped member inventory and associated opaque borrow/drain fit Q0 without a new storage edge or format. Core is sole logical final-transfer fence; physical backing guard is not an authorization authority. Proposal does not activate Q0 or change existing baseline selectors.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](engine.contract.md) · [batch.contract.md](batch.contract.md).

**REQ-14FA4B971F08AD9857FD-R167-01.** Q0 adaptation MUST keep private continuation bound to the original child and independent coverage position; capacity-limited stops are More only after valid progress, and last page requires qualified exact physical end plus independent logical validation. An exact multiple-of-capacity may end on a full page only if full coverage is known separately.

**TEST-14FA4B971F08AD9857FD-R167-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R167-01).** NotRun: Use four valid rows with capacity two. The first full page is More; terminal is permitted at second only with exact independent end proof. Inject interruption before fourth-row completion: not Last/Exhausted and no result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate candidate for the restricted local volatile two-role join on an already admitted G1-V Read. No modification to existing single-source Q0 semantics, broader SQL-J1 LIMIT/ORDER BY/D1C alternatives, physical providers, layouts, graph or build/runtime selection. One Core final release authority, no public cursor.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [state.contract.md](../../samueldb-transaction/src/state.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-14FA4B971F08AD9857FD-R170-01.** Iterator carrier consumed by the local join MUST preserve exact originating physical child and coverage position; Trusted Transaction adapter adds distinct role and current original outer ordinal to its own proof, without requiring provider join knowledge. A capacity stop, reopened view and repeated ordinal cannot reuse EOF or Drained from another child.

**TEST-14FA4B971F08AD9857FD-R170-01 (NotRun; verifies REQ-14FA4B971F08AD9857FD-R170-01).** NotRun: With a full capacity-sized page and no proved end, request another exact page; compare replay2 against same-root replay1 exact EOF. End proof from replay1 cannot discharge replay2 even if counts and bytes agree.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
