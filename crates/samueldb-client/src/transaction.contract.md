---
document_id: "SDB-DOC-08E529A20AEA7E4143F6"
title: "Rust contract: crates/samueldb-client/src/transaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/transaction.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/transaction.contract.md"
implementation_path: "crates/samueldb-client/src/transaction.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-08E529A20AEA7E4143F6-9E73E878F3","REQ-08E529A20AEA7E4143F6-53D0C7ED15","REQ-08E529A20AEA7E4143F6-R152-01","REQ-08E529A20AEA7E4143F6-R152-02","REQ-08E529A20AEA7E4143F6-R193-01","REQ-08E529A20AEA7E4143F6-R195-01","REQ-08E529A20AEA7E4143F6-R196-01","REQ-08E529A20AEA7E4143F6-R196-02","REQ-08E529A20AEA7E4143F6-R235-01","REQ-08E529A20AEA7E4143F6-R237-01"]
test_ids: ["TEST-08E529A20AEA7E4143F6-2B1D6194EB","TEST-08E529A20AEA7E4143F6-6272067425","TEST-08E529A20AEA7E4143F6-BE4445D0AB","TEST-08E529A20AEA7E4143F6-R152-01","TEST-08E529A20AEA7E4143F6-R152-02","TEST-08E529A20AEA7E4143F6-R193-01","TEST-08E529A20AEA7E4143F6-R195-01","TEST-08E529A20AEA7E4143F6-R196-01","TEST-08E529A20AEA7E4143F6-R196-02","TEST-08E529A20AEA7E4143F6-R235-01","TEST-08E529A20AEA7E4143F6-R237-01"]
referenced_requirement_ids: ["F24","F25","F54","P099"]
prior_document_sha256: "faeed27a12b1509c201e5c7a7d44b176b4a0e2c6b837e057109ff5dad5aef66f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3647d1570f2ebb0dfb6c58d8507d05e03694ce75afaa0f2eff880f73aa4c23ac"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-08E529A20AEA7E4143F6-9E73E878F3","REQ-08E529A20AEA7E4143F6-53D0C7ED15"],"dependency":["TEST-08E529A20AEA7E4143F6-BE4445D0AB"],"verification":["TEST-08E529A20AEA7E4143F6-BE4445D0AB"]}}
paired_requirement_tests: [{"requirement":"REQ-08E529A20AEA7E4143F6-R152-01","test":"TEST-08E529A20AEA7E4143F6-R152-01","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R152-02","test":"TEST-08E529A20AEA7E4143F6-R152-02","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R193-01","test":"TEST-08E529A20AEA7E4143F6-R193-01","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R195-01","test":"TEST-08E529A20AEA7E4143F6-R195-01","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R196-01","test":"TEST-08E529A20AEA7E4143F6-R196-01","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R196-02","test":"TEST-08E529A20AEA7E4143F6-R196-02","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R235-01","test":"TEST-08E529A20AEA7E4143F6-R235-01","status":"NotRun"},{"requirement":"REQ-08E529A20AEA7E4143F6-R237-01","test":"TEST-08E529A20AEA7E4143F6-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact durable operation journal/resolution profile and owner proof interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/transaction.rs

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/transaction.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed transaction call, stable scoped operation key/digest and expected profile → commit/abort/unknown receipt or resolve request

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Track socket correlation separate from durable identity; perform exact request-state transitions, reconnect only with same compatible grant, resolve unknown results before any policy-permitted retry; retain actual durable outcome on cancel.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OutcomeUnknown; OperationIdentityConflict; CapabilityUnsupported; ScopeDenied.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lose response after commit, refresh connect and resolve original key; one commit, known receipt returned once. Retry with different digest refuses.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Restart receipt evidence (R069)

For optional SDK-REC1 require protected durable Armed then MayDispatch for exact original scope/key/digest before any transport transfer. Cache a verified terminal independently of dispatch proof. Explicit caller Forget never cancels or grants reuse; application consumption is separately idempotent or atomic.

## Frozen prepared invocations across catalog changes (R072)

If original durable submission may have happened, keep original scoped key/digest and Resolve even when the prepared handle is deallocated or schema changes. An ephemeral ticket cannot stand in for receipt identity. A future invocation can fail StalePrepared, but that is not the unknown original operation's terminal result.

## Generation-bound cancellation and effect resolution (R075)

Report cancel request receipt as accepted signal, already ended, or scoped unavailable only. If owner handoff might have occurred, retain original scoped effect identity and Resolve; a cancel ACK does not certify abort. Never issue replacement work because local wait stopped.

## Client and server authority handoff (R081)

Model transport correlation as disposable and operation identity as stable. Late reply must match its originating channel generation and correlation before it can enter authority-envelope validation. After a dropped write response, a fresh socket may resolve the original operation under fresh compatible scope; a reused frame ID is never proof that a different write completed.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-009).

Represent a proposed change to referencing and referenced rows as one declared operation where the qualified profile admits it. A dangling reference causes authoritative transaction refusal, not client-side silent insert or second compensating write. A lost response retains exact original operation identity.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ResolveOriginal(fresh scoped context, original operation tuple) → existing authorized disposition or unresolved/refused.** Check durable-profile and owner compatibility before asking for resolution. Replay key with original semantic digest returns the existing receipt where authorized; same key and changed digest never executes. G1-V direct must not fabricate restart resolution, and optional D1C/W1 availability remains independently qualified.

## Paired interface R089 · O08

[Integration rule O08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o08) · [Counterpart](../../../crates/samueldb-server/src/request.contract.md).

**O08 consumer ← Server Request (crates/samueldb-server/src/request.rs).** Validate received outcome against original identity and fresh compatible session; a live correlation alone cannot establish commit. Matching checked receipt resolves once. Missing response retains original key/digest and requests scoped owner lookup; expired transfer reservation is released with no fresh-key replay.

## Implementation acceptance R094-OPS-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLIENT-A02.** Admit operation K,D then interrupt before delivering authority receipt; on reconnect with compatible authorized scope resolve the original K,D and recover the existing disposition. Attempt K,D2 yields no new write. Assert one accepted mutation and one owner receipt at most, independent of number of transport waits; unauthorized observer sees no hidden receipt.

## End-to-end schedule R098-O04-1

[Implementation schedule O04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o04) · [Step 2](../../../crates/samueldb-server/src/request.contract.md#end-to-end-schedule-r098-o04-2) · [Step 3](../../../crates/samueldb-cli/src/commands/status.contract.md#end-to-end-schedule-r098-o04-3). Documentary acceptance only; not executed.

**O04 · Submit/resolve.** Under separately qualified durable scoped path, allocate original operation identity K with semantic digest D before remote dispatch. Drop response after owner commits then reconnect with fresh scoped authorization and resolve exact K,D. Repeated transport wait is not a new mutation, and changed digest must never retry.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Receipt resolution signoff.** Preserve original op identity only within the authorized run record. Capture independent durable owner receipt before cutting response, then compare exact op/digest and decision reached through fresh authorized lookup. Changed digest and wrong-scope controls each show zero additional writes at owner log. Transport and process status alone cannot attest disposition or durability.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Depend on protocol's scoped operation envelope for remote resolution and core's local owner result for direct execution, not raw transaction internals. Freeze identity and exact digest before dispatch; surface only the authority's authorized disposition after projection. A lost durable response allows qualified exact identity lookup, not replay with fresh identity; G1-V volatile cannot promise restart resolution.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** An invalid local scope or unsupported profile before transfer sends nothing; release attempt resources and require corrected context. Missing remote terminal response after dispatch leaves the original operation unresolved, not aborted; close only the waiter/transport lease and resolve with original digest and identity under fresh authorized scope. Wrong digest refuses without dispatch and is not an alternate retry key.

## Master clause reconciliation R119 M53-008

[Pinned master clause M53-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3045-L3045) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m53-008). Reviewed-partial; design only, runtime NotRun.

Application idempotency integration must preserve stable scoped operation identity plus exact normalized mutation digest across retries. Business deduplication beyond admitted retention remains consumer-owned; client reconnect cannot mint fresh identity after unknown disposition or equate differently scoped application command. Qualified owner evidence governs original resolution and supported retention horizons.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V permits its in-process volatile decision only; transport replay and restart lookup require separately qualified durable owner receipts and W1 if remote. Require actual original-identity lookup after lost response plus wrong-digest denial before advertising scoped retry. Until then no remote automatic retries, no restart persistence claims, and do not turn unresolved delivery into abort.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

**Dependency guard:** Client may depend on protocol and core but not transaction/WAL/recovery internals. Bind local admitted facade or scoped remote operation evidence through those boundaries; never import commit-coordinate synthesis to repair missing replies. Unproved disposition remains unresolved and can only be resolved through exact original qualified owner route.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Under G1-V execute one admitted successful volatile root publication and compare known local disposition to an independently read fresh snapshot; then reopen a fresh volatile incarnation and verify no restart lookup of original result. Evidence must distinguish actual ephemeral success from simulated durable receipt. D1C or remote identity resolution stays unrun and cannot be inferred from capture of local operation token.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-009

**Sdk o1 key scope.**

- **Input and exact expected result:** Use optional SDK-O1 over separately qualified durable route: original approved operation writes exact Integer 9007199254740993, and loss of response is resolved with original identity plus digest to same owner receipt. Changing input to 9007199254740992 is a different semantic digest.
- **Scope, failure and reviewer evidence:** Same key with changed digest never retries, even if lossy host formatting would equate them. Capture canonical request digest equality/inequality, original scoped owner effect count one and unauthorized/changed input count zero; do not infer D1C/W1 eligibility merely from the integer.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L41: Client and server authority handoff (R081) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L81: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L41: Client and server authority handoff (R081) | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L126: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L87: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L99: Release qualification relevance R122 | Review section |
| Observability | L29: Restart receipt evidence (R069) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L45: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-08E529A20AEA7E4143F6-9E73E878F3 | 14 | requirement_group |
| REQ-08E529A20AEA7E4143F6-53D0C7ED15 | 19 | requirement_group |
| TEST-08E529A20AEA7E4143F6-2B1D6194EB | 24 | evidence_group |
| TEST-08E529A20AEA7E4143F6-6272067425 | 75 | evidence_group |
| TEST-08E529A20AEA7E4143F6-BE4445D0AB | 111 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L52–57, Implementation handoff R085; L56: **ResolveOriginal(fresh scoped context, original operation tuple) → existing authorized disposition or unresolved/refused.** Check durable-profile and owner compatibility before asking for resolution. Replay key with original semantic digest returns the existing receipt where authorized; same key and changed digest never executes. G1-V direct must not fabricate restart resolution, and optional D1C/W1 availability remains independently qualified. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Track socket correlation separate from durable identity; perform exact request-state transitions, reconnect only with same compatible grant, resolve unknown results before any policy-permitted retry; retain actual durable outcome on cancel.; existing IDs REQ-08E529A20AEA7E4143F6-9E73E878F3, REQ-08E529A20AEA7E4143F6-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L106–111, Dependency and authority boundary R126; L110: **Dependency guard:** Client may depend on protocol and core but not transaction/WAL/recovery internals. Bind local admitted facade or scoped remote operation evidence through those boundaries; never import commit-coordinate synthesis to repair missing replies. Unproved disposition remains unresolved and can only be resolved through exact original qualified owner route.; existing IDs TEST-08E529A20AEA7E4143F6-BE4445D0AB | Review applicability and completeness |
| Failure/recovery | L88–93, Failure decisions R112; L92: **Failure decisions:** An invalid local scope or unsupported profile before transfer sends nothing; release attempt resources and require corrected context. Missing remote terminal response after dispatch leaves the original operation unresolved, not aborted; close only the waiter/transport lease and resolve with original digest and identity under fresh authorized scope. Wrong digest refuses without dispatch and is not an alternate retry key. | Review applicability and completeness |
| Acceptance evidence | L112–117, Implementation evidence packet R131; L116: **First-build evidence:** Under G1-V execute one admitted successful volatile root publication and compare known local disposition to an independently read fresh snapshot; then reopen a fresh volatile incarnation and verify no restart lookup of original result. Evidence must distinguish actual ephemeral success from simulated durable receipt. D1C or remote identity resolution stays unrun and cannot be inferred from capture of local operation token.; existing IDs TEST-08E529A20AEA7E4143F6-BE4445D0AB | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-08E529A20AEA7E4143F6-9E73E878F3, REQ-08E529A20AEA7E4143F6-53D0C7ED15 and existing verification identifiers TEST-08E529A20AEA7E4143F6-BE4445D0AB are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

A typed operation and canonical digest bound to intended tenant, replay window and stable key yield a locally tracked submission or verified resolver outcome. The connection correlation identifier is not durable operation identity.

Related controlling paths: [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md) · [client.md](../../../docs/implementation/crates/client.md).


**REQ-08E529A20AEA7E4143F6-R152-01.** MUST treat cancellation after submission as an unresolved local wait unless the authoritative disposition establishes what occurred, retaining the submitted identity and digest for resolution.

**TEST-08E529A20AEA7E4143F6-R152-01 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R152-01).** NotRun: pause reply delivery after the authoritative commit, cancel the SDK wait and reconnect with the original key; assert exactly one effect and the same committed receipt.

