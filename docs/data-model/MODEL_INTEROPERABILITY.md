---
document_id: "SDB-DOC-D96C075317E56F43B32F"
title: "Model Interoperability"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/data-model/MODEL_INTEROPERABILITY"
contract_level: 1
design_path: "docs/data-model/MODEL_INTEROPERABILITY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D96C075317E56F43B32F-4421DB0FF9","REQ-D96C075317E56F43B32F-CC14086A9F","REQ-D96C075317E56F43B32F-R166-01"]
test_ids: ["TEST-D96C075317E56F43B32F-3E27B86423","TEST-D96C075317E56F43B32F-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "98ed6a8fb678af018866698232936774fd6583213bfadb13a064d1016cf8f3ac"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "de5c88b7e5b8fabe75a6a3c328ec6cfa56fceca590ae9d50b5c3e2bbbdd15d3c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D96C075317E56F43B32F-4421DB0FF9","REQ-D96C075317E56F43B32F-CC14086A9F"],"verification":["TEST-D96C075317E56F43B32F-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-D96C075317E56F43B32F-R166-01","test":"TEST-D96C075317E56F43B32F-R166-01","status":"NotRun"}]
---

# Model Interoperability

**Status:** proposed design.

## Design decision
Use typed cross-model references and transactional changes in one commit domain. Publish capability tables for mixed queries.

## Operational contract
No coercions between unrelated identity/precision domains without explicit conversion. Distinguish a genuinely atomic mixed write from a multi-system workflow.

## Acceptance evidence
Commit a row and document reference together, then interrupt before/after decision to verify both or neither.

[Parent subsystem contract](../design/02-types-catalog-models.md).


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
| Data model | L6: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | L1: Model Interoperability | Review section |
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
| REQ-D96C075317E56F43B32F-4421DB0FF9 | 5 | requirement_group |
| REQ-D96C075317E56F43B32F-CC14086A9F | 8 | requirement_group |
| TEST-D96C075317E56F43B32F-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Use typed cross-model references and transactional changes in one commit domain. Publish capability tables for mixed queries.; existing IDs REQ-D96C075317E56F43B32F-4421DB0FF9, REQ-D96C075317E56F43B32F-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Commit a row and document reference together, then interrupt before/after decision to verify both or neither.; existing IDs TEST-D96C075317E56F43B32F-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D96C075317E56F43B32F-4421DB0FF9, REQ-D96C075317E56F43B32F-CC14086A9F and existing verification identifiers TEST-D96C075317E56F43B32F-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [UNIVERSAL_TYPE_SYSTEM.md](UNIVERSAL_TYPE_SYSTEM.md) · [RELATIONAL_MODEL.md](RELATIONAL_MODEL.md) · [02-types-catalog-models.md](../design/02-types-catalog-models.md).

**REQ-D96C075317E56F43B32F-R166-01.** MUST make an interoperable typed projection preserve original model/type/scope and distinguish value resemblance from unchanged identity. The first qualified typed Relation/KV path does not activate document, graph, tensor or another model adapter.

**TEST-D96C075317E56F43B32F-R166-01 (NotRun; verifies REQ-D96C075317E56F43B32F-R166-01).** NotRun: A document field contains decimal text 12.30 and a relation stores exact Decimal 12.3. No cross-model join, cast or identity is inferred merely from display agreement in the selected Relation/KV cell.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
