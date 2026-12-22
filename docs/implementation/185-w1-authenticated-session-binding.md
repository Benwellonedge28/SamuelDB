---
document_id: "SDB-DOC-CD5AF8E8A9202108F8E6"
title: "W1: Authenticated session binding"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/185-w1-authenticated-session-binding"
contract_level: 3
design_path: "docs/implementation/185-w1-authenticated-session-binding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CD5AF8E8A9202108F8E6-R166-01","REQ-CD5AF8E8A9202108F8E6-R195-01"]
test_ids: ["TEST-CD5AF8E8A9202108F8E6-05E98553FE","TEST-CD5AF8E8A9202108F8E6-R166-01","TEST-CD5AF8E8A9202108F8E6-R195-01"]
referenced_requirement_ids: ["F21","F23","F24"]
prior_document_sha256: "acd565977582f0f50cd77bbdc75ceeb976311386f636db743e19713d46964d96"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "80d6a101b0cc0839e3727f648808b3125e6a01e24f1340362fb8ccc9d4eee366"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-CD5AF8E8A9202108F8E6-05E98553FE"]}}
paired_requirement_tests: [{"requirement":"REQ-CD5AF8E8A9202108F8E6-R166-01","test":"TEST-CD5AF8E8A9202108F8E6-R166-01","status":"NotRun"},{"requirement":"REQ-CD5AF8E8A9202108F8E6-R195-01","test":"TEST-CD5AF8E8A9202108F8E6-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# W1: Authenticated session binding

**Revision 054:** [Scoped design refinement](365-r054-secure-listener-contract.md); applies only to the named candidate profiles.

**Revision 054:** [Scoped design refinement](363-r054-connection-lifecycle-contract.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](348-r051-tenant-extension-boundaries.md); applies only to the named first profiles.

**Status:** transport-independent design. F21 authenticates, F23 authorizes and F24 binds W1 session state. This document does not define a new credential format, add message kinds, or implement TLS/identity providers.

## Inputs and outcomes
An approved identity verifier consumes existing W1 authentication input and separately obtained verified channel/peer evidence for the selected transport. Its result contains opaque principal and issuer references, admitted tenant, role/scope, freshness expiry, policy revision and evidence reference. The binding also records connection-local identity and chosen W1 version/features/limits. A channel being protected is not sufficient to assume an application identity. A successful authentication result does not authorize every query, operation or resource.

1. Check handshake and channel readiness, ensure valid admitted authentication phase, and enforce configured size/time/concurrency bounds before verifying. Deny missing authority or tenant mismatch with scoped redacted diagnostics; never emit credential values, text from an untrusted verifier, or protected evidence.
2. On success atomically install one binding for the connection. Resolve every request and stream from server-owned session entries; envelope tenant or arbitrary client fields cannot override server binding. Check current authorization for selected operation/scope, exact profiles and effects. Never reuse another connection's scoped cursor, receipt or resource lease solely because it has the same local identifier.
3. Recheck authorization at operation admission, before qualified durable effect as existing transaction contracts require, and before newly emitted stream batches. Changed policy, expiry or revocation denies future unauthorized effects and closes affected output; a previously durable decision remains durable and can only be resolved through an authorized exact scope. No automatic reauthentication or credential forwarding when a required provider becomes unavailable.
4. Close releases stream state, identity references and grants once. An untrusted connection never enters authenticated state after verifier cancellation or late result.

## Acceptance
- Synthetic verifier returns alternate tenant: no session dispatch.
- Replay a connection-local request/stream identifier under another tenant: no leak or shared credit.
- Revoke during a stream: only already emitted bytes remain; denied later output and cleanup observable.
- Drop transport after admitted durable commit: unknown outcome until authorized receipt resolution, never an inferred abort.



## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | L14: literal candidate | Review context |
| Does not own | L12: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L12: literal candidate | Review context |
| Behaviour | L14: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L12: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Testing | L19: Acceptance | Review section |
| Acceptance criteria | L19: Acceptance | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CD5AF8E8A9202108F8E6-05E98553FE | 19 | evidence_group |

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
| Acceptance evidence | L20–27, Acceptance; L21: - Synthetic verifier returns alternate tenant: no session dispatch.; existing IDs TEST-CD5AF8E8A9202108F8E6-05E98553FE | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [184-w1-capability-negotiation.md](184-w1-capability-negotiation.md) · [196-sdk-opaque-operation-and-reconnect.md](196-sdk-opaque-operation-and-reconnect.md).

**REQ-CD5AF8E8A9202108F8E6-R166-01.** W1 session binding MUST keep old invocation/stream handle unusable across a new authenticated epoch; authorized original operation resolution remains separate from transport handle revival.

**TEST-CD5AF8E8A9202108F8E6-R166-01 (NotRun; verifies REQ-CD5AF8E8A9202108F8E6-R166-01).** NotRun: Lose connection before terminal response and reconnect under new epoch; old cursor cannot send or reveal events; exact same-scope Resolve may return only proved original disposition.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 195 — Candidate design closure

### Proposed W1-HSSTEP0: Pure connection-local W1 handshake state transition model from typed synthetic events
One fixed immutable fixture handshake state: AwaitHello, NegotiatedUnauthenticated, SessionBoundCandidate, Closing, Closed. Context connection generation u64, transport binding D32, selected bundle/transcript D32 optional, credential evaluation nonce u64, expected tenant/principal IDs [16], policy epoch; no actual codec, identity or session grant. Event HelloAccepted includes exact current generation/binding and validated synthetic negotiation transcript marker; only AwaitHello→NegotiatedUnauthenticated; repeated Hello fails, no changing tuple. Authenticate event under negotiated live context records exactly one fixture nonce; result must bind same connection generation, binding, frozen transcript, nonce, approved principal/tenant/policy and positive synthetic verifier marker; mismatch/refused -> Closing with zero candidate session. Valid -> SessionBoundCandidate (typed scalar not authority). Pre-bound Request event refuses without dispatch; even after bound candidate it yields only EligibleObservation (no operation). Cancel/Close chooses Closing, complete close marker exact generation -> Closed; old verifier result cannot reopen either. Duplicate late AuthResult with nonce retired refused; new process requires fresh context separate. Authentication result marker is test input, not cryptographic proof, credential, authority token or actual identity API. No allocation, byte parsing, transport, TLS, socket or clock; fixed scalar Resource-metered transition with no side effects. Design cell selects only lib and handshake; does not select W1-INERT0 or codec automatically, supplied synthetic transcript remains inert.

### Selected roles and dependency closure
The proposed selector w1-hsstep0-reference is default off; exact selected protocol roles: lib.rs, handshake.rs. Normal direct edges protocol→Resource and protocol→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
HS0-01 A AwaitHello exact accepted Hello→Negotiated; preauth Request refused; valid matching Auth fixture->SessionBoundCandidate; no actual dispatch. HS0-02 same tuple on B transport differs; result from A refused, no session. HS0-03 duplicate Hello after negotiation or foreign nonce -> Closing; Close then late result never reopens. HS0-04 exact Closing completion marker current generation→Closed; foreign generation ignored. Unknown verifier result not success.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [protocol.md](crates/protocol.md) · [Cargo.toml.contract.md](../../crates/samueldb-protocol/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-protocol/src/lib.contract.md) · [handshake.contract.md](../../crates/samueldb-protocol/src/handshake.contract.md) · [184-w1-capability-negotiation.md](184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](187-w1-independent-qualification.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-CD5AF8E8A9202108F8E6-R195-01.** W1-HSSTEP0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-CD5AF8E8A9202108F8E6-R195-01 (NotRun; verifies REQ-CD5AF8E8A9202108F8E6-R195-01).** W1-HSSTEP0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
