---
document_id: "SDB-DOC-4EB88D3A9C45767E34D7"
title: "Contract: crates/languages/samueldb-language-api/src/diagnostics.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 219
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/diagnostics.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/diagnostics.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/diagnostics.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4EB88D3A9C45767E34D7-7F3E86DD5E","REQ-4EB88D3A9C45767E34D7-R153-01","REQ-4EB88D3A9C45767E34D7-R153-02","REQ-4EB88D3A9C45767E34D7-R165-01","REQ-4EB88D3A9C45767E34D7-R168-01","REQ-4EB88D3A9C45767E34D7-R169-01","REQ-4EB88D3A9C45767E34D7-R194-01","REQ-4EB88D3A9C45767E34D7-R219-01"]
test_ids: ["TEST-4EB88D3A9C45767E34D7-822A5B4516","TEST-4EB88D3A9C45767E34D7-E2D51FA9E8","TEST-4EB88D3A9C45767E34D7-9F9797D6C9","TEST-4EB88D3A9C45767E34D7-R153-01","TEST-4EB88D3A9C45767E34D7-R153-02","TEST-4EB88D3A9C45767E34D7-R165-01","TEST-4EB88D3A9C45767E34D7-R168-01","TEST-4EB88D3A9C45767E34D7-R169-01","TEST-4EB88D3A9C45767E34D7-R194-01","TEST-4EB88D3A9C45767E34D7-R219-01"]
referenced_requirement_ids: []
prior_document_sha256: "917a4403e8b2a775fb6282e9a8b848bec40b6ba23f9ec69f3fe6ec5454bbc6a5"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "579cdbac84b2ef98d9bcd231d3660090fe396d6ae30e73b3613f74a1070c711d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4EB88D3A9C45767E34D7-7F3E86DD5E","TEST-4EB88D3A9C45767E34D7-822A5B4516"],"dependency":["TEST-4EB88D3A9C45767E34D7-9F9797D6C9"],"verification":["TEST-4EB88D3A9C45767E34D7-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-4EB88D3A9C45767E34D7-R153-01","test":"TEST-4EB88D3A9C45767E34D7-R153-01","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R153-02","test":"TEST-4EB88D3A9C45767E34D7-R153-02","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R165-01","test":"TEST-4EB88D3A9C45767E34D7-R165-01","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R168-01","test":"TEST-4EB88D3A9C45767E34D7-R168-01","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R169-01","test":"TEST-4EB88D3A9C45767E34D7-R169-01","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R194-01","test":"TEST-4EB88D3A9C45767E34D7-R194-01","status":"NotRun"},{"requirement":"REQ-4EB88D3A9C45767E34D7-R219-01","test":"TEST-4EB88D3A9C45767E34D7-R219-01","status":"Pass"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/diagnostics.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Bounded syntax and mapping diagnostics.

## Behavior and authority
Represent phase, stable code and validated UTF-8 byte span; no statement contents, parameters, credential or private values by default.

## Acceptance
Malformed UTF-8/huge source span returns bounded failure without raw sensitive string.

## Exact source and dialect boundary (R078)

Return structured stable class and checked source span. Protected schema lookup is nondisclosing across denied and absent names. Suggestions may use only independently eligible names, never hidden candidates.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs stable diagnostic class, source generation, optional authorized span and configured cap; output sanitized typed diagnostic or no permitted span. Validate codepoint boundaries against exact source bytes, release temporary source guards on truncation, and do not edit or send source as a side effect. A stale UTF-8 span that uses byte 1 inside a multibyte scalar cannot be reported as a valid range.

## Paired interface R093 · Q01

[Integration rule Q01](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q01) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/frontend.contract.md).

Q01 producer for frontend failure delivery. Construct bounded public category and source-relative span without echoing private label or raw literal; bind span to the same immutable source and validate byte bounds. Fixture: invalid closing quote can carry its valid source location; a stale span from earlier text must not expose bytes from the new input.

## Implementation acceptance R095-QUERY-23

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B23 malformed text safe span. Make one source with valid UTF-8 multibyte codepoint and bounded lexical failure adjacent to it; public range must align with approved buffer/span rules. Control inject range borrowed from a longer prior source; sanitize to allowed category without slicing out-of-range or showing new query literal. Return one diagnostic, no cursor, no partial AST.

## End-to-end schedule R102-L03-3

[Implementation schedule L03](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l03) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#end-to-end-schedule-r102-l03-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#end-to-end-schedule-r102-l03-2). Documentary acceptance only; not executed.

