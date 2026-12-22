---
document_id: "SDB-DOC-57DAB2CE91E149D72718"
title: "Synthetic conformance packet for seven advanced capabilities"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/36-advanced-feature-conformance"
contract_level: 3
design_path: "docs/implementation/36-advanced-feature-conformance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "ec1a71c74b9e679c9846153a2ef4e3682d02b9aced158475da0c6473f071a4fc"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9f498d81938fe9d9b07563475dcc111359712a122ad0b77a14c0e260434a2e84"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Synthetic conformance packet for seven advanced capabilities
**Revision 006, design only.** Cases are executable-test recipes and expected results, not tests run against an existing engine. Measure deterministic results separately from authorized statistical publications. Use generated data, no live connectors, production books, cryptographic secrets, external sends or automatic database writes in documentation review.

| Case | Setup / action | Expected result |
|---|---|---|
| A-65-clean | Parent x=10, y=4 at B0. Branch changes x=11; parent changes y=5; plan and apply under same verified parent head. | Parent remains x=10 until apply, then x=11,y=5. Provenance includes branch and base, not branch receipt as parent decision. |
| A-65-conflict | Same base but branch x=11 and parent x=12. Parent role or catalog epoch changes just before apply. | Conflict or StalePlan, no mirror/log effect. Reject revoked branch with no authority leak. |
| A-66 | Query with logical rows [1/3,1/3,2/3], a second run yields reverse order; retain exact portable inputs. | Multiset equality preserves duplicate 1/3; sequence digest differs if ordered. Expired/policy-denied input can't return verified recompute. |
| A-67 | Worker lease epoch 12 expires and epoch 13 retries after missing dispatch result. Synthetic adapter reports unknown. | Old worker fenced, pending effect is not duplicated; waiting-for-resolution, not success or repeat. |
| A-68 | New York 2026-11-01 01:30 has two valid folds. Synthetic unit records absolute Celsius points and differences. | Without fold choice reject; two explicit folds resolve 05:30Z and 06:30Z. Absolute 0°C maps to 273.15 K; a 10°C difference remains 10 K difference without offset. |
| A-69 | One source commit changes both sides of join: old left(key1,2), right(key1,3); new values 4 and 5. For report Sum(left×right), compare maintained view to full query. | Sum 6 → 20, delta 14 (6 + 4 + 4 = 14 from the cross-term formula). Duplicated/replayed commit not applied twice; crash after staged delta does not advance view instead of atomically updating result + frontier. |
| A-69-retraction | View has [3,5,5] and min=3. Delete 3, then revoke scope visibility before next output. | Qualified maintained min becomes 5 or view marks dirty and exact recomputes; no field/count leaks through stale materialization. |
| A-70 | Share just A’s approved columns with principal R, another principal presents the same logical reference, revoke during stream. | Other principal denied. Subsequent authorized boundary stops new delivery; offline already received plain archive not claimed erased. |
| A-71 | Two workers race to release different approved statistical results against the same close-to-exhausted budget; then repeat the successful response identity after a simulated timeout. | At most one approved exposure under fixture budget; exact same committed sanitized result/spend returned for same identity, with nothing output for denied template. Math review remains a separate gate. |

## End-to-end scenario
Take one synthetic Vimbai-style snapshot with typed scale and exact provenance. Create an isolated branch, generate a proposed budget with no ledger posting, materialize an exact report incrementally, export a scoped AP1 with origin and approved report receipt, then verify/recompute offline on a second tool. After a separate acknowledged preview in future tooling, share a narrow subset as a revocable live grant. Verify the branch doesn't dispatch external jobs, the stage doesn't become the parent's commit by itself, audit receipts are distinct from correctness proof, and publication of approximate analytics cannot feed the exact ledger path. Routing/FX/calendar choices remain application-defined facts, not embedded Vimbai logic in SamuelDB.

## Gate record
For prototypes capture fixture hash, source/build digest, capability, snapshot/frontier, declarations of completeness or privacy mode, test seed and fault index, expected/observed exact state and customer-observable failure code. Separate syntax fixture sanity, ZIP link checks and actual runtime evidence. Do not label a mechanism production-qualified unless the named provider, model and policy were independently reviewed and measured.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L17: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L17: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L17: literal candidate | Review context |
| Scalability | L17: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L17: literal candidate | Review context |
| Testing | L20: literal candidate | Review context |
| Acceptance criteria | L20: literal candidate | Review context |
| Traceability | L20: literal candidate | Review context |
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
