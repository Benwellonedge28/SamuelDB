---
document_id: "SDB-DOC-E2AFEBDFE8E3D333D11F"
title: "Dependency Rules"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/architecture/DEPENDENCY_RULES"
contract_level: 1
design_path: "docs/architecture/DEPENDENCY_RULES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E2AFEBDFE8E3D333D11F-8E302CC032","REQ-E2AFEBDFE8E3D333D11F-88ABF3F6C4","REQ-E2AFEBDFE8E3D333D11F-R166-01"]
test_ids: ["TEST-E2AFEBDFE8E3D333D11F-EF2CBE70A6","TEST-E2AFEBDFE8E3D333D11F-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "1febbdff7801d5aa43a81fa03d55edd047fda35ab621a483841a1be8278fcb7f"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f1268ddac98aa5096e5fa1dfccb56b36914ae6a96ff2080c928c0c8b62e49864"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E2AFEBDFE8E3D333D11F-8E302CC032","REQ-E2AFEBDFE8E3D333D11F-88ABF3F6C4"],"verification":["TEST-E2AFEBDFE8E3D333D11F-EF2CBE70A6"]}}
paired_requirement_tests: [{"requirement":"REQ-E2AFEBDFE8E3D333D11F-R166-01","test":"TEST-E2AFEBDFE8E3D333D11F-R166-01","status":"NotRun"}]
---

# Dependency Rules

**Revision 048:** [Scoped design refinement](../implementation/327-r048-workspace-activation-and-authority.md); this takes precedence for its named first profiles only.

**Status:** proposed design.

## Design decision
Use leaf error/resource/platform contracts, then types/numerics, encoding, provider contracts, transactions/catalog/schema and finally query/interfaces.

## Operational contract
Prevent catalog/transaction build cycles through an immutable catalog snapshot plus injected transaction participation; do not let providers depend back on query.

## Acceptance evidence
Graph-check optional features as well as defaults; reject dependency cycles and direct provider-to-UI imports.

[Parent subsystem contract](../design/01-foundations.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L1: Dependency Rules | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L7: Design decision | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L16: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: Dependency Rules | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L10: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L8: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L8: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L13: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L13: Acceptance evidence | Review section |
| Implementation plan | L11: literal candidate | Review context |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L7: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L16: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E2AFEBDFE8E3D333D11F-8E302CC032 | 7 | requirement_group |
| REQ-E2AFEBDFE8E3D333D11F-88ABF3F6C4 | 10 | requirement_group |
| TEST-E2AFEBDFE8E3D333D11F-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L8–10, Design decision; L9: Use leaf error/resource/platform contracts, then types/numerics, encoding, provider contracts, transactions/catalog/schema and finally query/interfaces.; existing IDs REQ-E2AFEBDFE8E3D333D11F-8E302CC032, REQ-E2AFEBDFE8E3D333D11F-88ABF3F6C4 | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–19, Acceptance evidence; L15: Graph-check optional features as well as defaults; reject dependency cycles and direct provider-to-UI imports.; existing IDs TEST-E2AFEBDFE8E3D333D11F-EF2CBE70A6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E2AFEBDFE8E3D333D11F-8E302CC032, REQ-E2AFEBDFE8E3D333D11F-88ABF3F6C4 and existing verification identifiers TEST-E2AFEBDFE8E3D333D11F-EF2CBE70A6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [LAYER_BOUNDARIES.md](LAYER_BOUNDARIES.md) · [20-engineering-and-dependencies.md](../design/20-engineering-and-dependencies.md).

**REQ-E2AFEBDFE8E3D333D11F-R166-01.** MUST qualify the exact compiled import/export graph against the selected source/feature/target closure, not count planned modules or infer an edge from design links. A dependency required by a new optional profile is inert until its own approved graph is admitted.

**TEST-E2AFEBDFE8E3D333D11F-R166-01 (NotRun; verifies REQ-E2AFEBDFE8E3D333D11F-R166-01).** NotRun: A reference-only G1-V test build accidentally enables an optional storage or SQL dependency via dev features; mark closure blocked even when the entry feature name is correct.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
