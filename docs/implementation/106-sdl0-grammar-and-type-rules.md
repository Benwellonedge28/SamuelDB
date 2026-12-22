---
document_id: "SDB-DOC-1CC9D6F93A574566C00F"
title: "SDL-0 grammar, diagnostics and exact types"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/106-sdl0-grammar-and-type-rules"
contract_level: 3
design_path: "docs/implementation/106-sdl0-grammar-and-type-rules.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1CC9D6F93A574566C00F-R167-01","REQ-1CC9D6F93A574566C00F-R168-01","REQ-1CC9D6F93A574566C00F-R169-01"]
test_ids: ["TEST-1CC9D6F93A574566C00F-R167-01","TEST-1CC9D6F93A574566C00F-R168-01","TEST-1CC9D6F93A574566C00F-R169-01"]
referenced_requirement_ids: []
prior_document_sha256: "cae3bf0cf637b53be8f4a1049bd0cbc982f5db74c11fad4dc2dfdf9260a19688"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7839672470d12e2d05299c6a67685665668c15cf78bd747b4c73fc093980d8b8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-1CC9D6F93A574566C00F-R167-01","test":"TEST-1CC9D6F93A574566C00F-R167-01","status":"NotRun"},{"requirement":"REQ-1CC9D6F93A574566C00F-R168-01","test":"TEST-1CC9D6F93A574566C00F-R168-01","status":"NotRun"},{"requirement":"REQ-1CC9D6F93A574566C00F-R169-01","test":"TEST-1CC9D6F93A574566C00F-R169-01","status":"NotRun"}]
---

# SDL-0 grammar, diagnostics and exact types

**First executable design target, not an implementation.** Choose the native frontend via capability negotiation, not by trying SDL when SQL parsing fails. The caller pins language identity SDL, grammar edition `0.1`, read profile and scoped statement budget. This edition accepts a single read from one typed relation in `main`. It uses an authorized typed [G1-V](85-g1v-embedded-api-and-snapshots.md) or [D1C](70-d1c-typed-embedded-profile.md) read snapshot after both capabilities separately qualify. Embedded, offline processing is the first target; other deployments are progressive gates.

## Grammar and lexical rules

```text
statement = FROM ident [WHERE bool_expr] SELECT field {"," field}
            [ORDER BY ident [ASC]] [LIMIT unsigned] [";"] EOF
field     = ident
bool_expr = and_expr {"OR" and_expr}
and_expr  = not_expr {"AND" not_expr}
not_expr  = "NOT" not_expr | predicate
predicate = "(" bool_expr ")" | term [comparison term | "IS" ["NOT"] "NULL"]
comparison = "=" | "!=" | "<" | "<=" | ">" | ">="
term      = ident | param | int_lit | dec_lit | rat_lit | string | TRUE | FALSE | NULL
param     = "$" bare_name
int_lit   = INT string
dec_lit   = DEC string
rat_lit   = RAT string
```

- UTF-8 input. Bare name uses ASCII letter/underscore then letters/digits/underscore; ASCII-fold bare identifiers and match keywords ignoring ASCII case. Backtick-quoted identifiers preserve exact UTF-8, doubled backtick escapes one backtick. Reject empty/NUL identifiers. Strings use double quotes and doubled double quote only, no backslash escapes or interpolation. Token separators are ASCII space/tab/CR/LF; no comments, script batches or recovery execution. Consume longest comparison token, validate explicit EOF, diagnose spans in UTF-8 byte offsets. Contextual hints do not authorize a downgrade.
- Integer tagged string accepts optional adjacent minus then ASCII digits. Decimal tagged string accepts same coefficient syntax with a mandatory interior decimal point and at least one digit on both sides; exponent notation is not in SDL-0. Rational tagged string is signed integer numerator, one slash and unsigned nonzero denominator. Normalize through shared exact numeric kernels: `DEC "12.30"` equals `DEC "12.3"`; `RAT "6/8"` equals `RAT "3/4"`. Denominator zero refuses; decimal/rational not implicitly equivalent. Wider lexical numerical forms, UUID/instant constructors and arbitrary contexts are future forms. Typed parameters can carry allowed Bytes, Rational and scope-appropriate values without text coercion.
- Parameters are named, ASCII case-sensitive and supplied separately with declared types. Require a value for every referenced name with no extras or duplicate definitions; every reuse must agree with the same type. A dynamic value is not SQL/SDL text and cannot add operators. `LIMIT` is an unsigned decimal row count compared against the grant before host-size conversion; no hardcoded digit/precision cap.
- Boolean grammar and NULL comparisons share the existing [typed predicate semantics](98-sql0-binding-and-exact-predicates.md): no implicit cast; unknown comparisons do not pass WHERE; `IS NULL` only tests explicit null. Bare non-bool operands refuse. SQL NULL, absent document member and unbound RDF variable are not made one value. Missing/Unbound are not SDL-0 values and cannot be synthesized from a missing stored relational slot.
- Order is ascending typed primary key. Explicit ORDER BY may name only that key, ascending; omission yields the same order in SDL-0. Project listed fields, preserve descriptor/qualified result typing; reject duplicate field IDs. Bind projection, filters and ordering rights before scanning, even for LIMIT 0. A complete scoped buffered result or typed error is returned; no partial rows or externally published write.

