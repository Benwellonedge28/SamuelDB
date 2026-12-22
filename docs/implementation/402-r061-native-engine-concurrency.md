---
document_id: "SDB-DOC-6424DBB5BDAAE8D44B33"
title: "Native concurrency in the Safe Rust engine"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/402-r061-native-engine-concurrency"
contract_level: 3
design_path: "docs/implementation/402-r061-native-engine-concurrency.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "4c6426059a645c778abc4c1680ce7d66ea0a9a717df537a1c3e4bcfe8c498404"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe2137cdd4a79a6dad9d4f7f280fdbc3d3e7d88992172b4876729ae2f0c3bb26"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Native concurrency in the Safe Rust engine

**Revision 063:** [Native worker lifecycle](404-r063-native-worker-lifecycle-and-reduction.md) binds grants, drain, memory and exact reduction without a new runtime crate.

**Revision 062:** [Exact local concurrent-writer contract](403-r062-native-concurrent-writer-profile.md), plus [native executor](../../crates/samueldb-query/src/execution/executor.contract.md) and [deterministic merge](../../crates/samueldb-query/src/execution/sort.contract.md) candidate subprofiles.

**Revision 061 · architecture decision, design only.** This applies to the core engine, not merely to the server, SDK or distributed router. [G1-V](85-g1v-embedded-api-and-snapshots.md) and [D1C](70-d1c-typed-embedded-profile.md) initially share the coherent-read/single-active-writer shape. [Serializable predicate validation](205-p021-serializable-predicate-conflicts.md) governs a separately admitted concurrent-write candidate. This does not activate a runtime profile or change the current durability format.

| Capability | Initial embedded profile | Later qualified native concurrent-write profile |
|---|---|---|
| Concurrent snapshots | Multiple read handles may overlap one writer, each retaining one coherent root and exact catalogue epoch. Readers do not run through an application lock or a service. | Same pins, bounded retained storage and independently scheduled read work. |
| Write staging | One active writer owns mutable staging; a second is a typed Busy pre-admission refusal. | Multiple independent unique write handles stage privately at explicit admitted snapshots, with scope/grant and exact read/set evidence. |
| Decision and visibility | One publication authority; reader sees old committed state during ordinary private staging or file-barrier wait, never part of a new root. | One validation/decision order; disjoint work can stage in parallel and commit in approved order. Overlaps, unprovable read dependencies or truncated validation history cannot authorize commit. |
| Parallel query/operators | No blanket promise. Existing typed scans preserve snapshot and comparator order; work is bounded. | Require qualified deterministic merge, same error/visibility semantics and a shared resource envelope; no inference from thread count or hardware. |

## Ownership and scheduling

Use owned immutable snapshot data and Safe Rust synchronization behind engine ports. Use a short coherent publication/capture boundary and separate scoped writer/decision lease; a mutex guard must not be held across caller callbacks, blocked transport, unbounded work or asynchronous waits. Logical serialization leases may remain held across necessary durability steps without locking unrelated pinned readers. New admission and publication obey authority and shutdown fencing. The resource owner accounts one physical root charge plus distinct pin/worker grants, and quota, deadline and cancellation apply in-process. No unbounded queue, hidden thread pool or mandatory async/cloud runtime. No unsafe code, unsafe thread-safety assertion, new storage provider or third-party database is required by this design. Named thread-safe facade/worker traits and target compatibility require evidence; platforms without qualified native threads may expose only their separately admitted profile, never claim unsupported parallelism.

## First exact concurrent-write rule

Request an explicit concurrent-write profile. Authority obtains unique per-transaction staging scope and pins read snapshot with bounded read/predicate/constraint evidence. When a candidate enters the ordered decision gate, compare its base write versions and every result-relevant dependency against complete committed changes to the current frontier, checking schema, policy and fence in the same serialization order. Disjoint winners may progress; same-key overlap, missing journal scope or conflicting predicate refuses before terminal. A successful durability decision and publication still require their existing authorities and receipts. Cancellation after possible terminal write is not a second effect or false abort. No global/partition consistency guarantee is introduced by local parallel staging.

## Observable tests

1. Pause a baseline writer during private preparation and independently run an old pinned reader; after publication only newly admitted readers see the new coherent root. Verify no lock tied to the writer's storage barrier prevents safe pinned traversal.
2. In concurrent-write fixture hold two private writers concurrently. Disjoint keys can both commit with valid state; same key or write-skew dependencies cannot both use stale evidence. An empty [20,30) predicate conflicts with insert 25 but not necessarily 30.
3. Kill or cancel a staged writer and confirm only its grants return. Force uncertainty after terminal submission; use the original scoped receipt route independent of task scheduling. Replay must not reapply.
4. Bound admission under pressure, show readers eventually release pins, and test equality of observable query results and error phase across admitted execution schedules. A passing artifact or single-thread simulation does not qualify thread safety or host durability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | L16: Ownership and scheduling | Review section |
| Does not own | L18: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | L22: literal candidate | Review context |
| Data model | L22: literal candidate | Review context |
| Interfaces | L22: literal candidate | Review context |
| Behaviour | L18: literal candidate | Review context |
| Integration | L18: literal candidate | Review context |
| Concurrency | L1: Native concurrency in the Safe Rust engine | Review section |
| Scalability | L18: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L18: literal candidate | Review context |
| Security | L1: Native concurrency in the Safe Rust engine | Review section |
| Errors | L18: literal candidate | Review context |
| Recovery | L28: literal candidate | Review context |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | L24: Observable tests | Review section |
| Acceptance criteria | L29: literal candidate | Review context |
| Traceability | L18: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–20, Ownership and scheduling; L19: Use owned immutable snapshot data and Safe Rust synchronization behind engine ports. Use a short coherent publication/capture boundary and separate scoped writer/decision lease; a mutex guard must not be held across caller callbacks, blocked transport, unbounded work or asynchronous waits. Logical serialization leases may remain held across necessary durability steps without locking unrelated pinned readers. New admission and publication obey authority and shutdown fencing. The resource owner ac […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L17–20, Ownership and scheduling; L19: Use owned immutable snapshot data and Safe Rust synchronization behind engine ports. Use a short coherent publication/capture boundary and separate scoped writer/decision lease; a mutex guard must not be held across caller callbacks, blocked transport, unbounded work or asynchronous waits. Logical serialization leases may remain held across necessary durability steps without locking unrelated pinned readers. New admission and publication obey authority and shutdown fencing. The resource owner ac […] | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
