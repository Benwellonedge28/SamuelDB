---
document_id: "SDB-DOC-FD2B0A7961B508C617F4"
title: "Rust contract: crates/samueldb-cdc/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/lib.contract.md"
implementation_path: "crates/samueldb-cdc/src/lib.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FD2B0A7961B508C617F4-813FFB0E44","REQ-FD2B0A7961B508C617F4-6D2BA34116","REQ-FD2B0A7961B508C617F4-R154-01","REQ-FD2B0A7961B508C617F4-R154-02","REQ-FD2B0A7961B508C617F4-R193-01","REQ-FD2B0A7961B508C617F4-R195-01","REQ-FD2B0A7961B508C617F4-R196-01"]
test_ids: ["TEST-FD2B0A7961B508C617F4-A2E94225D0","TEST-FD2B0A7961B508C617F4-55116AEEF9","TEST-FD2B0A7961B508C617F4-83E15902D6","TEST-FD2B0A7961B508C617F4-R154-01","TEST-FD2B0A7961B508C617F4-R154-02","TEST-FD2B0A7961B508C617F4-R193-01","TEST-FD2B0A7961B508C617F4-R195-01","TEST-FD2B0A7961B508C617F4-R196-01"]
referenced_requirement_ids: ["F34"]
prior_document_sha256: "edf876d7e45a4ce87b32c1c9d1bcb57452cf284bb9c8a6cfc403a6075e05ad85"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "31d798b68d397e6be31740c90925661802fb960afd3ea51c2e5af1ce129a01f8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-FD2B0A7961B508C617F4-813FFB0E44","REQ-FD2B0A7961B508C617F4-6D2BA34116"],"dependency":["TEST-FD2B0A7961B508C617F4-83E15902D6"],"verification":["TEST-FD2B0A7961B508C617F4-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-FD2B0A7961B508C617F4-R154-01","test":"TEST-FD2B0A7961B508C617F4-R154-01","status":"NotRun"},{"requirement":"REQ-FD2B0A7961B508C617F4-R154-02","test":"TEST-FD2B0A7961B508C617F4-R154-02","status":"NotRun"},{"requirement":"REQ-FD2B0A7961B508C617F4-R193-01","test":"TEST-FD2B0A7961B508C617F4-R193-01","status":"NotRun"},{"requirement":"REQ-FD2B0A7961B508C617F4-R195-01","test":"TEST-FD2B0A7961B508C617F4-R195-01","status":"NotRun"},{"requirement":"REQ-FD2B0A7961B508C617F4-R196-01","test":"TEST-FD2B0A7961B508C617F4-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact enabled module set, owner interface types and profile activation remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["C1-STRUCT0: D4 scoped; runtime NotRun","CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cdc/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cdc/src/lib.rs` · **Owner:** [cdc authority](../../../docs/implementation/crates/cdc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F34](../../../docs/implementation/features/F34.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the cdc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for cdc; bind declared sibling modules (change_feed, change_record, cursor, retention), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Expose scan, emitted record and acknowledged cursor as separate roles. A record reference or private scan frontier cannot construct an acknowledged checkpoint through the façade. After an empty scan segment the caller may see only explicitly qualified progress, not an invented delivery acknowledgment.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenChangeProjection accepts approved typed source, profile and frozen predicate/projection authority; output inert plan or scoped acquisition delegated to the owning feed. Keep live-only, same-incarnation resume, durable restart and snapshot-tail entry paths distinct. A verified same-incarnation cursor cannot enable durable C1 by conversion. No connector, WAL scan or subscriber launch from the façade on import.

## Paired interface R093 · P05

[Integration rule P05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p05) · [Counterpart](../../../crates/samueldb-cdc/src/change_feed.contract.md).

P05 consumer boundary for cdc/src/change_feed: expose Subscription, ScopedCursor, ChangeEnvelope and SnapshotFrontier through named, independently qualified capture and projection. A cursor is an authorization-bound resume request, not a durable delivery proof, and internal scan progress is not externally offered change. Close rejected subscriptions without leaking pins. Fixture authorized complete committed batch yields an eligible scoped envelope, while an abort-only or fully filtered interval does not fabricate visible delivery.

## Implementation acceptance R097-STORAGE-24

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CAPTURE-NOT-TRANSPORT: public Subscription/ChangeEnvelope/ScopedCursor can represent eligible captured effects and requested resume, not durable progress based on reading a projection or receiving transport grant. Verify current exact projection/scope before façade call returns in-scope change. Refuse expired authorization before output, releasing private candidate grants and retaining valid independent consumer checkpoint evidence.

## End-to-end schedule R101-T10-3

[Implementation schedule T10](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t10) · [Step 1](../../../crates/samueldb-cdc/src/change_record.contract.md#end-to-end-schedule-r101-t10-1) · [Step 2](../../../crates/samueldb-cdc/src/checkpoint_format.contract.md#end-to-end-schedule-r101-t10-2). Documentary acceptance only; not executed.

T10 · Step 3 of 3. Through the public façade, compare positive restart after the observed authorized checkpoint with the negative restored from mismatched proof. Positive may continue at the correct retained scoped position without duplicate logical effect; negative reports the defined refusal/resnapshot disposition, emits no unauthorized change, and releases only this attempt's resources. Direct storage reads or partially matched credentials are not fallback paths.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Use the T10 committed-event ledger to predict the first eligible logical change strictly after the last authorized retained checkpoint; exclude both acknowledged changes and the abort-only terminal. The CDC façade owner must record continuation position, delivered identities and attempt-only pin release in the mismatched-proof control. Duplicate events, unauthorized emission, or direct storage fallback block sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require the source and delivery owners' retained lineage, scoped checkpoint and acknowledged cursor proofs before coordinating resumed delivery. Validate all against one incarnation and requested subscription scope, then give the consumer only later eligible logical changes under credit. Missing/mismatched retention yields the specified refusal or resnapshot, not unscoped storage access.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A current authorized subscription with exact cursor, valid lease and retained prefix can re-enter the legal feed. An incompatible checkpoint or expired lease opens no new feed by inference and returns scoped refusal or documented resnapshot. Drop the attempted reader's temporary state, not old owners' pins; externally empty output does not prove a prior feed emitted nothing.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep the façade from equating a snapshot-tail bootstrap, a STREAM2 delivery checkpoint and an OFF1 group result. Select only the named previously qualified surface before allocating work; a favorable cursor parse returns neither subscription entitlement nor carry-over authorization to another profile. Forward owner refusal without reopening an unqualified provider.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

SNAPTAIL1 bootstrap and named STREAM2 resume each require exact qualified selection and their owner proof at the facade. If the inert or expired cursor can start a producer, or cross-profile transport progress can expose changes, withhold the affected feed independently of G1-V. Requalify with legal positive and exact mismatch controls.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep named CDC surfaces over approved transaction, WAL, security, stream and core/resource/error interfaces. No direct server, parser, concrete engine or provider dependency is needed to reach a qualified feed; the request must supply exact current projection/receipt evidence. Unavailable retention or authorization keeps resume disabled rather than default to raw log access.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Fixture a logical commit with ordered changes a and b plus an abort-only physical terminal; compare legitimate original-scope resume after verified ACK with a matching byte shape but mismatched projection. Expect no event for the abort and no resume/unauthorized emission for the mismatch. Retain exact logical/physical positions, response scope and separate attempt-only pin-release trace.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FD2B0A7961B508C617F4-813FFB0E44 | 12 | requirement_group |
| REQ-FD2B0A7961B508C617F4-6D2BA34116 | 17 | requirement_group |
| TEST-FD2B0A7961B508C617F4-A2E94225D0 | 22 | evidence_group |
| TEST-FD2B0A7961B508C617F4-55116AEEF9 | 55 | evidence_group |
| TEST-FD2B0A7961B508C617F4-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenChangeProjection accepts approved typed source, profile and frozen predicate/projection authority; output inert plan or scoped acquisition delegated to the owning feed. Keep live-only, same-incarnation resume, durable restart and snapshot-tail entry paths distinct. A verified same-incarnation cursor cannot enable durable C1 by conversion. No connector, WAL scan or subscriber launch from the façade on import. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for cdc; bind declared sibling modules (change_feed, change_record, cursor, retention), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-FD2B0A7961B508C617F4-813FFB0E44, REQ-FD2B0A7961B508C617F4-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Keep named CDC surfaces over approved transaction, WAL, security, stream and core/resource/error interfaces. No direct server, parser, concrete engine or provider dependency is needed to reach a qualified feed; the request must supply exact current projection/receipt evidence. Unavailable retention or authorization keeps resume disabled rather than default to raw log access.; existing IDs TEST-FD2B0A7961B508C617F4-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A current authorized subscription with exact cursor, valid lease and retained prefix can re-enter the legal feed. An incompatible checkpoint or expired lease opens no new feed by inference and returns scoped refusal or documented resnapshot. Drop the attempted reader's temporary state, not old owners' pins; externally empty output does not prove a prior feed emitted nothing. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Fixture a logical commit with ordered changes a and b plus an abort-only physical terminal; compare legitimate original-scope resume after verified ACK with a matching byte shape but mismatched projection. Expect no event for the abort and no resume/unauthorized emission for the mismatch. Retain exact logical/physical positions, response scope and separate attempt-only pin-release trace.; existing IDs TEST-FD2B0A7961B508C617F4-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FD2B0A7961B508C617F4-813FFB0E44, REQ-FD2B0A7961B508C617F4-6D2BA34116 and existing verification identifiers TEST-FD2B0A7961B508C617F4-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Public admitted subscription and scoped committed-change facade; no imperative provider activation on import.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [change_feed.contract.md](change_feed.contract.md) · [cursor.contract.md](cursor.contract.md) · [retention.contract.md](retention.contract.md).

### Normative behaviour and paired acceptance

**REQ-FD2B0A7961B508C617F4-R154-01.** CDC facade MUST keep private retention and cursor minting administrative paths out of public subscription bypasses.

**TEST-FD2B0A7961B508C617F4-R154-01 (NotRun; verifies REQ-FD2B0A7961B508C617F4-R154-01).** NotRun: Probe exposed change feed for ability to synthesize unreviewed retained frontier; no public method bypass.

**REQ-FD2B0A7961B508C617F4-R154-02.** CDC facade MUST expose Unsupported for unavailable source history rather than route to unqualified latest mode.

**TEST-FD2B0A7961B508C617F4-R154-02 (NotRun; verifies REQ-FD2B0A7961B508C617F4-R154-02).** NotRun: Opening stale scoped subscription with missing retained suffix returns resnapshot/refusal, not fresh NOW subscription.

### Applicability and remaining decisions

CDC owns projection and cursor logic, not WAL write or transport delivery.

**Open before D4:** Public surface and supported profile compilation remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose logical projected batch, scoped delivery and progress result families distinctly; separate bootstrap, STREAM1 volatile and STREAM2 durable entry points/configuration selectors rather than overloading absent cursor as NOW. Keep C1 decoding internal and prohibit direct use of decoded record as session or pin token.

Readiness: targeted design refinement only. Exact enabled module set, owner interface types and profile activation remain open. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-FD2B0A7961B508C617F4-R193-01.** CDC facade MUST require explicit profile/stage selector and preserve durable versus volatile result distinction.

**TEST-FD2B0A7961B508C617F4-R193-01 (NotRun; verifies REQ-FD2B0A7961B508C617F4-R193-01).** Pass an old STREAM1 volatile ACK to STREAM2 reopening routine and independently ask for a bootstrap with missing tail reservation. Both fail without provider reset, new subscription identity or direct C1 publication.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact enabled module set, owner interface types and profile activation remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose only exact fixed-array C1Structural inspection/fixture encoding via proposed cell. Do not expose constructors for checkpoint, resume, cursor, retention or source authorization. Outputs inert fixed fields, not active subscription.

Scoped only to C1-STRUCT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Expose inert CDC projection/count/ordinal and frontier/pin/slot-reference checks separately from runtime CDC, cursor, WAL or checkpoint authority.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-FD2B0A7961B508C617F4-R195-01.** CDC fixture facade MUST expose no progress or mutation capability from a decoded record. Additionally: CDC pure facet MUST not emit live batch or advance real durable progress.

**TEST-FD2B0A7961B508C617F4-R195-01 (NotRun; verifies REQ-FD2B0A7961B508C617F4-R195-01).** C1S-01,03 valid bytes yield structural view only; attempt making ActiveCheckpoint from it is unavailable. Additionally: CF0-01/05 fixture output cannot be used as live subscriber or cursor.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): C1-STRUCT0; CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-FD2B0A7961B508C617F4-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-FD2B0A7961B508C617F4-R196-01 (NotRun; verifies REQ-FD2B0A7961B508C617F4-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/lib.contract.md membership and scope C1-STRUCT0; CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-FD2B0A7961B508C617F4-R234-CDC-01.** Separate default-off cdc-frontier0-reference and c1-struct0-reference; exact registered source graph, Resource/Error g1-v only, combined selector refused. Pure fixed inert candidate output no live subscriber, durable progress or authorization. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-FD2B0A7961B508C617F4-R234-CDC-01 (NotRun in design; verifies REQ-FD2B0A7961B508C617F4-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
