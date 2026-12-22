---
document_id: "SDB-DOC-E3A8C8659AD5A3A93609"
title: "SQL0: first read-only embedded SQL profile"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 168
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/97-sql0-dialect-and-entry"
contract_level: 3
design_path: "docs/implementation/97-sql0-dialect-and-entry.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E3A8C8659AD5A3A93609-R167-01","REQ-E3A8C8659AD5A3A93609-R168-01"]
test_ids: ["TEST-E3A8C8659AD5A3A93609-R167-01","TEST-E3A8C8659AD5A3A93609-R168-01"]
referenced_requirement_ids: ["F17"]
prior_document_sha256: "b49cc3bbd2ef0b4aa6c8bb09c2f0327dc2d4b66479148f6c85813c98355975d9"
source_revision: "Rev145"
coverage_status: "R168 SQL0-Q0 scoped design and separate SDL owner boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e2ce4a1ddd41fbf25edf9a4dd6587177f96e125d9a03897978fcfce4f609009a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E3A8C8659AD5A3A93609-R167-01","test":"TEST-E3A8C8659AD5A3A93609-R167-01","status":"NotRun"},{"requirement":"REQ-E3A8C8659AD5A3A93609-R168-01","test":"TEST-E3A8C8659AD5A3A93609-R168-01","status":"NotRun"}]
---

# SQL0: first read-only embedded SQL profile

