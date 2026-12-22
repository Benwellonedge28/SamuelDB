---
document_id: "SDB-DOC-EDBE7C6C48C0CAA08D42"
title: "Rust contract: crates/samueldb-mvcc/src/snapshot.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 162
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/snapshot.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/snapshot.contract.md"
implementation_path: "crates/samueldb-mvcc/src/snapshot.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EDBE7C6C48C0CAA08D42-813FFB0E44","REQ-EDBE7C6C48C0CAA08D42-6D2BA34116","REQ-EDBE7C6C48C0CAA08D42-R150-01","REQ-EDBE7C6C48C0CAA08D42-R150-02","REQ-EDBE7C6C48C0CAA08D42-R156-01","REQ-EDBE7C6C48C0CAA08D42-R156-02","REQ-EDBE7C6C48C0CAA08D42-R159-01","REQ-EDBE7C6C48C0CAA08D42-R160-01","REQ-EDBE7C6C48C0CAA08D42-R162-01"]
test_ids: ["TEST-EDBE7C6C48C0CAA08D42-A2E94225D0","TEST-EDBE7C6C48C0CAA08D42-C7CBFB83DF","TEST-EDBE7C6C48C0CAA08D42-BE4445D0AB","TEST-EDBE7C6C48C0CAA08D42-R150-01","TEST-EDBE7C6C48C0CAA08D42-R150-02","TEST-EDBE7C6C48C0CAA08D42-R156-01","TEST-EDBE7C6C48C0CAA08D42-R156-02","TEST-EDBE7C6C48C0CAA08D42-R159-01","TEST-EDBE7C6C48C0CAA08D42-R160-01","TEST-EDBE7C6C48C0CAA08D42-R162-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "21f86f0e66a634951a4df3cea0a380ecfd99e0a9888a3493bf66e5fe2a898852"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ac301b2ced3458228ae4ad4b56737764d4e32cb9daffc7f4d31048d95b11fa35"
paired_requirement_tests: [{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R150-01","test":"TEST-EDBE7C6C48C0CAA08D42-R150-01","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R150-02","test":"TEST-EDBE7C6C48C0CAA08D42-R150-02","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R156-01","test":"TEST-EDBE7C6C48C0CAA08D42-R156-01","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R156-02","test":"TEST-EDBE7C6C48C0CAA08D42-R156-02","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R159-01","test":"TEST-EDBE7C6C48C0CAA08D42-R159-01","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R160-01","test":"TEST-EDBE7C6C48C0CAA08D42-R160-01","status":"NotRun"},{"requirement":"REQ-EDBE7C6C48C0CAA08D42-R162-01","test":"TEST-EDBE7C6C48C0CAA08D42-R162-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-mvcc/src/snapshot.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/snapshot.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authoritative frontier plus authorization and quota produce a pinned snapshot lease.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind schema/comparator versions and retain dependencies until explicit release or qualified expiry.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SnapshotExpired reports the original pin unavailable instead of jumping to latest.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Expire a pinned snapshot and verify a resumed scan does not read newly committed rows.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## LOCAL-OCC1 immutable validation pin (R062)

A candidate's scoped proof binds incarnation, agreed descriptor generations/compare profile, live journal generation, open interval (S,H] and immutable retained lease. Keep old dependencies and required versions until exact terminal eligibility is resolved. Vacuum/compaction cannot discard them as ordinary maintenance while pinned. If policy stops or expires the grant before terminal admission, refuse additional effect; if it may already exist, resolve under original scope. Never accept a different journal incarnation with reused coordinates. Fixture paused validation and catalog-name reuse on a different object causes typed predecision refusal; cursor from old snapshot cannot be relabeled.

## Historical admission and cleanup fencing (R074)

Historical pin admission and floor changes use the same short authority fence. Admit only an exact current-retainable root/cut pair in the same store incarnation, descriptor and comparator, then issue a counted lease. A token is not a pin. Existing admitted child I/O keeps its counted reference despite parent cancellation or lease expiry until proven drained/fenced.

## MVCC visibility, version evidence and retention (R081)

Bind admission to the exact committed root/catalog view and its dependency pins before any child I/O. A receipt or cursor returned from the caller is a request to requalify, not proof the lease survived. A lease may block new use while an admitted child drains; do not release its last physical protection merely because the parent token expired.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-007), [M14-023](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-023), [M14-030](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-030).

Acquire snapshot cut and retention dependency together, validate scope and generation, and release partial pins on failed acquisition. Expiring a pin terminates use according to its qualified contract instead of moving readers to head. Interleave acquisition with floor advance and prove either an exact retained read or pre-effect refusal.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: authorized live operation basis and owner’s root/epoch/frontier tuple. Output: scoped counted read pin with exact retained dependency. In G1-V arbitrate capture with root swap, and create/release pin without publishing a half-observed tuple. If budget cannot own another pin, leave current root usable for already admitted readers and refuse the new request. Interleave capture immediately before/after swap in a deterministic fixture.

## Paired interface R089 · T03

[Integration rule T03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t03) · [Counterpart](../../../crates/samueldb-transaction/src/commit.contract.md).

T03 consumer of samueldb-transaction/src/commit: acquire the coherent complete publication tuple and counted lease under the same ordering used by the writer. Failed acquisition returns neither row nor cursor and releases only its own reservation. Concurrent reader is wholly before or after the DDL decision; a newer catalog lookup cannot be used to repair an older coherent pinned snapshot.

## Paired interface R093 · R06

[Integration rule R06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r06) · [Counterpart](../../../crates/samueldb-transaction/src/manager.contract.md).

R06 consumer paired with transaction/src/manager: create authorized coherent root/catalog/frontier pin through short boundary; old readers should release without waiting for current writer's durability completion if their own work has drained. Fault fixture acquire before/after winning swap; typed read tuple must use one generation and cannot observe a partially published commit. Native scheduling does not broaden which isolation declared profile qualifies.

## Implementation acceptance R094-ROOT-11

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-11. At publication of synthetic DDL from (epoch 2, frontier 6) to (epoch 3, frontier 7), take deterministically ordered readers immediately before and after the coherent root swap. First sees only prior descriptor; second can bind new stable object at epoch 3. No (2,7) or (3,6) appears. When retention grant is exhausted, new acquire fails before returning any pin, but old reader can still read its own eligible cut under current policy.

## End-to-end schedule R098-T02-3

[Implementation schedule T02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t02) · [Step 1](../../../crates/samueldb-resource/src/reservation.contract.md#end-to-end-schedule-r098-t02-1) · [Step 2](../../../crates/samueldb-transaction/src/commit.contract.md#end-to-end-schedule-r098-t02-2). Documentary acceptance only; not executed.

T02 · Step 3 of 3, verify own cut and release. Reader R0 pinned before swap reads old value until its eligible scope ends; R1 after swap reads successor. Scratch may release independently, leaving 10 occupied; old-root release after final old pin leaves 6 occupied. In cancel-before-swap run both authorized readers use old root and occupied returns to 4. Reject a late prior close event that would free successor root.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T02 sample the roots visible to readers pinned before and after the writer's protected swap. Confirm each reader sees a complete coherent root, and release the first while keeping the second pinned. Record independent root reference counts before cancellation and after each release; a mixed root, borrowed new snapshot or leaked retired reference fails this boundary.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Acquire exact coherent root/epoch/frontier evidence from the engine plus a paid retention hold before returning a read handle. Make the root and its pin indivisible from that handle's perspective, then release only its own hold when the borrower closes. Refuse missing or foreign proof; current head is not a substitute for the requested historical cut.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A proven coherent allowed cut can acquire its independent retention hold before returning a read handle. If the requested history is no longer retained, return unavailable rather than substituting the latest cut or confirmed absence. If an admitted handle is cancelled, release only the hold it owns; retry needs a freshly qualified explicit cut and cannot invalidate another reader's old root.

## Master clause reconciliation R117 M14-007

[Pinned master clause M14-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L705-L705) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-007). Reviewed-partial; design only, runtime NotRun.

Snapshot creation either returns one admitted immutable root/epoch/frontier and its exact retention ownership or returns no readable handle. A foreign identity or incomplete reserve fails before pin publication; a caller may explicitly open a fresh qualified snapshot, but no requested historical cut resolves by reading latest by default.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Coherent pinned reads are required for G1-V. Prove a counted old cut around one atomic writer publication, enforce exact instance ownership, and preserve retained capacity until the old reader actually releases. Mixed roots, silently replaced cuts or early pin release block the first build; keep any broader retained-history profile disabled independently.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

MVCC may use core/types/resource/error and exact root/cut evidence passed through the owning boundary. Do not depend directly on transaction to arbitrate a writer or on concrete storage to discover the latest root as substitute. Return a read handle only with matching coherent cut and its own legal pin.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-PIN-HANDOVER: Pause a reader immediately before pin acquisition and publish the relation from LV2 before releasing it. Contrast with a second reader pinned before publication. Preserve both pinned root/epoch/frontier tuples and name-binding observations; only complete pre- or post-switch tuples pass.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-011

**Wide value snapshot root.**

- **Input and exact expected result:** Pin R0 on an existing typed row with decimal 10^1000, then publish a full revised row whose value is 10^1000+1. R0 sees the former and a fresh R1 sees the latter. A handwritten admissible-state table has precisely two whole rows, never an intermediate prefix.
- **Scope, failure and reviewer evidence:** Use G1-V with enough admitted charge to construct the second coefficient. No claim of saved media or multi-writer isolation. Preserve epoch, frontier and independently decoded values for reviewer.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L105: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L81: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L31: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | L49: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L31: Historical admission and cleanup fencing (R074) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L35: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L35: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EDBE7C6C48C0CAA08D42-813FFB0E44 | 12 | requirement_group |
| REQ-EDBE7C6C48C0CAA08D42-6D2BA34116 | 17 | requirement_group |
| TEST-EDBE7C6C48C0CAA08D42-A2E94225D0 | 22 | evidence_group |
| TEST-EDBE7C6C48C0CAA08D42-C7CBFB83DF | 75 | evidence_group |
| TEST-EDBE7C6C48C0CAA08D42-BE4445D0AB | 111 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: admitted live owner scope, generation, exact immutable data root and matching catalog epoch/frontier, typed descriptor/comparator identity, current authorized quota and cancellation. Output: counted lease bound to that coherent tuple, or precise refused/expired status; opaque caller tokens are not leases. Transaction/memory engine owns publication, security owns current authorization and Resource owns grant accounting.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [retention.contract.md](retention.contract.md) · [commit.contract.md](../../samueldb-transaction/src/commit.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md).

### Normative behaviour and paired verification

**REQ-EDBE7C6C48C0CAA08D42-R150-01.** MUST acquire coherent root/catalog/frontier and counted retained ownership within the same short ordering boundary as publication or qualified admission-floor advancement. Do not independently resample coordinates; acquire effective scope and resource validity before exposing any row, sublease or cursor. Under G1-V only the actual live incarnation and read/writer base cut qualify.

**TEST-EDBE7C6C48C0CAA08D42-R150-01 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R150-01).** NotRun: interleave read acquisition at root swap (frontier 4/epoch 1 → 5/2 after an admitted create). Each read yields either exact old tuple or exact new tuple; injected retained-budget refusal exposes no lease, cursor or row and leaves preexisting reader pin counts unchanged. Record owner roots and counters independently of returned handle.

**REQ-EDBE7C6C48C0CAA08D42-R150-02.** MUST prevent new use after expiry, revoke or close, but account for existing admitted child references until actually drained/fenced. In optional LOCAL-OCC1 keep journal generation, scope/descriptor fingerprint, S-exclusive/H-inclusive coverage and immutable validation lease alive through the owner terminal gate. Never substitute head, duplicate lease, or release unrelated protection.

**TEST-EDBE7C6C48C0CAA08D42-R150-02 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R150-02).** NotRun: historical profile pauses admitted child using cut 4, expires parent, then advances head and admission floor to 5. Resumed parent gets scoped SnapshotExpired, no cut-5 cursor. Child counted protection survives until proven drain; delayed duplicate close cannot decrement cut-5 pin. Separately qualified OCC candidate loses journal generation before terminal and refuses without presenting stale evidence.

