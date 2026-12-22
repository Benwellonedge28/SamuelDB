---
document_id: "SDB-DOC-8AEBE59ED7073983D24B"
title: "Known commit read floor and preservation of original outcomes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/353-r052-durable-client-compatibility"
contract_level: 3
design_path: "docs/implementation/353-r052-durable-client-compatibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8AEBE59ED7073983D24B-R166-01"]
test_ids: ["TEST-8AEBE59ED7073983D24B-R166-01"]
referenced_requirement_ids: ["F04","F12","F19","F25","F27","F61"]
prior_document_sha256: "a892039bf7633d3abf3105ad159bd3066a894a79eca21f226857d5044efe88bd"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "904e8f15044425ed2da3aa42cc5531b164f158a24712cb60da4b00fcbc860160"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8AEBE59ED7073983D24B-R166-01","test":"TEST-8AEBE59ED7073983D24B-R166-01","status":"NotRun"}]
---

# Known commit read floor and preservation of original outcomes

**Revision 056:** [Scoped design refinement](378-r056-replica-read-contract.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](371-r055-transfer-tool-contract.md); applies only to the named candidate profiles.

**Revision 052 candidate · F04/F12/F19/F25/F27/F61.** Refines [durable receipts](114-sdl-w1-durable-retry-and-receipts.md), [read isolation](master-subdesigns/M14-read-isolation-profiles.md), [migration/backup](11-backup-migration-ops.md) and [per-range import receipts](264-p088-import-replay-and-receipts.md). Adds no negotiated wire or storage format by itself.

## A verified receipt may be a read floor, not a new grant

Optional first local ReadAtLeast authorizes the new read and separately resolves authorized authentic committed receipt evidence. Translate exact verified commit position only within the same store incarnation and coordinate scheme. Capture snapshot at or above floor only when published manifest and reachable state establish it; raw WAL offset is insufficient. Bounded wait or explicit unavailable if lagging; never silently return older. An existing pinned transaction is not advanced, so return SnapshotTooOld. Abort, unknown/expired receipt or denied scope cannot supply floor. Fixture receipt at 18 with published cut 17 cannot succeed until 18 is verified and readable, while existing cut 17 keeps its view. A restored clone at 19 with distinct incarnation rejects the old request.

## Migration preserves provenance and retry exclusion

Seal exact source receipt coverage at the verified cut, keyed by origin incarnation, tenant, operation namespace, original key and digest. Retain original commit/abort identity with foreign-history provenance; a target lookup never relabels the outcome as target work. Reconcile origin receipt universe/covered windows and unresolved admitted operations independently of row counts. Unresolved items block unless original owner remains independently reachable and the target provably rejects duplicate admission. Publish authorized staged rows and sealed outcome coverage under the same migration authority decision. An omitted receipt is unavailable coverage, not abort or permission to repeat. Fixture lost reply at pre-fence 12 resolves original commit after cutover without target mutation; remove receipt while preserving all data rows and qualification must fail.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L13: Migration preserves provenance and retry exclusion | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. An authorized mode-3 original-key Resolve MUST support lost acknowledgement without requiring the client to know the internal selected ObjectID or derived digest; read-only Resolve cannot reserve or retry a write. Existing byte assignments and activation are unchanged.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](56-terminal-outcome-and-wal-decision-format.md).

**REQ-8AEBE59ED7073983D24B-R166-01.** An authorized mode-3 original-key Resolve MUST support lost acknowledgement without requiring the client to know the internal selected ObjectID or derived digest; read-only Resolve cannot reserve or retry a write.

**TEST-8AEBE59ED7073983D24B-R166-01 (NotRun; verifies REQ-8AEBE59ED7073983D24B-R166-01).** Lose first response after a qualified reservation-only append; exact scoped key lookup returns unresolved and never reveals the allocated ID as committed or increases H.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
