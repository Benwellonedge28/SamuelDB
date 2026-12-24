---
document_id: "SDB-DOC-34A110D4FC24D06DCB2F"
title: "Rust contract: crates/samueldb-server/src/request.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/request.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/request.contract.md"
implementation_path: "crates/samueldb-server/src/request.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-34A110D4FC24D06DCB2F-9E73E878F3","REQ-34A110D4FC24D06DCB2F-53D0C7ED15","REQ-34A110D4FC24D06DCB2F-R154-01","REQ-34A110D4FC24D06DCB2F-R154-02","REQ-34A110D4FC24D06DCB2F-R193-01","REQ-34A110D4FC24D06DCB2F-R195-01","REQ-34A110D4FC24D06DCB2F-R196-01","REQ-34A110D4FC24D06DCB2F-R196-02","REQ-34A110D4FC24D06DCB2F-R235-01","REQ-34A110D4FC24D06DCB2F-R236-01"]
test_ids: ["TEST-34A110D4FC24D06DCB2F-2B1D6194EB","TEST-34A110D4FC24D06DCB2F-48C4A42302","TEST-34A110D4FC24D06DCB2F-A6A0BF138A","TEST-34A110D4FC24D06DCB2F-R154-01","TEST-34A110D4FC24D06DCB2F-R154-02","TEST-34A110D4FC24D06DCB2F-R193-01","TEST-34A110D4FC24D06DCB2F-R195-01","TEST-34A110D4FC24D06DCB2F-R196-01","TEST-34A110D4FC24D06DCB2F-R196-02","TEST-34A110D4FC24D06DCB2F-R235-01","TEST-34A110D4FC24D06DCB2F-R236-01"]
referenced_requirement_ids: ["F21","F24","F25","F26","P068","P099"]
prior_document_sha256: "2400d2f533a0ef7a6326d82f140f1b5255c6b5f2ebb154fe8311d9659887a7d7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2c531e80060244bf8da9caa857112e09d8394961c0bdacb6f3c9ebcf0fa90331"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-34A110D4FC24D06DCB2F-9E73E878F3","REQ-34A110D4FC24D06DCB2F-53D0C7ED15"],"dependency":["TEST-34A110D4FC24D06DCB2F-A6A0BF138A"],"verification":["TEST-34A110D4FC24D06DCB2F-A6A0BF138A"]}}
paired_requirement_tests: [{"requirement":"REQ-34A110D4FC24D06DCB2F-R154-01","test":"TEST-34A110D4FC24D06DCB2F-R154-01","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R154-02","test":"TEST-34A110D4FC24D06DCB2F-R154-02","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R193-01","test":"TEST-34A110D4FC24D06DCB2F-R193-01","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R195-01","test":"TEST-34A110D4FC24D06DCB2F-R195-01","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R196-01","test":"TEST-34A110D4FC24D06DCB2F-R196-01","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R196-02","test":"TEST-34A110D4FC24D06DCB2F-R196-02","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R235-01","test":"TEST-34A110D4FC24D06DCB2F-R235-01","status":"NotRun"},{"requirement":"REQ-34A110D4FC24D06DCB2F-R236-01","test":"TEST-34A110D4FC24D06DCB2F-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact typed outcome envelope/result release gate and W1 registry remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/request.rs

**Revision 045 P068:** [Candidate refinement](../../../docs/implementation/296-p068-rest-stream-terminal.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/request.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bound session and checked operation envelope, stable operation key/digest, epoch and deadline → admitted execution/terminal typed result

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Authorize expected context before dispatch, register durable write identity independent of frame IDs and check scope at result boundary; cancellation stops waiting, not decided writes; never synthesize commit success from dispatch.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidRequest; StaleContext; PolicyDenied; UnknownOutcome.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Drop response after durable write, then resend same authorized key/digest: exactly one logical commit and original receipt; different digest is rejected.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound cancellation and effect resolution (R075)

Bind cancellation to authenticated session generation, server-issued nonreused admission nonce and request ID; cancel correlation identity is separate. Serialize winning pre-handoff cancel and dispatch ownership under the same request authority. If dispatch won, record one cooperative signal for the exact target. Receipt is local signal state, never a durable outcome.

## Exact carrier projection and advisory metadata (R077)

Before mutation dispatch prove required return shape is statically fully representable in negotiated carrier, including all union alternatives and required exact metadata. Unknown/wider type refuses before effects. Receipt-only is available only when explicitly selected and independently qualified. For finite staged reads refuse entire ordinary result on unsupported runtime value.

## Client and server authority handoff (R081)

Bind deadlines separately to waiting, execution and decision work where supported. Resolve races at the transaction owner: expiry observed before admission allows a definitive no-dispatch outcome, but expiry while decision is unresolved cannot classify it as abort. Duplicate attempt with same key and changed semantic digest refuses before new execution.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-011).

Bind an explicit historical read to its scope-approved recorded cut and profile before dispatch. If required versions are outside retained history, refuse with the supported historical disposition; never reinterpret as current merely because the referenced row still exists.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**FinalizeResponse(owner disposition, projection grant, response budget) → admitted typed response or disclosure/output failure.** Accept only decision owner evidence for terminal outcome; revalidate publication context before serialization. A previously committed operation whose response is now denied remains committed at the owner, never rendered as a guaranteed abort. One valid receipt with compatible budget produces exactly one terminal response.

## Paired interface R089 · O08

[Integration rule O08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o08) · [Counterpart](../../../crates/samueldb-client/src/transaction.contract.md).

**O08 producer → Client Transaction (crates/samueldb-client/src/transaction.rs).** Owner governs durable decision; request module projects exact operation identity and scoped terminal disposition through the live gate. If delivery is lost after commit, it supplies no guessed abort to client. Resource expiry may close waiters while accepted transaction resolution remains with its owner.

## Implementation acceptance R096-OPS-24

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C24.** Owner commits admitted exact operation K under checked scope. In a first run deliver the eligible authority receipt; in second cancel the waiter or revoke response disclosure before publication, yielding no receipt at that sink without falsifying the existing owner commit. Retire request/transport grants; authorized resolution elsewhere still requires exact original identity.

## End-to-end schedule R098-O04-2

[Implementation schedule O04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o04) · [Step 1](../../../crates/samueldb-client/src/transaction.contract.md#end-to-end-schedule-r098-o04-1) · [Step 3](../../../crates/samueldb-cli/src/commands/status.contract.md#end-to-end-schedule-r098-o04-3). Documentary acceptance only; not executed.

**O04 · Project authority evidence.** Hand accepted write to transaction owner, then project only checked receipt under current policy and response budget. Interrupt or revoke scope between owner commit and response; no success evidence lands at that sink but do not translate into abort. Owner retains one exact committed disposition; release request grant.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Response signoff.** Separately capture decision-owner commit and public sink bytes/counters under a bounded approved test profile. Cut or revoke after commit but before public release; owner disposition retained, zero approved receipt frames from denied sink, and request reservations retire. Do not infer rollback from zero wire bytes; independently verify original authorized resolution.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** After admission send exact typed/scoped effects to the owning transaction/query port and accept terminal decisions only from that owner. Then pass permitted projection through security's live publication fence before protocol encodes ServerFrame. Missing evidence or revoked disclosure blocks result release without substituting abort or changing an owner's already recorded effect.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** If required scope/budget fails before qualified owner dispatch, return projected refusal with zero owner invocation and retire staging grants. If disclosure revokes or sink fails after confirmed commit, suppress output or report only allowed delivery state, keep original decision intact, release delivery resources, and resolve through qualified original receipt rather than re-execution.

## Master clause reconciliation R118 M15-040

[Pinned master clause M15-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L869-L869) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-040). Reviewed-partial; design only, runtime NotRun.

Honor query cancellation at the owning request and operation identity boundary: stop work and drain attempt resources before publication where the owner can establish no release. If a terminal effect may already exist, cancellation or disconnection does not erase it or authorize a new operation identity; retain and report only the verified scoped disposition.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional hosted W1 request path additionally needs admitted query/transaction owner capability for each effect family; read qualification cannot certify durable mutation. Require real scoped admission, live publication revocation and independent owner decision checks. Keep unqualified routes disabled, and unresolved post-dispatch evidence must not be reported as aborted merely because delivery failed.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Server uses allowed security/query/transaction/protocol boundaries for scope, execution and encoding, not CLI, SDK, registry or storage-native to decide effects or build alternate routes. Project verified owner outcome only after current disclosure. Missing evidence preserves unknown; response failure never synthesizes abort, invokes retry or changes stored effect.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Decision and output worksheet.** For separately qualified durable remote effect fixture, arrange one verified owner commit and independently observe allowed receipt delivery. Pause equivalent second run after commit then revoke current publication right; authority still records exact original committed disposition, but public sink gets no authorized data/receipt bytes. Save scope/profile dimensions and owner evidence separately from transport extent; no inferred rollback or duplicate apply.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-013

**Server exact release.**

- **Input and exact expected result:** When authorized owner returns exact Rational 1/3 and admitted projection supports its pair, compare actual released typed value to independent oracle (1,3). Read/delivery result is distinct from any owner durable receipt.
- **Scope, failure and reviewer evidence:** If authorized projection unsupported/underbudget or scope revoked before output, send no rounded substitute or stale bytes and release private buffer. Compare sink byte/count evidence distinct from owner outcome; cancellation is no proof of abort.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L37: Client and server authority handoff (R081) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Client and server authority handoff (R081) | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R112 | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-34A110D4FC24D06DCB2F-9E73E878F3 | 14 | requirement_group |
| REQ-34A110D4FC24D06DCB2F-53D0C7ED15 | 19 | requirement_group |
| TEST-34A110D4FC24D06DCB2F-2B1D6194EB | 24 | evidence_group |
| TEST-34A110D4FC24D06DCB2F-48C4A42302 | 71 | evidence_group |
| TEST-34A110D4FC24D06DCB2F-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R085; L52: **FinalizeResponse(owner disposition, projection grant, response budget) → admitted typed response or disclosure/output failure.** Accept only decision owner evidence for terminal outcome; revalidate publication context before serialization. A previously committed operation whose response is now denied remains committed at the owner, never rendered as a guaranteed abort. One valid receipt with compatible budget produces exactly one terminal response. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Authorize expected context before dispatch, register durable write identity independent of frame IDs and check scope at result boundary; cancellation stops waiting, not decided writes; never synthesize commit success from dispatch.; existing IDs REQ-34A110D4FC24D06DCB2F-9E73E878F3, REQ-34A110D4FC24D06DCB2F-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R130; L106: **Dependency/authority guard:** Server uses allowed security/query/transaction/protocol boundaries for scope, execution and encoding, not CLI, SDK, registry or storage-native to decide effects or build alternate routes. Project verified owner outcome only after current disclosure. Missing evidence preserves unknown; response failure never synthesizes abort, invokes retry or changes stored effect.; existing IDs TEST-34A110D4FC24D06DCB2F-A6A0BF138A | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R112; L88: **Failure decisions:** If required scope/budget fails before qualified owner dispatch, return projected refusal with zero owner invocation and retire staging grants. If disclosure revokes or sink fails after confirmed commit, suppress output or report only allowed delivery state, keep original decision intact, release delivery resources, and resolve through qualified original receipt rather than re-execution. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R132; L112: **Decision and output worksheet.** For separately qualified durable remote effect fixture, arrange one verified owner commit and independently observe allowed receipt delivery. Pause equivalent second run after commit then revoke current publication right; authority still records exact original committed disposition, but public sink gets no authorized data/receipt bytes. Save scope/profile dimensions and owner evidence separately from transport extent; no inferred rollback or duplicate apply.; existing IDs TEST-34A110D4FC24D06DCB2F-A6A0BF138A | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-34A110D4FC24D06DCB2F-9E73E878F3, REQ-34A110D4FC24D06DCB2F-53D0C7ED15 and existing verification identifiers TEST-34A110D4FC24D06DCB2F-A6A0BF138A are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized envelope and stable operation identity to owner-dispatched result, not transaction proof by routing.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-34A110D4FC24D06DCB2F-R154-01.** MUST revalidate expected context before dispatch and scope at result publication, rejecting stale binding without leaking protected row or receipt

**TEST-34A110D4FC24D06DCB2F-R154-01 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R154-01).** NotRun: change policy epoch after query result generated but before response boundary; verify no unauthorized payload emitted

**REQ-34A110D4FC24D06DCB2F-R154-02.** MUST preserve stable key/digest across repeated submissions and refuse changed digest without additional logical commit

**TEST-34A110D4FC24D06DCB2F-R154-02 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R154-02).** NotRun: repeat same key with distinct canonical digest after initial committed result and assert conflict, one effect

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Finalize owner outcome into authorized result envelope with separate response grant and delivery state. Pre-handoff refusal may prove no dispatch; post-commit projection denied, serialization failure or sink failure cannot change owner disposition. Do not expose raw denied receipt or retry advice derived from transport.

