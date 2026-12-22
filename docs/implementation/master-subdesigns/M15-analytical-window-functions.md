---
document_id: "SDB-DOC-F983FF594E38C8180BCC"
title: "M15 subdesign: analytical window functions"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M15-analytical-window-functions"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M15-analytical-window-functions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-F983FF594E38C8180BCC-E1F46BF1B7"]
referenced_requirement_ids: []
prior_document_sha256: "51426808acbec80a2a4d06ee44cd4e17632d45e0273781089b0886b31c8d96be"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "289727508df92e4bf786fe2ea5510b3fe7b8cc5790afb98034d708b1a23796e8"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"failure":["TEST-F983FF594E38C8180BCC-E1F46BF1B7"],"verification":["TEST-F983FF594E38C8180BCC-E1F46BF1B7"]}}
---

# M15 subdesign: analytical window functions

**Revision 051:** [Scoped design refinement](../347-r051-query-engine-contract.md); applies only to the named first profiles.

**Master source:** §15.2, window functions. **Owners:** typed query IR, execution, exact numeric and resource/spill owners. **Gate:** G6 qualified analytical SQL extension; relational subset and exact ordering first. See [query/index](../07-query-runtime-and-indexes.md) and [incremental views](../32-incremental-exact-views.md). It adds row-preserving analytics, not a new storage/commit authority. Native [Safe Rust](../52-safe-rust-and-contract-governance.md) only. Reuse existing query operator, sort, aggregation, expression and spill contracts.

## Typed plan and default semantics
WindowOp(input snapshot and authorized row stream, partition expressions, ordered expressions with comparator/null placement, frame unit/bounds, measures, declared numeric context). Bind SQL OVER/PARTITION BY/ORDER BY before execution; a window sees rows after qualifying filters/grouping per declared SQL plan and before final user ORDER BY. Result preserves one row per input at this stage. Window order does not guarantee output order absent final ORDER BY. Partition equality and peer grouping use declared comparable types and null semantics; explicit unsupported collation fails. Named windows may reuse a frozen template, never a caller's security scope.

First profile supports ROWS with UNBOUNDED PRECEDING, CURRENT ROW, non-negative N PRECEDING/FOLLOWING and UNBOUNDED FOLLOWING, by validating offsets and bound ordering, forming the logical interval with checked displacement, then intersecting it with the partition; a frame wholly outside the partition stays empty rather than snapping both endpoints to a row; v1 does not expose unsupported offset/gaps clauses as equivalent. If ORDER BY exists without explicit frame, use RANGE UNBOUNDED PRECEDING TO CURRENT ROW (includes peers equal on the complete declared ORDER BY tuple); without ordering default whole partition for supported aggregates. Qualify default peer-aware RANGE even if general RANGE/GROUPS offset profiles are later independently gated. Unsupported RANGE numeric/time offsets, GROUPS offsets, frame EXCLUDE, DISTINCT/IGNORE NULLS reject until their own declared rule/fixtures. Empty frame yields COUNT=0 and SUM/AVG=NULL. An aggregate candidate excluded from a profile does not become supported merely because its empty result is documented. SUM/AVG use exact domain (AVG may be named exact rational or explicit rounding context); no wrap or float conversion. Implement ROW_NUMBER, RANK and DENSE_RANK as non-null exact integers; this first profile requires explicit ORDER BY for ranking functions. LEAD/LAG return the value expression type with nullable result, accept checked nonnegative offsets, and use a type-checked explicit default or NULL beyond the partition. First window aggregates are COUNT (non-null exact integer) and SUM (nullable promoted exact type); AVG waits for an explicitly qualified rational or named rounded profile. Ranking and LEAD/LAG use partition/order, not aggregate frame. When determinism requested for ROW_NUMBER, LEAD/LAG or ROWS-relative sensitivity, require total order via explicit qualified tie-break, or expose that peer ordering is unspecified—do not claim reproducible digest for ambiguous ordering. Later functions publish exact frame/dependency behavior.

## Execution and failure
Bind and authorize fields before grouping. Sort bounded batches by partition/order with stable internal identity only where permitted; use limited buffer/deque when valid, bounded protected spill for large partitions, validate comparator context, and charge sorting, state and arithmetic. A partition snapshot stays coherent while base rows change; cancellation frees spills/reservations and terminates batch status. A timed-out stream cannot present prefix rows as complete, even if several partitions calculated. Optimizations must preserve visible values/order obligations, peer multiplicity, flags, and policy. Distinguish invalid frame, unsupported profile, explicit incomplete and denied/cancelled.

## Acceptance
- For ordered rows with keys [1,1,2] and amounts [10,20,30], default peer-aware running SUM is [30,30,60]; explicit ROWS with unique secondary order yields [10,30,60]. RANK=[1,1,3] and DENSE_RANK=[1,1,2].
- At the first row, ROWS BETWEEN 2 PRECEDING AND 1 PRECEDING is empty (COUNT=0 and SUM=NULL); exact grouped values near large numeric bounds and stable predicate scopes match reference.
- Missing tie break when deterministic row offsets required fails, invalid frame bounds reject before work, and unauthorized fields never materialize to spill.
- Cancel high-cardinality multi-partition job. Verify no durable mutation and no completed report/receipt for an aborted prefix; refine spill results equal CPU reference.
 
References: [PostgreSQL window functions](https://www.postgresql.org/docs/current/functions-window.html) and [window syntax](https://www.postgresql.org/docs/current/sql-expressions.html#SYNTAX-WINDOW-FUNCTIONS); these are semantic reference points, not dialect parity claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L10: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L10: literal candidate | Review context |
| Algorithms | L5: literal candidate | Review context |
| State management | L8: literal candidate | Review context |
| Integration | L8: literal candidate | Review context |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Execution and failure | Review section |
| Reliability | L7: Typed plan and default semantics | Review section |
| Recovery | L19: literal candidate | Review context |
| Persistence | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | L5: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Implementation plan | L10: literal candidate | Review context |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Execution and failure | Review section |
| Open issues | L8: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F983FF594E38C8180BCC-E1F46BF1B7 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L13–15, Execution and failure; L14: Bind and authorize fields before grouping. Sort bounded batches by partition/order with stable internal identity only where permitted; use limited buffer/deque when valid, bounded protected spill for large partitions, validate comparator context, and charge sorting, state and arithmetic. A partition snapshot stays coherent while base rows change; cancellation frees spills/reservations and terminates batch status. A timed-out stream cannot present prefix rows as complete, even if several partitio […]; existing IDs TEST-F983FF594E38C8180BCC-E1F46BF1B7 | Review applicability and completeness |
| Acceptance evidence | L16–24, Acceptance; L17: - For ordered rows with keys [1,1,2] and amounts [10,20,30], default peer-aware running SUM is [30,30,60]; explicit ROWS with unique secondary order yields [10,30,60]. RANK=[1,1,3] and DENSE_RANK=[1,1,2].; existing IDs TEST-F983FF594E38C8180BCC-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
