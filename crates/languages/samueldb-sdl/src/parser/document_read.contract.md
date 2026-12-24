---
document_id: "SDB-DOC-F842A57D214F2F1FDE0E"
title: "Contract: crates/languages/samueldb-sdl/src/parser/document_read.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/document_read.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/document_read.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/document_read.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F842A57D214F2F1FDE0E-R153-01","REQ-F842A57D214F2F1FDE0E-R153-02","REQ-F842A57D214F2F1FDE0E-R193-01","REQ-F842A57D214F2F1FDE0E-R195-01","REQ-F842A57D214F2F1FDE0E-R196-01","REQ-F842A57D214F2F1FDE0E-R237-01"]
test_ids: ["TEST-F842A57D214F2F1FDE0E-BED7DE933A","TEST-F842A57D214F2F1FDE0E-F64E85B391","TEST-F842A57D214F2F1FDE0E-R153-01","TEST-F842A57D214F2F1FDE0E-R153-02","TEST-F842A57D214F2F1FDE0E-R193-01","TEST-F842A57D214F2F1FDE0E-R195-01","TEST-F842A57D214F2F1FDE0E-R196-01","TEST-F842A57D214F2F1FDE0E-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "53407e7d880ec38ecaf157472a3a4438957dc01f9086a27506ecd86ad5278b79"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "92c37de6ffc20c89ee7728165c15b2a18d3e9e4bdf4fe8c6504693efb78a908b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F842A57D214F2F1FDE0E-F64E85B391"],"verification":["TEST-F842A57D214F2F1FDE0E-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-F842A57D214F2F1FDE0E-R153-01","test":"TEST-F842A57D214F2F1FDE0E-R153-01","status":"NotRun"},{"requirement":"REQ-F842A57D214F2F1FDE0E-R153-02","test":"TEST-F842A57D214F2F1FDE0E-R153-02","status":"NotRun"},{"requirement":"REQ-F842A57D214F2F1FDE0E-R193-01","test":"TEST-F842A57D214F2F1FDE0E-R193-01","status":"NotRun"},{"requirement":"REQ-F842A57D214F2F1FDE0E-R195-01","test":"TEST-F842A57D214F2F1FDE0E-R195-01","status":"NotRun"},{"requirement":"REQ-F842A57D214F2F1FDE0E-R196-01","test":"TEST-F842A57D214F2F1FDE0E-R196-01","status":"NotRun"},{"requirement":"REQ-F842A57D214F2F1FDE0E-R237-01","test":"TEST-F842A57D214F2F1FDE0E-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"D1 parser and binder activation"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-D1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/document_read.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [Document profile](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse gated FROM DOCUMENT and only literal member/index steps to EOF. Do not traverse the stored row or resolve data in syntax analysis.

## Required acceptance
Reject dynamic/wildcard paths, duplicate output aliases, recursion and invalid index spelling.

## Exact source and dialect boundary (R078)

Keep quoted map key and nonnegative positional selector as distinct AST tags. Numeric key "0" never collapses to index [0]. Unsupported wildcard, slice or recursive tail refuses the whole statement even after valid prefix.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-D1 tokens, selected edition and budget; output ordered typed path steps with aliases. Keep quoted member "0" distinct from unsigned array slot 0, and refuse leading-zero index spellings or dynamic path interpolation lacking the named grammar. No object fetch while parsing; matching typed step syntax alone cannot prove a valid descriptor or visibility.

## Paired interface R093 · Q05

[Integration rule Q05](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q05) · [Counterpart](../../../../../crates/samueldb-query/src/language/document/mod.contract.md).

Q05 producer for query document route via neutral request. Preserve expressly supported path/result roles and syntactic profile through full EOF; never interpret escaping using filesystem or JSON adapter rules without its edition. Fixture: character escapes legal in selected grammar remain syntax data; unsupported wildcard/path-step form doesn't parse as an empty selector.

## Implementation acceptance R097-LANGUAGE-21

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse FROM DOCUMENT orders AS o SELECT o["0"]["total"] AS total and assert the ordered member roles contain exact names 0 and total with alias total. Change the first segment to 00 without quotes: assert noncanonical index refusal, zero completed path and no object lookup.

## End-to-end schedule R100-Q07-1

[Implementation schedule Q07](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q07) · [Step 2](../../../../../crates/samueldb-query/src/language/document/mod.contract.md#end-to-end-schedule-r100-q07-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/document_path.contract.md#end-to-end-schedule-r100-q07-3). Documentary acceptance only; not executed.

Q07 role 1. Parse one optional qualified native document-read form to EOF, retaining typed path syntax and status of projection roles. Control wildcard/out-of-profile path rejects without reinterpretation as simple path; no document/schema lookup at syntax, release malformed AST state.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare the Q07 syntax to a hand-written sequence of path-step roles and ordered aliases from the admitted query, not to formatted text. The document parser owner must show exact EOF completion, and no completed tree or provider/schema lookup for an injected wildcard. Treat wildcard removal, recovery to a simple path or lingering malformed AST scratch as blockers.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wait for the lexer façade's sealed token stream under selected SDL-D1 and a scoped parse grant. Parse literal member names and canonical index steps without conflating them, then send the complete ordered paths and aliases after EOF to the document binder. Dynamic/wildcard syntax or incomplete steps stop before AST handoff and never cause schema or document access.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete SDL-D1 path can preserve quoted member "0" separately from numeric array slot 0, with ordered aliases. Wildcard, malformed index or stale edition refuses before document or schema access; actual Missing is a later authorized execution result. Discard partial path state and parse the full corrected source under the selected profile rather than shortening the path.

## Master clause reconciliation R117 M15-005

[Pinned master clause M15-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L795-L795) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-005). Reviewed-partial; design only, runtime NotRun.

For the optional native implementation of the master document-query interface, SDL-D1 must lower ordered, literal member and canonical index steps only; ["0"] and [0] are distinct. Bind authorized shape independently, and do not extend the named profile to dynamic paths or infer Missing for a hidden field.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-D1 requires the SDL parser owner's exact literal member/canonical index and EOF evidence, and separate model/query qualification for scoped document binding. Treating wildcard as an ordinary path or conflating quoted "0" with index 0 blocks the route. G1-V does not imply document semantics; leave this native profile disabled without inventing Missing or coercing paths.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use edition-scoped lexer tokens and a charged parse state to create literal-only path syntax for the language-api/binder handoff. Do not import the document model/catalog to inspect actual row shape, resolve path fields or infer their rights. Without complete qualified syntax, refuse before publishing aliases/paths; authoritative data and Missing evidence belong downstream.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

With SDL-D1 parse FROM DOCUMENT orders AS o SELECT o["0"] AS named, o["list"][0] AS first through EOF. Capture distinct member "0" versus zero array index and ordered aliases. Replace [0] with [00] then with a wildcard in separate controls: syntax refusal without descriptor or document access, not a Missing result. Retain exact source/roles and absent provider dispatch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Exact source and dialect boundary (R078) | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L19: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R113 | Review section |
| Recovery | L51: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F842A57D214F2F1FDE0E-BED7DE933A | 39 | evidence_group |
| TEST-F842A57D214F2F1FDE0E-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-D1 tokens, selected edition and budget; output ordered typed path steps with aliases. Keep quoted member "0" distinct from unsigned array slot 0, and refuse leading-zero index spellings or dynamic path interpolation lacking the named grammar. No object fetch while parsing; matching typed step syntax alone cannot prove a valid descriptor or visibility. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Use edition-scoped lexer tokens and a charged parse state to create literal-only path syntax for the language-api/binder handoff. Do not import the document model/catalog to inspect actual row shape, resolve path fields or infer their rights. Without complete qualified syntax, refuse before publishing aliases/paths; authoritative data and Missing evidence belong downstream.; existing IDs TEST-F842A57D214F2F1FDE0E-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: A complete SDL-D1 path can preserve quoted member "0" separately from numeric array slot 0, with ordered aliases. Wildcard, malformed index or stale edition refuses before document or schema access; actual Missing is a later authorized execution result. Discard partial path state and parse the full corrected source under the selected profile rather than shortening the path. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: With SDL-D1 parse FROM DOCUMENT orders AS o SELECT o["0"] AS named, o["list"][0] AS first through EOF. Capture distinct member "0" versus zero array index and ordered aliases. Replace [0] with [00] then with a wildcard in separate controls: syntax refusal without descriptor or document access, not a Missing result. Retain exact source/roles and absent provider dispatch.; existing IDs TEST-F842A57D214F2F1FDE0E-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected document grammar with literal member and positional index steps only.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [mod.contract.md](../../../../samueldb-query/src/language/document/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-F842A57D214F2F1FDE0E-R153-01.** MUST retain quoted key and numeric positional step as distinct syntax tags and preserve their order

**TEST-F842A57D214F2F1FDE0E-R153-01 (NotRun; verifies REQ-F842A57D214F2F1FDE0E-R153-01).** NotRun: parse otherwise equivalent document paths using a quoted zero key and index zero; inspect distinct AST path tags

**REQ-F842A57D214F2F1FDE0E-R153-02.** MUST reject unsupported wildcard or recursive suffix for the full statement, never pass a valid path prefix

**TEST-F842A57D214F2F1FDE0E-R153-02 (NotRun; verifies REQ-F842A57D214F2F1FDE0E-R153-02).** NotRun: append recursive wildcard to a valid literal member path and assert zero complete syntax handoffs

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Consume literal path steps until the recognized projection boundary; recognize member versus index directly from grammar, then require EOF at the statement entry. No continuation may be sent to another parser. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-F842A57D214F2F1FDE0E-R193-01.** Consume literal path steps until the recognized projection boundary; recognize member versus index directly from grammar, then require EOF at the statement entry; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-F842A57D214F2F1FDE0E-R193-01 (NotRun; verifies REQ-F842A57D214F2F1FDE0E-R193-01).** Add an invalid wildcard step after a valid member path; no executable prefix or provider dispatch occurs.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** D1 parser and binder activation.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-D1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Path steps distinguish exact quoted Member from minimal unsigned Index and retain projection aliases, optional predicate and cap. Duplicate aliases invalid, path root must lexically match declared alias; no dynamic path, wildcard or negative index. Output is DocumentPath neutral variant, not K1 PointKV. Bound-field alias/shape remain downstream. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md).

**REQ-F842A57D214F2F1FDE0E-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-F842A57D214F2F1FDE0E-R195-01 (NotRun; verifies REQ-F842A57D214F2F1FDE0E-R195-01).** Parser document_read: Positive parse FROM DOCUMENT orders AS o SELECT o["0"] AS m, o[0] AS i; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM DOCUMENT orders AS o WHERE o["price"] >= DEC "12.30" SELECT o["items"][0]["sku"] AS sku LIMIT 10; negative FROM DOCUMENT orders AS o SELECT o[*] AS x; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/document_read.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-D1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F842A57D214F2F1FDE0E-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/document_read.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F842A57D214F2F1FDE0E-R196-01 (NotRun; verifies REQ-F842A57D214F2F1FDE0E-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/document_read.contract.md membership and scope SDL-D1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-F842A57D214F2F1FDE0E-R237-01: This role MUST preserve literal document root paths with exact quoted Member versus minimal Index; ordered path and output alias, duplicate aliases and foreign roots refuse. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-F842A57D214F2F1FDE0E-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
