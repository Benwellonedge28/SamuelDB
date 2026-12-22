---
document_id: "SDB-DOC-895525FF440BA05FD720"
title: "Exact observation ordering, watermark witnesses and event-time calibration"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/394-r058-ingestion-time-contract"
contract_level: 3
design_path: "docs/implementation/394-r058-ingestion-time-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F34","F36","F37","F40","F43","F68"]
prior_document_sha256: "8c51ce74e2e6d525c2d261e27e1e60bcab0e3f10f34c2b3572950314f69a5133"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "45b51673b8cdf0e1a295b09f50cf2bd0f9ce586825fb64a2c0d03d8e0f8589df"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact observation ordering, watermark witnesses and event-time calibration

**Revision 058 candidate · F34/F36/F37/F40/F43/F68.** Refines [temporal contexts](31-temporal-and-measurement-contexts.md), [event-time correction](237-p037-event-time-window-corrections.md), and [scientific observation interchange](302-p095-scientific-observations.md).

## Stable exact order preserves original precision

At one pinned recorded cut and immutable event-time context, sort admitted observations by exact normalized tick, canonical source ID bytes, source incarnation and unsigned sequence (last two ordered numerically in this profile). Inexact tick conversion refuses; preserve original precision/units and don't round. Equal ticks are not duplicate identity, and arrival order need not be sequence order. Same source/incarnation/sequence with different canonical digest conflicts. Fixture seq8 then seq7 at tick120 produce 7 then 8 on complete read; half-tick value refuses in this profile.

## Watermark needs applied evidence for every member

Pin exact source/incarnation membership. Each member supplies a monotonic watermark witness bound to an exact applied input prefix. Effective watermark is min of valid member ticks; unknown member means no qualified finalization. If a newer advertised tick has unapplied prefix, preserve prior still-qualified witness if available. A fixed bucket [start,end) may first publish only when coverage and effective watermark≥end qualify; later correction follows separate approved rules. Never infer idle source removal by timeout; version any explicit membership change. A20/B10 can publish [5,10) but not [10,15); B18 with unapplied prefix has no effect until applied.

## Calibrate against occurrence time

Typed calibrated observations bind exact immutable calibration revision, source/channel, unit and versioned half-open validity bounds. Resolve available revision at pinned catalog cut and compare validity with admitted event time, not ingestion or commit clocks. Incomparable or out-of-range observation cannot publish calibrated value; explicit raw evidence may use another qualified profile. Corrections are derived lineage, not rewritten history. Event at 9 arriving at 12 qualifies calibration [0,10); event at 10 refuses that version even if it arrived at 9. Later replacement does not mutate an existing published observation.

### Civil time at the adapter

The exact-tick profile accepts already qualified instants. A civil timestamp must be explicitly converted through a pinned zone-rules version with request-specified disambiguation; no local default zone or device wall clock. If the civil time is ambiguous, absent in that zone, or not exactly representable at the target tick, refuse before ordering or watermark comparison. Preserve original timestamp precision and policy reference separately. Fixture two possible instants for one supplied civil time without disambiguation yield no ordered observation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L11: literal candidate | Review context |
| Requirements | L19: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L1: Exact observation ordering, watermark witnesses and event-time calibration | Review section |
| Resource safety | L11: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L9: Watermark needs applied evidence for every member | Review section |
| Testing | L9: Watermark needs applied evidence for every member | Review section |
| Acceptance criteria | L9: Watermark needs applied evidence for every member | Review section |
| Traceability | L7: literal candidate | Review context |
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
