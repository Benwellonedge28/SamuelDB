---
document_id: "SDB-DOC-6D198FA92CFF8CD2BF14"
title: "P093 · Approximate cross-modal retrieval (MEDIA-ANN1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/300-p093-approximate-crossmodal-retrieval"
contract_level: 3
design_path: "docs/implementation/300-p093-approximate-crossmodal-retrieval.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-6D198FA92CFF8CD2BF14-3E27B86423"]
referenced_requirement_ids: ["F42","F84","P093"]
prior_document_sha256: "55aa4215089f101d1eb3f5ee85c36917523e0c59064bfa310c9032b7029e103f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "74c54c7aedb1bb59d0d94d40405bb7f30f619b6babca2dbf0730085681a716b0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-6D198FA92CFF8CD2BF14-3E27B86423"],"verification":["TEST-6D198FA92CFF8CD2BF14-3E27B86423"]}}
---

# P093 · Approximate cross-modal retrieval (MEDIA-ANN1)

**Revision 048:** [Scoped design refinement](324-r048-specialty-model-contract.md); this takes precedence for its named first profiles only.

**Revision 045 · candidate design, not an implementation.** [F42](features/F42.md) · [F84](features/F84.md) · [Existing owner contract](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md).

## Scope, authority and contract

Require an explicitly requested approximate selector and a current per-scope qualification keyed by corpus frontier, model version, distance metric and index digest. Keep authorized originals and lineage as visibility authority; the index returns candidates only. The initial profile searches an index partition containing only one policy-equivalent, authorized visibility slice. If policy cannot prove slice membership equivalence, use exact authorized retrieval only when separately requested, otherwise refuse. Filter current revocation and retraction before ranking or counts, exact-score retained candidates, and break exact-score ties by canonical scoped revision ID. Report qualification cohort, measured recall@k against exact labels, tested frontier and degraded/fallback status; never claim per-query recall. Treat an obsolete index as unusable, not empty.

## Acceptance evidence

Fixture: two authorized relevant assets and a hidden distractor produce identical publication whether the distractor exists; revoking one asset invalidates its candidate before release.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope, authority and contract | Review section |
| Ownership | L7: Scope, authority and contract | Review section |
| Does not own | L7: Scope, authority and contract | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6D198FA92CFF8CD2BF14-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–11, Scope, authority and contract; L10: Require an explicitly requested approximate selector and a current per-scope qualification keyed by corpus frontier, model version, distance metric and index digest. Keep authorized originals and lineage as visibility authority; the index returns candidates only. The initial profile searches an index partition containing only one policy-equivalent, authorized visibility slice. If policy cannot prove slice membership equivalence, use exact authorized retrieval only when separately requested, othe […]; existing IDs TEST-6D198FA92CFF8CD2BF14-3E27B86423 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–18, Acceptance evidence; L14: Fixture: two authorized relevant assets and a hidden distractor produce identical publication whether the distractor exists; revoking one asset invalidates its candidate before release.; existing IDs TEST-6D198FA92CFF8CD2BF14-3E27B86423 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
