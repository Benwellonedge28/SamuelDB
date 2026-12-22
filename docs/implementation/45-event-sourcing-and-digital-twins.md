---
document_id: "SDB-DOC-71A7D8F5924117453900"
title: "Event-sourced state, simulation histories and digital twins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-71A7D8F5924117453900-R195-01"]
test_ids: ["TEST-71A7D8F5924117453900-R195-01"]
referenced_requirement_ids: ["F40","F43","F65","F68","F69","F80"]
prior_document_sha256: "9b825d7fd30e6b7ba71c7ba80bb50dd8a0d79529e29e2dc73470710b0e6402fd"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e91d42fbc59ed9877362f0c456ed92f0196f0d819fac8e842dcd16cdbf1e75fa"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-71A7D8F5924117453900-R195-01","test":"TEST-71A7D8F5924117453900-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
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


## Revision 195 — Candidate design closure

Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Inert event candidate construction only on complete supplied synthetic descriptor and typed scalar payload. Separate supplied stream, aggregate, event identity kinds (opaque typed fixture IDs, never generated receipt), declared event/type versions and exact expected-stream revision (unsigned canonical semantic count, comparison only; do not reserve/advance). Event metadata contains explicit event/effective and observed signed Integer tick values with their own registered synthetic axis/context/version, supplied origin/source kind; no ambient clock, recorded frontier absent at proposal. Reject a recorded coordinate asserted in proposal, unknown version, mismatched source/stream identity or incompatible declared payload type. Preserve expected revision and event identity in candidate rather than dedupe, append or compare against another live stream. For digital twin optional semantic origin variant Observed or Simulated binds exact supplied model/version, branch/source descriptor and declared observation context; preserve variant distinctly even when numeric values/ticks equal. An inert simulated candidate is never observed evidence, live control or published state. Return one complete immutable typed candidate for caller, no effect/receipt/version/recorded position assigned. No provider, replay, state reduction, durable transaction, policy, command, simulation, AI or actuator. Payload narrow homogeneous existing G1-V scalar (Integer/Text/etc exact declared); no nested/measurement conversion. Real event append/replay and twin dynamic state remain separately gated; positive candidate output itself has no authority.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions domain_event.rs, event/event.rs, event/event_metadata.rs, event/mod.rs, digital_twin.rs under separate default-off model-event1-candidate-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [domain_event.contract.md](../../crates/samueldb-model/src/domain_event.contract.md) · [event.contract.md](../../crates/samueldb-model/src/event/event.contract.md) · [event_metadata.contract.md](../../crates/samueldb-model/src/event/event_metadata.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/event/mod.contract.md) · [digital_twin.contract.md](../../crates/samueldb-model/src/digital_twin.contract.md).

**REQ-71A7D8F5924117453900-R195-01.** The MODEL-EVENT1-candidate-pure scope MUST implement the exact positive fixture algorithm, preserve typed context and expose no unqualified database or mutation result.

**TEST-71A7D8F5924117453900-R195-01 (NotRun; verifies REQ-71A7D8F5924117453900-R195-01).** Fixture stream S, aggregate A, event E, schema v2, expected stream revision 9, exact Integer 23, effective tick10 observed17: construct inert candidate preserving each field with recorded position absent. Supply v1 or forged recorded20 -> refusal. Same values and times under simulated vs observed twin origin retain distinct tags; no durable statement, append or effect. Governing acceptance compares complete typed artifact and all authority/resource negatives; actual tests NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-EVENT1-candidate-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