L03 · Step 3 of 3. For L03's malformed source, ensure the bounded diagnostic may refer to SELECT at UTF-8 byte range [35,41) in that exact source only, without echoing source or literal. Replay the same range under an otherwise identical source with a different generation: retain a safe failure category, suppress the span and expose no fragment, executable request or cursor.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Compare the emitted diagnostic with a separately calculated UTF-8 boundary table for the malformed café fixture: SELECT is [35,41), and a different source generation keeps the category but loses the span. The diagnostics owner must submit exact-generation equality and records of both sanitized replies. Block sign-off if the stale reply retains a span, source text, literal, cursor, or executable fragment.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

First agree the bounded public category and source-span contract with the scanner/parser owners. Those owners supply failure category, immutable source identity, attempted offsets and diagnostic grant; only then may the frontend receive a safe source-relative diagnostic. When provenance or UTF-8 boundaries cannot be shown, stop span publication and pass only an approved spanless category.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A bounded category with offsets aligned to the same immutable UTF-8 source may return the approved category and span; a stale generation or mid-code-point offset returns only the safe spanless category. Neither path returns source contents or AST fragments. Drop unusable mappings; retry span validation only using a fresh failure witness for the exact current source, never by clamping stale offsets.

## Master clause reconciliation R117 M15-039

[Pinned master clause M15-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L868-L868) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-039). Reviewed-partial; design only, runtime NotRun.

Propagate syntax failures as bounded categories with spans only when they belong to the exact immutable source and valid UTF-8 boundaries. For stale or unusable span evidence, emit the permitted spanless category without echoing content. Do not turn parse failure into a partial request, empty result or provider fault.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

For an admitted SDL 0.1 read route or any separately qualified SDL profile, require bounded source-bound diagnostic category and span evidence from that frontend before public exposure. G1-V's embedded typed API does not imply a frontend diagnostic service. Unknown source generation or unsafe span blocks its publication; keep an approved spanless category only when the selected route itself is admitted.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the existing neutral source/diagnostic record and the allowed error crate to report bounded failures. Do not import lexer, query, catalog or logging internals to fetch or echo source bytes. The producer proves source generation and span; if identity or a UTF-8 boundary is unavailable, withhold the span and return only the approved safe category.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For malformed SDL-0 FROM `café` WHERE FALSE AND id IS SELECT id, independently count UTF-8 byte span [35,41) for SELECT. Only matching source generation admits this range; a stale generation or midpoint inside é returns approved spanless category. Retain source witness, span classification and actual redacted response, not source excerpts.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-018

**Sdl bounded opaque diagnostic.**

- **Input and exact expected result:** For interrupted admission of a very long tagged integer, return only the approved bounded resource category and source-relative span when valid for the exact generation. The independently calculated report size must not grow with the full payload.
- **Scope, failure and reviewer evidence:** A stale or invalid span becomes a safe spanless diagnostic, not raw digits or mid-UTF-8 bytes. Review sanitized output length, category, source match and zero completed request.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/diagnostics.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L92: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L54: Failure decisions R112 | Review section |
| Recovery | L54: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R122 | Review section |
| Observability | L1: Contract: crates/languages/samueldb-language-api/src/diagnostics.rs | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4EB88D3A9C45767E34D7-7F3E86DD5E | 8 | requirement_group |
| TEST-4EB88D3A9C45767E34D7-822A5B4516 | 11 | evidence_group |
| TEST-4EB88D3A9C45767E34D7-E2D51FA9E8 | 42 | evidence_group |
| TEST-4EB88D3A9C45767E34D7-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Inputs stable diagnostic class, source generation, optional authorized span and configured cap; output sanitized typed diagnostic or no permitted span. Validate codepoint boundaries against exact source bytes, release temporary source guards on truncation, and do not edit or send source as a side effect. A stale UTF-8 span that uses byte 1 inside a multibyte scalar cannot be reported as a valid range. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Represent phase, stable code and validated UTF-8 byte span; no statement contents, parameters, credential or private values by default.; existing IDs REQ-4EB88D3A9C45767E34D7-7F3E86DD5E, TEST-4EB88D3A9C45767E34D7-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Use the existing neutral source/diagnostic record and the allowed error crate to report bounded failures. Do not import lexer, query, catalog or logging internals to fetch or echo source bytes. The producer proves source generation and span; if identity or a UTF-8 boundary is unavailable, withhold the span and return only the approved safe category.; existing IDs TEST-4EB88D3A9C45767E34D7-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R112; L59: A bounded category with offsets aligned to the same immutable UTF-8 source may return the approved category and span; a stale generation or mid-code-point offset returns only the safe spanless category. Neither path returns source contents or AST fragments. Drop unusable mappings; retry span validation only using a fresh failure witness for the exact current source, never by clamping stale offsets. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: For malformed SDL-0 FROM `café` WHERE FALSE AND id IS SELECT id, independently count UTF-8 byte span [35,41) for SELECT. Only matching source generation admits this range; a stale generation or midpoint inside é returns approved spanless category. Retain source witness, span classification and actual redacted response, not source excerpts.; existing IDs TEST-4EB88D3A9C45767E34D7-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4EB88D3A9C45767E34D7-7F3E86DD5E, TEST-4EB88D3A9C45767E34D7-822A5B4516 and existing verification identifiers TEST-4EB88D3A9C45767E34D7-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Stable syntax diagnostic class and checked source generation/span to sanitized structured diagnostic.

