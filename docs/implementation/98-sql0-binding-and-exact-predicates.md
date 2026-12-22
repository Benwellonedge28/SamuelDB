---
document_id: "SDB-DOC-C747171CC6161B603115"
title: "SQL0 binding, exact types and three-valued predicates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 168
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/98-sql0-binding-and-exact-predicates"
contract_level: 3
design_path: "docs/implementation/98-sql0-binding-and-exact-predicates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C747171CC6161B603115-R167-01","REQ-C747171CC6161B603115-R168-01"]
test_ids: ["TEST-C747171CC6161B603115-R167-01","TEST-C747171CC6161B603115-R168-01"]
referenced_requirement_ids: []
prior_document_sha256: "ca011c876214fed7759ae8362448fbc0f1a2bf2ba5443f28a7a300554e1d5824"
source_revision: "Rev145"
coverage_status: "R168 SQL0-Q0 scoped design and separate SDL owner boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5d986918032121c5661faa2ac2050f843741f359a107e9bd8caf06709a85b593"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C747171CC6161B603115-R167-01","test":"TEST-C747171CC6161B603115-R167-01","status":"NotRun"},{"requirement":"REQ-C747171CC6161B603115-R168-01","test":"TEST-C747171CC6161B603115-R168-01","status":"NotRun"}]
---

# SQL0 binding, exact types and three-valued predicates

**Revision 077:** [SQL-SET1](../../crates/samueldb-query/src/profile.contract.md) is separately opt-in, not SQL0. It uses [typed tuple equivalence](../../crates/samueldb-query/src/expression.contract.md) and [binary multiplicity rules](../../crates/samueldb-query/src/execution/aggregation.contract.md).

**Revision 053:** [Scoped design refinement](357-r053-query-depth-contract.md); applies only to the named candidate profiles.

**Revision 048:** [Scoped design refinement](322-r048-query-index-contract.md); this takes precedence for its named first profiles only.

Use a pinned authorized catalog epoch and immutable relation object ID from the read transaction, never a newer name lookup. Resolve names only under authorized visibility; when absence is sensitive, a disallowed relation/field and its absence produce the same outward refusal. Resolve exact quoted names and ASCII-folded unquoted tokens using [SQL0 lexical rules](97-sql0-dialect-and-entry.md). Only immutable relation and field IDs cross into bound expressions.

## Binder contract

1. Resolve relation and validate it is an admitted base relation. Resolve all referenced projection/filter/order columns before scanning. `*` means all fields in descriptor order and requires authorization for each; do not quietly omit a hidden field. Explicit projection retains caller order and rejects duplicate field IDs. A predicate on an unprojected field still needs authorized predicate access; no inference through filtered counts. The implicit or explicit order requires the admitted primary comparator and authorized use of its field.
2. Type each literal and parameter with the known [scalar registry](73-d1c-rows-keys-and-reads.md). Integer and Decimal literals have their own types; no promotion between integer/decimal/rational, text/bytes, or boolean/numeric. No implicit collation, locale or conversion. Integer/Decimal normalization comes from [exact kernels](86-g1v-exact-numeric-kernels.md). Exact Rational and Bytes must be supplied in typed parameters. Column aliases, explicit casts, local function calls and externally supplied comparator names are out of profile.
3. Parameter slots must form 1..N without holes and the supplied argument list must have exactly N values. A repeated slot always references the same supplied typed value and must satisfy all uses. Declared typed-null is permitted if compatible; untyped parameter values, extra/missing inputs and incompatible uses refuse before scanning. NULL literal can acquire its type directly from comparison counterpart; `NULL = NULL` has no typed context and is rejected UnresolvedType. `NULL IS NULL` is true without requiring a comparison type. A bare NULL is contextual Boolean UNKNOWN; any other bare scalar must be Bool.
4. Bind ordered comparison for Integer, Decimal, Rational, Text (UTF-8 payload order) and Bytes (payload order); Bool supports only = and <>. Use exact type comparators, not lexicographic full CV1 byte order. Distinguish malformed data/unsupported comparison from runtime NULL. Ordinary typed comparison with either value NULL yields UNKNOWN, not false. `IS NULL` and `IS NOT NULL` yield only true or false and test the explicit relational Null value; a missing slot in a stored row is corruption, not SQL NULL.
5. Emit bound IR with snapshot, object/field IDs, comparator and effective profile version, policy epoch, parameter types, projection and row bound. It is single-use and scoped to this read transaction. Unbound AST never enters storage. An unauthorized field fails even when constant folding or LIMIT 0 would avoid accessing its values. No SQL may produce a write handle.

## Truth and error precedence

| Unary | true | false | unknown |
|---|---|---|---|
| NOT | false | true | unknown |

| Left / right | AND true | AND false | AND unknown | OR true | OR false | OR unknown |
|---|---|---|---|---|---|---|
| true | true | false | unknown | true | true | true |
| false | false | false | false | true | false | unknown |
| unknown | unknown | false | unknown | true | unknown | unknown |

Reference evaluation is left-to-right with short circuit only when the left operand determines the result: false AND, true OR. UNKNOWN needs the right side. Bind/type/authorize the whole expression regardless of potential short circuit. A required runtime comparator error aborts the query; a short-circuited operand that is never evaluated does not consume comparison work or invent errors. WHERE admits only true. SQL0’s runtime scheduling is explicit; do not infer it from other databases. [PostgreSQL’s comparison documentation](https://www.postgresql.org/docs/18/functions-comparison.html) is precedent for NULL comparison behavior, not this binder or evaluation schedule.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: SQL0 binding, exact types and three-valued predicates | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L13: literal candidate | Review context |
| Integration | L13: literal candidate | Review context |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | L19: Truth and error precedence | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L16: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Resolve names only at original authorized read snapshot; numbered parameters exactly 1..N, no holes/extras and repeated references same exact typed value. Existing Q0 binder consumes authorized descriptor/fields; literals and NULL cannot grant rights.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md).

**REQ-C747171CC6161B603115-R167-01.** Binding MUST validate all references and same-type comparators before requesting scan, preserving guarded-branch rights and exact typed Null rules.

**TEST-C747171CC6161B603115-R167-01 (NotRun; verifies REQ-C747171CC6161B603115-R167-01).** NotRun: Repeated slot 1 demanded as Integer and Decimal fails; slots 1 and 3 fail. An admitted nullable exact Integer comparison preserves UNKNOWN rather than coercing.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-C747171CC6161B603115-R168-01.** MUST receive exactly one owner-qualified Relation descriptor capability on the same borrowed Q0 read and cut, before comparing inert names. Fold only unquoted ASCII token spelling and compare exact bytes against that single descriptor; compare quoted UTF-8 unchanged. Authorize implicit PK traversal, exact projection and every predicate use separately. The caller cannot fabricate this capability from raw IDs, labels or descriptor bytes. No namespace search or cached arbitrary descriptor replacement; mismatch and policy-hidden absence have equal outward refusal.

**TEST-C747171CC6161B603115-R168-01 (NotRun; verifies REQ-C747171CC6161B603115-R168-01).** NotRun: A single admitted capability for foo matches FROM FOO; FROM "Foo" and FROM "missing" yield the same refusal without any namespace lookup, even if Foo exists elsewhere. A predicate-only field denied under false AND fails before any scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
