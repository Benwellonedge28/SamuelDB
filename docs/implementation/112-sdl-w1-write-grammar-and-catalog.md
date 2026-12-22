---
document_id: "SDB-DOC-96E69AF37A03CBAFDEBD"
title: "SDL-W1: schema creation and atomic point mutations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/112-sdl-w1-write-grammar-and-catalog"
contract_level: 3
design_path: "docs/implementation/112-sdl-w1-write-grammar-and-catalog.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-96E69AF37A03CBAFDEBD-R195-01"]
test_ids: ["TEST-96E69AF37A03CBAFDEBD-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "6db06784c22be6f73830e71c170b0f77409806319443545349cff7507d5bf5be"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c06f8aab803621c04b68dc99c00ef027204b8767bbe37f54bb7219e8923912a5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-96E69AF37A03CBAFDEBD-R195-01","test":"TEST-96E69AF37A03CBAFDEBD-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-W1: schema creation and atomic point mutations

**Revision 024 design candidate.** SDL-W1 is an optional local write profile for SDL, following [SDL-0](106-sdl0-grammar-and-type-rules.md). It is not implied by a read capability, by SQL0/SQL-J1, or by a writable provider alone. Initial targets are a separately qualified G1-V volatile reference and separately qualified D1C durable path. The adapter never changes either path’s truth conditions or disk formats. Declaring a schema and executing a transaction use distinct authorities.

## Accepted grammar

The definitions reuse SDL-0 identifier, parameter, and literal rules; write-profile additions to the reserved keyword set are explicit. `atom` is a typed literal, NULL, or bound parameter, not a field; `scalar` adds a field name. All statements consume EOF before any preparation.

```text
statement = (create | block) [";"] EOF
create = CREATE COLLECTION ident AS RELATION "{" field {"," field} "}"
field = ident type [PRIMARY KEY | NOT NULL | NULL]
type = INTEGER | DECIMAL | RATIONAL | TEXT | BYTES | BOOLEAN
block = TRANSACTION "{" mutation ";" {mutation ";"} "}"
mutation = INSERT INTO ident VALUES "(" atom {"," atom} ")"
         | UPDATE ident SET assignment {"," assignment} point [guard]
         | DELETE FROM ident point [guard]
assignment = ident "=" scalar [("+"|"-") scalar]
point = WHERE ident "=" atom
guard = AND "(" bool_expr ")"
```

UPDATE/DELETE must target a single primary key by exact typed equality. Parenthesized residual predicates refine that one authorized row. Literal categorization follows SDL-0 (e.g. DEC "12.30"), and +/- are binary operators in the restricted assignment form rather than implicit conversion. No upsert, SELECT/DDL in a write block, implicit autocommit per operation, range mutation, triggers, functions, user-defined constraints, ALTER/DROP, savepoints, nested transactions, external effects or distributed write blocks. No standalone INSERT/UPDATE/DELETE outside the explicit block; do not parse a prefix then guess the rest.

## Catalog and binder

1. Require explicit write-profile negotiation, scope, requested isolation and grants. Check collection and field names using SDL-0 canonicalization. Require exactly one declared primary key; it is nonnullable, and its type must be Integer, Text or Bytes as in D1C. Other fields default nullable; `NULL` is explicit nullable and `NOT NULL` required. Reject duplicate field IDs/names, empty descriptors and unsupported constraints without advancing epoch.
2. DDL is one transaction of its own. Engine allocates nonreused typed ObjectID/FieldIDs; source input cannot assign raw IDs, policy epoch or physical targets. Catalog and schema validate descriptor with expected old epoch. Durable lowering uses the [D1C descriptor](71-d1c-catalog-records.md) exactly, with existing class and epoch rules. Read-before-publication cannot bind newly proposed names.
3. For a block, bind all statements against one coherent authorized writable snapshot, through the [shared UIR and command router](107-sdl-universal-ir-and-authority.md). Check every named field/parameter, write privilege, guard read privilege, exact declared type and comparator, budget and model scope. No parser-issued trust. Require coherent writable access to all target rows under current policy; unsupported row transformations or unknown policy are refusal. Never reveal existence or failed guard truth to an unauthorized caller.
4. INSERT uses complete descriptor order and requires absent key. UPDATE requires present key and rejects key-field assignment or duplicate assignment fields. DELETE requires present key. Guard must yield **TRUE**; FALSE and UNKNOWN fail the operation. All RHS expressions read the current pre-statement row, and assignments apply together; later statements see the prior staged overlay. Typed addition/subtraction uses the existing [exact kernels](86-g1v-exact-numeric-kernels.md) for Integer, Decimal or Rational of the same declared domain, with no implicit conversion or rounding. NULL propagates through arithmetic after type binding, then fails if the destination is required. Cell absence in an existing stored row is a storage/semantic failure, not NULL.

[PostgreSQL’s transaction tutorial](https://www.postgresql.org/docs/18/tutorial-transactions.html) illustrates atomicity and invisible intermediate state. SDL-W1’s grammar, one-writer admission, result classification and provider qualifications remain SamuelDB-specific. These are synthetic database records; no real transfer, posting or account policy is performed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L27: literal candidate | Review context |
| Ownership | L28: literal candidate | Review context |
| Does not own | L28: literal candidate | Review context |
| Requirements | L23: literal candidate | Review context |
| Invariants | L29: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: SDL-W1: schema creation and atomic point mutations | Review section |
| Interfaces | L28: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L29: literal candidate | Review context |
| Concurrency | L27: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L29: literal candidate | Review context |
| Security | L23: literal candidate | Review context |
| Errors | L27: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L28: literal candidate | Review context |
| Traceability | L28: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

SDL-W1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

statement = (create | block) [";"] EOF
create = CREATE COLLECTION ident AS RELATION "{" field {"," field} "}"
field = ident type [PRIMARY KEY | NOT NULL | NULL]
type = INTEGER | DECIMAL | RATIONAL | TEXT | BYTES | BOOLEAN
block = TRANSACTION "{" mutation ";" {mutation ";"} "}"
mutation = INSERT INTO ident VALUES "(" atom {"," atom} ")"
         | UPDATE ident SET assignment {"," assignment} point [guard]
         | DELETE FROM ident point [guard]
assignment = ident "=" scalar [("+"|"-") scalar]
point = WHERE ident "=" atom
guard = AND "(" bool_expr ")"

Retain mutually exclusive CreateCollection or complete Transaction block AST, ordered field declarations/mutations/assignments and point guards, typed lexical literals, enclosing spans. No DDL/data mixing, nested transactions, unqualified range mutation, partial execution or effect identity. Lower as neutral inert write request only.

Exact default-off selector sdl-w1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/write.rs, ast/write.rs, lowering/write.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/write.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [write.contract.md](../../crates/languages/samueldb-sdl/src/parser/write.contract.md) · [write.contract.md](../../crates/languages/samueldb-language-api/src/surface/write.contract.md).

**REQ-96E69AF37A03CBAFDEBD-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-96E69AF37A03CBAFDEBD-R195-01 (NotRun; verifies REQ-96E69AF37A03CBAFDEBD-R195-01).** Governing profile-level acceptance: Positive parse TRANSACTION { DELETE FROM items WHERE id = INT "1"; }; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY, label TEXT NOT NULL }; negative TRANSACTION { DELETE FROM items WHERE id = INT "1";; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