Readiness: targeted design refinement only. Exact typed outcome envelope/result release gate and W1 registry remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-34A110D4FC24D06DCB2F-R193-01.** Response module MUST maintain terminal owner facts independently of release/delivery status.

**TEST-34A110D4FC24D06DCB2F-R193-01 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R193-01).** Owner commits K, publication grant revoked while encoder waiting. No receipt payload emitted, no synthetic abort or replacement retry; K remains resolution-bound.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact typed outcome envelope/result release gate and W1 registry remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Record only exact matched synthetic owner terminal event, subsequent disclosure failure changes output only not owner fact.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-34A110D4FC24D06DCB2F-R195-01.** Response model MUST not rewrite committed fixture outcome on revoked output.

**TEST-34A110D4FC24D06DCB2F-R195-01 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R195-01).** SL0-03 confirmed commit then denied output remains committed fact, no payload.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/request.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-34A110D4FC24D06DCB2F-R196-01.** Preserve exact approved role crates/samueldb-server/src/request.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-34A110D4FC24D06DCB2F-R196-01 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/request.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Dispatch existing real P::ReadRequest through actual Core BeginRead/read/End on same pinned handle; preserve associated owner ReadResult exact bytes/values and current scope. Return complete success only after read End confirmed, unknown cleanup retains custody, no fake NotFound or expected-value substitution.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [368-r054-first-server-handoff.md](../../../docs/implementation/368-r054-first-server-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](../../../apps/samueldb-server/src/main.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-34A110D4FC24D06DCB2F-R196-02.** Request owner MUST use real typed owner path and not publish a successful output when End unresolved.

**TEST-34A110D4FC24D06DCB2F-R196-02 (NotRun; verifies REQ-34A110D4FC24D06DCB2F-R196-02).** SL1-01/04 actual key7 value and key8 absence; End error prevents successful completed label.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-34A110D4FC24D06DCB2F-R235-01: Exact original exchange identity and phase, unknown after handoff and disconnect; known terminal unchanged if output withheld.

TEST-34A110D4FC24D06DCB2F-R235-01: SL0-03 prepared revoke no dispatch; handed-off unknown, then exact terminal and denied output. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 236 — Selected local implementation

Read uses exact P::ReadRequest/ReadResult in one mutable synchronous call through Core BeginRead, read, End. Only confirmed End returns success; failed End fences local admission and retains any owner result without disclosure. Denied/foreign grant remains owner error, never absent.

**REQ-34A110D4FC24D06DCB2F-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-34A110D4FC24D06DCB2F-R236-01 (NotRun contractual register; verifies REQ-34A110D4FC24D06DCB2F-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
