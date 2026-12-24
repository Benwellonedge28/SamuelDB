---
document_id: "SDB-DOC-07AC68B0E7B86BC79210"
title: "Rust contract: crates/samueldb-sync/src/offline.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/offline.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/offline.contract.md"
implementation_path: "crates/samueldb-sync/src/offline.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-07AC68B0E7B86BC79210-F7DBDA700C","REQ-07AC68B0E7B86BC79210-DBDCF8E3CB","REQ-07AC68B0E7B86BC79210-R154-01","REQ-07AC68B0E7B86BC79210-R154-02","REQ-07AC68B0E7B86BC79210-R193-01","REQ-07AC68B0E7B86BC79210-R195-01","REQ-07AC68B0E7B86BC79210-R196-01","REQ-07AC68B0E7B86BC79210-R197-01"]
test_ids: ["TEST-07AC68B0E7B86BC79210-14F7D18269","TEST-07AC68B0E7B86BC79210-25FC8B2EAD","TEST-07AC68B0E7B86BC79210-26A923AB66","TEST-07AC68B0E7B86BC79210-R154-01","TEST-07AC68B0E7B86BC79210-R154-02","TEST-07AC68B0E7B86BC79210-R193-01","TEST-07AC68B0E7B86BC79210-R195-01","TEST-07AC68B0E7B86BC79210-R196-01","TEST-07AC68B0E7B86BC79210-R197-01"]
referenced_requirement_ids: ["F09","F35","P081","P084"]
prior_document_sha256: "1cd4a578a5d009f52646707faaee8b584b69f49127bc06e0b556807d9ba4a501"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "38ea9e6a606ca92988e65f5897a9c196d8154b59e8d923ea9d291fb3738a3ba7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-07AC68B0E7B86BC79210-F7DBDA700C","REQ-07AC68B0E7B86BC79210-DBDCF8E3CB"],"dependency":["TEST-07AC68B0E7B86BC79210-26A923AB66"],"verification":["TEST-07AC68B0E7B86BC79210-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-07AC68B0E7B86BC79210-R154-01","test":"TEST-07AC68B0E7B86BC79210-R154-01","status":"NotRun"},{"requirement":"REQ-07AC68B0E7B86BC79210-R154-02","test":"TEST-07AC68B0E7B86BC79210-R154-02","status":"NotRun"},{"requirement":"REQ-07AC68B0E7B86BC79210-R193-01","test":"TEST-07AC68B0E7B86BC79210-R193-01","status":"NotRun"},{"requirement":"REQ-07AC68B0E7B86BC79210-R195-01","test":"TEST-07AC68B0E7B86BC79210-R195-01","status":"NotRun"},{"requirement":"REQ-07AC68B0E7B86BC79210-R196-01","test":"TEST-07AC68B0E7B86BC79210-R196-01","status":"NotRun"},{"requirement":"REQ-07AC68B0E7B86BC79210-R197-01","test":"TEST-07AC68B0E7B86BC79210-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact protected local staging store, device registration and expiry policy remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission."}
---

# Rust contract: crates/samueldb-sync/src/offline.rs

**Revision 042 P084:** [Candidate refinement](../../../docs/implementation/228-p084-device-revocation-reenrollment.md). Existing authority remains controlling.

**Revision 041 P081:** [Controlling candidate refinement](../../../docs/implementation/209-p081-offline-expiry-and-admission.md); no authority transfer.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/200-offline-provisional-batches.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/offline.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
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

Keep original canonical bytes, group identity, member order and historical schema immutable. A review-required notice, partial receipt, denied lookup or unknown outcome does not settle the overlay or advance its ordered prefix.

## Scoped offline and CDC continuity (R079)

Local abandonment is a presentation decision, not destination abort. Keep provisional storage charge until actual retirement; if original later resolves accepted, record it without reissue or refund from presentation alone.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input current qualified device enrollment and admitted offline policy, immutable provisional group and budget; output local provisional receipt with original identity only. Validate scope and persist complete local group under the named provisional profile before exposing it, with isolated staged cleanup on failure. An expired grant prevents further admission, but never turns the existing provisional group into server-authoritative CDC.

## Paired interface R090 · F09

[Integration rule F09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f09) · [Counterpart](../../../crates/samueldb-sync/src/schema_sync.contract.md).

F09 consumer of sync/src/schema_sync: authorize original scope, time policy and requested effects, pin the verified transform under current authority and keep original replay identity/digest separate from derived effect digest. If rights or schema generation advances between transform and admission, refuse or require review without submitting mismatched operations. The original receipt remains eligible under its own authorized lookup scope.

