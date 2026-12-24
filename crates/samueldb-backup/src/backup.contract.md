---
document_id: "SDB-DOC-23FE265EA3EED52C6DF5"
title: "Rust contract: crates/samueldb-backup/src/backup.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/backup.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/backup.contract.md"
implementation_path: "crates/samueldb-backup/src/backup.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-23FE265EA3EED52C6DF5-9E73E878F3","REQ-23FE265EA3EED52C6DF5-53D0C7ED15","REQ-23FE265EA3EED52C6DF5-R154-01","REQ-23FE265EA3EED52C6DF5-R154-02","REQ-23FE265EA3EED52C6DF5-R160-01","REQ-23FE265EA3EED52C6DF5-R162-01","REQ-23FE265EA3EED52C6DF5-R163-01"]
test_ids: ["TEST-23FE265EA3EED52C6DF5-2B1D6194EB","TEST-23FE265EA3EED52C6DF5-054E306228","TEST-23FE265EA3EED52C6DF5-65BCA1FC25","TEST-23FE265EA3EED52C6DF5-R154-01","TEST-23FE265EA3EED52C6DF5-R154-02","TEST-23FE265EA3EED52C6DF5-R160-01","TEST-23FE265EA3EED52C6DF5-R162-01","TEST-23FE265EA3EED52C6DF5-R163-01"]
referenced_requirement_ids: ["F19","F58","F64","F75"]
prior_document_sha256: "a980d710dbfde0904a51525e93f27299c27f9d2179a69c0c42c94c25dc084d9e"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eca4a5cb5405d07c96938a1ece3350ed6ab4602f70aeadea9f57637ffc71f5b3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-23FE265EA3EED52C6DF5-9E73E878F3","REQ-23FE265EA3EED52C6DF5-53D0C7ED15"],"dependency":["TEST-23FE265EA3EED52C6DF5-65BCA1FC25"],"verification":["TEST-23FE265EA3EED52C6DF5-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-23FE265EA3EED52C6DF5-R154-01","test":"TEST-23FE265EA3EED52C6DF5-R154-01","status":"NotRun"},{"requirement":"REQ-23FE265EA3EED52C6DF5-R154-02","test":"TEST-23FE265EA3EED52C6DF5-R154-02","status":"NotRun"},{"requirement":"REQ-23FE265EA3EED52C6DF5-R160-01","test":"TEST-23FE265EA3EED52C6DF5-R160-01","status":"NotRun"},{"requirement":"REQ-23FE265EA3EED52C6DF5-R162-01","test":"TEST-23FE265EA3EED52C6DF5-R162-01","status":"NotRun"},{"requirement":"REQ-23FE265EA3EED52C6DF5-R163-01","test":"TEST-23FE265EA3EED52C6DF5-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/backup.rs

