---
document_id: "SDB-DOC-46828B1BE822CDC77273"
title: "ADI-Q1: canary promotion and verified rollback"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/199-adaptive-promotion-and-rollback"
contract_level: 3
design_path: "docs/implementation/199-adaptive-promotion-and-rollback.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e5455a8df68e53c3986fa0b7211dfa9a3e5aafd0704847007f418f85455bf0e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "07e6fa15d5b9ba382a558062699cb1d8a87774639388cec70cd0bd6fdcb50e59"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# ADI-Q1: canary promotion and verified rollback

**Revision 059:** [Scoped design refinement](400-r059-adaptive-policy-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](326-r048-adaptive-contract.md); this takes precedence for its named first profiles only.

**Revision 041:** [Bounded refinement](208-p071-online-index-qualification.md) adds exact behavior for the applicable profile; provider qualification is independent.

Selection record binds tenant, PlanContext, baseline/candidate IDs, evidence window, policy and monotonic selection generation. Proposed → ShadowEligible → Canary → Active; Rejected, Quarantined and RolledBack are terminal for that generation. Transition uses CAS; retries resolve original decision ID. Observe-only by default, explicit policy enables bounded canary and auto-promotion.

Require complete paired evidence, zero semantic mismatches, declared strata coverage and resource/latency bounds measured under same profile/window. No pooling away a failing stratum. Illustrative test policy: at least 100 pairs per stratum, median CPU ≤0.90×, p95 latency ≤1.05×, no extra resource failures, zero mismatches. Values are deployment policy, not hardcoded limits. Route deterministic bounded fraction of eligible new executions to candidate by approved stable local partition; others baseline. Require complete canary evidence before promotion and record each passing/failing criterion without private arguments or rows.

Correctness mismatch, invalid dependency or revocation immediately blocks admission. Sustained regression, repeated resource failure or expired evidence heartbeat rolls back selection atomically to qualified baseline or deterministic recompilation. Route newly admitted work under current generation; in-flight correctness/policy failures withhold unreleased output and terminate when safety cannot be proved. Never replay exposed output transparently. Use cooldown and new proposal for performance rollback; quarantine needs operator review and new proof. If selection metadata/evidence unavailable, use qualified deterministic baseline or refuse.

Fixtures: p95=1.08 fails despite CPU=0.70; one mismatch in 1,000 quarantines. Two workers proposing stale same generation produce at most one change. Schema drift during canary blocks promotion. Under configured two-window regression fence, one spike does not roll back, two do. Restart without verified active generation picks baseline rather than stale candidate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L1: ADI-Q1: canary promotion and verified rollback | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L9: literal candidate | Review context |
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
