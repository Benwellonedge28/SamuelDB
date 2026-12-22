---
document_id: "SDB-DOC-5ABB6CA91997A33F8EE7"
title: "PEX1 budgets and deterministic execution"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/181-pure-extension-budgets-and-determinism"
contract_level: 3
design_path: "docs/implementation/181-pure-extension-budgets-and-determinism.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "6a2ff9f24569470994d9c8f3ecc075e149dd19712d99a3852e6ef35b85997996"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "20126438f8b0f7b5ea1b3e1ef6b1734fb27b8cde27f875bd0623e9c1204747c4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# PEX1 budgets and deterministic execution

The shared resource authority admits graph/input/output bytes, depth, nodes, element cardinality, arithmetic work (including numeric limbs), steps and maximum live memory. Program validation derives conservative budget before allocating execution state: sum charged dependencies whose execution can overlap; use the larger branch plus condition cost for a conditional when branch memoization is not shared; multiply worst-case fold body work by declared list length and account for retaining accumulator and element. If sharing scope or static maximum cannot be proved, use a conservative sum or refuse. Runtime counts precede allocations, shifts, rational normalization and expansion; runtime checks never weaken admission.

Use a deterministic node evaluation order with argument order and list order defined by the admitted graph and type. Read ordered maps in canonical key order. Charge a node once per logical frame when memoized; a fold uses a fresh logical scope for every element. Cost policy is versioned independently from arithmetic output; only compare deterministic cost under the same cost profile, allowance and context. Hash-table iteration, wall time, thread scheduling, locale, processor word width and host floats do not define observable content. Bound every list, intermediate numeric value, decimal shift and final type. Finish checks output canonical length/type before passing it to the caller's normal publication gate. In a committed data path, record authoritative materialization, not an instruction to rerun the plugin on restore.

On cancellation or exhausted provider quota, tolerate operational failure without inventing a deterministic value or corrupting the registry. Different host resource availability can refuse the same otherwise deterministic request. On refusal or error, release owned reservations exactly once, report sanitized error type, no raw operand data or partial results. Enable only after independent oracle byte equivalence and safe dependency/target review.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L3: literal candidate | Review context |
| Dependencies | L3: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L5: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L3: literal candidate | Review context |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L1: PEX1 budgets and deterministic execution | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
