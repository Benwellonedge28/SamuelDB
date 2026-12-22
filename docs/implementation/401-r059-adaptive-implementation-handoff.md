---
document_id: "SDB-DOC-7D3D8E3973E2D1570A34"
title: "Ninth implementation handoff: advisory tuning before authorized changes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/401-r059-adaptive-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/401-r059-adaptive-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F17","F18","F26","F28","F52","F56","F74"]
prior_document_sha256: "ed1e48e526be6222b9d488f5bd2107250fdbaf92cd377fe568098721123cf84f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ab703eae3fb69930a7bf38486f841ab50f39c97e398769a4e2b4e087923ec46d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Ninth implementation handoff: advisory tuning before authorized changes

**Revision 059 candidate · F02/F17/F18/F26/F28/F52/F56/F74.** Builds on the [query handoff](361-r053-query-implementation-handoff.md), [server](368-r054-first-server-handoff.md) and [owner-controlled adaptation](326-r048-adaptive-contract.md). The first profile observes and recommends; it cannot modify queries' meaning, rewrite data or approve itself. Any later automatic action is a distinct opt-in profile.

| Work unit | Existing source companions | Observable first-profile boundary |
|---|---|---|
| Input evidence | [Observation](../../crates/samueldb-adaptive/src/observation.contract.md), [Workload](../../crates/samueldb-adaptive/src/workload.contract.md) | Observe bounded authorized counters and sealed comparable workload epochs. Missing samples retain their status. Never ingest private key/query/row text merely to suggest a change. |
| Explain a proposal | [Recommendation](../../crates/samueldb-adaptive/src/recommendation.contract.md), [index adviser](../../crates/samueldb-adaptive/src/index_advisor.contract.md), [predictor](../../crates/samueldb-adaptive/src/prediction.contract.md) | Output exact proposed scope, named current generation, evidence/uncertainty, expected resource deltas and safe validation path. Failed comparability yields Unknown, not synthetic metrics or activation. |
| Validate canary | [Policy](../../crates/samueldb-adaptive/src/policy.contract.md), [shadow evidence](198-adaptive-plan-feedback-and-shadow.md), [promotion](199-adaptive-promotion-and-rollback.md) | Reference semantic parity and current authorization precede any measurement-based choice. Scale, result order where promised, error/outcome semantics, isolation and placement are not tunable tradeoffs. |
| Authorized future adoption | [Controllers](../../crates/samueldb-adaptive/src/controllers.contract.md), [Rollback](../../crates/samueldb-adaptive/src/rollback.contract.md) | Only existing subsystem owner executes an approved exact proposal after fresh evidence and capacity; prove outcome by original action identity. If inverse is unavailable or stale, fence and require operator review rather than restore old state. |

## Stop conditions and measurement

An optimization profile cannot promote an index that dropped valid rows or a plan that observes unauthorized data even if faster. Compare exact paired fixture output including stable errors and effect counts before performance eligibility. Under missing qualifiers expose recommendation only, never a mutation. Late revocation invalidates buffered results and proposals under the owner fence. During a lost-owner response resolve original identity; don't dispatch a second change or compensate based on a timeout.

Reduced-resource operation may decline work, suppress observations or refuse inactive profile without altering correctness. Suppress recommendations if resource/measurement scope cannot be safely reported. These are documentary expectations; a later runtime gate needs adversarial and operational evidence. No Rust source or external action is included.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | L14: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Ninth implementation handoff: advisory tuning before authorized changes | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Ninth implementation handoff: advisory tuning before authorized changes | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L16: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | L14: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L16: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–12, Ninth implementation handoff: advisory tuning before authorized changes; L6: &#124; Work unit &#124; Existing source companions &#124; Observable first-profile boundary &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
