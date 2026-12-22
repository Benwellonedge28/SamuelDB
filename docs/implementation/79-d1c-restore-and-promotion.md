---
document_id: "SDB-DOC-2D0056164B90146D16DB"
title: "B1 isolated restore and fenced promotion"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/79-d1c-restore-and-promotion"
contract_level: 3
design_path: "docs/implementation/79-d1c-restore-and-promotion.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2D0056164B90146D16DB-R160-01","REQ-2D0056164B90146D16DB-R162-01"]
test_ids: ["TEST-2D0056164B90146D16DB-R160-01","TEST-2D0056164B90146D16DB-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "bad261a4526bc8feb77889ba532df3cad9a0e629a2d9af4d794c3f50a20ee304"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39016bf0566c228649eb88899de5d90c2e6cd7f02fa4eb12063e032e17c47962"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-2D0056164B90146D16DB-R160-01","test":"TEST-2D0056164B90146D16DB-R160-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R162-01","test":"TEST-2D0056164B90146D16DB-R162-01","status":"NotRun"}]
---

# B1 isolated restore and fenced promotion

**Revision 049:** [Scoped design refinement](333-r049-operator-job-contract.md); this takes precedence for its named first profiles only.

**Default branch is read-only inspection.** Same-store writable promotion is an explicitly authorized relocation, separately gated on provider support and proof of source exclusion. Copying an archive or choosing a new writer ID does not grant write authority.

## Read-only restore

Resolve the archive by expected bundle digest and source StoreID. Open in private scratch or an immutable verified reader using provider-created handles; only provider-generated names are allowed, and the original/source path is never reused. Do not unpack using filenames from archival metadata. Verify all members and scoped evidence using [B1 verification](77-d1c-b1-archive-byte-format.md) and [state comparison](78-d1c-backup-state-and-receipts.md). Expose the captured rows at its single verified frontier and allow authorized receipt resolution in the original scope. Reopening twice must reconstruct the same exact state independently. Read-only handles cannot be upgraded; any write attempt rejects before admission. Never retry or emit outside effects based on archived outcomes. Preserve the original archive and source on all failure paths.

## Eligibility and authority model

Require a qualification provider that can hold a durable, monotonic authority record **outside both source and target directories**; it must mediate writer startup, exclusive writable handles, grant revocation and in-flight writer drain. A local path lock, process ID, lease wall-clock expiry, filename rename, user declaration or bit in an archive is not enough. No cross-node default provider is presumed. With unavailable/unproven enforcement, retain read-only inspection and return UnsupportedPromotion. This contract specifies what a provider must prove, not a shipped authority service.

The scoped record keys on StoreID and contains monotonic fencing generation, admitted root identity (not its name), admitted WriterID, transfer phase and transfer ID, and expected final source cut binding (manifest digest, commit/catalog/policy frontiers and outcome state digest). CAS compares the full previous authority state. All operations have an authorized transfer ID and expected generation; duplicate request resolves that transfer’s recorded phase. Generation cannot wrap. The provider must ensure stale writable I/O stops before declaring exclusion: re-checking a token only before a gap in which old I/O can still reach disk is not sufficient.

## Ordered relocation, no implicit fallback

| Phase | Required steps and successor | Crash / retry |
|---|---|---|
| SourceAssigned | Confirm grant pins the authorized source and profile. Request freeze through provider; no new write admissions. Drain source sessions and resolve all terminal decisions; if state is unprovable, stop. | Old authority is not revoked until proven drain. Never start target. |
| FrozenSource | Re-capture the latest complete B1 cut under source exclusion from new work. Compare full cut against candidate, including abort-only changes and physical coverage. If different, refresh the archive from this final cut or refuse; do not silently use older state. | Re-entry is via same transfer ID and authority record. No guaranteed completion on a lost fence. |
| NoWriter | CAS to a higher fence with no active writer after provider proves old I/O cannot continue. Retain durable frozen-cut and original authority evidence. | Neither directory accepts writes. Safe retry only by verified authority lookup; operator escalation for uncertain CAS. |
| TargetPrepared | Verify archive/cut in a new target within the same allowed qualified provider scope (including Store.meta provisioned provider ID). Stage exact pinned Store.meta, selected slot/manifest and referenced objects. Allocate new WriterID and unused file ID, create/sync a header-only active WAL anchored to the same sealed predecessor. Publish a new successor manifest at archived generation + 1, binding the archived manifest digest as parent; replace only its parity slot via the normal directory barrier. Entries, checkpoint and coverage are otherwise unchanged; the old active header stays unreferenced by the successor. The archive is immutable. | No general database writer grant. Recovery tooling verifies archived and successor slots, exact predecessor and unchanged state. Interrupted unpublished staging can be preserved then rebuilt into a different fresh root. |
| TargetAssigned | Independent verification must confirm the same store, exact cut/outcomes, clean successor and empty new active WAL. Grant target exclusive authority via CAS at a higher generation only after those proofs. Admit through ordinary qualified open; source checks must reject old grants. | Crash before grant: target still not writable. Crash after grant: recover target only, verify authority; never re-enable source by local rollback. |

No replay or fresh execution of archived requests is needed for relocation; preserve scope and eligible receipts unchanged. The operation is not a supported branch, import into a new StoreID, rolling failover, split-brain merge, lossy recovery, or arbitrary historical restore. Those have different authority and compatibility designs. Restore drill success alone cannot prove any promotion is safe.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L11: Eligibility and authority model | Review section |
| Does not own | L11: Eligibility and authority model | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L17: Ordered relocation, no implicit fallback | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: B1 isolated restore and fenced promotion | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L27: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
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

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Same-StoreID promotion MUST gate on exact allocation ledger and H plus independently verified exclusive authority; mode 1/2 cannot upcast. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-2D0056164B90146D16DB-R160-01.** Same-StoreID promotion MUST gate on exact allocation ledger and H plus independently verified exclusive authority; mode 1/2 cannot upcast.

**TEST-2D0056164B90146D16DB-R160-01 (NotRun; verifies REQ-2D0056164B90146D16DB-R160-01).** Strip an aborted allocation from otherwise valid restored image; refuse; when restored exactly, live original writer still blocks promotion.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Documented restore MUST preserve mode2 relocation as the old contract only; mode3 B1-ID1/H1-ID1 may publish isolated inspection evidence but cannot promote, relocate writable, claim fresh authority or upcast mode1/2. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](409-r067-restore-governance-barrier.md).

**REQ-2D0056164B90146D16DB-R162-01.** Documented restore MUST preserve mode2 relocation as the old contract only; mode3 B1-ID1/H1-ID1 may publish isolated inspection evidence but cannot promote, relocate writable, claim fresh authority or upcast mode1/2.

**TEST-2D0056164B90146D16DB-R162-01 (NotRun; verifies REQ-2D0056164B90146D16DB-R162-01).** Inspect an exactly verified same-StoreID mode3 archive then request writable relocation and a mode2 bit-flip; both refuse without native root modifications.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
