---
document_id: "SDB-DOC-82D37DA54316A52657BC"
title: "Contract: crates/languages/samueldb-sdl/src/parser/time_series.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/time_series.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/time_series.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/time_series.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-82D37DA54316A52657BC-R153-01","REQ-82D37DA54316A52657BC-R153-02","REQ-82D37DA54316A52657BC-R193-01","REQ-82D37DA54316A52657BC-R195-01","REQ-82D37DA54316A52657BC-R196-01","REQ-82D37DA54316A52657BC-R236-01"]
test_ids: ["TEST-82D37DA54316A52657BC-BED7DE933A","TEST-82D37DA54316A52657BC-F3BC8883CC","TEST-82D37DA54316A52657BC-R153-01","TEST-82D37DA54316A52657BC-R153-02","TEST-82D37DA54316A52657BC-R193-01","TEST-82D37DA54316A52657BC-R195-01","TEST-82D37DA54316A52657BC-R196-01","TEST-82D37DA54316A52657BC-R236-01"]
referenced_requirement_ids: ["P052"]
prior_document_sha256: "ad22b926b97ff31176b7ab0a77353ea454589f2c43b48b933d975bd0508eea21"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "82f170668f684333792220f6a5c98dfaf82416a44d7d2a30e53cdbbc1d3611d3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-82D37DA54316A52657BC-F3BC8883CC"],"verification":["TEST-82D37DA54316A52657BC-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-82D37DA54316A52657BC-R153-01","test":"TEST-82D37DA54316A52657BC-R153-01","status":"NotRun"},{"requirement":"REQ-82D37DA54316A52657BC-R153-02","test":"TEST-82D37DA54316A52657BC-R153-02","status":"NotRun"},{"requirement":"REQ-82D37DA54316A52657BC-R193-01","test":"TEST-82D37DA54316A52657BC-R193-01","status":"NotRun"},{"requirement":"REQ-82D37DA54316A52657BC-R195-01","test":"TEST-82D37DA54316A52657BC-R195-01","status":"NotRun"},{"requirement":"REQ-82D37DA54316A52657BC-R196-01","test":"TEST-82D37DA54316A52657BC-R196-01","status":"NotRun"},{"requirement":"REQ-82D37DA54316A52657BC-R236-01","test":"TEST-82D37DA54316A52657BC-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TS1 tick-domain profile and source coverage"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-TS1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/time_series.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-TS1](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse bounded SDL-TS1 grammar to EOF, preserving explicit axes, half-open range, reducer and empty-bucket flags.

## Required acceptance
Unsupported calendars/stream windows or appended commands cannot execute as a valid prefix.

## Explicit SDL registry and inert syntax (R079)

Keep axis, origin, width and endpoint expressions distinct and ordered. Two origins refuse before dataset access; no automatic latest clock or calendar-width conversion.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input selected SDL-TS1 source tokens; output scoped source reference, explicit range/bucket clauses and ordered declared aggregate syntax. Keep INCLUDE EMPTY distinct from a weak coverage request. A malformed upper bound causes syntax refusal, not an implicit endpoint at the current time; width positivity and exact context are checked before provider access by the binder.

## Paired interface R090 · C04

[Integration rule C04](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c04) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md).

C04 producer for language-api/surface/time_series. Parse the registered half-open time range and exact width/origin roles; preserve aggregate order and INCLUDE EMPTY flag, then require EOF. Do not infer effective vs recorded time from syntax. Fixture: explicit origin reference remains distinct from width; closed-right range syntax outside selected profile yields no accepted partial request.

## Implementation acceptance R097-LANGUAGE-31

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse FROM SERIES sensor TIME observed RANGE [$lo,$hi) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS, MIN(reading) INCLUDE EMPTY; assert four named roles, reducer order and explicit empty flag. Remove ORIGIN $o: assert no completed request or wall-clock consultation, not a guessed default origin.

## End-to-end schedule R102-L06-1

