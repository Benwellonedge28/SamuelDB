---
document_id: "SDB-DOC-049B6D86E4515124E493"
title: "Big Rational"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 171
status: "draft"
implementation_status: "not-assessed"
component: "docs/numerical/BIG_RATIONAL"
contract_level: 1
design_path: "docs/numerical/BIG_RATIONAL.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-049B6D86E4515124E493-4421DB0FF9","REQ-049B6D86E4515124E493-CC14086A9F","REQ-049B6D86E4515124E493-R171-01"]
test_ids: ["TEST-049B6D86E4515124E493-3E27B86423","TEST-049B6D86E4515124E493-R171-01"]
referenced_requirement_ids: []
prior_document_sha256: "8ef3b4faafcaaad15d3de9c11e5754189d2af24d443a60eb24cf87a7696cf657"
source_revision: "Rev145"
coverage_status: "R171 G1-V-AGG0 exact aggregate design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bee2bf46f1a0ce6c7d2f2b162428ea6debd08924e34edb435f4de85e7c8d3334"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-049B6D86E4515124E493-4421DB0FF9","REQ-049B6D86E4515124E493-CC14086A9F"],"verification":["TEST-049B6D86E4515124E493-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-049B6D86E4515124E493-R171-01","test":"TEST-049B6D86E4515124E493-R171-01","status":"NotRun"}]
---

# Big Rational

**Status:** proposed design.

## Design decision
Canonical reduced numerator/positive denominator; denominator zero errors. Exact division of two integers can return rational.

## Operational contract
Normalize negative denominators and manage intermediate growth; require explicit decimal conversion and rounding for nonterminating decimals.

## Acceptance evidence
Test equivalence of -2/-6 and 1/3, zero canonicalization, division by zero and work caps.

[Parent subsystem contract](../design/03-numeric.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L6: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-049B6D86E4515124E493-4421DB0FF9 | 5 | requirement_group |
| REQ-049B6D86E4515124E493-CC14086A9F | 8 | requirement_group |
| TEST-049B6D86E4515124E493-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Canonical reduced numerator/positive denominator; denominator zero errors. Exact division of two integers can return rational.; existing IDs REQ-049B6D86E4515124E493-4421DB0FF9, REQ-049B6D86E4515124E493-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Test equivalence of -2/-6 and 1/3, zero canonicalization, division by zero and work caps.; existing IDs TEST-049B6D86E4515124E493-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-049B6D86E4515124E493-4421DB0FF9, REQ-049B6D86E4515124E493-CC14086A9F and existing verification identifiers TEST-049B6D86E4515124E493-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Candidate local typed G1-V global aggregate with Integer-only SUM; Decimal/Rational aggregate details apply solely to a separate, unselected future profile. Reuses checked exact scalar kernels under the existing graph; no SQL grouping activation, implementation, format, precision default or new numerical conversion. Sequential folding uses frozen source order; NULL policy belongs to aggregation, not scalar owner math.

Controlling design references: [86-g1v-exact-numeric-kernels.md](../implementation/86-g1v-exact-numeric-kernels.md) · [222-p054-exact-sql-grouping.md](../implementation/222-p054-exact-sql-grouping.md).

**REQ-049B6D86E4515124E493-R171-01.** A separately qualified future homogeneous Rational accumulator MUST accept only canonical Rational values under the current typed descriptor, handle typed Null outside the numeric kernel and return normalized positive denominator or typed refusal. Nonterminating Decimal representation is irrelevant to exact Rational sum.

**TEST-049B6D86E4515124E493-R171-01 (NotRun; verifies REQ-049B6D86E4515124E493-R171-01).** NotRun: Add exact 1/3 to exact 1/6 with sufficient checked grant and retain 1/2 without any Decimal conversion; reject malformed zero-denominator source distinctly from reduction exhaustion.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
