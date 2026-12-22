---
document_id: "SDB-DOC-B5CA4AFABE1638962892"
title: "SDL-TS1 exact bucket arithmetic and reductions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates"
contract_level: 3
design_path: "docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B5CA4AFABE1638962892-R195-01","REQ-B5CA4AFABE1638962892-R196-01"]
test_ids: ["TEST-B5CA4AFABE1638962892-R195-01","TEST-B5CA4AFABE1638962892-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "185888e4587fba751fac2a686b3584e83b4ba532f2a7a61a1cb3eb7932f4fa42"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "43a18ed38837ad26bbe8b33290d3d252ea84e407746850153f7f3fa2aa4fbe26"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-B5CA4AFABE1638962892-R195-01","test":"TEST-B5CA4AFABE1638962892-R195-01","status":"NotRun"},{"requirement":"REQ-B5CA4AFABE1638962892-R196-01","test":"TEST-B5CA4AFABE1638962892-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-TS1 exact bucket arithmetic and reductions

All input timestamps are exact typed integral ticks x in one axis. Work with checked, budgeted arbitrary-precision integers. Given origin o and positive width w, define bucket index k = floor((x−o)/w), start b = o+k×w, end e=b+w. Use existing truncating division and remainder: when x−o is negative and remainder nonzero, decrement the truncated quotient by one. This is mathematical floor, not sign-agnostic truncation or machine-word timestamp arithmetic. At x=b the row belongs in that bucket; at x=e it belongs in the next. Never infer a calendar month or DST behavior from a fixed tick width.

## Requested range and output

- Require start ≤ end. A zero-length request is an empty typed result only after complete binding and authorization, no scanning. Filter authoritative samples in the requested half-open `[start,end)` range, excluding samples at end. If INCLUDE EMPTY is enabled, enumerate the exact bounded bucket set intersecting the request: k(first start) through k(end−1) for nonempty discrete ranges. The nominal interval and its clipped intersection (`max(b,start)`, `min(e,end)`) are both output; clipping never expands scan scope. Gapped source coverage is not an empty interval.
- Without INCLUDE EMPTY, emit a bucket only if at least one authorized record survives WHERE; with it emit every intersecting bucket backed by complete eligible coverage, even when no authorized row passes. Require policy for observable population/count; authorized emptiness is not a claim about private/unauthorized samples. Compare cardinality of requested buckets against effective resource grants before allocating, then charge rows, accumulators, order computation and output. Do not return partial output when requested scope exceeds policy.
- Sample identity is immutable and unique inside the series. Multiple distinct samples sharing the same tick all contribute; identical repeated sample identity in a required complete source is invalid, not deduplicated arbitrarily. The reference reduction visits ascending (event tick, stable typed sample key) within the pinned authorized result. Nonmatching rows do not contribute to COUNT_ROWS; filtering is complete before reduction. Other plan orders must check type/error and authorization parity, not merely algebraic associativity.

| Aggregate | Exact output | Treatment of NULL and empty input |
|---|---|---|
| COUNT_ROWS | arbitrary-precision nonnegative Integer | Count every included row, including nullable value fields. Empty result count is 0. |
| COUNT_VALUES(v) | arbitrary-precision nonnegative Integer | Count only authorized present, non-null values of the declared field. Null-only/empty count is 0. |
| SUM(v) | same Integer/Decimal/Rational domain as v | Accumulate exact values with existing checked kernels. Ignore NULL. If no contributing value, return typed Null, not zero. |
| MIN(v), MAX(v) | same admitted ordered scalar numeric domain | Use exact declared comparator; ignore NULL. If none, typed Null. No lexicographic CV1 shortcut. |

A stored missing required sample slot or invalid comparator is an integrity/error case, not ordinary NULL or empty. An exact sum of opposing non-null values is numeric zero, distinct from typed Null even if display formatting collapses them. Include sample counts when authorized to distinguish no rows vs only NULL, do not attach inaccessible raw input values or outside-window metadata. Emit buckets in ascending nominal start before projection; no silent unit rounding, approximate reduction or reorder under the exact contract.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 195 — Candidate design closure

MODEL-TS1-window-pure: This is a positive in-process pure logical helper on fully supplied, caller-owned synthetic typed immutable material, not a qualified database/storage view. Inputs are exact compatible descriptor + values + admitted finite resource/work context; no device/network/provider/catalog discovery, mutation, receipt, tenant authentication or Query result release. Never claim authoritative live data from an inert fixture. Reserve/charge retained output and scratch before use; checked host conversions separate from semantic counts, fallible allocations and exact-owner numeric comparison only. No physical RSS promise or hardcoded semantic limit. On any invalid input, incompatible type/context, incomplete supplied extent or budget/cancel failure, discard private output and return shared typed error, no partial success; input remains unchanged. No serialized ABI or database layout introduced.

Positive exact immutable sample descriptor and event-time window membership in same versioned signed Integer tick axis. Preserve supplied opaque sample identity and recorded-evidence reference as inert input, not new event/authority. Validate type and explicit origin o, range [a,b), width w>0. For admitted tick t within range compute mathematical floor((t−o)/w) (adjust truncation quotient downward when negative remainder), raw lo=o+q*w, hi=lo+w, clipped [max(a,lo),min(b,hi)); exact arithmetic owner and bounded work. Membership by recorded visibility only when already supplied qualified synthetic fixture boolean; no authoritatively infer recording/time from local clocks. Two samples at identical tick remain distinct identities; output one typed bucket witness per selected sample or OutsideRange. No aggregation publication, clock/timezone conversion, stream/watermark or history assertion.

 Exact default-off Model library subcell selects inherited G1-V 13 source roles plus timeseries/mod.rs, timeseries/sample.rs, timeseries/timestamp.rs, timeseries/window.rs. Existing normal edge set types/schema/catalog/core/error only; unchanged qualified G1-V internal dependency profiles, no model→numeric/resource/provider/Query/Transaction edge. Numeric operations supplied by existing qualified caller/owner typed boundary; no arbitrary caller function claims authority. Standalone logical helper never enters EnginePort. No external/dev/build edge or new target. Other optional modules explicitly excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/timeseries/mod.contract.md) · [sample.contract.md](../../crates/samueldb-model/src/timeseries/sample.contract.md) · [timestamp.contract.md](../../crates/samueldb-model/src/timeseries/timestamp.contract.md) · [window.contract.md](../../crates/samueldb-model/src/timeseries/window.contract.md).

