---
document_id: "SDB-DOC-7FD41C3B171F3EB999A8"
title: "Contract: crates/languages/samueldb-sdl/src/parser/spatial.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/spatial.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/spatial.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/spatial.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7FD41C3B171F3EB999A8-R153-01","REQ-7FD41C3B171F3EB999A8-R153-02","REQ-7FD41C3B171F3EB999A8-R193-01","REQ-7FD41C3B171F3EB999A8-R195-01","REQ-7FD41C3B171F3EB999A8-R196-01","REQ-7FD41C3B171F3EB999A8-R236-01"]
test_ids: ["TEST-7FD41C3B171F3EB999A8-BED7DE933A","TEST-7FD41C3B171F3EB999A8-0DE88809FB","TEST-7FD41C3B171F3EB999A8-R153-01","TEST-7FD41C3B171F3EB999A8-R153-02","TEST-7FD41C3B171F3EB999A8-R193-01","TEST-7FD41C3B171F3EB999A8-R195-01","TEST-7FD41C3B171F3EB999A8-R196-01","TEST-7FD41C3B171F3EB999A8-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "fbbc22f40033a5428726d99fe83b9d6c4a1c1caad8733a9b834cef3d0ba0bee8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e1c6fd512565060db6de4aad989d7fb2204d527a03548e45cf6d348a946fe96"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-7FD41C3B171F3EB999A8-0DE88809FB"],"verification":["TEST-7FD41C3B171F3EB999A8-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-7FD41C3B171F3EB999A8-R153-01","test":"TEST-7FD41C3B171F3EB999A8-R153-01","status":"NotRun"},{"requirement":"REQ-7FD41C3B171F3EB999A8-R153-02","test":"TEST-7FD41C3B171F3EB999A8-R153-02","status":"NotRun"},{"requirement":"REQ-7FD41C3B171F3EB999A8-R193-01","test":"TEST-7FD41C3B171F3EB999A8-R193-01","status":"NotRun"},{"requirement":"REQ-7FD41C3B171F3EB999A8-R195-01","test":"TEST-7FD41C3B171F3EB999A8-R195-01","status":"NotRun"},{"requirement":"REQ-7FD41C3B171F3EB999A8-R196-01","test":"TEST-7FD41C3B171F3EB999A8-R196-01","status":"NotRun"},{"requirement":"REQ-7FD41C3B171F3EB999A8-R236-01","test":"TEST-7FD41C3B171F3EB999A8-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SP1 explicit typed space and descriptor binding"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-SP1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/spatial.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-SP1](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse full opted-in SDL-SP1 statement with explicit predicate, typed parameter reference, scalar projection and optional cap. No geometry lookup or computation.

## Required acceptance
Wrong geometry syntax, unsupported CRS forms or appended commands refuse before execution.

## Explicit SDL registry and inert syntax (R079)

Keep shape, typed coordinates and boundary predicate separate with exact order. Parser performs no CRS or decimal-locale conversion; reversed coordinate tokens retain explicit order pending binder.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input explicit SDL-SP1 tokens; output inert predicate/selector shape with operand role and proof requirements named for binding. Parse supported operators without inferring point versus geometry coordinate conversion from literal delimiters. A successfully parsed selector with same encoded coordinates but wrong axis descriptor must later refuse; the parser must not fabricate a DS/CRS mapping or silently reverse axes.

## Paired interface R092 · Q05

[Integration rule Q05](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q05) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md).

Q05 producer for language-api/surface/spatial. Parse one admitted planar SDL-SP1 query to EOF, preserving exact predicate code, field role and rectangle parameter reference; no geometry lookup or CRS transform. Fixture: closed INTERSECTS survives as exact predicate identity; trailing second spatial operator cannot be ignored as unrecognized commentary.

## Implementation acceptance R097-LANGUAGE-28

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0; assert exact predicate, one Rectangle parameter slot, ordered projection and cap 0. Replace the predicate with WITHIN: assert syntax refusal, no INTERSECTS substitution and zero geometry, CRS or provider calls.

