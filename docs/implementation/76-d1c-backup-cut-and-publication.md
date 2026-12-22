---
document_id: "SDB-DOC-D8B475ECFE01F4329814"
title: "D1C-B1 backup cut and publication"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/76-d1c-backup-cut-and-publication"
contract_level: 3
design_path: "docs/implementation/76-d1c-backup-cut-and-publication.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D8B475ECFE01F4329814-R160-01"]
test_ids: ["TEST-D8B475ECFE01F4329814-R160-01"]
referenced_requirement_ids: ["F19"]
prior_document_sha256: "e8667790e57f99cfaae1ab5d57806f013d77d26e23b0082ab0cb90f91334541e"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6c6284aad65e79422717c13ea86eb963ab5d2ed90785c711b5887b2e6278da91"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D8B475ECFE01F4329814-R160-01","test":"TEST-D8B475ECFE01F4329814-R160-01","status":"NotRun"}]
---

# D1C-B1 backup cut and publication

**Revision 055:** [Scoped design refinement](370-r055-backup-restore-depth.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](346-r051-wal-checkpoint-contract.md); applies only to the named first profiles.

**Revision 020 follow-on:** [H1](93-d1c-h1-archive-coverage.md) optionally extends a verified B1 with sealed history. The B1 bytes, exact-cut and relocation rules are unchanged.

**Revision 014 candidate, synthetic local D1C only.** This is the first concrete subset of [F19 backup and PITR](features/F19.md). B1 is a **full checkpoint archive at one exact cut**, not online backup, continuous shipping, historical PITR, encrypted backup, protected storage or disaster recovery certification. It adds no disk mode to [D1C](70-d1c-typed-embedded-profile.md) and does not change D1/D1C WAL and manifest layouts.

## Operations and evidence

| Operation | Inputs | Successful result and limit |
|---|---|---|
| Capture | Qualified mode-2 source, scoped backup authority, exact store, exclusive writer admission, requested deadline and budget | Immutable cut lease: store, manifest generation and payload digest, committed position, catalog/policy epochs, receipt coverage and resource pins. No completed-archive claim. |
| Export | Live cut lease, fresh destination slot, authorized local custody | Published B1 archive descriptor, total bytes, bundle digest and state digest; source unchanged by copying. Capture itself may publish a normal checkpoint. |
| Verify | Completed bundle by exact expected digest, same provider/trust profile, temporary resource grant | VerifiedArchive (structure + required storage + semantics). It is not a writable database or a restore drill result. |
| InspectRestore | Verified archive, independent scratch handle, authorized expected state/cut | Read-only state receipt and scoped lookup support. No writer, new transactions or outward intents. |
| PreparePromotion | Verified read-only target and separate authorized exclusive migration plan | Eligibility result only. Make writable only under [promotion contract](79-d1c-restore-and-promotion.md). |

The authority that hands over the archive digest must be independently trusted for the intended backup. SHA-256 and CRC32C do not authenticate a hostile source or establish freshness. An unattended test harness can pin a fixture’s digest independently; accepting a checksum retrieved from the same untrusted archive is structural verification only.

## Capture algorithm

1. Acquire an existing qualified source writer fence and prevent new write transactions from beginning. Let accepted decisions settle or fence and recover. A canceled operation already past the durability boundary must resolve or remain unknown; a backup may not suppress its WAL evidence. If any uncertainty makes the required authoritative chain unprovable, abort capture.
2. Select the latest *current* verified committed horizon under the writer. A caller requesting a different horizon receives UnsupportedTarget in B1; snapshot labels/timestamps cannot stand in for a verified cut. Capture catalog and policy under the same pin. Include receipt high-water coverage after the last acknowledged commit, including any intervening terminal aborts. Do not try to label a backup by commit position alone.
3. Complete a full D1C semantic checkpoint: every live row exactly once, complete catalog, authorized eligible outcomes, required retained sealed WAL objects and chain anchor. Outcome checkpoint covers the last verified physical frame of the required covered WAL prefix; no copied frame may require replay *after* the selected cut. If any preexisting active WAL has frames, use qualified rotation and checkpoint to cover them. Genesis/no decision keeps the existing empty-chain absence rules. Abort-only is never treated as genesis. Do not seal a header-only object to invent a chain edge.
4. Publish the selected manifest via normal file/slot/parent barriers. Pin all immutable exact bytes and copy the selected slot, Store.meta and **header-only active WAL** into immutable export buffers while the writer still excludes appends. Copy the active header exactly, not a truncated version of a file with frames. If the provider cannot establish the valid header-only state and keep the pinned immutable files exact, release the operation without a published bundle.
5. Compute or verify the semantic inventory under this frozen cut. Release source admission while retaining immutable pins only after confirming the export buffers and pin. Later WAL appends are independent and never enter the bundle. Errors after normal checkpoint publication cannot retroactively undo the checkpoint. Always release owned pins on cancellation or completion; no reclaimed member may later be read by resurrecting an old lease.

## Output publication

Plan the archive’s exact length under a checked output grant. Stream the pack from pinned bytes to a private, exclusive fresh destination. Validate entry order and expected length/digest on every read. Re-read or independently verify the staged artifact under its own destination handle. Flush/sync staged bytes, publish atomically to a fresh destination name without overwrite, then perform the qualified parent metadata barrier. Report Published only after all proofs; after uncertain publish re-check the authorized name and exact digest rather than overwriting or creating a second result. Existing user files, the source directory and old backup artifacts remain untouched. No automated deletion of an uncertain destination.

Backup reads, inspection and test restoration all require separate evidence. [SQLite’s snapshot backup API](https://www.sqlite.org/backup.html) informs the consistent-cut boundary; [PostgreSQL’s backup verifier](https://www.postgresql.org/docs/18/app-pgverifybackup.html) informs manifest checking and why successful verification still does not replace a test restore. Those systems do not prove B1 works.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L33: literal candidate | Review context |
| Ownership | L21: literal candidate | Review context |
| Does not own | L26: literal candidate | Review context |
| Requirements | L21: literal candidate | Review context |
| Invariants | L27: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | L11: Operations and evidence | Review section |
| Integration | L26: literal candidate | Review context |
| Concurrency | L25: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: literal candidate | Review context |
| Security | L27: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L25: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L28: literal candidate | Review context |
| Observability | L11: Operations and evidence | Review section |
| Testing | L11: Operations and evidence | Review section |
| Acceptance criteria | L11: Operations and evidence | Review section |
| Traceability | L21: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Mode-3 cut MUST bind allocation frontier and physical coverage to selected scoped authority, independently of the logical cut; B1 is held. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-D8B475ECFE01F4329814-R160-01.** Mode-3 cut MUST bind allocation frontier and physical coverage to selected scoped authority, independently of the logical cut; B1 is held.

**TEST-D8B475ECFE01F4329814-R160-01 (NotRun; verifies REQ-D8B475ECFE01F4329814-R160-01).** Two position-zero cuts differ by one reserve-only entry; logical equality cannot verify the wrong cut.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
