---
document_id: "SDB-DOC-5B2F117C795697EFE619"
title: "Rust contract: crates/samueldb-query/src/language/sql/parser.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/sql/parser.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/sql/parser.contract.md"
implementation_path: "crates/samueldb-query/src/language/sql/parser.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5B2F117C795697EFE619-9E73E878F3","REQ-5B2F117C795697EFE619-53D0C7ED15","REQ-5B2F117C795697EFE619-R153-01","REQ-5B2F117C795697EFE619-R153-02","REQ-5B2F117C795697EFE619-R168-01","REQ-5B2F117C795697EFE619-R170-01","REQ-5B2F117C795697EFE619-R218-01","REQ-5B2F117C795697EFE619-R221-01"]
test_ids: ["TEST-5B2F117C795697EFE619-2B1D6194EB","TEST-5B2F117C795697EFE619-9FC8F8A341","TEST-5B2F117C795697EFE619-FCECD3959D","TEST-5B2F117C795697EFE619-R153-01","TEST-5B2F117C795697EFE619-R153-02","TEST-5B2F117C795697EFE619-R168-01","TEST-5B2F117C795697EFE619-R170-01","TEST-5B2F117C795697EFE619-R218-01","TEST-5B2F117C795697EFE619-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "748083054f88f87157d7b73a483d2b9d9aa0c9c29f88cea81d0195c86ebb79e2"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "32fb244007d8985d569ce4d09a2eea5dcb25fc0278c2899d514651009a9ee4e0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5B2F117C795697EFE619-9E73E878F3","REQ-5B2F117C795697EFE619-53D0C7ED15"],"dependency":["TEST-5B2F117C795697EFE619-FCECD3959D"],"verification":["TEST-5B2F117C795697EFE619-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-5B2F117C795697EFE619-R153-01","test":"TEST-5B2F117C795697EFE619-R153-01","status":"NotRun"},{"requirement":"REQ-5B2F117C795697EFE619-R153-02","test":"TEST-5B2F117C795697EFE619-R153-02","status":"NotRun"},{"requirement":"REQ-5B2F117C795697EFE619-R168-01","test":"TEST-5B2F117C795697EFE619-R168-01","status":"NotRun"},{"requirement":"REQ-5B2F117C795697EFE619-R170-01","test":"TEST-5B2F117C795697EFE619-R170-01","status":"NotRun"},{"requirement":"REQ-5B2F117C795697EFE619-R218-01","test":"TEST-5B2F117C795697EFE619-R218-01","status":"Pass"},{"requirement":"REQ-5B2F117C795697EFE619-R221-01","test":"TEST-5B2F117C795697EFE619-R221-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/language/sql/parser.rs

**SQL0 seam:** Recognize only SQL0 grammar and require complete EOF before proceeding. Unsupported forms cannot run a valid prefix. [SQL0 design](../../../../../docs/implementation/97-sql0-dialect-and-entry.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/sql/parser.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded UTF-8 input and profile grammar → typed tokens or parse tree with spans

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply deterministic grammar and work/depth budget; no evaluation, loading code or effects

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidSyntax or ResourceExhausted with safe bounds

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Truncated token, invalid encoding and nesting overflow return scoped parser failures
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact binary SQL set operations (R077)

SQL-SET1 admits one explicitly parenthesized binary operation between qualified SELECT operands: UNION, INTERSECT or EXCEPT with optional ALL, default DISTINCT. Refuse chains, implicit precedence, operand ORDER/LIMIT and unsupported pagination before executing any operand or valid prefix.

## Profile-specific parsing and typed binding (R082)

For SQL0 parse NOT above AND above OR and left-associate binary Boolean chains with bounded nesting; do not accept scalar parentheses as general operand syntax or chain comparisons. Exact EOF follows the optional single terminator. Fixture: a=b=c and a valid SELECT followed by another statement both refuse in SQL0, without accidentally invoking SQL-SET1 or producing an executable prefix.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedSql0Tokens and ParseGrant; output one unbound read AST. Parse allowed single base-relation grammar with predicate precedence, optional limit and optional final semicolon, then require EOF. Drop AST on unsupported suffix without binding or calling providers. Fixture: SELECT id FROM items ORDER BY id ASC accepted; appended second statement or DESC refuses.

## Paired interface R091 · J01

[Integration rule J01](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j01) · [Counterpart](../../../../../crates/samueldb-query/src/language/sql/lexer.contract.md).

J01 consumer of SQL lexer. Require complete admission-tagged tokens, retain quoted identifier and exact operand syntax, then require single statement plus EOF before emitting AST. Reject incomplete/mismatched streams without provider call. Fixture: a valid quoted identifier with doubled quote keeps its exact spelling; valid first statement followed by another is not executable.

## Implementation acceptance R097-QUERY-20

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D20 EOF after optional semicolon. Qualified SELECT id FROM t; closes precisely at EOF and yields one inert AST. Append a recognized extra SELECT after semicolon and require UnsupportedSql/no request (not valid first prefix with warning). Record AST count 1 vs 0 and zero catalog/provider calls in both parse-only fixtures.

## End-to-end schedule R099-Q01-2

[Implementation schedule Q01](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q01) · [Step 1](../../../../../crates/samueldb-query/src/language/sql/lexer.contract.md#end-to-end-schedule-r099-q01-1) · [Step 3](../../../../../crates/samueldb-query/src/language/sql/ast.contract.md#end-to-end-schedule-r099-q01-3). Documentary acceptance only; not executed.

Q01/2 complete grammar. Consume same-edition full token stream from Q01 and require one admitted statement through EOF after optional semicolon. Control append another SELECT after semicolon with lexically valid tokens: parser refuses no AST despite valid first prefix. On private failure release temporary parse state; no catalog bind or effect branch.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Measure complete bounded AST count, consumed terminal token and safe diagnosis span for selected SQL0 one-read fixture with optional semicolon and lexically valid appended second statement. Independent grammar checker expects exactly one AST only at accepted EOF; any emitted valid prefix on the second-statement refusal, execution/bind during parsing, or out-of-source diagnostic span blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume complete approved SQL0 lexical stream, reserve bounded parse state and validate one permitted read through exact EOF before emitting inert AST. Structural failure maps to safe bounded diagnostic without catalog or execution access; discard partial invariant. No broad vendor grammar import, listener, inferred write authority or alternate dialect on rejected suffix.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

One admitted statement with optional terminal semicolon and exact EOF emits one inert AST. A second lexical-valid statement after semicolon or incomplete predicate returns bounded syntax/unsupported diagnosis, zero AST execution and freed private parse stack. Retry only corrected complete statement in selected edition; do not run valid prefix, concatenate request effects or recover by accepting incomplete bound shape.

## Master clause reconciliation R118 M15-014

[Pinned master clause M15-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L839-L839) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-014). Reviewed-partial; design only, runtime NotRun.

Admit only the named SQL-J1 join grammar through its separately registered route and preserve ordered left/right relation and join-key roles to EOF. SQL0 cannot repair the request by projecting one side or ignoring the join. Shared binding, not syntax, resolves same-snapshot rights and exact join-key semantics.

## Release qualification relevance R125

[Named release boundaries](../../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later explicit SQL0 parser with independently guarded executor/binder, no release prerequisite for typed G1-V. Require exact-EOF and one-statement grammar proof, bounded diagnostics/cancel budget and zero execution for valid-prefix-plus-tail control. Until qualified refuse SQL request before dispatch; do not recover into partially executable AST or imply DDL/joins.

## Dependency and authority boundary R130

[Complete boundary register](../../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Accept exact admitted-byte token stream and bounded grammar/resource allowance from internal lexer. Parser returns one inert SQL0 read tree only after exact EOF; authoritative typed bind, catalog scope and policy are downstream owners, not direct parser dependencies. Unsupported form or lexical gap refuses and releases shape scratch, with no valid-prefix execution, provider introspection or fallback through different frontend.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

With SQL-J1 explicitly selected parse SELECT l.id, r.id FROM left_items AS l LEFT JOIN right_items AS r ON l.code = r.code AND (r.active) WHERE l.active LIMIT 0. Assert separate ON residual/WHERE and ordered roles; SQL0 selection, third relation or trailing statement cannot qualify this AST. Retain exact EOF and grammar/role traces with zero source reads for all parser controls.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-021

**Sql join post width.**

- **Input and exact expected result:** Select independent SQL-J1 and parse SELECT l.id, r.id FROM left_items AS l LEFT JOIN right_items AS r ON l.code = r.code LIMIT 18446744073709551616. Preserve LEFT roles and exact unsigned cap; grammar admission alone is not resource or row entitlement.
- **Scope, failure and reviewer evidence:** SQL0 selection must refuse the join; under admitted J1 a two-row grant must refuse the oversized cap before scan. Retain grammar dispatch and exact pre-narrowing budget witness separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L25: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5B2F117C795697EFE619-9E73E878F3 | 14 | requirement_group |
| REQ-5B2F117C795697EFE619-53D0C7ED15 | 19 | requirement_group |
| TEST-5B2F117C795697EFE619-2B1D6194EB | 24 | evidence_group |
| TEST-5B2F117C795697EFE619-9FC8F8A341 | 61 | evidence_group |
| TEST-5B2F117C795697EFE619-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Input AdmittedSql0Tokens and ParseGrant; output one unbound read AST. Parse allowed single base-relation grammar with predicate precedence, optional limit and optional final semicolon, then require EOF. Drop AST on unsupported suffix without binding or calling providers. Fixture: SELECT id FROM items ORDER BY id ASC accepted; appended second statement or DESC refuses. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Apply deterministic grammar and work/depth budget; no evaluation, loading code or effects; existing IDs REQ-5B2F117C795697EFE619-9E73E878F3, REQ-5B2F117C795697EFE619-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Accept exact admitted-byte token stream and bounded grammar/resource allowance from internal lexer. Parser returns one inert SQL0 read tree only after exact EOF; authoritative typed bind, catalog scope and policy are downstream owners, not direct parser dependencies. Unsupported form or lexical gap refuses and releases shape scratch, with no valid-prefix execution, provider introspection or fallback through different frontend.; existing IDs TEST-5B2F117C795697EFE619-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: One admitted statement with optional terminal semicolon and exact EOF emits one inert AST. A second lexical-valid statement after semicolon or incomplete predicate returns bounded syntax/unsupported diagnosis, zero AST execution and freed private parse stack. Retry only corrected complete statement in selected edition; do not run valid prefix, concatenate request effects or recover by accepting incomplete bound shape. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: With SQL-J1 explicitly selected parse SELECT l.id, r.id FROM left_items AS l LEFT JOIN right_items AS r ON l.code = r.code AND (r.active) WHERE l.active LIMIT 0. Assert separate ON residual/WHERE and ordered roles; SQL0 selection, third relation or trailing statement cannot qualify this AST. Retain exact EOF and grammar/role traces with zero source reads for all parser controls.; existing IDs TEST-5B2F117C795697EFE619-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5B2F117C795697EFE619-9E73E878F3, REQ-5B2F117C795697EFE619-53D0C7ED15 and existing verification identifiers TEST-5B2F117C795697EFE619-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded admitted SQL0 token stream and parse grant → one inert complete AST.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [lexer.contract.md](lexer.contract.md) · [ast.contract.md](ast.contract.md).

### Normative behaviour and paired acceptance

**REQ-5B2F117C795697EFE619-R153-01.** MUST require entire statement and exact EOF before producing successful AST

**TEST-5B2F117C795697EFE619-R153-01 (NotRun; verifies REQ-5B2F117C795697EFE619-R153-01).** NotRun: Parse SELECT id FROM items ORDER BY id ASC; then append second SELECT after semicolon; first succeeds, second refuses before binding.

**REQ-5B2F117C795697EFE619-R153-02.** MUST refuse unsupported order direction or incomplete predicate rather than running valid prefix

**TEST-5B2F117C795697EFE619-R153-02 (NotRun; verifies REQ-5B2F117C795697EFE619-R153-02).** NotRun: Try SELECT id FROM items ORDER BY id DESC under admitted SQL0 and dangling WHERE; assert no executable AST or provider invocation.

### Applicability and remaining decisions

SQL0 grammar only, no catalog or typed semantic admission.

**Open before D4:** Real grammar and bounded parse stack fixture remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Candidate SQL0-Q0 only. Preserve broader SQL0 grammar/profile and all Q0 runtime and owner contracts unchanged; no activation, format change or new crate edge. SQL0-Q0 classifies a second statement or semicolon after first statement termination as SyntaxError at the first trailing token, without changing the native broader SQL0 rule.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [100-sql0-goldens-and-conformance.md](../../../../../docs/implementation/100-sql0-goldens-and-conformance.md).

**REQ-5B2F117C795697EFE619-R168-01.** The parser MUST consume the whole token stream, including any single optional final semicolon and EOF, and preserve left-associated AND/OR with tighter NOT and unchained comparisons. Missing expected token spans the current token or empty EOF; recognized out-of-scope forms receive bounded UnsupportedSql under doc97, incomplete supported forms SyntaxError; budget failure does not become EOF.

**TEST-5B2F117C795697EFE619-R168-01 (NotRun; verifies REQ-5B2F117C795697EFE619-R168-01).** NotRun: Compare SELECT x FROM t WHERE NOT x = 1 AND y IS NOT NULL OR z = 3; and a second semicolon plus read, then WHERE ending after AND. Retain reference grouping in first, refuse batch without prefix in second, report SyntaxError at EOF in third.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [103-sqlj1-plan-parity-and-failures.md](../../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md).

**REQ-5B2F117C795697EFE619-R170-01.** The single Query SQL parser MUST recognize complete SQL-J1 input with mandatory AS aliases, qualified opposite-role ON equality shape, parenthesized optional residual, distinct WHERE, and exact optional semicolon/EOF. Preserve parsed broader clauses if valid; malformed trailing input cannot be accepted as an eligible local prefix.

**TEST-5B2F117C795697EFE619-R170-01 (NotRun; verifies REQ-5B2F117C795697EFE619-R170-01).** NotRun: Parse LEFT JOIN followed by ON l.k=r.k AND (r.ok) WHERE l.id>0. Then remove residual closing parenthesis or append a second statement; refuse both malformed whole inputs without a plan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — selected SQL0-Q0 syntax implementation

**REQ-5B2F117C795697EFE619-R218-01.** Whole-input parse MUST use deterministic iterative operator and node stacks with checked upper bounds derived from inspected token count, charge work before lexical passes and reductions, and enforce host resource NestingDepth for syntactic/operator nesting and actual expression depth. Consume optional single terminator and exact EOF; first trailing token after a terminator is SyntaxError, even if later input is malformed. Complete broader syntax is retained and only then classified unsupported by eligibility. Precedence NOT > AND > OR with left-associated binary chains; no scalar parentheses, chained comparisons, recovery or fallback.

**TEST-5B2F117C795697EFE619-R218-01 (Pass; verifies REQ-5B2F117C795697EFE619-R218-01, selected local syntax only).** language::sql::parser::tests::sql0_parser_exact_precedence_utf8_and_whole_statement, sql0_parser_distinct_broader_shapes_and_incomplete_clauses, sql0_parser_deep_nesting_has_no_semantic_limit, sql0_parser_tracks_depth_and_first_trailing_token and sql0_parser_budget_refusals_are_not_eof_or_syntax passed: 10,000 nested parentheses accepted with admitted depth/resources; lower policy depth rejects nested, unary and left-deep binary expressions; exact first trailing SELECT span preserved ahead of later invalid token; missing operands, chained comparisons, malformed suffix, and multiple statements refuse, no partial AST publication. Tested in isolated selected source with unchanged typed Rev217 siblings. Full local host and broader SQL/SDL/join support are not established by these tests.

Historical broad design maturity and runtime statuses remain unchanged. No publication, durable/server execution, remote or SQL-J1 capability follows from this scoped implementation.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-5B2F117C795697EFE619-R221-01.** The selected SQL-J1 grammar MUST use exactly two AS roles, INNER or LEFT and qualified projections/equality/Boolean predicates, distinct normalized aliases and equality between role spellings, complete separate guarded ON and WHERE postorders. The original common iterative parser and pre-admitted lexical traversal MUST preserve work, memory, nesting, source spans, EOF and refusal behavior. Broad two-key ORDER BY and unsigned LIMIT parse inertly then eligible_local rejects; unqualified inputs/extra sources/other joins and incomplete statements refuse, never execute prefix.

**TEST-5B2F117C795697EFE619-R221-01 (Pass; verifies REQ-5B2F117C795697EFE619-R221-01; scoped isolated parser/helper source fixture).** sqlj1_qualified_roles_residual_and_where_keep_separate_postorders, sqlj1_complete_broader_order_and_limit_refusal, sqlj1_rejects_omitted_role_and_join_extensions_and_keeps_sql0_spelling, sqlj1_budget_refusal_does_not_return_partial_tree passed; tested exact postorder, equality reversal, quoted labels, broader refusal, incomplete forms and retained grant release. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
