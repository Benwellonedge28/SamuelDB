---
document_id: "SDB-DOC-5D56F5C7D0D97C2F6E08"
title: "Listener generations, hierarchical session leases and graceful drain"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/363-r054-connection-lifecycle-contract"
contract_level: 3
design_path: "docs/implementation/363-r054-connection-lifecycle-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F24","F25","F26","F56"]
prior_document_sha256: "c87b0425651b101840ffec3c2ad2c5ec94348dd686e469e5ec7886d99fed2df2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9a7989803a2b635bf3118b3ac78b88e50cda57366540ec5af3923eac3111eb20"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Listener generations, hierarchical session leases and graceful drain

**Revision 054 candidate · F01/F24/F25/F26/F56.** Refines [deployment](17-hardware-and-deployment-automation.md), [negotiation](184-w1-capability-negotiation.md), [session binding](185-w1-authenticated-session-binding.md), and [client terminal behavior](310-client-stream-and-telemetry-reconciliation.md).

## One readiness gate for required endpoints

Stage required endpoints under one immutable validated config/store incarnation generation. Transport binding cannot admit application requests. Open dispatch once after current recovery/provider/auth evidence and all required binds succeed. Any failure closes staging endpoints, leaves Ready false and cannot choose a different port/profile as fallback. If separately qualified replacement is supported, keep the prior generation authoritative until the explicit successful swap. Fixture second listener bind fails after first bind: zero application dispatch and no Ready evidence.

## Exact connection and auth lease transfer

Reserve one connection lease and bounded preauth handshake lease. Successful verification atomically substitutes one authenticated lease keyed by principal, tenant and session incarnation while retaining the connection lease. Failure closes and retires generation with exactly-once accounting cleanup. Monotonic handshake and idle deadlines are independent of client clock; only admitted protocol progress refreshes idle, never partial fragmented bytes or rejected traffic. Delayed verifier completion cannot match a retired generation/nonce. Fixture cap=1; stalled peer expires, new peer gets slot, and old success neither opens nor charges new peer.

## Admission closes before drain begins

Linearize Open→Draining with request dispatch, fencing buffered unadmitted frames. Cancel incomplete reads. Transaction authority can abort admitted writes only on definitive pre-effect evidence; after possible terminal I/O preserve exact Resolve scope and report Unknown if appropriate, not an invented cancellation. CleanStopped requires registered tasks and leases drained plus qualified writer fencing/completion; otherwise NeedsRecovery and no root unlock while persistence can still be modified. Fixture one durable commit paused before response, then drain with second request buffered: zero second dispatch, original receipt still resolves after transport loss.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
