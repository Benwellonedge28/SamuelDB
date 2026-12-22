---
document_id: "SDB-DOC-7FA4FC1B46AEBDC57A36"
title: "SQL0 expected rows, refusals and qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 168
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/100-sql0-goldens-and-conformance"
contract_level: 3
design_path: "docs/implementation/100-sql0-goldens-and-conformance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7FA4FC1B46AEBDC57A36-R164-01","REQ-7FA4FC1B46AEBDC57A36-R167-01","REQ-7FA4FC1B46AEBDC57A36-R168-01","REQ-7FA4FC1B46AEBDC57A36-R168-02"]
test_ids: ["TEST-7FA4FC1B46AEBDC57A36-R164-01","TEST-7FA4FC1B46AEBDC57A36-R167-01","TEST-7FA4FC1B46AEBDC57A36-R168-01","TEST-7FA4FC1B46AEBDC57A36-R168-02"]
referenced_requirement_ids: []
prior_document_sha256: "ffbb62046cf66f59b8276b9727d50d5905ddc557f6166a2a68fa695d122c6cf9"
source_revision: "Rev145"
coverage_status: "R168 SQL0-Q0 scoped design and separate SDL owner boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b319537b5cda6e987fe9bc5df403c79d484e7a5d33d2b8e7796e1f03e8e612d0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7FA4FC1B46AEBDC57A36-R164-01","test":"TEST-7FA4FC1B46AEBDC57A36-R164-01","status":"NotRun"},{"requirement":"REQ-7FA4FC1B46AEBDC57A36-R167-01","test":"TEST-7FA4FC1B46AEBDC57A36-R167-01","status":"NotRun"},{"requirement":"REQ-7FA4FC1B46AEBDC57A36-R168-01","test":"TEST-7FA4FC1B46AEBDC57A36-R168-01","status":"NotRun"},{"requirement":"REQ-7FA4FC1B46AEBDC57A36-R168-02","test":"TEST-7FA4FC1B46AEBDC57A36-R168-02","status":"NotRun"}]
---

# SQL0 expected rows, refusals and qualification

**Revision 053:** [Scoped design refinement](361-r053-query-implementation-handoff.md); applies only to the named candidate profiles.

**Design only.** The rows below are oracle outputs for [the bounded dialect](97-sql0-dialect-and-entry.md); no SamuelDB SQL engine was executed. Seed the typed relation through the host API, not cross-profile SQL writes. With columns id (Integer PK), price (nullable Decimal), ratio (Rational), label (Text) and active (nullable Bool), use this data at one pinned snapshot:

| id | price | ratio | label | active |
|---:|---:|---|---|---|
| -1 | 12.30 | 1/3 | z | true |
| 2 | NULL | -3/4 | aa | NULL |
| 256 | -0.125 | 1/2 | É | false |
| 9007199254740993 | 12.3 | 1/3 | é | true |

The Decimal 12.30 normalizes to 12.3; the row is not promised to remember its input display scale. Labels use exact UTF-8. Authorized test scope includes predicate and primary-key ordering access for rows shown. Explicit parameter notation in the fixtures identifies a host-supplied value and type, not SQL text interpolation.

| Fixture | Query and inputs | Ordered result |
|---|---|---|
| Q01 | `SELECT id FROM items` | `[-1, 2, 256, 9007199254740993]` |
| Q02 | `SELECT id FROM items WHERE price = 12.30` | `[-1, 9007199254740993]` |
| Q03 | `SELECT id FROM items WHERE price IS NULL` | `[2]` |
| Q04 | `SELECT id FROM items WHERE NOT price = 12.3` | `[256]` |
| Q05 | `SELECT id FROM items WHERE price = 12.3 OR active` | `[-1, 9007199254740993]` |
| Q06 | `SELECT id FROM items WHERE active IS NULL AND price IS NULL` | `[2]` |
| Q07 | `SELECT id FROM items WHERE ratio < $1` ($1 Rational(1/2)) | `[-1, 2, 9007199254740993]` |
| Q08 | `SELECT id FROM items WHERE id = $1` ($1 Integer(9007199254740993)) | `[9007199254740993]` |
| Q09 | `SELECT id FROM items WHERE label = 'é' ORDER BY id ASC` | `[9007199254740993]` |
| Q10 | `SELECT id FROM items WHERE price IS NOT NULL LIMIT 2` | `[-1, 256]` |
| Q11 | `SELECT id FROM items WHERE NULL IS NULL LIMIT 0` | `[]` |
| Q12 | `SELECT id FROM items WHERE price = NULL` | `[]` |

