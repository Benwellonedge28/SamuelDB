---
document_id: "SDB-DOC-869558C0EE6070B79AA6"
title: "Rust contract: crates/samueldb-mvcc/src/visibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/visibility.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/visibility.contract.md"
implementation_path: "crates/samueldb-mvcc/src/visibility.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-869558C0EE6070B79AA6-9E73E878F3","REQ-869558C0EE6070B79AA6-53D0C7ED15","REQ-869558C0EE6070B79AA6-R150-01","REQ-869558C0EE6070B79AA6-R150-02","REQ-869558C0EE6070B79AA6-R159-01","REQ-869558C0EE6070B79AA6-R160-01"]
test_ids: ["TEST-869558C0EE6070B79AA6-2B1D6194EB","TEST-869558C0EE6070B79AA6-C5E10E3BB0","TEST-869558C0EE6070B79AA6-D1764D4AC7","TEST-869558C0EE6070B79AA6-R150-01","TEST-869558C0EE6070B79AA6-R150-02","TEST-869558C0EE6070B79AA6-R159-01","TEST-869558C0EE6070B79AA6-R160-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "da57818922bb9d92ca6f8f44d0094f018f78abc4928cddcc0fb9f4360e1664da"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6afdc64aae7dd520a68de9b31e4137c1fb62f5f5117655882c700873e3fd0e57"
paired_requirement_tests: [{"requirement":"REQ-869558C0EE6070B79AA6-R150-01","test":"TEST-869558C0EE6070B79AA6-R150-01","status":"NotRun"},{"requirement":"REQ-869558C0EE6070B79AA6-R150-02","test":"TEST-869558C0EE6070B79AA6-R150-02","status":"NotRun"},{"requirement":"REQ-869558C0EE6070B79AA6-R159-01","test":"TEST-869558C0EE6070B79AA6-R159-01","status":"NotRun"},{"requirement":"REQ-869558C0EE6070B79AA6-R160-01","test":"TEST-869558C0EE6070B79AA6-R160-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-mvcc/src/visibility.rs

**D1C seam:** D1C binds reads to a pinned catalog and committed frontier. A writer’s own overlay may produce Staged results; other snapshots never see them. Stable scan resumes against the pinned logical comparator, not encoded byte ordering. [D1C specification](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/visibility.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Snapshot, scope and ordered version chain produce latest eligible value or scoped absence.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply own staged changes and tombstones while honoring published frontier and present authorization.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
HistoryUnavailable distinguishes missing retained history from confirmed absence.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Read before and after a committed tombstone; only later snapshot sees absence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Native concurrent reader contract (R061)

For the base embedded profiles pin one immutable root/frontier/catalog tuple at admission through a short publication boundary. Qualified readers traverse independently; do not hold writer or provider I/O locks while serving a pinned read. The profile may advertise thread-safe shared database facade only when its full provider/type closure supports it; never add an unsafe Send/Sync implementation or route reads through a server as a substitute. An old root remains valid if its references, grant and authority are live; no scan silently changes root on stall. Slots remain scoped to one operation owner. Test deterministic R0/W/R1 overlap: hold R0 open while writer flushes and publishes; R0 reads old view incrementally, R1 sees coherent next view, neither pins an intermediate catalog/data pair. This does not admit multiple writers in D1C.

## MVCC visibility, version evidence and retention (R081)

Choose latest eligible committed version by the pinned frontier with own staged overlay only where that transaction is authorized. A selected tombstone suppresses all earlier values; an unretained interval with missing evidence is not a tombstone, and newer out-of-cut data does not establish scoped absence. A current denial never becomes permission from a retained historical row.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-008).

Select the latest authorized committed version at or below the exact pinned cut, plus own staged changes only when allowed. A later delete cannot hide an older retained reader's value merely because the display name still matches; current authorization can still prohibit disclosure. Compare policy omission to an unavailable prior-version extent.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: held pin, authorized object/key and optional owner’s matching overlay. Output: typed base/staged value, qualified absent result or refusal. First bind object at the pinned epoch; apply only overlay of the same write owner; otherwise return base visible at that coherent cut. A newer presence cannot be disclosed through a missing key at earlier cut. Qualified null differs from tombstone and property omission.

## Paired interface R092 · R13

[Integration rule R13](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r13) · [Counterpart](../../../crates/samueldb-mvcc/src/garbage_collection.contract.md).

R13 producer for mvcc/src/garbage_collection: communicate rooted version references including explicit tombstones, cut/scope and counted active reader ownership. Visible tombstone is not permission to delete older values still needed by verified pins. Fixture latest cut observes Missing through tombstone while earlier eligible reader retains exact value.

## Implementation acceptance R095-ROOT-16

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-16. Pin R at value k=7 before tombstone; new reader sees qualified Missing after delete while R still sees 7 if currently permitted. Revoke R's value permission and require nondisclosing refusal rather than a synthesized NotFound. Remove physical old member independently in negative fixture; unavailable historical evidence differs from authorized absent row at new cut.

## End-to-end schedule R100-T02-2

[Implementation schedule T02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t02) · [Step 1](../../../crates/samueldb-mvcc/src/version.contract.md#end-to-end-schedule-r100-t02-1) · [Step 3](../../../crates/samueldb-mvcc/src/garbage_collection.contract.md#end-to-end-schedule-r100-t02-3). Documentary acceptance only; not executed.

T02 · Step 2 of 3. R reads A at c5; a new authorized reader at c6 sees confirmed absence. Block just before R closes to hold its pin across a reclaimer pass. An unretained c3 is HistoryUnavailable, not evidence that K was absent then.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

In R100-T02 save pinned c5 and latest c6 observation side by side with the independent immutable version sequence. Check A at c5 and confirmed absence at c6. Separately ask for unretained c3 to distinguish HistoryUnavailable from absent. An unjustified newest-read fallback or changing c5 after tombstone is Fail regardless of visible row counts.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Take the engine-pinned cut, namespace authority and versions supplied by the version owner. Resolve own staged writes and covered tombstones against that cut, then return typed presence or absence to the caller; lacking protected history yields unavailable, not confirmed absence or a fallback newest version.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

With identity, current authorization and retained comparable cut established, a qualifying tombstone gives absence and an older eligible version stays visible to its older reader. Missing retained history is unavailable, and wrong scope refuses without disclosing existence. Drop only the failed read's transient borrow; a retry must reacquire the requested allowed cut, not return the newest value by default.

## Master clause reconciliation R117 M14-008

[Pinned master clause M14-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L706-L706) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-008). Reviewed-partial; design only, runtime NotRun.

A qualified caller sees its own applicable staged writes without publishing them to an overlapping old reader. Against a pinned cut, the latest eligible tombstone means absent; a lost dependency means HistoryUnavailable. Current disclosure must still permit returning a retained value; physical presence is not proof of visible scope.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V acceptance includes exact old/new publication visibility and current scope with no implied historical-retention or relational extras. A private staged write or tombstone must not leak across an old reader's frontier, and a foreign handle returns no rows. A failed comparable proof cannot silently select a different cut or claim data was absent.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use core/types/resource/error and the model of pinned cuts and exact versions carried by qualified inputs. MVCC does not import query, parser, transaction or concrete storage to choose authorization, reinterpret names or publish effects. Missing historical coverage is unavailable, not consultation of a different engine or implicit latest snapshot.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-VIEW-HANDOVER: Against one canonical key, record writer Get after Put, external reader Get before publication and fresh reader Get after it. Add Delete of the published value while the post-Put reader stays open; only fresh reads after Delete return absent. The fixture table is derived from a separate tiny logical history, not a re-query of the code under test.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L29: Native concurrent reader contract (R061) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L33: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L33: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-869558C0EE6070B79AA6-9E73E878F3 | 14 | requirement_group |
| REQ-869558C0EE6070B79AA6-53D0C7ED15 | 19 | requirement_group |
| TEST-869558C0EE6070B79AA6-2B1D6194EB | 24 | evidence_group |
| TEST-869558C0EE6070B79AA6-C5E10E3BB0 | 67 | evidence_group |
| TEST-869558C0EE6070B79AA6-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: scoped counted exact snapshot, admitted object/key and typed version-chain evidence from the same coherent root, and matching private overlay only when caller is that writer. Output: exact visible value or scoped absence, staged result or typed refusal. MVCC selects from admitted evidence, not query/cache/transaction authority.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [snapshot.contract.md](snapshot.contract.md) · [version.contract.md](version.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

### Normative behaviour and paired verification

**REQ-869558C0EE6070B79AA6-R150-01.** MUST first validate scope, incarnation, retained lease, object binding at pinned catalog and exact comparator profile. Select newest eligible committed version not after admitted frontier; apply only matching writer overlay and tombstone. Preserve explicit Null at an allowed field separate from missing/deleted key. Missing retained evidence is unavailable, not inferred absence or read at current head.

**TEST-869558C0EE6070B79AA6-R150-01 (NotRun; verifies REQ-869558C0EE6070B79AA6-R150-01).** NotRun: committed key k=v1 at cut 7; writer overlay puts v2 while external R7 remains. Writer resolves v2, R7 resolves v1. After commit at 8, fresh R8 sees v2; at cut 9 a tombstone hides key while R8 still sees v2. Foreign overlay, expired pin and omitted required version chain must not reveal current key or produce a successful NotFound.

**REQ-869558C0EE6070B79AA6-R150-02.** MUST preserve the qualified exact typed ordering/coverage for half-open range read and continuation. Cursor resumes only with unchanged transaction/overlay/lease tuple, object and admitted comparator. A successful private stage invalidates that writer’s earlier overlay cursor; unsuccessful staging leaves its prior valid state unless transaction is canceled.

**TEST-869558C0EE6070B79AA6-R150-02 (NotRun; verifies REQ-869558C0EE6070B79AA6-R150-02).** NotRun: Integer keys -1,2,256; page size 2 returns -1,2 then 256 in permitted ascending range. Writer stages 3 after the first page and tries stale cursor: refuse, not silently include 3. Old independent reader remains unchanged; an injected failed stage leaves prior writer generation and visible value unchanged.

### Applicability and open decisions

G1-V uses pinned immutable root and local own writes. Historical/recovered version chains, distributed and optional OCC scopes each require additional evidence; no persistent cursor, SQL collation, or provider authorization assumed.

**Open before D4:** Concrete range traversal and comparator evidence, output grant, sealed cursor token and cancellation checks remain to qualify; no runtime tests executed.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Visibility MUST distinguish verified durable from fully applied and must not expose partially applied transaction state. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-869558C0EE6070B79AA6-R159-01.** Visibility MUST distinguish verified durable from fully applied and must not expose partially applied transaction state.

**TEST-869558C0EE6070B79AA6-R159-01 (NotRun; verifies REQ-869558C0EE6070B79AA6-R159-01).** Crash after barrier with only one of two planned local versions prepared; neither becomes visible prior to verified coherent recovery.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Visibility MUST NOT publish a proposed schema or issued ID as committed solely on reservation durability. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-869558C0EE6070B79AA6-R160-01.** Visibility MUST NOT publish a proposed schema or issued ID as committed solely on reservation durability.

**TEST-869558C0EE6070B79AA6-R160-01 (NotRun; verifies REQ-869558C0EE6070B79AA6-R160-01).** Resolve reserve-only scope with fully validated ledger; Catalog read still yields no object; durable outcome remains unknown.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
