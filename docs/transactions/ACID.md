---
document_id: "SDB-DOC-F0016BA6FA2D21FAB5E4"
title: "Acid"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/transactions/ACID"
contract_level: 1
design_path: "docs/transactions/ACID.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F0016BA6FA2D21FAB5E4-4421DB0FF9","REQ-F0016BA6FA2D21FAB5E4-CC14086A9F"]
test_ids: ["TEST-F0016BA6FA2D21FAB5E4-3E27B86423"]
referenced_requirement_ids: []
prior_document_sha256: "c2b4aa96fd106dd6b3c66d7e8c7a4ad380b1f465f65b4e21e42aac89a443addf"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "388e9c5b946577a2e18d8f3ad9919c294b9764d00fdda7c3c2092d8886dde9e8"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F0016BA6FA2D21FAB5E4-4421DB0FF9","REQ-F0016BA6FA2D21FAB5E4-CC14086A9F"],"verification":["TEST-F0016BA6FA2D21FAB5E4-3E27B86423"]}}
---

# Acid

**Status:** proposed design.

## Design decision
Atomic visibility covers data, integrity updates and durable outbox/evidence; consistency includes invariant evaluation; isolation and durability are negotiated explicitly.

## Operational contract
Publish only after durable marker under native profile. Unqualified memory provider cannot use durable ACK language. No promise beyond validated hardware/failure model.

## Acceptance evidence
Crash matrix plus concurrent history checks, tenant-level integrity and failed resource validations before publication.

[Parent subsystem contract](../design/05-transactions-recovery.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | L6: literal candidate | Review context |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: literal candidate | Review context |
| Reliability | L9: literal candidate | Review context |
| Recovery | L14: literal candidate | Review context |
| Persistence | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | L9: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | L6: literal candidate | Review context |
| Design decisions | L5: Design decision | Review section |
| Risks | L9: literal candidate | Review context |
| Open issues | L9: literal candidate | Review context |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F0016BA6FA2D21FAB5E4-4421DB0FF9 | 5 | requirement_group |
| REQ-F0016BA6FA2D21FAB5E4-CC14086A9F | 8 | requirement_group |
| TEST-F0016BA6FA2D21FAB5E4-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Atomic visibility covers data, integrity updates and durable outbox/evidence; consistency includes invariant evaluation; isolation and durability are negotiated explicitly.; existing IDs REQ-F0016BA6FA2D21FAB5E4-4421DB0FF9, REQ-F0016BA6FA2D21FAB5E4-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Crash matrix plus concurrent history checks, tenant-level integrity and failed resource validations before publication.; existing IDs TEST-F0016BA6FA2D21FAB5E4-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F0016BA6FA2D21FAB5E4-4421DB0FF9, REQ-F0016BA6FA2D21FAB5E4-CC14086A9F and existing verification identifiers TEST-F0016BA6FA2D21FAB5E4-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
