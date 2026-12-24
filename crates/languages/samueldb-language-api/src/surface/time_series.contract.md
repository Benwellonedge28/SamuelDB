---
document_id: "SDB-DOC-C1EB5732EF6548F1A3D7"
title: "Contract: crates/languages/samueldb-language-api/src/surface/time_series.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/time_series.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/time_series.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/time_series.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C1EB5732EF6548F1A3D7-R153-01","REQ-C1EB5732EF6548F1A3D7-R153-02","REQ-C1EB5732EF6548F1A3D7-R193-01","REQ-C1EB5732EF6548F1A3D7-R195-01","REQ-C1EB5732EF6548F1A3D7-R196-01","REQ-C1EB5732EF6548F1A3D7-R236-01"]
test_ids: ["TEST-C1EB5732EF6548F1A3D7-8280448FF8","TEST-C1EB5732EF6548F1A3D7-3A3E996287","TEST-C1EB5732EF6548F1A3D7-R153-01","TEST-C1EB5732EF6548F1A3D7-R153-02","TEST-C1EB5732EF6548F1A3D7-R193-01","TEST-C1EB5732EF6548F1A3D7-R195-01","TEST-C1EB5732EF6548F1A3D7-R196-01","TEST-C1EB5732EF6548F1A3D7-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "feb953754f38fe09758367aab6dd715a10c606e6c473457bf0b48b9b9d62ddc6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "880f3ce250f56bb21a700c12328c6e3d7bd41bf1b609592f51b590833089e0b0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C1EB5732EF6548F1A3D7-3A3E996287"],"verification":["TEST-C1EB5732EF6548F1A3D7-3A3E996287"]}}
paired_requirement_tests: [{"requirement":"REQ-C1EB5732EF6548F1A3D7-R153-01","test":"TEST-C1EB5732EF6548F1A3D7-R153-01","status":"NotRun"},{"requirement":"REQ-C1EB5732EF6548F1A3D7-R153-02","test":"TEST-C1EB5732EF6548F1A3D7-R153-02","status":"NotRun"},{"requirement":"REQ-C1EB5732EF6548F1A3D7-R193-01","test":"TEST-C1EB5732EF6548F1A3D7-R193-01","status":"NotRun"},{"requirement":"REQ-C1EB5732EF6548F1A3D7-R195-01","test":"TEST-C1EB5732EF6548F1A3D7-R195-01","status":"NotRun"},{"requirement":"REQ-C1EB5732EF6548F1A3D7-R196-01","test":"TEST-C1EB5732EF6548F1A3D7-R196-01","status":"NotRun"},{"requirement":"REQ-C1EB5732EF6548F1A3D7-R236-01","test":"TEST-C1EB5732EF6548F1A3D7-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TS1 tick descriptor, completeness and exact reducer"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-TS1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/time_series.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-TS1](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry unbound source, typed range/width/origin parameter references, aggregate descriptors and coverage request without data access or timezone inference.

## Required acceptance
Untyped or malformed states refuse; no planned clock fallback.

## Atomic time-series correction across buckets (R075)

Negotiate atomic time-series replacement separately from new late-event ingestion. Reauthorize old event, requested change and each exposed summary/receipt projection independently. Do not emit half of an authorized two-bucket correction or reveal hidden bucket counts; insufficient scope refuses relevant result projection.

## Typed frontend request boundaries (R081)

Treat from, to, bucket width and origin as separately typed roles, even if represented in one numeric domain. Preserve coverage request through normalization; swapping origin and range by identical type is invalid. An unsupported coverage projection is not replaced with a result that treats absent buckets as observed zero.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedSeriesSyntax, typed endpoints/origin/width references and ordered reducer roles; output inert fixed-bucket request. Keep effective-time range independent of recorded cut and INCLUDE EMPTY explicit. Reject malformed role before binding. Fixture: omitted origin is distinct from an explicit bound zero; unknown origin syntax cannot use wall clock.

## Paired interface R090 · C04

[Integration rule C04](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c04) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md).

C04 consumer of SDL parser/time_series. Preserve names of typed start/end/width/origin parameter roles, requested reducers and empty mode; binder proves context, actual values and availability. Fixture: same supplied parameter set in swapped width/origin roles cannot be reused as equivalent; unknown required calendar conversion refuses instead of reading ambient timezone.

## Implementation acceptance R097-LANGUAGE-13

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Forward SDL-TS1 start/end/width/origin slots bound to exact ticks 0/8/2/0, ordered COUNT_ROWS then SUM(reading), and explicit INCLUDE EMPTY. Swap the typed width and origin values: assert incompatible role refusal at bind before reading samples, not equality based on the same argument set or an ambient origin.

## End-to-end schedule R099-Q06-1

[Implementation schedule Q06](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q06) · [Step 2](../../../../../crates/samueldb-query/src/language/timeseries/mod.contract.md#end-to-end-schedule-r099-q06-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/time_buckets.contract.md#end-to-end-schedule-r099-q06-3). Documentary acceptance only; not executed.

Q06/1 inert fixed bucket grammar. Optional TS1 request keeps explicit [−3,3) effective range, origin 0, width 2, exact COUNT(raw rows) and INCLUDE EMPTY roles; no clock defaults. Control omit required origin or change to unregistered unit context; no auto workstation interpretation and no provider dispatch from surface.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned slot table with distinct effective endpoints −3 and 3, origin 0, width 2, COUNT_ROWS and INCLUDE EMPTY; do not infer a clock. The time-series surface owner must attach the transmitted roles and separate omitted-origin and unknown-unit refusal traces. Ambient calendar/clock use, default origin, or provider dispatch on a refused candidate blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume the qualified SDL-TS1 parser's exact endpoint, origin, width, reducer and empty-bucket roles before binding. Hand query the ordered unbound request so it can qualify the axes, values, and coverage separately. Missing origin or unsupported role stops at shape admission; incompatible typed contexts stop binding rather than triggering timezone, calendar or clock defaults.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete explicit range, width, origin and reducer set can bind under qualified coverage, where INCLUDE EMPTY has its stated meaning. Missing origin, incompatible axis context or unavailable authorized coverage is not an empty bucket result. Release attempt-held binding resources without a sample/clock read on early failure; submit new exact role evidence or verified coverage, never reuse an ambient clock default.

## Master clause reconciliation R117 M15-034

[Pinned master clause M15-034](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L863-L863) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-034). Reviewed-partial; design only, runtime NotRun.

The current SDL-TS1 profile has no ambient timezone conversion: preserve the declared tick axis and explicit origin and width roles. If a purported operand needs unqualified civil-time conversion, binding must refuse before sample access; never resolve it through host timezone, DST guesses or implicit UTC.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-TS1 needs a qualified time-series provider and exact axis, width, origin, aggregate and coverage evidence; an embedded G1-V record store does not imply these capabilities. Missing declared context or confusing unknown coverage with observed empty blocks release. Leave the series route disabled rather than consulting the host timezone/clock or merging from unrelated temporal profiles.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Forward separate start/end/width/origin and reducer roles without depending on clock, calendar, storage or query implementation. The binder owns exact time-axis version, event coverage and permissions; the surface preserves INCLUDE EMPTY as a declared role, not a sampled observation. Missing role or unavailable proof stops instead of inventing origin or zero-filled coverage.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For SDL-TS1 set event-time ticks 0,1,2,4 in range [0,4), origin 0 and width 2; COUNT_ROWS returns 2 and 1 for ordered buckets with complete scope, excluding endpoint 4. Swap width and origin in typed arguments and demand refusal without reading samples. Retain explicit role witness, exact counts and independent axis/coverage disposition; never treat incomplete coverage as observed zero.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R127 | Review section |
| Requirements | L29: literal candidate | Review context |
| Invariants | L59: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/time_series.rs | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L19: Implementation handoff R088 | Review section |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L57: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R113 | Review section |
| Recovery | L55: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R122 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C1EB5732EF6548F1A3D7-8280448FF8 | 43 | evidence_group |
| TEST-C1EB5732EF6548F1A3D7-3A3E996287 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R088; L24: Input QualifiedSeriesSyntax, typed endpoints/origin/width references and ordered reducer roles; output inert fixed-bucket request. Keep effective-time range independent of recorded cut and INCLUDE EMPTY explicit. Reject malformed role before binding. Fixture: omitted origin is distinct from an explicit bound zero; unknown origin syntax cannot use wall clock. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R127; L78: Forward separate start/end/width/origin and reducer roles without depending on clock, calendar, storage or query implementation. The binder owns exact time-axis version, event coverage and permissions; the surface preserves INCLUDE EMPTY as a declared role, not a sampled observation. Missing role or unavailable proof stops instead of inventing origin or zero-filled coverage.; existing IDs TEST-C1EB5732EF6548F1A3D7-3A3E996287 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R113; L60: A complete explicit range, width, origin and reducer set can bind under qualified coverage, where INCLUDE EMPTY has its stated meaning. Missing origin, incompatible axis context or unavailable authorized coverage is not an empty bucket result. Release attempt-held binding resources without a sample/clock read on early failure; submit new exact role evidence or verified coverage, never reuse an ambient clock default. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R131; L84: For SDL-TS1 set event-time ticks 0,1,2,4 in range [0,4), origin 0 and width 2; COUNT_ROWS returns 2 and 1 for ordered buckets with complete scope, excluding endpoint 4. Swap width and origin in typed arguments and demand refusal without reading samples. Retain explicit role witness, exact counts and independent axis/coverage disposition; never treat incomplete coverage as observed zero.; existing IDs TEST-C1EB5732EF6548F1A3D7-3A3E996287 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert source, range, bucket origin/width and aggregate/coverage descriptors.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [time_series.contract.md](../../../samueldb-sdl/src/parser/time_series.contract.md).

### Normative behaviour and paired acceptance

**REQ-C1EB5732EF6548F1A3D7-R153-01.** MUST keep range endpoints and bucket origin and width as explicit role slots without replacing any by clock values

**TEST-C1EB5732EF6548F1A3D7-R153-01 (NotRun; verifies REQ-C1EB5732EF6548F1A3D7-R153-01).** NotRun: provide absent upper endpoint with valid bucket origin and assert no implicit now or latest state

**REQ-C1EB5732EF6548F1A3D7-R153-02.** MUST preserve include-empty intent independently from exact aggregate or coverage mode

**TEST-C1EB5732EF6548F1A3D7-R153-02 (NotRun; verifies REQ-C1EB5732EF6548F1A3D7-R153-02).** NotRun: construct identical bucket shape with include-empty on and off and verify output descriptors retain the distinction

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Preserve range start, range end, width and origin as four individually typed parameters. Reducer and empty-bucket coverage flags are not inferred from the sample list. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-C1EB5732EF6548F1A3D7-R193-01.** Preserve range start, range end, width and origin as four individually typed parameters; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-C1EB5732EF6548F1A3D7-R193-01 (NotRun; verifies REQ-C1EB5732EF6548F1A3D7-R193-01).** Swapping the width/origin slots changes the request; absent origin is invalid instead of epoch zero.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TS1 tick descriptor, completeness and exact reducer.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-TS1-syntax: Own only the positively constructible selected inert neutral variant. Retain distinct axis, range start/end, width/origin parameter roles; half-open delimiters; each reducer kind/operand and empty flag; no duplicate reducer+field syntax, calendar/implicit origin or stream/window/join. Same raw name in two parameter roles does not itself prove compatible type. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral time_series variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [time_series.contract.md](../../../samueldb-sdl/src/parser/time_series.contract.md).

**REQ-C1EB5732EF6548F1A3D7-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-C1EB5732EF6548F1A3D7-R195-01 (NotRun; verifies REQ-C1EB5732EF6548F1A3D7-R195-01).** Neutral time_series carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS,SUM(reading) INCLUDE EMPTY; negative FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w SELECT COUNT_ROWS; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/time_series.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-TS1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C1EB5732EF6548F1A3D7-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/time_series.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C1EB5732EF6548F1A3D7-R196-01 (NotRun; verifies REQ-C1EB5732EF6548F1A3D7-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/time_series.contract.md membership and scope SDL-TS1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-C1EB5732EF6548F1A3D7-R236-01: This role MUST preserve explicit time-series range, bucket, reducers and grouping AST; duplicate reducer/field pairs refuse; no aggregation execution or calendar semantics. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-C1EB5732EF6548F1A3D7-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
