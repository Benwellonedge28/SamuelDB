---
document_id: "SDB-DOC-4FFBB5754593F4DF1097"
title: "Contract: crates/languages/samueldb-sdl/src/parser/expression.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/parser/expression.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/expression.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/expression.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4FFBB5754593F4DF1097-7F3E86DD5E","REQ-4FFBB5754593F4DF1097-R153-01","REQ-4FFBB5754593F4DF1097-R153-02","REQ-4FFBB5754593F4DF1097-R165-01","REQ-4FFBB5754593F4DF1097-R168-01","REQ-4FFBB5754593F4DF1097-R169-01","REQ-4FFBB5754593F4DF1097-R194-01","REQ-4FFBB5754593F4DF1097-R197-01","REQ-4FFBB5754593F4DF1097-R219-01","REQ-4FFBB5754593F4DF1097-R221-01","REQ-4FFBB5754593F4DF1097-R236-01","REQ-4FFBB5754593F4DF1097-R237-01"]
test_ids: ["TEST-4FFBB5754593F4DF1097-822A5B4516","TEST-4FFBB5754593F4DF1097-CA0B7888D9","TEST-4FFBB5754593F4DF1097-9F9797D6C9","TEST-4FFBB5754593F4DF1097-R153-01","TEST-4FFBB5754593F4DF1097-R153-02","TEST-4FFBB5754593F4DF1097-R165-01","TEST-4FFBB5754593F4DF1097-R168-01","TEST-4FFBB5754593F4DF1097-R169-01","TEST-4FFBB5754593F4DF1097-R194-01","TEST-4FFBB5754593F4DF1097-R197-01","TEST-4FFBB5754593F4DF1097-R219-01","TEST-4FFBB5754593F4DF1097-R221-01","TEST-4FFBB5754593F4DF1097-R236-01","TEST-4FFBB5754593F4DF1097-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "266842932a4e802ce7720e27ab8f892a30025b4934688c8662cc644f9d2664ec"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ebe845836db115a36dd477b32dccf47c49a7c469d02238161c7255eb90ba7320"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4FFBB5754593F4DF1097-7F3E86DD5E","TEST-4FFBB5754593F4DF1097-822A5B4516"],"dependency":["TEST-4FFBB5754593F4DF1097-9F9797D6C9"],"verification":["TEST-4FFBB5754593F4DF1097-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-4FFBB5754593F4DF1097-R153-01","test":"TEST-4FFBB5754593F4DF1097-R153-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R153-02","test":"TEST-4FFBB5754593F4DF1097-R153-02","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R165-01","test":"TEST-4FFBB5754593F4DF1097-R165-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R168-01","test":"TEST-4FFBB5754593F4DF1097-R168-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R169-01","test":"TEST-4FFBB5754593F4DF1097-R169-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R194-01","test":"TEST-4FFBB5754593F4DF1097-R194-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R197-01","test":"TEST-4FFBB5754593F4DF1097-R197-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R219-01","test":"TEST-4FFBB5754593F4DF1097-R219-01","status":"Pass"},{"requirement":"REQ-4FFBB5754593F4DF1097-R221-01","test":"TEST-4FFBB5754593F4DF1097-R221-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R236-01","test":"TEST-4FFBB5754593F4DF1097-R236-01","status":"NotRun"},{"requirement":"REQ-4FFBB5754593F4DF1097-R237-01","test":"TEST-4FFBB5754593F4DF1097-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only."}
---

# Contract: crates/languages/samueldb-sdl/src/parser/expression.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: sdl. [Parent contract](../../../../../docs/implementation/crates/sdl.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Predicate precedence and literal spans.

## Behavior and authority
Normalize grammar tree shape without evaluating, rounding, casting or binding parameters or resources.

## Acceptance
NOT vs AND vs OR vectors; tagged malformed decimal/rational syntax rejected before scan.

## Exact source and dialect boundary (R078)

Preserve edition-specific precedence and explicit grouping; never evaluate or short-circuit in parser. Malformed right operand after FALSE still fails parsing. Parenthesized OR/AND combinations retain distinct ASTs.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input typed-syntax tokens, explicit profile and charged depth/work; output predicate tree with ordered children and exact literal spans. Apply declared precedence without coercion or policy lookup; resource or invalid syntax failure publishes no partial tree. Separate authorized short-circuit runtime semantics from the requirement to parse and bind every operand; FALSE AND malformed syntax cannot be accepted as a Boolean literal.

## Paired interface R093 · Q06

[Integration rule Q06](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q06) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/expression.contract.md).

