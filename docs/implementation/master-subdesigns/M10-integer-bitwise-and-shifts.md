---
document_id: "SDB-DOC-03245E1CAAAE82119B9A"
title: "M10: Exact integer bits, shifts and bounded expansion"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M10-integer-bitwise-and-shifts"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M10-integer-bitwise-and-shifts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F05"]
prior_document_sha256: "d3a02224e5813755212d1e1cb238e37c5c49451a88793984c83601aa15e05b38"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d55943f4a6a679891f315bb907ff6322d9102d63a50a374db64675241f93bbb8"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M10: Exact integer bits, shifts and bounded expansion

**Revision 050:** [Scoped design refinement](../338-r050-model-operator-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed numerical profile supplement. Existing [F05](../features/F05.md) sign/magnitude limbs, CV1 value bytes and signed truncating DivRem remain unchanged; internal word size is not a semantic width. Bit operators are an independently qualified integer boundary, not wire encoding or host-machine promotion.

Define bit interfaces over exact mathematical nonnegative integers first: AND, OR, XOR, left/right shift and mask under typed budgets. Inputs are integer values (not host casts) and checked nonnegative shift counts. Negative bit operands require a separately qualified named signed-width or unbounded two's-complement profile; in baseline reject instead of inheriting platform arithmetic, ad hoc sign-magnitude bit behavior or silently using width 64. NOT likewise requires explicit finite mask width in first profile; reject negative/undersized/unknown widths rather than manufacturing arbitrary leading ones. Signed right shift is unsupported absent its named profile; it cannot be inferred from truncating DivRem.

For nonnegative x, left shift by s is x times 2 to s; estimate significant bits, limb growth, CPU and output before allocation (zero remains canonical zero). Right shift is floor x / 2 to s; large s can return zero only after exact checked comparison against bit length, never by truncating s to host size. Avoid expanding a huge mask or shift expression merely to check policy. Output canonical limbs preserve no negative zero, no native endianness dependency and no ambient locale. Failure on expansion budget, count conversion or illegal domain leaves both operands and persistent state unchanged. Encode only canonical result under existing CV1; no distinct physical tag for internal bit operations.

## Evidence
OR 5 with 2 is 7; AND 5 with 3 is 1; XOR of identical operands is 0. Shift 5 left 65 exactly and right 65 back to 5 without host-width wrap; right shift by huge count returns 0 under checked authorized fast path. Reject -1 in baseline and NOT with omitted width; compare explicit 4-bit NOT of 5 to 10. Reject budget-exceeding nonzero left shift before large allocation. Connect lawful property tests to named bit profile and separately verify ordinary signed DivRem behavior unchanged.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L9: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L9: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | L12: literal candidate | Review context |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L7: literal candidate | Review context |
| Observability | L11: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L9: literal candidate | Review context |
| Testing | L11: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L9: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
