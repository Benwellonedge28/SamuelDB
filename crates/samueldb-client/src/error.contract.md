---
document_id: "SDB-DOC-D8FDE1932A0022286EBC"
title: "Rust contract: crates/samueldb-client/src/error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/error.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/error.contract.md"
implementation_path: "crates/samueldb-client/src/error.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D8FDE1932A0022286EBC-813FFB0E44","REQ-D8FDE1932A0022286EBC-6D2BA34116","REQ-D8FDE1932A0022286EBC-R154-01","REQ-D8FDE1932A0022286EBC-R154-02","REQ-D8FDE1932A0022286EBC-R193-01","REQ-D8FDE1932A0022286EBC-R195-01","REQ-D8FDE1932A0022286EBC-R196-01","REQ-D8FDE1932A0022286EBC-R235-01"]
test_ids: ["TEST-D8FDE1932A0022286EBC-A2E94225D0","TEST-D8FDE1932A0022286EBC-E3C1872F0A","TEST-D8FDE1932A0022286EBC-7D0995E982","TEST-D8FDE1932A0022286EBC-R154-01","TEST-D8FDE1932A0022286EBC-R154-02","TEST-D8FDE1932A0022286EBC-R193-01","TEST-D8FDE1932A0022286EBC-R195-01","TEST-D8FDE1932A0022286EBC-R196-01","TEST-D8FDE1932A0022286EBC-R235-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "f7cf07edd767a74a7b0446cb81f36b9b7a8f7da814796dc012edf14bc679f9a7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "76c7f5514c196c3c75eb916351c65e44cf68ab5a9eac6b5cd649820aacdf9572"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D8FDE1932A0022286EBC-813FFB0E44","REQ-D8FDE1932A0022286EBC-6D2BA34116"],"dependency":["TEST-D8FDE1932A0022286EBC-7D0995E982"],"verification":["TEST-D8FDE1932A0022286EBC-7D0995E982"]}}
paired_requirement_tests: [{"requirement":"REQ-D8FDE1932A0022286EBC-R154-01","test":"TEST-D8FDE1932A0022286EBC-R154-01","status":"NotRun"},{"requirement":"REQ-D8FDE1932A0022286EBC-R154-02","test":"TEST-D8FDE1932A0022286EBC-R154-02","status":"NotRun"},{"requirement":"REQ-D8FDE1932A0022286EBC-R193-01","test":"TEST-D8FDE1932A0022286EBC-R193-01","status":"NotRun"},{"requirement":"REQ-D8FDE1932A0022286EBC-R195-01","test":"TEST-D8FDE1932A0022286EBC-R195-01","status":"NotRun"},{"requirement":"REQ-D8FDE1932A0022286EBC-R196-01","test":"TEST-D8FDE1932A0022286EBC-R196-01","status":"NotRun"},{"requirement":"REQ-D8FDE1932A0022286EBC-R235-01","test":"TEST-D8FDE1932A0022286EBC-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact public error registry mapping and versioned projection rules remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/error.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/error.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Phase, cause, scope and known decision → safe structured error/outcome code

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve known abort vs commit vs unknown, category and advice; redact untrusted payload

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Do not map unsupported/denied/unknown to success

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Transport loss after decision carries Resolve advice not safe fresh replay
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact carrier projection and advisory metadata (R077)

Keep unsupported projection/refusal distinct from a confirmed committed receipt. A response decode failure after possible dispatch is not abort; use exact original resolution. Do not map missing required values to NULL or report a partial decoded payload as success.

## Bounded frames and exact transport grants (R079)

Keep unsupported profile, resource exhaustion and transport truncation distinct. Do not infer safe mutation retry from HTTP status or echo untrusted payload as diagnostic.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ProjectClientFailure(local phase, checked authority outcome if available) → typed caller disposition and optional recovery advice.** Resolve evidence first; distinguish a pre-send validation failure from post-send receive failure. A pre-send invalid profile is definitive no-dispatch; the same local timeout post-dispatch remains indeterminate absent trusted terminal evidence.

## Paired interface R091 · K02

[Integration rule K02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k02) · [Counterpart](../../../crates/samueldb-protocol/src/error.contract.md).

**K02 consumer ← Protocol Error (crates/samueldb-protocol/src/error.rs).** Validate ScopedErrorEvidence against negotiated profile and original operation context before choosing caller disposition. An unsupported category or unmatched claimed decision after dispatch remains unresolved rather than definitive abort. Close transport waiter and retain eligible original lookup identity.

## Paired interface R093 · U04

[Integration rule U04](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u04) · [Counterpart](../../../crates/samueldb-error/src/lib.contract.md).

**U04 consumer ← Error Library (crates/samueldb-error/src/lib.rs).** Treat a stable failure type as representational only; combine with exact verified response/operation stage under client receipt rules. An untrusted abort-shaped payload after request dispatch does not prove rollback. Free waiter resources and retain only authorized resolution identity.

## Implementation acceptance R095-OPS-08

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B08.** The same local cancellation class arises before dispatch and while an admitted decision remains pending in separate tests. Before-dispatch is definitive noneffect; post-dispatch absent owner evidence is unresolved, not proof of abort. Retire waiting resources in both while preserving only authorized original lookup identity for the latter.

## End-to-end schedule R099-O08-3

[Implementation schedule O08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o08) · [Step 1](../../../crates/samueldb-client/src/connection.contract.md#end-to-end-schedule-r099-o08-1) · [Step 2](../../../crates/samueldb-client/src/pool.contract.md#end-to-end-schedule-r099-o08-2). Documentary acceptance only; not executed.

**O08 · Preserve failure class.** If checkout never dispatches, classify failed admission as noneffect; interruption after dispatch on an earlier operation still unresolved absent evidence. Neither case generates a fresh write identity or borrows another tenant's cached response. Cleanup counters separate pool/transport accounting from durable effect state.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Early/late failure sign-off.** Instrument owner admission independently from network-error classification. Compare no-dispatch checkout refusal with same closed-transport symptom after accepted write; only first may claim definite noneffect, second remains unresolved absent authority proof. Test must show no fresh write identity, and transport closure without owner evidence cannot certify post-effect abort.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Use qualified protocol EncodedStatus as representational input and original request stage/owner outcome as separate evidence. Map to scoped error/disposition only after correlation and authorization are verified. Missing authoritative terminal result stays unresolved after dispatch; an apparently terminal code is not a license to retry with new identity or to inspect another tenant.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Proven owner non-dispatch may authorize appropriate corrected attempt; same local transport error after send without terminal authority must remain unresolved. Dispose wait/correlation lease and retain permitted operation identity for resolution. Do not reuse another connection's cached status, change digest or classify unknown as abort to justify fresh write.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Driver compatibility includes preservation of known-noneffect, verified terminal and unresolved disposition under the exact adapter and scope, not only successful serialization. If receiver cannot represent original unresolved operation without coercing to definitive failure, reject that route for durable writes. Reconnect and ordinary local error reporting cannot be used to qualify retry behavior without separately proved resolution mapping.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Local G1-V result distinction and optional W1 scoped transport/decision projection are separate compatibility obligations. Test verified predispatch noneffect versus unresolved after real dispatch against actual owner and exact projection. Without proof do not expose remote retry or restart-resolution claims; where outcome evidence is absent, preserve unresolved or refuse instead of synthetic abort.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Consume protocol EncodedStatus where qualified and typed scoped evidence through client/core; error mapping cannot inspect raw server/transaction/WAL state via direct imports. Lack of matching owner evidence after dispatch remains unresolved even when a status looks definitive. Permit only configured owner resolution; no local invented receipt, retry or abort.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Pair pre-admission durable-open refusal and observed volatile publication followed by interrupted local projection. Check category using independent owner counters/frontier: first causes no operation admission or root switch; second preserves volatile owner's known result. Record observed cause/output failure separately rather than manufacturing abort or retry-as-new advice.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-011

**Client nonlossy error.**

- **Input and exact expected result:** Receiving typed refusal for exact Decimal(123450, scale 4) under insufficient resource does not mean value is invalid or equivalent to a rounded value; distinguish supported exact result from blocked admission using actual owner evidence.
- **Scope, failure and reviewer evidence:** Underbudget after request handoff with unknown result preserves ambiguity and same qualified resolution reference where allowed. Verify no auto retry with approximate representation, fresh identity or default zero; retain only safe scope-bound outcome evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: crates/samueldb-client/src/error.rs | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D8FDE1932A0022286EBC-813FFB0E44 | 12 | requirement_group |
| REQ-D8FDE1932A0022286EBC-6D2BA34116 | 17 | requirement_group |
| TEST-D8FDE1932A0022286EBC-A2E94225D0 | 22 | evidence_group |
| TEST-D8FDE1932A0022286EBC-E3C1872F0A | 65 | evidence_group |
| TEST-D8FDE1932A0022286EBC-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: **ProjectClientFailure(local phase, checked authority outcome if available) → typed caller disposition and optional recovery advice.** Resolve evidence first; distinguish a pre-send validation failure from post-send receive failure. A pre-send invalid profile is definitive no-dispatch; the same local timeout post-dispatch remains indeterminate absent trusted terminal evidence. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Preserve known abort vs commit vs unknown, category and advice; redact untrusted payload; existing IDs REQ-D8FDE1932A0022286EBC-813FFB0E44, REQ-D8FDE1932A0022286EBC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: **Dependency guard:** Consume protocol EncodedStatus where qualified and typed scoped evidence through client/core; error mapping cannot inspect raw server/transaction/WAL state via direct imports. Lack of matching owner evidence after dispatch remains unresolved even when a status looks definitive. Permit only configured owner resolution; no local invented receipt, retry or abort.; existing IDs TEST-D8FDE1932A0022286EBC-7D0995E982 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: **Failure decisions:** Proven owner non-dispatch may authorize appropriate corrected attempt; same local transport error after send without terminal authority must remain unresolved. Dispose wait/correlation lease and retain permitted operation identity for resolution. Do not reuse another connection's cached status, change digest or classify unknown as abort to justify fresh write. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R131; L106: **First-build evidence:** Pair pre-admission durable-open refusal and observed volatile publication followed by interrupted local projection. Check category using independent owner counters/frontier: first causes no operation admission or root switch; second preserves volatile owner's known result. Record observed cause/output failure separately rather than manufacturing abort or retry-as-new advice.; existing IDs TEST-D8FDE1932A0022286EBC-7D0995E982 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D8FDE1932A0022286EBC-813FFB0E44, REQ-D8FDE1932A0022286EBC-6D2BA34116 and existing verification identifiers TEST-D8FDE1932A0022286EBC-7D0995E982 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Client maps authoritative decisions and uncertain transport to redacted typed failure/retry classification.

Controlling and related design paths: [client.md](../../../docs/implementation/crates/client.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

### Normative behaviour and paired acceptance

**REQ-D8FDE1932A0022286EBC-R154-01.** MUST preserve unknown outcome when a post-dispatch response is unavailable rather than classify definitive abort

**TEST-D8FDE1932A0022286EBC-R154-01 (NotRun; verifies REQ-D8FDE1932A0022286EBC-R154-01).** NotRun: simulate socket timeout after send and compare with pre-dispatch failure; assert distinct outcome class

**REQ-D8FDE1932A0022286EBC-R154-02.** MUST return only authorized resolution material and owner-based retry advice, avoiding new-key replay after uncertainty

**TEST-D8FDE1932A0022286EBC-R154-02 (NotRun; verifies REQ-D8FDE1932A0022286EBC-R154-02).** NotRun: simulate resolution denied under changed scope; assert no opaque receipt material or fresh retry advice conveyed

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use source phase to choose caller-visible categories, separating local no-dispatch, owner-confirmed non-effect/decision, and indeterminate potentially dispatched. An authenticated owner decision may remain known even when its details cannot be disclosed under current grant; avoid encoding confidential receipt data or substituting an abort advice.

Readiness: targeted design refinement only. Exact public error registry mapping and versioned projection rules remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-D8FDE1932A0022286EBC-R193-01.** Client error projection MUST preserve owner outcome uncertainty and independent disclosure disposition.

**TEST-D8FDE1932A0022286EBC-R193-01 (NotRun; verifies REQ-D8FDE1932A0022286EBC-R193-01).** After transmitted request get owner committed status but revoke receipt detail access before output. Caller sees permitted redacted outcome/refusal only; not advised to submit a replacement operation and no sensitive digest is echoed.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact public error registry mapping and versioned projection rules remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Map fixture prehandoff vs handed-off unknown and independently confirmed decision, redacting denied resolution, no retry advice or wire code.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-D8FDE1932A0022286EBC-R195-01.** Client fixture error classification MUST not convert unknown into known non-effect.

**TEST-D8FDE1932A0022286EBC-R195-01 (NotRun; verifies REQ-D8FDE1932A0022286EBC-R195-01).** CE0-02,04 lost handed-off response Unknown even after denied resolve.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/error.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D8FDE1932A0022286EBC-R196-01.** Preserve exact approved role crates/samueldb-client/src/error.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D8FDE1932A0022286EBC-R196-01 (NotRun; verifies REQ-D8FDE1932A0022286EBC-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/error.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-D8FDE1932A0022286EBC-R235-01: Reuse Resource and Error native checked work; domain-local fixture dispositions not wire errors. Charge before comparisons/output.

TEST-D8FDE1932A0022286EBC-R235-01: CE0 budget refusal and no partial state. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
