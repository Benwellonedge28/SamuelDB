---
document_id: "SDB-DOC-4BA834FD1714CD5B64D7"
title: "Exact expiration clocks, integer bit operations and foreign key scope"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/338-r050-model-operator-contract"
contract_level: 3
design_path: "docs/implementation/338-r050-model-operator-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F05","F14","F15","F40","F68"]
prior_document_sha256: "c3e964d8743f8a9aec96dc39cfc70f8eec6fa179d2b47c81a438be38635f5be0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ea47085d92569157b961a591f62841addf1dffbff509f5d9aa08ff66fbca33c6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact expiration clocks, integer bit operations and foreign key scope

**Revision 050 candidate · F05/F14/F15/F40/F68.** Refines [expiration](master-subdesigns/M09-expiration-and-downsampling.md), [integer bit operations](master-subdesigns/M10-integer-bitwise-and-shifts.md) and [schema constraints](06-catalog-schema-and-constraints.md).

## Logical expiration and stale cleanup

EXP1 pins an exact tick-clock descriptor/version and qualified as-of evidence once per approved read context. The value is logically expired when as-of≥expiry; pages and resumes retain the original read cut and as-of. A fresh clock observation cannot change historical results already bound to an older cut. Without qualified evidence the profile returns an explicit refusal; expired-as-absent does not imply physical erasure. Automatic cleanup obtains fresh qualified clock proof, rechecks hold and data authority and conditionally tombstones only the same revision/descriptor/expiry. If expiry changed it refuses stale cleanup. Fixture a page at tick 4 still sees expiry 5 after wall progress; fresh tick 5 hides it. Renewal to expiry 8 makes the old cleanup CAS fail.

## Bit operation bounds are exact until allocation

For nonnegative x and exact nonnegative declared finite width w, NOT admits iff bit_len(x)≤w and returns (2^w−1)−x, with bit_len(0)=0 and width 0 allowed only for x=0. Reserve from exact size before bounded host conversion. Right shift checks exact arbitrary count against bit length first, returning 0 without narrowing if count reaches that length; still validate/charge operands. Left shift of nonzero reserves exact bit_len+s and checked output bytes; cannot mask or truncate s. Explicit resource refusal is not arbitrary semantic ceiling. Cases: NOT(0,0)=0; NOT(1,0) refuses; NOT(5,4)=10; SHR(1,2^130)=0; SHL(1,2^130) exceeds finite output budget.

## Scope of referential checks

First FK1 requires one transaction authority, an eligible non-null parent primary key and bound identical child/parent comparison profiles; it supports MATCH SIMPLE and RESTRICT only. A child composite tuple containing any SQL Null is exempt; otherwise parent existence is tested in the exact final staged image. Parent insert/delete and child insert share predicate witnesses and terminal validation. Protect denied target details; exact internal checks operate under the constraint authority, not user-visible enumeration. Fixture (7,Null) is exempt but (7,9) requires parent. Removing both child and parent succeeds irrespective of staging order; no raced insert or delete leaves an orphan.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Exact expiration clocks, integer bit operations and foreign key scope | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L1: Exact expiration clocks, integer bit operations and foreign key scope | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Exact expiration clocks, integer bit operations and foreign key scope | Review section |
| Scalability | L9: Bit operation bounds are exact until allocation | Review section |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: Logical expiration and stale cleanup | Review section |
| Security | L15: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L5: Logical expiration and stale cleanup | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L14–18, Scope of referential checks; L16: First FK1 requires one transaction authority, an eligible non-null parent primary key and bound identical child/parent comparison profiles; it supports MATCH SIMPLE and RESTRICT only. A child composite tuple containing any SQL Null is exempt; otherwise parent existence is tested in the exact final staged image. Parent insert/delete and child insert share predicate witnesses and terminal validation. Protect denied target details; exact internal checks operate under the constraint authority, not u […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