Q06 producer for language-api/surface/expression. Preserve selected precedence, operand role order and source spans in a resource-bounded inert tree; parsing performs no database comparison. Fixture: a AND b OR c retains declared nested grouping; a chained comparison outside admitted grammar cannot hand off its valid-looking prefix.

## Implementation acceptance R097-LANGUAGE-22

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse the SDL-0 predicate TRUE OR FALSE AND NOT TRUE: assert root OR, right child AND and its right child NOT, with no evaluation. Replace the last TRUE with a missing operand, leaving the leading TRUE unchanged: assert syntax refusal, no partial tree and no short-circuit acceptance.

## End-to-end schedule R102-L03-1

[Implementation schedule L03](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l03) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#end-to-end-schedule-r102-l03-2) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#end-to-end-schedule-r102-l03-3). Documentary acceptance only; not executed.

L03 · Step 1 of 3. Parse FROM `café` WHERE FALSE AND id IS NULL SELECT id under SDL-0; assert an AND with ordered FALSE and IS NULL children, no folding, and the unchanged literal/field roles. Omit NULL: the malformed right operand cannot be skipped after FALSE. Record first unexpected SELECT span under exact UTF-8 source identity, no completed expression and zero evaluation calls.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use independent expected predicate children FALSE and IS NULL in that order, with no folded predicate, for L03's café source. The parser owner must retain full-tree evidence and the malformed source's SELECT byte range [35,41), calculated independently in UTF-8. Any valid-looking prefix, skipped malformed right operand, or evaluator call during syntax failure blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive the lexer façade's exact source-scoped token stream and the enclosing grammar's admitted expression roles before parsing. Resolve declared precedence, retain child/operand order and literal spans, then give the neutral expression surface the complete inert tree. An invalid operand or missing grammar proof stops regardless of a Boolean prefix; no evaluation or manufactured literal.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete FALSE AND id IS NULL yields a two-child inert predicate; omitted NULL before SELECT remains a syntax refusal even with FALSE first. No comparison or binding may run and only the bounded exact-source diagnostic is available. Retire partial children; retry the whole corrected source with a valid parse grant, not by dropping the second child or supplying implicit Null.

## Master clause reconciliation R117 M15-016

[Pinned master clause M15-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L841-L841) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-016). Reviewed-partial; design only, runtime NotRun.

The existing SDL-0 filter grammar must preserve NOT/AND/OR precedence, explicit groups and both operands before shared binding. Even after literal FALSE, malformed right-hand syntax refuses rather than getting folded away. Parser output is not authorization to read any field named in the retained filter.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

A qualified SDL-0 route needs the parser owner's independent precedence, explicit grouping, arity and no-short-circuit-on-syntax-failure evidence before binder handoff. Acceptance of FALSE AND a malformed expression is a blocker. Disable the affected frontend rather than folding or guessing malformed syntax; successful programmatic G1-V comparisons do not qualify native expressions.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Own precedence, grouping and inert operand order using the existing lexer/error/resource contracts; do not add numeric evaluator, query executor or policy dependencies to fold branches or resolve parameter type. All complete syntax must reach the binder regardless of runtime short-circuit semantics. A missing operand or insufficient parse grant stops without synthesized Null.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Compare admitted TRUE OR FALSE AND NOT TRUE to a handwritten OR root with right child AND and nested NOT. Remove the final operand and require syntax failure despite TRUE on the left. Retain ordered tree/spans and zero compare/evaluator activity; distinguish this parser refusal from an independent semantic binder refusal.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-006

**Sdl rational operands.**

