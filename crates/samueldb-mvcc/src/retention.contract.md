---
document_id: "SDB-DOC-08BBC1A10C30D8BB46B2"
title: "Rust contract: crates/samueldb-mvcc/src/retention.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 162
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/retention.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/retention.contract.md"
implementation_path: "crates/samueldb-mvcc/src/retention.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-08BBC1A10C30D8BB46B2-813FFB0E44","REQ-08BBC1A10C30D8BB46B2-6D2BA34116","REQ-08BBC1A10C30D8BB46B2-R150-01","REQ-08BBC1A10C30D8BB46B2-R150-02","REQ-08BBC1A10C30D8BB46B2-R156-01","REQ-08BBC1A10C30D8BB46B2-R156-02","REQ-08BBC1A10C30D8BB46B2-R157-01","REQ-08BBC1A10C30D8BB46B2-R159-01","REQ-08BBC1A10C30D8BB46B2-R160-01","REQ-08BBC1A10C30D8BB46B2-R162-01"]
test_ids: ["TEST-08BBC1A10C30D8BB46B2-A2E94225D0","TEST-08BBC1A10C30D8BB46B2-C7CBFB83DF","TEST-08BBC1A10C30D8BB46B2-BE4445D0AB","TEST-08BBC1A10C30D8BB46B2-R150-01","TEST-08BBC1A10C30D8BB46B2-R150-02","TEST-08BBC1A10C30D8BB46B2-R156-01","TEST-08BBC1A10C30D8BB46B2-R156-02","TEST-08BBC1A10C30D8BB46B2-R157-01","TEST-08BBC1A10C30D8BB46B2-R159-01","TEST-08BBC1A10C30D8BB46B2-R160-01","TEST-08BBC1A10C30D8BB46B2-R162-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "fc8a7a45b84c814cbc6b6cedbc2862fbf7dc706400ef220de0282027fde10946"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e2267b8df896c96b2995a2bb0635ce1c598c77ea10128a79c4d9f7823a138e4a"
paired_requirement_tests: [{"requirement":"REQ-08BBC1A10C30D8BB46B2-R150-01","test":"TEST-08BBC1A10C30D8BB46B2-R150-01","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R150-02","test":"TEST-08BBC1A10C30D8BB46B2-R150-02","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R156-01","test":"TEST-08BBC1A10C30D8BB46B2-R156-01","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R156-02","test":"TEST-08BBC1A10C30D8BB46B2-R156-02","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R157-01","test":"TEST-08BBC1A10C30D8BB46B2-R157-01","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R159-01","test":"TEST-08BBC1A10C30D8BB46B2-R159-01","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R160-01","test":"TEST-08BBC1A10C30D8BB46B2-R160-01","status":"NotRun"},{"requirement":"REQ-08BBC1A10C30D8BB46B2-R162-01","test":"TEST-08BBC1A10C30D8BB46B2-R162-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-mvcc/src/retention.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/retention.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Active readers, outcomes, CDC, backups and replicas produce a safe minimum reclaim frontier.

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Treat unknown or protected bounds conservatively and apply no wall-clock override to live pins.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RetentionBlocked leaves required history intact.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Advance all pins except CDC at position 20 and verify no eligible reclaim past that floor.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Historical admission and cleanup fencing (R074)

Track offered history floor, previously admitted exact pinned roots, and independent receipt/WAL/backup/replica/CDC/hold dependencies separately. Atomically publish the new compaction root and admission floor after revalidating dependency revisions. A late pin either wins before publication and preserves coverage or loses explicitly without opening previous bytes.

## Exact-cut materialized view selection (R075)

Keep materialized stripe roots retained separately by visible live/history manifests and existing read pins. Do not reclaim when current head changes while earlier reader remains. If the old exact cut is not retainable for new admission, use qualified same-cut base or refuse, never select a nearby cut to mask retention.

## MVCC visibility, version evidence and retention (R081)

Track demands in their native coordinate domains until the owner supplies an exact mapping. A retained terminal receipt can outlive the corresponding row version or share its logical coordinate with other receipts; a minimum row frontier is not a receipt cutoff. Unknown or unmapped required demand blocks affected reclamation, not the retention of unrelated scopes.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-027](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-027), [M14-032](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-032).

Measure separately the retained bytes held by the lowest cut and those not attributable to an individual dependency, without double billing when pins overlap. Report scoped blockers and policy limits; deny or expire according to declared session policy rather than extending retention silently. A configured lease expiry removes only the owner-established pin after actual reader release semantics.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M13-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m13-001), [M14-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-020), [M14-045](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045).

Supply retention demands to the owning reclamation coordinator by exact lineage and coordinate type. A higher logical read floor does not supersede a durable outcome or archive dependency at an earlier physical terminal position. Apply conservative retention where mapping is unavailable; no provider deletes authority bytes based solely on elapsed time or a single aggregate counter.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: live root, retired immutable roots and counted pin dependencies. Output: retained accounting and retirement eligibility, not deletion authority. Gate retirement on zero eligible dependencies and ownership release. In a fixture two precommit readers share predecessor retention; close one and confirm retained cost remains, close the last and release only predecessor's applicable charge. For D1C keep required receipt/window coverage separate from row pin visibility.

## Paired interface R091 · M06

[Integration rule M06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m06) · [Counterpart](../../../crates/samueldb-mvcc/src/branch_base.contract.md).

M06 consumer of mvcc/src/branch_base: track retained branch dependency independently from live root or backup scope; retiring the branch drops only its own lease after allowed readers drain. Reject reaping the exact base while a recovered eligible branch still depends on it. Check that expired cut cannot silently rebind to newer head or release another authorized branch's pin.

## Implementation acceptance R094-ROOT-12

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-12. Two readers and an independently authorized backup pin retain exact predecessor root X after successor Y wins. Release R1 then R2: zero refund of the retained shared dependency while backup pin remains. Release backup and verify exact predecessor storage eligibility only once, with new root untouched. Late provider removal uncertainty retains charge or quarantine until known; the exact classification is not a physical erasure certificate.

## End-to-end schedule R098-T08-2

[Implementation schedule T08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t08) · [Step 1](../../../crates/samueldb-mvcc/src/branch_base.contract.md#end-to-end-schedule-r098-t08-1) · [Step 3](../../../crates/samueldb-mvcc/src/vacuum.contract.md#end-to-end-schedule-r098-t08-3). Documentary acceptance only; not executed.

T08 · Step 2 of 3, count shared dependency. Eligible branch B and separately authorized backup C retain original P. Close B while C active; current writes and earlier aggregate estimates cannot collapse C's pin. Distinguish retired branch references from actual eligible physical dependency, and document that a rejected unactivated branch never releases another owner's grant.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T08 save owner-specific branch B and backup C holds against the same required base. Close only B, then run a protection-plane check from the storage owner. C still forbids reclaim; C's coverage is not established by a surviving B handle or an aggregate counter. Check each release once and mark Incomplete if the test cannot attribute both holds.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume independent exact protections from reader, branch and archive/backup owners under a common comparable floor. Attach/release each hold by owner before producing a current retention view for reclamation. A matching root ID in an unrelated scope or a missing owner does not prove that no retaining dependency remains.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An exact lawful owner may acquire or release its own hold. If another reader, branch or archive remains or coverage is unknown, keep history protected and return separate ownership evidence. Closing one session does not allow a delete request to be replayed as release of another. A new complete owner-floor observation is prerequisite for a reclamation attempt.

## Master clause reconciliation R117 M14-027

[Pinned master clause M14-027](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L729-L729) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-027). Reviewed-partial; design only, runtime NotRun.

Retain historical dependencies under their independent owners rather than one unscoped count. A branch release does not erase a backup's hold for the same root; need the complete comparable owner set before any reclaim proposal. Report retained and released ownership separately even when the same target generation is named by multiple scopes.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Broader history/branch/backup reclamation is separately qualified beyond ordinary G1-V short read pins. Prove independent overlapping holds and exact releases from each authority, including keeping backup coverage after a branch closes. Missing or incomparable retained-owner evidence blocks the broader retention/reclaim claim; retain protected history.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Hold owner-scoped charged dependencies using approved resource/core/type/error inputs. Backup, branch, CDC and storage authorities pass applicable facts through owning boundaries; MVCC does not import those higher layers directly to repair missing retention evidence. Unknown protected-set coverage keeps data reachable and no vacuumer receives reclaim authority.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-RETENTION-HANDOVER: Pin the same historical root with two readers and fill the grant until a successor cannot reserve. Capture accounted root bytes by owning pin lifetime; dropping one of the two cannot reclaim that root, dropping the last permits reclaim and an otherwise identical retry. Keep this fixture separate from scheduling-time latency.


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
| Dependencies | L81: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L51: Implementation handoff R085 | Review section |
| Concurrency | L27: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Historical admission and cleanup fencing (R074) | Review section |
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
| REQ-08BBC1A10C30D8BB46B2-813FFB0E44 | 12 | requirement_group |
| REQ-08BBC1A10C30D8BB46B2-6D2BA34116 | 17 | requirement_group |
| TEST-08BBC1A10C30D8BB46B2-A2E94225D0 | 22 | evidence_group |
| TEST-08BBC1A10C30D8BB46B2-C7CBFB83DF | 75 | evidence_group |
| TEST-08BBC1A10C30D8BB46B2-BE4445D0AB | 111 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: immutable live/retired root identities, counted leases and owner-proved dependencies in their native coordinate domains (reader, backup, replica, outcome, CDC, WAL/replay, holds where qualified). Output: scoped minimum reclaim/protected-set proposal and retained accounting facts; this is not provider delete permission.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [403-r062-native-concurrent-writer-profile.md](../../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [snapshot.contract.md](snapshot.contract.md) · [garbage_collection.contract.md](garbage_collection.contract.md) · [vacuum.contract.md](vacuum.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

### Normative behaviour and paired verification

**REQ-08BBC1A10C30D8BB46B2-R150-01.** MUST separate offered history-admission floor from currently held immutable dependencies. Under G1-V retain old-root charges while any eligible pin or child remains; charge shared ownership once according to existing Resource accounting. Atomically revalidate late history pin against floor advancement under a common authority fence; no expiry or newest root alone releases physical ownership.

**TEST-08BBC1A10C30D8BB46B2-R150-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R150-01).** NotRun: P1/P2 pin predecessor R4 sharing one retained cost; successor R5 publishes. Close P1, observe no R4 credit; P2 expires while admitted child is active, still no credit. Only proven last child drain releases retired applicable cost once. Separate qualified history acquisition interleaves a new R4 pin with floor advance and proves either retention or pre-effect refusal.

**REQ-08BBC1A10C30D8BB46B2-R150-02.** MUST keep independent protection demands in exact coordinate domains and never infer receipt/WAL/backup fate from row frontier. Unknown or incomparable affected dependencies block affected reclamation; preserve predecessor versions and tombstones needed by retained cuts. Do not widen blocked scope to unrelated permitted objects or use elapsed time to bypass protection.

**TEST-08BBC1A10C30D8BB46B2-R150-02 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R150-02).** NotRun: qualified durable provider offers row floor 50, CDC cut 20 and unresolved original receipt history in separate physical terminal domain. No reclaim beyond mapped protected CDC dependency, and receipt-related history retained even if rows are logically eligible; unmap receipt coordinate and require RetentionBlocked for affected members only. An unrelated independently complete scope can still propose retirement.

### Applicability and open decisions

G1-V retire local immutable roots on real ownership drain; durable historical floor, outcome/CDC/replica/legal-hold dependencies are qualified extensions. No actual compaction/physical deletion or retention policy decision made here.

**Open before D4:** Owner-supplied coordinate mappings, exact accounting/deduplication and cross-owner protection completeness must be approved; physical retire/cleanup and concurrency fixtures NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V concrete retention accounting boundary

Local memory retention authority is exact provider root inventory, not numeric frontier minimum alone. Current designation, nonclosed registered pin and still-undrained borrow are independent dependencies, scoped by incarnation and checked root ID. A retired slot qualifies for detachment only when no actual dependencies remain and no private installation/uncertain ownership exists. Under the single provider mutex move eligible payload into externally dropping cleanup-owned value; mark slot unavailable for new lookup, retain its charge and old ID in cleanup record. Dispose outside gate and acknowledge exact resource ticket once; physical slot index may be reused only under fresh ID and independently reserved capacity. A closed pin may retain child borrowers; current root not reclaimable with count zero. MVCC observes retirement eligibility and exact evidence but provider owns actual memory disposal; resource owner owns charge refund. No durable floor, VACUUM/backup/CDC history or orphan deletion from G1-V.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-08BBC1A10C30D8BB46B2-R156-01.** Local retention MUST require zero exact dependencies and retired status before detach, then acknowledge charge release only after actual disposal through exact ticket.

**TEST-08BBC1A10C30D8BB46B2-R156-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R156-01).** NotRun — Pin old root twice, retire it and End first, then End second with child paused. No detach until child drains; inject cleanup pause afterward and verify charge stays held until payload disposal.

