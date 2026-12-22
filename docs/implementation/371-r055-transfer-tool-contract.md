---
document_id: "SDB-DOC-566186AD232D6B9AD083"
title: "Preview-only transfer, sealed export and resumable migration"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/371-r055-transfer-tool-contract"
contract_level: 3
design_path: "docs/implementation/371-r055-transfer-tool-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F23","F27","F37","F55","F61"]
prior_document_sha256: "b7ebd959fd24d867415457387e6199bd0d62c047cac1b1ff61505222797c71cb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2ab064a99074043d96b0c7ed817b191862cc6e491c59eed169e1e33cd7053170"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Preview-only transfer, sealed export and resumable migration

**Revision 055 candidate · F23/F27/F37/F55/F61.** Refines [lossless interchange](22-lossless-interchange.md), [operator evidence](333-r049-operator-job-contract.md), [receipt preservation](353-r052-durable-client-compatibility.md) and [migration operations](11-backup-migration-ops.md).

## Preview grants no transfer

Export preview binds authorized source cut, requested filter/projection, destination class, carrier/companion versions, scope and validity window. It writes no blob, opens no network transfer and does not authorize later publication. An import preview pins digest and expected inventory of the entire reviewed source artifact including required companions; changed bytes or missing companion returns SourceChanged/refusal, not recomputed approval.

An authorized finite export stages in an isolated permitted destination, verifies exact canonical row/object coverage for its projection and all required companion digests, then rechecks current release and destination policy before sealing a manifest receipt. A receipt explicitly distinguishes complete versus projected and exact versus converted; one does not imply the other. Snapshot/policy loss can end the staging operation without exposing a raw partial artifact. Fixture revocation after last staged chunk, before seal, yields no downloadable artifact. Missing exact companion cannot get an exact receipt.

## Resume only verified migration ranges

A checkpoint manifest owned by migration binds exact job/source snapshot and schema, target staging identity, mapping digest, canonical key order, immutable range plan and durable per-range receipts. An acknowledged data+receipt pair is committed together; staging path name or relabel is not identity. Resume qualifies exact same pins and reuses only ranges with both committed effects and matching receipts. Gaps, overlaps, changed digests or lost source snapshot never mix generations. First profile fences source for eligible cutover; no implicit dual writes. Fixture [a,d) completes but reply lost, resume copies only [d,g). Changing remaining range to [e,g) fails coverage even if totals agree.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L1: Preview-only transfer, sealed export and resumable migration | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
