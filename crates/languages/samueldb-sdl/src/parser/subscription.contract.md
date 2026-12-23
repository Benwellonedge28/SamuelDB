---
document_id: "SDB-DOC-D5F3D1C0B5C3A6086CCA"
title: "Contract: crates/languages/samueldb-sdl/src/parser/subscription.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/subscription.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/subscription.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/subscription.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D5F3D1C0B5C3A6086CCA-R153-01","REQ-D5F3D1C0B5C3A6086CCA-R153-02","REQ-D5F3D1C0B5C3A6086CCA-R193-01","REQ-D5F3D1C0B5C3A6086CCA-R195-01","REQ-D5F3D1C0B5C3A6086CCA-R196-01","REQ-D5F3D1C0B5C3A6086CCA-R236-01"]
test_ids: ["TEST-D5F3D1C0B5C3A6086CCA-BED7DE933A","TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB","TEST-D5F3D1C0B5C3A6086CCA-R153-01","TEST-D5F3D1C0B5C3A6086CCA-R153-02","TEST-D5F3D1C0B5C3A6086CCA-R193-01","TEST-D5F3D1C0B5C3A6086CCA-R195-01","TEST-D5F3D1C0B5C3A6086CCA-R196-01","TEST-D5F3D1C0B5C3A6086CCA-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "934263495a2fae1ecb6734cf1c0873aca7d906be10943291ff580ab5eaeb0097"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9a5392f61c6f30db34227da4d09456a4cd23e9436ed9d09a552f9a5d527322dd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB"],"verification":["TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R153-01","test":"TEST-D5F3D1C0B5C3A6086CCA-R153-01","status":"NotRun"},{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R153-02","test":"TEST-D5F3D1C0B5C3A6086CCA-R153-02","status":"NotRun"},{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R193-01","test":"TEST-D5F3D1C0B5C3A6086CCA-R193-01","status":"NotRun"},{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R195-01","test":"TEST-D5F3D1C0B5C3A6086CCA-R195-01","status":"NotRun"},{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R196-01","test":"TEST-D5F3D1C0B5C3A6086CCA-R196-01","status":"NotRun"},{"requirement":"REQ-D5F3D1C0B5C3A6086CCA-R236-01","test":"TEST-D5F3D1C0B5C3A6086CCA-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"STREAM1 selected grammar and atomic frontier capture"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-STREAM1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/subscription.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-STREAM1](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse opted-in SUBSCRIBE grammar to EOF under bounded spans and depth. No evaluating filters, issuing cursor or reading WAL in parser.

## Required acceptance
Unsupported time windows, endpoints, mutations or statement suffix do not start subscriptions.

## Explicit SDL registry and inert syntax (R079)

Separate start, projection and resume fields. Never interpret arbitrary token text as opaque resume credential. Conflicting resume and fresh-start syntax produces no subscription or data access.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input selected STREAM1/STREAM2 grammar with exact source; output typed source selection, ordered projected field list and explicit start role. The parser never captures source frontier or acknowledges delivery. FROM NOW and AFTER $cursor are distinct variants and an incomplete AFTER clause must not become NOW. Durable resume and any later relocation are independently negotiated, not inferred from a parameter named cursor.

## Paired interface R091 · J05

[Integration rule J05](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j05) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md).

J05 producer for language-api/surface/subscription. Emit an inert registered stream request only at EOF, preserving source and ordered predicate/output roles; no stream handle, resume receipt or lease. Fixture: admitted filtered subscription yields one syntax request; compounded unrelated statement cannot trigger partial subscription registration.

## Implementation acceptance R097-LANGUAGE-29

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse SUBSCRIBE items EMIT CHANGES PROJECT label, id AFTER $ack; assert explicit label/id order and one special resume parameter, without checking any lease. Replace $ack with quoted "ack": assert syntax refusal, zero request, no lease creation and no conversion to FROM NOW.

## End-to-end schedule R099-Q07-1

[Implementation schedule Q07](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q07) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#end-to-end-schedule-r099-q07-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/subscription_filter.contract.md#end-to-end-schedule-r099-q07-3). Documentary acceptance only; not executed.

Q07/1 scoped inert subscription syntax. Parse optional registered filtered subscription to exact EOF retaining filter and projection role, no storage or delivery registration. Control concatenate second statement: refuse whole syntax; no stream handle, replay reservation or frontier scan.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned Q07 filter/projection role sequence under the chosen streaming profile and confirm that no lease, snapshot or resume authority is present in the inert AST. The subscription parser owner must record exact EOF and the concatenated-statement control. A stream handle, frontier scan or replay reservation on parser refusal blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume edition-matched tokens only under the selected streaming route. Preserve source, filter, optional projection and either FROM NOW or AFTER's dedicated parameter to EOF before handing inert syntax to the subscription surface. A malformed cursor role or trailing statement stops parsing and cannot trigger a default start, lease or frontier read.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete SDL-STREAM1 subscription with FROM NOW or AFTER $ack yields the matching inert start role, not a stream lease. Quoted acknowledgement instead of the dedicated parameter, or trailing statement, refuses without a frontier read, replay reservation or implicit restart. Drop partial syntax and reparse the corrected whole input; the binder separately qualifies current resume evidence.

## Master clause reconciliation R118 M15-025

[Pinned master clause M15-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L850-L850) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-025). Reviewed-partial; design only, runtime NotRun.

