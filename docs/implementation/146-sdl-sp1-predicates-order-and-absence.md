---
document_id: "SDB-DOC-4DC5B52CF32B0163C02A"
title: "SDL-SP1 exact boundary predicates and results"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/146-sdl-sp1-predicates-order-and-absence"
contract_level: 3
design_path: "docs/implementation/146-sdl-sp1-predicates-order-and-absence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4DC5B52CF32B0163C02A-R195-01","REQ-4DC5B52CF32B0163C02A-R196-01"]
test_ids: ["TEST-4DC5B52CF32B0163C02A-R195-01","TEST-4DC5B52CF32B0163C02A-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "98c779d9b281da493c12584f50df30808a44c89a6ab45acac09a82bf6e3934e7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6652378e872c90b854b3366425c2269d4d1305751796b7eea5baf8f1ae33b46e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-4DC5B52CF32B0163C02A-R195-01","test":"TEST-4DC5B52CF32B0163C02A-R195-01","status":"NotRun"},{"requirement":"REQ-4DC5B52CF32B0163C02A-R196-01","test":"TEST-4DC5B52CF32B0163C02A-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-SP1-filter-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-SP1 exact boundary predicates and results

Points and rectangle bounds use exact authored scalar comparisons in one planar axis/unit domain. No epsilon, box widening for non-index evaluation, tolerance-based “touch” or float projection. An initial rectangle can be expressed symbolically as the product of two closed intervals. A point is a singleton inside this predicate math, not a degenerate Rectangle encoded by setting min=max.

| Case | Exact predicate |
|---|---|
| Point INTERSECTS query rectangle | xmin ≤ x ≤ xmax and ymin ≤ y ≤ ymax. Boundary counts as intersection. |
| Rectangle INTERSECTS query rectangle | On each axis, max(lower bounds) ≤ min(upper bounds); require both axes. Shared borders and corners count, even without positive overlap area. |
| Point CONTAINED_CLOSED query rectangle | Same inclusion predicate as Point INTERSECTS; on-boundary point qualifies. |
| Rectangle CONTAINED_CLOSED query rectangle | Both stored intervals lie inside the corresponding closed query intervals; inclusive for exact equality/shared border. A rectangle merely touching from outside does not satisfy containment. |

All comparisons consume exact numeric comparator/shape grants; the predicate itself need not subtract or multiply huge coordinates. [PostGIS ST_Intersects](https://postgis.net/docs/ST_Intersects.html) is precedent for geometry intersection meaning at least one common point. `CONTAINED_CLOSED` is an explicit native name for this restricted predicate, not general OGC WITHIN/TOUCHES behavior. No geodesic semantics or area/distance computation.

## Reference evaluation

1. Resolve object, geometry field, projection and residual fields by authorized IDs in a pinned snapshot. Scope-check right to use geometry predicate, order keys and each returned field. For a denied field do not reveal that it exists. Unsupported rights transformations, incomplete authorized visibility or stale scope are a refusal; do not substitute Null or false predicate for access denial.
2. Validate typed query rectangle, immutable descriptor and provider before scanning. For eligible stored rows validate geometry domain, type, reference space and bounds exactly. Corrupt/ambiguous required spatial rows encountered on the authoritative execution path are integrity failures, not false/no-match, automatically swapped coordinates, coerced empty shapes or zero area.
3. Walk authoritative rows in ascending typed primary key, test the exact spatial predicate then optional residual using SDL’s typed filter. Only TRUE passes. LIMIT restricts output after both filters, not rows scanned, not a promise to stop candidate verification at an unsafe boundary. Complete eligible coverage is required through the chosen stopping point; clean EOF is distinct from unavailable coverage. Never use bounding candidates as final results unchecked.
4. Private buffered projection publishes only on complete permitted outcome; budget, invalid read, cancel or scope change before that point returns no ordinary partial rows. Result indicates exact predicate/space version and scoped snapshot evidence, not an assertion about world coordinates, pre-snapshot history or unrequested shapes. No mutations or geometry writes.

Seams: [geometry](../../crates/samueldb-model/src/spatial/geometry.contract.md), [coordinate domain](../../crates/samueldb-model/src/spatial/coordinate.contract.md) and [query validation](../../crates/samueldb-query/src/validation.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L1: SDL-SP1 exact boundary predicates and results | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L19: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | L19: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L16: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

MODEL-SP1-box-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive exact planar box predicates on supplied Point or Rectangle and exact query Rectangle, homogeneous Integer coordinates with identical declared space/version, axis order and unit context. Require strict min<max on each Rect axis. Point intersection/containment = xmin<=x<=xmax and ymin<=y<=ymax; rectangle intersects iff on both axes max(loA,loB)<=min(hiA,hiB), contained iff each stored bound within query bounds inclusive. No area, geography, transform, general topology, spatial joins or provider. Compare exact integers through qualified type comparator; no subtraction/float. Return Bool for qualified operands only; invalid/missing geometry or space mismatch is typed refusal not false.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus spatial/coordinate.rs, spatial/geometry.rs, spatial/mod.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [coordinate.contract.md](../../crates/samueldb-model/src/spatial/coordinate.contract.md) · [geometry.contract.md](../../crates/samueldb-model/src/spatial/geometry.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/spatial/mod.contract.md).

**REQ-4DC5B52CF32B0163C02A-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority.

**TEST-4DC5B52CF32B0163C02A-R195-01 (NotRun; verifies REQ-4DC5B52CF32B0163C02A-R195-01).** Governing profile-level acceptance: Stored point (2,2) intersects and lies in closed box [0,0,2,2]; stored rect [2,2,3,3] intersects at corner but not contained; disjoint [3,3,4,4] false; degenerate box and equal bytes with different axis version fail. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-SP1-filter-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Finite complete synthetic collection ordered by unique exact typed Integer primary key and immutable declared geometry field with MODEL-SP1-box-pure compatible Integer planar point/rectangle space. Bind exact geometry use, stable order, projected scalar fields and optional direct exact scalar equality residual under fixture descriptor before enumeration, including LIMIT 0. Validate strict box and same space/axes version before scan. For each authoritative supplied row, check required geometry/type/domain; inclusive INTERSECTS or CONTAINED_CLOSED via approved model helper, then scalar residual; TRUE predicate only. No index or candidate bounding shortcut. Scan in checked ascending key order, cap post-filter, return complete authorized fixture projection of admitted ordered prefix. Invalid geometry/space/context or inability to validate ordered extent refuses rather than false. No coordinate transform/topology join/live provider.

Select separate default-off query-sp1-filter-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/spatial_filter.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [spatial_filter.contract.md](../../crates/samueldb-query/src/execution/spatial_filter.contract.md).

**REQ-4DC5B52CF32B0163C02A-R196-01.** The selected QUERY-SP1-filter-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-4DC5B52CF32B0163C02A-R196-01 (NotRun; verifies REQ-4DC5B52CF32B0163C02A-R196-01).** Rows key1 point(2,2), key2 rect[2,2,3,3], key3 disjoint[3,3,4,4], query [0,0,2,2]. INTERSECTS returns 1,2; CONTAINED returns 1. Limit1 returns key1 only after declared filter. Wrong axis descriptor refuses, not no-match. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-SP1-filter-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
