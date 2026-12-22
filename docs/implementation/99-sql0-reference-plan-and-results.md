---
document_id: "SDB-DOC-26F1BB529C28B10A65CA"
title: "SQL0 reference execution, resources and error boundary"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 186
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/99-sql0-reference-plan-and-results"
contract_level: 3
design_path: "docs/implementation/99-sql0-reference-plan-and-results.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-26F1BB529C28B10A65CA-R167-01","REQ-26F1BB529C28B10A65CA-R168-01","REQ-26F1BB529C28B10A65CA-R186-01"]
test_ids: ["TEST-26F1BB529C28B10A65CA-R167-01","TEST-26F1BB529C28B10A65CA-R168-01","TEST-26F1BB529C28B10A65CA-R186-01"]
referenced_requirement_ids: []
prior_document_sha256: "68a0c6ddeace6a0d39831c322b784ceaced32584fc63b2a275e9021d2cfdd673"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b1217ea8cd11e08c235d6dcd746ee29ab982cb2f459d84f75525170560b074f3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-26F1BB529C28B10A65CA-R167-01","test":"TEST-26F1BB529C28B10A65CA-R167-01","status":"NotRun"},{"requirement":"REQ-26F1BB529C28B10A65CA-R168-01","test":"TEST-26F1BB529C28B10A65CA-R168-01","status":"NotRun"},{"requirement":"REQ-26F1BB529C28B10A65CA-R186-01","test":"TEST-26F1BB529C28B10A65CA-R186-01","status":"NotRun"}]
---

# SQL0 reference execution, resources and error boundary

**Revision 053:** [Scoped design refinement](357-r053-query-depth-contract.md); applies only to the named candidate profiles.

**Design only.** Read a single bound relation at an admitted snapshot through the existing typed read and authorization ports. The reference plan is **authorized ascending primary-key scan → filter → projection → result cap**; an equivalent point-read shortcut is optional only after parity evidence. Use [typed row/read definitions](73-d1c-rows-keys-and-reads.md) and [G1-V resource behavior](87-g1v-resources-errors-and-cv1.md). Never access raw providers or serialize host floats.

1. Acquire/validate the pinned read transaction, scope, authorized selected columns and effective resource grants. If scope, profile, policy or snapshot token is invalid at admission or publication, return explicit Denied/StaleScope/Expired as applicable rather than reuse a different scope. Caller owns its transaction; query-owned scan cursors and reservations close on all paths. Limit 0 returns a typed empty result only after full bind and authorization, without a row scan.
2. Walk admitted rows in logical ascending primary-key order under typed comparator. Validate stored shape, explicit nulls and key equality. Missing field or type on the authoritative read path is not a valid row. WHERE filters before the limit; false/unknown never consume result count. Read next bounded page with same snapshot token; no cached stale answer or output beyond verified page. If budget cannot finish scanning when no LIMIT is set, return ResourceExhausted instead of truncation. A defined LIMIT truncates only the set of matching rows by contract, never provider errors as EOF.
3. Accumulate typed row batches in a bounded private result buffer, but return only complete result on success in this profile. Statements do not produce a post-return stream, continuation or partial success. Check byte/row/CPU/nesting budgets, bounded cancel safe points and current authorization before publication. If validation, provider I/O, cancellation or deadline fails before controlled publication, release buffers, redact diagnostics and return no rows. Data already delivered to an authorized host cannot be recalled; do not promise otherwise on later revocation.
4. Results contain profile marker, typed field descriptors in exact projection order, nullable cells, typed values and scoped snapshot evidence. No generic JSON number or display scale is introduced by this API. Type/schema equality is separate from render preference. No matched-row/result caps from visited row count, and a limit over budget refuses rather than silently reducing it. When role predicates or policy transformations cannot be faithfully executed by this candidate, reject rather than skipping them.

For optimizer proponents, sufficient parity includes not just same values but exact order, NULL behavior, same read and authorization scope, same limit placement and safe documented error/quality semantics. Do not turn off the reference path or accept operator swapping merely because a microbenchmark improved. Later features (persistent prepared plans, arbitrary sort/pagination, joins/window operators, writes, protocols) have distinct gates.

File seams: [SQL parser](../../crates/samueldb-query/src/language/sql/parser.contract.md), [SQL validation](../../crates/samueldb-query/src/language/sql/validation.contract.md), [statement](../../crates/samueldb-query/src/statement.contract.md), [executor](../../crates/samueldb-query/src/execution/executor.contract.md), [filter](../../crates/samueldb-query/src/execution/filter.contract.md). No new build dependency or file path by this design.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L1: SQL0 reference execution, resources and error boundary | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | L14: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: SQL0 reference execution, resources and error boundary | Review section |
| Security | L5: literal candidate | Review context |
| Errors | L1: SQL0 reference execution, resources and error boundary | Review section |
| Recovery | L9: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: SQL0 reference execution, resources and error boundary | Review section |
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

Adapter borrows host-checked Q0 port, not an independent snapshot or Core token. Output only after existing owner Q0 atomic transfer, no separate streaming, truncation, sorting or typed value conversion.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-26F1BB529C28B10A65CA-R167-01.** Adapter MUST preserve original Q0 refusal and complete owned output scope without attempting a different backend.

**TEST-26F1BB529C28B10A65CA-R167-01 (NotRun; verifies REQ-26F1BB529C28B10A65CA-R167-01).** NotRun: Cancel after exhausted/drained scan before owner finish. No rows or successful empty outcome, same refusal as direct Q0.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [97-sql0-dialect-and-entry.md](97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](98-sql0-binding-and-exact-predicates.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-26F1BB529C28B10A65CA-R168-01.** MUST forward only the admitted explicit Projection with optional Filter into the existing native Q0 reference route and use its complete charged result/typed refusal as sole execution evidence. Valid star, ORDER BY or LIMIT syntax remains unavailable to the bridge even if optimization would be inert; a malformed suffix stays lexical/parse refusal, never executed prefix.

**TEST-26F1BB529C28B10A65CA-R168-01 (NotRun; verifies REQ-26F1BB529C28B10A65CA-R168-01).** NotRun: SELECT a FROM t LIMIT 0, ORDER BY primary ASC, and SELECT * are valid broader SQL0 but unsupported here. SELECT a FROM t LIMIT is malformed. None looks up model metadata or invokes Q0; ordinary allowed SELECT a FROM t returns only complete transferred output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

Q0-ORDER1 is a separate proposed typed profile. This existing adapter continues to refuse all ORDER BY and LIMIT requests before host metadata or execution; no syntax, capability advertisement, defaults or activation changes are inherited. A future SQL extension would need its own binding, collation, NULL and compatibility design.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [logical_plan.contract.md](../../crates/samueldb-query/src/logical_plan.contract.md) · [physical_plan.contract.md](../../crates/samueldb-query/src/physical_plan.contract.md).

**REQ-26F1BB529C28B10A65CA-R186-01.** SQL0-Q0 MUST NOT start the proposed typed order cell from valid broader SQL ordering syntax.

**TEST-26F1BB529C28B10A65CA-R186-01 (NotRun; verifies REQ-26F1BB529C28B10A65CA-R186-01).** O-07: valid SELECT label FROM t ORDER BY score ASC still returns existing unsupported disposition, no catalogue lookup or typed order attempt.