For SDL-STREAM1 streaming-query syntax preserve its declared filter and projection and exactly one start role, FROM NOW or AFTER a parameter. A named cursor parameter stays inert rather than becoming a checkpoint. Tail tokens or invalid start syntax refuse before stream, lease or CDC operations can begin.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-STREAM1 requires exact selected streaming grammar, explicit FROM NOW or AFTER roles and EOF proof from SDL, plus independently qualified committed CDC, D1C source and scoped cursor authority. Default restart or prefix acceptance blocks release. G1-V cannot ship this route via volatile observations; keep it unavailable instead of advertising a provisional subscription or STREAM2 behavior.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Own SDL-STREAM1 start, filter and projection syntax with existing lexer and neutral role handoff, not a direct CDC or stream dependency. The stream/source authorities independently establish resume ownership, credit and committed coverage. Invalid AFTER parameter or unsupported profile gives no completed subscription, replay pin or default FROM NOW.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Parse selected SDL-STREAM1 SUBSCRIBE items EMIT CHANGES PROJECT label, id AFTER $ack; capture projection order and cursor slot without acquiring a lease. Replace $ack with quoted "ack": refuse, no automatic FROM NOW. Retain accepted inert witness, control diagnostic and independent lease/CDC counts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L73: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L43: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L37: literal candidate | Review context |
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
| TEST-D5F3D1C0B5C3A6086CCA-BED7DE933A | 39 | evidence_group |
| TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input selected STREAM1/STREAM2 grammar with exact source; output typed source selection, ordered projected field list and explicit start role. The parser never captures source frontier or acknowledges delivery. FROM NOW and AFTER $cursor are distinct variants and an incomplete AFTER clause must not become NOW. Durable resume and any later relocation are independently negotiated, not inferred from a parameter named cursor. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Own SDL-STREAM1 start, filter and projection syntax with existing lexer and neutral role handoff, not a direct CDC or stream dependency. The stream/source authorities independently establish resume ownership, credit and committed coverage. Invalid AFTER parameter or unsupported profile gives no completed subscription, replay pin or default FROM NOW.; existing IDs TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete SDL-STREAM1 subscription with FROM NOW or AFTER $ack yields the matching inert start role, not a stream lease. Quoted acknowledgement instead of the dedicated parameter, or trailing statement, refuses without a frontier read, replay reservation or implicit restart. Drop partial syntax and reparse the corrected whole input; the binder separately qualifies current resume evidence. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: Parse selected SDL-STREAM1 SUBSCRIBE items EMIT CHANGES PROJECT label, id AFTER $ack; capture projection order and cursor slot without acquiring a lease. Replace $ack with quoted "ack": refuse, no automatic FROM NOW. Retain accepted inert witness, control diagnostic and independent lease/CDC counts.; existing IDs TEST-D5F3D1C0B5C3A6086CCA-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Opted-in STREAM grammar containing explicit start operand and projection.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [124-sdl-stream1-profile.md](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [subscription.contract.md](../../../samueldb-language-api/src/surface/subscription.contract.md).

### Normative behaviour and paired acceptance

**REQ-D5F3D1C0B5C3A6086CCA-R153-01.** MUST keep FROM NOW and AFTER cursor as distinct complete syntax arms; an incomplete cursor clause cannot default to NOW

**TEST-D5F3D1C0B5C3A6086CCA-R153-01 (NotRun; verifies REQ-D5F3D1C0B5C3A6086CCA-R153-01).** NotRun: provide AFTER with no named cursor then EOF and verify no subscription syntax admitted

**REQ-D5F3D1C0B5C3A6086CCA-R153-02.** MUST reject unsupported time-window or endpoint clause rather than interpret extra tokens as implicit delivery schedule

**TEST-D5F3D1C0B5C3A6086CCA-R153-02 (NotRun; verifies REQ-D5F3D1C0B5C3A6086CCA-R153-02).** NotRun: append unadmitted window clause to complete selected subscription shape and assert zero frontier capture calls

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep NOW and AFTER forms as disjoint grammar alternatives, with AFTER requiring the cursor reference token. Do not let a malformed AFTER fall through to NOW. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [124-sdl-stream1-profile.md](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

**REQ-D5F3D1C0B5C3A6086CCA-R193-01.** Keep NOW and AFTER forms as disjoint grammar alternatives, with AFTER requiring the cursor reference token; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-D5F3D1C0B5C3A6086CCA-R193-01 (NotRun; verifies REQ-D5F3D1C0B5C3A6086CCA-R193-01).** Parse malformed AFTER and valid NOW independently; only the latter yields unbound NOW, neither acquires CDC pin.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** STREAM1 selected grammar and atomic frontier capture.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-STREAM1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain predicate, projection presence and exact NOW or AFTER param start. Neither cursor type nor acknowledged status is inferred from text; no start default or subscription launch. No unrelated endpoints, windows, writes, multi-statement or temporal syntax. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [124-sdl-stream1-profile.md](../../../../../docs/implementation/124-sdl-stream1-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [subscription.contract.md](../../../samueldb-language-api/src/surface/subscription.contract.md).

**REQ-D5F3D1C0B5C3A6086CCA-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-D5F3D1C0B5C3A6086CCA-R195-01 (NotRun; verifies REQ-D5F3D1C0B5C3A6086CCA-R195-01).** Parser subscription: Positive parse SUBSCRIBE items EMIT CHANGES AFTER $cursor; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example SUBSCRIBE items WHERE enabled EMIT CHANGES PROJECT id FROM NOW; negative SUBSCRIBE items EMIT CHANGES AFTER; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/subscription.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-STREAM1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D5F3D1C0B5C3A6086CCA-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/subscription.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D5F3D1C0B5C3A6086CCA-R196-01 (NotRun; verifies REQ-D5F3D1C0B5C3A6086CCA-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/subscription.contract.md membership and scope SDL-STREAM1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-D5F3D1C0B5C3A6086CCA-R236-01: This role MUST preserve explicit stream subscription shape with its registered source, selector and checkpoint parameter; no stream creation or checkpoint validation. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-D5F3D1C0B5C3A6086CCA-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
