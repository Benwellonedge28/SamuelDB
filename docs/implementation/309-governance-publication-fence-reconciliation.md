---
document_id: "SDB-DOC-E400F53228D57D915BB5"
title: "Governance publication fences and irreversible disposal"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/309-governance-publication-fence-reconciliation"
contract_level: 3
design_path: "docs/implementation/309-governance-publication-fence-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F19","F23","F28","F37","F64","F84"]
prior_document_sha256: "269a991d3906ab3fc8e352caf67fc0bb53dc291e3d82be141fd6d1718dd4a6ae"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "acb3eb9bbed985e4c27bfa6517e6c3acfe01a29ed48c1afcc2aaedae107156e0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Governance publication fences and irreversible disposal

**Revision 067:** [Restore publication and hold handoff](409-r067-restore-governance-barrier.md) adds current-generation activation and exact custody mapping.

**Candidate first profiles · F19/F23/F28/F37/F64/F84.** Refines [hold](284-p046-retention-and-hold.md), [erasure](285-p047-logical-erasure-evidence.md), [masking](282-p044-compound-masking.md) and [protected restore](170-p1r1-authority-backup-and-restore.md).

## Disposal fencing

Before dispatch create a durable single-use claim scoped to immutable custody locator and artifact generation. In the authority transaction compare hold, erasure, reference and pin generations, reject blockers, mark the locator withdrawing and prevent new pins there. That transaction is the last irreversible authorization boundary. A hold committed earlier blocks the claim; a later hold preserves all remaining unclaimed copies and reports any claimed copy as in-flight or unknown, not verified present. Retry only with the original provider idempotency token scoped to the same locator and generation; an unqualified provider cannot auto-delete. Cancel before claim without effects, otherwise report durable status. No ambiguous provider completion certifies deletion.

## Masking and restore

Only the authority-only row visibility predicate may inspect raw fields under its own right. User projection, filter, ordering, joins, candidate membership, rank and aggregation consume the authorized masked view unless the exact use of raw data was independently authorized. Pushdown must prove identical masked semantics for the same generation or use the admitted reference path.

A historical restore first proves custody and byte integrity, then separately proves complete current erasure evidence from independent source authority for each scope. Apply fences to visible originals and derivatives before serving. An offline recipient with stale or absent erasure evidence may verify encrypted package integrity, not open plaintext data. This is not a physical deletion claim. No existing artifact is overwritten during adoption.

Fixtures: hold either side of claim CAS with provider acknowledgement lost; salaries 10 and 20 masked to zero produce no result from salary > 10 through scan or index; an archive at 12 cannot expose X erased at 15.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: literal candidate | Review context |
| Concurrency | L1: Governance publication fences and irreversible disposal | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
