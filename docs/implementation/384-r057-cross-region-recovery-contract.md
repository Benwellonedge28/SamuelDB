---
document_id: "SDB-DOC-79BB7231B22016E8A558"
title: "Ordered move fences and cross-region restore promotion"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/384-r057-cross-region-recovery-contract"
contract_level: 3
design_path: "docs/implementation/384-r057-cross-region-recovery-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F19","F29","F32","F33","F75","F77"]
prior_document_sha256: "48c89b3f62a37ebdeb59063591688af72d69326d261467efca6b64015d34426f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "163869ea965680f297b10558b72e9a2d1d642678ac89fa57cb9a41fe19715646"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Ordered move fences and cross-region restore promotion

**Revision 057 candidate · F19/F29/F32/F33/F75/F77.** Refines [reshape](275-p028-shard-split-merge.md), [DT1 recovery](193-distributed-participant-outcome-recovery.md), [regional resilience](40-resilience-scrub-repair-and-dr.md), [staged distributed cuts](377-r056-replicated-recovery-contract.md), and [enrollment drain](382-r057-cross-shard-transaction-contract.md).

## Two fences, one cutover

Alongside freezing and enumerating coordinator enrollment, serialize local durable Prepared and no-new-prepare marker in each participating source's same ordered log, binding exact route/owner generation. List every unresolved admitted prepare at that marker and prove each disposition through authenticated terminal result with application and receipt where required. A delayed prepare after marker cannot add old intents; locally refused delivery does not authorize retry under new identity. The target verifies full copied state through each same-history fence. Catalog publication uses expected map CAS and checks all proofs; uncertain outcome keeps old and new dispatch fences until authoritative resolution. Fixture A prepares before marker and B reaches afterward, so B refuses local prepare and A prevents cutover until exact terminal settlement and copy evidence. Local and coordinator drains are both required.

## Recovery binds all required old decisions

An isolated multi-group activation manifest binds catalog/configuration/topology epochs, old coordinator decision evidence and all required participants' snapshot/log lineage, prepared and terminal coverage at one certified cut, and exact proof that old writers are excluded. Missing source or obligation blocks ordinary writable activation of affected domain across every shard, even if individual restores verify. Read-only inspection is separate and must not answer live receipts/CDC as if serving original authority. A separately approved earlier/divergent recovery would be another lineage under a different qualified profile and explicit loss accounting, never pretending to resolve original old keys or fabricating aborts. Fixture source region gone after prepare and B lacks terminal proof: isolated checks may proceed but promotion refuses. If old Commit surfaces, verify original authority and do not apply it into unmatched restoration.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L1: Ordered move fences and cross-region restore promotion | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Ordered move fences and cross-region restore promotion | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: Recovery binds all required old decisions | Review section |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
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
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L10–14, Recovery binds all required old decisions; L12: An isolated multi-group activation manifest binds catalog/configuration/topology epochs, old coordinator decision evidence and all required participants' snapshot/log lineage, prepared and terminal coverage at one certified cut, and exact proof that old writers are excluded. Missing source or obligation blocks ordinary writable activation of affected domain across every shard, even if individual restores verify. Read-only inspection is separate and must not answer live receipts/CDC as if serving […] | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
