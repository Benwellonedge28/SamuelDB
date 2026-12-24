---
document_id: "SDB-DOC-F6515CD76E8AB0943FF2"
title: "Contract: crates/languages/samueldb-language-api/src/frontend.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 219
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/frontend.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/frontend.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/frontend.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F6515CD76E8AB0943FF2-7F3E86DD5E","REQ-F6515CD76E8AB0943FF2-R153-01","REQ-F6515CD76E8AB0943FF2-R153-02","REQ-F6515CD76E8AB0943FF2-R165-01","REQ-F6515CD76E8AB0943FF2-R167-01","REQ-F6515CD76E8AB0943FF2-R168-01","REQ-F6515CD76E8AB0943FF2-R169-01","REQ-F6515CD76E8AB0943FF2-R194-01","REQ-F6515CD76E8AB0943FF2-R219-01"]
test_ids: ["TEST-F6515CD76E8AB0943FF2-822A5B4516","TEST-F6515CD76E8AB0943FF2-4BFABAB3C1","TEST-F6515CD76E8AB0943FF2-25D4EFB865","TEST-F6515CD76E8AB0943FF2-R153-01","TEST-F6515CD76E8AB0943FF2-R153-02","TEST-F6515CD76E8AB0943FF2-R165-01","TEST-F6515CD76E8AB0943FF2-R167-01","TEST-F6515CD76E8AB0943FF2-R168-01","TEST-F6515CD76E8AB0943FF2-R169-01","TEST-F6515CD76E8AB0943FF2-R194-01","TEST-F6515CD76E8AB0943FF2-R219-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "a5eaf9f13bfbdcc4b05515074bc95b4848673ff9901f8b35cfa1b9fb02c38723"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "77f4dc286ea117c8c70169167ac515bef59a0eec63a0ffe4f80c73a856f9999f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F6515CD76E8AB0943FF2-7F3E86DD5E","TEST-F6515CD76E8AB0943FF2-822A5B4516"],"dependency":["TEST-F6515CD76E8AB0943FF2-25D4EFB865"],"verification":["TEST-F6515CD76E8AB0943FF2-25D4EFB865"]}}
paired_requirement_tests: [{"requirement":"REQ-F6515CD76E8AB0943FF2-R153-01","test":"TEST-F6515CD76E8AB0943FF2-R153-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R153-02","test":"TEST-F6515CD76E8AB0943FF2-R153-02","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R165-01","test":"TEST-F6515CD76E8AB0943FF2-R165-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R167-01","test":"TEST-F6515CD76E8AB0943FF2-R167-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R168-01","test":"TEST-F6515CD76E8AB0943FF2-R168-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R169-01","test":"TEST-F6515CD76E8AB0943FF2-R169-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R194-01","test":"TEST-F6515CD76E8AB0943FF2-R194-01","status":"NotRun"},{"requirement":"REQ-F6515CD76E8AB0943FF2-R219-01","test":"TEST-F6515CD76E8AB0943FF2-R219-01","status":"Pass"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/frontend.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Frontend parse/lower port.

## Behavior and authority
Accept text and bounded syntax grant; return nonexecutable surface request or safe diagnostic. Do not invoke the binder from parser callbacks.

## Acceptance
Test stub cannot acquire storage handles or publish authorization.

## Exact source and dialect boundary (R078)

Admit explicit language ID, edition and capability before lowering. No first-compatible frontend fallback. Graph syntax under another negotiated family refuses without forwarding source to an external connector.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M15-030](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m15-030).

Declare observably complete lowering for each admitted operator, including absence, truth and errors. A frontend unable to represent graph Missing accurately refuses instead of lowering it to SQL IS NULL. Frontend support alone cannot advertise all combinations with remote or accelerated providers.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input HostSelectedLanguage, SourceText and ScopedParseBudget; output UnboundSurfaceRequest or safe parse failure. Validate profile provenance and size before calling injected frontend; do not obtain catalog, storage or effect privileges. Drop parser state after failed request. Fixture: supported SDL-0 SELECT becomes inert request; unknown language/profile never auto-falls back to SQL0.

## Paired interface R093 · Q01

[Integration rule Q01](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q01) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/diagnostics.contract.md).

Q01 consumer of diagnostics. Before returning parse failure, check source identity and bounded span or downgrade to approved spanless category; drop syntax fragments rather than yielding both request and public success. Fixture: correctly scoped syntax error can render; a stale oversized diagnostic must not slice input or echo UTF-8 mid-codepoint.

## Implementation acceptance R097-LANGUAGE-01

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Pin SDL 0.1 read and source S to FROM items SELECT id, returning one inert request tagged S and that selection. Give the selected frontend a failure with a span from source T, or a span ending inside an S UTF-8 code point: assert one bounded spanless diagnostic, zero successful requests and zero catalog, storage or alternate frontend calls.

## End-to-end schedule R101-L03-1

[Implementation schedule L03](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l03) · [Step 2](../../../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#end-to-end-schedule-r101-l03-2) · [Step 3](../../../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#end-to-end-schedule-r101-l03-3). Documentary acceptance only; not executed.

L03 · Step 1 of 3. Admit host-selected SDL-K1 and immutable source LOOKUP ratios KEY $k RETURN VALUE to its qualified frontend under a parse grant. Control: submit the same source under a host with only SDL-0/SQL0 registered and an SDL-K1 feature claim in the body; assert no K1 dispatch, no trial SQL0 and zero successful unbound requests. Record the effective host profile and route counts, not a catalogue-backed resolution.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixture-owned route matrix for LOOKUP ratios KEY $k RETURN VALUE: one inert K1 dispatch when the host enables K1, and zero K1, SDL-0 or SQL0 dispatches under the hostile body claim. The frontend owner must attach the actual effective host profile, dispatch counters and no-catalog trace. Any fallback parser, request or catalogue access on refusal blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Set up the host's frozen profile registry and its injected frontend port before connecting query. The host supplies selected language/edition, exact immutable source and scoped parse grant. Dispatch only to the selected frontend and pass query an inert request or sanitized diagnostic, not both. Missing registry proof, provenance or grant stops dispatch before the frontend sees input.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An exact host-selected registered profile plus matching source and parse grant permits one frontend dispatch yielding either an inert request or a sanitized diagnostic. Unknown edition or conflicting body claim refuses before dispatch, with no alternate parser or catalog call. Release attempt parse state; a fresh host selection or grant can authorize a new attempt, but a failed selection never triggers implicit fallback.

## Master clause reconciliation R118 M29-008

[Pinned master clause M29-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1246-L1246) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m29-008). Reviewed-partial; design only, runtime NotRun.

Require a host-registered exact edition/profile before invoking an injected language frontend. It receives immutable scoped syntax input and returns only an inert request or bounded diagnostic; it cannot obtain provider or catalog/effect privileges from the extension seam. Missing registration does not trigger a fallback parser or auto-install capability.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-0 is an independently selected native read frontend, not implied by embedded G1-V typed execution. Enable only after exact SDL 0.1 registration, scoped parse grant, inert EOF-checked output and separate qualified bind route evidence. Wrong edition, hidden fallback or any provider access from parsing is a red stop; leave the frontend unregistered without disabling the verified typed engine.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The frontend interface can accept the host's externally scoped parse allowance and pass the neutral unbound result or safe error through the existing language-api boundary. Do not add direct dependencies on SDL, query or resource to pick a parser or create budget. The host selects the injected implementation and owns the grant; absent selection or valid allowance refuses without dispatch.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Run identical SDL-0 source FROM items SELECT id with a qualified G1-V typed host twice, once without SDL registration and once with selected SDL edition 0.1. Disabled launch invokes no parser; enabled launch produces one inert source-tagged request, no catalog handle. Retain frozen registry fingerprints and frontend/binder/provider counters separately, rather than using rows as evidence of frontend qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L28: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | L46: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/frontend.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L24: Implementation handoff R085 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L40: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L60: Failure decisions R112 | Review section |
| Recovery | L60: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L72: Release qualification relevance R122 | Review section |
| Observability | L48: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F6515CD76E8AB0943FF2-7F3E86DD5E | 8 | requirement_group |
| TEST-F6515CD76E8AB0943FF2-822A5B4516 | 11 | evidence_group |
| TEST-F6515CD76E8AB0943FF2-4BFABAB3C1 | 48 | evidence_group |
| TEST-F6515CD76E8AB0943FF2-25D4EFB865 | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R085; L29: Input HostSelectedLanguage, SourceText and ScopedParseBudget; output UnboundSurfaceRequest or safe parse failure. Validate profile provenance and size before calling injected frontend; do not obtain catalog, storage or effect privileges. Drop parser state after failed request. Fixture: supported SDL-0 SELECT becomes inert request; unknown language/profile never auto-falls back to SQL0. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Accept text and bounded syntax grant; return nonexecutable surface request or safe diagnostic. Do not invoke the binder from parser callbacks.; existing IDs REQ-F6515CD76E8AB0943FF2-7F3E86DD5E, TEST-F6515CD76E8AB0943FF2-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L79–84, Dependency and authority boundary R126; L83: The frontend interface can accept the host's externally scoped parse allowance and pass the neutral unbound result or safe error through the existing language-api boundary. Do not add direct dependencies on SDL, query or resource to pick a parser or create budget. The host selects the injected implementation and owns the grant; absent selection or valid allowance refuses without dispatch.; existing IDs TEST-F6515CD76E8AB0943FF2-25D4EFB865 | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R112; L65: An exact host-selected registered profile plus matching source and parse grant permits one frontend dispatch yielding either an inert request or a sanitized diagnostic. Unknown edition or conflicting body claim refuses before dispatch, with no alternate parser or catalog call. Release attempt parse state; a fresh host selection or grant can authorize a new attempt, but a failed selection never triggers implicit fallback. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R131; L89: Run identical SDL-0 source FROM items SELECT id with a qualified G1-V typed host twice, once without SDL registration and once with selected SDL edition 0.1. Disabled launch invokes no parser; enabled launch produces one inert source-tagged request, no catalog handle. Retain frozen registry fingerprints and frontend/binder/provider counters separately, rather than using rows as evidence of frontend qualification.; existing IDs TEST-F6515CD76E8AB0943FF2-25D4EFB865 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F6515CD76E8AB0943FF2-7F3E86DD5E, TEST-F6515CD76E8AB0943FF2-822A5B4516 and existing verification identifiers TEST-F6515CD76E8AB0943FF2-25D4EFB865 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Edition-bound frontend input and bounded syntax grant become inert surface request or diagnostic.

Controlling and related design paths: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [diagnostics.contract.md](diagnostics.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-F6515CD76E8AB0943FF2-R153-01.** MUST require an exact registered frontend identity and edition before parser admission, independently of superficially compatible syntax

**TEST-F6515CD76E8AB0943FF2-R153-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R153-01).** NotRun: supply syntax accepted by a different dialect with an unavailable requested edition; assert no other parser invoked

**REQ-F6515CD76E8AB0943FF2-R153-02.** MUST retain distinct Missing and Null requirements; refuse a translation incapable of representing the declared absence semantics

**TEST-F6515CD76E8AB0943FF2-R153-02 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R153-02).** NotRun: submit graph Missing comparison to a frontend only supporting Null and assert no rewritten null predicate

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [100-sql0-goldens-and-conformance.md](../../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-F6515CD76E8AB0943FF2-R165-01.** The frontend MUST refuse an unknown language/edition without probing another frontend. A recognized inert shape MUST NOT imply an enabled query cell or bypass ordinary typed admission.

**TEST-F6515CD76E8AB0943FF2-R165-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R165-01).** NotRun: Request SDL edition 0.9 on text accepted by SQL0 and show no parser fallback; an SDL0 inert statement likewise cannot run merely because syntax succeeds.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Frontend returns inert syntax or diagnostics, not a grant, bound transaction or durable/executed result. Full bounded parsing chooses only explicitly requested grammar.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-F6515CD76E8AB0943FF2-R167-01.** Frontend MUST never fall back to other dialect or convert unsupported request into bound execution.