## End-to-end schedule R099-Q05-1

[Implementation schedule Q05](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q05) · [Step 2](../../../../../crates/samueldb-index-spatial/src/lib.contract.md#end-to-end-schedule-r099-q05-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/spatial_filter.contract.md#end-to-end-schedule-r099-q05-3). Documentary acceptance only; not executed.

Q05/1 closed predicate syntax. In optional SDL-SP1 parse admitted INTERSECTS Rectangle parameter shape and scoped field reference exactly to EOF. Fixture later binds query [0,2]×[0,2]; parser yields inert roles only. Control unsupported coordinate-transform suffix refuses entire request, no lookup or approximate fallback.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use a hand-built SDL-SP1 syntax witness for INTERSECTS, the field reference and exactly one Rectangle parameter. The spatial parser owner must show the later bound [0,2]×[0,2] extents did not enter the syntax witness and must record full refusal of the coordinate-transform suffix. Provider/CRS calls, generated coordinates or fallback geometry semantics block sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require a complete scoped lexer stream under selected SDL-SP1. Recognize the exact spatial predicate, field, Rectangle parameter reference and scalar projection before EOF, then hand the intact roles to the spatial surface. Unsupported transforms, extra predicates or missing rectangle role stop syntax; there is no coordinate/system resolution or approximate replacement at parse.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A selected SDL-SP1 INTERSECTS query with an exact Rectangle reference can publish inert syntax. A transform suffix, missing rectangle parameter or additional unregistered spatial predicate yields no AST, CRS lookup or approximate box fallback. Drop private syntax scratch; retry with an admitted whole query under current selection, leaving coordinate compatibility and disclosure to independent binding.

## Master clause reconciliation R119 M39-132

[Pinned master clause M39-132](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2631-L2631) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-132). Reviewed-partial; design only, runtime NotRun.

Keep the SDL-SP1 parser on the syntax side of the spatial adapter. Preserve the exact closed predicate and one Rectangle slot through EOF, but refuse transformation syntax or another unsupported spatial clause. The shared binder alone qualifies axes, units and planar space; the parser may not substitute inferred coordinates.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-SP1 requires parser proof of exact registered predicate, single Rectangle parameter role and complete EOF, followed by separately qualified planar descriptor and provider rights. Unsupported transform suffix accepted as a prefix blocks release. G1-V typed arithmetic is not geometry qualification; disable spatial syntax while leaving verified non-spatial reads intact.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Recognize the exact selected SDL-SP1 predicate, typed Rectangle parameter role and ordered projection using SDL tokens and the neutral handoff. Do not add a spatial model, index or provider to choose a reference frame or transform coordinates. Shared binding owns geometry semantics and rights. Absent profile, invalid selector or unknown transform refuses before any geometry exposure.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Accept SDL-SP1 FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0. Compare exact predicate identity, Rectangle slot and cap to expected inert roles. Replace the predicate with WITHIN: refusal without transform or data open. Retain source/grammar/role and provider call counters separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L73: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-7FD41C3B171F3EB999A8-BED7DE933A | 39 | evidence_group |
| TEST-7FD41C3B171F3EB999A8-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input explicit SDL-SP1 tokens; output inert predicate/selector shape with operand role and proof requirements named for binding. Parse supported operators without inferring point versus geometry coordinate conversion from literal delimiters. A successfully parsed selector with same encoded coordinates but wrong axis descriptor must later refuse; the parser must not fabricate a DS/CRS mapping or silently reverse axes. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Recognize the exact selected SDL-SP1 predicate, typed Rectangle parameter role and ordered projection using SDL tokens and the neutral handoff. Do not add a spatial model, index or provider to choose a reference frame or transform coordinates. Shared binding owns geometry semantics and rights. Absent profile, invalid selector or unknown transform refuses before any geometry exposure.; existing IDs TEST-7FD41C3B171F3EB999A8-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A selected SDL-SP1 INTERSECTS query with an exact Rectangle reference can publish inert syntax. A transform suffix, missing rectangle parameter or additional unregistered spatial predicate yields no AST, CRS lookup or approximate box fallback. Drop private syntax scratch; retry with an admitted whole query under current selection, leaving coordinate compatibility and disclosure to independent binding. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: Accept SDL-SP1 FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0. Compare exact predicate identity, Rectangle slot and cap to expected inert roles. Replace the predicate with WITHIN: refusal without transform or data open. Retain source/grammar/role and provider call counters separately.; existing IDs TEST-7FD41C3B171F3EB999A8-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected SP1 expression syntax and typed operand roles, no coordinates evaluation.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [spatial.contract.md](../../../samueldb-language-api/src/surface/spatial.contract.md).

