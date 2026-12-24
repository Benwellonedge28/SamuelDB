---
document_id: "SDB-DOC-B0359267D52523BDEC73"
title: "Contract: crates/languages/samueldb-sdl/src/formatter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/formatter.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/formatter.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/formatter.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B0359267D52523BDEC73-51038F76EB","REQ-B0359267D52523BDEC73-R153-01","REQ-B0359267D52523BDEC73-R153-02","REQ-B0359267D52523BDEC73-R165-01","REQ-B0359267D52523BDEC73-R193-01","REQ-B0359267D52523BDEC73-R195-01","REQ-B0359267D52523BDEC73-R196-01","REQ-B0359267D52523BDEC73-R196-02","REQ-B0359267D52523BDEC73-R237-01"]
test_ids: ["TEST-B0359267D52523BDEC73-0021C35443","TEST-B0359267D52523BDEC73-09F73F86A2","TEST-B0359267D52523BDEC73-1D05290986","TEST-B0359267D52523BDEC73-R153-01","TEST-B0359267D52523BDEC73-R153-02","TEST-B0359267D52523BDEC73-R165-01","TEST-B0359267D52523BDEC73-R193-01","TEST-B0359267D52523BDEC73-R195-01","TEST-B0359267D52523BDEC73-R196-01","TEST-B0359267D52523BDEC73-R196-02","TEST-B0359267D52523BDEC73-R237-01"]
referenced_requirement_ids: ["P058"]
prior_document_sha256: "b9bf216defeabf1f6191073befee7e705aca2a342625fcabeb28f6031e8196e7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fc4b92fc2faae9f0aa11f82b81c967674b6ca6f9f38e501dd43428a185b2ab0f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-B0359267D52523BDEC73-51038F76EB","TEST-B0359267D52523BDEC73-0021C35443"],"dependency":["TEST-B0359267D52523BDEC73-1D05290986"],"verification":["TEST-B0359267D52523BDEC73-1D05290986"]}}
paired_requirement_tests: [{"requirement":"REQ-B0359267D52523BDEC73-R153-01","test":"TEST-B0359267D52523BDEC73-R153-01","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R153-02","test":"TEST-B0359267D52523BDEC73-R153-02","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R165-01","test":"TEST-B0359267D52523BDEC73-R165-01","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R193-01","test":"TEST-B0359267D52523BDEC73-R193-01","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R195-01","test":"TEST-B0359267D52523BDEC73-R195-01","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R196-01","test":"TEST-B0359267D52523BDEC73-R196-01","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R196-02","test":"TEST-B0359267D52523BDEC73-R196-02","status":"NotRun"},{"requirement":"REQ-B0359267D52523BDEC73-R237-01","test":"TEST-B0359267D52523BDEC73-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P058 qualified trivia/escaping and canonical format edition"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["SDL-FMT1-Q0-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/formatter.rs

**Revision 044 P058:** [Candidate refinement](../../../../docs/implementation/258-p058-canonical-sdl-formatter.md). Existing authority remains controlling.

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Future grammar-preserving formatter seam.

## Behavior and authority
Round-trip admitted token/AST semantics deterministically and fail unsupported version; no execution, discovery or migration.

## Acceptance
Formatting a valid supported snippet preserves literal/type and plan shape under new parse.

## Exact source and dialect boundary (R078)

Return text only after verified same-edition full reparse with equivalent typed literal meaning, explicit qualifications, case and presentation scale where supported. Do not rewrite invalid input into something executable; do not treat reparse as new authorization.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact source revision, selected grammar, inert validated AST and formatting grant; output proposed bytes or exact-version edits only. Reparse with independently issued context under same edition; compare node shape, token meaning, retained literal lexemes and comment anchors before publication. An escaped or scale-bearing literal may not be normalized into a different source token merely because the value type compares equal. Non-idempotent output or revision mismatch returns no applicable edits.

## Paired interface R092 · Q02

[Integration rule Q02](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q02) · [Counterpart](../../../../crates/languages/samueldb-sdl/src/ast/statement.contract.md).

Q02 consumer of SDL ast/statement. Canonical formatting is syntax-only under the matching edition; preserve literal/identifier semantics and clause/projection order, then emit text only when it can round-trip into equivalent admitted syntax. Fixture: id,label is not rewritten label,id; an unsupported/missing required AST role cannot become a guessed canonical statement.

## Implementation acceptance R094-QUERY-22

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A22 exact semantic parse/format witness. Under same selected supported edition, canonical formatting of inert FROM items SELECT id, name retains ordered projection and round-trips to identical qualified syntax roles while potentially changing whitespace. Parsed fragments marked diagnostic-only must refuse canonical output; record normalized syntax evidence, not runtime equivalence or provider results.

## End-to-end schedule R101-L02-3

[Implementation schedule L02](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l02) · [Step 1](../../../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#end-to-end-schedule-r101-l02-1) · [Step 2](../../../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#end-to-end-schedule-r101-l02-2). Documentary acceptance only; not executed.

L02 · Step 3 of 3. Under the separately enabled SDL-FMT1 candidate, format L02 against A; check independently reparsed same-edition shape, unchanged DEC "1.2300" literal and projection order, and identical bytes on a second format. Record output token-span mapping. Inject candidate bytes DEC "1.23" to exercise rejection despite numeric equality, and request A edits against B as a separate stale-version control; neither yields applicable edits. Record zero catalog reads and zero execution.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Compare the formatter candidate against independently parsed same-edition syntax, original DEC "1.2300" bytes, original projection order and second-pass byte identity. The formatter owner must attach both token maps and the A-to-B stale edit refusal, plus the scale-change refusal despite numeric equality. Any applicable edit for either control, catalog access or execution blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Obtain an EOF-sealed AST, exact original source revision and selected formatting edition under an approved grant before designing any edit. After layout, send the candidate for a same-edition independent reparse and compare ordered syntax, literal lexemes and required anchors before returning text or exact-version edits to the requester. Unverified equivalence, stale revision or unsupported grammar stops edit publication.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An exact-source candidate with same-edition reparse equivalence, preserved lexemes and applicable revision may return proposed text or edits, never execute them. A change from DEC "1.2300" to numerically equal DEC "1.23" or a stale source revision withholds applicable edits and discards private output. Re-run from explicitly selected current source and grant; do not transplant old spans or apply stale edits.

## Master clause reconciliation R119 M51-009

[Pinned master clause M51-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3014-L3014) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m51-009). Reviewed-partial; design only, runtime NotRun.

P058 must preserve the declared grammar/edition on an independent round trip and may not perform a version migration by normalizing literal lexemes or changing scope. Changed or unsupported grammar needs an explicitly versioned migration path; formatting the old syntax under new semantics or applying stale source edits is a refusal.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Enable SDL-FMT1 only with the formatter owner's source-version checks, exact same-edition independent reparse, literal-scale/lexeme preservation and byte-idempotence proof. Stale edits or normalization from DEC "1.2300" to "1.23" block applicable output. G1-V typed operation has no formatter dependency; omit or disable formatting instead of falling back to an unverified layout engine.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use SDL's own grammar and source-scoped parse under its existing resource boundary for an independent round trip; the formatter may return text/edits only. Do not add query, catalog or migration dependencies to infer names, rewrite semantics or apply edits. Source revision and same-edition equivalence belong to formatting validation; where missing, refuse applicable edits rather than consulting live data.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under independently selected SDL-FMT1 format immutable source FROM items WHERE price = DEC "1.2300" SELECT label, id; keep projection order and exact decimal lexeme across independently reparsed output and a byte-identical second pass. Inject "1.23" with equal magnitude and try A's edit against source B: both withheld. Preserve token mapping, source generation, reparse comparison and zero execution trace.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-005

**Sdl exact format roundtrip.**

- **Input and exact expected result:** Under qualified SDL-FMT1 format admitted DEC "100000000000000000000.2300" and independently reparse to the same grammar and identical literal lexeme. A second canonical pass is byte-idempotent.
- **Scope, failure and reviewer evidence:** Even numerically equal DEC "100000000000000000000.23" fails retained-lexeme proof. Do not release edits on changed source or exhausted output budget; record reparse equivalence and applied-edit count of zero on controls.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Scope | Review section |
| Ownership | L10: Behavior and authority | Review section |
| Does not own | L10: Behavior and authority | Review section |
| Requirements | L10: Behavior and authority | Review section |
| Invariants | L60: literal candidate | Review context |
| Dependencies | L50: Build prerequisites and handoff R108 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L20: Implementation handoff R086 | Review section |
| Behaviour | L10: Behavior and authority | Review section |
| Integration | L20: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L95: literal candidate | Review context |
| Determinism | L30: literal candidate | Review context |
| Resource safety | L78: literal candidate | Review context |
| Security | L18: literal candidate | Review context |
| Errors | L56: Failure decisions R112 | Review section |
| Recovery | L56: Failure decisions R112 | Review section |
| Serialization | L1: Contract: crates/languages/samueldb-sdl/src/formatter.rs | Review section |
| Compatibility | L68: Release qualification relevance R123 | Review section |
| Observability | L44: Implementation sign-off evidence R104 | Review section |
| Testing | L13: Acceptance | Review section |
| Acceptance criteria | L13: Acceptance | Review section |
| Traceability | L16: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B0359267D52523BDEC73-51038F76EB | 10 | requirement_group |
| TEST-B0359267D52523BDEC73-0021C35443 | 13 | evidence_group |
| TEST-B0359267D52523BDEC73-09F73F86A2 | 44 | evidence_group |
| TEST-B0359267D52523BDEC73-1D05290986 | 80 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L21–26, Implementation handoff R086; L25: Input exact source revision, selected grammar, inert validated AST and formatting grant; output proposed bytes or exact-version edits only. Reparse with independently issued context under same edition; compare node shape, token meaning, retained literal lexemes and comment anchors before publication. An escaped or scale-bearing literal may not be normalized into a different source token merely because the value type compares equal. Non-idempotent output or revision mismatch returns no applicable […] | Review applicability and completeness |
| Required behaviour | L11–13, Behavior and authority; L12: Round-trip admitted token/AST semantics deterministically and fail unsupported version; no execution, discovery or migration.; existing IDs REQ-B0359267D52523BDEC73-51038F76EB, TEST-B0359267D52523BDEC73-0021C35443 | Review applicability and completeness |
| Ownership/dependency | L75–80, Dependency and authority boundary R126; L79: Use SDL's own grammar and source-scoped parse under its existing resource boundary for an independent round trip; the formatter may return text/edits only. Do not add query, catalog or migration dependencies to infer names, rewrite semantics or apply edits. Source revision and same-edition equivalence belong to formatting validation; where missing, refuse applicable edits rather than consulting live data.; existing IDs TEST-B0359267D52523BDEC73-1D05290986 | Review applicability and completeness |
| Failure/recovery | L57–62, Failure decisions R112; L61: An exact-source candidate with same-edition reparse equivalence, preserved lexemes and applicable revision may return proposed text or edits, never execute them. A change from DEC "1.2300" to numerically equal DEC "1.23" or a stale source revision withholds applicable edits and discards private output. Re-run from explicitly selected current source and grant; do not transplant old spans or apply stale edits. | Review applicability and completeness |
| Acceptance evidence | L81–86, Implementation evidence packet R131; L85: Under independently selected SDL-FMT1 format immutable source FROM items WHERE price = DEC "1.2300" SELECT label, id; keep projection order and exact decimal lexeme across independently reparsed output and a byte-identical second pass. Inject "1.23" with equal magnitude and try A's edit against source B: both withheld. Preserve token mapping, source generation, reparse comparison and zero execution trace.; existing IDs TEST-B0359267D52523BDEC73-1D05290986 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B0359267D52523BDEC73-51038F76EB, TEST-B0359267D52523BDEC73-0021C35443 and existing verification identifiers TEST-B0359267D52523BDEC73-1D05290986 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected edition grammar-preserving presentation and exact reparse, not execution.

Controlling and related design paths: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [258-p058-canonical-sdl-formatter.md](../../../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [statement.contract.md](ast/statement.contract.md).

### Normative behaviour and paired acceptance

**REQ-B0359267D52523BDEC73-R153-01.** MUST produce formatted text only when a complete same-edition reparse preserves typed literal semantics and structural qualifications

**TEST-B0359267D52523BDEC73-R153-01 (NotRun; verifies REQ-B0359267D52523BDEC73-R153-01).** NotRun: format a decimal literal with meaningful scale under supported policy and verify reparsed literal retains required type and coefficient/scale

**REQ-B0359267D52523BDEC73-R153-02.** MUST refuse unsupported or incomplete syntax rather than presenting a partially recovered tree as valid formatted output

**TEST-B0359267D52523BDEC73-R153-02 (NotRun; verifies REQ-B0359267D52523BDEC73-R153-02).** NotRun: give recovered AST missing a required clause closure and assert no success string from canonical formatter

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-B0359267D52523BDEC73-R165-01.** Formatting MUST output only an edition-qualified informational preview whose new text has its own source coordinates, while leaving original parsed immutable provenance and authority unchanged.

**TEST-B0359267D52523BDEC73-R165-01 (NotRun; verifies REQ-B0359267D52523BDEC73-R165-01).** NotRun: Reformat well-formed quoted UTF-8 identifier with altered whitespace and byte locations. Check text behaviour and separate span sets; no executor or scope entitlement invoked.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A formatting pass may change only trivia and grouping in ways validated by the same grammar edition. Keep source-to-output allocation privately staged; if reparse cannot establish equivalent ordered AST/literals, return refusal rather than a misleading canonical string. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [258-p058-canonical-sdl-formatter.md](../../../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-B0359267D52523BDEC73-R193-01.** A formatting pass may change only trivia and grouping in ways validated by the same grammar edition; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-B0359267D52523BDEC73-R193-01 (NotRun; verifies REQ-B0359267D52523BDEC73-R193-01).** Format twice; compare resulting text and typed literals of reparsed AST. Invalid literal or unqualified grammar must not be silently corrected.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P058 qualified trivia/escaping and canonical format edition.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-FMT1-Q0-syntax: A positive, scoped formatter over the already specified SDL-Q0 single-read grammar only. Select existing SDL lib + original nine source roles and formatter.rs; neutral lib original six roles; no extra dependency or target. Parse complete source once before formatting. For this no-comments/no-script grammar, place exactly one U+0020 between consecutive lexical tokens except a comma or terminal semicolon attaches to preceding token; opening parenthesis followed without space and closing parenthesis attached to preceding token; preserve every token exact original bytes including quoted literals/backticks and punctuation, and add one terminal LF. Preserve whether terminal semicolon was present. No comments, other profile, grammar recovery or source mutation. For deterministic span mapping record each token original and formatted UTF-8 byte half-open spans, in lexical order; synthetic whitespace has no original span. Check output capacity before writing each token/space; stage complete output, reparse under same Q0 grammar, compare ordered token kinds/exact token bytes and AST semantic structure excluding source positions, then return complete output and map only after budget/cancel check. If lexical token boundaries change, fail rather than add posthoc semantics. Byte-idempotence by deterministic rule; formatter never opens a database or executes AST.

Formatter module owns deterministic token-span mapping and staged exact-source edit output; full scope and unchanged graph governed by P058. It never applies the returned edit or binds SQL/SDL.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [258-p058-canonical-sdl-formatter.md](../../../../docs/implementation/258-p058-canonical-sdl-formatter.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-B0359267D52523BDEC73-R195-01.** Formatter MUST preserve every lexical token, exact grammar and complete mapped output, with deterministic idempotent layout and no effects.

**TEST-B0359267D52523BDEC73-R195-01 (NotRun; verifies REQ-B0359267D52523BDEC73-R195-01).** Formatter role: run positive layout fixture, compare exact output token byte spans to original spans, ensure synthetic whitespace has no source mapping, reparse and independently verify idempotence. Insufficient final output grant returns no changed text. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/formatter.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-FMT1-Q0-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B0359267D52523BDEC73-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/formatter.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B0359267D52523BDEC73-R196-01 (NotRun; verifies REQ-B0359267D52523BDEC73-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/formatter.contract.md membership and scope SDL-FMT1-Q0-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. sdl-fmt1-q0-syntax -> tests/integration/sdl_editor_and_migration_profiles.rs (relative ../../../../tests/integration/sdl_editor_and_migration_profiles.rs).

Controlling design references: [sdl.md](../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sdl_editor_and_migration_profiles.contract.md](../../../../tests/integration/sdl_editor_and_migration_profiles.contract.md).

**REQ-B0359267D52523BDEC73-R196-02.** crates/languages/samueldb-sdl/src/formatter.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-B0359267D52523BDEC73-R196-02 (NotRun; verifies REQ-B0359267D52523BDEC73-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/sdl_editor_and_migration_profiles.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-B0359267D52523BDEC73-R237-01: This role MUST preserve complete Q0 parse and private charged token layout/map, exact token kinds/bytes and independently reparsed AST structure, output only after work and checked custody; never apply edits. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-B0359267D52523BDEC73-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
