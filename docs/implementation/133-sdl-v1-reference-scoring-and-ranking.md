---
document_id: "SDB-DOC-A45E62663DA8C4AA27C8"
title: "SDL-V1 exact distance, bounded ranking and result semantics"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/133-sdl-v1-reference-scoring-and-ranking"
contract_level: 3
design_path: "docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A45E62663DA8C4AA27C8-R195-01","REQ-A45E62663DA8C4AA27C8-R196-01"]
test_ids: ["TEST-A45E62663DA8C4AA27C8-R195-01","TEST-A45E62663DA8C4AA27C8-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "154f0a95845055f5606a018342e888a8b199a63d7527a8c48c594e06ebe0df7f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e1d06c399772b4eeee7954866293fdfda8f08dcd78c3343d48ee99d699c5e039"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A45E62663DA8C4AA27C8-R195-01","test":"TEST-A45E62663DA8C4AA27C8-R195-01","status":"NotRun"},{"requirement":"REQ-A45E62663DA8C4AA27C8-R196-01","test":"TEST-A45E62663DA8C4AA27C8-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-V1 exact distance, bounded ranking and result semantics

**Design only.** The authoritative typed row snapshot, predicate, descriptor and authorization are established by [SDL-V1 binding](132-sdl-v1-exact-vector-profile.md). A vector index cannot substitute its own committed state or scoreboard.

## Exact squared Euclidean reference

For declared N coordinates and stored vector x and target q, evaluate sum over i=0..N−1 of (x[i]−q[i])² using the same exact scalar domain as their components. Start with the canonical zero of that domain. Use the [exact numeric kernels](86-g1v-exact-numeric-kernels.md) for fallible subtraction, multiplication, addition and comparison. Check shape/cardinality and types before operations. Reduce/normalize the output in the declared domain, not using square root, reciprocal, normalization to unit norm, float accumulator or default scale. Squared Euclidean distance is labelled distinctly from Euclidean distance; a nonzero score does not automatically have a finite decimal square root.

Apply authorization and WHERE to eligible rows at the pinned snapshot. Read all qualifying scores before an exact success except a proven bound covering omitted candidates in a separately qualified plan. Canonical pair order is (exact score ascending, declared unique primary identity key ascending under its typed comparator). This comparator—not iteration order, estimated score, encoded byte ordering or projection—is the tie break. Rightful ties remain distinct. Use bounded max-heap of up to k candidate ID/score tuples or a proven equivalent algorithm. Push while below k; compare new rank against worst and replace only if strictly better. Re-sort retained candidates ascending and retrieve authorized projections at the same snapshot.

## Budget, result and failure

- Reserve K storage and checked per-component work, intermediates, candidate scans, result bytes, time and retained snapshot. Compare long exponents and exact score domains using budgeted numerical kernels. Never allocate an entire Cartesian product or convert a huge decimal merely hoping arithmetic fits. If checked bounds or incremental charges refuse a candidate, complete exact output cannot be claimed. Release the private heap and buffered result.
- If fewer eligible rows exist than k after verified exhaustion, return all of them with ExactComplete and authorized typed fields; zero eligible is legitimate. Unknown coverage, invalid observed required rows, revoked access, provider/budget/cancel failure or incompatible embedding space returns typed refusal and no successful partial list. The result’s completeness applies to the requested top k at **that** authorized snapshot and metric, not every possible view.
- Persist no state in ordinary search. Successful exact distance values keep Integer/Decimal/Rational type if opted in; no JSON binary float default. Include safe result context (mode ExactComplete, metric version and effective requested scope) but no hidden candidate count, raw vector samples or unrelated scores. Scope and result budget are revalidated at the publication boundary. A paged stream, stale cached result, different distance function or approximate output cannot stand in for this profile.

Existing work seams: [vector values](../../crates/samueldb-model/src/vector/vector.contract.md), [metric](../../crates/samueldb-model/src/vector/metric.contract.md), [model embedding space](../../crates/samueldb-model/src/embedding_space.contract.md), [retrieval](../../crates/samueldb-query/src/retrieval.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: Budget, result and failure | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L11: Budget, result and failure | Review section |
| Recovery | L14: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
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
| Failure/recovery | L12–20, Budget, result and failure; L14: - Reserve K storage and checked per-component work, intermediates, candidate scans, result bytes, time and retained snapshot. Compare long exponents and exact score domains using budgeted numerical kernels. Never allocate an entire Cartesian product or convert a huge decimal merely hoping arithmetic fits. If checked bounds or incremental charges refuse a candidate, complete exact output cannot be claimed. Release the private heap and buffered result. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

MODEL-VEC1-l2-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Exact positive pair metric only, homogeneous Integer component domain narrow first cell. Two owned vectors share exact bound descriptor space/version, axis order, nonzero dimension, and each coordinate exact required Integer. Validate dimension/type and matching embedding provenance identity (not raw same length). Compute d=a[i]−b[i], t=d*d, total=canonical zero plus terms in coordinate order using existing qualified exact owner-backed arithmetic, checked work/limb resource. Return exact squared-L2 Integer score; no sqrt, mixed types/rounding, embedding generation/inference or candidate ranking. Require the exact existing typed operation seam from numeric owner, consumed via existing allowed interface; if unavailable stop rather than add direct Model→Numeric. No provider/cut or relevance claim.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus embedding_space.rs, vector/embedding.rs, vector/metric.rs, vector/mod.rs, vector/vector.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [embedding_space.contract.md](../../crates/samueldb-model/src/embedding_space.contract.md) · [embedding.contract.md](../../crates/samueldb-model/src/vector/embedding.contract.md) · [metric.contract.md](../../crates/samueldb-model/src/vector/metric.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/vector/mod.contract.md) · [vector.contract.md](../../crates/samueldb-model/src/vector/vector.contract.md).

**REQ-A45E62663DA8C4AA27C8-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority.

**TEST-A45E62663DA8C4AA27C8-R195-01 (NotRun; verifies REQ-A45E62663DA8C4AA27C8-R195-01).** Governing profile-level acceptance: Independent pair [9007199254740993,-1] vs [9007199254740992,3] yields 17; [0,0] vs [3,4] yields 25. Same numeric values different space/version, malformed dimension and arithmetic grant refusal produce no score. No float fallback. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-V1-nearest-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

One complete finite synthetic collection of allowed immutable rows, distinct typed canonical Integer key, same positive dimension/Integer vector domain/registered space and exact permitted projected scalar fields. Query target same supplied space and exact Integer components; authorize requested ranking/key/projection and optional direct scalar same-domain equality predicate from synthetic descriptor before scan, including k=0. Model exact pair score helper MODEL-VEC1-l2-pure computes sum of squared differences with arbitrary-precision Integer. Full qualifying row enumeration; malformed required vector/descriptor or missing row outside verified fixture is error, not skipped. TOP k nonnegative exact, checked against grant before host conversion, never silently lower. For k>0 retain bounded max-heap of up to k tuples (score,stable key,original row handle/ordinal); compare exact score then numeric key ascending. While below k insert, otherwise replace root only if tuple strictly better. Heap comparator exact fallible, partial heap remains private on error. After full qualified enumeration, sort retained tuples by exact pair order using charged existing safe sort/permutation, then copy explicitly requested scalar fields and optional score slot (separate from field identity). No score leakage if distance omitted; result count min(k,eligible), no ANN, omitted coverage, new provider, Euclidean sqrt or float. k=0 after bind typed empty and no score/scan.

Select separate default-off query-v1-nearest-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/exact_nearest.rs, language/vector/mod.rs, retrieval.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-V1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [exact_nearest.contract.md](../../crates/samueldb-query/src/execution/exact_nearest.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/vector/mod.contract.md) · [retrieval.contract.md](../../crates/samueldb-query/src/retrieval.contract.md) · [132-sdl-v1-exact-vector-profile.md](132-sdl-v1-exact-vector-profile.md).

**REQ-A45E62663DA8C4AA27C8-R196-01.** The selected QUERY-V1-nearest-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-A45E62663DA8C4AA27C8-R196-01 (NotRun; verifies REQ-A45E62663DA8C4AA27C8-R196-01).** Target [0,0], key2->[3,4], key1->[0,5], key3->[1,0], k2 yields key3 score1 then key1 score25; key2 tie excluded. Exact adjacent wide integers score1. k=0 with unauthorized distance slot refuses; score error on last candidate cannot publish early heap result. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