## Implementation acceptance R097-STORAGE-32

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate EXPIRED-GRANT-RECONNECT: qualify local provisional write near boundary, then let grant expire before reconnect without deleting existing buffered work. New authoritative admission must reauthorize exact scope or refuse; independently qualified original outcome may be resolved through proper current permission, not renewed authority from device's local timestamp. Still-pending group resources retained; rejected reconnect drains transport without implicitly committing or erasing local drafts.

## End-to-end schedule R099-T08-2

[Implementation schedule T08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t08) · [Step 1](../../../crates/samueldb-sync/src/change.contract.md#end-to-end-schedule-r099-t08-1) · [Step 3](../../../crates/samueldb-sync/src/reconciliation.contract.md#end-to-end-schedule-r099-t08-3). Documentary acceptance only; not executed.

T08 · Step 2 of 3. Evaluate scoped current spend window/clock continuity and exact prior lookup access before new admissions. If reboot removes continuity, no new spend; an older eligible original receipt lookup remains independent. In positive budget-qualified run G submits once; drop response after possible commit, keeping original pending state rather than converting unanswered to re-submittable work.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T08 freeze the device incarnation, approved validity window and clock witness. Compare same scoped request at valid and expired cut points. Independently prove no new effect after expiry while a separately authorized lookup may still resolve an existing outcome; pending state is not a receipt. Missing trusted time evidence cannot be resolved using process wall clock.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Before admitting a new offline effect, bind proposed group identity, explicit allowance and time/window evidence from its qualified owners along with current local scope. Separate scoped readback of original outcome from eligibility to produce more effects. Missing clock continuity, protected permit or correct receipt prevents progress without inventing a new group or certifying spend.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Verified compatible time and allowance with exact authorized identity may admit fresh original pending work. Expired or unprovable continuity refuses new effect; exact separately lawful lookup of an existing decision may remain available. Keep unresolved intents for original resolution and don't use process time, automatic rescoped retries or a duplicate group to repair unknown status.

## Master clause reconciliation R119 M19-044

[Pinned master clause M19-044](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1031-L1031) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m19-044). Reviewed-partial; design only, runtime NotRun.

Qualify local disconnected operation only for the named offline capability with exact scoped allowance and validity evidence. A lawful original outcome lookup does not grant a new offline write, and expired allowance or unavailable continuity leaves pending history protected. No automatic resumption or effectful replay based on process time after reconnect.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The separate OFF1 admission gate needs valid scoped spend/time evidence and retained original group lookup with explicit expiry/control. A timed-out or expired session must not admit fresh effects or clear pending history. Keep synchronization disabled when authorization/reconciliation proof is missing, without treating local embedded availability as OFF1 readiness.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use security and resource owners to qualify exact offline spend/time bounds and core identity to scope retained decision lookup through transaction. No direct platform clock or transport session may renew authority merely by reconnecting. Expired spend proof or unresolved original decision refuses fresh effects and leaves pending history for authorized reconciliation without granting new membership.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-OFFF11: Queue an explicitly admitted synthetic provisional change disconnected and reconnect after its exact admission expires. Retain the device-local staged entry and the authoritative store before/after. Expired authority does not authorize settlement, produce a global commit or erase local evidence. An in-window control must still pass current scope/policy and prove its disposition through the owner.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L33: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L33: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L10: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-07AC68B0E7B86BC79210-F7DBDA700C | 18 | requirement_group |
| REQ-07AC68B0E7B86BC79210-DBDCF8E3CB | 23 | requirement_group |
| TEST-07AC68B0E7B86BC79210-14F7D18269 | 28 | evidence_group |
| TEST-07AC68B0E7B86BC79210-25FC8B2EAD | 65 | evidence_group |
| TEST-07AC68B0E7B86BC79210-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input current qualified device enrollment and admitted offline policy, immutable provisional group and budget; output local provisional receipt with original identity only. Validate scope and persist complete local group under the named provisional profile before exposing it, with isolated staged cleanup on failure. An expired grant prevents further admission, but never turns the existing provisional group into server-authoritative CDC. | Review applicability and completeness |
| Required behaviour | L19–23, Behavior and invariants; L20: Validate dedupe, current permission and writer/fence; record once through authoritative layer, never infer external effects; existing IDs REQ-07AC68B0E7B86BC79210-F7DBDA700C, REQ-07AC68B0E7B86BC79210-DBDCF8E3CB | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: Use security and resource owners to qualify exact offline spend/time bounds and core identity to scope retained decision lookup through transaction. No direct platform clock or transport session may renew authority merely by reconnecting. Expired spend proof or unresolved original decision refuses fresh effects and leaves pending history for authorized reconciliation without granting new membership.; existing IDs TEST-07AC68B0E7B86BC79210-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: Verified compatible time and allowance with exact authorized identity may admit fresh original pending work. Expired or unprovable continuity refuses new effect; exact separately lawful lookup of an existing decision may remain available. Keep unresolved intents for original resolution and don't use process time, automatic rescoped retries or a duplicate group to repair unknown status. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R132; L106: R132-OFFF11: Queue an explicitly admitted synthetic provisional change disconnected and reconnect after its exact admission expires. Retain the device-local staged entry and the authoritative store before/after. Expired authority does not authorize settlement, produce a global commit or erase local evidence. An in-window control must still pass current scope/policy and prove its disposition through the owner.; existing IDs TEST-07AC68B0E7B86BC79210-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-07AC68B0E7B86BC79210-F7DBDA700C, REQ-07AC68B0E7B86BC79210-DBDCF8E3CB and existing verification identifiers TEST-07AC68B0E7B86BC79210-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified origin identity, source epoch and staged state to scoped provisional evidence or resolution.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [change.contract.md](change.contract.md) · [synchronizer.contract.md](synchronizer.contract.md).

