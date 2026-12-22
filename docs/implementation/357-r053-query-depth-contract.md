---
document_id: "SDB-DOC-4429CACB0497FD19CC53"
title: "Deterministic plan choice, redacted explain and typed mixed-model joins"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/357-r053-query-depth-contract"
contract_level: 3
design_path: "docs/implementation/357-r053-query-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F23","F52","F59","F74","F83"]
prior_document_sha256: "0c7b4ee70a9649d04a601f6b6b8c2558cbc541cc8ca39ce3ccc6669edad103f0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c2ed0397b823a55068dc89c48dad10dd3f587e67313087590d7c26aa92b51f37"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Deterministic plan choice, redacted explain and typed mixed-model joins

**Revision 053 candidate · F17/F23/F52/F59/F74/F83.** Refines [query execution](07-query-runtime-and-indexes.md), [explainable optimizer](262-p079-explainable-optimizer.md), [UIR authority](107-sdl-universal-ir-and-authority.md) and [guarded rewrite parity](322-r048-query-index-contract.md).

## Same frozen decision context, same plan

An opt-in deterministic choice pins normalized semantic request, exact admitted candidates, bound schema/authority/features, integer cost-model version and statistics snapshot, and resource class. Remove ineligible plans first. Compare cost tuple lexicographically, then canonical structural plan bytes; no pointer, arrival, wall clock, hash iteration, locale or online tuning may break ties. Canonicalize only agreed unordered metadata, never operand order or bound semantic identity. Cost failure does not supply zero; use explicitly qualified named reference or refuse. Fixture equal-cost A/B under reversed enumeration gives same plan; loss of eligibility for B changes decision context and cannot count as nondeterminism.

## Explain only the public projected structure

Build an authorized public operator tree before assigning IDs. Replace each protected policy subtree with one constant PolicyBarrier leaf that conveys no descendants, original arity, hidden reasons, timing or private plan hash. Number in canonical child-role order, with bounded sanitized schema. Truncation is visibly incomplete and authority is rechecked before release. An explain preview performs no data reads or effects to estimate protected values. Fixture one versus three hidden predicate nodes yield identical public tree/IDs/reason classes. An old reader cannot interpret an unknown required output schema as its existing one.

## Mixed-model edge preserves path semantics

First candidate is read-only local relation-to-document equijoin within the same authorized store, transaction and snapshot. Bind relational type/comparator plus document schema/path descriptor, exact field identity, multiplicity and missing/null semantics. Admit only a path declared for at most one exact scalar value or typed Null/Missing. Missing and Null both cannot match equals but remain distinct until an explicit projection conversion. Non-scalar/multivalued values refuse under the exact schema; no selecting first element or silently widening. Verify snapshots agree before any result can publish. Fixture {code:7}, {code:null}, {}, {code:[7]} against relational key 7: only matching scalar row qualifies, and invalid array fixture refuses rather than creating eligible rows. Cross-store or later source-cut access is outside scope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
