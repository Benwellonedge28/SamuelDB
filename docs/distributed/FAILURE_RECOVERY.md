---
document_id: "SDB-DOC-0DD07D213B67EC401D06"
title: "Failure Recovery"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/distributed/FAILURE_RECOVERY"
contract_level: 1
design_path: "docs/distributed/FAILURE_RECOVERY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0DD07D213B67EC401D06-4421DB0FF9","REQ-0DD07D213B67EC401D06-CC14086A9F","REQ-0DD07D213B67EC401D06-R166-01"]
test_ids: ["TEST-0DD07D213B67EC401D06-3E27B86423","TEST-0DD07D213B67EC401D06-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "49e749c3f063f0fa4e550b29ab91f3bd6a74a0b20af76455397e9fe89387d1a3"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "882ccfe7773bc4a28e58725ee9bbefd15579ca48a6c5779a427440f96c9cacdc"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0DD07D213B67EC401D06-4421DB0FF9","REQ-0DD07D213B67EC401D06-CC14086A9F"],"verification":["TEST-0DD07D213B67EC401D06-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-0DD07D213B67EC401D06-R166-01","test":"TEST-0DD07D213B67EC401D06-R166-01","status":"NotRun"}]
---

# Failure Recovery

**Status:** proposed design.

## Design decision
Differentiate failed replica, lost quorum, incomplete relocation and prepared transaction recovery.

## Operational contract
Fence old authority before promotion. Never promote an asynchronous copy as lossless without evidence. Preserve unknown outcomes until durably decided.

## Acceptance evidence
Partition coordinator, corrupt replica and interrupt shard move; compare final truth/evidence against supported recovery contract.

[Parent subsystem contract](../design/08-distributed.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L12: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | L9: literal candidate | Review context |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | L12: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L1: Failure Recovery | Review section |
| Reliability | L1: Failure Recovery | Review section |
| Recovery | L1: Failure Recovery | Review section |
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
| Traceability | L9: literal candidate | Review context |
| Design decisions | L5: Design decision | Review section |
| Risks | L1: Failure Recovery | Review section |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0DD07D213B67EC401D06-4421DB0FF9 | 5 | requirement_group |
| REQ-0DD07D213B67EC401D06-CC14086A9F | 8 | requirement_group |
| TEST-0DD07D213B67EC401D06-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Differentiate failed replica, lost quorum, incomplete relocation and prepared transaction recovery.; existing IDs REQ-0DD07D213B67EC401D06-4421DB0FF9, REQ-0DD07D213B67EC401D06-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Partition coordinator, corrupt replica and interrupt shard move; compare final truth/evidence against supported recovery contract.; existing IDs TEST-0DD07D213B67EC401D06-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0DD07D213B67EC401D06-4421DB0FF9, REQ-0DD07D213B67EC401D06-CC14086A9F and existing verification identifiers TEST-0DD07D213B67EC401D06-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [CONSENSUS.md](CONSENSUS.md) · [REPLICATION.md](REPLICATION.md) · [33-distributed-consistency-and-transactions.md](../design/33-distributed-consistency-and-transactions.md).

**REQ-0DD07D213B67EC401D06-R166-01.** MUST distinguish restoration of scoped data from re-establishment of current writer authority and original outcome certainty. A healthy node or matching row counts do not authorize either promotion or original operation resubmission.

**TEST-0DD07D213B67EC401D06-R166-01 (NotRun; verifies REQ-0DD07D213B67EC401D06-R166-01).** NotRun: A recovered secondary matches visible row counts but lacks one verified identity/decision and prior writer is unfenced. Refuse promotion and preserve unresolved original request.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