### Applicability and open decisions

Volatile reference is one process-local snapshot model. Qualified historical leases, distributed frontier, branch and LOCAL-OCC1 are separate gated semantics; no restart-persistent pin or durable receipt inferred. This module does not resolve unknown transaction effects.

**Open before D4:** Safe Rust root/pin synchronization, resource grant ownership and exact public lease representation need implementation review. Actual races, close/fault injection and OCC coverage tests NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### MVCC boundary to concrete volatile pin registry

MVCC consumes exact owner-qualified opaque ReadPin and stamp from the memory provider; it does not introduce an alternative pin registry or root mutex. The provider computes and holds the one synchronized dependency record; MVCC validates provenance and scoped owner context before selecting versions or releasing rows. A raw SnapshotStamp describes cut, not ownership. Child cursor/borrow registration occurs in provider registry before access and records private exact root/pin/borrow IDs with checked counts; no public token cloning. Read admission and commit publication compare at the same gate; whichever wins selects whole stamp, never separately sampled root/catalog/frontier. Scope/deadline/cancel evidence checked on acquisition and output, stale/closed parent cannot authorize new delivery. An existing child protection survives closing parent until exact drain; resources return through the originating reservation owner, not via guessed decrement. G1-V only; no historical or OCC activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [visibility.contract.md](visibility.contract.md) · [retention.contract.md](retention.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md).

