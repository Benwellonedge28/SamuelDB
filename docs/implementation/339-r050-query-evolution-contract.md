---
document_id: "SDB-DOC-7466AF3E2C01643F2EA4"
title: "Deterministic aggregate representatives, recursive identity and profiling disclosure"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/339-r050-query-evolution-contract"
contract_level: 3
design_path: "docs/implementation/339-r050-query-evolution-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F23","F59","F73","F83"]
prior_document_sha256: "b023a6dfca83441982c5338bfaf30a542a17357732c49b001b0918bcf7637802"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c9832d07eab81121fea221a6859c5f0f42d255da0ed0001656611e88bff5b00d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Deterministic aggregate representatives, recursive identity and profiling disclosure

**Revision 059:** [Scoped design refinement](400-r059-adaptive-policy-contract.md); applies only to the named candidate profiles.

**Revision 050 candidate · F17/F23/F59/F73/F83.** Refines [exact grouping](222-p054-exact-sql-grouping.md), [derived equality](322-r048-query-index-contract.md), [relationship recursion](38-temporal-relationships-and-recursion.md) and [query profiling](master-subdesigns/M15-query-profiling.md).

## Separate comparison equality from result representative

Group membership uses its existing comparator and compatible derived equality key. For the projected key tuple choose the unsigned lexicographically least complete canonical typed output encoding among authorized contributing rows, including explicit display metadata where the output descriptor carries it. Use one typed Null representative per descriptor. MIN/MAX first find extremes by comparator, then use the same byte reduction over equal extrema. Preserve the chosen input representation; no hashing/display sort, rounding, normalization of projected scale or influence from denied rows. The least-byte reducer is associative across spills or partition merges. Fixture 1.0 and 1.00 belong to one authorized group with COUNT 2; serial, reversed and partitioned evaluation yield the same bytes selected from one input, not a fabricated decimal.

## Full recursive tuple, not just visited node

In the bounded first UNION profile with one positive recursive reference, each frontier consists of newly admitted full bound tuples at one cut. Duplicate equality covers every state field read by the recursive term, not merely final projected fields or node. Record path evidence separately; a path-dependent recursive term requires another profile. Empty frontier proves fixed point; grant exhaustion or cancellation is incomplete, not termination. UNION ALL preserves occurrences and must have admitted explicit bounds. Fixture seed (A,red) and (A,blue), only blue reaches B. A node-only visited shortcut is invalid; a repeating identical tuple under UNION can terminate normally.

## Profile fields default denied by provenance

Only allow counters derived entirely from authorized emitted data or explicit caller-owned limits and metadata with final policy check. If any contributing access can include policy-filtered rows or shared statistics, internal scan counts/timing, spills, fanout and cardinality estimates remain Unavailable independent of whether hidden rows happen to exist. No opening rows merely to obtain estimate metadata. Two datasets with identical visible output, where hidden rows cause only one spill, produce identical approved profiling fields and availability aside from opaque request correlation. Revocation before publication prevents partially completed success. This is not a general timing-channel guarantee.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L17: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L13: literal candidate | Review context |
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
