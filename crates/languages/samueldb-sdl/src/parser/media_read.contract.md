---
document_id: "SDB-DOC-4132CAD0A085E8E977FC"
title: "Contract: crates/languages/samueldb-sdl/src/parser/media_read.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/media_read.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/media_read.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/media_read.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4132CAD0A085E8E977FC-R153-01","REQ-4132CAD0A085E8E977FC-R153-02","REQ-4132CAD0A085E8E977FC-R193-01","REQ-4132CAD0A085E8E977FC-R195-01","REQ-4132CAD0A085E8E977FC-R196-01","REQ-4132CAD0A085E8E977FC-R236-01"]
test_ids: ["TEST-4132CAD0A085E8E977FC-BED7DE933A","TEST-4132CAD0A085E8E977FC-0DE88809FB","TEST-4132CAD0A085E8E977FC-R153-01","TEST-4132CAD0A085E8E977FC-R153-02","TEST-4132CAD0A085E8E977FC-R193-01","TEST-4132CAD0A085E8E977FC-R195-01","TEST-4132CAD0A085E8E977FC-R196-01","TEST-4132CAD0A085E8E977FC-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "d8ffe87cf8c773693d205e68ff847e86af49978f713fda378ed2ba97f30dcdf2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d05f99d17ea3a6a83e711a180a5b8f5fcf7a579991e03268087b3327f554719e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-4132CAD0A085E8E977FC-0DE88809FB"],"verification":["TEST-4132CAD0A085E8E977FC-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-4132CAD0A085E8E977FC-R153-01","test":"TEST-4132CAD0A085E8E977FC-R153-01","status":"NotRun"},{"requirement":"REQ-4132CAD0A085E8E977FC-R153-02","test":"TEST-4132CAD0A085E8E977FC-R153-02","status":"NotRun"},{"requirement":"REQ-4132CAD0A085E8E977FC-R193-01","test":"TEST-4132CAD0A085E8E977FC-R193-01","status":"NotRun"},{"requirement":"REQ-4132CAD0A085E8E977FC-R195-01","test":"TEST-4132CAD0A085E8E977FC-R195-01","status":"NotRun"},{"requirement":"REQ-4132CAD0A085E8E977FC-R196-01","test":"TEST-4132CAD0A085E8E977FC-R196-01","status":"NotRun"},{"requirement":"REQ-4132CAD0A085E8E977FC-R236-01","test":"TEST-4132CAD0A085E8E977FC-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Media profile and authoritative source reader"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-MEDIA1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/media_read.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [Multimodal model](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse explicit asset plus revision and supported read selector to EOF. No implicit latest, preview decode, writes or fetch.

## Required acceptance
Unqualified mode, scripts and untyped raw ranges refuse before execution.

## Explicit SDL registry and inert syntax (R079)

Distinguish asset/revision selector from range and source bytes from derived representation. Required pinned revision omission refuses; no adapter substitution of latest asset.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input admitted SDL-MEDIA1 token stream; output exactly one typed selector shape (metadata, byte range or annotation kind) with asset/revision operand slots. Enforce half-open range punctuation and exact end of input; ranges are not evaluated by the parser. A selector without AT REVISION never defaults to current. A parameterized original read binds separately from metadata-only authorization.

## Paired interface R092 · Q03

[Integration rule Q03](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q03) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/media.contract.md).

Q03 producer for language-api/surface/media. Validate one admitted SDL-MEDIA1 statement and EOF, preserving versioned asset/revision, selector and projection role without opening media. Fixture: accepted original-range syntax returns inert range intent; an appended clause or malformed selector does not yield a metadata-only fallback read.

## Implementation acceptance R097-LANGUAGE-24

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to) and assert byte-range selector with ordered half-open endpoint references, no extent proof and no media access. Replace the closing ) with ]: assert syntax refusal, no admitted range and no automatic METADATA request.

## End-to-end schedule R101-L04-1

[Implementation schedule L04](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l04) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/media.contract.md#end-to-end-schedule-r101-l04-2) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/request.contract.md#end-to-end-schedule-r101-l04-3). Documentary acceptance only; not executed.

L04 · Step 1 of 3. Under SDL-MEDIA1 parse READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$lo,$hi) to exact EOF. Record distinct asset, revision and ordered half-open endpoint slots. Replace the range with [$lo,$hi] while preserving the remainder; refuse whole syntax, create no metadata fallback and invoke no asset/revision access.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare the accepted L04 parse against a fixed record with separate asset/revision slots and a BYTES RANGE selector with ordered [lo,hi) roles. The media-read parser owner must record zero data-port calls and full syntactic refusal when only the right delimiter changes to ]. Treat a partial output, guessed revision or METADATA fallback as blocking.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require an accepted SDL-MEDIA1 route and same-edition lexer tokens before reading operand roles. Parse both immutable asset/revision parameter references and exactly one complete selector before handing the EOF-sealed shape to the media surface. A missing revision or invalid range delimiter stops publication; no latest, metadata fallback or media provider call.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete SDL-MEDIA1 original-byte selector with asset, revision and [$lo,$hi) slots yields inert exact roles; omitting AT REVISION or closing the interval with ] yields no selector or partial bytes. Discard private syntax scratch without opening the asset. A retry must provide the full corrected selector under the registered profile, not default to latest or use metadata as a fallback.

## Master clause reconciliation R119 M05-008

[Pinned master clause M05-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L95-L95) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m05-008). Reviewed-partial; design only, runtime NotRun.

