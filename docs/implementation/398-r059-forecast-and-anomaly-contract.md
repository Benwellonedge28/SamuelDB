---
document_id: "SDB-DOC-D9E2DC5D497C221621D1"
title: "Capacity forecast calibration and durable anomaly episodes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/398-r059-forecast-and-anomaly-contract"
contract_level: 3
design_path: "docs/implementation/398-r059-forecast-and-anomaly-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F26","F52","F56","F74"]
prior_document_sha256: "7500e951b95e48a7f6705b1fa9a5a790a41bde1ebfe422a538bc1758a5401756"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "927acc9e404cfcf2dd4cc966443117b1f1928055c1f6636ee3a62c72802d8896"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Capacity forecast calibration and durable anomaly episodes

**Revision 059 candidate · F26/F52/F56/F74.** Refines [capacity forecasting](261-p078-workload-forecasting.md), [anomaly classes](243-p076-anomaly-classification.md), and [paired canary evidence](326-r048-adaptive-contract.md).

## Forecast confidence is evidence, not provisioning permission

Pin metric/unit, scope, meter/topology/config epochs, data cut, step and horizon. Admit only contiguous observed comparable closed buckets up to the cut. For an empirical two-sided interval use signed actual−forecast residuals from prior walk-forward forecasts each fit exclusively from samples preceding its own origin, with the same units/epochs. For configured rational percentile q use exact nearest-rank ceil(q·n) clamped to 1..n. Unqualified or too-small sample yields interval Unavailable, not spurious zero width; qualified point estimate may be separate. Does not promise probabilistic coverage or authority to provision or throttle. Fixture point 10, residuals [−2,−1,4,9], qL=1/4 and qU=3/4 → [8,14]; post-cut observation or changed topology cannot qualify this interval.

## Confirm and close episodes on qualified runs only

Bind stable SignalKey to exact scope, meter epoch, series, immutable baseline/rule and episode's first qualifying window. Process only monotonically closed windows. Confirm after configured N consecutive qualified high windows; unknown breaks streak without proving healthy. Close confirmed alert after configured M consecutive qualified healthy windows or explicit policy expiry with separate expiry outcome. Heartbeat loss yields unknown; operator acknowledgement and measured recovery are separate authorized facts. Identical duplicate window is a no-op; divergent duplicate invalidates evidence and requires new epoch, not rewriting history. Confirmed integrity signal follows the independent corruption response path; do not auto-repair from performance. With N=M=2, high/missing/high/high confirms once, acknowledgement does not close, then healthy/missing/healthy/healthy closes at the eighth window.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L1: Capacity forecast calibration and durable anomaly episodes | Review section |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L5: Forecast confidence is evidence, not provisioning permission | Review section |
| Testing | L5: Forecast confidence is evidence, not provisioning permission | Review section |
| Acceptance criteria | L5: Forecast confidence is evidence, not provisioning permission | Review section |
| Traceability | L11: literal candidate | Review context |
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
