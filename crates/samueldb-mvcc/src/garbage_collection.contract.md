---
document_id: "SDB-DOC-7447D7FB7E2275C83553"
title: "Rust contract: crates/samueldb-mvcc/src/garbage_collection.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/src/garbage_collection.rs"
contract_level: 4
design_path: "crates/samueldb-mvcc/src/garbage_collection.contract.md"
implementation_path: "crates/samueldb-mvcc/src/garbage_collection.rs"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7447D7FB7E2275C83553-813FFB0E44","REQ-7447D7FB7E2275C83553-6D2BA34116","REQ-7447D7FB7E2275C83553-R150-01","REQ-7447D7FB7E2275C83553-R150-02","REQ-7447D7FB7E2275C83553-R159-01","REQ-7447D7FB7E2275C83553-R160-01","REQ-7447D7FB7E2275C83553-R223-01"]
test_ids: ["TEST-7447D7FB7E2275C83553-A2E94225D0","TEST-7447D7FB7E2275C83553-1865E8E7DD","TEST-7447D7FB7E2275C83553-3557EC113F","TEST-7447D7FB7E2275C83553-R150-01","TEST-7447D7FB7E2275C83553-R150-02","TEST-7447D7FB7E2275C83553-R159-01","TEST-7447D7FB7E2275C83553-R160-01","TEST-7447D7FB7E2275C83553-R223-01"]
referenced_requirement_ids: ["F12","F13","F65","P099"]
prior_document_sha256: "898006f20fe56df24696f21408f565374d7ee1962546499d66a475c4e1f52f40"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c98abb6e651cf8b6096b5e08cfda2d39944b82b423e9ef64e52c384c75e84d23"
paired_requirement_tests: [{"requirement":"REQ-7447D7FB7E2275C83553-R150-01","test":"TEST-7447D7FB7E2275C83553-R150-01","status":"NotRun"},{"requirement":"REQ-7447D7FB7E2275C83553-R150-02","test":"TEST-7447D7FB7E2275C83553-R150-02","status":"NotRun"},{"requirement":"REQ-7447D7FB7E2275C83553-R159-01","test":"TEST-7447D7FB7E2275C83553-R159-01","status":"NotRun"},{"requirement":"REQ-7447D7FB7E2275C83553-R160-01","test":"TEST-7447D7FB7E2275C83553-R160-01","status":"NotRun"},{"requirement":"REQ-7447D7FB7E2275C83553-R223-01","test":"TEST-7447D7FB7E2275C83553-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-mvcc/src/garbage_collection.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-mvcc/src/garbage_collection.rs` · **Owner:** [mvcc authority](../../../docs/implementation/crates/mvcc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../../docs/implementation/features/F12.md), [F13](../../../docs/implementation/features/F13.md), [F65](../../../docs/implementation/features/F65.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified manifest, retained pins and ordered verified data/evidence → bounded recovery or repair step

This file operates inside the mvcc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use only qualified redundant history; quarantine ambiguity; never reclaim live pins or invent a commit

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Historical admission and cleanup fencing (R074)

Plan by immutable object and owner generation, not path. Mark DetachedPending only when attachment is closed and authoritative dependency closure proves zero surviving source roots, child users or registered external dependencies. Unknown inventory, old eligible authority slot or unresolved root decision blocks reclamation.

## MVCC visibility, version evidence and retention (R081)

Enumerate dependencies using immutable generations and count shared descendants across all retained roots, including maintenance or recovery roots eligible under their authority. Detaching the older of two owners does not make a still-shared child eligible. A missing or incomplete dependency inventory blocks reclamation and preserves charged scope.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-029](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-029).

Derive reusable identity set from exact current roots, eligible historical pins and publication/erase restrictions. Uncertain removal is not a refund or proof of a completed erasure; require idempotent resolution against the same immutable object. A later occupant at the same pathname cannot inherit an old collection request.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With roots G4 and G5 sharing physical child X, make G4 detach while G5 remains eligible. Collect other detached object Y as positive control; no provider destruction attempt for X or refund of its charge. Make G5 retirement indeterminate or omit its dependency witness and repeat: unknown still prevents X collection. Record root membership, immutable child identity, detach barrier, provider completion and accounting under separate test observation keys.

## Paired interface R092 · R13

[Integration rule R13](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r13) · [Counterpart](../../../crates/samueldb-mvcc/src/visibility.contract.md).

R13 consumer of mvcc/src/visibility: require no eligible root/proof dependency on precise immutable version before reclaim submission, including old readers and verify/backup context. Current Hidden or unavailable is not evidence of absent history. Test confirmed detach of unrelated object frees its charge while historical live-reader predecessor remains retained even after current policy denies disclosure.

## Implementation acceptance R096-ROOT-16

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C16. Detach root predecessor G which shares X with still-active root H and separately held backup. Reclaim permitted detached Y as positive control; ensure zero removal attempts on X and no released X budget. When both live H and backup finish, revalidate actual absence from all required roots before advancing reclaim. Ambiguous provider delete remains quarantined until scoped resolution.

## End-to-end schedule R100-T02-3

[Implementation schedule T02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t02) · [Step 1](../../../crates/samueldb-mvcc/src/version.contract.md#end-to-end-schedule-r100-t02-1) · [Step 2](../../../crates/samueldb-mvcc/src/visibility.contract.md#end-to-end-schedule-r100-t02-2). Documentary acceptance only; not executed.

T02 · Step 3 of 3. Compute reclamation from all active owner floors. Keep A while R is pinned, including when another session releases an unrelated pin. Release R and re-evaluate a fresh fence; reclaim only if no other protection remains and future allowed reads still preserve the tombstone semantics. Missing floor evidence yields no reclamation.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

In R100-T02 capture the actual owner set of protection floors, reclaim proposal and post-run retained references. Persist A while R pins c5; a backup pin precludes reclamation after R closes if it still spans the relevant version. Missing-floor control must produce zero reclaim and no history invention. An empty in-memory reader list alone does not qualify GC.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Collect active reader, branch and backup protections from their respective owners before constructing any eligible retire set. Recheck the complete current owner-bound fence immediately before delegating physical reclaim. Unknown or changing protection keeps the previous references alive; a proposal or a closed reader alone does not authorize freeing old history.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Complete current protection view permits reclaim only for members outside every legal floor when owner and fence still match. If a late reader, branch or backup hold appears, abort or re-evaluate the old proposal without reclaiming those members. Unknown protection retains data; retry only with a new complete floor and do not drop someone else's pin, fabricate history, or claim prior reclaim succeeded.

## Master clause reconciliation R118 M14-029

[Pinned master clause M14-029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L731-L731) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-029). Reviewed-partial; design only, runtime NotRun.

The first GC eligibility calculation can form a candidate but may not free data until exact current scope, all owner holds and the authoritative root/floor are rechecked. A lost backup or branch observation is unknown rather than zero holds; weak lease evidence blocks destruction. Known stale candidates may clean their own temporary metadata without affecting history.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Qualify destructive historical reclamation only behind current owner evidence and matching checked floor at the actual reclaim boundary. An expired read alone cannot prove no branch or backup borrows. If the actual deletion boundary or remaining holders cannot be observed, keep destruction disabled; an eligible candidate is not runtime reclamation proof.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

MVCC can compute a protected-set proposal using core/types/resource/error and existing scoped version/retention owners, not concrete storage, backup or WAL dependencies. Physical delete authority remains the qualified provider through the existing handoff. With an incomplete retention view keep data and refuse rather than guessing no borrowers.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet HISTORICAL-SHARED-OWNER-DRAIN, NotRun: named optional cleanup scope has one exact object referenced by active history reader, retained backup and independently eligible root. Script release in order and hide one inventory response before detachment. Independent graph oracle blocks zero-reference result until every qualified owner actually gone; reviewer retains generation-bound detach/removal traces and no reuse or credit under unknown evidence. No generic cleanup activation from G1-V.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L27: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Historical admission and cleanup fencing (R074) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Observability | L31: MVCC visibility, version evidence and retention (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7447D7FB7E2275C83553-813FFB0E44 | 12 | requirement_group |
| REQ-7447D7FB7E2275C83553-6D2BA34116 | 17 | requirement_group |
| TEST-7447D7FB7E2275C83553-A2E94225D0 | 22 | evidence_group |
| TEST-7447D7FB7E2275C83553-1865E8E7DD | 65 | evidence_group |
| TEST-7447D7FB7E2275C83553-3557EC113F | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: complete current scoped protection graph by immutable root/object generations, authoritative detached/fence evidence, child users and registered external dependencies. Output: candidate protected set and DetachedPending eligibility for qualified provider; no direct delete, recovery publish or storage ownership.

Controlling and related design paths: [mvcc.md](../../../docs/implementation/crates/mvcc.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md) · [MVCC.md](../../../docs/transactions/MVCC.md) · [retention.contract.md](retention.contract.md) · [vacuum.contract.md](vacuum.contract.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

### Normative behaviour and paired verification

**REQ-7447D7FB7E2275C83553-R150-01.** MUST enumerate dependencies across every surviving live, historical, maintenance and recovery owner, count shared immutable descendants and preserve all candidates if required ownership inventory is unknown. DetachedPending only after attachment closed and zero actual dependencies proved; detaching one root does not imply shared child eligibility.

**TEST-7447D7FB7E2275C83553-R150-01 (NotRun; verifies REQ-7447D7FB7E2275C83553-R150-01).** NotRun: G8 and retained G7 reference X, only G7 references Y. Detach G7; X remains protected by G8 while Y is candidate only if all other ownership proved absent. Remove G8 dependency observation without proving its retirement: X remains blocked. Independent reference graph verifies no X removal or charge release.

**REQ-7447D7FB7E2275C83553-R150-02.** MUST revalidate generation/fence, exact immutable identity and full protected dependency closure before handoff to provider. A late admitted backup/branch/history pin before detach invalidates old proposal; an unresolved root decision keeps candidates protected until authoritative resolution. Cleanup is no authority to invent receipt or root state.

**TEST-7447D7FB7E2275C83553-R150-02 (NotRun; verifies REQ-7447D7FB7E2275C83553-R150-02).** NotRun: compute eligible candidate Z at generation 12, admit late backup pin before attachment fence closes, then invoke stale plan: no detachment/deletion. Retry after verified release and new complete graph generation 13 permits exact Z proposal, not publication or physical removal. Lost decision after original handoff leaves held charge and original identity fenced.

### Applicability and open decisions

Local G1-V can retire unreferenced immutable objects only through actual owner/drop semantics. Optional durable GC/recovery inventories consume qualified owner protections; provider performs actual cleanup, not MVCC.

**Open before D4:** Need actual immutable dependency enumeration and owner-bound detach/remove handoff, completeness proof and stress/crash fixtures under qualified profiles; no D4/runtime.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. GC MUST defer each object while any independently qualified required reference remains. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-7447D7FB7E2275C83553-R159-01.** GC MUST defer each object while any independently qualified required reference remains.

**TEST-7447D7FB7E2275C83553-R159-01 (NotRun; verifies REQ-7447D7FB7E2275C83553-R159-01).** A candidate qualifies successor with no reader pin but a live outcome ref; GC retains the outcome object.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. GC MUST report only conservative detachment eligibility; missing exact successor tuple/origin or any unknown independent pin blocks eligibility. No destructive reclamation is required or qualified. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-7447D7FB7E2275C83553-R160-01.** GC MUST report only conservative detachment eligibility; missing exact successor tuple/origin or any unknown independent pin blocks eligibility. No destructive reclamation is required or qualified.

**TEST-7447D7FB7E2275C83553-R160-01 (NotRun; verifies REQ-7447D7FB7E2275C83553-R160-01).** New checkpoint carries H=2 and count1 but omitted origin for 02; retain old reserve WAL even when all view pins closed.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-7447D7FB7E2275C83553-R223-01.** Pure mode3 assessment borrows original independently admitted complete successor tuple and allocation-origin tuple evidence without assigning a new byte format. A missing successor, missing/empty/mismatched origin or any unknown/present reader, child, writer, backup, outcome, range or uncertain custody protection retains original. All inspections are metered, and even positive result is eligible for original owner review only, not detachment, destruction, refund or replay authorization.

**TEST-7447D7FB7E2275C83553-R223-01 (verifies REQ-7447D7FB7E2275C83553-R223-01).** Exact origin02 required even when all pins closed; no successor, omitted origin and each independent uncertain/live protection retain. Scoped fixture only, actual checkpoint and reclamation NotRun. Actual integrated evidence is recorded separately.