**Revision 053:** [Scoped design refinement](361-r053-query-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 021 candidate, design only.** SQL0 is an opt-in adapter for a separately qualified [G1-V](85-g1v-embedded-api-and-snapshots.md) or [D1C](70-d1c-typed-embedded-profile.md) typed relation. Those profiles remain SQL-free by default. SQL0 expands a bounded portion of [F17](features/F17.md), is not server/W1 compatibility, and does not introduce a new catalog, provider, commit, or durable file format.

Call `QuerySql0` with a valid authorized read transaction, SQL text and ordered typed parameters; success is a bounded complete result with projected typed columns, rows and scoped snapshot evidence. SQL itself cannot create or upgrade a transaction, open a listener, issue a receipt, mutate a row, or change authorization.

## Accepted grammar

This is design notation. Brackets indicate optional groups; braces mean repetition. Internal parser nodes and limits are governed by the current budget.

```text
statement = SELECT projection FROM identifier [WHERE bool_expr]
            [ORDER BY identifier [ASC]] [LIMIT unsigned_integer] [";"] EOF
projection = "*" | identifier {"," identifier}
bool_expr = and_expr {OR and_expr}
and_expr = not_expr {AND not_expr}
not_expr = NOT not_expr | predicate
predicate = "(" bool_expr ")" | operand [comparison operand | IS [NOT] NULL]
comparison = "=" | "<>" | "<" | "<=" | ">" | ">="
operand = identifier | parameter | integer | decimal | string | TRUE | FALSE | NULL
```

Only the implicit `main` namespace, a single base relation and simple unqualified column names are admitted. Explicit ORDER BY accepts the relation’s primary key only, ascending; omitted direction is ascending. When no order is stated, this candidate still emits the same ascending primary-key order. No DESC, aliases, qualified names, duplicate columns in the projection, offsets, aggregates, arithmetic, DML/DDL, joins, subqueries, prepared handles, semicolon-separated scripts, comments, hints, or catalog/introspection statements. BLOB and Rational inputs use explicitly typed parameters. Do not advertise conformance with all SQL.

## Lexer and error classification

- UTF-8 input, with separators limited to ASCII space, tab, CR, LF outside quoted tokens. Unquoted identifier is ASCII letter/underscore followed by ASCII letters/digits/underscore; fold ASCII to lowercase. Reserved tokens are the keywords in the grammar (including AND, OR, NOT, WHERE, IS); quote those names to use as identifiers. Double-quoted identifiers use doubled double quote as the only escape and retain exact UTF-8. Empty identifier or NUL fails; no normalization. Single-quoted text uses doubled single quote, no backslash escapes or locale conversion; NUL is unsupported for this lexical literal, even when an authorized typed Text parameter can carry it. No unsupported token becomes silently ignored text.
- Integer is optional adjacent minus then digits; Decimal is optional adjacent minus, digits, one decimal point and at least one trailing digit; leading zeros accepted by the SQL lexical binder and normalized, `-0` normalizes to zero. No exponent token, plus sign, infinities, NaN, hexadecimal or binary floating literal. `LIMIT` is unsigned digits bound as an exact nonnegative row count, compared against the effective policy before any narrowing host-size conversion. A numeric literal is not a positional parameter: parameter is `$` and minimal positive ASCII decimal index (no 0 or leading zero). Consume longest recognized comparison token, and do not lex a partial prefix such as malformed exponent as a complete value if tokens remain.
- Before parsing, confirm authorized profile and input budget. Lexical faults and incomplete in-grammar statements produce SyntaxError. Recognized out-of-profile clauses/forms in the supported lexer/dispatch registry (e.g. INSERT at statement start, JOIN in FROM tail, DESC, aggregates with parentheses, mismatch to EOF after a semicolon) refuse as UnsupportedSql; no parser recovery that executes a valid prefix. Unknown malformed forms need not receive detailed out-of-profile diagnosis. Permission is decided before returning protected name resolution details.
- Parse precedence as primary predicate, unary NOT, AND, OR (AND/OR left-associated). Comparisons do not chain. A bare operand is accepted syntactically but must satisfy the Boolean/unknown binder contract; a parenthesized scalar is not admitted as a comparison operand. Return bounded sanitized span and stable error category rather than echoing user SQL or values.

Compare [PostgreSQL lexical conventions](https://www.postgresql.org/docs/18/sql-syntax-lexical.html) and [SQL sorting behavior](https://www.postgresql.org/docs/18/queries-order.html) for precedent, not a promise of PostgreSQL compatibility. SQL0 chooses deterministic primary-key order even without ORDER BY.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L32: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L29: literal candidate | Review context |
| Behaviour | L30: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | L34: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L27: Lexer and error classification | Review section |
| Recovery | L31: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L29: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Candidate SQL0-to-Q0 intersection is one SQL0 single-relation statement with explicit unique named projection and optional exact predicate. Syntax of broader SQL0 remains fixed; valid star, ORDER BY and LIMIT are unsupported by this bridge. Full input consumed first, no language fallback.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-E3A8C8659AD5A3A93609-R167-01.** SQL0 bridge MUST distinguish malformed syntax and well-formed unavailable operations before scan.

**TEST-E3A8C8659AD5A3A93609-R167-01 (NotRun; verifies REQ-E3A8C8659AD5A3A93609-R167-01).** NotRun: SELECT a FROM t LIMIT 1 is unavailable, missing limit operand malformed, and valid SQL followed by second statement malformed; none invokes Q0.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

SQL0-Q0 candidate is a separate explicit subprofile on the already borrowed local G1-V Q0 read only; normal SQL0 grammar, result contracts and older fixtures remain unchanged. The effective accepted subset is:

```text
stmt = SELECT id { "," id } FROM id [ WHERE or_expr ]
       [ ";" ] EOF
or_expr = and_expr { OR and_expr }
and_expr = not_expr { AND not_expr }
not_expr = NOT not_expr | predicate
predicate = "(" or_expr ")" | atom [ compare atom | IS [ NOT ] NULL ]
compare = "=" | "<>" | "<" | "<=" | ">" | ">="
atom = id | param | integer | decimal | string | TRUE | FALSE | NULL
```

The id in FROM resolves only in implicit main to one base relation in the pinned scope. ORDER BY, including an otherwise redundant explicit primary-key ASC, is unavailable; ordering comes from the qualified reference path, never a discarded clause. Explicit projected IDs remain ordered and duplicates after binding refuse. SELECT * and every LIMIT, including zero, are syntactically valid under their broader SQL0 rules but outside this candidate. No request classifier may discard their AST fields to fit Q0. Qualified names, aliases, DESC, comments, hints, statement batches, joins, writes, subqueries, preparation, remote/durable reads and index execution remain out. Established SQL0 lexer and exact literal rules apply; this profile supplies neither general SQL parity nor an executable backend. For this narrower entry, trailing content after the optional single semicolon is a SyntaxError at its first nonseparator token (no statement prefix); historical original SQL0 multi-statement classification is unchanged. A complete legal broader STAR/ORDER/LIMIT form is UnsupportedSql in the bridge without scope lookup; a form lacking a required operand is a SyntaxError before subset eligibility.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) · [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md).

**REQ-E3A8C8659AD5A3A93609-R168-01.** SQL0-Q0 MUST use the explicit intersection grammar above and qualify exact reference order and typed result completeness independently; do not accept any result-cap operation, implicit projection expansion or reordered/sampled candidate scan. Legacy SQL0 grammar and known results remain unchanged.

**TEST-E3A8C8659AD5A3A93609-R168-01 (NotRun; verifies REQ-E3A8C8659AD5A3A93609-R168-01).** NotRun: Compare SELECT a,b FROM t and SELECT a,b FROM t LIMIT 0 under candidate and existing broader SQL0 expectation. First retains exact projection order if admitted; second refuses only in candidate and follows separate broader qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