## Required refusals and transition cases

| Case | Example / setup | Assertion |
|---|---|---|
| R01 | SELECT id FROM items WHERE price = 12 | TypeMismatch; no Integer-to-Decimal coercion. |
| R02 | SELECT id FROM items WHERE price = $2, supply one parameter | InvalidParameters before scan; slot holes and count mismatch cannot be ignored. |
| R03 | SELECT id FROM items WHERE NULL = NULL | UnresolvedType; no implicit comparator. |
| R04 | SELECT id FROM items WHERE label = 'z | SyntaxError; consume no valid prefix. |
| R05 | SELECT id FROM items; DELETE FROM items | UnsupportedSql, no row data and no writes. |
| R06 | SELECT id FROM items ORDER BY price or SELECT id FROM items ORDER BY id DESC | UnsupportedSql/order feature; no arbitrary sort or silent ASC rewrite. |
| R07 | SELECT id FROM items LIMIT 0 under scope that cannot enumerate id | Denied or non-disclosing absence; no metadata from an empty success. |
| R08 | Single-row output cap, only final row matches; work budget expires before reaching it | No row or premature EOF claim. Distinguish work budget from returned-row cap. |
| R09 | Begin read, writer publishes replacement, issue SQL against pinned read | Original values only. A new transaction may see replacement. Revoked authorized scope still refuses at publication. |
| R10 | Stored row missing nullable cell or wrong type | Corruption/unavailable under receiving read contract; not automatic NULL or cast. |
| R11 | Query references a hidden column only in a short-circuited predicate | Binding still requires appropriate field visibility; conservatively deny if unsupported. |
| R12 | Resource/cancel after two matched rows are buffered but before publication | Return no partial result; release query-owned cursor and buffer; no mutation/commit evidence. |

## Start here

1. [Lexer](../../crates/samueldb-query/src/language/sql/lexer.contract.md) and [parser](../../crates/samueldb-query/src/language/sql/parser.contract.md): exercise token-prefix cases, malformed parameters, precedence, bounded nesting and EOF, with no execution during parse.
2. [SQL validation](../../crates/samueldb-query/src/language/sql/validation.contract.md) and [parameter binding](../../crates/samueldb-query/src/parameter.contract.md): typed exactness, rights for projected/filtered/ordered columns, stale epoch and shape refusal.
3. [Reference executor](../../crates/samueldb-query/src/execution/executor.contract.md), [model integration](../../tests/integration/model_interoperability.contract.md), and [isolation](../../tests/integration/isolation.contract.md): compare observable row order and null handling against independent typed expected results. Qualify G1-V/D1C separately. A portable parser or a reference oracle alone cannot certify any live SQL profile.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L14: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L52: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L14: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Errors | L1: SQL0 expected rows, refusals and qualification | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | L52: literal candidate | Review context |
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
| Failure/recovery | L32–48, Required refusals and transition cases; L34: &#124; Case &#124; Example / setup &#124; Assertion &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md).

**REQ-7FA4FC1B46AEBDC57A36-R164-01.** MUST preserve existing SQL0 queries, ordered goldens and refusal semantics. Any shared seeded relation used for native qualification MUST be invoked through actual typed inputs and limited to independently admitted semantic overlap, not interpreted as running a SQL text fixture or certifying adapter parity.

**TEST-7FA4FC1B46AEBDC57A36-R164-01 (NotRun; verifies REQ-7FA4FC1B46AEBDC57A36-R164-01).** NotRun: For existing seed, typed Decimal equality using value 12.30 selects IDs -1 and 9007199254740993; IS NULL on price selects ID 2 where admitted. An SQL string passed to the native boundary remains unsupported; Q01–Q12 retain original expectations.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Historical wider SQL0 fixtures unchanged. Add separate prospective exact Q0 overlap parity qualification at identical authorized pinned volatile cut.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-7FA4FC1B46AEBDC57A36-R167-01.** The conformance oracle MUST compare whole ordered typed result and phase-specific error, not just numeric totals or parse success.

