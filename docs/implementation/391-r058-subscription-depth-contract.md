---
document_id: "SDB-DOC-69823354DFD48711FB84"
title: "Sealed snapshot-to-tail and authorized stream filter semantics"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/391-r058-subscription-depth-contract"
contract_level: 3
design_path: "docs/implementation/391-r058-subscription-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F23","F34","F60","F83"]
prior_document_sha256: "9d186e78c55c260d0a3ea11647263630253401bc88189980f283108e4bdfda58"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6e889605a833499c93b10e300e930bc932669268ff358e16d750a440e57595eb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Sealed snapshot-to-tail and authorized stream filter semantics

**Revision 058 candidate · F23/F34/F60/F83.** Refines [CDC bootstrap](13-sync-cdc-and-ingestion.md), [STREAM1 changes](125-sdl-stream1-change-semantics.md), [STREAM2 restart](128-sdl-stream2-restart-resume.md), and [authorized-view binding](309-governance-publication-fence-reconciliation.md).

## Snapshot plus tail is a separately admitted profile

SNAPTAIL1 reserves immutable authorized snapshot S and gap-free suffix (S,∞) together before emission. Produce authorized projection in deterministic stable-row order as explicitly tagged Bootstrap pages that consumer stages in an isolated base. BootstrapSeal binds exact frontier and complete ordered page evidence; only after verified seal and authorized promotion does tail become deliverable. Any pre-seal cancellation, missing page or expired pin leaves no live effect or checkpoint advance. An expired cut can be replaced only through a new explicitly admitted bootstrap, not same-token reseed. STREAM2 retains its existing narrower scope. Fixture x=1 at S, x=2 at S+1; consumer verifies x=1 baseline then updates once by original tail identity. Missing final page or suffix retention blocks both live activation and completion.

## Filter-use authority is not output projection permission

Bind predicate and projection dependency identities, exact transforms and security epochs. Require explicit filter-use right independent from output selection. For masked data evaluate old and new images through the same qualified deterministic authorized-view transform, or refuse before delivery. Never evaluate raw fields and only redact output; denied value is not SQL Null and cannot imply fabricated membership change. Missing input evidence produces Gap; scope or transform epoch change fences old subscription rather than synthesizing Exit. Fixture raw 99 and 100 have identical qualified public value, so no membership change from that difference. A filter on unentitled raw amount refuses even if amount was never projected; revocation after commit and before release emits no false Exit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L9: Filter-use authority is not output projection permission | Review section |
| Does not own | L9: Filter-use authority is not output projection permission | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
