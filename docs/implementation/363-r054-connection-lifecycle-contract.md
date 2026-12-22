---
document_id: "SDB-DOC-5D56F5C7D0D97C2F6E08"
title: "Listener generations, hierarchical session leases and graceful drain"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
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
requirement_ids: ["REQ-5D56F5C7D0D97C2F6E08-R195-01"]
test_ids: ["TEST-5D56F5C7D0D97C2F6E08-R195-01"]
referenced_requirement_ids: ["F01","F24","F25","F26","F56"]
prior_document_sha256: "c87b0425651b101840ffec3c2ad2c5ec94348dd686e469e5ec7886d99fed2df2"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8b68104b5b46e8fb9c012095b38f7baf87775a3e13f9e86f73b80a9654442641"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-5D56F5C7D0D97C2F6E08-R195-01","test":"TEST-5D56F5C7D0D97C2F6E08-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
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


## Revision 195 — Candidate design closure

### Proposed SERVER-LIFE0: Pure two-required-endpoint startup, session-generation, one-exchange and drain lifecycle reference
This independent fixture models exactly two required endpoints and one connection/session/exchange at once, not server production limits. Fixed by-value scalar state: startup generation u64, required endpoint staged bitmask A/B, state Cold/Staging/Ready/Draining/Stopped/NeedsRecovery; recovered and provider-qualification synthetic evidence flags; no actual handles. Begin requires fresh generation (checked successor; overflow Exhausted), immutable configuration identity D32 and exact store incarnation, Staging false flags. Record each mandatory bind outcome only matching current generation; duplicate same success idempotent, distinct failure stays StagingFailure then closes/settles staged endpoints via exact synthetic cleanup events; no alternate endpoint. Readiness candidate after both successful staged endpoints plus recovery/provider/auth readiness markers. Failed bind forbids readiness even if first bound; cleanup may remain unresolved. Listener acceptance predicate true only Ready/current generation/exact endpoint mask; produces candidate correlation only. Connection fixture token uses startup generation, connection generation, opaque ID; session identity includes parent token, principal[16], tenant[16], audience[16], policy epoch u64 and explicit finite bitmask read/write for this fixture; narrower rights = intersection under current parent, no escalation, wrong parent or revoked policy refused before any grant. Session manager state at most one active session, stale generation callbacks ignored, retire once; replacement checked successor not reused. Admission state holds one exchange with current matching generation/session, requested capability, authorization and resource-eligible synthetic marker; eligible returns AdmittedCandidate with reserved symbolic slot, no actual grant or owner request. Handoff separately recorded, then owner-confirmed typed terminal event binds exact exchange and owner operation key; response release can be withheld under changed scope/budget without rewriting terminal. Disconnect before handoff returns no-dispatch fixture, after handoff without known outcome Unknown. Shutdown closes admission by changing Ready→Draining before inspecting pending work. On exact drain markers no staged endpoint/connection/session/slot/unknown owner cleanup, Stopped; deadline/known unresolved marker -> NeedsRecovery; never claim abort or unlock. Duplicate late terminal/cleanup callback cannot settle another generation. Fixed scalars, no actual binding, transport, cryptographic auth, grants, scheduling, clock or owner I/O, no real authority. Pure positive transitions expose exact expected state, not actual live readiness.

### Selected roles and dependency closure
The proposed selector server-life0-reference is default off; exact selected server roles: lib.rs, server.rs, listener.rs, connection.rs, session.rs, session_manager.rs, admission.rs, request.rs, shutdown.rs. Zero direct normal/dev/build/external/proc-macro dependencies or executable targets; no new source role. Use native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. The cell is a fixed-size scalar transition/reference model accepting a by-value fixture record and one event (or two fixed-size comparison records), no heap, variable-length sequence, clock, I/O, callback, synchronization, credential, actual grant or owner/provider. Constant work per invocation; caller owns test iteration and bounds. Domain-local fixture statuses are not public error codes and never replace Error owner in real deployment. Actual selected normal/test unit graph and P-SAFE/runtime evidence remain NotRun.

### Independent fixture acceptance
SL0-01 gen7 recovery/provider/auth markers true, bind A success, B failure → no Ready; A cleanup unresolved remains NeedsRecovery, new generation cannot reuse socket evidence. Restart gen8 with fresh fixture recovery and both endpoints success => ReadyCandidate. SL0-02 Ready8 accept A -> connection c4 and bind session S with read/write, narrow read only; write via narrowed refused; retire S/c4, later stale callback cannot affect S2/c5. SL0-03 admit exact read to one slot; revoke before owner handoff no-dispatch; after synthetic handoff owner outcome unknown remains Unknown; successful committed terminal then output denied keeps known terminal without payload. SL0-04 obtain cached route Ready, transition Drain before use -> refuse new slot; close transport but unresolved owner marker -> NeedsRecovery; all exact drain markers under matching generation -> Stopped. Wrong-generation cleanup ignored. No provider or network activity.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [server.md](crates/server.md) · [Cargo.toml.contract.md](../../crates/samueldb-server/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-server/src/lib.contract.md) · [server.contract.md](../../crates/samueldb-server/src/server.contract.md) · [listener.contract.md](../../crates/samueldb-server/src/listener.contract.md) · [connection.contract.md](../../crates/samueldb-server/src/connection.contract.md) · [session.contract.md](../../crates/samueldb-server/src/session.contract.md) · [session_manager.contract.md](../../crates/samueldb-server/src/session_manager.contract.md) · [admission.contract.md](../../crates/samueldb-server/src/admission.contract.md) · [request.contract.md](../../crates/samueldb-server/src/request.contract.md) · [shutdown.contract.md](../../crates/samueldb-server/src/shutdown.contract.md) · [184-w1-capability-negotiation.md](184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](185-w1-authenticated-session-binding.md).

**REQ-5D56F5C7D0D97C2F6E08-R195-01.** SERVER-LIFE0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-5D56F5C7D0D97C2F6E08-R195-01 (NotRun; verifies REQ-5D56F5C7D0D97C2F6E08-R195-01).** SERVER-LIFE0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
