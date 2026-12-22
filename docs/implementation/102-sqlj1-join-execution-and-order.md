---
document_id: "SDB-DOC-CEE3FC475B8AD03CDC41"
title: "SQL-J1 reference join, NULLs, order and resource rules"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 170
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/102-sqlj1-join-execution-and-order"
contract_level: 3
design_path: "docs/implementation/102-sqlj1-join-execution-and-order.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CEE3FC475B8AD03CDC41-R169-01","REQ-CEE3FC475B8AD03CDC41-R170-01"]
test_ids: ["TEST-CEE3FC475B8AD03CDC41-R169-01","TEST-CEE3FC475B8AD03CDC41-R170-01"]
referenced_requirement_ids: []
prior_document_sha256: "99c27e9a0d4b803bd6127550e374dc0bde55baaedfcae235fd2a3fd7dab7a62b"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7e3b05abb9df0f3ee37a4c86360c8cc3c06e3f2bcbfd2f97f7757f2adeaf4b4c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-CEE3FC475B8AD03CDC41-R169-01","test":"TEST-CEE3FC475B8AD03CDC41-R169-01","status":"NotRun"},{"requirement":"REQ-CEE3FC475B8AD03CDC41-R170-01","test":"TEST-CEE3FC475B8AD03CDC41-R170-01","status":"NotRun"}]
---

# SQL-J1 reference join, NULLs, order and resource rules

**Design candidate.** [SQL-J1](101-sqlj1-dialect-and-binding.md) joins authoritative typed row streams, not index truth or read scopes assembled from independent providers. [PostgreSQL’s table-expression rules](https://www.postgresql.org/docs/18/queries-table-expressions.html) are precedent for preserving unmatched LEFT rows and distinguishing ON from WHERE. SQL-J1 uses its own bounded plan, ordering and qualification gates.

## Reference algorithm

1. Validate both role handles, profile and grant at the same admitted snapshot and policy. If LIMIT 0, return a typed empty result only after full authorization and binding. Otherwise walk the left source in logical ascending primary-key order. Reopen an independent right-side iterator at the **same** snapshot per left row; it also walks ascending primary keys. Never use the global latest snapshot for the right side.
2. Charge each visited left row and right candidate, bounded comparator work and pending output memory. Evaluate equijoin first using exact registered scalar equality. A real NULL on either side yields UNKNOWN, which cannot match. If equality is true, evaluate the optional ON residual according to SQL0 truth/short-circuit rules. Only true qualifies. Never compare a virtual absent row as a candidate.
3. Per left row, track whether **any right row passed ON**, before evaluating WHERE. For each qualifying pair in right key order, check WHERE and project only if true. If no pair passed ON and join kind is LEFT, create a result-only right-side null extension and evaluate WHERE against it. An INNER join emits no such row. A pair that passed ON and later failed WHERE does **not** reinstate a synthetic unmatched row. UNKNOWN and false alike fail ON/WHERE. No deduplication, even when projections look identical.
4. A full result has outer ascending PK order and, inside each outer key, inner ascending PK order; synthetic unmatched is its only pair. Omitted ORDER BY has this same order. Apply LIMIT after WHERE, never as an input/candidate cap. A bounded LIMIT may stop only after enough ordered matches are produced and all admission/final checks succeed. Without enough results, continue until valid EOF, or return cancellation, explicit typed data failure or ResourceExhausted. No fallback truncation. Once a qualifying result has been staged, later budget/cancel/revocation before publication still yields no rows; query-owned cursors/buffers release without closing the caller's transaction.

## Observable authority and resource boundaries

- Null extension exists only in the result/predicate role; it never rewrites a stored row, infers an absent foreign key, or bypasses target authorization. A stored right row whose projected field is NULL is not an unmatched row; its non-null primary key remains projected where authorized. A required malformed underlying cell causes the existing read error, not null substitution.
- Charge pair visits incrementally; do not allocate a Cartesian product. Checked grants cover input cursor copies, comparisons, bound operand buffers and retained output. Neither an estimated pair count nor the number of returned rows replaces actual work accounting. At cancellation safe points and final result publication validate current scope. Diagnostics redact private compared values and denied field/object identifiers.
- The reference always permits a bounded nested-loop implementation, not unbounded time or memory. Index/hash/sort-merge, alternate join order and predicate pushdown are optional future improvements only under [proof obligations](103-sqlj1-plan-parity-and-failures.md). No engine has been qualified by this plan.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L12: Observable authority and resource boundaries | Review section |
| Does not own | L12: Observable authority and resource boundaries | Review section |
| Requirements | L1: SQL-J1 reference join, NULLs, order and resource rules | Review section |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L10: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L3: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L1: SQL-J1 reference join, NULLs, order and resource rules | Review section |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L1: SQL-J1 reference join, NULLs, order and resource rules | Review section |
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


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Existing SQL-J1 candidate, not active. Preserve Q0 one-relation contract, prior SQL0/SDL authority and legacy fixture meanings. No source or graph additions are proposed.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md) · [join.contract.md](../../crates/samueldb-query/src/execution/join.contract.md).

**REQ-CEE3FC475B8AD03CDC41-R169-01.** A limit-qualified plan MUST keep stopped-at-result-cap distinct from genuine left/right EOF and preserve valid pair order and already encountered errors. When LEFT needs a synthetic null row, require complete authorized right coverage for that outer row; a partial/right read failure MUST NOT become no-match. No speculative reading past a satisfied cap in the reference plan.

**TEST-CEE3FC475B8AD03CDC41-R169-01 (NotRun; verifies REQ-CEE3FC475B8AD03CDC41-R169-01).** NotRun: Give one left row with a first right TRUE ON match and set LIMIT 1; stop at qualified cap without claiming right EOF. In the no-match counterpart, fail the last right advance; no null-extended result, no buffered prefix.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Narrow default-off sqlj1-local candidate only: two immutable admitted relation roles on one exact synthetic volatile G1-V Read and snapshot, complete nested-loop reference INNER or LEFT. Existing broad SQL-J1 order/limit prose remains applicable only outside this slice; syntactically valid explicit ORDER BY and LIMIT (including zero) are Unsupported by this candidate, not pushed/erased/applied privately. Walk left in ascending qualified PK; for each left occurrence open a fresh right cursor at same bound snapshot and role, scan full ascending right PK to authoritative EOF and drain before next left. The right role is bound upfront even if left completes empty; no right cursor is demanded in that case. No hash/index/sort/spill/reorder/parallel or frontend widening.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [103-sqlj1-plan-parity-and-failures.md](103-sqlj1-plan-parity-and-failures.md) · [104-sqlj1-goldens-and-qualification.md](104-sqlj1-goldens-and-qualification.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [join.contract.md](../../crates/samueldb-query/src/execution/join.contract.md).

**REQ-CEE3FC475B8AD03CDC41-R170-01.** The local join MUST require one same-parent owner attempt, complete left exhaustion and all demanded right traversals examined and drained, with a single Q0-style atomic finish. ON equality+optional residual True marks a real match before WHERE. LEFT emits exactly one virtual typed NULL extension only after matching right EOF with no ON True, then applies WHERE.

**TEST-CEE3FC475B8AD03CDC41-R170-01 (NotRun; verifies REQ-CEE3FC475B8AD03CDC41-R170-01).** NotRun: Try one left whose qualifying right matches but WHERE always False: no synthetic row. Change residual to Unknown so no ON matches: one potential null-extended row. With right truncated before terminal witness, return typed failure with zero public rows; zero left rows still require both roles authorized and verified left EOF.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
