---
document_id: "SDB-DOC-0A1DBA2E2BAE1EF01911"
title: "Rust contract: crates/samueldb-query/src/language/sql/ast.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/language/sql/ast.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/language/sql/ast.contract.md"
implementation_path: "crates/samueldb-query/src/language/sql/ast.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0A1DBA2E2BAE1EF01911-813FFB0E44","REQ-0A1DBA2E2BAE1EF01911-6D2BA34116","REQ-0A1DBA2E2BAE1EF01911-R153-01","REQ-0A1DBA2E2BAE1EF01911-R153-02","REQ-0A1DBA2E2BAE1EF01911-R168-01","REQ-0A1DBA2E2BAE1EF01911-R170-01","REQ-0A1DBA2E2BAE1EF01911-R218-01","REQ-0A1DBA2E2BAE1EF01911-R221-01"]
test_ids: ["TEST-0A1DBA2E2BAE1EF01911-A2E94225D0","TEST-0A1DBA2E2BAE1EF01911-55116AEEF9","TEST-0A1DBA2E2BAE1EF01911-8FD252933C","TEST-0A1DBA2E2BAE1EF01911-R153-01","TEST-0A1DBA2E2BAE1EF01911-R153-02","TEST-0A1DBA2E2BAE1EF01911-R168-01","TEST-0A1DBA2E2BAE1EF01911-R170-01","TEST-0A1DBA2E2BAE1EF01911-R218-01","TEST-0A1DBA2E2BAE1EF01911-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "9e74bd30d86b55bf37f7b2c2866b23159b77a2f0a33369fc0ee8726d60b99b02"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "969a7f4b2f46a6342df4a039a2bc685bfdce563420b0d619ef51f6bdb91fb36d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0A1DBA2E2BAE1EF01911-813FFB0E44","REQ-0A1DBA2E2BAE1EF01911-6D2BA34116"],"dependency":["TEST-0A1DBA2E2BAE1EF01911-8FD252933C"],"verification":["TEST-0A1DBA2E2BAE1EF01911-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R153-01","test":"TEST-0A1DBA2E2BAE1EF01911-R153-01","status":"NotRun"},{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R153-02","test":"TEST-0A1DBA2E2BAE1EF01911-R153-02","status":"NotRun"},{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R168-01","test":"TEST-0A1DBA2E2BAE1EF01911-R168-01","status":"NotRun"},{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R170-01","test":"TEST-0A1DBA2E2BAE1EF01911-R170-01","status":"NotRun"},{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R218-01","test":"TEST-0A1DBA2E2BAE1EF01911-R218-01","status":"Pass"},{"requirement":"REQ-0A1DBA2E2BAE1EF01911-R221-01","test":"TEST-0A1DBA2E2BAE1EF01911-R221-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/language/sql/ast.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/language/sql/ast.rs` · **Owner:** [query authority](../../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../../docs/implementation/features/F17.md), [F59](../../../../../docs/implementation/features/F59.md), [F62](../../../../../docs/implementation/features/F62.md), [F66](../../../../../docs/implementation/features/F66.md). [Inventory](../../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded syntax or typed expression request → versioned tree with spans

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate grammar/type scope before emitting tree; preserve null, missing and literal distinctions

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput with redacted safe span; do not execute

**Safe Rust only:** enforce [P-SAFE](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed operator yields syntax error without effects
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Profile-specific parsing and typed binding (R082)

Retain distinct syntax for quoted and unquoted names, raw literal range, parameter positions, projection sequence and predicate grouping; AST is inert and carries no catalog handles, proof or output validity. Fixture: retain groupings of NOT a AND b versus NOT (a AND b), preserve ASC/absence as syntax, and demonstrate that a valid-looking AST cannot bypass scoped binding.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ParsedSql0Read and source span identity; output inert structural AST with ordered projection, optional predicate/order/limit, and no read authority. Preserve quoted names and typed parameter positions as syntax, not resolved field IDs. Malformed or impossible node profile refuses normalization and drops AST. Fixture: references to the same position remain linked; an invented DML node is never accepted by this AST handoff.

## Paired interface R093 · Q26

[Integration rule Q26](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q26) · [Counterpart](../../../../../crates/samueldb-query/src/language/sql/mod.contract.md).

Q26 producer of inert read syntax provenance for SQL façade. Preserve exact projection and predicate structure, literal forms and parameter positions, tied to complete selected SQL0 parse. Fixture: positional token references stay ordered and exact; an injected unsupported DML node or absent EOF proof never becomes an ordinary read request.

## Implementation acceptance R097-QUERY-18

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D18 inert typed projection order. Qualified SQL0 SELECT b,a FROM r yields ordered reference nodes b,a and explicit omitted ORDER role for later binder, not physical order inference. Control normalized AST variant with appended second unsupported expression or reordered projection relative to certified parse provenance; reject shape/provenance before shared binding. No AST construction emits scope grants.

## End-to-end schedule R099-Q01-3

[Implementation schedule Q01](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q01) · [Step 1](../../../../../crates/samueldb-query/src/language/sql/lexer.contract.md#end-to-end-schedule-r099-q01-1) · [Step 2](../../../../../crates/samueldb-query/src/language/sql/parser.contract.md#end-to-end-schedule-r099-q01-2). Documentary acceptance only; not executed.

Q01/3 inert role tree. Seal parser's complete AST with ordered id projection, relation role and predicate operands in lexical order. Control a recovered/malformed expression tree in matching source version does not receive the complete-AST designation. Expose syntax status only; unbound AST owns no snapshot, grant or executable comparator.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Capture complete parsed source identity, ordered projection and operand role tree, optional absence bits and parsed-versus-bound state. Compare independently parsed approved read shape with control using recovered malformed expression injection: no complete AST designation for recovered fragment. Stable field IDs fabricated at AST stage, repaired missing argument or partial parse forwarded as authorized read blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build inert syntax with immutable source/edition tags, ordered slots and literal/predicate roles from the complete SQL0 parser, not verified catalog or authority. Return tree to shared binder only after structural qualification; diagnostic fragments and trailing unsupported forms never become executed ASTs. No dependencies on store, binding side effects or authority fallback when required syntax is absent.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A complete matching SQL0 parse produces inert ordered projection and operand roles; recovered malformed nodes or unsupported effect variant cannot be marked fully parsed by the AST builder. Discard fragments without catalog access or downstream binder invocation. Retry only with newly complete valid selected SQL0 tokens, not by replacing missing role with Null, ignoring extra statement or mutating immutable source spans.

## Master clause reconciliation R118 M15-017

[Pinned master clause M15-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L842-L842) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-017). Reviewed-partial; design only, runtime NotRun.

For an admitted SQL0 or SQL-J1 sort retain requested order keys and direction as ordered roles separate from projection and physical row order. An unregistered collation or sort syntax cannot silently become a default comparator; binding proves the admitted ordering and permissions, even when a key is not projected.

## Release qualification relevance R125

[Named release boundaries](../../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SQL0 frontend only, G1-V typed API requires no SQL AST execution. Require parse-only AST round-trip/shape evidence, exact EOF and role preservation, and verify recovered fragments never bind/run. Until SQL0 independently qualifies any built AST stays inert and unadvertised; cannot imply typed scope, source selection or permission to retry unsupported syntax.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build inert SQL0 syntax roles from complete bounded internal lexer/parser input, without dependencies on data providers, authorization mutation or external compiler runtime. Scope is still with host/query binder and AST owns no committed outcome. Unknown shape or invalid source/profile discards AST and safe diagnosis, never promoting syntax to authorized query or ignoring an unsupported effect.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under independent SQL-J1 use l.id/r.id projections with LEFT JOIN ON l.code = r.code AND (r.active) WHERE l.active. Verify ordered projections and separate ON residual/WHERE in one completed tree; appended statement cannot emit its prefix. Retain source/edition and AST position evidence, separate from scoped binder execution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L77: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0A1DBA2E2BAE1EF01911-813FFB0E44 | 12 | requirement_group |
| REQ-0A1DBA2E2BAE1EF01911-6D2BA34116 | 17 | requirement_group |
| TEST-0A1DBA2E2BAE1EF01911-A2E94225D0 | 22 | evidence_group |
| TEST-0A1DBA2E2BAE1EF01911-55116AEEF9 | 55 | evidence_group |
| TEST-0A1DBA2E2BAE1EF01911-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Input ParsedSql0Read and source span identity; output inert structural AST with ordered projection, optional predicate/order/limit, and no read authority. Preserve quoted names and typed parameter positions as syntax, not resolved field IDs. Malformed or impossible node profile refuses normalization and drops AST. Fixture: references to the same position remain linked; an invented DML node is never accepted by this AST handoff. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate grammar/type scope before emitting tree; preserve null, missing and literal distinctions; existing IDs REQ-0A1DBA2E2BAE1EF01911-813FFB0E44, REQ-0A1DBA2E2BAE1EF01911-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Build inert SQL0 syntax roles from complete bounded internal lexer/parser input, without dependencies on data providers, authorization mutation or external compiler runtime. Scope is still with host/query binder and AST owns no committed outcome. Unknown shape or invalid source/profile discards AST and safe diagnosis, never promoting syntax to authorized query or ignoring an unsupported effect.; existing IDs TEST-0A1DBA2E2BAE1EF01911-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A complete matching SQL0 parse produces inert ordered projection and operand roles; recovered malformed nodes or unsupported effect variant cannot be marked fully parsed by the AST builder. Discard fragments without catalog access or downstream binder invocation. Retry only with newly complete valid selected SQL0 tokens, not by replacing missing role with Null, ignoring extra statement or mutating immutable source spans. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Under independent SQL-J1 use l.id/r.id projections with LEFT JOIN ON l.code = r.code AND (r.active) WHERE l.active. Verify ordered projections and separate ON residual/WHERE in one completed tree; appended statement cannot emit its prefix. Retain source/edition and AST position evidence, separate from scoped binder execution.; existing IDs TEST-0A1DBA2E2BAE1EF01911-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0A1DBA2E2BAE1EF01911-813FFB0E44, REQ-0A1DBA2E2BAE1EF01911-6D2BA34116 and existing verification identifiers TEST-0A1DBA2E2BAE1EF01911-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Complete bounded SQL0 parse and source spans → inert ordered syntax AST.

Controlling and related design paths: [query.md](../../../../../docs/implementation/crates/query.md) · [parser.contract.md](parser.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-0A1DBA2E2BAE1EF01911-R153-01.** MUST preserve quoted name and parameter position references without resolving field IDs

**TEST-0A1DBA2E2BAE1EF01911-R153-01 (NotRun; verifies REQ-0A1DBA2E2BAE1EF01911-R153-01).** NotRun: Parse two projection/predicate references to same declared slot; AST retains shared slot and original spans, no catalog reads.

**REQ-0A1DBA2E2BAE1EF01911-R153-02.** MUST refuse recovered malformed or unsupported effect nodes rather than marking AST complete

**TEST-0A1DBA2E2BAE1EF01911-R153-02 (NotRun; verifies REQ-0A1DBA2E2BAE1EF01911-R153-02).** NotRun: Inject a DML node in read AST and a missing projection role; verify neither emits complete inert AST or binder call.

### Applicability and remaining decisions

Internal SQL0 syntax only; no effect or auth authority.

**Open before D4:** Actual AST grammar and caller instrumentation unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Candidate SQL0-Q0 only. Preserve broader SQL0 grammar/profile and all Q0 runtime and owner contracts unchanged; no activation, format change or new crate edge.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md).

**REQ-0A1DBA2E2BAE1EF01911-R168-01.** An inert SQL AST MUST retain original quote family/name identity, positional index token and ordered spans, explicit ORDER and LIMIT clauses and wildcard form. It MUST not attach stable relation/field IDs, proof of scope, runtime handles, or erase clauses to coerce an ineligible SQL0 input into Q0.

**TEST-0A1DBA2E2BAE1EF01911-R168-01 (NotRun; verifies REQ-0A1DBA2E2BAE1EF01911-R168-01).** NotRun: Compare SELECT x FROM t; with SELECT * FROM t LIMIT 0; both remain distinct valid broader SQL0 AST shapes, but no erased wildcard or limit is accepted by the candidate.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../../../docs/implementation/102-sqlj1-join-execution-and-order.md).

**REQ-0A1DBA2E2BAE1EF01911-R170-01.** SQL-J1 inert AST MUST retain explicit role declarations, quoted identifier identity, exact source spans, equality sides, separate ON residual and WHERE, and any broader explicit ORDER/LIMIT distinction. It MUST NOT attach grants, read handles or exhaustion proof, and no classifier may drop a broader clause.

**TEST-0A1DBA2E2BAE1EF01911-R170-01 (NotRun; verifies REQ-0A1DBA2E2BAE1EF01911-R170-01).** NotRun: Compare a residual on an unmatched LEFT row with the same predicate appearing as WHERE in a second AST. Keep both structure and spans distinct; preserve explicit LIMIT 0 in a third AST without local admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — selected SQL0-Q0 syntax implementation

**REQ-0A1DBA2E2BAE1EF01911-R218-01.** ParsedSql MUST borrow exact original UTF-8 text and retain ordered named projection or wildcard, optional ORDER BY key and ASC span, LIMIT operand and clause span, optional terminator, and flat postorder expressions with backwards-only child indices. Identifier/atom spans include original exact delimiter family; integers/decimal and parameter tokens are not narrowed or decoded during parsing. Both charged syntax buffers must match the original resource ledger before binding and explicitly settle on disposal. Syntax contains no stable object ID, field ID, policy evidence or execution handle.

**TEST-0A1DBA2E2BAE1EF01911-R218-01 (Pass; verifies REQ-0A1DBA2E2BAE1EF01911-R218-01, selected local syntax only).** language::sql::parser::tests::sql0_parser_exact_precedence_utf8_and_whole_statement, sql0_parser_distinct_broader_shapes_and_incomplete_clauses and sql0_parser_charge_lineage_and_settlement passed: quoted raw UTF-8/doubled delimiters, exact spans and reference grouping retained; wildcard/ORDER/LIMIT never removed; same-ledger true and foreign ledger false, both owners empty after settlement. Binding and result custody remain separately assessed.

Historical broad design maturity and runtime statuses remain unchanged. No publication, durable/server execution, remote or SQL-J1 capability follows from this scoped implementation.


## Revision 221 — local SQL-J1 syntax candidate

**REQ-0A1DBA2E2BAE1EF01911-R221-01.** ParsedJoin MUST retain original UTF-8 borrowed spans and charged disjoint qualified projection, ON residual and WHERE arrays under the original ledger; no stable IDs, bindings, execution authority or serialized plan. Join role and equality source spelling remain separate, syntactically broader order/limit spans remain inert, and checked disposal settles all three buffers.

**TEST-0A1DBA2E2BAE1EF01911-R221-01 (Pass; verifies REQ-0A1DBA2E2BAE1EF01911-R221-01; scoped isolated parser/helper source fixture).** sqlj1_qualified_roles_residual_and_where_keep_separate_postorders, sqlj1_complete_broader_order_and_limit_refusal, sqlj1_shared_name_slot_and_literal_helpers_preserve_exactness passed; verifies independent indexes, exact spans and foreign ledger rejection/settlement. This is parser/helper-only evidence; actual role admission, execution and protected CI are not certified by this test. Historical broader design status is unchanged.
