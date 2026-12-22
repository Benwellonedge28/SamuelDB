---
document_id: "SDB-DOC-2BCA055FC54FB564B67C"
title: "KV-RANGE1: exact snapshot range and continuation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/195-kv-exact-snapshot-iteration"
contract_level: 3
design_path: "docs/implementation/195-kv-exact-snapshot-iteration.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "58fe2231edb3e5568675a799d5659920d124b68ab2712f1580ac7a53c2dd6d83"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9c8f7cd0277ce3f9c06ab042009454f5d530e5f7eb3a5832ca4b4016b15c42b3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# KV-RANGE1: exact snapshot range and continuation

**Revision 054:** [Scoped design refinement](366-r054-model-authority-contract.md); applies only to the named candidate profiles.

Bind authorized namespace, immutable comparator version, exact typed half-open endpoints, direction, projection, policy and budget. Explicit endpoint option means unbounded, not a magic key. Equal bounds are empty; reversed bounds reject. Candidate indexes must prove exact qualified coverage or fall back to authoritative scoped scan. Pin data, descriptor and verified route/layout to the same cut; exclude tombstones and preserve stored Null. Inserts/deletes after the cut do not alter page content; an expiry policy needing live authorization can still invalidate publication.

Continuation is authenticated/opaque, scoped to tenant and namespace, range and comparator, direction, projection/predicate digest, exact snapshot reference, last key and policy/topology evidence plus expiry. For a nonterminal page bundle the next token with that whole authorized page; the client advances only after accepting the complete page with its token. Lost response or lost token may replay, never silently skip. Resume strictly beyond last completed key in correct direction, not by offset. Do not switch to a new cut on expired pin, missing topology transfer or unverified provider. The first profile uses bounded live snapshot pins; restart resume is unsupported unless independently qualified.

Before each page and terminal status, revalidate current rights/fence; no hidden counts. Release pins on cancel, bounded expiry and terminal close. Distinguish More(token), Complete and Incomplete(typed reason) even after pages were admitted. Budget/exhaustion is not empty success. Verification: [b,d) emits b,c; reverse emits c,b; replace c and insert bb after page one and original cut remains unchanged. Tampered/other-tenant tokens refuse. Remap without cut proof refuses. Revocation blocks the next page without claiming prior pages were complete.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
