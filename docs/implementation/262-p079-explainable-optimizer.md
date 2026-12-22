---
document_id: "SDB-DOC-439F30F4B0C59E0CD9B0"
title: "P079: scope-safe optimizer explanation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/262-p079-explainable-optimizer"
contract_level: 3
design_path: "docs/implementation/262-p079-explainable-optimizer.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-439F30F4B0C59E0CD9B0-R166-01"]
test_ids: ["TEST-439F30F4B0C59E0CD9B0-R166-01"]
referenced_requirement_ids: ["F52","F74","P079"]
prior_document_sha256: "e500e1a140a0437a8c9541c5c0a7a13fa24117f5464dc36f674a45744259c69e"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "980571d54fd480f704faf6ad515f9e24dc3b8fa5da7c576a1ca564efa1a7af7f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-439F30F4B0C59E0CD9B0-R166-01","test":"TEST-439F30F4B0C59E0CD9B0-R166-01","status":"NotRun"}]
---

# P079: scope-safe optimizer explanation

**F52/F74 candidate.** ExplainRequest binds authorized typed statement, session/tenant, schema/stats/policy epochs, requested explanation mode and disclosure budget. Plan is compile-only. AnalyzeRead requires separate qualified effect-free read capability and budget on a pinned snapshot; refuse write, locking read, external side effect or volatile operator before execution. No meaningful timing guarantee inferred.

Return versioned operator tree, eligible/rejected alternatives with typed reason class, estimated cost units, stats freshness and adaptive generation, sanitized to current policy. Explain mandatory policy barrier presence, not protected predicate source, literal, hidden table/column name, per-tenant stats or unseen counts unless independently entitled. Use stable structural traversal and tie break; actual measured metrics flagged observational and scoped. Truncation explicit, never mark incomplete tree as full. Revalidate permission at release, invalidated stats/epoch produce typed stale/refusal rather than bogus estimate.

Fixtures: absent/unqualified index gets redacted ineligible class; policy revoke before result blocks explain detail; AnalyzeRead of mutation refuses; plan-only has zero execution or effects; stale estimates labelled. Sensitive workload counters require independent isolation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P079: scope-safe optimizer explanation | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [322-r048-query-index-contract.md](322-r048-query-index-contract.md) · [399-r059-advisory-index-contract.md](399-r059-advisory-index-contract.md).

**REQ-439F30F4B0C59E0CD9B0-R166-01.** Explain MUST distinguish nonselected advisory eligibility from actual physical operator execution, redacting only after current authorization and preserving separate Analyze admission; proof cannot imply provider open, observed cost, or changed plan.

**TEST-439F30F4B0C59E0CD9B0-R166-01 (NotRun; verifies REQ-439F30F4B0C59E0CD9B0-R166-01).** NotRun: A proof-only descriptor qualifies hypothetically alongside a reference scan; Explain reports no executed index/cost and later authorization loss reveals no details.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
