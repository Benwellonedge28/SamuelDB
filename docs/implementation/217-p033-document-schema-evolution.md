---
document_id: "SDB-DOC-6C5B35999ABEA8E8A65F"
title: "P033: document schema evolution and cutover"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/217-p033-document-schema-evolution"
contract_level: 3
design_path: "docs/implementation/217-p033-document-schema-evolution.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6C5B35999ABEA8E8A65F-R166-01"]
test_ids: ["TEST-6C5B35999ABEA8E8A65F-R166-01"]
referenced_requirement_ids: ["F38","P033"]
prior_document_sha256: "a1eef9135e52fec50b0d4f29125cab5e99c28c3c5c10b144f10ca40b719d9c70"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "286aa0a9808f35794c723ae7a085ea272abfa3b06ccbf6f642306d335d26919d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6C5B35999ABEA8E8A65F-R166-01","test":"TEST-6C5B35999ABEA8E8A65F-R166-01","status":"NotRun"}]
---

# P033: document schema evolution and cutover

**F38 candidate.** Catalog owns immutable revision and stable field IDs; schema validates, transaction publishes. Typed proposal binds expected catalog/policy/writer epochs, mode (dynamic or schema-validated), source/target revisions, per-field change and dependency evidence. Qualified rename preserves ID; same-name replacement does not. A required field on existing missing data, incompatible type or tightened semantic validation requires full proven coverage or separately authorized exact migration. Default for new writes is not implicit backfill. Null and Missing remain distinct. No inferred casts, rounding or schema coercion.

Stage validation over pinned cut, replay required committed changes in order, enforce fenced coverage to activation frontier. Atomically publish verified schema and index/plan eligibility generation; old immutable schema remains available to pinned historical readers whose current access persists. New writes revalidate destination schema and policy under serialized transaction; stale writers retry or refuse. Dependency and incompatible old codec failure leave former authoritatively active revision usable. Retention and legal holds govern old copies; schema cutover is not erasure.

Fixtures: compatible rename keeps field identity; suspended migration before publish activates nothing; stale writer to replaced field fails; missing value blocks stricter required rule; Null remains present. Validate index not consulted until its matching descriptor generation is proof-eligible.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | L1: P033: document schema evolution and cutover | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L5: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [06-catalog-schema-and-constraints.md](06-catalog-schema-and-constraints.md) · [408-r066-offline-schema-cutover.md](408-r066-offline-schema-cutover.md).

**REQ-6C5B35999ABEA8E8A65F-R166-01.** Document schema evolution MUST preserve original authoritative revision when exact affected catalog/index/projection dependency closure or explicit conversion evidence is missing; do not substitute a silent default for lost semantics.

**TEST-6C5B35999ABEA8E8A65F-R166-01 (NotRun; verifies REQ-6C5B35999ABEA8E8A65F-R166-01).** NotRun: Rename retains stable field identity; a concurrent comparator-changing proposal with an unverified materialized binding refuses publication and original version remains selected.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
