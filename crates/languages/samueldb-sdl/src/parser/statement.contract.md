---
document_id: "SDB-DOC-F11C5590CA020FD72B68"
title: "Contract: crates/languages/samueldb-sdl/src/parser/statement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/parser/statement.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/statement.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/statement.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F11C5590CA020FD72B68-7F3E86DD5E","REQ-F11C5590CA020FD72B68-R153-01","REQ-F11C5590CA020FD72B68-R153-02","REQ-F11C5590CA020FD72B68-R165-01","REQ-F11C5590CA020FD72B68-R167-01","REQ-F11C5590CA020FD72B68-R168-01","REQ-F11C5590CA020FD72B68-R194-01","REQ-F11C5590CA020FD72B68-R197-01","REQ-F11C5590CA020FD72B68-R219-01","REQ-F11C5590CA020FD72B68-R221-01","REQ-F11C5590CA020FD72B68-R236-01","REQ-F11C5590CA020FD72B68-R237-01"]
test_ids: ["TEST-F11C5590CA020FD72B68-822A5B4516","TEST-F11C5590CA020FD72B68-DE5F64D119","TEST-F11C5590CA020FD72B68-99608A2A07","TEST-F11C5590CA020FD72B68-R153-01","TEST-F11C5590CA020FD72B68-R153-02","TEST-F11C5590CA020FD72B68-R165-01","TEST-F11C5590CA020FD72B68-R167-01","TEST-F11C5590CA020FD72B68-R168-01","TEST-F11C5590CA020FD72B68-R194-01","TEST-F11C5590CA020FD72B68-R197-01","TEST-F11C5590CA020FD72B68-R219-01","TEST-F11C5590CA020FD72B68-R221-01","TEST-F11C5590CA020FD72B68-R236-01","TEST-F11C5590CA020FD72B68-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "9a591fb8cbf390eeb1fb07832986335c52c8e4e9021303ef16a874be4fdcbd6e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e57d17fff5d73b0154f880008aa92e4e2c5891a4df5615f64134829c01fdfb9d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F11C5590CA020FD72B68-7F3E86DD5E","TEST-F11C5590CA020FD72B68-822A5B4516"],"dependency":["TEST-F11C5590CA020FD72B68-99608A2A07"],"verification":["TEST-F11C5590CA020FD72B68-99608A2A07"]}}
paired_requirement_tests: [{"requirement":"REQ-F11C5590CA020FD72B68-R153-01","test":"TEST-F11C5590CA020FD72B68-R153-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R153-02","test":"TEST-F11C5590CA020FD72B68-R153-02","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R165-01","test":"TEST-F11C5590CA020FD72B68-R165-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R167-01","test":"TEST-F11C5590CA020FD72B68-R167-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R168-01","test":"TEST-F11C5590CA020FD72B68-R168-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R194-01","test":"TEST-F11C5590CA020FD72B68-R194-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R197-01","test":"TEST-F11C5590CA020FD72B68-R197-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R219-01","test":"TEST-F11C5590CA020FD72B68-R219-01","status":"Pass"},{"requirement":"REQ-F11C5590CA020FD72B68-R221-01","test":"TEST-F11C5590CA020FD72B68-R221-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R236-01","test":"TEST-F11C5590CA020FD72B68-R236-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R237-01","test":"TEST-F11C5590CA020FD72B68-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/parser/statement.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
SDL-0 read grammar.

## Behavior and authority
Recognize FROM, WHERE, SELECT, ORDER BY and LIMIT in the exact defined order, no mutations or procedures.

## Acceptance
Wrong clause order, batch, unsupported graph/DDL/stream never gets an ordinary request.

## Exact source and dialect boundary (R078)

Parse one entire statement through EOF in selected edition. No valid executable prefix with unsupported tail, fallback dialect retry or editor-recovery execution. Valid document read followed by malformed mutation emits zero executable statements.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedSDL0TokenStream and GrammarProfile; output one inert AST or bounded diagnosis. Parse only the selected entry production, validate exact EOF and reject unsupported variant; never dispatch catalog or execution from parser. On malformed suffix discard even a valid prefix AST. Fixture: one qualified FROM/SELECT read accepted; a second statement or write outside selected profile refuses.

## Paired interface R089 · Q01

[Integration rule Q01](../../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q01) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/lowering.contract.md).

Q01 · Producer for SDL lowering. Emit SDL0ReadAST only after selected profile, clause structure, exact EOF and syntax grant are checked. Preserve projection/parameter occurrence order and exact token roles. On unsupported second statement return diagnosis and no AST; lowering must never see a partial prefix. Fixture: valid one-statement AST reaches lowering once; valid first statement plus extra statement reaches it zero times.

## Implementation acceptance R094-QUERY-20

[Evidence protocol and card register](../../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A20 neutral one-statement test. The selected SDL-0 grammar representation FROM items SELECT id yields one edition-tagged inert AST with no catalog/network calls. Append recognized second statement and fail exact-EOF acceptance without executing the first. Preserve only bounded diagnostic location and original AST counts; no extension to name resolution or extra syntax.

## End-to-end schedule R098-Q01-1

[Implementation schedule Q01](../../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q01) · [Step 2](../../../../../crates/languages/samueldb-sdl/src/lowering.contract.md#end-to-end-schedule-r098-q01-2) · [Step 3](../../../../../crates/samueldb-query/src/validation.contract.md#end-to-end-schedule-r098-q01-3). Documentary acceptance only; not executed.

Q01/1 parse. Fixture native SDL-0 FROM items WHERE enabled SELECT id LIMIT 1, caller explicitly opted in and bound to qualified synthetic local mode. Parse whole text to EOF and pass an edition-tagged immutable AST; valid syntax is not a provider call. Control append a second statement: syntactic refusal, no downstream stage. Evidence records source identity and complete AST count, never a transaction receipt.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For admitted SDL-0 inspect source/edition-tagged AST, final consumed span and downstream bind/provider call count in parser-only fixtures. Independent grammar witness confirms FROM items WHERE enabled SELECT id LIMIT 1 to EOF as one AST. Appended second statement or unsupported suffix must yield no AST/request and zero provider effects; valid-prefix bypass blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Begin with one SDL-0 read route selected by the host and immutable EOF-capable tokens from the lexer façade. Consume one complete FROM/SELECT read with ordered projections and declared ordering/cap clauses, then pass only a successful source-tagged read to AST construction. A second statement or unsupported suffix stops before sealing; no prefix or SQL dispatch.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An EOF-checked SDL-0 FROM items WHERE enabled SELECT id LIMIT 1 yields one source-tagged read intent. A second statement or unsupported suffix yields only a bounded diagnostic and no completed prefix; it cannot turn into an empty read. Release parse grants and fragments, then reparse only corrected whole source under the explicitly selected grammar, without attempting SQL.

## Master clause reconciliation R118 M15-004

[Pinned master clause M15-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L794-L794) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-004). Reviewed-partial; design only, runtime NotRun.

For the existing native SDL-0 relational slice, seal one complete typed-syntax FROM/SELECT statement with its ordered projections and requested cap through EOF. The relational query obligation is not authority to parse joins, writes or multiple commands in that profile. Independent binding pins the relation and checks all named roles.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-0's read surface requires complete EOF, precise allowed clause order and refusal of a mutation or batch tail without exposing a valid prefix for dispatch. If that owner proof is missing, leave the language surface gated, do not reparse in a different edition, and do not infer qualification from the native G1-V typed API.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Accept eligible SDL-0 tokens and charge parse work under the existing resource seam before building a complete inert read statement. Exclude SQL parser, query, schema and storage dependencies for fallback, name lookup or default fields. The completed AST is handed to SDL lowering and shared binding; unavailable grammar/EOF proof leaves no downstream request.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Select SDL 0.1 read and parse FROM items WHERE enabled SELECT id ORDER BY id ASC LIMIT 0; expect one inert read with explicit ordered key and zero-cap roles, not an empty authorized result. Append a second SELECT after the semicolon or submit the same source with only typed G1-V enabled; first refuses after one syntax dispatch and second never dispatches. Retain the source/edition, EOF and route counters plus zero binder/provider effects in the controls.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-008

**Sdl count width.**

- **Input and exact expected result:** Under separately admitted SDL-0 read, compare LIMIT 2 and LIMIT 18446744073709551616. Both have unsigned count syntax; the latter remains exact until policy comparison, never modulo a native word or interpreted as a value literal.
- **Scope, failure and reviewer evidence:** With grant for two rows, only LIMIT 2 can proceed; excessive count refuses before scan rather than silently clipping. Retain count tag, exact policy comparison and actual scan counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L12: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L64: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R085 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R085 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L22: literal candidate | Review context |
| Determinism | L52: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L82: literal candidate | Review context |
| Errors | L54: Failure decisions R114 | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R103 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F11C5590CA020FD72B68-7F3E86DD5E | 8 | requirement_group |
| TEST-F11C5590CA020FD72B68-822A5B4516 | 11 | evidence_group |
| TEST-F11C5590CA020FD72B68-DE5F64D119 | 42 | evidence_group |
| TEST-F11C5590CA020FD72B68-99608A2A07 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R085; L23: Input ScopedSDL0TokenStream and GrammarProfile; output one inert AST or bounded diagnosis. Parse only the selected entry production, validate exact EOF and reject unsupported variant; never dispatch catalog or execution from parser. On malformed suffix discard even a valid prefix AST. Fixture: one qualified FROM/SELECT read accepted; a second statement or write outside selected profile refuses. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Recognize FROM, WHERE, SELECT, ORDER BY and LIMIT in the exact defined order, no mutations or procedures.; existing IDs REQ-F11C5590CA020FD72B68-7F3E86DD5E, TEST-F11C5590CA020FD72B68-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R128; L77: Accept eligible SDL-0 tokens and charge parse work under the existing resource seam before building a complete inert read statement. Exclude SQL parser, query, schema and storage dependencies for fallback, name lookup or default fields. The completed AST is handed to SDL lowering and shared binding; unavailable grammar/EOF proof leaves no downstream request.; existing IDs TEST-F11C5590CA020FD72B68-99608A2A07 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: An EOF-checked SDL-0 FROM items WHERE enabled SELECT id LIMIT 1 yields one source-tagged read intent. A second statement or unsupported suffix yields only a bounded diagnostic and no completed prefix; it cannot turn into an empty read. Release parse grants and fragments, then reparse only corrected whole source under the explicitly selected grammar, without attempting SQL. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R133; L83: Select SDL 0.1 read and parse FROM items WHERE enabled SELECT id ORDER BY id ASC LIMIT 0; expect one inert read with explicit ordered key and zero-cap roles, not an empty authorized result. Append a second SELECT after the semicolon or submit the same source with only typed G1-V enabled; first refuses after one syntax dispatch and second never dispatches. Retain the source/edition, EOF and route counters plus zero binder/provider effects in the controls.; existing IDs TEST-F11C5590CA020FD72B68-99608A2A07 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F11C5590CA020FD72B68-7F3E86DD5E, TEST-F11C5590CA020FD72B68-822A5B4516 and existing verification identifiers TEST-F11C5590CA020FD72B68-99608A2A07 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

SDL-0 exact order of supported read clauses and EOF.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [lowering.contract.md](../lowering.contract.md) · [validation.contract.md](../../../../samueldb-query/src/validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-F11C5590CA020FD72B68-R153-01.** MUST require FROM/WHERE/SELECT/ORDER BY/LIMIT clause ordering as admitted, without rearranging malformed source

**TEST-F11C5590CA020FD72B68-R153-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R153-01).** NotRun: provide LIMIT before required SELECT and assert grammar refusal without normalized AST

**REQ-F11C5590CA020FD72B68-R153-02.** MUST reject appended mutation or procedures under SDL-0 instead of returning a successful first read prefix

**TEST-F11C5590CA020FD72B68-R153-02 (NotRun; verifies REQ-F11C5590CA020FD72B68-R153-02).** NotRun: append a write-form token sequence to a complete SELECT source and inspect zero accepted statements

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [110-sdl-reference-cases.md](../../../../../docs/implementation/110-sdl-reference-cases.md).

**REQ-F11C5590CA020FD72B68-R165-01.** SDL0 statement parsing MUST enforce one whole statement under the exact grammar and preserve explicit primary-key order request and LIMIT role as inert descriptors. Edition/type/authority admission is separate; never lower unsupported new ORDER BY forms into default order.

**TEST-F11C5590CA020FD72B68-R165-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R165-01).** NotRun: Parse valid named ascending ORDER BY and LIMIT 0, then append a statement or DESC; rejected form yields no successful prefix and valid LIMIT 0 does not bypass binding.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Represent fully consumed existing SDL0 syntax, preserving clause nodes for later subset eligibility checks. No second-language parser attempt.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [110-sdl-reference-cases.md](../../../../../docs/implementation/110-sdl-reference-cases.md).

**REQ-F11C5590CA020FD72B68-R167-01.** Parser MUST keep malformed trailing input distinct from valid but later unadmitted Q0 clauses.

**TEST-F11C5590CA020FD72B68-R167-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R167-01).** NotRun: Two semicolon-separated statements refuse whole input; one valid ORDER BY parses but cannot map to first bridge.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Existing grammar carries ORDER BY and LIMIT and optional terminal semicolon, consumed exact EOF. These recognized clause nodes are not admitted by first reference bridge, separately reject after recognizing syntax. Duplicate projection references checked as resolved FieldIds at binding, not by guessing aliases during parse.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [statement.contract.md](../ast/statement.contract.md).

**REQ-F11C5590CA020FD72B68-R168-01.** One complete AST or scoped error only; parser MUST NOT produce a success prefix, suppress clauses, or invoke SQL on an SDL refusal.

**TEST-F11C5590CA020FD72B68-R168-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R168-01).** NotRun: FROM t SELECT a LIMIT 1 gives preserved clause node then unsupported bridge; second statement after separator yields syntax refusal even if first AST valid.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

