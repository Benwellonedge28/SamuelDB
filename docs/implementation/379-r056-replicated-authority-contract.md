---
document_id: "SDB-DOC-FDBD8AF67425AFDF7785"
title: "One committed application boundary and distinct identity domains"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/379-r056-replicated-authority-contract"
contract_level: 3
design_path: "docs/implementation/379-r056-replicated-authority-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F11","F13","F29","F30","F56"]
prior_document_sha256: "228ebc1be3457a2dd6432389674a195acc70d207b9b92eb3f01f9eba2fc9562b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "313fb1d0bd5dde4a3af5d3ada7791f4e27694b69da687534a6d4d76866e06398"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# One committed application boundary and distinct identity domains

**Revision 056 candidate · F04/F11/F13/F29/F30/F56.** Refines [replication authority](12-replication-and-placement.md), [replicated log](features/F29.md), [membership](features/F30.md), [local terminals](352-r052-transaction-decision-fences.md) and [advisory replication observations](334-r049-replication-recovery-evidence.md).

## Atomic apply, scope and cursor

Only replication may submit a verified committed stamp (group/incarnation, exact index, entry term, command digest) to enrolled-store transaction application. Its proof must be derived from durable matched prefix and qualified quorum, never synthetic local storage ack. Atomic application writes expected effects, scoped outcome and applied cursor in one local decision; no second public commit authority or independent replay of a mutation. If cursor already covers input, skip only after verifying applicable authoritative prefix/entry identity; a conflicting duplicate quarantines. Crash before local decision leaves cursor N−1 and replays N; crash after durable apply before response leaves cursor N and original outcome with exactly one effect. Locally persisted uncommitted N can neither apply nor issue a receipt.

## Client deduplication is not peer match identity

Within one unchanged admitted group and store scope, client operation identity/digest survives valid term changes or approved membership amendments. Peer durability evidence instead binds authenticated member, current incarnation, configuration and exact attempt. Replacement/restarted peer cannot inherit cached match from a prior process without current proof. Exclude delayed old-generation acknowledgements from new quorum, then verify ordered apply and current receipt rights before resolving an uncertain client result. A changed digest for same operation identity conflicts; no dedup across distinct groups by assumption. Fixture old B incarnation acknowledgement arrives after new B is admitted in A/B/C. It cannot create quorum; a fresh qualified quorum and apply on legitimate successor resolve original outcome without double execution. No new wire encoding or Byzantine guarantee.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Atomic apply, scope and cursor | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L1: One committed application boundary and distinct identity domains | Review section |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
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