Example within SDL-0: `FROM accounts WHERE balance >= DEC "12.30" SELECT id, balance ORDER BY id LIMIT 10`. The underlying relation must already be created by an authorized typed host. SDL-DDL, graph plans and stored programs are not accepted merely because keywords can be lexed. [Acceptance vectors](110-sdl-reference-cases.md) distinguish syntax, exactness, scope and unsupported capability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L24: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L23: literal candidate | Review context |
| Requirements | L5: Grammar and lexical rules | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L23: literal candidate | Review context |
| Behaviour | L23: literal candidate | Review context |
| Integration | L3: literal candidate | Review context |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | L27: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L23: literal candidate | Review context |
| Recovery | L23: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L1: SDL-0 grammar, diagnostics and exact types | Review section |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Candidate SDL0-to-Q0 intersection is one FROM/WHERE/SELECT statement with explicit unique fields and only Q0 predicates. Preserve SDL exact tagged literals, case rules, and existing wider grammar. Recognized ORDER BY or LIMIT outside bridge; no SQL fallback.

Controlling design references: [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [110-sdl-reference-cases.md](110-sdl-reference-cases.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-1CC9D6F93A574566C00F-R167-01.** Valid wider clause MUST be unavailable rather than erased or misdiagnosed as malformed by subset gate.

**TEST-1CC9D6F93A574566C00F-R167-01 (NotRun; verifies REQ-1CC9D6F93A574566C00F-R167-01).** NotRun: FROM items SELECT id LIMIT 1 parses but is unavailable to bridge; missing SELECT malformed. No scan either.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

First Q0 overlap inherits the exact existing grammar, consumes one statement and EOF. Only one single-relation FROM/WHERE/SELECT, explicit nonempty projection and admitted exact predicate; ORDER BY (even primary ascending) and LIMIT (even zero) outside first bridge. A legal broader form remains legal SDL0 syntax; do not claim new grammar.

Controlling design references: [statement.contract.md](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [110-sdl-reference-cases.md](110-sdl-reference-cases.md).

**REQ-1CC9D6F93A574566C00F-R168-01.** Overlap qualification MUST distinguish malformed SDL0 from syntactically valid but unavailable Q0 operations before scan.

**TEST-1CC9D6F93A574566C00F-R168-01 (NotRun; verifies REQ-1CC9D6F93A574566C00F-R168-01).** NotRun: Compare FROM items SELECT id ORDER BY id, FROM items SELECT id LIMIT 0, and FROM items SELECT id LIMIT; first two unavailable in bridge; third malformed. No alternative parse or data read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Closed first-read syntax is restriction of existing SDL0, not revision of full grammar. Candidate admitted intent is one FROM identifier, optional WHERE, SELECT explicit one-or-more identifiers, optional one terminal semicolon, EOF. Wider legal ORDER BY/LIMIT remain syntax but unavailable after parsing. Predicate algebra only Bool-typed term, same-type comparison, IS [NOT] NULL, NOT, AND, OR, and grouping. Operands field, named parameter, tagged Integer/Decimal/Rational, string, TRUE/FALSE, or context-typed NULL. Q0 admits exact Bool, Integer, Decimal, Rational, Text, Bytes under its existing roles; no Bytes literal introduced. Precedence NOT > AND > OR; left-first truth behavior only within owning typed engine. SDL != maps existing typed not-equal role, not accepted as SQL spelling; no casts, wildcard, calls, arithmetic, or mutation. Projection reject duplicate bound FieldIds, not merely duplicate lexemes.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [expression.contract.md](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md) · [statement.contract.md](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md).

**REQ-1CC9D6F93A574566C00F-R169-01.** First-read mapping MUST preserve exact lexical/domain distinctions and complete qualification before scan. Unknown or untyped Null, contradictory operand types, and out-of-intersection syntax cannot create an admitted request.

**TEST-1CC9D6F93A574566C00F-R169-01 (NotRun; verifies REQ-1CC9D6F93A574566C00F-R169-01).** NotRun: FROM items WHERE NOT (id != INT "3") SELECT id; binds exact comparison. Replace with cross-type DEC "3.0", context-free NULL, star, explicit ORDER BY id or LIMIT 0: each refuses at applicable syntax/mapping/bind boundary without scan or SQL fallback.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
