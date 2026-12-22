---
document_id: "SDB-DOC-AE45A12B2C1F40EE8FED"
title: "Canonical distribution, graph paths and signed time buckets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/318-r047-model-canonical-and-exact-semantics"
contract_level: 3
design_path: "docs/implementation/318-r047-model-canonical-and-exact-semantics.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F39","F40","F43","F45"]
prior_document_sha256: "661caa548cb5dc19dd8d5ff30a08436cd7c8f0797cf02a6354c17763a0d63881"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5acb0fc276e0120a42cfde2d03d17706f50f860ca449b0d04dee4e4d22cec6d0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Canonical distribution, graph paths and signed time buckets

**Revision 047 candidate · F08/F39/F40/F43/F45.** Refines [distribution types](master-subdesigns/M08-probability-distributions.md), [graph algorithms](master-subdesigns/M09-undirected-graph-and-algorithm-profiles.md) and [time-series downsampling](master-subdesigns/M09-expiration-and-downsampling.md). Existing type, transaction, resource and policy owners remain authoritative.

## Discrete exact distribution

PMF1 admits only catalog domains with canonical-byte equality and, where an order is advertised, comparator equality exactly matching canonical identity. Payload is CV1 Sequence [Text("PMF1"), Bytes(domain_manifest_digest), Sequence(entries)]. Each entry is [key, reduced Rational(mass)]. Strict encoding requires nonempty entries sorted by unsigned lexical canonical key bytes, with strictly positive masses, unique keys and exact mass sum one. Constructors may sort budgeted inputs, but the strict decoder never repairs ordering, duplicate keys or zeros. Provenance is separate metadata, not distribution equality. Negotiation of this profile does not assign or change an existing core tag. Fixture: reversed constructor order produces identical bytes; reversed canonical payload is invalid. Key order for the payload need not match a query comparison such as 2<10.

## Equal-length path ordering

Bound this PATH1 refinement to authorized unit-weight graph edges. FIFO breadth-first search orders admitted neighbors by scoped canonical edge ID, then scoped destination ID; mark visited on enqueue and retain the first parent. A zero-hop path requires an authorized existing start; hidden and absent destinations receive the same visibility-safe outcome. Search closes when goal is dequeued or the admitted frontier is demonstrably exhausted; a canceled/truncated search is not NoPath. Do not use index order as an implicit tie rule. Fixture: A–02–B–09–D and A–01–C–ff–D choose C; if C is denied, choose B. Unknown prior comparators are refused, not used to recover a cursor.

## Downsampling before and after origin

DOWNSAMPLE1 first accepts fixed ticks and positive integer width in one pinned time context. Index k is mathematical floor((tick−origin)/width) with exact intermediates; use [origin+k·width,origin+(k+1)·width). Charge batch and numerical work before expansion. Output for each explicitly requested bucket includes coverage, observed_count, numeric_count and sum. Unknown coverage suppresses completeness and numeric summaries. A complete empty bucket returns (0,0,Null); a complete all-null bucket returns positive observed_count, zero numeric_count and Null; exact commensurate terms may sum to numeric zero. Keep source and prior summaries independently versioned; rebuild before a comparator/anchor change assumes authority. At origin 0,width 5, −1→[−5,0), 0→[0,5), and 5→[5,10); an event containing Null is not absence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L15: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: Equal-length path ordering | Review section |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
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
