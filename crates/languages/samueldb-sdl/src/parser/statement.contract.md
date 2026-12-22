---
document_id: "SDB-DOC-F11C5590CA020FD72B68"
title: "Contract: crates/languages/samueldb-sdl/src/parser/statement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 168
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/statement.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/statement.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/statement.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F11C5590CA020FD72B68-7F3E86DD5E","REQ-F11C5590CA020FD72B68-R153-01","REQ-F11C5590CA020FD72B68-R153-02","REQ-F11C5590CA020FD72B68-R165-01","REQ-F11C5590CA020FD72B68-R167-01","REQ-F11C5590CA020FD72B68-R168-01"]
test_ids: ["TEST-F11C5590CA020FD72B68-822A5B4516","TEST-F11C5590CA020FD72B68-DE5F64D119","TEST-F11C5590CA020FD72B68-99608A2A07","TEST-F11C5590CA020FD72B68-R153-01","TEST-F11C5590CA020FD72B68-R153-02","TEST-F11C5590CA020FD72B68-R165-01","TEST-F11C5590CA020FD72B68-R167-01","TEST-F11C5590CA020FD72B68-R168-01"]
referenced_requirement_ids: []
prior_document_sha256: "9a591fb8cbf390eeb1fb07832986335c52c8e4e9021303ef16a874be4fdcbd6e"
source_revision: "Rev145"
coverage_status: "R168 SQL0-Q0 scoped design and separate SDL owner boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f5f435b35bb13e6d934990e023f543a81d353e0853aad428fd5f659d5b8927b7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F11C5590CA020FD72B68-7F3E86DD5E","TEST-F11C5590CA020FD72B68-822A5B4516"],"dependency":["TEST-F11C5590CA020FD72B68-99608A2A07"],"verification":["TEST-F11C5590CA020FD72B68-99608A2A07"]}}
paired_requirement_tests: [{"requirement":"REQ-F11C5590CA020FD72B68-R153-01","test":"TEST-F11C5590CA020FD72B68-R153-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R153-02","test":"TEST-F11C5590CA020FD72B68-R153-02","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R165-01","test":"TEST-F11C5590CA020FD72B68-R165-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R167-01","test":"TEST-F11C5590CA020FD72B68-R167-01","status":"NotRun"},{"requirement":"REQ-F11C5590CA020FD72B68-R168-01","test":"TEST-F11C5590CA020FD72B68-R168-01","status":"NotRun"}]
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
