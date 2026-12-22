---
document_id: "SDB-DOC-453509C3390181E2D256"
title: "Sample accounting, exact canaries and owner-controlled adaptation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/326-r048-adaptive-contract"
contract_level: 3
design_path: "docs/implementation/326-r048-adaptive-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F52","F56","F74"]
prior_document_sha256: "d0f0367ece3e325f813e59a0a6445e8c6a27aa08eb089ee03d4b6739b5ac759a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "29045b4b351d58e7d198e53ae8b2a3c810f2c016a80658a2f115acd11b55d8ed"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Sample accounting, exact canaries and owner-controlled adaptation

**Revision 059:** [Scoped design refinement](398-r059-forecast-and-anomaly-contract.md); applies only to the named candidate profiles.

**Revision 048 candidate · F02/F52/F56/F74.** Refines [ADI telemetry](master-subdesigns/M17-workload-telemetry.md), [shadow evidence](198-adaptive-plan-feedback-and-shadow.md), [activation gates](199-adaptive-promotion-and-rollback.md), and [adaptive coordination](15-adaptive-governance-and-integrity.md).

## Seal measurement windows before decisions

Scope an observation window to tenant, profile, catalog/policy epochs, measurement version, and stable window identity. The sampler assigns expected attempt IDs before collection; a sealed immutable window binds their canonical order and outcomes. Separate Unscheduled, ScheduledMissing, ExplicitlySkipped and Observed. Scheduled skips and missing attempts stay in the coverage denominator; numeric zero belongs only to Observed. Same ID and bytes is a no-op; a conflicting duplicate invalidates the window, not its whole tenant. Keep admission, completion, lock wait and elapsed contributions distinct. Cancel leaves no usable seal; newer epochs never fill prior holes. Fixture: 10 scheduled, 8 observed with one numeric zero, one timeout and one missing gives coverage 8/10 regardless of benign replay.

## Fair paired canaries

Pin metric units, thresholds, strata and the exact workload/cut before dispatch. Bind paired baseline/candidate attempt IDs and alternate order by ordinal parity within each stratum. Record failure and noncompletion rather than discarding them to improve timing. Nearest-rank percentile uses ceil(n·p/100) for integer p in 1..100 on sorted valid measurements; enforce sufficient coverage and hard mismatch vetoes first. Compare ratios by exact cross multiplication; zero baseline accepts only zero unless a separately declared absolute threshold applies. No post hoc pooling/alternate metric choice. Fixture: 20 baselines of 100, 18 candidates of 100 plus two of 106, give p95 106; fail 105% limit. Timing out one slow pair must not certify a survivor-only result.

## Effects remain owned by the subsystem

Before dispatch, CAS a journal intent binding proposal, scope, owner, current policy/expected owner generation, action digest, immutable evaluation evidence and stable subsystem idempotency key. Call only the owner's ordinary authorized conditional interface, rechecking policy at dispatch. Crash or ambiguous reply is Unresolved; resolve that same scoped identity, never send a new key or issue inverse effects. Compensate only via a fresh qualified owner decision including intervening writes/pins and current policy. If unsafe, mark NeedsOperator without installing old data or weakening service. Fixture cutover g7→g8 loses reply: recover g8 by receipt, no second cutover; a later g8 write cannot disappear by assigning pointer g7.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L17: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L17: literal candidate | Review context |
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
