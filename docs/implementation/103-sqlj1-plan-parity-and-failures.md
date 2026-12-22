---
document_id: "SDB-DOC-7C7886C5DA8900968F96"
title: "SQL-J1 equivalence and failure contract"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 170
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/103-sqlj1-plan-parity-and-failures"
contract_level: 3
design_path: "docs/implementation/103-sqlj1-plan-parity-and-failures.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7C7886C5DA8900968F96-R169-01","REQ-7C7886C5DA8900968F96-R170-01"]
test_ids: ["TEST-7C7886C5DA8900968F96-R169-01","TEST-7C7886C5DA8900968F96-R170-01"]
referenced_requirement_ids: []
prior_document_sha256: "b71e8b1e5db2896c155263cfe8021e16d5accb37138b1f62d43b386b1db3c9be"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a5c1cb7721a2def8b75cf45448818204f742d636e9e56b8653ce3a6e39764dce"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7C7886C5DA8900968F96-R169-01","test":"TEST-7C7886C5DA8900968F96-R169-01","status":"NotRun"},{"requirement":"REQ-7C7886C5DA8900968F96-R170-01","test":"TEST-7C7886C5DA8900968F96-R170-01","status":"NotRun"}]
---

# SQL-J1 equivalence and failure contract

**Revision 065:** [JPAR1](406-r065-native-parallel-equijoin.md) is opt-in with an explicit eager-validation envelope, not automatic replacement of the reference.

**Revision 048:** [Scoped design refinement](322-r048-query-index-contract.md); this takes precedence for its named first profiles only.

The [nested-loop plan](102-sqlj1-join-execution-and-order.md) is the only initial qualified *design target*. Other plans remain disabled until measured against it. Results of an abstract oracle do not authorize a provider, release or optimizer substitution.

| Proposed optimization | Required equivalence proof | Why the naive version fails |
|---|---|---|
| Right lookup on known unique Primary Key | Same scoped snapshot, key type and comparator, residual and postfilter, required typed result ordering, and explicit storage/policy failure semantics preserved for the admitted lookup protocol. | An unrelated snapshot or incomplete index can invent an unmatched row. Direct lookup is not proof that a failed input was exhausted. |
| Hash join | All eligible right rows at pinned frontier, full canonical comparator equality recheck, exact type/encoding compatibility and NULL exclusion; exact multiplicity and reorder to prescribed output order before publication. | Collision can create equality; incomplete bucket/partial scan can miss matches; hash iteration order changes LIMIT. |
| ON or WHERE pushdown | Same authority and full result on both sides, correct tri-valued behavior and outer preservation proof for each expression. Bind permission even if eliminating work. | Moving a right predicate from ON to WHERE can erase unmatched left rows; moving WHERE inside ON can resurrect them. |
| Resource and fault behavior | Either the optimized path stays within documented error-coverage contract and commits no partial result, or reject it for that capability. Preflight captures scoped grants, cancel points and fallibility. | “Same rows when no fault” does not justify treating a damaged member or incomplete scan as verified absence. |

Exercise nonunique keys, exact cross-width Integer and Decimal, UTF-8 type equivalence, residual UNKNOWN, matched-right-real-NULL vs synthesized-null, and limit after projection independent of visited pairs. On left no-match, establish complete authorized right-scan EOF or separately verified proof of no candidate. If a read is denied, corrupt, incomplete, expired or canceled, output no ordinary query result; no-matches is a data result, not a fallback error.

Operator seams: [SQL validation](../../crates/samueldb-query/src/language/sql/validation.contract.md) and [logical plan](../../crates/samueldb-query/src/logical_plan.contract.md) retain both roles and separate ON/WHERE. [Join](../../crates/samueldb-query/src/execution/join.contract.md) produces typed pairs; [filter](../../crates/samueldb-query/src/execution/filter.contract.md) filters; [executor](../../crates/samueldb-query/src/execution/executor.contract.md) owns budget and buffered publication. Catalog and security remain authoritative; provider or index returns observations/candidates only. No new cross-crate edges or Rust sources are required.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | L16: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L18: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L18: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L1: SQL-J1 equivalence and failure contract | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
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
| Failure/recovery | L2–21, SQL-J1 equivalence and failure contract; L8: The [nested-loop plan](102-sqlj1-join-execution-and-order.md) is the only initial qualified *design target*. Other plans remain disabled until measured against it. Results of an abstract oracle do not authorize a provider, release or optimizer substitution. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Existing SQL-J1 candidate, not active. Preserve Q0 one-relation contract, prior SQL0/SDL authority and legacy fixture meanings. No source or graph additions are proposed.

Controlling design references: [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [104-sqlj1-goldens-and-qualification.md](104-sqlj1-goldens-and-qualification.md).

**REQ-7C7886C5DA8900968F96-R169-01.** Eligibility for any optional join plan MUST be proved before execution; incomplete right candidates cannot certify absence, post-start failure cannot trigger a restart or hybrid plan, and result-cap termination is not a proof of complete inputs. Compare exact row order, multiplicity, NULL provenance and encountered refusal boundaries against reference.

**TEST-7C7886C5DA8900968F96-R169-01 (NotRun; verifies REQ-7C7886C5DA8900968F96-R169-01).** NotRun: Supply a candidate matching the positive table but omitting one right key shard, with a LEFT null extension appearing where omitted data would match. Refuse eligibility before scan; a separate injected runtime failure never restarts a different path.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed sqlj1-local candidate only. Preserve Q0, SQL0-Q0, broader SQL-J1 and SDL authority, legacy syntax and fixture meanings. No runtime activation, graph or format change.

Controlling design references: [101-sqlj1-dialect-and-binding.md](101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](102-sqlj1-join-execution-and-order.md) · [104-sqlj1-goldens-and-qualification.md](104-sqlj1-goldens-and-qualification.md).

**REQ-7C7886C5DA8900968F96-R170-01.** Sqlj1-local MUST use only the qualified nested-loop reference and inherited pair order. Do not admit any optional index, hash, sort-merge, reordered source or pushdown that changes evaluation. Complete output needs authoritative full ordered source traversal and confirmed child drain; no stop-at-cap proof for this no-LIMIT cell.

**TEST-7C7886C5DA8900968F96-R170-01 (NotRun; verifies REQ-7C7886C5DA8900968F96-R170-01).** NotRun: Provide an otherwise valid index and equivalence assertion and then deny reference read availability. Refuse the cell; no alternate path, no result prefix, and no admission of wider JPAR1.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