**TEST-F6515CD76E8AB0943FF2-R167-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R167-01).** NotRun: SQL0 request contains SDL-only FROM form. SQL0 syntax refusal, no alternate parse or authorizer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md).

**REQ-F6515CD76E8AB0943FF2-R168-01.** Frontend MUST borrow only admitted exact source, explicit edition and parse quota, never a Read, owner token, comparator or binder callback. Output bounded owned inert roles and checked optional spans (or an explicitly nonescaping private borrow). Only the host forwards to authorized Query binding under the separately borrowed owner Read.

**TEST-F6515CD76E8AB0943FF2-R168-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R168-01).** NotRun: Drop source arena after owned lowering and bind under genuine Read; unsupported edition activates no binder, storage or alternate-dialect callback.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-query/Cargo.toml.contract.md).

**REQ-F6515CD76E8AB0943FF2-R169-01.** The frontend parse/lower port MUST accept exact admitted checked UTF-8 source view and parse budget and return complete inert narrow tree bound to that same immutable source view, or sanitized failure. Borrowing stays synchronous from host through neutral lowering and Query binding; source-relative references cannot outlive source or substitute a new revision. No host argument values or owner Read/permit travel through the frontend; the host passes them only to the already selected Query binding seam in a separate owner-typed input.

**TEST-F6515CD76E8AB0943FF2-R169-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R169-01).** NotRun: Move an inert tree outside its borrowed source scope, or pair with another same-length source revision: compile-negative or typed refusal. Provide named typed arguments via separate host→Query path and assert no frontend/catalog/provider role observes those runtime argument values.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Select exact profile/edition before tokenization and one sealed neutral result; no retry under SDL-Q0 or SQL.

Controlling design references: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](surface/lookup.contract.md) · [key_lookup.contract.md](../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-F6515CD76E8AB0943FF2-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-F6515CD76E8AB0943FF2-R194-01 (NotRun; verifies REQ-F6515CD76E8AB0943FF2-R194-01).** Foreign profile with valid LOOKUP refuses with zero lexer/provider entries; valid K1 dispatches once.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-F6515CD76E8AB0943FF2-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Exact immutable borrowed source view stores original string identity and checks UTF-8 range bounds. sdl0_diagnostic_stale_and_mid_scalar_span_are_excluded passed for mid-scalar and stale-view exclusions.

**TEST-F6515CD76E8AB0943FF2-R219-01 (Pass; verifies REQ-F6515CD76E8AB0943FF2-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.
