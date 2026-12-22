---
document_id: "SDB-DOC-F4B5E5927212BFB08579"
title: "P034: exact bounded simple graph paths"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/218-p034-exact-multi-hop-paths"
contract_level: 3
design_path: "docs/implementation/218-p034-exact-multi-hop-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F4B5E5927212BFB08579-R195-01","REQ-F4B5E5927212BFB08579-R196-01"]
test_ids: ["TEST-F4B5E5927212BFB08579-R195-01","TEST-F4B5E5927212BFB08579-R196-01"]
referenced_requirement_ids: ["F39","P034"]
prior_document_sha256: "56fe412895592dbafa528c53ad1cdbd73ba6be0a50fea3033fda671f9022e983"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8b8f41e949debcc1466f31e9a7eca30c7f87ace518186f4ca25acadac9f8b14c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-F4B5E5927212BFB08579-R195-01","test":"TEST-F4B5E5927212BFB08579-R195-01","status":"NotRun"},{"requirement":"REQ-F4B5E5927212BFB08579-R196-01","test":"TEST-F4B5E5927212BFB08579-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-REACH1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# P034: exact bounded simple graph paths

**F39 candidate.** Bind authorized seed/endpoints, exact directed/undirected relation IDs, schema/comparator, recorded cut or separately qualified valid-time view, closed depth range, output ordering and resource grant. Discover candidates, then verify authoritative edge plus both endpoints and current permissions at each hop before expanding. Undirected edge traverses either way without inventing a second identity; parallel edges remain distinct. Stable path identity is start ID followed by edge and endpoint sequence.

Enumerate simple paths with path-local node membership, not global visited. Deterministic neighbor order is canonical edge then endpoint ID; exact ordering uses the declared path sequence comparator. For shortest unweighted reachability, bounded BFS may retain the first qualified shortest path with canonical neighbor and FIFO tie order; only separately requested simple-path enumeration returns all paths. No implicit weighting or unspecified recursive behavior. Charge visits/edges/path storage and verify authorized result before output fence. Exhaustion or revocation cannot imply no path or a complete answer. Resume not available unless separately qualified pin/token preserves full search state; no unqualified offset replay.

Fixtures: diamond has two paths, independent parallel edges distinguish identities, self-loop excluded from nonzero-length simple path, denied intermediate never changes authorized distance. Initial profile admits zero-hop path only for seed matching target and requested minimum zero.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Use only complete fully supplied finite synthetic directed graph with opaque typed node and edge identity values in an exact single graph descriptor/version, not generic Types Reference or a persisted graph entity. Accept separately declared node/edge kinds and optional scalar property descriptors only; no recursive property tree or generic nested Value. Validate unique node IDs, unique edge IDs, exact graph membership and directed source/target identities and expected endpoint kinds, no hidden/unavailable endpoint in this fully supplied fixture. Comparator is declared canonical graph identity order under admitted owner typed comparator, distinct node/edge types. Incidence witness validates each named edge then its recorded source/target pair; reject disconnected or reversed sequence (no implicit undirected path). Simple path search uses path-local visited node identities; sorted adjacency per admitted edge identity then endpoint order; iterative DFS stack with explicit position, enumerate bounded depth [min,max] inclusive; emit path when target reached and depth within bound, stop extension at target because revisiting target violates simple path; zero-hop only seed=target and min=0. Parallel edges remain distinct; self-loop cannot extend simple path. Verify all fixture identities/edge endpoints first, no missing source extent or inferred live completeness. Store each complete candidate privately and compare path identity by start then edge/endpoint list under same comparator; traversal order equals pre-order lexicographic when target only terminates, no sorting by score/label. Return ordered complete requested paths under finite admitted work/output grant; explicit refusal on bound exhaustion, only mathematically feasible paths are emitted; no shortest-path, weighted, history, policy or provider qualification.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions graph/node.rs, graph/edge.rs, graph/path.rs, graph/traversal.rs, graph/mod.rs under separate default-off model-graph1-path-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [node.contract.md](../../crates/samueldb-model/src/graph/node.contract.md) · [edge.contract.md](../../crates/samueldb-model/src/graph/edge.contract.md) · [path.contract.md](../../crates/samueldb-model/src/graph/path.contract.md) · [traversal.contract.md](../../crates/samueldb-model/src/graph/traversal.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/graph/mod.contract.md) · [121-sdl-g1-identity-and-policy.md](121-sdl-g1-identity-and-policy.md).

**REQ-F4B5E5927212BFB08579-R195-01.** The MODEL-GRAPH1-path-pure scope MUST implement the exact positive fixture algorithm, preserve typed context and expose no unqualified database or mutation result.

**TEST-F4B5E5927212BFB08579-R195-01 (NotRun; verifies REQ-F4B5E5927212BFB08579-R195-01).** Fixture nodes A,B,C,D, edges e1 A→B,e2 A→C,e3 B→D,e4 C→D,e5 B→D,e6 A→A. For A→D depth [2,2], path IDs [e1,e3],[e1,e5],[e2,e4] in canonical edge order. Invalid dangling endpoint rejects fixture, no path list; same graph fixture with path work exhausted refuses rather than no-match. Governing acceptance compares complete typed artifact and all authority/resource negatives; actual tests NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-GRAPH1-path-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-REACH1-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Exact finite synthetic directed distinct reachability, admitted start node, complete node/edge map already validated by MODEL-GRAPH1. Source identities only in supplied fixture; graph edges and endpoints must have fixture eligibility before expansion and invalid required endpoint fails. For requested reachability excluding seed unless explicit min=0 mode, use deterministic FIFO frontier and canonical ascending edge then endpoint neighbor order. Add each validated typed node once using private visited set; mark at insertion to avoid duplicate queue entries. Terminate on empty frontier for finite complete supplied graph, stable ascending typed NodeID output using bounded fallible ordering when semantic result is set; no shortest path distance/weighted paths, no user-supplied recursion, no partial reachable set. Every edge read, visited insertion, queue and result backing charged. If requested depth bound in this subcell, breadth-first depth labels (checked nonnegative) expand only if depth<bound; include all distinct reached identities within bound. Zero-depth semantics explicit seed only if admitted include-seed. No provider, graph mutation or hidden claim about live graph.

Select separate default-off query-reach1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/recursive.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [recursive.contract.md](../../crates/samueldb-query/src/execution/recursive.contract.md).

**REQ-F4B5E5927212BFB08579-R196-01.** The selected QUERY-REACH1-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-F4B5E5927212BFB08579-R196-01 (NotRun; verifies REQ-F4B5E5927212BFB08579-R196-01).** Fixture A→B,A→C,B→D,C→D,D→A yields B,C,D distinct excluding seed, depth1 B,C, admitted depth0 seed A only. With missing edge source not a valid complete fixture; cancellation after B yields no complete set. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-REACH1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