One selected statement route; FROM remains outside K1 and LOOKUP outside existing SDL-Q0.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-F11C5590CA020FD72B68-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-F11C5590CA020FD72B68-R194-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R194-01).** K1 input to SDL-Q0 and SDL-Q0 input to K1 each refuse rather than fallback.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

P052 already defines PROCEDURE qualified "(" formal ")" RETURNS type PURE "{" RETURN expr ";" "}" EOF as a superset. Narrow local subset only: PROCEDURE main.<bare_name>(<bare_name>: BOOLEAN) RETURNS BOOLEAN PURE { RETURN <bare_name-or-TRUE-or-FALSE>; } EOF. Exactly one nonreserved ASCII bare formal and nonreserved ASCII procedure name, canonical bare identifiers ASCII-folded under existing Doc106 rules, namespace exactly main, keyword matching ASCII-insensitive. ASCII whitespace separators, no comments/quoted identifiers/literals, no LET/CALL/operators/folds/effects/recursive constructs, no optional trailing semicolon in this exact header/block form. Add only needed punctuation "." ":" "(" ")" "{" "}" ";" in this selected lexer mode and lexical keyword PROCEDURE/RETURNS/PURE/RETURN/BOOLEAN/TRUE/FALSE; other accepted bare names cannot be these canonical reserved tokens. Use full UTF-8 validation and complete extent, one single parser route, no fallback. Parser checks formal and return names by canonical exact equality; return references only declared one formal, otherwise Invalid/unsupported selected syntax. Private inert ProcedureFixtureSyntax record contains namespace/name/formal preserved token spans, exact BOOLEAN type tags and return either Formal-slot0 or Boolean literal with source spans, full-source identity. This is a parser/descriptor only; even identity return expression is not evaluated against supplied argument and no PEX1 graph/neutral callable procedure/registry write, invocation, permission or lowering. No output prefix. Charge work for token read and checked comparisons/spans, stage measured token/AST backing and complete result privately under existing Resource/Error owner; fixed node shape but no semantic length cap on checked bare identifiers, actual extent and resource grant govern lengths. Stop/refusal has one typed error/no partial syntax; no allocation after transfer; dispose before releasing charges. Proposed default-off sdl-proc0-syntax SDL-private parser cell, exact existing native library roles src/lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs (eight). No new paths or neutral public procedure variant. Existing SDL direct normal language-api (neutral-sdl0-q0 six source roles, not a live route), Resource and Error through existing g1-v owner support; neutral Language API→Error, Resource→Error, Error→none. 8 SDL +6 neutral+8 Resource+7 Error =29 exact ordinary planned source roles. Zero dev/build/external or other package; no lowering/formatter/model/Query/extension/provider. Existing SDL0 and SDL-W1 typed grammar unaffected; explicit selector mutually exclusive, default absent. Proposed private cfg(test) child tests/integration/sdl_bounded_procedure.rs of parser/statement.rs, relative ../../../../../tests/integration/sdl_bounded_procedure.rs, exact normal graph unchanged, only unit test build adds this source; no independent integration target or public reexport. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-F11C5590CA020FD72B68-R197-01.** Statement parser MUST validate exact local header/formal/return/EOF sequence and include private fixture child only in named cfg(test) selector.