### Normative behaviour and paired acceptance

**REQ-07AC68B0E7B86BC79210-R154-01.** Offline staging MUST refuse new admission after grant expiry or uncertain continuity.

**TEST-07AC68B0E7B86BC79210-R154-01 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R154-01).** NotRun — Trusted grant ends at 120; elapsed uncertainty reaches 120; no staged new spend.

**REQ-07AC68B0E7B86BC79210-R154-02.** Unknown outcome MUST retain original key and pending evidence for authorized resolution.

**TEST-07AC68B0E7B86BC79210-R154-02 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R154-02).** NotRun — Reply lost after admitted queue operation 9; replay same ID returns original disposition, changed digest conflicts.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Record local staging custody distinctly from destination confirmation. Reconnect requires fresh authorization, immutable historical payload, original identity and disposition lookup. Lease expiry stops new dispatch but retains staged records for authorized review/resolve; cannot imply remote deletion/erase when offline.

Readiness: targeted design refinement only. Exact protected local staging store, device registration and expiry policy remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-07AC68B0E7B86BC79210-R193-01.** Offline queue MUST preserve original provisional group through reconnect expiry or missing target receipt without automatically discarding or replaying under new identity.

**TEST-07AC68B0E7B86BC79210-R193-01 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R193-01).** Stage G then grant expires before upload, reconnect denied; retain authorized pending evidence and no target effect. Fresh permission permits resolving original G only.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact protected local staging store, device registration and expiry policy remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Pure local state transitions Provisional→Submitted→Unknown or verified complete terminal candidate; staged identity retained independent of destination and transfer progress.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-07AC68B0E7B86BC79210-R195-01.** Offline staging model MUST not clear provisional state on transport-only event.

**TEST-07AC68B0E7B86BC79210-R195-01 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R195-01).** OF0-01 Submitted then Unknown keeps group identity and overlay.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/offline.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-07AC68B0E7B86BC79210-R196-01.** Preserve exact approved role crates/samueldb-sync/src/offline.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-07AC68B0E7B86BC79210-R196-01 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/offline.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

OFF1-EXPIRY0 exact pure interval/spend transition follows selected P081 worksheet: scope/current identity and disclosure first, known replay unchanged, changed digest Conflict, prior Unknown hold. New candidate validates continuity/stale-spend markers and ordered signed half-open interval/anchor/elapsed bounds; checked lo+min,hi+max require upper strictly below expiry. Simultaneous ops+1/bytes/work checked against independent caps; any failure leaves old usage and pending unchanged. Separate matching synthetic atomic completion marker transitions exact candidate to fixture Known, ambiguous completion retains Unknown and prevents new spend. No real signatures, clock, durable or reconnect implementation.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [209-p081-offline-expiry-and-admission.md](../../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-07AC68B0E7B86BC79210-R197-01.** Offline expiry evaluator MUST reject expiry equality, arithmetic overflow and invalid continuity without spending or deleting original pending state.

**TEST-07AC68B0E7B86BC79210-R197-01 (NotRun; verifies REQ-07AC68B0E7B86BC79210-R197-01).** OE0-01/03/04 actual evaluator strict upper, checked cumulative limits and original-state preservation; all NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-07AC68B0E7B86BC79210-R235-01.** Transfer acknowledgement and lost response classify original provisional/submitted/unknown, never terminal alone. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-07AC68B0E7B86BC79210-R235-01 (NotRun in design; verifies REQ-07AC68B0E7B86BC79210-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.


## Revision 237 — Selected local implementation evidence

Actual separately selected fixed-size scalar owner evaluator and typed immutable candidate. Scope/authorization/disclosure before state inspection; original Known replay unchanged, divergent digest conflict, Unknown hold; checked closed time uncertainty within half-open validity; simultaneous all-or-none usage. Separate synthetic exact completion marker only, same original resolution and replay, matching scope and all usage. No actual signature/clock/commit/authority. Three actual integration tests and strict Clippy passed; prior settlement tests pass.