**REQ-EDBE7C6C48C0CAA08D42-R156-01.** MVCC MUST consume provider-owned counted pin witness for the exact coherent stamp and must not mint a separate lease from raw stamp/coordinates.

**TEST-EDBE7C6C48C0CAA08D42-R156-01 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R156-01).** NotRun — Capture stamp S from R7 without actual live pin; retire R7 and publish R8. Attempt reconstruct lease from S; refuse, no new root charge or read of R8.

**REQ-EDBE7C6C48C0CAA08D42-R156-02.** MVCC MUST preserve qualified existing child protections until provider confirms drain and suppress stale output after parent closure.

**TEST-EDBE7C6C48C0CAA08D42-R156-02 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R156-02).** NotRun — Admit cursor copying a documented bounded chunk, close parent before output and advance current root. Cursor result refused, old root charge remains until counted child drains, then release once.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Snapshot MUST pin one verified local cut and cannot select a later catalog epoch from a separate candidate. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EDBE7C6C48C0CAA08D42-R159-01.** Snapshot MUST pin one verified local cut and cannot select a later catalog epoch from a separate candidate.

**TEST-EDBE7C6C48C0CAA08D42-R159-01 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R159-01).** Reader opens while slot swap is pending; it either preserves qualified prior cut or waits/refuses, never mixes epochs.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. MVCC snapshot MUST remain a logical selected-frontier read while preserving the independent retention evidence needed by the checkpoint owner. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-EDBE7C6C48C0CAA08D42-R160-01.** MVCC snapshot MUST remain a logical selected-frontier read while preserving the independent retention evidence needed by the checkpoint owner.

**TEST-EDBE7C6C48C0CAA08D42-R160-01 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R160-01).** Two snapshots at logical position zero differ by one standalone reservation; neither exposes a new user object, yet physical coverage differs.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**REQ-EDBE7C6C48C0CAA08D42-R162-01.** An H1-ID1 snapshot MUST preserve a logical read-only F/E view and a separate verified allocation coverage bound; its earlier reserve-only evidence advances H only and later private extent verification cannot expose future entries.

**TEST-EDBE7C6C48C0CAA08D42-R162-01 (NotRun; verifies REQ-EDBE7C6C48C0CAA08D42-R162-01).** NotRun: Select a synthetic cut at reservation 2 followed by reservation 3 and commit. Project H=2 and unchanged logical frontier; neither later existence nor writer authorization visible.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
