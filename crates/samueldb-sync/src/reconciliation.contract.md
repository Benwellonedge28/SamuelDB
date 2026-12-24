---
document_id: "SDB-DOC-A2595361C400A796D2E0"
title: "Rust contract: crates/samueldb-sync/src/reconciliation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/reconciliation.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/reconciliation.contract.md"
implementation_path: "crates/samueldb-sync/src/reconciliation.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A2595361C400A796D2E0-C6867AC191","REQ-A2595361C400A796D2E0-7DB322AFFE","REQ-A2595361C400A796D2E0-R152-01","REQ-A2595361C400A796D2E0-R152-02","REQ-A2595361C400A796D2E0-R193-01","REQ-A2595361C400A796D2E0-R195-01","REQ-A2595361C400A796D2E0-R196-01"]
test_ids: ["TEST-A2595361C400A796D2E0-1190F25CA0","TEST-A2595361C400A796D2E0-8DBAC4B228","TEST-A2595361C400A796D2E0-C62C5C0C20","TEST-A2595361C400A796D2E0-R152-01","TEST-A2595361C400A796D2E0-R152-02","TEST-A2595361C400A796D2E0-R193-01","TEST-A2595361C400A796D2E0-R195-01","TEST-A2595361C400A796D2E0-R196-01"]
referenced_requirement_ids: ["F35","P083"]
prior_document_sha256: "6acae29ea90e6f65c985fdf6b859f7863909064bcc3f3697bf53c555bc020068"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e1f605028fdf86df85435a957edcc9efb064f3cef04c1c06fb59db7a13ae91e5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A2595361C400A796D2E0-C6867AC191","REQ-A2595361C400A796D2E0-7DB322AFFE"],"dependency":["TEST-A2595361C400A796D2E0-C62C5C0C20"],"verification":["TEST-A2595361C400A796D2E0-C62C5C0C20"]}}
paired_requirement_tests: [{"requirement":"REQ-A2595361C400A796D2E0-R152-01","test":"TEST-A2595361C400A796D2E0-R152-01","status":"NotRun"},{"requirement":"REQ-A2595361C400A796D2E0-R152-02","test":"TEST-A2595361C400A796D2E0-R152-02","status":"NotRun"},{"requirement":"REQ-A2595361C400A796D2E0-R193-01","test":"TEST-A2595361C400A796D2E0-R193-01","status":"NotRun"},{"requirement":"REQ-A2595361C400A796D2E0-R195-01","test":"TEST-A2595361C400A796D2E0-R195-01","status":"NotRun"},{"requirement":"REQ-A2595361C400A796D2E0-R196-01","test":"TEST-A2595361C400A796D2E0-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact atomic local settlement and authenticated complete group receipt contracts remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/reconciliation.rs

**Revision 042 P083:** [Candidate refinement](../../../docs/implementation/227-p083-qualified-grow-only-merge.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/201-offline-bounded-reconnect.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/reconciliation.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped stable operation identity, source epoch and staged state → typed disposition or scoped evidence

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate dedupe, current permission and writer/fence; record once through authoritative layer, never infer external effects

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict, Denied or UnknownOutcome when proof missing

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay same operation after lost reply returns original decision; different digest conflicts
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## OFF1 schema cutover authority (R066)

Resolve original scoped identity and digest through qualified current receipt authority before new-effect admission; resolution must not open a retired codec. Verify exact group proof and apply terminal disposition, prefix and overlay removal atomically. Inadequate authorized projection keeps the group pending.

## Scoped offline and CDC continuity (R079)

Bind stage to exact original envelope and target policy/schema evidence. If final guard changes, discard private candidates and recheck original; no stale permission publication or new identity.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input original provisional group, current exact scope proof, authorized disposition and required server evidence; output one group settlement or unresolved status. Match all members and original digest before any status transition, retain original proof and charge when result is ambiguous, and release only private drained buffers. In debit/credit, one admitted member receipt cannot settle either half as an accepted group.

## Paired interface R089 · T11

[Integration rule T11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t11) · [Counterpart](../../../crates/samueldb-cdc/src/change_feed.contract.md).

T11 producer for samueldb-cdc/src/change_feed: submit exact original scoped offline group to transaction authority; retain provisional local data separately and produce no committed change envelope on staging or review. Exact replay may observe prior receipt but must not reapply. Fixture signed acknowledgment truncated to only one member leaves both provisional effects unresolved, not eligible for a committed feed.

## Paired interface R093 · P07

[Integration rule P07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p07) · [Counterpart](../../../crates/samueldb-sync/src/lib.contract.md).

P07 provider counterpart to sync/src/lib: compare original provisional group identity/digest and all obligated member evidence under current scoped authority, then hand one group disposition to façade only after controlling settlement is proved. Unresolved group resources remain protected while temporary response/read buffers drain; no automatic reinterpretation or last-write-wins. Fixture missing debit or credit receipt preserves both records provisional, while complete matching authoritative proof yields one scope-correct settlement.

## Implementation acceptance R096-ROOT-25

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C25. Seal exactly debit/credit-like neutral paired fixture effects under original group intent; send only one valid member receipt as a truncated reply. No terminal local settlement or provisional clearing. Complete proof under exact group+scope advances permitted state once, receipt replay does not create another effect. Conflict resolution can propose a linked new group, never change canonical digest under original key.

## End-to-end schedule R099-T08-3

[Implementation schedule T08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t08) · [Step 1](../../../crates/samueldb-sync/src/change.contract.md#end-to-end-schedule-r099-t08-1) · [Step 2](../../../crates/samueldb-sync/src/offline.contract.md#end-to-end-schedule-r099-t08-2). Documentary acceptance only; not executed.

T08 · Step 3 of 3. Accept complete signed original G authority proof, verify against both frozen members and current scoped resolution rights, then clear provisional members and advance authorized prefix atomically. Truncated reply with only one member proof never partially settles. Positive matching retry resolves once with unchanged final effects and original terminal identity.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Replay R099-T08 with two members and an interrupted group reply. Compare independent original receipt coverage to the local provisional inventory; a valid receipt for a single member must not erase the group or change watermark. Exact complete receipt can retire both once under current authorization. Unknown outcomes retain protected evidence without arbitrary retransmission.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire optional OFF1 reconciliation only after exact historical group identities, current permission and authoritative full original receipt lookup. Compare membership and semantic mapping before changing pending state; hand cleanup only the verified complete group disposition. A partial or unavailable receipt keeps original pending obligations and authorizes neither deletion nor resend under a new identity.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

With a verified complete original group receipt under current authority, retire precisely the covered provisional group once. A member-only or differently scoped receipt cannot clear even that group's granted provisional state or advance the group boundary. If the original lookup is ambiguous, retain pending identity and scope; retry only the original lawful resolution rather than resending a newly identified effect.

## Master clause reconciliation R118 M19-048

[Pinned master clause M19-048](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1035-L1035) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-048). Reviewed-partial; design only, runtime NotRun.

Reconcile pending offline state only after authorized exact full original receipt proves each member's terminal coverage. A partial match remains pending, and a schema/policy change can block cleanup rather than inventing conflict resolution. A fresh legal resolution may compare source and target lineage but cannot submit a fresh effect to explain unknown old effect.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release the separately qualified OFF1 reconciliation only when independent original group inventory and exact complete terminal receipt agree. Missing one member prevents any asserted whole-group retirement; unknown outcome keeps pending/protection even after temporary work closes. Requalify the exact historical scope and current access before any release claim.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the allowed transaction/catalog/security/CDC/core/resource/error interfaces and exact qualified original group outcome. Sync cannot depend directly on replication, physical storage or alternate migration/write logic to invent receipt coverage. Partial or cross-scope terminal facts retain original pending intent and allow only qualified unresolved lookup.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-OFFF12: Compare one reconnect batch replayed with stable operation identity and identical bytes to a second replay with the same identity but different bytes. The hand-authored oracle allows at most one authoritative effect, original scoped resolution on exact retry and no new effect from altered replay. Retain owner-call count, request digests and outcome under current policy.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L31: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L31: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L61: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | L33: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R125 | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A2595361C400A796D2E0-C6867AC191 | 16 | requirement_group |
| REQ-A2595361C400A796D2E0-7DB322AFFE | 21 | requirement_group |
| TEST-A2595361C400A796D2E0-1190F25CA0 | 26 | evidence_group |
| TEST-A2595361C400A796D2E0-8DBAC4B228 | 69 | evidence_group |
| TEST-A2595361C400A796D2E0-C62C5C0C20 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input original provisional group, current exact scope proof, authorized disposition and required server evidence; output one group settlement or unresolved status. Match all members and original digest before any status transition, retain original proof and charge when result is ambiguous, and release only private drained buffers. In debit/credit, one admitted member receipt cannot settle either half as an accepted group. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Validate dedupe, current permission and writer/fence; record once through authoritative layer, never infer external effects; existing IDs REQ-A2595361C400A796D2E0-C6867AC191, REQ-A2595361C400A796D2E0-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L100–105, Dependency and authority boundary R128; L104: Use the allowed transaction/catalog/security/CDC/core/resource/error interfaces and exact qualified original group outcome. Sync cannot depend directly on replication, physical storage or alternate migration/write logic to invent receipt coverage. Partial or cross-scope terminal facts retain original pending intent and allow only qualified unresolved lookup.; existing IDs TEST-A2595361C400A796D2E0-C62C5C0C20 | Review applicability and completeness |
| Failure/recovery | L82–87, Failure decisions R112; L86: With a verified complete original group receipt under current authority, retire precisely the covered provisional group once. A member-only or differently scoped receipt cannot clear even that group's granted provisional state or advance the group boundary. If the original lookup is ambiguous, retain pending identity and scope; retry only the original lawful resolution rather than resending a newly identified effect. | Review applicability and completeness |
| Acceptance evidence | L106–112, Implementation evidence packet R132; L110: R132-OFFF12: Compare one reconnect batch replayed with stable operation identity and identical bytes to a second replay with the same identity but different bytes. The hand-authored oracle allows at most one authoritative effect, original scoped resolution on exact retry and no new effect from altered replay. Retain owner-call count, request digests and outcome under current policy.; existing IDs TEST-A2595361C400A796D2E0-C62C5C0C20 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A2595361C400A796D2E0-C6867AC191, REQ-A2595361C400A796D2E0-7DB322AFFE and existing verification identifiers TEST-A2595361C400A796D2E0-C62C5C0C20 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Consume scoped stable replay key, original source incarnation and canonical operation digest, with current authorization and object/schema/profile eligibility; report authoritative recorded disposition or typed conflict, without inventing external effects.

Related controlling paths: [227-p083-qualified-grow-only-merge.md](../../../docs/implementation/227-p083-qualified-grow-only-merge.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [conflict.contract.md](conflict.contract.md).


**REQ-A2595361C400A796D2E0-R152-01.** For the P083 candidate grow-only set, reconciliation MUST distinguish exact replay of the same scoped key/digest from reuse of that key with changed digest; the latter is a conflict, not a second admitted addition.

**TEST-A2595361C400A796D2E0-R152-01 (NotRun; verifies REQ-A2595361C400A796D2E0-R152-01).** NotRun — device D submits key k for tag alpha and receives an authoritative outcome; replay k/alpha and then k/beta; verify exact replay resolves original disposition and beta is rejected without a set mutation.

**REQ-A2595361C400A796D2E0-R152-02.** Reconciliation MUST reject publication when current authorization or object existence no longer qualifies an initially staged addition; canonical set ordering does not establish causal or authorization order.

**TEST-A2595361C400A796D2E0-R152-02 (NotRun; verifies REQ-A2595361C400A796D2E0-R152-02).** NotRun — stage offline nonfinancial tag red for object X, delete X before reconnect, then submit the staged addition; assert typed refusal/conflict and no object or tag resurrection.

**Applicability:** Limited to scoped candidate OFF1/P083 nonfinancial tag-set merge; no implicit financial, monetary, identity, or deletion merge and no profile activation.

**Open before D4:** Concrete admission/store interfaces and profile qualification evidence still require implementation and verification; no runtime guarantee is claimed.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Verify exact original operation/group identity, authoritative complete outcome and matched local provisional members before local settlement. Apply overlay removal, dedupe and progress atomically; repeat same verified receipt no duplicate removal/advance. Member diagnostic success does not authorize partial group settlement.

Readiness: targeted design refinement only. Exact atomic local settlement and authenticated complete group receipt contracts remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-A2595361C400A796D2E0-R193-01.** Reconciliation MUST refuse incomplete or scope-mismatched group receipt and preserve original overlay.

**TEST-A2595361C400A796D2E0-R193-01 (NotRun; verifies REQ-A2595361C400A796D2E0-R193-01).** G debit/credit staged, receive debit-only success plus credit conflict; neither clears overlay. Full terminal group later resolves once with member-state transition and checkpoint in one local decision.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact atomic local settlement and authenticated complete group receipt contracts remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare complete ordered member/digest list and same group terminal event; exact repeat Existing, conflicting evidence no replacement, accepted candidate requires exact previous contiguous checkpoint.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-A2595361C400A796D2E0-R195-01.** Reconciliation model MUST permit only whole-group settlement, never accepted subset.

**TEST-A2595361C400A796D2E0-R195-01 (NotRun; verifies REQ-A2595361C400A796D2E0-R195-01).** OF0-01 partial A rejected; matching complete G candidate removes all once.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/reconciliation.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A2595361C400A796D2E0-R196-01.** Preserve exact approved role crates/samueldb-sync/src/reconciliation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A2595361C400A796D2E0-R196-01 (NotRun; verifies REQ-A2595361C400A796D2E0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/reconciliation.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-A2595361C400A796D2E0-R235-01.** Exact whole original ordered membership and terminal marker; missing/mismatch no settlement, exact terminal duplicate Existing, conflicting evidence no replacement, accepted checkpoint gap refuses whole removal. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-A2595361C400A796D2E0-R235-01 (NotRun in design; verifies REQ-A2595361C400A796D2E0-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
