---
document_id: "SDB-DOC-00B8825B9696934C6B89"
title: "SDL-TS1 coverage, isolated execution and future streaming boundary"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/143-sdl-ts1-coverage-and-release"
contract_level: 3
design_path: "docs/implementation/143-sdl-ts1-coverage-and-release.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-00B8825B9696934C6B89-R166-01"]
test_ids: ["TEST-00B8825B9696934C6B89-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "ca2f7d6e902009e286423d0bcf150f4e94285fb036ba87aff25e39a95c44c31a"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5ec5e77c88759636e3da8f96aadd4f2480a8a75b2ee786c36368410e178b895b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-00B8825B9696934C6B89-R166-01","test":"TEST-00B8825B9696934C6B89-R166-01","status":"NotRun"}]
---

# SDL-TS1 coverage, isolated execution and future streaming boundary

**Design only.** The existing typed series model supplies typed samples and verified coverage. The adapter performs [exact bucket calculations](142-sdl-ts1-buckets-and-exact-aggregates.md) in query. The planner never makes a partial or unknown source authoritative.

1. Bind an admitted series, declared event-time axis, immutable sample identity, numeric field types, snapshot/epoch and grants. If a series cannot provide the requested exact ordered range, allowed reference staging may reorder all source rows under budget and scope; otherwise refuse. Bind WHERE predicates and aggregate permissions (including count) before deciding that a range is empty. No raw provider paths or uploaded scripts in query.
2. Require complete authorized range coverage under the chosen snapshot, including any declared retention gaps, missing members or unresolved provenance. A complete view can have no data; a lost shard/partition, expired history or unverified read cannot stand for zero. Distinguish ResourceExhausted, CoverageUnavailable, stale/denied scope, malformed required sample and unsupported axis. Never synthesize gap-fill from unverified missing bytes.
3. Traverse exact ranges, filter, reduce in deterministic order, and publish a privately buffered typed result only after checks and current authorization. Snapshot evidence records qualified series/axis/version, actual clipped range and profile. Cancellation, late scope revocation, bad sample, budget failure or incomplete end invalidates output before publication; no partial aggregates. Still release all query-owned resources, not the enclosing host’s transaction.
4. A later materialized/index/columnar candidate must check same axis, immutable version/context and coverage; verify stable ordering and exact reduction behavior. Capacity cannot silently trigger an approximate SUM, cap bucket cardinality invisibly or reorder a tie away. A completed source or zero-row status is not a claim about data visible outside approved scope.

## Boundary to CDC, distributed and live windows

STREAM1/STREAM2 provide ordered committed changes and resume state, not event-time windows. A later live profile must explicitly model watermark authority, allowed lateness, exact corrections/retractions, publication identity, bounded retained history, and restart/reprocessing without exactly-once external effects. Distributed summaries need a provable complete shard set, pinned epochs and exact deterministic merge semantics, including deduplication by admitted sample identity. No streaming watermark, completeness beyond the captured range/snapshot, multiple time axes, calendar buckets, resampling/interpolation, or late arrival policy is activated by SDL-TS1.

Use [timestamp](../../crates/samueldb-model/src/timeseries/timestamp.contract.md), [sample](../../crates/samueldb-model/src/timeseries/sample.contract.md), [window](../../crates/samueldb-model/src/timeseries/window.contract.md) and [query aggregates](../../crates/samueldb-query/src/execution/aggregation.contract.md). Model/parser does not own authorization or aggregate execution. See [fixtures and path plan](144-sdl-ts1-fixtures-and-paths.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L12: literal candidate | Review context |
| Does not own | L1: SDL-TS1 coverage, isolated execution and future streaming boundary | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L6: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: SDL-TS1 coverage, isolated execution and future streaming boundary | Review section |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [141-sdl-ts1-time-series-profile.md](141-sdl-ts1-time-series-profile.md) · [237-p037-event-time-window-corrections.md](237-p037-event-time-window-corrections.md).

**REQ-00B8825B9696934C6B89-R166-01.** TS1 coverage MUST bind exact retained recorded cut and half-open interval; missing coverage refuses, and observations admitted after the cut cannot alter its apparent full or empty results.

**TEST-00B8825B9696934C6B89-R166-01 (NotRun; verifies REQ-00B8825B9696934C6B89-R166-01).** NotRun: Query [0,10) at cut A with proved empty interior; sample at tick 9 recorded at B appears only under B, and removing required A coverage makes A unavailable not empty.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
