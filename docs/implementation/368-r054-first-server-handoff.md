---
document_id: "SDB-DOC-0B9FFC3A78E159910166"
title: "Fourth implementation handoff: one standalone server and exact client"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/368-r054-first-server-handoff"
contract_level: 3
design_path: "docs/implementation/368-r054-first-server-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F21","F23","F24","F25","F26","F56"]
prior_document_sha256: "cbbda47016a3efb1c4f5b1998157d95151ccd44bfbaa59ea3c5bf6e5e665a03d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3e31df9730d1b8e3811edcd52e477666a616075efbe451c22654eaa3165c1af6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Fourth implementation handoff: one standalone server and exact client

**Revision 078:** [Server shutdown ownership](../../crates/samueldb-server/src/shutdown.contract.md) preserves the distinction between draining and terminal effects.

**Revision 058:** [Scoped design refinement](395-r058-offline-cdc-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](380-r056-single-group-replication-handoff.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](374-r055-recovery-and-movement-handoff.md); applies only to the named candidate profiles.

**Revision 054 candidate · F01/F21/F23/F24/F25/F26/F56.** Continues the [read pipeline](361-r053-query-implementation-handoff.md) and [local durability](355-r052-durable-implementation-handoff.md). Begin with independently qualified in-memory transport semantics and synthetic principals. This is a handoff, not server code, a runtime qualification, or a permission to deploy.

| Order | Existing source seams | First observable exit |
|---|---|---|
| Configure and assemble | [Builder](../../crates/samueldb-core/src/database_builder.contract.md), [server](../../crates/samueldb-server/src/server.contract.md), [listener](../../crates/samueldb-server/src/listener.contract.md) | Validate whole policy/provider/profile before publication, freeze generation and effective limits, prepare endpoints privately, keep application gate closed until qualified Ready. |
| Establish scoped session | [Handshake](../../crates/samueldb-protocol/src/handshake.contract.md), [session manager](../../crates/samueldb-server/src/session_manager.contract.md), [connection](../../crates/samueldb-server/src/connection.contract.md) | Hello/Chosen and bounded authentication are separate from application dispatch; a stale verifier cannot bind a reused slot; no implicit plaintext downgrade. |
| Exact request and response | [Framing](../../crates/samueldb-protocol/src/framing.contract.md), [request](../../crates/samueldb-server/src/request.contract.md), [client](../../crates/samueldb-client/src/client.contract.md) | Apply versioned frame bounds then authorize typed operation. For the initial gate use an authorized typed read. Regulate output credits and preserve terminal outcome/incomplete distinction; register writes separately with their receipt/cancellation tests. |
| Reconnect and stop | [Client pool](../../crates/samueldb-client/src/pool.contract.md), [shutdown](../../crates/samueldb-server/src/shutdown.contract.md), [W1 qualification](187-w1-independent-qualification.md) | New connection renegotiates and reauthenticates; closed generation cannot authorize retry. Shutdown closes new admission, drains safe work, preserves durable unresolved scopes and releases local resources without manufacturing an abort. |

## Qualification boundaries

1. Fragmented ordered bytes and synthetic peer evidence should produce identical results to unfragmented input; malformed or unauthorized states dispatch zero operations. Bind one approved version and peer before first request.
2. Disconnect under zero data credit, during reads, and just before/after transport takes ownership of an admitted mutation when testing qualified write paths. Independently compare authority state and client's last visible outcome. Detached operation cannot be resubmitted as new merely due to a timeout.
3. Verify graceful close under blocked reader, queued frames and an unresolved write. Existing local synthetic transport qualifications do not prove a real listener, actual TLS credential binding, host Safe Rust dependency closure, deployment or protected data readiness.
4. Advertise only named supported capability tuples. REST/other clients, remote TLS, multi-tenant production, alternate stores and bulk mutation have independent admission and verification contracts. Do not open a public listener to compensate for missing synthetic/runtime evidence.

No new planned Rust source path is introduced here; later source remains bound to exact sibling contracts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L23: literal candidate | Review context |
| Does not own | L23: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L24: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Fourth implementation handoff: one standalone server and exact client | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Fourth implementation handoff: one standalone server and exact client | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L24: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L22: literal candidate | Review context |
| Observability | L22: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–20, Fourth implementation handoff: one standalone server and exact client; L14: &#124; Order &#124; Existing source seams &#124; First observable exit &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