**REQ-08E529A20AEA7E4143F6-R152-02.** MUST reject resolution through an incompatible current grant without allowing possession of an opaque recovery reference to disclose receipt existence or authorize replay.

**TEST-08E529A20AEA7E4143F6-R152-02 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R152-02).** NotRun: capture a pending reference from tenant A and present it on a freshly authenticated tenant B session; assert nondisclosing refusal and no authority lookup result.

**Applicability:** Only SDK-O1-qualified transaction paths; optional persistence is handled by the owner recovery profile and remains disabled until qualified.

**Open before D4:** Actual server resolver evidence, supported replay-window behavior and activated recovery-reference support remain to be qualified; no new durable operation encoding is selected.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep authoritative operation identity, semantic digest, owner and durable scope independent of transient request correlation. A lost transport receipt triggers an explicit original resolution path, never inferred abort; if original receipt has expired or cannot be legally returned, preserve unresolved state rather than regenerate a mutation key.

Readiness: targeted design refinement only. Exact durable operation journal/resolution profile and owner proof interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-08E529A20AEA7E4143F6-R193-01.** The transaction client MUST distinguish resolution unavailable/expired from affirmative old non-effect when deciding retry.

**TEST-08E529A20AEA7E4143F6-R193-01 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R193-01).** Lose response after original K committed, then obtain retention-expired resolution response with no owner proof. No replacement K2 and no second mutation allowed; record only unresolved/expired disposition.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact durable operation journal/resolution profile and owner proof interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Resolve original immutable key, digest, logical owner, scope only under matching current fixture permission and outcome evidence, never synthesize replacement mutation.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-08E529A20AEA7E4143F6-R195-01.** Retry classifier MUST distinguish same-key changed digest and unproved outcome from known terminal.