[Implementation schedule L06](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l06) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#end-to-end-schedule-r102-l06-2) · [Step 3](../../../../../tests/integration/sdl_bounded_procedure.contract.md#end-to-end-schedule-r102-l06-3). Documentary acceptance only; not executed.

L06 · Step 1 of 3. Independently admit the SDL-TS1 request FROM SERIES sensor TIME observed RANGE [$lo,$hi) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS INCLUDE EMPTY. Assert that INCLUDE EMPTY and each argument role reach syntax handoff; a request with the right range bracket changed to ] does not. The accepted syntax does not grant SDL-V1, P052, a clock read or provider work.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a hand-enumerated SDL-TS1 syntax record with event-time field observed, $lo and $hi as half-open endpoints, separately tagged $w and $o, COUNT_ROWS and INCLUDE EMPTY. The parser owner must retain a complete baseline and closed-right delimiter refusal. A guessed corrected bound, clock call, execution provider or grant of another language profile blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the host's SDL-TS1 selection and complete source-bound lexer tokens. Consume one event-time field, explicit half-open endpoint references, width and origin, ordered aggregates and empty-bucket flag through EOF, then hand the syntax to the series surface. Missing origin or closed-right range stops without a clock substitute; binding later qualifies operand type and coverage.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete SDL-TS1 [lo,hi) role shape with explicit width and origin may hand off aggregate intent and INCLUDE EMPTY. A closed-right delimiter or missing origin refuses before reading samples or consulting a clock; neither becomes an observed-empty bucket. Discard partial source roles and retry with corrected whole syntax under a valid profile, leaving exact axis compatibility and coverage to binding.

## Master clause reconciliation R117 M15-010

[Pinned master clause M15-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L800-L800) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-010). Reviewed-partial; design only, runtime NotRun.

For SDL-TS1, keep event axis, both endpoints, width, origin and ordered reducers as separately named roles, and preserve INCLUDE EMPTY. A missing origin prevents syntax handoff. Authority for exact units, observed coverage and output rows remains with shared binding and the provider rather than a parser clock.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-TS1 release requires the parser owner's half-open range, explicit origin/width and reducer evidence through EOF, followed by qualified authoritative bucket coverage. Omitted origin or closed-right range silently repaired blocks release. G1-V does not imply series capabilities; leave SDL-TS1 disabled without reading any ambient clock or returning guessed empty buckets.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Parse SDL-TS1 explicit event axis, half-open endpoints, width, origin and reducers using source tokens and existing resource/error boundaries. Do not depend on clock, calendar, storage or aggregator providers to resolve operands. The query/model owners qualify context and coverage; missing origin or unregistered aggregate yields no inert request and no default clock access.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Under opted-in SDL-TS1 parse FROM SERIES sensor TIME observed RANGE [$lo,$hi) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS, SUM(reading) INCLUDE EMPTY. Expect ordered endpoints/width/origin and reducer roles; alter right delimiter to ] or omit origin in independent controls and require no completed AST. Retain exact role/EOF witness, and separately instrument zero sample, clock and calendar calls at syntax.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L43: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L49: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-82D37DA54316A52657BC-BED7DE933A | 39 | evidence_group |
| TEST-82D37DA54316A52657BC-F3BC8883CC | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input selected SDL-TS1 source tokens; output scoped source reference, explicit range/bucket clauses and ordered declared aggregate syntax. Keep INCLUDE EMPTY distinct from a weak coverage request. A malformed upper bound causes syntax refusal, not an implicit endpoint at the current time; width positivity and exact context are checked before provider access by the binder. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Parse SDL-TS1 explicit event axis, half-open endpoints, width, origin and reducers using source tokens and existing resource/error boundaries. Do not depend on clock, calendar, storage or aggregator providers to resolve operands. The query/model owners qualify context and coverage; missing origin or unregistered aggregate yields no inert request and no default clock access.; existing IDs TEST-82D37DA54316A52657BC-F3BC8883CC | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete SDL-TS1 [lo,hi) role shape with explicit width and origin may hand off aggregate intent and INCLUDE EMPTY. A closed-right delimiter or missing origin refuses before reading samples or consulting a clock; neither becomes an observed-empty bucket. Discard partial source roles and retry with corrected whole syntax under a valid profile, leaving exact axis compatibility and coverage to binding. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R133; L80: Under opted-in SDL-TS1 parse FROM SERIES sensor TIME observed RANGE [$lo,$hi) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS, SUM(reading) INCLUDE EMPTY. Expect ordered endpoints/width/origin and reducer roles; alter right delimiter to ] or omit origin in independent controls and require no completed AST. Retain exact role/EOF witness, and separately instrument zero sample, clock and calendar calls at syntax.; existing IDs TEST-82D37DA54316A52657BC-F3BC8883CC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected TS1 range, origin, width, reducer and empty-bucket syntax.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [time_series.contract.md](../../../samueldb-language-api/src/surface/time_series.contract.md).