**D1C-B1 seam:** Freeze one qualified source cut; copy the empty active header under exclusion and pin exact immutable objects while exporting. Do not poll a mutable active WAL during copy. [B1 specification](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/backup.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized plan, required WAL interval and quota produce staged job and published manifest.

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin consistent frontier, copy immutable objects, verify key/access and continuity, then publish manifest only.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
BackupIncomplete never marks copied but unverified data immediately restorable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Kill while verifying and observe job resumable but not Published.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Shared backup bytes and independent archive authority (R076)

Separate candidate byte reuse from publication of a verified scoped archive. Seal all independent logical references after backing verification and retain holder pins through publication resolution. A missing shared member prevents the entire archive's readiness; a concurrently expired unrelated archive cannot qualify its proposed successor.

## Portable archive and independently witnessed drills (R078)

After publication reply loss reopen exact original authorized archive intent and verify expected immutable footer and destination generation. Alias now showing different bytes is SourceChanged. Do not recapture a new cut and claim original publication succeeded.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Backup execution receives currently authorized plan, exact cut lease and quota; output private stage or independently published artifact receipt. Freeze inventory and destination before copying, preserve source pins through bounded verified transfer, and check destination policy/identity again before publication. Expire unadmitted plans without source effects; unresolved publish retains operation identity. Fixture archive copy completed at an old destination epoch cannot bind itself automatically to a replacement alias.

## Paired interface R090 · B10

[Integration rule B10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b10) · [Counterpart](../../../crates/samueldb-backup/src/incremental.contract.md).

B10 consumer of backup/src/incremental only when H1 expressly admitted: acquire exact base/extent and destination grants, verify independently copied cumulative bytes and fresh no-overwrite result, then report published extent distinct from staging and restore. Preserve old valid extent and same original attempt if new publication unknown. Fixture grant failure after source verification cannot mutate existing authorized H1 or manufacture coverage beyond prior published terminal boundary.

## Implementation acceptance R096-STORAGE-04

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CAPTURE-PLAN-TOCTOU: qualify a current named plan, then revoke its exact destination permission after copy and before conditional publish. Do not produce archive receipt merely because private copy verifies; preserve its scoped attempt only if effect might have been handed off and clean known-private objects after drain. A control that retains both source pin and authorized destination can publish once, with no live-source mutation beyond applicable normal checkpoint behavior.

## End-to-end schedule R099-S08-2

[Implementation schedule S08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s08) · [Step 1](../../../crates/samueldb-backup/src/distributed_cut.contract.md#end-to-end-schedule-r099-s08-1) · [Step 3](../../../crates/samueldb-backup/src/verification.contract.md#end-to-end-schedule-r099-s08-3). Documentary acceptance only; not executed.

S08 staged job, phase 2: consume properly bound cut and scoped destination grant, stage exact approved artifact privately, requalify destination before conditional publication. Fault grant revoked after verification but before publication authorization; known private stage cannot be labelled live backup. Lost publication proof retains exact attempt and destination evidence; control published named qualified artifact still does not equal restore/drill.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: for synthetic local B1 capture/export observe exact source pin, scope-specific destination grant, verified stage identity and owner-issued publication result. Independent trace revokes destination grant after complete staged pack but before publish. Correct pack cannot become a published receipt; new alias or cleanup of a potentially published artifact is no-go. Drain copied-source borrowers without reverting source checkpoint.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume the scoped snapshot capture lease, eligible destination custody and exact expected archive work plan; acquire bounded output lease before copying any source member, then pass private verified candidate to the qualified publication path. The job facade reports unresolved attempts and completed receipts separately. Cut proof cannot replace custody, and lost publication never permits recapture at a new cut or deletion of the intended destination.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified private pack plus current destination grant permits submitting fresh named publication, not recording a published backup. Revoked grant before handoff is known refusal with only never-published stage cleanup; reply lost after possible publication preserves original receipt identity and destination scope for backup owner Resolve. Do not recapture newer source or overwrite possibly adopted destination to retry.

## Master clause reconciliation R118 M23-006

[Pinned master clause M23-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1125-L1125) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-006). Reviewed-partial; design only, runtime NotRun.

When optional H1 backup job receives archived-WAL evidence, distinguish privately verified sealed members from a proven published extent before announcing its terminal coverage. Report only up to the last proved artifact boundary, not source live frontier or a later seal observed after private copy. If publication is unresolved, the job must bind resolution to exact source enrollment, extent and intended destination; do not recapture another cut to settle the older public coverage claim.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: B1 job requires independently verified synthetic local D1C cut and fresh authorized destination before staging, and required exact publication/barriers before reporting completed archive. Revoked grant before effect stops private copy; lost publication after possible effect preserves destination attempt for owner Resolve. Requalify original intended exact artifact under current authorization; do not recapture a new cut as the same backup.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: BackupJob composes approved checkpoint, WAL, StoragePort, recovery and scoped security grants, not concrete native stores, migration or transaction internals. Receive exact verified source cut and destination authorization rather than infer either from job metadata. Unknown publish keeps original job identity and protected pins, with no new source capture or self-authored recovered state substituting qualified published archive.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet B1-DESTINATION-REVOKED, NotRun: exact valid source/cut and verified private pack, then revoke destination grant before qualified publish. Independent control demonstrates same artifact under unchanged grants; negative must not publish, reuse an existing alias or switch to another scope. Reviewer inspects recorded grant epoch and actual storage effect trace, including cleanup of proven private stage after borrowers drain.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-23FE265EA3EED52C6DF5-9E73E878F3 | 14 | requirement_group |
| REQ-23FE265EA3EED52C6DF5-53D0C7ED15 | 19 | requirement_group |
| TEST-23FE265EA3EED52C6DF5-2B1D6194EB | 24 | evidence_group |
| TEST-23FE265EA3EED52C6DF5-054E306228 | 61 | evidence_group |
| TEST-23FE265EA3EED52C6DF5-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Backup execution receives currently authorized plan, exact cut lease and quota; output private stage or independently published artifact receipt. Freeze inventory and destination before copying, preserve source pins through bounded verified transfer, and check destination policy/identity again before publication. Expire unadmitted plans without source effects; unresolved publish retains operation identity. Fixture archive copy completed at an old destination epoch cannot bind itself automaticall […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Pin consistent frontier, copy immutable objects, verify key/access and continuity, then publish manifest only.; existing IDs REQ-23FE265EA3EED52C6DF5-9E73E878F3, REQ-23FE265EA3EED52C6DF5-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Dependency boundary: BackupJob composes approved checkpoint, WAL, StoragePort, recovery and scoped security grants, not concrete native stores, migration or transaction internals. Receive exact verified source cut and destination authorization rather than infer either from job metadata. Unknown publish keeps original job identity and protected pins, with no new source capture or self-authored recovered state substituting qualified published archive.; existing IDs TEST-23FE265EA3EED52C6DF5-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: Failure decision: verified private pack plus current destination grant permits submitting fresh named publication, not recording a published backup. Revoked grant before handoff is known refusal with only never-published stage cleanup; reply lost after possible publication preserves original receipt identity and destination scope for backup owner Resolve. Do not recapture newer source or overwrite possibly adopted destination to retry. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: Worksheet B1-DESTINATION-REVOKED, NotRun: exact valid source/cut and verified private pack, then revoke destination grant before qualified publish. Independent control demonstrates same artifact under unchanged grants; negative must not publish, reuse an existing alias or switch to another scope. Reviewer inspects recorded grant epoch and actual storage effect trace, including cleanup of proven private stage after borrowers drain.; existing IDs TEST-23FE265EA3EED52C6DF5-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-23FE265EA3EED52C6DF5-9E73E878F3, REQ-23FE265EA3EED52C6DF5-53D0C7ED15 and existing verification identifiers TEST-23FE265EA3EED52C6DF5-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized plan and required WAL interval/quota -> private staged backup and exact verified manifest publication.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [archive.contract.md](archive.contract.md) · [snapshot.contract.md](snapshot.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-23FE265EA3EED52C6DF5-R154-01.** Backup job MUST retain original job identity across interrupted publication and resolve uncertainty through original receipt.

**TEST-23FE265EA3EED52C6DF5-R154-01 (NotRun; verifies REQ-23FE265EA3EED52C6DF5-R154-01).** NotRun: Lose reply after manifest owner publication; reopen same job and query same receipt; no second publication.

**REQ-23FE265EA3EED52C6DF5-R154-02.** Backup job MUST release unused charges without dropping source pins still required by unfinished copy or verification.

**TEST-23FE265EA3EED52C6DF5-R154-02 (NotRun; verifies REQ-23FE265EA3EED52C6DF5-R154-02).** NotRun: Cancel verification after copied segment has retained dependent reader; no Published status, pin survives until dependent cleanup.

### Applicability and remaining decisions

Backup orchestrates capture; WAL/checkpoint/recovery owners control original evidence.

**Open before D4:** Publication protocol and durable-cancellation evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Mode-3 backup candidate MUST remain unqualified until its selected cut proves exact H, all allocation entries and required physical chain; existing B1 encoding is not activated or modified. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-23FE265EA3EED52C6DF5-R160-01.** Mode-3 backup candidate MUST remain unqualified until its selected cut proves exact H, all allocation entries and required physical chain; existing B1 encoding is not activated or modified.

**TEST-23FE265EA3EED52C6DF5-R160-01 (NotRun; verifies REQ-23FE265EA3EED52C6DF5-R160-01).** Archive an otherwise complete logical cut while dropping one reserve-only extent; refuse verified same-scope cut.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-23FE265EA3EED52C6DF5-R162-01.** Backup MUST capture one same-writer authorized F/E/policy/H cut and independently verify physical coverage and complete ordered allocation entries, including reserve-only and aborted scopes, before producing a qualified candidate. Return a read-only capsule or typed refusal, never a writer capability.

**TEST-23FE265EA3EED52C6DF5-R162-01 (NotRun; verifies REQ-23FE265EA3EED52C6DF5-R162-01).** NotRun: Match logical totals at F=0 for clean genesis and a reserve-only store; only the latter requires H=2 plus one exact evidence entry, with reserve-only original result unknown.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Backup MUST demand current release authorization plus complete pinned membership, expected outcome witnesses and any applicable allocation-ledger evidence from its selected protected profile; otherwise withhold release. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-23FE265EA3EED52C6DF5-R163-01.** Backup MUST demand current release authorization plus complete pinned membership, expected outcome witnesses and any applicable allocation-ledger evidence from its selected protected profile; otherwise withhold release.

**TEST-23FE265EA3EED52C6DF5-R163-01 (NotRun; verifies REQ-23FE265EA3EED52C6DF5-R163-01).** Candidate with complete visible rows and correct member totals lacks required allocation-history evidence: refuse publication, do not infer it from live IDs.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 238 — Detached B1/H1 exact reference fixture

Actual private fixture serializer assembles byte-complete B1 header and ordered original exact member bytes with registered forwarded member/bundle digests, checks resulting full parse and independent snapshot expectation before handing back charged private bytes. No destination, actual capture lease, publication, overwrite, file barrier, receipt or authority. Wrong recomputed empty-state digest refuses even with self-consistent pack hashes; no live backup claim.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — Exact retained-source archive observation

Rev239 assemble_reopened_b1 uses only retained original bytes through existing read-only StorageApi source seam and independent expected media/cut, verifies complete assembled archive and rechecks same source before exposure. Refuses missing original bootstrap/current, wrong expected state, stale actual physical view or nonempty unqualified typed state. Local separately composed actual native fixture produced exact independent 2009-byte Doc80 bundle H2/F0/E0 and refused stale CURRENT.B, wrong media/fence and state digest. No actual backup publication, destination creation or writer authority.


## Revision 240 — Exact typed B1 state observation

Rev240 assemble_reopened_typed_b1 privately assembles actual retained original mode3 member bytes and then calls exact typed verification against same-source accepted Checkpoint proof; no unqualified nonempty fallback. The existing reserve-only path remains restricted. Actual separately selected Native fixture uses two catalog descriptors, two live final rows, eight terminal outcomes, three allocations, F6/E2/H4 and exact original seal coverage WAL7 ordinal27; state digest matches independent literal 4ef391dfde2f377219f259e40cf45a6362a20dc53ca6e58ab10f6a5889fca98c. No live backup source-pin authority or output destination.
