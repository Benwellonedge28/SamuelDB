---
document_id: "SDB-DOC-14B128F20CC8CE45B8C3"
title: "Contract: crates/languages/samueldb-sdl/src/parser/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/parser/mod.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/mod.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/mod.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-14B128F20CC8CE45B8C3-7F3E86DD5E","REQ-14B128F20CC8CE45B8C3-R153-01","REQ-14B128F20CC8CE45B8C3-R153-02","REQ-14B128F20CC8CE45B8C3-R194-01","REQ-14B128F20CC8CE45B8C3-R197-01","REQ-14B128F20CC8CE45B8C3-R219-01","REQ-14B128F20CC8CE45B8C3-R221-01","REQ-14B128F20CC8CE45B8C3-R236-01","REQ-14B128F20CC8CE45B8C3-R237-01"]
test_ids: ["TEST-14B128F20CC8CE45B8C3-822A5B4516","TEST-14B128F20CC8CE45B8C3-CA0B7888D9","TEST-14B128F20CC8CE45B8C3-9F9797D6C9","TEST-14B128F20CC8CE45B8C3-R153-01","TEST-14B128F20CC8CE45B8C3-R153-02","TEST-14B128F20CC8CE45B8C3-R194-01","TEST-14B128F20CC8CE45B8C3-R197-01","TEST-14B128F20CC8CE45B8C3-R219-01","TEST-14B128F20CC8CE45B8C3-R221-01","TEST-14B128F20CC8CE45B8C3-R236-01","TEST-14B128F20CC8CE45B8C3-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "a75c4d05e7d19642fea2a46f1b3bf5526f48ce007b96fe26676cf53ee7914e1e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "26c7d0044b2ec94b781de7fd4cebd91d17cd2bd106c89f8f29bef2158699db12"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-14B128F20CC8CE45B8C3-7F3E86DD5E","TEST-14B128F20CC8CE45B8C3-822A5B4516"],"dependency":["TEST-14B128F20CC8CE45B8C3-9F9797D6C9"],"verification":["TEST-14B128F20CC8CE45B8C3-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-14B128F20CC8CE45B8C3-R153-01","test":"TEST-14B128F20CC8CE45B8C3-R153-01","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R153-02","test":"TEST-14B128F20CC8CE45B8C3-R153-02","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R194-01","test":"TEST-14B128F20CC8CE45B8C3-R194-01","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R197-01","test":"TEST-14B128F20CC8CE45B8C3-R197-01","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R219-01","test":"TEST-14B128F20CC8CE45B8C3-R219-01","status":"Pass"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R221-01","test":"TEST-14B128F20CC8CE45B8C3-R221-01","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R236-01","test":"TEST-14B128F20CC8CE45B8C3-R236-01","status":"NotRun"},{"requirement":"REQ-14B128F20CC8CE45B8C3-R237-01","test":"TEST-14B128F20CC8CE45B8C3-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/parser/mod.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Parser entry and bounded limits.

## Behavior and authority
Evaluate grammar edition before parse, account recursion/node use, consume EOF and reject unsupported feature; tooling recovery never executes.

## Acceptance
Good prefix followed by unsupported statement cannot yield executable success.

## Exact source and dialect boundary (R078)

Distinguish one checked executable statement, parser failure, and inert editor recovery. An invalid UTF-8 suffix rejects even if token stream up to it was well formed; no outgoing executable plus trailing diagnostic.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input deterministic token stream tied to exact edition and dispatch request; output complete syntax or bounded safe diagnostic. Downselect one grammar from explicit request and authorized capability declaration, not trial dispatch of every parser. A syntactically valid SELECT cannot make a malformed subscription executable through fallback. Require exact consumption and release parser-only grants after transferring accepted owned tree.

## Paired interface R093 · Q03

[Integration rule Q03](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/ast/mod.contract.md).

Q03 consumer of AST construction and owner of parse completion. Dispatch once to selected grammar, require exact EOF and complete shape before calling its qualified AST constructor, and discard buffered fragments on any error. Fixture: valid directory/entry for one grammar yields AST; a trailing semicolon-separated second statement cannot produce completed prefix AST.

## Implementation acceptance R097-LANGUAGE-26

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Dispatch selected SDL-0 exactly once on FROM items SELECT id; and seal one complete AST after EOF. Repeat with two semicolons and unchanged profile: assert one bounded syntax failure, no completed prefix AST, no second dispatch and parser grants released.

## End-to-end schedule R101-L01-3

[Implementation schedule L01](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l01) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#end-to-end-schedule-r101-l01-1) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#end-to-end-schedule-r101-l01-2). Documentary acceptance only; not executed.

L01 · Step 3 of 3. Dispatch the admitted SDL 0.1 lexical stream once and assert one completed read with exact café source spelling, <= predicate and projection id. Independently append ; FROM items SELECT id to raw source and tokenize normally; the selected parser must fail exact EOF and seal no prefix AST. Preserve separate evidence for the façade's prior no-dispatch refusal, this parser's one-dispatch syntax refusal, and no binder/provider calls for either control.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use an external grammar expectation for the completed L01 café identifier, <= operator and id projection. The parser owner must distinguish one dispatch plus EOF refusal for the second statement from the prior lexer façade's zero-dispatch mixed-source refusal. Any sealed prefix AST, binder/provider call or automatic reparse under another profile blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Begin with the lexer façade's complete tokens and the host route owner's explicitly selected grammar, same source identity and scoped grant. Dispatch once, enforce exact EOF, then invoke the AST owner's completed constructor for the chosen role only. Unsupported grammar, residual text or an invalid token extent stops and releases fragments; no alternate parser, binder or qualifying prefix.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

When source, edition and complete token extent match, dispatch the selected grammar once and allow AST sealing after EOF. If mixed-source tokens cannot prove provenance, dispatch never happens; residual text after valid-looking syntax fails after one dispatch. Neither control grants an AST, binder or provider call. Drop private tokens/fragments and restart from a complete freshly validated source, not a salvaged prefix.

## Master clause reconciliation R117 M15-013

[Pinned master clause M15-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L806-L835) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-013). Reviewed-partial; design only, runtime NotRun.

