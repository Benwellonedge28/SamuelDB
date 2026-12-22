---
document_id: "SDB-DOC-705792C49908BC083383"
title: "Connector resource accounting and profile-specific readiness"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/386-r057-cluster-operator-contract"
contract_level: 3
design_path: "docs/implementation/386-r057-cluster-operator-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F26","F56","F62","F77"]
prior_document_sha256: "9344c7721e651f6eb2d706d574c2e394f20c0666be0f257126447377365f529c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a054992b27ec5660aae0eb7e63c3dbe50d9153b0c764fff64cc38e68e9f5e2d6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Connector resource accounting and profile-specific readiness

**Revision 081:** [Committed routing](../../crates/samueldb-distributed/src/routing.contract.md) and [fragment completeness](../../crates/samueldb-distributed/src/query.contract.md) preserve half-open partition coverage and typed publication.

**Revision 057 candidate · F02/F26/F56/F62/F77.** Refines [read-only federation](23-read-only-federation.md), [distributed query](42-elastic-sharding-and-distributed-query.md), [admin readiness](297-p069-admin-health-surface.md), and [observability](341-r050-operator-evidence-contract.md).

## Wire deliveries are not released rows

An admitted query budgets streaming connector transport bytes against its own scoped tenant grant before parsing. Count each physical admitted incoming delivery once, even duplicate or rejected typed payload; do not double count retry accounting when recording semantic accepted batches. Keep reservations and in-use state separate, release exactly once on terminal close/expiry, and count user-visible rows only at authorized publication. Stream provisional delivery has a separate counter, never evidence of complete results. Labels limited to registered connector profile/class, not addresses, keys or hidden source identities. Fixture two 64-byte deliveries of same receipt: ingress 128, at most one semantic batch and zero released rows on revocation; observability failure neither frees reservation nor mints credits.

## Ready is scoped to the requested profile

Capture one route/catalog/policy generation and predeclared mandatory dependencies for each authorized readiness probe; do not read user rows just to check availability. Disabled skips probes, stale/expired evidence gives Unknown, and confirmed required allowed connector or quorum failure gives Blocked. An optional source cannot silently weaken declared completeness. Exposing provenance of hidden dependencies is not authorized by readiness rights; report coarse safe reason only. Fixture healthy local storage, failing mandatory connector: local Ready, federation Blocked and liveness stays responsive. Route generation changes mid-probe: discard old sample, not Ready. No probe schedules mutation, copy or production cutover.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Ready is scoped to the requested profile | Review section |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Connector resource accounting and profile-specific readiness | Review section |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | L7: Wire deliveries are not released rows | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Connector resource accounting and profile-specific readiness | Review section |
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