**TEST-08E529A20AEA7E4143F6-R195-01 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R195-01).** CE0-04 same K,D known decision; D’ conflict; denied cannot yield new operation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/transaction.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-08E529A20AEA7E4143F6-R196-01.** Preserve exact approved role crates/samueldb-client/src/transaction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-08E529A20AEA7E4143F6-R196-01 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/transaction.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. client-exchange0-reference -> tests/compatibility/opaque_outcome_adapters.rs (relative ../../../tests/compatibility/opaque_outcome_adapters.rs).

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [opaque_outcome_adapters.contract.md](../../../tests/compatibility/opaque_outcome_adapters.contract.md).

**REQ-08E529A20AEA7E4143F6-R196-02.** crates/samueldb-client/src/transaction.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-08E529A20AEA7E4143F6-R196-02 (NotRun; verifies REQ-08E529A20AEA7E4143F6-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/compatibility/opaque_outcome_adapters.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-08E529A20AEA7E4143F6-R235-01: Original scope/owner/key/digest and permission checked independent of response; changed digest conflict, denied nondisclosing, existing known or unknown only.

TEST-08E529A20AEA7E4143F6-R235-01: CE0-04 original permitted terminal, digest conflict and permission refusal. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 237 — Selected inert verification attachment

**REQ-08E529A20AEA7E4143F6-R237-01.** Attach exactly the approved opaque_outcome_adapters private cfg(test) child only in client-exchange0-reference, no ordinary build inclusion or dependency. Compare independently frozen original tuple scope/key/digest/owner with synthetic current permitted outcome marker. No submit or provider interface.

**TEST-08E529A20AEA7E4143F6-R237-01 (NotRun in design; verifies REQ-08E529A20AEA7E4143F6-R237-01).** Compile the exact approved native selected unit graph and execute the fixed positive/refusal fixtures with independent expected values and measured resource settlement. Actual selected local evidence is indexed separately; no production qualification.
