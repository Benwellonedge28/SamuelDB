---
document_id: "SDB-DOC-C1151595E63C1F316760"
title: "Contract: crates/languages/samueldb-sdl/src/parser/write.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/write.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/write.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/write.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C1151595E63C1F316760-R153-01","REQ-C1151595E63C1F316760-R153-02","REQ-C1151595E63C1F316760-R193-01","REQ-C1151595E63C1F316760-R195-01","REQ-C1151595E63C1F316760-R196-01","REQ-C1151595E63C1F316760-R237-01"]
test_ids: ["TEST-C1151595E63C1F316760-F7A86C685F","TEST-C1151595E63C1F316760-BED7DE933A","TEST-C1151595E63C1F316760-F64E85B391","TEST-C1151595E63C1F316760-R153-01","TEST-C1151595E63C1F316760-R153-02","TEST-C1151595E63C1F316760-R193-01","TEST-C1151595E63C1F316760-R195-01","TEST-C1151595E63C1F316760-R196-01","TEST-C1151595E63C1F316760-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "da6948ebc730e3c8d79a982fd3da2c8574e03d8bdb5f02157d111211ead5c586"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "113cb9f8a478849d30f6c715a7e65fb8cd53820df8737d638efdf9134fdcb57a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-C1151595E63C1F316760-F64E85B391"],"verification":["TEST-C1151595E63C1F316760-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-C1151595E63C1F316760-R153-01","test":"TEST-C1151595E63C1F316760-R153-01","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R153-02","test":"TEST-C1151595E63C1F316760-R153-02","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R193-01","test":"TEST-C1151595E63C1F316760-R193-01","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R195-01","test":"TEST-C1151595E63C1F316760-R195-01","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R196-01","test":"TEST-C1151595E63C1F316760-R196-01","status":"NotRun"},{"requirement":"REQ-C1151595E63C1F316760-R237-01","test":"TEST-C1151595E63C1F316760-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"W1 exact grammar, guard binder and staged atomic effect"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-W1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/write.rs

**Proposed Safe Rust source; design only.** Owner: sdl. [SDL-W1 grammar](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Boundary
Parse the complete opted-in SDL-W1 grammar, restricted arithmetic and key-targeted guards, with exact EOF.

## Acceptance
Unsupported range, nesting, mixed DDL and statement suffix refuse before preparation.

## Profile-specific parsing and typed binding (R082)

Dispatch only an admitted SDL-W1 request to either CREATE COLLECTION or a nonempty TRANSACTION block; require the internal semicolon after every mutation and at most one optional top-level semicolon followed by EOF. Capture key-target equality separately from the optional parenthesized guard; retain ordered assignments and source spans for binder validation without resolving IDs. Fixture: DELETE followed by an unparenthesized residual OR or by a SELECT suffix yields no preparable prefix.

## Implementation handoff R087

[Build order and qualification evidence](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedSDLWriteTokens and explicit write grammar version; output one inert structured write request, no mutation. Verify complete syntax and EOF prior to shared command binder, keeping assertions/key roles explicit. On unsupported trailing clause discard partial parse. Fixture: one admitted write grammar form yields an AST only; concatenated second operation cannot execute valid prefix.

## Paired interface R093 · Q07

[Integration rule Q07](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q07) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/write.contract.md).

Q07 producer for language-api/surface/write via inert AST/lowering. Check registered effect kind, complete statement and explicit roles before handoff; syntax may name an action but never enters transaction or effect ports. Fixture: valid singular write hands off once; trailing second write cannot issue either request.

## Implementation acceptance R097-LANGUAGE-33

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; assert an ordered single mutation, exact key equality and separate parenthesized guard. Delete only the mutation's internal semicolon: assert syntax refusal before preparation, even though the optional outer semicolon remains.

## End-to-end schedule R102-L04-1

[Implementation schedule L04](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l04) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/ast/write.contract.md#end-to-end-schedule-r102-l04-2) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/write.contract.md#end-to-end-schedule-r102-l04-3). Documentary acceptance only; not executed.

L04 · Step 1 of 3. With SDL-W1 enabled, parse TRANSACTION { UPDATE items SET note = NULL WHERE id = $key; }; to exact EOF. Record ordered one-mutation block, explicit NULL assignment and separate point target. Remove the internal semicolon; require whole-statement refusal with zero AST handoff and no effects regardless of the outer semicolon.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use the hand-listed L04 transaction shape with one mutation, explicit NULL and the $key point target, and count its required internal semicolon separately from the optional outer one. The write parser owner must capture AST handoff only for the complete baseline. Deleting only the inner semicolon must produce refusal, no partial AST and no effect call, or approval is blocked.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Start only after explicit SDL-W1 admission and receipt of complete edition-scoped tokens. Parse one CREATE or nonempty ordered mutation block with required mutation separators, point equality and independent guard, and seal exact EOF before handing off to write AST construction. Missing separator, unrelated tail or mixed operation block prevents a write AST, preparation or effect.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A complete selected SDL-W1 block with internal semicolons and exact EOF may yield one inert ordered mutation AST. Missing internal separator or appended unrelated statement refuses the entire source; retain only a bounded diagnostic, no prefix AST, write reservation or replay identity. Drop parser scratch; retry after supplying corrected whole source under valid selection, not by stripping the rejected suffix.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat arithmetic syntax in SDL-W1 separately from row targeting: an assignment may use only one binary addition or subtraction of admitted scalars, and a guard only refines the retained primary-key equality through its required parentheses. Another operator or unparenthesized OR is not an expanded update predicate and must leave no complete write AST.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-W1 release requires exact parser evidence for CREATE or a complete nonempty transaction block, per-mutation separators and EOF; separate catalog/transaction authorities are mandatory. A valid-looking mutation prefix, syntax-only effect handles or false terminal receipts block release. G1-V typed writes or a D1C writer do not qualify this parser; leave native write admission disabled.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Create complete SDL-W1 syntax from bounded selected tokens using the approved language-api/error/resource crate edges only. Do not import catalog, storage or transactions to resolve key, create schema or prepare writes in the parser. Missing internal semicolon, extra statement or unavailable profile stops before AST sealing and cannot mint a mutation identity.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-W1 parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; as one key equality plus independent guard, not a range write. Remove the required internal semicolon or append a second statement; both refuse at syntax before any prepare. Retain exact token extent and inert shape/dispatch counter separately from qualified binder and transaction authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L69: Dependency and authority boundary R128 | Review section |
| Does not own | L5: Boundary | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L37: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R087 | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Implementation handoff R087 | Review section |
| Concurrency | L67: literal candidate | Review context |
| Scalability | L55: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L55: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C1151595E63C1F316760-F7A86C685F | 8 | evidence_group |
| TEST-C1151595E63C1F316760-BED7DE933A | 39 | evidence_group |
| TEST-C1151595E63C1F316760-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R087; L20: Input AdmittedSDLWriteTokens and explicit write grammar version; output one inert structured write request, no mutation. Verify complete syntax and EOF prior to shared command binder, keeping assertions/key roles explicit. On unsupported trailing clause discard partial parse. Fixture: one admitted write grammar form yields an AST only; concatenated second operation cannot execute valid prefix. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Create complete SDL-W1 syntax from bounded selected tokens using the approved language-api/error/resource crate edges only. Do not import catalog, storage or transactions to resolve key, create schema or prepare writes in the parser. Missing internal semicolon, extra statement or unavailable profile stops before AST sealing and cannot mint a mutation identity.; existing IDs TEST-C1151595E63C1F316760-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: A complete selected SDL-W1 block with internal semicolons and exact EOF may yield one inert ordered mutation AST. Missing internal separator or appended unrelated statement refuses the entire source; retain only a bounded diagnostic, no prefix AST, write reservation or replay identity. Drop parser scratch; retry after supplying corrected whole source under valid selection, not by stripping the rejected suffix. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Under SDL-W1 parse TRANSACTION { DELETE FROM items WHERE id = $k AND (enabled); }; as one key equality plus independent guard, not a range write. Remove the required internal semicolon or append a second statement; both refuse at syntax before any prepare. Retain exact token extent and inert shape/dispatch counter separately from qualified binder and transaction authority.; existing IDs TEST-C1151595E63C1F316760-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL-W1 complete create or atomic transaction syntax with guarded mutations.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [write.contract.md](../../../samueldb-language-api/src/surface/write.contract.md).

### Normative behaviour and paired acceptance

**REQ-C1151595E63C1F316760-R153-01.** MUST require internal semicolon per mutation and exact permitted top-level termination, refusing valid prefix on malformed suffix

**TEST-C1151595E63C1F316760-R153-01 (NotRun; verifies REQ-C1151595E63C1F316760-R153-01).** NotRun: give a two-mutation block missing second terminator and verify zero complete transaction candidates

**REQ-C1151595E63C1F316760-R153-02.** MUST preserve equality key target and separately parenthesized guard, refusing unsupported residual syntax without preparation

**TEST-C1151595E63C1F316760-R153-02 (NotRun; verifies REQ-C1151595E63C1F316760-R153-02).** NotRun: supply DELETE with unparenthesized residual OR after key-target and verify parser returns no preparable write shape

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Return one complete CreateCollection or atomic-block AST only after matching the terminal delimiters and EOF. Guarded operations may not escape the atomic block into standalone effects. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-C1151595E63C1F316760-R193-01.** Return one complete CreateCollection or atomic-block AST only after matching the terminal delimiters and EOF; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-C1151595E63C1F316760-R193-01 (NotRun; verifies REQ-C1151595E63C1F316760-R193-01).** Valid first mutation followed by missing closing delimiter emits no prepared command.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** W1 exact grammar, guard binder and staged atomic effect.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-W1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain mutually exclusive CreateCollection or complete Transaction block AST, ordered field declarations/mutations/assignments and point guards, typed lexical literals, enclosing spans. No DDL/data mixing, nested transactions, unqualified range mutation, partial execution or effect identity. Lower as neutral inert write request only. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [112-sdl-w1-write-grammar-and-catalog.md](../../../../../docs/implementation/112-sdl-w1-write-grammar-and-catalog.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [write.contract.md](../../../samueldb-language-api/src/surface/write.contract.md).

**REQ-C1151595E63C1F316760-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-C1151595E63C1F316760-R195-01 (NotRun; verifies REQ-C1151595E63C1F316760-R195-01).** Parser write: Positive parse TRANSACTION { DELETE FROM items WHERE id = INT "1"; }; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY, label TEXT NOT NULL }; negative TRANSACTION { DELETE FROM items WHERE id = INT "1";; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/write.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-W1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C1151595E63C1F316760-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/write.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C1151595E63C1F316760-R196-01 (NotRun; verifies REQ-C1151595E63C1F316760-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/write.contract.md membership and scope SDL-W1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-C1151595E63C1F316760-R237-01: This role MUST preserve mutually exclusive create relation descriptor or complete transaction block, typed lexical values, assignments with optional binary +/- and point-equality guards; inert exact source only. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-C1151595E63C1F316760-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