Enforce the master's parser-to-query pipeline as an authority boundary: one selected qualified SDL grammar receives a complete source-bound token stream and seals an inert tree at exact EOF. Binding, optimization and execution belong downstream. Do not try another language after refusal or pass a recovered prefix to the next stage.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Any exposed SDL profile needs the dispatcher owner's matching source/edition token and exact EOF evidence before completed AST construction. Multiple grammar dispatches, accepted prefixes or a binder call on malformed input block native release. Typed G1-V APIs can remain independently available; disable the affected text route rather than selecting a grammar by trial parse.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use verified tokens and the host-selected exact SDL grammar to construct a complete inert AST internally. Do not add the SQL parser, query binder or provider as fallback dependencies, even when a prefix resembles their accepted syntax. If edition, resource grant or exact EOF proof is missing, drop private fragments and return refusal rather than dispatch outside SDL's owning boundary.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For FROM items SELECT id; record one selected SDL-0 dispatch and one seal. Append another statement: exactly one dispatch but no AST. Give the route mixed-source token provenance as separate control: no admitted parser dispatch. Retain route/EOF/source evidence and zero binder access in both rejected attempts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L70: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L54: Failure decisions R114 | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-14B128F20CC8CE45B8C3-7F3E86DD5E | 8 | requirement_group |
| TEST-14B128F20CC8CE45B8C3-822A5B4516 | 11 | evidence_group |
| TEST-14B128F20CC8CE45B8C3-CA0B7888D9 | 42 | evidence_group |
| TEST-14B128F20CC8CE45B8C3-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input deterministic token stream tied to exact edition and dispatch request; output complete syntax or bounded safe diagnostic. Downselect one grammar from explicit request and authorized capability declaration, not trial dispatch of every parser. A syntactically valid SELECT cannot make a malformed subscription executable through fallback. Require exact consumption and release parser-only grants after transferring accepted owned tree. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Evaluate grammar edition before parse, account recursion/node use, consume EOF and reject unsupported feature; tooling recovery never executes.; existing IDs REQ-14B128F20CC8CE45B8C3-7F3E86DD5E, TEST-14B128F20CC8CE45B8C3-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: Use verified tokens and the host-selected exact SDL grammar to construct a complete inert AST internally. Do not add the SQL parser, query binder or provider as fallback dependencies, even when a prefix resembles their accepted syntax. If edition, resource grant or exact EOF proof is missing, drop private fragments and return refusal rather than dispatch outside SDL's owning boundary.; existing IDs TEST-14B128F20CC8CE45B8C3-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: When source, edition and complete token extent match, dispatch the selected grammar once and allow AST sealing after EOF. If mixed-source tokens cannot prove provenance, dispatch never happens; residual text after valid-looking syntax fails after one dispatch. Neither control grants an AST, binder or provider call. Drop private tokens/fragments and restart from a complete freshly validated source, not a salvaged prefix. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: For FROM items SELECT id; record one selected SDL-0 dispatch and one seal. Append another statement: exactly one dispatch but no AST. Give the route mixed-source token provenance as separate control: no admitted parser dispatch. Retain route/EOF/source evidence and zero binder access in both rejected attempts.; existing IDs TEST-14B128F20CC8CE45B8C3-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-14B128F20CC8CE45B8C3-7F3E86DD5E, TEST-14B128F20CC8CE45B8C3-822A5B4516 and existing verification identifiers TEST-14B128F20CC8CE45B8C3-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Grammar entry, bounded complete parse and separate editor recovery.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [mod.contract.md](../ast/mod.contract.md) · [432-r101-end-to-end-schedules-round-four.md](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md).

