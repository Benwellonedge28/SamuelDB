---
document_id: "SDB-DOC-F5EF7BE950C594B7C3CC"
title: "Contract: crates/languages/samueldb-sdl/src/parser/tensor_slice.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/tensor_slice.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/tensor_slice.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F5EF7BE950C594B7C3CC-R153-01","REQ-F5EF7BE950C594B7C3CC-R153-02","REQ-F5EF7BE950C594B7C3CC-R193-01","REQ-F5EF7BE950C594B7C3CC-R195-01","REQ-F5EF7BE950C594B7C3CC-R196-01","REQ-F5EF7BE950C594B7C3CC-R236-01"]
test_ids: ["TEST-F5EF7BE950C594B7C3CC-1F73B83A05","TEST-F5EF7BE950C594B7C3CC-718F0724C7","TEST-F5EF7BE950C594B7C3CC-R153-01","TEST-F5EF7BE950C594B7C3CC-R153-02","TEST-F5EF7BE950C594B7C3CC-R193-01","TEST-F5EF7BE950C594B7C3CC-R195-01","TEST-F5EF7BE950C594B7C3CC-R196-01","TEST-F5EF7BE950C594B7C3CC-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "e997ef4ca948c896bf5c4731ea3950abf6a203aaae72c03cbbffab9b19db8778"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4064ab1ab5e38486d493c0b2fc9fc788dc6a9bb487f0829ee4d7614a27edcf15"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F5EF7BE950C594B7C3CC-718F0724C7"],"verification":["TEST-F5EF7BE950C594B7C3CC-718F0724C7"]}}
paired_requirement_tests: [{"requirement":"REQ-F5EF7BE950C594B7C3CC-R153-01","test":"TEST-F5EF7BE950C594B7C3CC-R153-01","status":"NotRun"},{"requirement":"REQ-F5EF7BE950C594B7C3CC-R153-02","test":"TEST-F5EF7BE950C594B7C3CC-R153-02","status":"NotRun"},{"requirement":"REQ-F5EF7BE950C594B7C3CC-R193-01","test":"TEST-F5EF7BE950C594B7C3CC-R193-01","status":"NotRun"},{"requirement":"REQ-F5EF7BE950C594B7C3CC-R195-01","test":"TEST-F5EF7BE950C594B7C3CC-R195-01","status":"NotRun"},{"requirement":"REQ-F5EF7BE950C594B7C3CC-R196-01","test":"TEST-F5EF7BE950C594B7C3CC-R196-01","status":"NotRun"},{"requirement":"REQ-F5EF7BE950C594B7C3CC-R236-01","test":"TEST-F5EF7BE950C594B7C3CC-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"TENSOR1 complete grammar, scoped shape and coverage"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-TENSOR1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/tensor_slice.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-TENSOR1](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse bounded SDL-TENSOR1 slice grammar to EOF. Verify syntax and version, not private axis lengths or time-dependent catalogue details.

## Required acceptance
Negative index, omitted bound, unknown mode or appended script cannot reach execution.

## Sparse reshape by exact ordinal (R077)

No RESHAPE keyword or implicit shape syntax enters existing slice grammar. Reject unsupported reshape attempts rather than interpreting target extents as coordinate bounds or tokens with new meaning.

## Explicit SDL registry and inert syntax (R079)

Preserve exact axis order/rank and admit open endpoint or negative syntax only under named grammar. Extra comma/ellipsis refuses full request instead of dropping unmatched axes.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input selected SDL-TENSOR1 syntax and ordinal/range bounds; output ordered axis selectors as syntax and optional declared reduction. Check shape of range delimiters before binding rank/axis semantics; do not construct arrays before validated extents. An explicit empty extent is not omitted; swapping equal-length axes cannot be optimized by parsing to an unordered set.

## Paired interface R090 · C03

[Integration rule C03](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c03) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md).

C03 producer for language-api/surface/tensor_slice. Check bounded selected grammar and EOF, then emit ordered inert axes, literal bound/stride steps and exact output mode. Do not check private shape during parsing or drop zero-width read intent. Fixture: a syntactically admitted [1,1) is passed through; an unregistered step form cannot be rewritten to default stride.

## Implementation acceptance R097-LANGUAGE-30

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse FROM TENSOR samples SLICE [2:2,0:6:2] REDUCE COUNT; assert ordered axis roles, explicit empty extent first and positive explicit step second. Change the second step to 0: assert syntax refusal with no default step, candidate or tensor descriptor call.

## End-to-end schedule R101-Q05-1

[Implementation schedule Q05](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q05) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#end-to-end-schedule-r101-q05-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/tensor_slice.contract.md#end-to-end-schedule-r101-q05-3). Documentary acceptance only; not executed.

Q05 role 1. Under registered optional SDL-TENSOR1 parse literal axis/range role sequence to EOF, preserving zero-width selector as written, no private shape/access. Control unapproved stride or extra statement refuses syntax without reading tensor metadata. Record only complete syntax shape and edition.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use an oracle listing the two selectors in source order, including the explicitly empty first-axis [1,1) and second [0,3), and the declared result mode. The parser owner must capture the admitted roles without consulting shape and separate unapproved-stride and appended-statement refusals. Defaulted or reordered selectors, private metadata reads or a surviving prefix block sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Start with the lexer façade's complete SDL-TENSOR1 token stream and explicit registered profile. Parse ordered axis slots and optional step with the VALUES or admitted reducer role before the EOF seal, then pass the inert selector shape to the tensor surface. Out-of-profile stride or incomplete axis syntax stops the handoff; binder alone resolves descriptor rank, sizes and rights.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A selected SDL-TENSOR1 selector with [1:1,0:3] can preserve the first explicit empty extent and both axis roles. An invalid zero step, omitted operand or extra statement refuses without inspecting tensor dimensions; an authorized empty result is later binding/execution evidence. Retire partial selectors and reparse a corrected whole request rather than supplying a default for invalid syntax.

## Master clause reconciliation R118 M15-015

[Pinned master clause M15-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L840-L840) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-015). Reviewed-partial; design only, runtime NotRun.

For the existing SDL-TENSOR1 reduction surface preserve the exact declared COUNT, SUM, MIN or MAX role separately from RETURN VALUES. Reject unregistered aggregation rather than rewriting it into a supported reducer; the binder and execution owner independently qualify exact arithmetic, authorized tensor coverage and empty-shape semantics.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-TENSOR1 requires parser evidence for ordered exact selectors, positive admitted stride and retained empty extent, then independent qualified tensor shape, scope and coverage proofs. Zero stride accepted as a default or rank removal for an empty axis blocks release. G1-V scalar access is not tensor authority; keep this route unavailable without substituting sparse or flattened behavior.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use lexer tokens and the existing neutral surface to preserve SDL-TENSOR1 ordered selectors and admitted reduction syntax without importing tensor/model or numeric execution. Binder independently qualifies rank, extents, units and rights. Missing bounds or unsupported stride refuses at syntax without constructing an array, reshaping the input or guessing dimensions.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Compare SDL-TENSOR1 FROM TENSOR samples SLICE [2:2,0:6:2] REDUCE COUNT to expected ordered selector roles: empty first axis, step 2 second. Set second step to 0: no candidate or descriptor call. Retain parse/EOF and role evidence, distinct from axis size and disclosure checks by binding.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-014

**Sdl tensor stride budget.**

- **Input and exact expected result:** In SDL-TENSOR1 use FROM TENSOR samples SLICE [0:18446744073709551616:2] RETURN VALUES: preserve the exact stop as written, not a wrapped dimension. For a qualified axis of length 6, [0:6:2] selects indices 0,2,4.
- **Scope, failure and reviewer evidence:** The oversized bound must not allocate or qualify by clipping; exact descriptor/budget checks belong downstream. Review parser selector witness, bound error or resource classification and zero tensor allocation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L71: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R128 | Review section |
| Requirements | L47: literal candidate | Review context |
| Invariants | L94: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R109 | Review section |
| Data model | L35: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R086 | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L19: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L57: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R114 | Review section |
| Recovery | L55: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R123 | Review section |
| Observability | L43: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F5EF7BE950C594B7C3CC-1F73B83A05 | 43 | evidence_group |
| TEST-F5EF7BE950C594B7C3CC-718F0724C7 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: Input selected SDL-TENSOR1 syntax and ordinal/range bounds; output ordered axis selectors as syntax and optional declared reduction. Check shape of range delimiters before binding rank/axis semantics; do not construct arrays before validated extents. An explicit empty extent is not omitted; swapping equal-length axes cannot be optimized by parsing to an unordered set. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R128; L78: Use lexer tokens and the existing neutral surface to preserve SDL-TENSOR1 ordered selectors and admitted reduction syntax without importing tensor/model or numeric execution. Binder independently qualifies rank, extents, units and rights. Missing bounds or unsupported stride refuses at syntax without constructing an array, reshaping the input or guessing dimensions.; existing IDs TEST-F5EF7BE950C594B7C3CC-718F0724C7 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R114; L60: A selected SDL-TENSOR1 selector with [1:1,0:3] can preserve the first explicit empty extent and both axis roles. An invalid zero step, omitted operand or extra statement refuses without inspecting tensor dimensions; an authorized empty result is later binding/execution evidence. Retire partial selectors and reparse a corrected whole request rather than supplying a default for invalid syntax. | Review applicability and completeness |
| Acceptance evidence | L80–85, Implementation evidence packet R132; L84: Compare SDL-TENSOR1 FROM TENSOR samples SLICE [2:2,0:6:2] REDUCE COUNT to expected ordered selector roles: empty first axis, step 2 second. Set second step to 0: no candidate or descriptor call. Retain parse/EOF and role evidence, distinct from axis size and disclosure checks by binding.; existing IDs TEST-F5EF7BE950C594B7C3CC-718F0724C7 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted TENSOR1 syntax with ordered axis selectors and exact EOF.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [tensor_slice.contract.md](../../../samueldb-language-api/src/surface/tensor_slice.contract.md).

### Normative behaviour and paired acceptance

**REQ-F5EF7BE950C594B7C3CC-R153-01.** MUST reject unsupported negative/open bounds and ellipsis when unregistered by selected slice grammar without dropping axes

**TEST-F5EF7BE950C594B7C3CC-R153-01 (NotRun; verifies REQ-F5EF7BE950C594B7C3CC-R153-01).** NotRun: insert extra ellipsis in an otherwise valid axis-selector list and assert no accepted slice AST

**REQ-F5EF7BE950C594B7C3CC-R153-02.** MUST refuse RESHAPE or target extent syntax in existing slice grammar rather than reinterpret it as ranges

**TEST-F5EF7BE950C594B7C3CC-R153-02 (NotRun; verifies REQ-F5EF7BE950C594B7C3CC-R153-02).** NotRun: append reshape clause to valid slice selector and verify zero complete syntax handoffs

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Parse axis range and stride tokens into exact ordered spans without reading rank or shape. Syntax refusal is independent of provider shape or rights. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-F5EF7BE950C594B7C3CC-R193-01.** Parse axis range and stride tokens into exact ordered spans without reading rank or shape; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-F5EF7BE950C594B7C3CC-R193-01 (NotRun; verifies REQ-F5EF7BE950C594B7C3CC-R193-01).** A valid first axis followed by missing bound on second axis discards AST and performs no tensor reads.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** TENSOR1 complete grammar, scoped shape and coverage.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-TENSOR1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain ordered literal axis ranges and strides (default one), nonnegative minimal unsigned and positive stride. Preserve explicit zero-width interval and exact rank of syntactic list. Do not bind source shape; no negative or omitted bounds, ellipsis, sparse mode or index reordering. Distinct VALUES and reducer variants. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [149-sdl-tensor1-slice-profile.md](../../../../../docs/implementation/149-sdl-tensor1-slice-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [tensor_slice.contract.md](../../../samueldb-language-api/src/surface/tensor_slice.contract.md).

**REQ-F5EF7BE950C594B7C3CC-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-F5EF7BE950C594B7C3CC-R195-01 (NotRun; verifies REQ-F5EF7BE950C594B7C3CC-R195-01).** Parser tensor_slice: Positive parse FROM TENSOR samples SLICE [0:0,0:6:2] RETURN VALUES; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM TENSOR samples SLICE [1:4,0:6:2] REDUCE SUM; negative FROM TENSOR samples SLICE [1:4:0] RETURN VALUES; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-TENSOR1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F5EF7BE950C594B7C3CC-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F5EF7BE950C594B7C3CC-R196-01 (NotRun; verifies REQ-F5EF7BE950C594B7C3CC-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md membership and scope SDL-TENSOR1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-F5EF7BE950C594B7C3CC-R236-01: This role MUST preserve explicit rank-axis slice descriptors, minimal coordinate and stride tokens, retained source spans; no tensor loading or slicing execution. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-F5EF7BE950C594B7C3CC-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
