---
document_id: "SDB-DOC-4A0F016646B62EF5921E"
title: "Rust contract: crates/samueldb-sync/src/checkpoint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/checkpoint.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/checkpoint.contract.md"
implementation_path: "crates/samueldb-sync/src/checkpoint.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4A0F016646B62EF5921E-813FFB0E44","REQ-4A0F016646B62EF5921E-6D2BA34116","REQ-4A0F016646B62EF5921E-R154-01","REQ-4A0F016646B62EF5921E-R154-02","REQ-4A0F016646B62EF5921E-R193-01","REQ-4A0F016646B62EF5921E-R195-01","REQ-4A0F016646B62EF5921E-R196-01"]
test_ids: ["TEST-4A0F016646B62EF5921E-A2E94225D0","TEST-4A0F016646B62EF5921E-BD8C88C062","TEST-4A0F016646B62EF5921E-8FD252933C","TEST-4A0F016646B62EF5921E-R154-01","TEST-4A0F016646B62EF5921E-R154-02","TEST-4A0F016646B62EF5921E-R193-01","TEST-4A0F016646B62EF5921E-R195-01","TEST-4A0F016646B62EF5921E-R196-01"]
referenced_requirement_ids: ["F35"]
prior_document_sha256: "81ce7ab61339fa0eeba790a1691e9177d206209bf65244bad4498b0492eba583"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "63f865aa2631e860304725d06fd3da80d386edfbc73ffb267a3f0d35c24ec0a4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4A0F016646B62EF5921E-813FFB0E44","REQ-4A0F016646B62EF5921E-6D2BA34116"],"dependency":["TEST-4A0F016646B62EF5921E-8FD252933C"],"verification":["TEST-4A0F016646B62EF5921E-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-4A0F016646B62EF5921E-R154-01","test":"TEST-4A0F016646B62EF5921E-R154-01","status":"NotRun"},{"requirement":"REQ-4A0F016646B62EF5921E-R154-02","test":"TEST-4A0F016646B62EF5921E-R154-02","status":"NotRun"},{"requirement":"REQ-4A0F016646B62EF5921E-R193-01","test":"TEST-4A0F016646B62EF5921E-R193-01","status":"NotRun"},{"requirement":"REQ-4A0F016646B62EF5921E-R195-01","test":"TEST-4A0F016646B62EF5921E-R195-01","status":"NotRun"},{"requirement":"REQ-4A0F016646B62EF5921E-R196-01","test":"TEST-4A0F016646B62EF5921E-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact local durable sync progress schema/atomic owner port remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/checkpoint.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/checkpoint.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped sync session, applied cursor and local verified disposition set → durable resumable checkpoint.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Publish cursor only with corresponding committed, authorized application evidence, retaining source incarnation and negotiated epoch.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CheckpointGap or ResnapshotRequired preserves previous durable position and prevents silently skipping the missing authorized effect.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash between receiving and applying event E; after restart, E appears again without advancing checkpoint past it.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Keep inbound base and outbound settlement as distinct typed frontiers. CDC through 90 says nothing about pending origin 12; restart inbound at 90 and independently reconcile 12.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProposeSettlementCheckpoint takes exact current sync scope/epoch, prior ordered prefix and independently settled terminal receipts. Advance over only the contiguous qualified prefix after original disposition and local provisional removal complete as promised. A settled item at ordinal 3 does not bridge unresolved item 2; durable feed progress of matching numeric position is unrelated. Failure preserves the last qualified checkpoint and broad source pins are not automatically relinquished.

## Paired interface R091 · M11

[Integration rule M11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m11) · [Counterpart](../../../crates/samueldb-stream/src/checkpoint.contract.md).

M11 offline-side guard paired with stream/src/checkpoint: advance only contiguous exact settled original operations and authorized atomically recorded local removal/apply observations. A received CDC row or a C1 committed cursor cannot discharge an unresolved offline operation; an equal numerical cursor never changes domain. Keep earlier known prefix and retain pending dependent resources until original outcome resolution.

## Implementation acceptance R095-ROOT-23

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-23. Provide qualified terminal local settlement for ordinals 1 and 3, with ordinal 2 still unresolved. Strict-prefix acknowledged cursor advances to 1 only. After proof of exact original disposition for 2, ordered publication may advance continuously to 3. Old CDC numeric cursor 3 in another domain and unsigned/mismatched settlement never move the current window.

## End-to-end schedule R098-T05-3

[Implementation schedule T05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t05) · [Step 1](../../../crates/samueldb-sync/src/schema_sync.contract.md#end-to-end-schedule-r098-t05-1) · [Step 2](../../../crates/samueldb-sync/src/synchronizer.contract.md#end-to-end-schedule-r098-t05-2). Documentary acceptance only; not executed.

T05 · Step 3 of 3, verify exact known prefix. After adequate receipt lookup returns complete original G, confirm ordered whole-group evidence under current resolve rights before discarding provisional members/advancing local prefix. Retry same receipt produces one logical advancement only. With only truncated packet or an unrelated CDC cursor, preserve both members and the old local checkpoint.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T05 capture the prior checkpoint and intended prefix proof alongside the full original group receipt from its real owner. Give replay only a single confirmed member and independently read checkpoint after restart; it must stay at the prior authorized position. Complete current control can advance once; no retries may cross scope or forget unresolved holes.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume exact original group coverage and terminal authorization from reconciliation, plus the preceding durable local offline coordinate. Prove the next group prefix complete and eligible before handing checkpoint to its local qualified owner. Partial receipt, unknown outcome or mismatch between local and authoritative axes blocks advancement; CDC delivery scope does not substitute.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

With exact complete original-group acknowledgment and current local scope, advance only the covered monotone prefix. One member, wrong device or ambiguous terminal publication leaves the older admitted position or explicit uncertainty and preserves original pending protection. Retry just the qualified original lookup; don't invent a terminal position or substitute a live stream ACK for offline evidence.

## Master clause reconciliation R118 M19-046

[Pinned master clause M19-046](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1033-L1033) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-046). Reviewed-partial; design only, runtime NotRun.

Record progress only for the exact verified complete original group prefix. Compare original identifiers and authoritative terminal outcome before requesting scoped checkpoint persist; partial receipts or unavailable lookup leave older proof or explicit uncertainty. Never derive group completion from stream delivery progress or local transfer counts.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

OFF1 release qualification requires a matching authorized original full-group receipt and monotone covered prefix under a real local provider cut; one visible member or an application transport ACK is insufficient. Missing complete evidence leaves pending state and prior checkpoint intact. STREAM2 progress is a different path, not fallback proof.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Consume exact authorized original-group decision from transaction and the qualified covered source progress through existing CDC evidence; core retains scoped identity. Do not import stream/transport offsets or update a raw storage frontier as a parallel checkpoint authority. A partial member or missing retained-cut proof leaves previous checkpoint and pending history unchanged.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-OFFF10: Reconnect with a previous resumable cursor C and apply a session suffix with one authorized committed disposition followed by an unresolved effect. An independent interval worksheet permits only a verified contiguous prefix or unchanged C per the owning publication transaction; neither permits a checkpoint covering the unresolved effect. Preserve session epoch, owner receipts and applied-versus-durable cursor traces.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4A0F016646B62EF5921E-813FFB0E44 | 12 | requirement_group |
| REQ-4A0F016646B62EF5921E-6D2BA34116 | 17 | requirement_group |
| TEST-4A0F016646B62EF5921E-A2E94225D0 | 22 | evidence_group |
| TEST-4A0F016646B62EF5921E-BD8C88C062 | 55 | evidence_group |
| TEST-4A0F016646B62EF5921E-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: ProposeSettlementCheckpoint takes exact current sync scope/epoch, prior ordered prefix and independently settled terminal receipts. Advance over only the contiguous qualified prefix after original disposition and local provisional removal complete as promised. A settled item at ordinal 3 does not bridge unresolved item 2; durable feed progress of matching numeric position is unrelated. Failure preserves the last qualified checkpoint and broad source pins are not automatically relinquished. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Publish cursor only with corresponding committed, authorized application evidence, retaining source incarnation and negotiated epoch.; existing IDs REQ-4A0F016646B62EF5921E-813FFB0E44, REQ-4A0F016646B62EF5921E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Consume exact authorized original-group decision from transaction and the qualified covered source progress through existing CDC evidence; core retains scoped identity. Do not import stream/transport offsets or update a raw storage frontier as a parallel checkpoint authority. A partial member or missing retained-cut proof leaves previous checkpoint and pending history unchanged.; existing IDs TEST-4A0F016646B62EF5921E-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: With exact complete original-group acknowledgment and current local scope, advance only the covered monotone prefix. One member, wrong device or ambiguous terminal publication leaves the older admitted position or explicit uncertainty and preserves original pending protection. Retry just the qualified original lookup; don't invent a terminal position or substitute a live stream ACK for offline evidence. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: R132-OFFF10: Reconnect with a previous resumable cursor C and apply a session suffix with one authorized committed disposition followed by an unresolved effect. An independent interval worksheet permits only a verified contiguous prefix or unchanged C per the owning publication transaction; neither permits a checkpoint covering the unresolved effect. Preserve session epoch, owner receipts and applied-versus-durable cursor traces.; existing IDs TEST-4A0F016646B62EF5921E-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4A0F016646B62EF5921E-813FFB0E44, REQ-4A0F016646B62EF5921E-6D2BA34116 and existing verification identifiers TEST-4A0F016646B62EF5921E-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped session and verified contiguous dispositions to durable resumable checkpoint.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [synchronizer.contract.md](synchronizer.contract.md) · [change.contract.md](change.contract.md).

### Normative behaviour and paired acceptance

**REQ-4A0F016646B62EF5921E-R154-01.** Checkpoint MUST NOT advance over unsettled required operation.

**TEST-4A0F016646B62EF5921E-R154-01 (NotRun; verifies REQ-4A0F016646B62EF5921E-R154-01).** NotRun — Operations 10 and 12 have terminal proof but 11 unknown; progress stops at 10.

**REQ-4A0F016646B62EF5921E-R154-02.** Unknown checkpoint publication MUST resolve exact attempt, not replace pending state.

**TEST-4A0F016646B62EF5921E-R154-02 (NotRun; verifies REQ-4A0F016646B62EF5921E-R154-02).** NotRun — Lose checkpoint reply at 15 after application; restart verifies original checkpoint rather than skipping pending 16.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind checkpoint advance to complete contiguous authorized application dispositions and original group/member digest, device incarnation and negotiated epoch. Persist local dedupe, overlay removal and checkpoint in one owner transaction when group atomicity applies; lost barrier or reply resolves original progress, never advances based on transport ACK.

Readiness: targeted design refinement only. Exact local durable sync progress schema/atomic owner port remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-4A0F016646B62EF5921E-R193-01.** Checkpoint MUST not accept partial group evidence or move beyond unresolved preceding accepted interval.

**TEST-4A0F016646B62EF5921E-R193-01 (NotRun; verifies REQ-4A0F016646B62EF5921E-R193-01).** Group G contains A,B; receive valid A-only receipt and then later group H receipt. No G cleared or checkpoint past H; positive complete G proof may advance atomically once.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact local durable sync progress schema/atomic owner port remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Evaluate exact contiguous accepted group from previous acknowledged scope/sequence, checked predecessor+1; return candidate advance last only under matching complete group proof.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-4A0F016646B62EF5921E-R195-01.** Checkpoint model MUST not move past unresolved preceding group or partial receipt.

**TEST-4A0F016646B62EF5921E-R195-01 (NotRun; verifies REQ-4A0F016646B62EF5921E-R195-01).** OF0-01 checkpoint7→9 candidate; OF0-02 checkpoint6 Gap.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/checkpoint.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4A0F016646B62EF5921E-R196-01.** Preserve exact approved role crates/samueldb-sync/src/checkpoint.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-4A0F016646B62EF5921E-R196-01 (NotRun; verifies REQ-4A0F016646B62EF5921E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/checkpoint.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-4A0F016646B62EF5921E-R235-01.** Exact scope, earlier coverage and checked predecessor successor enables candidate advancement only. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-4A0F016646B62EF5921E-R235-01 (NotRun in design; verifies REQ-4A0F016646B62EF5921E-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
