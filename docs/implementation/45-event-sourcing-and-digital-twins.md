---
document_id: "SDB-DOC-71A7D8F5924117453900"
title: "Event-sourced state, simulation histories and digital twins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/45-event-sourcing-and-digital-twins"
contract_level: 3
design_path: "docs/implementation/45-event-sourcing-and-digital-twins.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F40","F43","F65","F68","F69","F80"]
prior_document_sha256: "9b825d7fd30e6b7ba71c7ba80bb50dd8a0d79529e29e2dc73470710b0e6402fd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fc8d8227c7c6b20f1ff6d25f86039256ed287ea592055dfa21788f9afe38e68c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Event-sourced state, simulation histories and digital twins
**F80; G6 after F40/F43/F65/F68/F69.** Prior docs describe event and specialist data representations; this profile defines durable event logs and evolving physical/digital observations independent of operational WAL and CDC retention.
 
EventStreamDescriptor = scoped stream ID, aggregate identity and writer epoch, typed schema versions, immutable event sequence/frontier and retention/approval rules. Append(expected_stream_version, event_id, event_type_version, typed payload, effective_time, recorded_frontier) is one qualified transaction with scoped dedupe and compare-and-set; no rewriting accepted events. Corrections/supersession are appended, archive and retention policies apply to use and access. Separate ImmutableEventLog (domain data) from recovery WAL (truncatable) and CDC lease (delivery). Replay into future typed state uses approved deterministic projection semantics and versioned migration; unknown required events stop qualified projection, do not skip. Checkpoint+event frontier validated against pure replay; replay cannot trigger real external effects. Stream subscription starts from authorized snapshot+cursor, with terminal completeness, at-least-once semantics and explicit resnapshot.
 
DigitalTwinDescriptor = model/version, physical subject scope, geometry/frame and units, sensors/calibration versions, simulation code/fixture fingerprints, branch lineage and scenario assumptions. Observation = effective/observed time, source/uncertainty, typed values and consent/residency metadata. Predicted/simulated values separate from observed facts and control decisions. Version geometry/parameters atomically; do not rewrite historical provenance; store sparse or high-dimensional typed results with bounded chunking. Future external simulator/AI/actuator is an optional authorized producer, not mandatory compute or automatic control inside the database. Use branch workspaces for what-if simulations; accepted reports cannot promote provisional predictions unless separate application decision and merge evidence exist. Scientific exports preserve unit/dtype/uncertainty, revisions and role restrictions.
 
**C-80:** ordering across duplicate/effective-time-late events, replay from zero vs checkpoint, schema compatibility, unavailable legacy reducer, no real effects on replay, different calibration and changed geometry at two snapshots, forecast distinct from observation, verified AP1 preserves event/time/dtype and authorized history coverage.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L4: literal candidate | Review context |
| Requirements | L4: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L4: literal candidate | Review context |
| Integration | L6: literal candidate | Review context |
| Concurrency | L4: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L4: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L4: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L2: literal candidate | Review context |
| Observability | L6: literal candidate | Review context |
| Testing | L6: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Event-sourced state, simulation histories and digital twins | Review section |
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