- **Input and exact expected result:** Parse x = RAT "600000000000000000000/800000000000000000000" as ordered equality and tagged Rational syntax without evaluating it. Exact normalization belongs to binding, where the independent oracle is 3/4.
- **Scope, failure and reviewer evidence:** An unsupported unquoted numerical form or incomplete right operand yields no full predicate. Retain ordered role/spans and verify zero numeric evaluation within parsing.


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
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L18: Implementation handoff R086 | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L28: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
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
| REQ-4FFBB5754593F4DF1097-7F3E86DD5E | 8 | requirement_group |
| TEST-4FFBB5754593F4DF1097-822A5B4516 | 11 | evidence_group |
| TEST-4FFBB5754593F4DF1097-CA0B7888D9 | 42 | evidence_group |
| TEST-4FFBB5754593F4DF1097-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input typed-syntax tokens, explicit profile and charged depth/work; output predicate tree with ordered children and exact literal spans. Apply declared precedence without coercion or policy lookup; resource or invalid syntax failure publishes no partial tree. Separate authorized short-circuit runtime semantics from the requirement to parse and bind every operand; FALSE AND malformed syntax cannot be accepted as a Boolean literal. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Normalize grammar tree shape without evaluating, rounding, casting or binding parameters or resources.; existing IDs REQ-4FFBB5754593F4DF1097-7F3E86DD5E, TEST-4FFBB5754593F4DF1097-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Own precedence, grouping and inert operand order using the existing lexer/error/resource contracts; do not add numeric evaluator, query executor or policy dependencies to fold branches or resolve parameter type. All complete syntax must reach the binder regardless of runtime short-circuit semantics. A missing operand or insufficient parse grant stops without synthesized Null.; existing IDs TEST-4FFBB5754593F4DF1097-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A complete FALSE AND id IS NULL yields a two-child inert predicate; omitted NULL before SELECT remains a syntax refusal even with FALSE first. No comparison or binding may run and only the bounded exact-source diagnostic is available. Retire partial children; retry the whole corrected source with a valid parse grant, not by dropping the second child or supplying implicit Null. | Review applicability and completeness |
| Acceptance evidence | L79–84, Implementation evidence packet R132; L83: Compare admitted TRUE OR FALSE AND NOT TRUE to a handwritten OR root with right child AND and nested NOT. Remove the final operand and require syntax failure despite TRUE on the left. Retain ordered tree/spans and zero compare/evaluator activity; distinguish this parser refusal from an independent semantic binder refusal.; existing IDs TEST-4FFBB5754593F4DF1097-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4FFBB5754593F4DF1097-7F3E86DD5E, TEST-4FFBB5754593F4DF1097-822A5B4516 and existing verification identifiers TEST-4FFBB5754593F4DF1097-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded expression precedence and literal source spans without evaluation.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [expression.contract.md](../../../samueldb-language-api/src/surface/expression.contract.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

### Normative behaviour and paired acceptance

**REQ-4FFBB5754593F4DF1097-R153-01.** MUST preserve edition-defined grouping rather than reorder AND/OR nodes by expected truth values

**TEST-4FFBB5754593F4DF1097-R153-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R153-01).** NotRun: compare parenthesized OR nested inside AND with ungrouped precedence form and assert distinct syntax trees

**REQ-4FFBB5754593F4DF1097-R153-02.** MUST parse the entire syntactic predicate even when a left operand appears constant false, refusing malformed right operand

