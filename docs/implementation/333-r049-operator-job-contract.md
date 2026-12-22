---
document_id: "SDB-DOC-5826D55D92F012B8E8F8"
title: "Operator views over scoped schema, migration and backup jobs"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/333-r049-operator-job-contract"
contract_level: 3
design_path: "docs/implementation/333-r049-operator-job-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F19","F26","F27","F55","F64"]
prior_document_sha256: "9ff50c5359f7c8bf82ba502df3d286f945b53cc54df055861d176c784df6aae8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "df06d91805d9c7f7d5061c1ac4cecb96fd48abe1850b385978b1d1169bc0fc4f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Operator views over scoped schema, migration and backup jobs

**Revision 055:** [Scoped design refinement](371-r055-transfer-tool-contract.md); applies only to the named candidate profiles.

**Revision 049 candidate · F19/F26/F27/F55/F64.** Refines [migration and backup](11-backup-migration-ops.md), [schema workflow](260-p060-sdl-schema-migration-dsl.md), [backup receipts](78-d1c-backup-state-and-receipts.md), and [restore](79-d1c-restore-and-promotion.md).

## Schema diff has no authority to infer hidden changes

SCHEMA-DIFF1 compares fully authorized descriptors from the required pinned generations by immutable catalog/object/field IDs. Emit Add/Remove/Rename/Modify as explicit flags on deterministic ID-ordered records, with old/new admitted members where appropriate. Do not infer rename by name similarity, ordinal or shape. If impact completeness is unprovable under current scope, return IncompleteScope without hidden count or execution ticket. Preview never writes catalog/WAL. Fixture ID 17 changed name → Rename; removal of 17 and addition of 24 with same name → Remove+Add. Hidden dependency yields no executable action.

## Migration assistant reads the original ticket

Return opaque job identity plus authorized phase, durable receipt presence and only the resume options issued by driving authority. Bind source snapshot, mapping digest, staging identity and target generation. Project Staged→Reconciled→AwaitCutover→Published; Failed/Cancelled are prepublication decisions, and a missing terminal response is not proof of failure. Resume resolves same known ticket; expired approvals require same-digest authorization, and a changed plan requires a fresh preview. Equal row counts with a differing exact decimal never reconcile. Crash after publication before UI reply yields a single existing receipt, not a new cutover.

## Backup Manager shows separate evidence

Expose manifest integrity, source cut binding, key availability, restore drill and promotion eligibility as separate pass/fail/unknown/not-applicable results, each tied to admitted scope, archive/store/provider identity and corresponding evidence. A passed drill does not prove live key availability or current promotion rights. Preview stages only an isolated target and grants no write lease. Self-consistent bytes without authenticated source cut have integrity pass, source unknown and no promotion. Later key loss does not erase older drill evidence but blocks readiness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Operator views over scoped schema, migration and backup jobs | Review section |
| Ownership | L7: Schema diff has no authority to infer hidden changes | Review section |
| Does not own | L7: Schema diff has no authority to infer hidden changes | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L1: Operator views over scoped schema, migration and backup jobs | Review section |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L15: Backup Manager shows separate evidence | Review section |
| Testing | L15: Backup Manager shows separate evidence | Review section |
| Acceptance criteria | L15: Backup Manager shows separate evidence | Review section |
| Traceability | L13: literal candidate | Review context |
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
