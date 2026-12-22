---
document_id: "SDB-DOC-E4576B93D8852A2E7EA6"
title: "Implementation contract: samueldb-index-vector"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "index-vector"
contract_level: 2
design_path: "docs/implementation/crates/index-vector.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["index-api","types","numeric","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E4576B93D8852A2E7EA6-R153-01","REQ-E4576B93D8852A2E7EA6-R153-02"]
test_ids: ["TEST-E4576B93D8852A2E7EA6-EFF5EF978D","TEST-E4576B93D8852A2E7EA6-R153-01","TEST-E4576B93D8852A2E7EA6-R153-02"]
referenced_requirement_ids: ["F42"]
prior_document_sha256: "bd2ba3daba96e6646ce184b0d00de0f4dea9ca1c5278551819c9c77c4d0e41fb"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ed808f9290b4343da60a1954d49b865fdc0d43ffb5177aa1b0a25598ef7713c3"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E4576B93D8852A2E7EA6-EFF5EF978D"],"dependency":["TEST-E4576B93D8852A2E7EA6-EFF5EF978D"],"failure":["TEST-E4576B93D8852A2E7EA6-EFF5EF978D"],"verification":["TEST-E4576B93D8852A2E7EA6-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-E4576B93D8852A2E7EA6-R153-01","test":"TEST-E4576B93D8852A2E7EA6-R153-01","status":"NotRun"},{"requirement":"REQ-E4576B93D8852A2E7EA6-R153-02","test":"TEST-E4576B93D8852A2E7EA6-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-index-vector

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** MetricId,VectorDescriptor,SearchMode,Neighbor.
**Behavior:** Separate exact reference and declared approximate provider; validate dimension/model/metric and allow filter-aware results.
**Allowed direct internal dependencies:** [index-api](index-api.md), [types](types.md), [numeric](numeric.md), [resource](resource.md), [error](error.md).
**Feature work:** [F42](../FEATURE-REGISTER.md#f42).
**Authority contracts:** [07-query-runtime-and-indexes](../07-query-runtime-and-indexes.md).

## Acceptance and failure handling
ANN quality measured against exact; wrong dimension/model refuses and denied neighbors never exposed.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-index-vector/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-index-vector/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L7: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L1: Implementation contract: samueldb-index-vector | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E4576B93D8852A2E7EA6-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `index-api`, `types`, `numeric`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** MetricId,VectorDescriptor,SearchMode,Neighbor.; existing IDs TEST-E4576B93D8852A2E7EA6-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** MetricId,VectorDescriptor,SearchMode,Neighbor.; existing IDs TEST-E4576B93D8852A2E7EA6-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: ANN quality measured against exact; wrong dimension/model refuses and denied neighbors never exposed.; existing IDs TEST-E4576B93D8852A2E7EA6-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: ANN quality measured against exact; wrong dimension/model refuses and denied neighbors never exposed.; existing IDs TEST-E4576B93D8852A2E7EA6-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

VectorDescriptor, metric and SearchMode contracts for explicit exact versus approximate quality.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../07-query-runtime-and-indexes.md) · [lib.contract.md](../../../crates/samueldb-index-vector/src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-E4576B93D8852A2E7EA6-R153-01.** Owner MUST qualify exact and approximate modes independently, not infer exactness from rescoring.

**TEST-E4576B93D8852A2E7EA6-R153-01 (NotRun; verifies REQ-E4576B93D8852A2E7EA6-R153-01).** NotRun — ANN returns 9 of 10 qualified reference neighbors and rescoring agrees for 9; exact qualification fails.

**REQ-E4576B93D8852A2E7EA6-R153-02.** Owner MUST require compatible model/metric and filter semantics in candidate qualification.

**TEST-E4576B93D8852A2E7EA6-R153-02 (NotRun; verifies REQ-E4576B93D8852A2E7EA6-R153-02).** NotRun — Provider evaluated on unfiltered L2 cannot qualify exact filtered cosine, even with same dimensionality.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