### Normative behaviour and paired acceptance

**REQ-7FD41C3B171F3EB999A8-R153-01.** MUST retain explicit geometry kind, axis order and boundary predicate without locale normalization or CRS transforms

**TEST-7FD41C3B171F3EB999A8-R153-01 (NotRun; verifies REQ-7FD41C3B171F3EB999A8-R153-01).** NotRun: parse a supported box predicate with reversed coordinate token order and confirm preserved role order rather than axis swap

**REQ-7FD41C3B171F3EB999A8-R153-02.** MUST refuse unregistered spatial operation or implicit transformation syntax for entire statement

**TEST-7FD41C3B171F3EB999A8-R153-02 (NotRun; verifies REQ-7FD41C3B171F3EB999A8-R153-02).** NotRun: add a transformation suffix to an otherwise valid SP1 request and assert no selector reaches binder

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Parse operation and box-slot syntax before optional cap; retain unsupported transform notation as a refusal, not a skipped token. No coordinates fetched during syntax checking. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-7FD41C3B171F3EB999A8-R193-01.** Parse operation and box-slot syntax before optional cap; retain unsupported transform notation as a refusal, not a skipped token; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-7FD41C3B171F3EB999A8-R193-01 (NotRun; verifies REQ-7FD41C3B171F3EB999A8-R193-01).** Append transform notation to valid closed-box predicate; no geometry read or plan dispatch.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SP1 explicit typed space and descriptor binding.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-SP1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain explicit INTERSECTS/CONTAINED_CLOSED tag, geometry field, typed rectangle reference, optional parenthesized scalar residual, ordered projection and cap. No second spatial clause, transform, implicit CRS, wildcard, join or geometry computation. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [145-sdl-sp1-spatial-query-profile.md](../../../../../docs/implementation/145-sdl-sp1-spatial-query-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [spatial.contract.md](../../../samueldb-language-api/src/surface/spatial.contract.md).

**REQ-7FD41C3B171F3EB999A8-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-7FD41C3B171F3EB999A8-R195-01 (NotRun; verifies REQ-7FD41C3B171F3EB999A8-R195-01).** Parser spatial: Positive parse FROM SPATIAL parcels WHERE footprint CONTAINED_CLOSED $box SELECT id LIMIT 0; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM SPATIAL parcels WHERE footprint INTERSECTS $box SELECT id,label LIMIT 20; negative FROM SPATIAL parcels WHERE footprint INTERSECTS $box AND footprint INTERSECTS $other SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/spatial.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-SP1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7FD41C3B171F3EB999A8-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/spatial.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7FD41C3B171F3EB999A8-R196-01 (NotRun; verifies REQ-7FD41C3B171F3EB999A8-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/spatial.contract.md membership and scope SDL-SP1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-7FD41C3B171F3EB999A8-R236-01: This role MUST preserve one explicit spatial clause and separately parenthesized residual predicate; no CRS conversion or geometry evaluation. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-7FD41C3B171F3EB999A8-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