### Normative behaviour and paired acceptance

**REQ-14B128F20CC8CE45B8C3-R153-01.** MUST require one exact selected grammar and complete EOF, never return an accepted AST with unconsumed invalid bytes

**TEST-14B128F20CC8CE45B8C3-R153-01 (NotRun; verifies REQ-14B128F20CC8CE45B8C3-R153-01).** NotRun: feed valid read followed by malformed UTF-8 byte and assert no accepted AST despite good initial tokenization

**REQ-14B128F20CC8CE45B8C3-R153-02.** MUST account nesting/AST grants during parse and retain a bounded refusal rather than skipping deepest unvalidated expression

**TEST-14B128F20CC8CE45B8C3-R153-02 (NotRun; verifies REQ-14B128F20CC8CE45B8C3-R153-02).** NotRun: exhaust a configured node grant while parsing nested group near EOF, then assert no partially accepted tree and released temporary resources

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

Select key_lookup parser once for explicit K1; unsupported leading shape or mixed source tokens fail.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-14B128F20CC8CE45B8C3-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-14B128F20CC8CE45B8C3-R194-01 (NotRun; verifies REQ-14B128F20CC8CE45B8C3-R194-01).** Two LOOKUP commands produce no sealed AST, one parser dispatch and no point call.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Dispatch only one complete selected procedure parser; no automatic fallback to statement parser of other mode. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-14B128F20CC8CE45B8C3-R197-01.** Parser selection MUST retain private syntax-only scope.

**TEST-14B128F20CC8CE45B8C3-R197-01 (NotRun; verifies REQ-14B128F20CC8CE45B8C3-R197-01).** NotRun: complete procedure sample reaches one private dispatcher, trailing unconsumed source fails whole candidate.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-14B128F20CC8CE45B8C3-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Precheck input and lexical work, iterative depth bound and no secondary frontend. sdl0_checked_depth_resource_and_foreign_ledger and sdl0_refuses_malformed_and_broader_without_lowering passed.

**TEST-14B128F20CC8CE45B8C3-R219-01 (Pass; verifies REQ-14B128F20CC8CE45B8C3-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-14B128F20CC8CE45B8C3-R221-01.** Add separately selected key_lookup module and exact parser export. Existing parser state/scanner/advance/expect and resource/error helpers reused; SDL0 relation path and nesting policy independently selected unchanged.

**TEST-14B128F20CC8CE45B8C3-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-14B128F20CC8CE45B8C3-R236-01: This role MUST preserve selector-controlled module registration, no unconditional admission of other profiles. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-14B128F20CC8CE45B8C3-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-14B128F20CC8CE45B8C3-R237-01: This role MUST preserve conditional role registration and one source graph per selected cell; no extra ordinary or test target. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-14B128F20CC8CE45B8C3-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