**REQ-08BBC1A10C30D8BB46B2-R156-02.** Slot index reuse MUST not permit a delayed refund or stale dependency to affect new root identity.

**TEST-08BBC1A10C30D8BB46B2-R156-02 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R156-02).** NotRun — Retire R30 at index 3, dispose and acknowledge ticket 30; create R31 at index 3 and replay cleanup ACK 30. R31 stays charged and current.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

When computing eligibility, include each still-accounted registered pin record regardless of its no-new-use/closed flag, each still-registered child borrow, the writer's base pin record, current designation and any private/uncertain custody. The flag stops admission/output; it is not itself release. The same provider gate owns exact record removal and checked edge decrement; closed parent with outstanding children stays protected, and the last child drain enables one provider removal of both eligible records according to actual registered identities. No MVCC arithmetic may independently drop that parent count or refund charge early. Eligibility proof precedes detachment; ticket remains held until actual outside-gate payload disposal and owner acknowledgment. Do not reclaim current root even if no external pins.

Controlling design references: [snapshot.contract.md](../../samueldb-storage-memory/src/snapshot.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-08BBC1A10C30D8BB46B2-R157-01.** Retirement MUST count every still-accounted pin/borrow record regardless of closed flag and MUST release only after exact registered removal and actual disposal.

**TEST-08BBC1A10C30D8BB46B2-R157-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R157-01).** NotRun: retired root has closed parent pin record and one outstanding child; run retention scan before drain, no detach/no refund. Drain child then remove parent exactly once, dispose detached payload outside lock, acknowledge ticket once; repeated stale callback cannot refund successor slot.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Retention MUST keep logical snapshot, physical replay coverage and scoped outcome eligibility as separate coordinates. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-08BBC1A10C30D8BB46B2-R159-01.** Retention MUST keep logical snapshot, physical replay coverage and scoped outcome eligibility as separate coordinates.