**TEST-7FA4FC1B46AEBDC57A36-R167-01 (NotRun; verifies REQ-7FA4FC1B46AEBDC57A36-R167-01).** NotRun: Reuse admitted items fixture with explicit single-field projection versus direct Q0. Then add valid ORDER BY and verify narrower bridge refuses without weakening original SQL0 grammar.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. Keep the original Q01–Q12 and R01–R12 as legacy SQL0 prospective cases only. The following SQ0 cases are independently authored for the newly scoped adapter; no parser/runtime outputs were generated. Reuse the four seed rows at the exact pinned read, with one already preauthorized descriptor for relation items. Displayed Decimal 12.30 is normalized per exact value semantics; never infer an input display scale. The AST shapes below are semantic oracle not a public ABI. The host admits only the materialized descriptor already attached to the same borrowed ReadTxn; SQL cannot catalog-discover or open a replacement Read.

| New case | Request / independent expected result |
|---|---|
| SQ0-A | SELECT id, label FROM items WHERE NOT active OR price = $1 AND id > $2; with Decimal(12.3), Integer(0). Independently expected AST: Select([id,label],items,Or(Not(Field(active)),And(Eq(Field(price),Param(1)),Gt(Field(id),Param(2)))) and one consumed terminator/EOF. Exact typed projected rows in order: (256, É), (9007199254740993, é); row −1 false, row 2 unknown. |
| SQ0-B | SELECT label, id FROM items WHERE ratio < $1, Rational(1/2). Label order remains first, typed Integer second; rows (z,−1),(aa,2),(é,9007199254740993). No comparator coercion or frontend resort. |
| SQ0-C | SELECT id FROM items WHERE price = NULL yields only UNKNOWN and never accepts a row. The complete typed empty result still requires real Q0 exhaustion, drain and one charged transfer; no LIMIT-0 shortcut. |
| SQ0-S | SELECT id FROM items WHERE label = 'z (unclosed literal) is SyntaxError; no bound read request or Query scan/transfer, sanitized span only. The read originally borrowed remains host-owned. |
| SQ0-U | Complete legacy-only shapes SELECT * FROM items, SELECT id FROM items ORDER BY id ASC, SELECT id FROM items LIMIT 0 are explicitly unsupported in SQL0-Q0. Multi-statement/writer suffix, join, DDL/DML, prepared API and alternate wire/server routes are not admitted. No valid prefix or fallback. |
| SQ0-BR | SELECT id FROM items WHERE price = 12 is syntactically inert valid AST, then exact TypeMismatch during bind, never runtime UNKNOWN or provider failure. A $2-only request is invalid parameter association at binding, no partial typed dispatch. |
| SQ0-N | SELECT id FROM other, or unauthorized field on short-circuited right operand, refuse at the pinned descriptor/field authorization boundary; no broad lookup, protected absent-name detail, or cursor creation. |
| SQ0-F | Independently author expected source cut S1; no reread at later S2 if pre-transfer fence, incomplete source, withheld genuine Last/Drained or exhausted result budget. No visible prefix; independently observe charge/disposal and current owner final decision. |
| SQ0-G | Disabled/unsupported SQL0-Q0 or wrong selected host/port refuses before frontend dispatch. Native Q0 and older SQL0 checks remain independent; testkit is not runtime authority. |

Record expected and observed phases separately: profile admission, full parse/AST, exact descriptor binding and authorization, dispatch, source coverage, Q0 transfer, caller-visible outcome and cleanup. Phase-only success is not D4 or D5. Missing sanctioned observation is NotRun/Blocked, not assumed no effects. AST fixture harness must be sandboxed/pure within declared test target; it cannot mint owner proof or share the candidate's parser/binder as its only oracle.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](99-sql0-reference-plan-and-results.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-7FA4FC1B46AEBDC57A36-R168-01.** MUST preserve original SQL0 vectors and independently verify SQL0-Q0 AST, exact bind/typed ordered result and distinct no-effect refusal phases.

**TEST-7FA4FC1B46AEBDC57A36-R168-01 (NotRun; verifies REQ-7FA4FC1B46AEBDC57A36-R168-01).** Proposed NotRun: run SQ0-A/B/C positive controls and S/U/BR/N phase controls under one exact selected profile; compare expected AST and typed rows independently, observe zero scans/transfers for pre-dispatch refusals.

**REQ-7FA4FC1B46AEBDC57A36-R168-02.** MUST bind observable output and resource effects to the original Q0 attempt, separately from parse/bind success and older coverage.

**TEST-7FA4FC1B46AEBDC57A36-R168-02 (NotRun; verifies REQ-7FA4FC1B46AEBDC57A36-R168-02).** Proposed NotRun: SQ0-F with matching syntax and rows but withheld exact drain, local scope fence or insufficient complete-result grant; require no visible prefix, no new read and exactly-owned cleanup. SQ0-G wrong feature must never dispatch.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
