---
document_id: "SDB-DOC-969ED8E4F662E2A9BB58"
title: "Exact archive ancestry, compaction coverage and storage exhaustion"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/314-r047-storage-recovery-authority"
contract_level: 3
design_path: "docs/implementation/314-r047-storage-recovery-authority.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F09","F11","F12","F19","F48","F75"]
prior_document_sha256: "21a9f5b4be02420859575d91feb4b2035f5cd0f9365bf509c3a7f1045c67fe32"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3c80383759b556cd9b52c8fed4bc0fcceacdb5fb38ac0964684911cd459b9cde"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact archive ancestry, compaction coverage and storage exhaustion

**Revision 047 candidate · F02/F09/F11/F12/F19/F48/F75.** Refines [H1 sealed coverage](93-d1c-h1-archive-coverage.md), [compaction proof](234-p014-compaction-retention-proof.md), [space lifecycle](master-subdesigns/M12-space-lifecycle.md) and [D1C rotation](90-d1c-genesis-rotation-and-ack.md). Earlier B1/H1 format bytes are unchanged.

## Incremental versus differential

Negotiate an ArchiveDeltaV1 adjunct: incremental binds an immediate verified parent and its terminal coverage; differential binds the exact named B1 checkpoint footer and its terminal physical cursor, never the last incremental. The canonical domain-separated descriptor records source incarnation, base/parent digest, starting and resulting commit and physical cursor, then ordered sealed object references with exact length, digest and predecessor. Abort-only objects are mandatory if in the physical chain. Verify ancestry and full interval coverage, then isolated restoration and the known typed/outcome receipt. Unknown features, missing objects or conflicting chain refuse; old B1/H1 readers cannot interpret delta as cumulative H1. Fixture: B1 at 20, commit A at 21, abort-only B, commit C at 22; differential with A/B/C needs no incremental descriptor; incremental with C and absent parent fails; either without B fails.

## Compaction equivalence

For a first contiguous retained window [F,H], prove complete authenticated logical-key coverage over all overlapping runs. Keep every distinct terminal row/tombstone version in (F,H], plus latest at or before F when present. Retain even the boundary tombstone in this profile. Compare canonical typed key, version coordinate, row-or-delete discriminator and canonical value across ordered retained streams. Reject conflicting duplicate coordinates or uncertain coverage; identical copies may coalesce. At manifest CAS recheck coverage horizon and reader pins. WAL and outcome retirement are separate authorities. Fixture A@2, tombstone@4, C@7 with F=5,H=8: keep tombstone@4 and C@7; a newly eligible reader at 3 stales the plan.

## Admission and uncertain I/O

Maintain a disjoint physical accounting ledger per store/writer fence: reserved, staged, pinned, retired-pending, and verified-reusable. Budget exact encoded mutation/terminal/qualification bytes and apply work before admission; retain separate protected recovery/rotation headroom that optional requests cannot borrow. Filesystem free space neither proves reservation nor durability. NoSpace is known noncommit only on qualified proof the terminal could not exist under the current fence. If the terminal may have been written or sync is uncertain, fence writes, preserve all dependencies, return UnknownOutcome and resolve through the existing qualified recovery barrier or quarantine. Do not force a new abort record. Fixture 14 units free with 12 requested and 3 headroom refuses without append; complete terminal before uncertain sync never acknowledges and is applied at most once after qualified recovery.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L15: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Exact archive ancestry, compaction coverage and storage exhaustion | Review section |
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