For SDL-MEDIA1, binary size is not a parser-imposed semantic ceiling. Preserve ordered half-open byte endpoints as typed parameter references and enforce only the scoped parse budget. The authoritative bind/data layer checks admitted extent, integer representation and output budget before releasing originals; the parser cannot shrink the requested range to fit.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-MEDIA1 requires the SDL parser owner's exact asset and immutable revision role plus unambiguous selector/EOF witness before independent media authorization and extent validation. Omitted revision or a closed-right delimiter accepted as a valid range is a blocker. Binary data support in G1-V is not qualification; leave the profile unavailable without choosing latest or a metadata fallback.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Parse asset/revision slots and one complete media selector from bounded SDL-MEDIA1 tokens. Do not add media model, annotation, storage or connector dependencies to resolve asset metadata or interpret byte extents. Missing revision or malformed selector halts without retained read roles; media surface and qualified binder independently prove scoped representation access.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Parse READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$lo,$hi) as one inert ordered selector. Change ) to ] or remove revision; neither yields metadata or a default latest read. Retain exact roles, EOF and refusal traces with zero asset access, separately from any range validation downstream.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-013

**Sdl media endpoint width.**

- **Input and exact expected result:** For SDL-MEDIA1 preserve BYTES RANGE [$lo,$hi) as distinct typed endpoint references. On a five-byte revision, exact endpoints 2 and 4 can bind with matching original-read grant; substituting 18446744073709551616 must be compared against actual extent before conversion.
- **Scope, failure and reviewer evidence:** No wrap to zero, partial byte result or default metadata. Retain selector/parameter roles, extent check and independent original-open counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L55: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R127 | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L61: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | L6: literal candidate | Review context |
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
| TEST-4132CAD0A085E8E977FC-BED7DE933A | 39 | evidence_group |
| TEST-4132CAD0A085E8E977FC-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input admitted SDL-MEDIA1 token stream; output exactly one typed selector shape (metadata, byte range or annotation kind) with asset/revision operand slots. Enforce half-open range punctuation and exact end of input; ranges are not evaluated by the parser. A selector without AT REVISION never defaults to current. A parameterized original read binds separately from metadata-only authorization. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Parse asset/revision slots and one complete media selector from bounded SDL-MEDIA1 tokens. Do not add media model, annotation, storage or connector dependencies to resolve asset metadata or interpret byte extents. Missing revision or malformed selector halts without retained read roles; media surface and qualified binder independently prove scoped representation access.; existing IDs TEST-4132CAD0A085E8E977FC-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete SDL-MEDIA1 original-byte selector with asset, revision and [$lo,$hi) slots yields inert exact roles; omitting AT REVISION or closing the interval with ] yields no selector or partial bytes. Discard private syntax scratch without opening the asset. A retry must provide the full corrected selector under the registered profile, not default to latest or use metadata as a fallback. | Review applicability and completeness |
| Acceptance evidence | L76–81, Implementation evidence packet R132; L80: Parse READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$lo,$hi) as one inert ordered selector. Change ) to ] or remove revision; neither yields metadata or a default latest read. Retain exact roles, EOF and refusal traces with zero asset access, separately from any range validation downstream.; existing IDs TEST-4132CAD0A085E8E977FC-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted media read syntax with explicit asset/revision and selector.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [153-multimodal-model-and-authority.md](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [media.contract.md](../../../samueldb-language-api/src/surface/media.contract.md).

### Normative behaviour and paired acceptance

**REQ-4132CAD0A085E8E977FC-R153-01.** MUST require the pinned revision operand and do not infer latest from an absent or malformed AT REVISION clause

**TEST-4132CAD0A085E8E977FC-R153-01 (NotRun; verifies REQ-4132CAD0A085E8E977FC-R153-01).** NotRun: omit revision from otherwise admitted metadata selector and assert no complete read syntax

**REQ-4132CAD0A085E8E977FC-R153-02.** MUST preserve half-open range syntax and reject an untyped or mixed annotation/range selector without fetching bytes

**TEST-4132CAD0A085E8E977FC-R153-02 (NotRun; verifies REQ-4132CAD0A085E8E977FC-R153-02).** NotRun: provide a range with missing closing bound before an annotation clause; assert diagnostic and zero asset access

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Require an explicit revision and mode syntactically before returning a selector; do not convert asset name into revision ID. Record selector spans independently for unit diagnostics. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [153-multimodal-model-and-authority.md](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-4132CAD0A085E8E977FC-R193-01.** Require an explicit revision and mode syntactically before returning a selector; do not convert asset name into revision ID; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-4132CAD0A085E8E977FC-R193-01 (NotRun; verifies REQ-4132CAD0A085E8E977FC-R193-01).** Remove revision while keeping a syntactically valid range; no metadata lookup is attempted.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Media profile and authoritative source reader.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-MEDIA1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain asset and explicit revision typed parameter roles and disjoint METADATA, BYTES RANGE or ANNOTATIONS KIND selector. Range is half-open typed parameter reference, never byte arithmetic in syntax. No implicit latest, pathname, URI, decoder, fetch or alternate revision. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [media.contract.md](../../../samueldb-language-api/src/surface/media.contract.md).

**REQ-4132CAD0A085E8E977FC-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-4132CAD0A085E8E977FC-R195-01 (NotRun; verifies REQ-4132CAD0A085E8E977FC-R195-01).** Parser media_read: Positive parse READ MEDIA $asset AT REVISION $rev RETURN ANNOTATIONS KIND note; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to); negative READ MEDIA $asset RETURN METADATA; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/media_read.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-MEDIA1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4132CAD0A085E8E977FC-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/media_read.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4132CAD0A085E8E977FC-R196-01 (NotRun; verifies REQ-4132CAD0A085E8E977FC-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/media_read.contract.md membership and scope SDL-MEDIA1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-4132CAD0A085E8E977FC-R236-01: This role MUST preserve explicit media asset and revision with metadata, annotation kind or half-open bytes range; no implicit latest or media retrieval. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-4132CAD0A085E8E977FC-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