Controlling and related design paths: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [frontend.contract.md](frontend.contract.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

### Normative behaviour and paired acceptance

**REQ-4EB88D3A9C45767E34D7-R153-01.** MUST reject a byte span cutting a UTF-8 codepoint rather than adjusting an invalid diagnostic to another source location

**TEST-4EB88D3A9C45767E34D7-R153-01 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R153-01).** NotRun: place a multibyte character at bytes 0–2, propose span starting byte 1 and assert no permitted span is emitted

**REQ-4EB88D3A9C45767E34D7-R153-02.** MUST avoid exposing source or hidden names as default diagnostics and preserve nondisclosing absent/denied class

**TEST-4EB88D3A9C45767E34D7-R153-02 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R153-02).** NotRun: use hidden field name and a nonexistent field name of same shape; compare safe visible class and assert no hidden spelling

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [110-sdl-reference-cases.md](../../../../docs/implementation/110-sdl-reference-cases.md).

**REQ-4EB88D3A9C45767E34D7-R165-01.** Frontend diagnostics MUST bind byte spans to the exact input revision and return a bounded generic diagnostic when the source revision or disclosure grant does not match; do not repair offsets against reformatted text.

**TEST-4EB88D3A9C45767E34D7-R165-01 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R165-01).** NotRun: Use equivalent syntax on two differently spaced UTF-8 inputs and replay first source span against second. Omit that span, keep a typed class, and do not leak the first source text.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-4EB88D3A9C45767E34D7-R168-01.** Diagnostics MUST tie an optional half-open checked UTF-8 byte span to exact immutable source revision and allowed failure phase; no stale span, raw source/literal, credential, hidden catalog hint or forged execution error crosses into diagnostics. Authorized zero-width EOF is allowed at an actual scalar boundary.

**TEST-4EB88D3A9C45767E34D7-R168-01 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R168-01).** NotRun: For source xé, byte 2 inside é or older-source span produces no range; authorized EOF [3,3) may be used, and denied/absent names reveal no hidden hint.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-query/Cargo.toml.contract.md).

**REQ-4EB88D3A9C45767E34D7-R169-01.** Diagnostics MUST bind optional ranges to the exact source view/revision and check start ≤ end ≤ byte length and both UTF-8 boundaries; diagnostic projection may expose only authorized bounded location/code, never borrow or return token bytes, argument names/values, hidden labels or a registered Read. A stale source mapping drops the span without substituting text from its new revision.

**TEST-4EB88D3A9C45767E34D7-R169-01 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R169-01).** NotRun: Use multibyte text and a range slicing into one scalar; diagnostic omits invalid location. Offer exact authorized EOF and old-view range concurrently; only exact current location may be returned, no text or typed values.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Preserve scoped syntax byte spans; owner denial/failure remains its typed redacted disposition, not evidence of name/key existence.

Controlling design references: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](surface/lookup.contract.md) · [key_lookup.contract.md](../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-4EB88D3A9C45767E34D7-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-4EB88D3A9C45767E34D7-R194-01 (NotRun; verifies REQ-4EB88D3A9C45767E34D7-R194-01).** Malformed integer token diagnostic locates source; denied target never echoes protected value or reveals existence.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-4EB88D3A9C45767E34D7-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Private bound range returns only kind, code and offsets for exact authorized source view; no raw token bytes in Debug. sdl0_diagnostic_stale_and_mid_scalar_span_are_excluded passed.

**TEST-4EB88D3A9C45767E34D7-R219-01 (Pass; verifies REQ-4EB88D3A9C45767E34D7-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.
