---
document_id: "SDB-DOC-6B17B56C9836A6699308"
title: "Tensor slice coverage, exact reductions and bounded reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction"
contract_level: 3
design_path: "docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6B17B56C9836A6699308-R195-01","REQ-6B17B56C9836A6699308-R196-01"]
test_ids: ["TEST-6B17B56C9836A6699308-R195-01","TEST-6B17B56C9836A6699308-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "561250c971e3f5148b62f1513115730fc6bab0cb4540d621e5d7e89e2344ebfd"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "44f70b76f62db36e6b76d2964a037e95e6ca4ead88477c64cf21533c766e049b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6B17B56C9836A6699308-R195-01","test":"TEST-6B17B56C9836A6699308-R195-01","status":"NotRun"},{"requirement":"REQ-6B17B56C9836A6699308-R196-01","test":"TEST-6B17B56C9836A6699308-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-TENSOR1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# Tensor slice coverage, exact reductions and bounded reads

**Revision 078:** [Scientific axis alignment](../../crates/samueldb-model/src/tensor/dimension.contract.md) is separately qualified and cannot silently reinterpret cells.

**Design only.** Bind using [SDL-TENSOR1](149-sdl-tensor1-slice-profile.md) then obtain the exact scoped descriptor and typed provider read port. Dense logical coordinates—not storage tile locations—define selected values. This does not establish a tensor file layout.

## Slice geometry

For each declared axis length L and slice (a,b,s), require 0 ≤ a ≤ b ≤ L and s>0. Never clamp. Selected count is 0 when a=b; otherwise `1 + floor((b−1−a)/s)`. Validate every axis first, including axes following an empty one. Preserve selected shape as ordered per-axis counts. If any axis count is zero, total elements are zero; do not multiply other counts first and produce spurious overflow. For nonempty slices, checked multiplication against the effective grant determines whether enumeration and output can fit. No fixed semantic dimension ceiling beyond representation/provider policy. Bounds are compared exactly before converting to host indices.

## Ordered read and verification

Generate selected logical coordinate tuples in row-major order (last axis fastest) with budgeted index arithmetic. The provider may supply tiled reads or a coordinate iterator, but it must attest authority, snapshot, typed element domain and complete coverage of all requested coordinates. Validate returned coordinate-to-value association, sorted order (or bounded safe reorder), no duplicate/missing tuples, shape and type. Reject inconsistent rank/axis descriptors and required corrupted chunks. No default zero, Null, backfilled or approximate samples. Scope changes or unrepresentable provider spans refuse before any result.

Read only the selected spans/tiles insofar as the admitted provider can prove exact access; full-source materialization is not required by the algorithm and may exceed policy. Any admitted tile must retain bounded working memory, checked decode, cancellation and correct byte order. Range failures, budget exhaustion, stale epoch or cancellation before publication release owned working memory and expose no successful partial result. Reading a complete selected slice can use bounded buffers while still returning a single complete array at the end.

| Reducer | Rule | Empty selection |
|---|---|---|
| COUNT | exact nonnegative Integer cardinality of verified authorized selection; provider count alone is not coverage if needed evidence is unknown | 0, dimensionless |
| SUM | checked exact fold in canonical coordinate order and unchanged admissible additive unit/domain; no implicit rescale or rounded float | typed Null of result domain, not numeric zero |
| MIN / MAX | exact declared versioned scalar comparator, within one qualified measurement identity | typed Null of result domain |
| RETURN VALUES | full typed result shape/axis order, coordinate provenance, same dtype and selected sample order | rank-preserved empty array |

Reduce without materializing full input via the established row-major visit and bounded accumulators. A Decimal or Rational accumulator can still exceed a work/size grant; fail rather than narrowing or changing summation order as an undisclosed fallback. A count-only optimization needs proof of required complete eligible coverage—not just multiplication of declared integers over absent/corrupted data. Aggregate result and array output remain in-process design, not an export, write acknowledgement or production scientific validation.

Use existing [tensor shape](../../crates/samueldb-model/src/tensor/shape.contract.md), [tensor value](../../crates/samueldb-model/src/tensor/tensor.contract.md), [exact arithmetic](86-g1v-exact-numeric-kernels.md) and [resource accounting](87-g1v-resources-errors-and-cv1.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L11: Ordered read and verification | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Ordered read and verification | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: Tensor slice coverage, exact reductions and bounded reads | Review section |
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
| Acceptance evidence | L12–29, Ordered read and verification; L14: Generate selected logical coordinate tuples in row-major order (last axis fastest) with budgeted index arithmetic. The provider may supply tiled reads or a coordinate iterator, but it must attest authority, snapshot, typed element domain and complete coverage of all requested coordinates. Validate returned coordinate-to-value association, sorted order (or bounded safe reorder), no duplicate/missing tuples, shape and type. Reject inconsistent rank/axis descriptors and required corrupted chunks. N […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

MODEL-TENSOR1-shape-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive finite dense Integer tensor descriptor and rank-preserving slice helper. Validate rank and each axis extent exact nonnegative count, positive-rank slice requires 0<=a<=b<=L,s>0 on every axis. Per-axis selected count 0 when a=b else 1+floor((b−1−a)/s); validate all axes then if any zero cardinality zero before multiplying; rank-zero scalar descriptor alone cardinality one; rank-zero SDL slicing unavailable. For nonzero count check host index/byte product before allocation. Given complete supplied dense row-major typed Integer material, validate exact logical count and every component, enumerate selected coordinates last-axis-fastest via checked odometer, derive source ordinal by checked repeated multiply/add using original extents, output complete selected immutable values and shape. No hidden fill, broadcast, sparse expansion, measurement integration or provider. No source write.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus tensor/dimension.rs, tensor/mod.rs, tensor/shape.rs, tensor/tensor.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [dimension.contract.md](../../crates/samueldb-model/src/tensor/dimension.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/tensor/mod.contract.md) · [shape.contract.md](../../crates/samueldb-model/src/tensor/shape.contract.md) · [tensor.contract.md](../../crates/samueldb-model/src/tensor/tensor.contract.md).

**REQ-6B17B56C9836A6699308-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority.

**TEST-6B17B56C9836A6699308-R195-01 (NotRun; verifies REQ-6B17B56C9836A6699308-R195-01).** Governing profile-level acceptance: Shape [2,3], values [0,1,2,3,4,5], slice [0:2,0:3:2] selects shape [2,2] values [0,2,3,5]; [2,0] yields empty shape/input cardinality zero; rank 0 descriptor has cardinality one. Invalid late axis and missing cell reject. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-TENSOR1-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Complete supplied immutable dense Integer tensor with exact qualified shape/axis descriptor and authorized fixture selection metadata. Use approved MODEL-TENSOR1-shape-pure shape/slice count and row-major coordinate mapping; validate each axis including after empty and all supplied source extent/types. Positive integer rank only for actual slices. No missing cells, Null/sparse fills or conversion. VALUES returns immutable rank-preserved selected shape and exact last-axis-fastest scalar sequence. COUNT exact Integer cardinality from complete dense fixture; SUM exact Integer in canonical visitation order only if descriptor explicitly additive (narrow dimensionless Integer), seen flag yields typed Null for empty; MIN/MAX same declared Integer comparator and typed Null empty. Charge coordinate work, bound count, accumulator limbs and final value copies; no dense source/provider materialization from storage. No arbitrary floating/scientific context, slice mutation or live result/publication.

Select separate default-off query-tensor1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/tensor_slice.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [tensor_slice.contract.md](../../crates/samueldb-query/src/execution/tensor_slice.contract.md).

**REQ-6B17B56C9836A6699308-R196-01.** The selected QUERY-TENSOR1-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-6B17B56C9836A6699308-R196-01 (NotRun; verifies REQ-6B17B56C9836A6699308-R196-01).** Shape [2,3], values [0,1,2,3,4,5], [0:2,0:3:2] selects [0,2,3,5] shape[2,2], COUNT4,SUM10,MIN0,MAX5. Empty valid slice rank preserved, COUNT0/SUM Null. Missing cell invalid; malformed later axis rejects even empty earlier. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-TENSOR1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