**TEST-08BBC1A10C30D8BB46B2-R159-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R159-01).** Two checkpoints at position zero differ by one verified abort; releasing reader pin does not retire that open retry window.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Retention MUST treat complete verified allocation-ledger coverage as separate from MVCC cut and outcome-window retirement; releasing a retry window cannot erase a burned allocation in this initial candidate. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-08BBC1A10C30D8BB46B2-R160-01.** Retention MUST treat complete verified allocation-ledger coverage as separate from MVCC cut and outcome-window retirement; releasing a retry window cannot erase a burned allocation in this initial candidate.

**TEST-08BBC1A10C30D8BB46B2-R160-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R160-01).** Closed window retires an eligible outcome but its aborted allocation 02 remains represented at next checkpoint.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**REQ-08BBC1A10C30D8BB46B2-R162-01.** Retention MUST keep archive-member pins and exact allocation-ledger retention independent of MVCC read pin and retry window; expiration of one does not retire another or authorize destructive reclaim.

**TEST-08BBC1A10C30D8BB46B2-R162-01 (NotRun; verifies REQ-08BBC1A10C30D8BB46B2-R162-01).** NotRun: Expire the retry window and close the logical snapshot while archive still owns one allocation-evidence pin. Retain that member and burn evidence, no destructive operation.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