**TEST-4FFBB5754593F4DF1097-R153-02 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R153-02).** NotRun: feed a false left predicate with incomplete comparison on right; verify diagnostic and no short-circuit syntax acceptance

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [322-r048-query-index-contract.md](../../../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-4FFBB5754593F4DF1097-R165-01.** The SDL0 parser MUST preserve full Boolean structure and consume every operand before lowering, applying grammar precedence without treating a constant false guard as permission to skip malformed syntax or binding.

**TEST-4FFBB5754593F4DF1097-R165-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R165-01).** NotRun: Try FALSE AND (amount >= DEC with no literal and then FALSE AND (amount >= DEC "1.0") ; only the well-formed predicate can produce inert syntax.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Use documented NOT, then AND, then OR associativity, exact tagged literal syntax, no evaluation during parse. Syntax-only nonzero rational denominator check can inspect digits; numeric normalization stays with already qualified binding owner, no numeric dependency.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [lowering.contract.md](../lowering.contract.md).

**REQ-4FFBB5754593F4DF1097-R168-01.** Parser MUST retain supplied spelling/type intent and source span for Integer, Decimal and Rational tags and never eagerly round or evaluate Bool/null predicate semantics.

**TEST-4FFBB5754593F4DF1097-R168-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R168-01).** NotRun: RAT 6/8 is accepted as inert exact tagged digits, RAT 1/0 rejected, DEC exponent form rejected; no numeric result is materialized. Compare NOT A AND B OR C tree grouping without evaluating.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Represent only documented predicate AST nodes and retain original operand/predicate spans; do not evaluate or reorder descendants while parsing. Syntactic literal validation does not canonicalize or widen to inappropriate type; signed numerator and positive unsigned nonzero exact Rational denominator preserve string components inertly.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [lowering.contract.md](../lowering.contract.md).

**REQ-4FFBB5754593F4DF1097-R169-01.** Parser MUST preserve grouping and lexical left-to-right order; normalization and exact type coercion refusal are shared binder/engine responsibilities.

**TEST-4FFBB5754593F4DF1097-R169-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R169-01).** NotRun: Compare parse shape of NOT a AND b OR c and NOT (a AND b) OR c. Test RAT "1/00" rejected for zero denominator and RAT "2/04" remains inert exact digits rather than Float or normalized output from parser.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Reuse atomic int_lit/string/param parser only, no generic predicate or arithmetic.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [key_lookup.contract.md](key_lookup.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-4FFBB5754593F4DF1097-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-4FFBB5754593F4DF1097-R194-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R194-01).** INT "1" accepted lexical atom; adding arithmetic produces no complete statement.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 197 — Candidate design closure

Under selected private grammar accept one declared formal identifier or Boolean literal only; all general expression branches, effects and CALL remain unavailable. Scope only sdl-proc0-syntax; see existing P052 grammar and exact manifest candidate. No actual source or graph activation.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [Cargo.toml.contract.md](../../../../../Cargo.toml.contract.md) · [BUILD.md](../../../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [sdl_bounded_procedure.contract.md](../../../../../tests/integration/sdl_bounded_procedure.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [207-p052-bounded-sdl-pure-procedures.md](../../../../../docs/implementation/207-p052-bounded-sdl-pure-procedures.md).

**REQ-4FFBB5754593F4DF1097-R197-01.** Procedure return expression MUST be one exact leaf and never evaluate.

**TEST-4FFBB5754593F4DF1097-R197-01 (NotRun; verifies REQ-4FFBB5754593F4DF1097-R197-01).** NotRun: x valid formal leaf, TRUE valid literal leaf, x+TRUE and unbound y invalid; no evaluator callback.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual SDL P052 lowering into PEX1, typed execution and procedure registration/dependency graph remain held; this is narrow inert procedure syntax only..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-4FFBB5754593F4DF1097-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Iterative charged expression parse preserves original postorder child grouping and validates numeric tag lexemes, no normalization. sdl0_tags_quotes_and_named_spans_remain_inert and sdl0_refuses_malformed_and_broader_without_lowering passed.

**TEST-4FFBB5754593F4DF1097-R219-01 (Pass; verifies REQ-4FFBB5754593F4DF1097-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-4FFBB5754593F4DF1097-R221-01.** Shared signed ASCII digit rule is reused for K1 tagged Integer spelling; all predicate parser behavior remains selected only by existing SDL0-Q0, with original postorder semantics. K1 does not admit Boolean, predicate, numeric expression or arithmetic roles.

**TEST-4FFBB5754593F4DF1097-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-4FFBB5754593F4DF1097-R236-01: This role MUST preserve reuse iterative predicate parser with checked nesting; spatial residual stops at required enclosing close without accepting outside OR. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-4FFBB5754593F4DF1097-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-4FFBB5754593F4DF1097-R237-01: This role MUST preserve graph/document qualified operands and presence predicates, policy exact context/literal predicates, write scalar and guard grammar, unchanged iterative checked resource-bounded reduction. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-4FFBB5754593F4DF1097-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
