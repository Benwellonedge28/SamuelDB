---
document_id: "SDB-DOC-94F0F79009FB01AA37B1"
title: "P081: offline grant expiry and admission"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/209-p081-offline-expiry-and-admission"
contract_level: 3
design_path: "docs/implementation/209-p081-offline-expiry-and-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P081"]
prior_document_sha256: "9fcaec13be29c1ea3fa01f492a04e90797f4a9f3cd4cc5ed3b5da7da7cbf329f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4f276261003882a8c8dd039ed2ddc52b4a62b2b2019aed8786a7df53795b719b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P081: offline grant expiry and admission

**OFF1 refinement, not live authority while disconnected.** Canonical signed grant binds tenant/device/nonreused incarnation, operation/resource whitelist, policy/schema epochs, trusted issuer/verifier, unique grant ID, validity interval and cumulative limits for operations/bytes/work. Verify against independent enrollment trust, not label, local wall clock or user-provided key. Store signed grant and admitted cumulative usage in qualified local durable state, including anti-rollback evidence. Re-enrollment cannot recreate unused spend from an earlier incarnation.

At online enrollment, admit bounded issuer-time anchor [lo,hi], monotonic reading and continuity identity. At authoring time combine elapsed-time lower/upper bounds and uncertainty conservatively: true time is in [lo+minElapsed, hi+maxElapsed], accounting for admitted drift. New operation requires that entire closed time bound lies inside signed half-open [notBefore,expiry), including strict upper < expiry. Invalid continuity, rollback/reset, clock suspension without known elapsed bound, ambiguity after restart, arithmetic error or stale consumption state refuses until new trusted online evidence. Do not treat device monotonic time alone as trusted anti-rollback. A clock or provider that cannot justify continuity cannot offer this mode; normal wall time cannot extend an expired grant.

Admission writes provisional change and grant charge under one fenced local transaction. Same exact scoped request returns existing disposition without new spend; changed digest refuses. Must reconcile unknown local commit against original decision before additional spend is authorized. Pending operations remain pending after expiry/reset; do not erase, renew, commit remotely or retroactively accept them. Destination authenticates new session and checks current scope/grants and expectation at authoritative decision, independent of offline admission.

Acceptance: upper bound equal to expiry refuses, exact in-window conservative interval admits. Wall rollback, unproved reboot and restoring old quota evidence refuse new work without deleting pending. Replay after lost local acknowledgment charges once. Device-side valid grant with destination-side revocation cannot authorize new authoritative effect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L3: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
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