**TEST-F11C5590CA020FD72B68-R197-01 (NotRun; verifies REQ-F11C5590CA020FD72B68-R197-01).** NotRun: statement parser under SDL-PROC0 consumes the exact full UTF-8 declared PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN x; } fixture to EOF and records namespace/name, one Boolean formal and return-name source span. Add a second RETURN or trailing statement; incomplete/extra syntax never produces a valid complete AST, and no registration/PEX1 dispatcher is called. This asserts parser boundary rather than the standalone source fixture harness result.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-F11C5590CA020FD72B68-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Complete FROM optional WHERE SELECT explicit named projection and broader ORDER/LIMIT retained, exact EOF. sdl0_refuses_malformed_and_broader_without_lowering passed.

**TEST-F11C5590CA020FD72B68-R219-01 (Pass; verifies REQ-F11C5590CA020FD72B68-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-F11C5590CA020FD72B68-R221-01.** Existing exact identifier production reused for K1 namespace. Existing SDL0 relation statement and projection grammar remain independently feature-gated. K1 whole lookup production belongs only to key_lookup.

**TEST-F11C5590CA020FD72B68-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-F11C5590CA020FD72B68-R236-01: This role MUST preserve dispatch only the selected profile grammar, source-bound shape allocated only after EOF, precharged buffers retained under original grant. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-F11C5590CA020FD72B68-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-F11C5590CA020FD72B68-R237-01: This role MUST preserve selected typed role registration and shared parser helpers, canonical lexical name comparisons and exact private PROC0 Boolean descriptor, full EOF before final charged buffer. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-F11C5590CA020FD72B68-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
