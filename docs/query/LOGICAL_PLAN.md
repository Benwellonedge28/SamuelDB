---
document_id: "SDB-DOC-4B0313B5915055B093F4"
title: "Logical Plan"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/query/LOGICAL_PLAN"
contract_level: 1
design_path: "docs/query/LOGICAL_PLAN.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4B0313B5915055B093F4-4421DB0FF9","REQ-4B0313B5915055B093F4-CC14086A9F","REQ-4B0313B5915055B093F4-R166-01"]
test_ids: ["TEST-4B0313B5915055B093F4-3E27B86423","TEST-4B0313B5915055B093F4-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "a8be75c5d032cacadde0d4384ecdddb14fa96deec7369d4715cfc43532e9063e"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39b5be9e003af305b74c90933ade10b813d04b4560f1d33f37716fab7841ca97"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4B0313B5915055B093F4-4421DB0FF9","REQ-4B0313B5915055B093F4-CC14086A9F"],"verification":["TEST-4B0313B5915055B093F4-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-4B0313B5915055B093F4-R166-01","test":"TEST-4B0313B5915055B093F4-R166-01","status":"NotRun"}]
---

# Logical Plan

**Status:** proposed design.

## Design decision
IR nodes carry input/output identity, types, effect category, snapshot coordinate and source semantics.

## Operational contract
Represent policy filter below unauthorized materialization. Include collation/numeric/security epoch in any cache identity.

## Acceptance evidence
Validate plans from unsupported shapes, stale metadata and cross-tenant references before execution.

[Parent subsystem contract](../design/06-query-index.md).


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
| Interfaces | L6: literal candidate | Review context |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L9: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L9: literal candidate | Review context |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | L6: literal candidate | Review context |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L12: literal candidate | Review context |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4B0313B5915055B093F4-4421DB0FF9 | 5 | requirement_group |
| REQ-4B0313B5915055B093F4-CC14086A9F | 8 | requirement_group |
| TEST-4B0313B5915055B093F4-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: IR nodes carry input/output identity, types, effect category, snapshot coordinate and source semantics.; existing IDs REQ-4B0313B5915055B093F4-4421DB0FF9, REQ-4B0313B5915055B093F4-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Validate plans from unsupported shapes, stale metadata and cross-tenant references before execution.; existing IDs TEST-4B0313B5915055B093F4-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4B0313B5915055B093F4-4421DB0FF9, REQ-4B0313B5915055B093F4-CC14086A9F and existing verification identifiers TEST-4B0313B5915055B093F4-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [322-r048-query-index-contract.md](../implementation/322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../implementation/357-r053-query-depth-contract.md).

**REQ-4B0313B5915055B093F4-R166-01.** Executable typed read descriptors MUST bind stable field-use, operand order and scope to one qualified cut, including skipped guard leaves and explicit projection order. More expressive examples remain inert for the first G1-V cell.

**TEST-4B0313B5915055B093F4-R166-01 (NotRun; verifies REQ-4B0313B5915055B093F4-R166-01).** NotRun: Give FALSE AND an unauthorized field predicate and a supported fully authorized counterpart. Refuse first before reads; only the second can suppress evaluation of the right term.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