### Normative behaviour and paired acceptance

**REQ-82D37DA54316A52657BC-R153-01.** MUST keep duplicate origin clauses invalid rather than overriding the first or infer current clock

**TEST-82D37DA54316A52657BC-R153-01 (NotRun; verifies REQ-82D37DA54316A52657BC-R153-01).** NotRun: provide two origin expressions in one bucket declaration and verify refusal before dataset access

**REQ-82D37DA54316A52657BC-R153-02.** MUST preserve INCLUDE EMPTY marker separately and reject missing upper endpoint rather than choosing now

**TEST-82D37DA54316A52657BC-R153-02 (NotRun; verifies REQ-82D37DA54316A52657BC-R153-02).** NotRun: parse missing range end with explicit INCLUDE EMPTY and assert no bucket request constructed

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep range/width/origin and reducer tokens independently; parse empty-bucket option at its declared grammar position. Unknown calendar suffix cannot default to fixed ticks. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-82D37DA54316A52657BC-R193-01.** Keep range/width/origin and reducer tokens independently; parse empty-bucket option at its declared grammar position; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-82D37DA54316A52657BC-R193-01 (NotRun; verifies REQ-82D37DA54316A52657BC-R193-01).** A complete valid bucket prefix followed by unqualified calendar suffix refuses the entire statement.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TS1 tick-domain profile and source coverage.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-TS1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain distinct axis, range start/end, width/origin parameter roles; half-open delimiters; each reducer kind/operand and empty flag; no duplicate reducer+field syntax, calendar/implicit origin or stream/window/join. Same raw name in two parameter roles does not itself prove compatible type. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [141-sdl-ts1-time-series-profile.md](../../../../../docs/implementation/141-sdl-ts1-time-series-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [time_series.contract.md](../../../samueldb-language-api/src/surface/time_series.contract.md).

**REQ-82D37DA54316A52657BC-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-82D37DA54316A52657BC-R195-01 (NotRun; verifies REQ-82D37DA54316A52657BC-R195-01).** Parser time_series: Positive parse FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w ORIGIN $o SELECT COUNT_ROWS; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SERIES sensor TIME observed RANGE [$start,$end) BUCKET EVERY $width ORIGIN $origin SELECT COUNT_ROWS,SUM(reading) INCLUDE EMPTY; negative FROM SERIES sensor TIME observed RANGE [$A,$B) BUCKET EVERY $w SELECT COUNT_ROWS; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/time_series.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-TS1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-82D37DA54316A52657BC-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/time_series.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-82D37DA54316A52657BC-R196-01 (NotRun; verifies REQ-82D37DA54316A52657BC-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/time_series.contract.md membership and scope SDL-TS1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-82D37DA54316A52657BC-R236-01: This role MUST preserve explicit time-series range, bucket, reducers and grouping AST; duplicate reducer/field pairs refuse; no aggregation execution or calendar semantics. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-82D37DA54316A52657BC-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
