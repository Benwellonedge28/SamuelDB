---
document_id: "SDB-DOC-FB87AEB68D48BBCD41A9"
title: "Adaptive workloads and explainable control profiles"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/39-adaptive-systems-control"
contract_level: 3
design_path: "docs/implementation/39-adaptive-systems-control.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F52","F74","F77"]
prior_document_sha256: "f1f400fb37827ece842b537fbcc1d8a27bd33104b0c6f8f63ae62627105cac51"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e7d5319aed5514313ec04ab6196f59261590e4fc6518e20bba0ef26e05fa729d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Adaptive workloads and explainable control profiles

**Revision 059:** [Scoped design refinement](401-r059-adaptive-implementation-handoff.md); applies only to the named candidate profiles.
**F74 refines F52; G6.** Recommendations/canaries already exist in Rev006. Specify independent controllers without changing precision, transactional consistency, authorization, residency or durability to optimize performance.
 
| Controller | Proposal inputs | First supported action and control |
|---|---|---|
| Query | Authorized plan/estimate/actual row and work statistics | Equivalent alternatives only. Compare exact outputs, errors and requested ordering, otherwise reject. |
| Index | Predicate patterns, benefit and write cost | Shadow create/retire; never drop sole constraint-supporting index or switch before catalog activation. |
| Storage | Row/column mix, scans and tier-retention metadata | Stage layout, verify exact contents/versions and publish with operator permission. |
| Partitions | Timestamped hotspot distribution, resource and placement | Ask F77 for bounded plan; no move on transient signal alone. |
| Compression | Bounded approved sample, compression+CPU estimate | Qualified version/codec and dictionary scope; authenticated round-trip/limits checked before cutover. |
| Cache | Hit/miss/eviction counters, scoped resource quotas | Reallocate within reservation/context; never reuse across policy/tenant and no weakening durability. |
| Workload prediction | Historical trends and uncertainty | Forecast capacity/I/O/storage and report assumptions; no automatic external provisioning by default. |
| Anomaly detection | Integrity flags, latency, workload and throttling | Classify suspected cause; don't alter data or infer corruption from a metric alone. |
| Maintenance | Staleness, compaction amplification, vacuum and index lag | Schedule bounded work with backup/read/CDC pins; stop under unsafe lag, pressure or changed policy. |
| Explainability | Redacted plan/candidates, estimates and measured counters | Reason and exclusions scoped to caller; no fabricated measurement or hidden predicates exposed. |
 
Proposal record binds tenant, target authority/policy epoch, inputs/context/profile, confidence, approved resource envelope, failure threshold, dry-run plan, canary key and rollback or operator pause. Default mutating actions off, triggered only by scoped prior policy and verified conditions. Limit concurrent candidates per tenant/controller using configurable policy; cooldown/hysteresis to avoid oscillation; current workloads may reject maintenance. Future automated permission still cannot alter numeric meaning, privacy, consistency or provider semantics. Log approved decisions/redacted evidence. Simulator and independent exact oracle must compare receipts and typed values, not just latency. **C-74:** incorrect rewrite, unsupported compression or precision downgrade, pinned vacuum, underspecified placement and stale policy all refuse/rollback. Confirm valid canary can be stopped reversibly.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L19: literal candidate | Review context |
| Does not own | L19: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L19: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L19: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L19: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L19: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Testing | L19: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L19: literal candidate | Review context |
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
