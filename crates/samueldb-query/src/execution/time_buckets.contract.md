---
document_id: "SDB-DOC-063D1D3D414DCB61D995"
title: "Contract: crates/samueldb-query/src/execution/time_buckets.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/time_buckets.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/time_buckets.contract.md"
implementation_path: "crates/samueldb-query/src/execution/time_buckets.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-063D1D3D414DCB61D995-R153-01","REQ-063D1D3D414DCB61D995-R153-02","REQ-063D1D3D414DCB61D995-R193-01","REQ-063D1D3D414DCB61D995-R196-01","REQ-063D1D3D414DCB61D995-R197-01"]
test_ids: ["TEST-063D1D3D414DCB61D995-5C612D50EF","TEST-063D1D3D414DCB61D995-F9947EFA6D","TEST-063D1D3D414DCB61D995-R153-01","TEST-063D1D3D414DCB61D995-R153-02","TEST-063D1D3D414DCB61D995-R193-01","TEST-063D1D3D414DCB61D995-R196-01","TEST-063D1D3D414DCB61D995-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "026c7ba562f1d527318205b2e2d75af6e9538f550266628d93f996166418f96f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9bc5313018aaf5e96cf9215850201a2098b805c305dea7861cfc04236e55e856"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-063D1D3D414DCB61D995-F9947EFA6D"],"verification":["TEST-063D1D3D414DCB61D995-F9947EFA6D"]}}
paired_requirement_tests: [{"requirement":"REQ-063D1D3D414DCB61D995-R153-01","test":"TEST-063D1D3D414DCB61D995-R153-01","status":"NotRun"},{"requirement":"REQ-063D1D3D414DCB61D995-R153-02","test":"TEST-063D1D3D414DCB61D995-R153-02","status":"NotRun"},{"requirement":"REQ-063D1D3D414DCB61D995-R193-01","test":"TEST-063D1D3D414DCB61D995-R193-01","status":"NotRun"},{"requirement":"REQ-063D1D3D414DCB61D995-R196-01","test":"TEST-063D1D3D414DCB61D995-R196-01","status":"NotRun"},{"requirement":"REQ-063D1D3D414DCB61D995-R197-01","test":"TEST-063D1D3D414DCB61D995-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TS1 exact tick/aggregation domain and verified source coverage"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-TS1-buckets-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/time_buckets.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [SDL-TS1](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Reduce a verified authorized range by exact signed floor buckets with clipped bounds and typed reducers. Do not mint completeness from an unknown coverage region.

## Required acceptance
Pre-origin ticks, empty vs null-only, exact zero, final cut and budget/refusal match independent oracle.

## Exact observations and bounded native execution (R082)

Compare exact nominal and clipped intervals before allocating INCLUDE EMPTY output; treat a source gap independently of a complete empty covered bucket. Only after admitted coverage and filtering may an empty bucket report zero counts and typed Null aggregate. Fixture: width 5 and origin 0 over [-1,1) emits nominal [-5,0) and [0,5) clipped to [-1,0) and [0,1); tick 1 is excluded and missing coverage of the second interval is not zero.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M15-010](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-010).

Under local exact fixed-width TS1 bind origin, width and authorized effective-time comparator independent of recorded cut. Interval [−3,3), origin 0, width 2 yields four clipped buckets at complete coverage; tick −2 belongs to the second only. Missing coverage gives no normal completed totals even if INCLUDE EMPTY was requested.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundHalfOpenRange, exact ticks, positive width/origin and qualified aggregate; output complete ordered buckets only after verifying coverage. Use floor on signed quotient, clip limits and preserve known empty versus null-only. Refusal releases accumulator. Fixture: origin 0, width 2, ticks -1 and 0 fall in distinct buckets; missing source stripe cannot be synthesized by INCLUDE EMPTY.

## Paired interface R093 · Q24

[Integration rule Q24](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q24) · [Counterpart](../../../../crates/samueldb-query/src/language/timeseries/mod.contract.md).

Q24 consumer of bound temporal plan. Under complete qualified cover compute exact signed-floor bucket and clip half-open outputs; INCLUDE EMPTY permits only proven known empty buckets. Fixture: tick -1 belongs left of origin at zero; absent required interval cannot become an empty bucket.

## Implementation acceptance R094-QUERY-17

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A17 right-open negative fixture. Optional fixed TS1 width 2, origin 0, [−3,3), ticks −2,0,3, complete cover and INCLUDE EMPTY. Bucket counts in order [0,1,1,0]; the endpoint 3 does not enter. Control remove witness for [−3,−2): no ordinary zero first bucket, and no completed envelope. Capture exact coverage identity and reducer version.

## End-to-end schedule R099-Q06-3

[Implementation schedule Q06](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q06) · [Step 1](../../../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#end-to-end-schedule-r099-q06-1) · [Step 2](../../../../crates/samueldb-query/src/language/timeseries/mod.contract.md#end-to-end-schedule-r099-q06-2). Documentary acceptance only; not executed.

Q06/3 complete clipped output. With verified coverage and ticks −2,0,3, use exact floor and clipping to emit counts [0,1,1,0]; tick 3 is outside. Control lose mandatory coverage of first clipped bucket: INCLUDE EMPTY is not substitute, discard private buffer/no normal aggregate or continuation. Record exact bounds/reducer context and full coverage witness.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Measure exact target intervals, accepted covered range, ordered reducer counts and gated result identity under TS1 [−3,3), origin 0, width 2. Independent signed-floor oracle maps ticks −2 and 0 to second/third buckets, excluding 3; expected counts [0,1,1,0]. Missing first-span evidence must refuse instead of yielding plausible INCLUDE EMPTY rows; record disposals and no completed prefix.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Use already bound typed effective-time basis and source-cut evidence through query/model interfaces, not ambient clocks or zone databases. Validate signed exact bounds/width/origin before scanning, accumulate scoped covered buckets privately, then hand off sealed result to executor. Missing source cover, incompatible time context or exhausted exact reducer grant refuses; INCLUDE EMPTY cannot fill unverified intervals with zeros.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Verified exact half-open coverage can certify known empty clipped bucket while a valid Null-only bucket retains presence and typed reducer state. Missing mandatory range proof or stale time-basis binding refuses normal buckets despite INCLUDE EMPTY, with all private totals discarded. Retry only qualified same-cut source cover and bound time context, not ambient clock, silent omitted bucket or latest observation substitute.

## Master clause reconciliation R118 M09-039

[Pinned master clause M09-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L409-L409) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-039). Reviewed-partial; design only, runtime NotRun.

Bind effective event-time axis, fixed-width origin, exact half-open range and reducer basis separately from recorded read cut. Establish complete qualifying coverage for each clipped bucket before drawing empty/null-only/nonnull conclusions; if a range terminates early in physical iteration, no covered tail is implied. Window placement and bucket presentation may not advance any independent stream or recorded frontier.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-TS1 exact fixed-window optional operation, not first G1-V exact arithmetic proof. Require typed effective-time context distinct from recorded cut plus signed floor/range boundary oracle, complete bucket cover and null/known empty distinctions. While disabled refuse buckets, no local clock conversion/default empty fill. Requalify any changed time basis/reducer or coverage provider.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use model/types/numeric context and scoped authorized range evidence, fixed already bound event-time basis, not ambient clock service or concrete time-series store edge. Query stages exact closed coverage reducer output for gate, time/provider owners supply evidence. Unknown gap or mismatched temporal axis refuses complete buckets rather than constructing zero, changing origin or using latest read.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For opted-in fixed-window TS1 use exact range [−3,3), origin 0, width 2, COUNT rows over ticks −2,0,3. Independent signed-floor/clipping yields [−3,−2):0,[−2,0):1,[0,2):1,[2,3):0. Remove cover for first extent: INCLUDE EMPTY cannot manufacture 0. Capture exact role/context, bucket evidence and no normal envelope under incomplete cover.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-019

**Time origin wide negative floor.**

- **Input and exact expected result:** Later TS1 admitted exact effective-time Integer fixture with origin E=10^30, width 2, range [E−3,E+3), ticks E−2,E,E+3. Exact subtract then floor buckets gives ordered counts [0,1,1,0] with final tick excluded. No wall-clock or recorded-frontier conversion inferred
- **Scope, failure and reviewer evidence:** If exact clock/unit domain or required cover unavailable, refuse complete result (INCLUDE EMPTY is not unknown). Retain exact clipped bounds, source-cut witness and independent oracle without converting ticks to host epoch type.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L89: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R129 | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L51: Build prerequisites and handoff R110 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R087 | Review section |
| Behaviour | L43: literal candidate | Review context |
| Integration | L21: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R114 | Review section |
| Recovery | L57: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R125 | Review section |
| Observability | L45: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L15: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-063D1D3D414DCB61D995-5C612D50EF | 45 | evidence_group |
| TEST-063D1D3D414DCB61D995-F9947EFA6D | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R087; L26: Input BoundHalfOpenRange, exact ticks, positive width/origin and qualified aggregate; output complete ordered buckets only after verifying coverage. Use floor on signed quotient, clip limits and preserve known empty versus null-only. Refusal releases accumulator. Fixture: origin 0, width 2, ticks -1 and 0 fall in distinct buckets; missing source stripe cannot be synthesized by INCLUDE EMPTY. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R129; L80: Use model/types/numeric context and scoped authorized range evidence, fixed already bound event-time basis, not ambient clock service or concrete time-series store edge. Query stages exact closed coverage reducer output for gate, time/provider owners supply evidence. Unknown gap or mismatched temporal axis refuses complete buckets rather than constructing zero, changing origin or using latest read.; existing IDs TEST-063D1D3D414DCB61D995-F9947EFA6D | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R114; L62: Verified exact half-open coverage can certify known empty clipped bucket while a valid Null-only bucket retains presence and typed reducer state. Missing mandatory range proof or stale time-basis binding refuses normal buckets despite INCLUDE EMPTY, with all private totals discarded. Retry only qualified same-cut source cover and bound time context, not ambient clock, silent omitted bucket or latest observation substitute. | Review applicability and completeness |
| Acceptance evidence | L82–87, Implementation evidence packet R132; L86: For opted-in fixed-window TS1 use exact range [−3,3), origin 0, width 2, COUNT rows over ticks −2,0,3. Independent signed-floor/clipping yields [−3,−2):0,[−2,0):1,[0,2):1,[2,3):0. Remove cover for first extent: INCLUDE EMPTY cannot manufacture 0. Capture exact role/context, bucket evidence and no normal envelope under incomplete cover.; existing IDs TEST-063D1D3D414DCB61D995-F9947EFA6D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Verified authorized temporal range, origin and exact reducers → clipped signed-floor bucket results.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [mod.contract.md](../language/timeseries/mod.contract.md) · [aggregation.contract.md](aggregation.contract.md).

### Normative behaviour and paired acceptance

**REQ-063D1D3D414DCB61D995-R153-01.** MUST use signed floor bucketing before origin and preserve clipped requested boundaries

**TEST-063D1D3D414DCB61D995-R153-01 (NotRun; verifies REQ-063D1D3D414DCB61D995-R153-01).** NotRun: Origin 0 width 10, ticks -1 and -10 belong bucket [-10,0); assert clipping to requested [-7,4) excludes -10.

**REQ-063D1D3D414DCB61D995-R153-02.** MUST distinguish exact zero, null-only and empty covered buckets; refuse unknown coverage

**TEST-063D1D3D414DCB61D995-R153-02 (NotRun; verifies REQ-063D1D3D414DCB61D995-R153-02).** NotRun: Use values 3,-3 in one bucket, NULL-only in next, known-empty third; verify distinct states; replace third cover with unknown and refuse ordinary completion.

### Applicability and remaining decisions

Qualified exact time-series bucketing, not external clock or timestamp authority.

**Open before D4:** Signed boundary and independent coverage/reducer oracle remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use exact signed tick floor division relative to explicit origin and width; clip boundaries to requested range, distinguish null-only from empty and unknown extent. No bucket output substitutes for absent completeness. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [141-sdl-ts1-time-series-profile.md](../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

**REQ-063D1D3D414DCB61D995-R193-01.** Use exact signed tick floor division relative to explicit origin and width; clip boundaries to requested range, distinguish null-only from empty and unknown extent; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-063D1D3D414DCB61D995-R193-01 (NotRun; verifies REQ-063D1D3D414DCB61D995-R193-01).** Tick -1 origin 0 width 5 belongs to [-5,0); tick 0 next bucket. Missing retained source region cannot prove an empty bucket.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TS1 exact tick/aggregation domain and verified source coverage.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-TS1-buckets-fixture: Validate complete scoped supplied series and exact typed fields, visit ascending tick/key, floor signed bucket group, exact accumulators and explicit seen flags.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](../language/timeseries/mod.contract.md).

**REQ-063D1D3D414DCB61D995-R196-01.** This execution/time_buckets role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-063D1D3D414DCB61D995-R196-01 (NotRun; verifies REQ-063D1D3D414DCB61D995-R196-01).** Fixture [-3,8) with negative tick, same-tick null/value and final zero returns sums [2,-2,0] and counts [1,2,1]; duplicate sample rejects. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/time_buckets.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-TS1-buckets-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-063D1D3D414DCB61D995-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/time_buckets.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-063D1D3D414DCB61D995-R197-01 (NotRun; verifies REQ-063D1D3D414DCB61D995-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/time_buckets.contract.md membership and scope QUERY-TS1-buckets-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Require exact series and payload identity, checked ordering and Model signed floor bucket intervals, exact COUNT/SUM/extreme with explicit Null; enumerate admitted empty groups only when requested. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-063D1D3D414DCB61D995-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-063D1D3D414DCB61D995-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
