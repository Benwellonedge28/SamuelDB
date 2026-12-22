---
document_id: "SDB-DOC-47021B01C26373A9AD32"
title: "P054: exact SQL grouping and aggregation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 172
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/222-p054-exact-sql-grouping"
contract_level: 3
design_path: "docs/implementation/222-p054-exact-sql-grouping.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-47021B01C26373A9AD32-R172-01"]
test_ids: ["TEST-47021B01C26373A9AD32-R172-01"]
referenced_requirement_ids: ["F17","P054"]
prior_document_sha256: "e46a1a4e7e813cb494592657bc648f7cbd6b881666ef00444e1abf8d23bcfa6e"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f9ab6f05fd47f5fb754b1b92696f5a6edd8bf3287b11b0892f3e8b5ab97176d9"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-47021B01C26373A9AD32-R172-01","test":"TEST-47021B01C26373A9AD32-R172-01","status":"NotRun"}]
---

# P054: exact SQL grouping and aggregation

**Revision 050:** [Scoped design refinement](339-r050-query-evolution-contract.md); this takes precedence for its named first profiles only.

**F17 analytics profile.** Admit one qualified source, admitted typed selector/predicate, optional GROUP BY expressions and HAVING, and outputs restricted to group expressions and COUNT(*), COUNT(expr), SUM, MIN, MAX. Use exact comparator/equality under bound descriptors and configured resource budget. No implicit float, windowing, DISTINCT or approximate mode. AVG reserved until exact rational/shared rounding context qualifies. [PostgreSQL aggregate documentation](https://www.postgresql.org/docs/12/functions-aggregate.html) illustrates common empty-result behavior, not promised SQL dialect equivalence.

Authorize row visibility and field aggregate/group rights before grouping. Group typed Nulls together without silently grouping missing/unavailable attributes; type/nullability must be bound at compile time. WHERE keeps TRUE only; HAVING runs after aggregate finalization with explicit three-valued truth. COUNT(*) counts authorized rows in arbitrary-precision Integer. COUNT(expr) ignores Null. SUM exact typed Integer/Decimal/Rational per descriptor, MIN/MAX use qualified total order; discard Null operands. SUM/MIN/MAX with no values return typed Null. Ungrouped empty input yields one aggregate row; grouped empty input none. No unstated ordering. Budget exact state/update per group; refuse exhaustion without truncated success. Parallel reduction only if exact logical equivalence, stable ties for any operand representation, coverage and resource protocol qualify.

Fixtures [1,Null,3] → counts 3 and 2, SUM 4. Empty groups, null-only groups and denied inputs differ exactly as specified. Base numeric error cannot approximate. All output uses existing AUTH1 publication fence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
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


## Revision 172 — GROUP0 exact grouped aggregation handoff

Narrow named GROUP0 (agg0-grouped) is typed-only local and not P054 SQL, HAVING, WHERE, MIN/MAX, multiple group keys, parallel or protected. Rows come from one originally authorized typed RelationID and exact frozen G1-V Q0 read. Content of one admitted grouping field must have Integer declared type; if nullable, all explicit Integer NULLs form one distinct group, never interpreted as Integer zero. Missing, invalid or ungranted data does not become a group. Exact numeric group key comparison only, no raw CV1 byte ordering, locale, hash identity, cast or machine-width key. Canonically equal signed values share one group. Return groups in ascending exact Integer order, NULL last, with order defined by GROUP0 itself not a requested ORDER BY. Each reducer role is an ordered positional AGG0-style CountRows, CountField (admitted scalar), or SumInteger; repeated roles preserve position and charge. Authorized exhausted empty emits zero group rows, not the separate global identity row. Current scope must admit key use, implicit source key order, measures and disclosure of group keys, existence/NULL bucket and derived counts/sums. Explicitly exclude AUTH1 policy transformations or independently changing policy function; the already checked G1-V local release gate controls this profile. No claim for broader P054 or D5.

Controlling design references: [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-47021B01C26373A9AD32-R172-01.** GROUP0 MUST separate explicit typed NULL key, exact Integer zero and absent/malformed field, publishing only a complete authorized ordered group set.

**TEST-47021B01C26373A9AD32-R172-01 (NotRun; verifies REQ-47021B01C26373A9AD32-R172-01).** NotRun: input keys -1, 0, explicit NULL and 18446744073709551616 in shuffled encounter order; result numeric ascending then one NULL group. Missing key in otherwise same trace produces no result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
