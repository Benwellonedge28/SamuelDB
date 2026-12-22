---
document_id: "SDB-DOC-F7B7E18FAC5891EB4BFD"
title: "Comparator parity for sort spills, window frames and bitmap truth"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/347-r051-query-engine-contract"
contract_level: 3
design_path: "docs/implementation/347-r051-query-engine-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F18","F46","F47","F59","F83"]
prior_document_sha256: "a04a4d5b022aab488b05a38689b1cf7a1a805a4bdd01dae7f1c298926dc66a45"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ac8e7b62b6afa1c7403fe03f27f786390673cd6f009e3dd694fba40d1858fadb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Comparator parity for sort spills, window frames and bitmap truth

**Revision 064:** [Protected spill and exact sort](405-r064-protected-parallel-sort-spill.md) binds run lineage and current authorization through release.

**Revision 051 candidate · F17/F18/F46/F47/F59/F83.** Refines [query engine](07-query-runtime-and-indexes.md), [first window profile](master-subdesigns/M15-analytical-window-functions.md) and [bitmap capability](features/F46.md). External dialect parity requires separate evidence.

## Merge qualified protected runs only

Bind each sorted run to same snapshot, schema/policy generation, ordered comparator bundle (type, collation version, direction, explicit NULL placement), ordering guarantee and any approved total-order tie keys. Validate all run descriptors before merge. Apply NULL placement before direction, reversing only non-NULL order. Neither run arrival nor raw storage bytes may decide visible ties. Ordered exact-prefix/resumable LIMIT requires total bound order; otherwise the requested guarantee refuses. An incompatible run cancels the merge and releases spill reservations without presenting complete output. DESC NULLS FIRST over [NULL,2] and [3,1] yields [NULL,3,2,1]; a mismatched collation generation refuses.

## Binding failure differs from an empty frame

Reject UNBOUNDED FOLLOWING lower or UNBOUNDED PRECEDING upper, and category reversal in order PRECEDING < CURRENT ROW < FOLLOWING. Offset zero retains its specified category for binding checks. Same-category offsets that cross at runtime make empty frames, not a schema error. Use exact checked signed endpoints and intersect with [0,n−1] without clamping a reversed interval into a single row. LEAD/LAG use eligible partition position, not the aggregate frame. ROWS BETWEEN 7 PRECEDING AND 8 PRECEDING gives COUNT=0, SUM=NULL; starting FOLLOWING and ending PRECEDING fails binding.

## Truth masks over one authorized universe

A certified exact bitmap binds snapshot/generation, authorized universe and comparator/predicate version, with disjoint TRUE and FALSE sets. UNKNOWN means neither only with independently verified complete predicate coverage. NOT swaps sets; AND is (intersection true, union false); OR is (union true, intersection false). WHERE produces TRUE and authoritative recheck. If an operand may fail, move to reference evaluation unless that profile proves full order/error parity; never complement candidates or expired masks. Values a=1,b=2,c=NULL with denied d: NOT(value=1) emits only b. Mixed cuts or unverified coverage cannot synthesize UNKNOWN.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L17: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | L11: Binding failure differs from an empty frame | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | L12–15, Binding failure differs from an empty frame; L14: Reject UNBOUNDED FOLLOWING lower or UNBOUNDED PRECEDING upper, and category reversal in order PRECEDING < CURRENT ROW < FOLLOWING. Offset zero retains its specified category for binding checks. Same-category offsets that cross at runtime make empty frames, not a schema error. Use exact checked signed endpoints and intersect with [0,n−1] without clamping a reversed interval into a single row. LEAD/LAG use eligible partition position, not the aggregate frame. ROWS BETWEEN 7 PRECEDING AND 8 PRECEDI […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
