---
document_id: "SDB-DOC-27D2E7670654858B5B3C"
title: "SDL-G1 traversal, ordering, resource and adapter limits"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/122-sdl-g1-reference-execution-and-interop"
contract_level: 3
design_path: "docs/implementation/122-sdl-g1-reference-execution-and-interop.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-27D2E7670654858B5B3C-R196-01"]
test_ids: ["TEST-27D2E7670654858B5B3C-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "c6dc7ef0d78d9c75d8924565a30cb2fef96243f3a86e9b50b22c0df66f405fda"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3526198a5475ae27b1c8fe7608cadef788098f7619380b74eed1019860d29acf"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-27D2E7670654858B5B3C-R196-01","test":"TEST-27D2E7670654858B5B3C-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-G1 traversal, ordering, resource and adapter limits

**Design candidate.** Use the [graph grammar](120-sdl-g1-property-graph-profile.md) and [typed scope contract](121-sdl-g1-identity-and-policy.md). The graph projection is a read plan under the [shared UIR](107-sdl-universal-ir-and-authority.md), not a graph-local execution engine or an independent transaction system.

## Reference plan

1. Validate capability and build the bound graph shape with explicit alias roles, footprint and property comparators. Enforce snapshot and scope agreement. A qualified LIMIT 0 may return the expected empty typed projection without enumeration, after all bind and authorization checks.
2. Enumerate the eligible directed edge set in **ascending immutable EdgeID** (raw canonical 16-byte ID order within the graph). This opaque ordering is only an execution contract; do not expose raw edge IDs unless the caller is authorized for a documented projection. The ordered view must ensure sorted unique IDs and complete coverage for its authorized inputs, or report typed failure. An unordered provider must use a qualified budgeted reorder step before declaring order, or remain disabled; no collection order or timestamp sorting.
3. For each candidate resolve both endpoint roles through the same read view. Recheck descriptor and authorized visibility before evaluation; ambiguous/missing required evidence fails closed. Execute WHERE only against the visible bound triple of source/edge/target. Emit one typed projection row for each true predicate. Absent optional property is an explicit result state rather than undisclosed presence.
4. Count matched rows after filtering. If LIMIT is supplied, stop after sufficient verified ordered matches; otherwise require clean bounded exhaustion. Budget accounts for candidate enumeration, endpoints, comparisons, temporary ordering and buffered output separately; limit on results does not excuse unbounded scans. Failures/cancellation release private buffers before any result publication. Do not perform effects or write back to the graph.
5. Compare optimization proposals with exact reference behavior: eligible triples, complete coverage, current policy, stable ID order, multiplicity, property states and observable resource/failure boundary. An adjacency/hash path that finds a candidate cannot prove that unnamed candidates are absent; a candidate may need authoritative refinement. If no proof exists, use reference or typed refusal.

## Deliberate compatibility boundaries

- [openCypher](https://opencypher.org/resources/) supplies a spec and TCK for its own language. SDL-G1’s pattern shape is familiar, but mandatory aliases, ID-based result ordering and Missing handling are this profile’s own. Neither syntax resemblance nor passing an SDL fixture proves openCypher or Neo4j compatibility. A future adapter needs version-pinned translation and independent path/uniqueness/null tests.
- [SPARQL 1.1](https://www.w3.org/TR/sparql11-query/) operates over RDF terms and solution mappings. Distinguish IRI/blank node/literal identity, dataset scope, unbound variable behavior and result multiplicity. Do not map property-graph missing/Null to an RDF value by guessing, flatten duplicate relationship identities into a single triple without declared mapping, or pretend RDF entailment is supplied by a one-edge pattern.
- Future traversals must declare maximum resources, orientation, path/edge/node uniqueness, cycle semantics and evidence for exact termination. Temporal relationships additionally need both validity and recorded-cut semantics; this profile has only one scoped graph snapshot. Federation, distributed graph reads and embeddings do not become supported from a local pattern contract.

See [graph traversal owner](../../crates/samueldb-model/src/graph/traversal.contract.md), [query plan](../../crates/samueldb-query/src/logical_plan.contract.md) and [qualified results](123-sdl-g1-fixtures-and-paths.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L8: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L1: SDL-G1 traversal, ordering, resource and adapter limits | Review section |
| Resource safety | L1: SDL-G1 traversal, ordering, resource and adapter limits | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: Deliberate compatibility boundaries | Review section |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L1: SDL-G1 traversal, ordering, resource and adapter limits | Review section |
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


## Revision 196 — Candidate design closure

QUERY-G1-edge-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Finite complete authorized synthetic directed graph with unique raw canonical 16-byte EdgeID identity and typed distinct endpoint roles/kinds, complete supplied endpoint map and exact scalar property descriptors. Use approved MODEL-GRAPH1-path-pure identity/incidence validation. Bind one graph descriptor/name, node/edge pattern roles/kinds and every projection/predicate field, including denied/unqualified fixture field declaration before any row work. Narrow first evaluation supports explicit typed field equality or absent filter; equality uses exact same-domain comparator, Null/Missing makes UNKNOWN, only TRUE passes. Graph fixture may contain optional absent properties, no recursive map. Validate all fixture edge IDs and endpoints before evaluation; visit edge identity ascending via bounded checked order/permutation (strictly increasing unique IDs); project distinct occurrences for parallel edge identities even when projection equal. LIMIT exact nonnegative count if present, cap after filter, validate all bindings before LIMIT 0 and don't enumerate edges for zero cap after fixture admission; complete bounded supplied fixture allows exact ordered prefix. Stop at requested number, not a promise of whole graph result. Return ordered projection entries with declared type and explicit Present/Null/Missing. No undirected traversal, arbitrary path, schema/graph provider or live policy evidence.

Select separate default-off query-g1-edge-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/graph_match.rs, language/graph/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-G1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [graph_match.contract.md](../../crates/samueldb-query/src/execution/graph_match.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/graph/mod.contract.md) · [121-sdl-g1-identity-and-policy.md](121-sdl-g1-identity-and-policy.md).

**REQ-27D2E7670654858B5B3C-R196-01.** The selected QUERY-G1-edge-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-27D2E7670654858B5B3C-R196-01 (NotRun; verifies REQ-27D2E7670654858B5B3C-R196-01).** Fixture edges e01 and e02 A→B same properties rank1, e03 A→C rank2, filter edge rank=1 cap2 returns two identical projection occurrences A,B with independent underlying edge IDs and no dedup. Cap1 e01 only, cap0 typed empty; denied filter field refuses cap0. Duplicate e02 or missing required node fails fixture. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
