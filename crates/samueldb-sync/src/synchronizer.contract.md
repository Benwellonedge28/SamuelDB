---
document_id: "SDB-DOC-114E7738FFE33113E266"
title: "Rust contract: crates/samueldb-sync/src/synchronizer.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/synchronizer.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/synchronizer.contract.md"
implementation_path: "crates/samueldb-sync/src/synchronizer.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-114E7738FFE33113E266-9E73E878F3","REQ-114E7738FFE33113E266-53D0C7ED15","REQ-114E7738FFE33113E266-R154-01","REQ-114E7738FFE33113E266-R154-02","REQ-114E7738FFE33113E266-R165-01","REQ-114E7738FFE33113E266-R193-01","REQ-114E7738FFE33113E266-R195-01","REQ-114E7738FFE33113E266-R196-01"]
test_ids: ["TEST-114E7738FFE33113E266-2B1D6194EB","TEST-114E7738FFE33113E266-82B97136A0","TEST-114E7738FFE33113E266-F61641013B","TEST-114E7738FFE33113E266-R154-01","TEST-114E7738FFE33113E266-R154-02","TEST-114E7738FFE33113E266-R165-01","TEST-114E7738FFE33113E266-R193-01","TEST-114E7738FFE33113E266-R195-01","TEST-114E7738FFE33113E266-R196-01"]
referenced_requirement_ids: ["F10","F35","P089","P099"]
prior_document_sha256: "efd026f5a64192624033f6b5e470faa006802f8173d4a82a1a9cc3b5715c94b6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3e56a77e66bd98be5d07fe571699581693b23cfd3c3448147b7bb6ae6e5b9bd5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-114E7738FFE33113E266-9E73E878F3","REQ-114E7738FFE33113E266-53D0C7ED15"],"dependency":["TEST-114E7738FFE33113E266-F61641013B"],"verification":["TEST-114E7738FFE33113E266-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-114E7738FFE33113E266-R154-01","test":"TEST-114E7738FFE33113E266-R154-01","status":"NotRun"},{"requirement":"REQ-114E7738FFE33113E266-R154-02","test":"TEST-114E7738FFE33113E266-R154-02","status":"NotRun"},{"requirement":"REQ-114E7738FFE33113E266-R165-01","test":"TEST-114E7738FFE33113E266-R165-01","status":"NotRun"},{"requirement":"REQ-114E7738FFE33113E266-R193-01","test":"TEST-114E7738FFE33113E266-R193-01","status":"NotRun"},{"requirement":"REQ-114E7738FFE33113E266-R195-01","test":"TEST-114E7738FFE33113E266-R195-01","status":"NotRun"},{"requirement":"REQ-114E7738FFE33113E266-R196-01","test":"TEST-114E7738FFE33113E266-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact group admission/decision lookup port and OFF1 profile authority remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/synchronizer.rs

**Revision 044 P089:** [Candidate refinement](../../../docs/implementation/265-p089-multi-region-offline-continuity.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/synchronizer.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized reconnect batch, current policy/session and durable disposition lookup → per-operation acceptance, rejection, conflict or unknown.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reauthorize registered scope, normalize operation identity, resolve prior matching digest, and submit new accepted effects only through owning transaction authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OfflineGrantExpired or OutcomeUnknown does not resubmit a possibly committed operation as fresh or imply whole-batch atomicity.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lose a reply after one operation commits, reconnect, and assert the same recorded disposition with no duplicate durable mutation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Separate transport attempts and effect admission. Hold origin 8 which depends on 7 until authoritative outcome or durable block; no resubmission with a new identity because delivery reordered.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-014), [M19-043](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m19-043), [M07-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-003).

Enumerate durable receipt resolution, ordered application and admission of new offline writes as distinct actions. A peer can be allowed to check an old receipt but not given permission to replay against a changed schema or authorization. Stop at missing frontier evidence; do not infer a full batch or exactly-once delivery from duplicate-free examples.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SettleReconnect accepts bounded ordered original sealed intents, current admissibility and exact scoped receipt authority. Look up original terminal disposition first when eligible, compare original digest, apply only fresh qualified whole groups, and stop on first nonterminal gap under strict-prefix modes. Partial lost reply or missing signature leaves group provisional; verify one complete authority outcome clears provisional effects and advances local prefix atomically. A changed digest cannot use existing receipt as approval to create another effect.

## Paired interface R090 · F10

[Integration rule F10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f10) · [Counterpart](../../../crates/samueldb-sync/src/change.contract.md).

F10 consumer of sync/src/change: match complete original group, current authorization and scoped disposition first. On otherwise admitted new group request use one authority and retain provisional state until complete terminal reply proves settlement. Lost reply or truncated group response does not clear acknowledged prefix; exact replay queries original outcome rather than admitting only some members.

## Implementation acceptance R094-ROOT-21

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-21. Seal two members M1 and M2 into one immutable authorized group. Fail delivery after verified whole terminal decision and return only one member's transport projection. Receiver clears neither provisional member until original receipt is independently resolved complete; thereafter both settle atomically and prefix advances once. Reject original key with changed M2 digest and exclude hidden member details from diagnostics.

## End-to-end schedule R098-T05-2

[Implementation schedule T05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t05) · [Step 1](../../../crates/samueldb-sync/src/schema_sync.contract.md#end-to-end-schedule-r098-t05-1) · [Step 3](../../../crates/samueldb-sync/src/checkpoint.contract.md#end-to-end-schedule-r098-t05-3). Documentary acceptance only; not executed.

T05 · Step 2 of 3, admit and settle whole G only. Reauthorize all members and compare exact original scoped digest against retained outcomes. Let authority commit under accepted mapping, then drop the response containing one member proof. Neither device cleanup nor partial settlement may run from this truncated branch. Producer observable is complete group receipt or explicitly pending, never a changed original digest.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Replay R098-T05 with both pending members and revoke one approval before authoritative admission. Independently compare grouped effect, receipt members and client pending inventory. No prefix settles, and current authorization plus published full authorized receipt in the positive branch is checked separately from the upload status. If lookup is ambiguous, preserve pending identity.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

After immutable group binding, current permission and historical mapping have been established, admit only the qualified scoped group through the transaction authority. Forward an exact complete original outcome to checkpoint; partial receipt or ambiguous interruption keeps the original pending group. This owner coordinates the handoff but does not declare commit, fabricate missing members or reissue as a fresh action.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A current complete original group with matching intent may enter qualified admission and yield only authoritative original outcomes. Per-member success, missing terminal receipt or stale authorization cannot settle any unproved group prefix; preserve original pending protection. No fresh group retry on uncertain delivery; consult exact original scope or resolve a known no-effect refusal before new admission.

## Master clause reconciliation R117 M19-050

[Pinned master clause M19-050](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1037-L1037) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-050). Reviewed-partial; design only, runtime NotRun.

Make offline group progress distinguish pending upload, unresolved original decision and authorized complete receipt. A transport acknowledgment or one member's proved outcome cannot mark the full group complete. Only independently verified exact original terminal group evidence retires pending holdings; per-attempt transfer cleanup does not.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Gate OFF1 orchestration on independently qualified validation, historic mapping and whole original-group receipt proof. Refusal or a missing operation decision after dispatch must not trigger automatic fresh-group retransmission. Keep pending identity while legal resolution runs; the profile stays unqualified if the actual owner cannot prove no duplicate settlement.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Coordinate historical schema through catalog, eligible source evidence through CDC, current grants through security/resource and full-group effects through transaction. Do not depend on ingestion, stream or a raw persistence provider to emulate settlement. If ownership or the original receipt is unresolved, preserve original scope and pending identity; never mint a fresh group to force progress.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Disconnect after authorized OFF1 transfer may have reached its original target decision owner, then recover with unchanged scoped original identity. Missing decision must retain pending state and cannot mint another group; an independently verified original terminal receipt may resolve exactly once. Retain transfer count, stable original IDs, lookup and retirement evidence and explicit unresolved control.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R088 | Review section |
| Concurrency | L1: Rust contract: crates/samueldb-sync/src/synchronizer.rs | Review section |
| Scalability | L43: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-114E7738FFE33113E266-9E73E878F3 | 14 | requirement_group |
| REQ-114E7738FFE33113E266-53D0C7ED15 | 19 | requirement_group |
| TEST-114E7738FFE33113E266-2B1D6194EB | 24 | evidence_group |
| TEST-114E7738FFE33113E266-82B97136A0 | 63 | evidence_group |
| TEST-114E7738FFE33113E266-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R088; L44: SettleReconnect accepts bounded ordered original sealed intents, current admissibility and exact scoped receipt authority. Look up original terminal disposition first when eligible, compare original digest, apply only fresh qualified whole groups, and stop on first nonterminal gap under strict-prefix modes. Partial lost reply or missing signature leaves group provisional; verify one complete authority outcome clears provisional effects and advances local prefix atomically. A changed digest canno […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Reauthorize registered scope, normalize operation identity, resolve prior matching digest, and submit new accepted effects only through owning transaction authority.; existing IDs REQ-114E7738FFE33113E266-9E73E878F3, REQ-114E7738FFE33113E266-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R130; L98: Coordinate historical schema through catalog, eligible source evidence through CDC, current grants through security/resource and full-group effects through transaction. Do not depend on ingestion, stream or a raw persistence provider to emulate settlement. If ownership or the original receipt is unresolved, preserve original scope and pending identity; never mint a fresh group to force progress.; existing IDs TEST-114E7738FFE33113E266-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: A current complete original group with matching intent may enter qualified admission and yield only authoritative original outcomes. Per-member success, missing terminal receipt or stale authorization cannot settle any unproved group prefix; preserve original pending protection. No fresh group retry on uncertain delivery; consult exact original scope or resolve a known no-effect refusal before new admission. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: Disconnect after authorized OFF1 transfer may have reached its original target decision owner, then recover with unchanged scoped original identity. Missing decision must retain pending state and cannot mint another group; an independently verified original terminal receipt may resolve exactly once. Retain transfer count, stable original IDs, lookup and retirement evidence and explicit unresolved control.; existing IDs TEST-114E7738FFE33113E266-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-114E7738FFE33113E266-9E73E878F3, REQ-114E7738FFE33113E266-53D0C7ED15 and existing verification identifiers TEST-114E7738FFE33113E266-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized current reconnect context and original disposition lookup to per-operation outcomes.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [checkpoint.contract.md](checkpoint.contract.md) · [reconciliation.contract.md](reconciliation.contract.md).

### Normative behaviour and paired acceptance

**REQ-114E7738FFE33113E266-R154-01.** Synchronizer MUST verify current authorization before any new authoritative effect.

**TEST-114E7738FFE33113E266-R154-01 (NotRun; verifies REQ-114E7738FFE33113E266-R154-01).** NotRun — Queue two changes while allowed, revoke before reconnect; neither gets new committed effect.

**REQ-114E7738FFE33113E266-R154-02.** Synchronizer MUST resolve existing durable outcome without rerunning operation.

**TEST-114E7738FFE33113E266-R154-02 (NotRun; verifies REQ-114E7738FFE33113E266-R154-02).** NotRun — Commit op 14, lose response and reconnect; one destination effect and original receipt if authorized.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [change.contract.md](change.contract.md) · [conflict.contract.md](conflict.contract.md) · [checkpoint.contract.md](checkpoint.contract.md).

**REQ-114E7738FFE33113E266-R165-01.** MUST keep local staged work, transfer receipt, authoritative reconciliation outcome and durable local application distinct. Apply only from exact original operation and qualified base/schema/grant; conflicting scope or unavailable outcome cannot advance its checkpoint.

**TEST-114E7738FFE33113E266-R165-01 (NotRun; verifies REQ-114E7738FFE33113E266-R165-01).** NotRun: Local op A uploads twice after response loss. Transfer ACK alone leaves pending; authoritative Applied under the same ID advances once; a changed payload reusing A is held as conflicting and leaves applied state intact.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Freeze reconnect group membership and immutable original digests; for each admitted whole operation/group reauthorize, resolve existing outcome first, and only call target owner if proof allows new admission. Stop or hold unknown on partial transport/owner result without inferring successful local settlement.

Readiness: targeted design refinement only. Exact group admission/decision lookup port and OFF1 profile authority remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-114E7738FFE33113E266-R193-01.** Synchronizer MUST not launch a second owner operation when original same-digest outcome is uncertain or its group membership is changed.

**TEST-114E7738FFE33113E266-R193-01 (NotRun; verifies REQ-114E7738FFE33113E266-R193-01).** Send G[A,B], lose response, resend G[A] with unchanged group ID; refuse changed group membership and resolve original G under current authorization only. No split writes.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact group admission/decision lookup port and OFF1 profile authority remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Classify next action: before submission current scope and no prior disposition match may propose submit; unresolved prior attempts only resolve original; complete matching terminal candidate settles same group. No owner calls.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-114E7738FFE33113E266-R195-01.** Sync transition MUST not submit another operation when original unknown or group changes.

**TEST-114E7738FFE33113E266-R195-01 (NotRun; verifies REQ-114E7738FFE33113E266-R195-01).** OF0-01/05 changed G under same ID refused; original Unknown resolves only same group.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/synchronizer.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-114E7738FFE33113E266-R196-01.** Preserve exact approved role crates/samueldb-sync/src/synchronizer.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-114E7738FFE33113E266-R196-01 (NotRun; verifies REQ-114E7738FFE33113E266-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/synchronizer.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-114E7738FFE33113E266-R235-01.** Only pre-submission current authorized scope suggests submit; unresolved prior attempts resolve same original, no external action. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-114E7738FFE33113E266-R235-01 (NotRun in design; verifies REQ-114E7738FFE33113E266-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
