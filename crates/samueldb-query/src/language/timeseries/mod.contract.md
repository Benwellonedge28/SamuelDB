---
document_id: "SDB-DOC-454397C9EFE45B58BFB2"
title: "Rust contract: crates/samueldb-query/src/language/timeseries/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/timeseries/mod.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/timeseries/mod.contract.md"
implementation_path: "crates/samueldb-query/src/language/timeseries/mod.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-454397C9EFE45B58BFB2-813FFB0E44","REQ-454397C9EFE45B58BFB2-6D2BA34116","REQ-454397C9EFE45B58BFB2-R153-01","REQ-454397C9EFE45B58BFB2-R153-02","REQ-454397C9EFE45B58BFB2-R193-01","REQ-454397C9EFE45B58BFB2-R196-01","REQ-454397C9EFE45B58BFB2-R197-01"]
test_ids: ["TEST-454397C9EFE45B58BFB2-A2E94225D0","TEST-454397C9EFE45B58BFB2-275DA258E8","TEST-454397C9EFE45B58BFB2-D309996E76","TEST-454397C9EFE45B58BFB2-R153-01","TEST-454397C9EFE45B58BFB2-R153-02","TEST-454397C9EFE45B58BFB2-R193-01","TEST-454397C9EFE45B58BFB2-R196-01","TEST-454397C9EFE45B58BFB2-R197-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "abad05eb59718ce3a7e1ab713f0c45493f470f829c0642dbc07cf44a61babf7d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f8a0f7ec066bc88580125b01e263c9b043673d56f4335a164e23a8bac204ffb3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-454397C9EFE45B58BFB2-813FFB0E44","REQ-454397C9EFE45B58BFB2-6D2BA34116"],"dependency":["TEST-454397C9EFE45B58BFB2-D309996E76"],"verification":["TEST-454397C9EFE45B58BFB2-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-454397C9EFE45B58BFB2-R153-01","test":"TEST-454397C9EFE45B58BFB2-R153-01","status":"NotRun"},{"requirement":"REQ-454397C9EFE45B58BFB2-R153-02","test":"TEST-454397C9EFE45B58BFB2-R153-02","status":"NotRun"},{"requirement":"REQ-454397C9EFE45B58BFB2-R193-01","test":"TEST-454397C9EFE45B58BFB2-R193-01","status":"NotRun"},{"requirement":"REQ-454397C9EFE45B58BFB2-R196-01","test":"TEST-454397C9EFE45B58BFB2-R196-01","status":"NotRun"},{"requirement":"REQ-454397C9EFE45B58BFB2-R197-01","test":"TEST-454397C9EFE45B58BFB2-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TS1 exact binding/graph and time-axis owner profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-TS1-buckets-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/language/timeseries/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/timeseries/mod.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Atomic time-series correction across buckets (R075)

Bind correction plan to original stable event, expected revision, precise tick descriptor and qualified result views. An affected set and retention obligation cannot be weakened into separate withdraw/insert queries, and no unqualified raw edit implies the aggregated view is fresh.

## Profile-specific parsing and typed binding (R082)

Require the selected time-axis edition, positive width and exact typed order before handing an interval to the bucketing engine; a correction uses separately authorized mutation handling, never a read-only aggregate handle. Fixture: equivalent display timestamps from two incompatible tick contexts cannot be bucketed together by using labels or inferred offsets.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundTimeSeriesSurface and authorized effective-time role; output qualified exact-bucket plan with explicit range/reducer/coverage class. Select declared time basis before consulting provider and reject implicit ambient time conversion. Fixture: same numeric tick under a different clock context cannot be bucketed without qualified conversion, even if query limits results to zero.

## Paired interface R093 · Q24

[Integration rule Q24](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q24) · [Counterpart](../../../../../crates/samueldb-query/src/execution/time_buckets.contract.md).

Q24 producer of qualified fixed-bucket plan for execution/time_buckets. Bind effective time basis, pinned cut, exact typed bounds/origin/width and reducer flags separately; no civil/ambient default. Fixture: valid negative tick domain can bind; mismatched units or clock edition refuses before scanning.

## Implementation acceptance R097-QUERY-21

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D21 cannot change time basis to fit. Qualified SDL-TS1 exact bucket request binds compatible ticks/start/end/origin/positive width under declared exact time domain. Supply width of different declared clock/tick context with equal numerical magnitude, require refusal before source scan and no silent unit conversion. Evidence includes bound basis, frozen cut and zero seek count on refusal.

## End-to-end schedule R099-Q06-2

[Implementation schedule Q06](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q06) · [Step 1](../../../../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#end-to-end-schedule-r099-q06-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/time_buckets.contract.md#end-to-end-schedule-r099-q06-3). Documentary acceptance only; not executed.

Q06/2 binder and cover request. Match approved typed effective tick and fixed-bucket semantics to pinned recorded cut, and authoritatively bind source coverage under live field rights. Control valid numerical width with different declared time basis refuses before scan. On binder refusal release candidate source reservation and state, not caller's read transaction.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Measure effective clock/unit, recorded cut, typed start/end/origin/width and source coverage binding before any optional TS1 provider call. Independent descriptor comparison accepts matching exact ticks and rejects numerically equal width under distinct undeclared clock. Ambient conversion, inferring source completeness from empty output or invoking provider on incompatible role blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Bind inert time-series roles to authorized typed effective-time and recorded-cut descriptors using model/type/query interfaces. Freeze exact endpoints, width/origin and reducer semantics before submitting qualified bounded operator, preserving known-empty versus unknown coverage. Unsupported time context or missing source authority refuses; do not link ambient clock or external calendar resolver to make a numeric width fit.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Qualified fixed TS1 bound effective ticks and same recorded cut can dispatch exact bucket read; equal width number in an incompatible clock/context or unproved source range can't. Release private binder work or tentative cover reservation, without invoking provider fallback. Retry with qualified explicit clock/coherent source cover under authorized read; never infer ambient timezone or express missing range as known empty bucket.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind fixed-bucket origin/width/range to a declared event-time axis and type context before looking up source observations. Recorded or ingestion position remains distinct from the event timestamp used to select a bucket. A legacy or late sample recorded now can belong to an older authorized interval only when the pinned source proof and qualified event clock support it; no blend with ambient wall time.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified SDL-TS1 typed effective-time and recorded source-cut binding, not G1-V. Evidence must show authorized series/descriptor, matching exact width/origin/range, clock/context refusal and sealed complete covered buckets. Until admitted no bucket execution/ambient time inference, no zero placeholders for unknown cover and no baseline semantic changes.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Bind selected inert TS1 roles using query's admitted model/types/numeric/catalog and scoped read authority. Typed effective-time profile is separate from source recorded cut; no external clock/calendar/runtime source to infer missing context or bucket origin. Mismatched axes, unsupported reducer or missing authorized bind stops typed lowering, not automatic fallback to another time basis or raw event provider.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

For qualified SDL-TS1 bind one immutable axis with ticks −3, 0 and 3, requested [−3,3), width 2 and origin 0; verify exact effective bounds and counting roles retained separately from recorded snapshot. Substitute an equal-valued origin typed to another axis and refuse before samples/clock; do not return an empty bucket. Retain role-to-descriptor and authorization trace, rejected type comparison and provider counters.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-015

**Sdl series exact ticks.**

- **Input and exact expected result:** For independently qualified SDL-TS1, choose origin N=18446744073709551616, interval [N,N+4), width 2 and samples N,N+1,N+2,N+4 in the same typed event axis. Expect ordered exact starts N,N+2 and counts 2,1; the sample at N+4 is excluded.
- **Scope, failure and reviewer evidence:** A same-valued origin from another axis or overflow in resource accounting stops binding, never rounds ticks or consults the clock. Retain axis/context and interval calculation evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L69: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R123 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-454397C9EFE45B58BFB2-813FFB0E44 | 12 | requirement_group |
| REQ-454397C9EFE45B58BFB2-6D2BA34116 | 17 | requirement_group |
| TEST-454397C9EFE45B58BFB2-A2E94225D0 | 22 | evidence_group |
| TEST-454397C9EFE45B58BFB2-275DA258E8 | 59 | evidence_group |
| TEST-454397C9EFE45B58BFB2-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: Input BoundTimeSeriesSurface and authorized effective-time role; output qualified exact-bucket plan with explicit range/reducer/coverage class. Select declared time basis before consulting provider and reject implicit ambient time conversion. Fixture: same numeric tick under a different clock context cannot be bucketed without qualified conversion, even if query limits results to zero. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for query; bind declared sibling modules (none planned here), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-454397C9EFE45B58BFB2-813FFB0E44, REQ-454397C9EFE45B58BFB2-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Bind selected inert TS1 roles using query's admitted model/types/numeric/catalog and scoped read authority. Typed effective-time profile is separate from source recorded cut; no external clock/calendar/runtime source to infer missing context or bucket origin. Mismatched axes, unsupported reducer or missing authorized bind stops typed lowering, not automatic fallback to another time basis or raw event provider.; existing IDs TEST-454397C9EFE45B58BFB2-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: Qualified fixed TS1 bound effective ticks and same recorded cut can dispatch exact bucket read; equal width number in an incompatible clock/context or unproved source range can't. Release private binder work or tentative cover reservation, without invoking provider fallback. Retry with qualified explicit clock/coherent source cover under authorized read; never infer ambient timezone or express missing range as known empty bucket. | Review applicability and completeness |
| Acceptance evidence | L96–101, Implementation evidence packet R133; L100: For qualified SDL-TS1 bind one immutable axis with ticks −3, 0 and 3, requested [−3,3), width 2 and origin 0; verify exact effective bounds and counting roles retained separately from recorded snapshot. Substitute an equal-valued origin typed to another axis and refuse before samples/clock; do not return an empty bucket. Retain role-to-descriptor and authorization trace, rejected type comparison and provider counters.; existing IDs TEST-454397C9EFE45B58BFB2-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-454397C9EFE45B58BFB2-813FFB0E44, REQ-454397C9EFE45B58BFB2-6D2BA34116 and existing verification identifiers TEST-454397C9EFE45B58BFB2-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected TS1 surface, effective time role and recorded-cut evidence → exact bucket plan.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [mod.contract.md](../mod.contract.md) · [time_buckets.contract.md](../../execution/time_buckets.contract.md).

### Normative behaviour and paired acceptance

**REQ-454397C9EFE45B58BFB2-R153-01.** MUST distinguish effective tick context from recorded cut without ambient-time conversion

**TEST-454397C9EFE45B58BFB2-R153-01 (NotRun; verifies REQ-454397C9EFE45B58BFB2-R153-01).** NotRun: Provide width 10 and numerically equal tick from unqualified clock context; refuse rather than infer conversion or bucket.

**REQ-454397C9EFE45B58BFB2-R153-02.** MUST preserve required coverage semantics even for empty projected output

**TEST-454397C9EFE45B58BFB2-R153-02 (NotRun; verifies REQ-454397C9EFE45B58BFB2-R153-02).** NotRun: Submit TS1 with missing authorized source cover and zero requested rows; refuse as incomplete before provider fallback.

### Applicability and remaining decisions

Qualified fixed time-series semantics with typed time basis; no external clock discovery or event provider substitution.

**Open before D4:** Actual catalog clock/coverage binding remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose only typed bucket-plan binding seam with exact tick contexts; do not provide calendar inference or competing reducer semantics. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [F17.md](../../../../../docs/implementation/features/F17.md) · [F59.md](../../../../../docs/implementation/features/F59.md) · [F62.md](../../../../../docs/implementation/features/F62.md) · [F66.md](../../../../../docs/implementation/features/F66.md).

**REQ-454397C9EFE45B58BFB2-R193-01.** Expose only typed bucket-plan binding seam with exact tick contexts; do not provide calendar inference or competing reducer semantics; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-454397C9EFE45B58BFB2-R193-01 (NotRun; verifies REQ-454397C9EFE45B58BFB2-R193-01).** Unqualified civil-calendar request cannot be dispatched through fixed-tick facade even when numeric width exists.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TS1 exact binding/graph and time-axis owner profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-TS1-buckets-fixture: Map approved inert time-series neutral shape to same supplied axis descriptor, exact named distinct range/width/origin parameter roles, reducer tags and INCLUDE EMPTY. No time-source or calendar inference.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../../../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [time_buckets.contract.md](../../execution/time_buckets.contract.md).

**REQ-454397C9EFE45B58BFB2-R196-01.** This language/timeseries/mod role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-454397C9EFE45B58BFB2-R196-01 (NotRun; verifies REQ-454397C9EFE45B58BFB2-R196-01).** Swap width/origin parameters and test changed/invalid binding; missing origin never defaults to epoch. Equivalent typed direct fixture plan has identical aggregate descriptor. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/language/timeseries/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-TS1-buckets-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-454397C9EFE45B58BFB2-R197-01.** Preserve exact approved role crates/samueldb-query/src/language/timeseries/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-454397C9EFE45B58BFB2-R197-01 (NotRun; verifies REQ-454397C9EFE45B58BFB2-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/language/timeseries/mod.contract.md membership and scope QUERY-TS1-buckets-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Verify exact neutral axis and distinct named bound/range/width/origin parameters plus reducer field roles; no implicit clock or defaults. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-454397C9EFE45B58BFB2-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-454397C9EFE45B58BFB2-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
