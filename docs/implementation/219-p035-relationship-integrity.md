---
document_id: "SDB-DOC-8057E3906D0F4604CA96"
title: "P035: transactional relationship integrity"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/219-p035-relationship-integrity"
contract_level: 3
design_path: "docs/implementation/219-p035-relationship-integrity.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F39","P035"]
prior_document_sha256: "06ba4657d938f947f7b7a7a256746feac4a86ad4e92a500e143b74bea420c16e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fc6c597460208205c212ef74adcfd51c116e8c4fbfb3227641c20c217fb95f2c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P035: transactional relationship integrity

**Revision 054:** [Scoped design refinement](366-r054-model-authority-contract.md); applies only to the named candidate profiles.

**F39 candidate.** Registered relation descriptor binds tenant, endpoint classes/IDs, direction, multiplicity, typed properties and temporal/deletion rules. Stage typed edge effect in ordinary transaction; resolve authorized endpoints at one qualified snapshot. Recheck endpoint versions, multiplicity predicate, relation schema, policy epoch and writer fence at serialized decision. One authoritative edge record; derived directional indexes need matching coverage or exact refinement. Normalize undirected endpoints in exact scoped ID order. Parallel edges require explicit relation rule. Cross-tenant or unqualified cross-commit-domain linkage refuses.

Delete defaults RESTRICT. Qualified bounded CASCADE separately authorizes every affected endpoint/edge/delete effect, computes complete closure, validates against concurrent edge insertion and publishes one atomic transaction. Missing evidence, ambiguous visible closure, denial, budget exhaustion or unavailable locking refuses without exposing hidden dependency details. Temporal relations require declared half-open coverage and nonoverlap constraints at coherent recorded frontier; changes do not rewrite prior recorded viewpoints.

Acceptance: concurrent edge insert versus endpoint delete cannot orphan; two writers racing exclusive endpoint cannot both win; failure during cascade leaves original edge/endpoint set. Missing and invisible referenced endpoints produce same scoped refusal. Arbitrary policy-bearing cross-graph cascading and distributed cascade remain separately gated.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L7: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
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
