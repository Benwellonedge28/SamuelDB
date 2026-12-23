---
document_id: "SDB-DOC-F12E29F7C503CBB1C107"
title: "Rust contract: crates/samueldb-client/src/pool.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/pool.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/pool.contract.md"
implementation_path: "crates/samueldb-client/src/pool.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F12E29F7C503CBB1C107-813FFB0E44","REQ-F12E29F7C503CBB1C107-6D2BA34116","REQ-F12E29F7C503CBB1C107-R152-01","REQ-F12E29F7C503CBB1C107-R152-02","REQ-F12E29F7C503CBB1C107-R193-01","REQ-F12E29F7C503CBB1C107-R195-01","REQ-F12E29F7C503CBB1C107-R196-01","REQ-F12E29F7C503CBB1C107-R235-01"]
test_ids: ["TEST-F12E29F7C503CBB1C107-A2E94225D0","TEST-F12E29F7C503CBB1C107-FEAEA5B23F","TEST-F12E29F7C503CBB1C107-765BC025D7","TEST-F12E29F7C503CBB1C107-R152-01","TEST-F12E29F7C503CBB1C107-R152-02","TEST-F12E29F7C503CBB1C107-R193-01","TEST-F12E29F7C503CBB1C107-R195-01","TEST-F12E29F7C503CBB1C107-R196-01","TEST-F12E29F7C503CBB1C107-R235-01"]
referenced_requirement_ids: ["F24","F25","F54"]
prior_document_sha256: "0cf099c648528edd23b8f23cf629d341c8698d159737b45ec83c3a8a740f0a61"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e25b09e80cfac3617bdb23e42207d5fde81c596c8830c63808fd87ab29c4f264"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F12E29F7C503CBB1C107-813FFB0E44","REQ-F12E29F7C503CBB1C107-6D2BA34116"],"dependency":["TEST-F12E29F7C503CBB1C107-765BC025D7"],"verification":["TEST-F12E29F7C503CBB1C107-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-F12E29F7C503CBB1C107-R152-01","test":"TEST-F12E29F7C503CBB1C107-R152-01","status":"NotRun"},{"requirement":"REQ-F12E29F7C503CBB1C107-R152-02","test":"TEST-F12E29F7C503CBB1C107-R152-02","status":"NotRun"},{"requirement":"REQ-F12E29F7C503CBB1C107-R193-01","test":"TEST-F12E29F7C503CBB1C107-R193-01","status":"NotRun"},{"requirement":"REQ-F12E29F7C503CBB1C107-R195-01","test":"TEST-F12E29F7C503CBB1C107-R195-01","status":"NotRun"},{"requirement":"REQ-F12E29F7C503CBB1C107-R196-01","test":"TEST-F12E29F7C503CBB1C107-R196-01","status":"NotRun"},{"requirement":"REQ-F12E29F7C503CBB1C107-R235-01","test":"TEST-F12E29F7C503CBB1C107-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Actual lease implementation, bounded pool policy, transport-drain evidence and authority context types remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/pool.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/pool.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Endpoint, transport profile, tenant/issuer identity binding and bounded reuse policy → isolated connection lease

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pool by qualified identity and negotiated scope; validate expiry/epoch on check-out, no mixed-tenant or unqualified profile reuse, drain streams before release and prevent reused message IDs from inheriting old outcomes.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PoolExhausted; ProfileMismatch; ReauthenticationRequired; UncleanConnection.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Tenant B cannot borrow A's authenticated channel; a canceled stream with unread terminal frame forces drain/close rather than handing stale response to next borrower.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Service drain and separate restart readiness (R078)

Withdraw draining idle connections immediately from checkout. Retire busy entries only when owned exchanges settle; track outstanding grants separately. Never migrate a live cursor or prepared mutation to replacement connection just to drain a pool.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**Checkout(pool, target/profile/scope tuple, request budget) → exclusive connection lease or refusal.** Verify matching scope and clean lifecycle before lease publication, not after first use. A released clean same-scope lease may be reused once; still-buffered or old-policy connection is discarded/drained, never lent to a different tenant. Dropping lease is not rollback evidence for a dispatched operation.

## Paired interface R090 · D05

[Integration rule D05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d05) · [Counterpart](../../../crates/samueldb-client/src/connection.contract.md).

**D05 consumer ← Client Connection (crates/samueldb-client/src/connection.rs).** Check returned lease identity, current requested scope/profile and clean exchange state before a new checkout. Same eligible idle connection can be reused exactly once per lease; pending buffers or tenant/profile drift means retire instead of letting the next borrower drain prior results.

## Implementation acceptance R094-OPS-07

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLIENT-A01.** Return two connections to a pool: one idle active-generation tenant T, one same display endpoint but generation changed with one pending frame. Reusing T obtains only the clean lease; trying to reuse the second acquires none. Pool accounting shows one approved checkout and discard/drain of the invalid candidate without consuming or resolving another tenant's frame.

## End-to-end schedule R099-O08-2

[Implementation schedule O08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o08) · [Step 1](../../../crates/samueldb-client/src/connection.contract.md#end-to-end-schedule-r099-o08-1) · [Step 3](../../../crates/samueldb-client/src/error.contract.md#end-to-end-schedule-r099-o08-3). Documentary acceptance only; not executed.

**O08 · Reuse only clean scope.** Check lease identity, generation, exact profile, tenant and clean state before lending returned socket. Matching idle connection may be reused once; buffered/stale scope never lent. On discard retire transport resources and leave any previously admitted owner work resolvable by original identity.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Pool isolation sign-off.** Capture actual lease, profile, tenant and connection-generation evidence at checkout, independently monitor underlying socket uses and final quota. Return second connection with one delayed foreign-generation response; it must not reenter the clean pool or satisfy another checkout. Owner receipts held by the discarded transport remain independently resolvable.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Consume client-owned idle connection evidence after exchange shutdown and retirement of all previous request buffers; compare current target, generation, scope and mode before borrowing. Lend one scoped lease to authorized client call only. Stale, buffered, or unscoped entry is discarded/drained, not fixed by borrowing under another tenant or by reopening a weaker session.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** If a returned connection contains stale bindings or unread buffers, do not lend it; retire transport/accounting through its owner without consuming another tenant's frame. For a clean eligible connection transport failure after handing off a write, discard loan without concluding abort. Any retry must resolve original identity under fresh compatible scope, not borrow an old scope from the pool.

## Master clause reconciliation R119 M27-010

[Pinned master clause M27-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1211-L1211) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m27-010). Reviewed-partial; design only, runtime NotRun.

A streaming API lease holds its exact scope and checked transport generation until explicit retirement or safely resolved continuation. Shared client pools cannot lend a live stream's buffered session to another borrower. On close, distinguish local mirror/waiter retirement from source completion or durable delivery progress; an unqualified resume/remote context must refuse without restarting at latest.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Transport pooling is optional even for a qualified single-session W1 path. Require checked clean-return, exact scope/profile generation, no residual buffered frames and independent cross-tenant control before enabling reuse. Absent evidence do not lend pooled sessions; a separately qualified fresh scoped connection remains possible, never downgrade profile or infer abort by socket retirement.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Client pool owns leased transport reuse via existing protocol/core/resource surfaces, not server sessions/security principal creation. A cached socket cannot reconstruct qualified scope or terminal owner result. Missing clean-generation evidence means discard/drain and refuse loan; later request uses separately admitted route, not fabricated session or decision.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Connection reuse worksheet.** In optional W1 pool fixture return one clean authorized scope A connection and one transport with prior scope's delayed response. Independently trace checkout identity, generation, pending-buffer count and retired loans. Only clean compatible connection may be lent; dirty candidate closes/drains without reaching next borrower. Owner result observations remain separate from socket close status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F12E29F7C503CBB1C107-813FFB0E44 | 12 | requirement_group |
| REQ-F12E29F7C503CBB1C107-6D2BA34116 | 17 | requirement_group |
| TEST-F12E29F7C503CBB1C107-A2E94225D0 | 22 | evidence_group |
| TEST-F12E29F7C503CBB1C107-FEAEA5B23F | 55 | evidence_group |
| TEST-F12E29F7C503CBB1C107-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: **Checkout(pool, target/profile/scope tuple, request budget) → exclusive connection lease or refusal.** Verify matching scope and clean lifecycle before lease publication, not after first use. A released clean same-scope lease may be reused once; still-buffered or old-policy connection is discarded/drained, never lent to a different tenant. Dropping lease is not rollback evidence for a dispatched operation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Pool by qualified identity and negotiated scope; validate expiry/epoch on check-out, no mixed-tenant or unqualified profile reuse, drain streams before release and prevent reused message IDs from inheriting old outcomes.; existing IDs REQ-F12E29F7C503CBB1C107-813FFB0E44, REQ-F12E29F7C503CBB1C107-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Client pool owns leased transport reuse via existing protocol/core/resource surfaces, not server sessions/security principal creation. A cached socket cannot reconstruct qualified scope or terminal owner result. Missing clean-generation evidence means discard/drain and refuse loan; later request uses separately admitted route, not fabricated session or decision.; existing IDs TEST-F12E29F7C503CBB1C107-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** If a returned connection contains stale bindings or unread buffers, do not lend it; retire transport/accounting through its owner without consuming another tenant's frame. For a clean eligible connection transport failure after handing off a write, discard loan without concluding abort. Any retry must resolve original identity under fresh compatible scope, not borrow an old scope from the pool. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: **Connection reuse worksheet.** In optional W1 pool fixture return one clean authorized scope A connection and one transport with prior scope's delayed response. Independently trace checkout identity, generation, pending-buffer count and retired loans. Only clean compatible connection may be lent; dirty candidate closes/drains without reaching next borrower. Owner result observations remain separate from socket close status.; existing IDs TEST-F12E29F7C503CBB1C107-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F12E29F7C503CBB1C107-813FFB0E44, REQ-F12E29F7C503CBB1C107-6D2BA34116 and existing verification identifiers TEST-F12E29F7C503CBB1C107-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

A lease is issued for the negotiated endpoint, tenant/issuer scope, compatible profile and epoch. Pool owns reuse and cleanup, not the authentication decision or durable transaction result.

Related controlling paths: [client.md](../../../docs/implementation/crates/client.md) · [186-w1-bounded-typed-frames.md](../../../docs/implementation/186-w1-bounded-typed-frames.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).


**REQ-F12E29F7C503CBB1C107-R152-01.** MUST revalidate a cached lease against the current scope and epoch on checkout and demand fresh authentication before exposing an expired or invalidated channel.

**TEST-F12E29F7C503CBB1C107-R152-01 (NotRun; verifies REQ-F12E29F7C503CBB1C107-R152-01).** NotRun: return an authenticated channel to idle storage, advance its epoch before checkout, and assert no request bytes leave on the stale lease.

**REQ-F12E29F7C503CBB1C107-R152-02.** MUST ensure unread terminal or in-flight messages cannot transfer between successive borrowers by draining within policy or closing the unclean channel.

**TEST-F12E29F7C503CBB1C107-R152-02 (NotRun; verifies REQ-F12E29F7C503CBB1C107-R152-02).** NotRun: release a canceled stream with one unread terminal frame, then lease for another borrower; assert either complete drain or channel replacement and zero inherited outcomes.

**Applicability:** Applies to SDK pooling where the negotiated profile qualifies reusable connections; no connection count ceiling is prescribed.

**Open before D4:** Pool scheduling, budget values and concrete drain timeout policy remain implementation qualification decisions.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Pool records are assigned to exact endpoint, security context, negotiated tuple and live connection generation. Checkout removes eligible idle record from reusable set before lease publication; return transitions only a positively drained current-generation record to idle. Unknown correlation, stale policy or failed cancellation leaves it quarantined/closed with cleanup tracked separately.

Readiness: targeted design refinement only. Actual lease implementation, bounded pool policy, transport-drain evidence and authority context types remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-F12E29F7C503CBB1C107-R193-01.** A connection MUST not reenter idle inventory while an unresolved prior exchange may still arrive or its old policy binding is stale.

**TEST-F12E29F7C503CBB1C107-R193-01 (NotRun; verifies REQ-F12E29F7C503CBB1C107-R193-01).** Return lease A while its canceled request lacks terminal/drain evidence; concurrently checkout same endpoint for B. B never receives A; late A frame cannot resolve B.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Actual lease implementation, bounded pool policy, transport-drain evidence and authority context types remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Idle→CheckedOut only from same tuple and clean state; pending/unknown drain quarantines; exact current drain and no pending permits reuse; old callback cannot free new lease.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-F12E29F7C503CBB1C107-R195-01.** Pool reference MUST prevent reuse of an incompletely drained old correlation.

**TEST-F12E29F7C503CBB1C107-R195-01 (NotRun; verifies REQ-F12E29F7C503CBB1C107-R195-01).** CE0-03 pending returns Quarantined, correct drain only otherwise held.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/pool.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F12E29F7C503CBB1C107-R196-01.** Preserve exact approved role crates/samueldb-client/src/pool.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F12E29F7C503CBB1C107-R196-01 (NotRun; verifies REQ-F12E29F7C503CBB1C107-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/pool.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-F12E29F7C503CBB1C107-R235-01: Exact lease and generation before return; pending or unconfirmed drain quarantine, no pending + exact drain allows idle; no original decision manufactured.

TEST-F12E29F7C503CBB1C107-R235-01: CE0-03 wrong generation, quarantine, late exact clean drain. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