**REQ-B5CA4AFABE1638962892-R195-01.** The isolated helper MUST accept the defined fully supplied compatible fixture and return the exact positive result without provider, hidden coercion or broader runtime authority.

**TEST-B5CA4AFABE1638962892-R195-01 (NotRun; verifies REQ-B5CA4AFABE1638962892-R195-01).** Governing profile-level acceptance: Range [-3,8), origin 0 width 5: t=-1 maps clipped [-3,0), t=0 to [0,5), t=7 to [5,8), t=8 OutsideRange; two distinct sample IDs at t=0 remain distinct. Width zero, context mismatch or unsupported recorded evidence refuses. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Explicit approval of isolated pure model helper scope and selected same-owner library graph; no new provider/engine/transaction feature..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-TS1-buckets-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

One complete finite synthetic series of distinct typed sample identities under exact same versioned signed Integer tick axis and Integer nullable reading field. Admit finite [a,b), a<=b, origin o, width w>0, explicitly typed parameters and authorized count/filter/projection fields. Validate source sample IDs and shape/types; compare ascending (tick,key) via checked bounded ordering; filter range then optional same-domain equality, only TRUE passes. Use approved MODEL-TS1-window-pure floor bucket arithmetic: k=floor((t-o)/w) signed exact; nominal lo=o+k*w,hi=lo+w clipped to range. For INCLUDE EMPTY enumerate integer k(a)..k(b−1) only when nonempty discrete range and cardinality admitted before host conversion; without emit only surviving-row bucket groups. CountRows all included; CountValues non-null; Sum exact Integer with seen flag (empty/all-null typed Null, nonempty sum zero distinct), Min/Max exact same domain with seen (empty typed Null). Track nominal and clipped intervals, sort output ascending k. Distinct same-tick identities contribute independently; duplicate ID invalid. Zero-length range after full bind yields typed empty. No missing data inferred from absent complete known fixture, no timestamp/calendar/stream/window future or live coverage proof.

Select separate default-off query-ts1-buckets-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/time_buckets.rs, language/timeseries/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-TS1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [time_buckets.contract.md](../../crates/samueldb-query/src/execution/time_buckets.contract.md) · [mod.contract.md](../../crates/samueldb-query/src/language/timeseries/mod.contract.md).

**REQ-B5CA4AFABE1638962892-R196-01.** The selected QUERY-TS1-buckets-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-B5CA4AFABE1638962892-R196-01 (NotRun; verifies REQ-B5CA4AFABE1638962892-R196-01).** Range [-3,8),o0,w5 samples A tick−1 value2, B tick0 value Null, C tick0 value−2, D tick7 value0. INCLUDE EMPTY boundaries [-3,0),[0,5),[5,8); counts 1,2,1; nonnull 1,1,1; sums 2,−2,0. Exclude all tick0 rows via predicate: middle bucket count0 Null sum, unless INCLUDE EMPTY false omitted. Tick8 excluded; duplicate identity refuses. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
