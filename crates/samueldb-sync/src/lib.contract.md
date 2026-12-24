---
document_id: "SDB-DOC-9349C98D6381B9AB662E"
title: "Rust contract: crates/samueldb-sync/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/lib.contract.md"
implementation_path: "crates/samueldb-sync/src/lib.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9349C98D6381B9AB662E-813FFB0E44","REQ-9349C98D6381B9AB662E-6D2BA34116","REQ-9349C98D6381B9AB662E-R154-01","REQ-9349C98D6381B9AB662E-R154-02","REQ-9349C98D6381B9AB662E-R193-01","REQ-9349C98D6381B9AB662E-R195-01","REQ-9349C98D6381B9AB662E-R196-01","REQ-9349C98D6381B9AB662E-R196-02","REQ-9349C98D6381B9AB662E-R197-01"]
test_ids: ["TEST-9349C98D6381B9AB662E-A2E94225D0","TEST-9349C98D6381B9AB662E-55116AEEF9","TEST-9349C98D6381B9AB662E-83E15902D6","TEST-9349C98D6381B9AB662E-R154-01","TEST-9349C98D6381B9AB662E-R154-02","TEST-9349C98D6381B9AB662E-R193-01","TEST-9349C98D6381B9AB662E-R195-01","TEST-9349C98D6381B9AB662E-R196-01","TEST-9349C98D6381B9AB662E-R196-02","TEST-9349C98D6381B9AB662E-R197-01"]
referenced_requirement_ids: ["F35"]
prior_document_sha256: "fe679522ed9b34ed23bd4228bc6dd97d91d2efef61b8e836227022d90c6fcbf3"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "247d7fad1d9d99a3eb51624be0a98a1d62d8209c568d601399859bd7a40c0ece"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-9349C98D6381B9AB662E-813FFB0E44","REQ-9349C98D6381B9AB662E-6D2BA34116"],"dependency":["TEST-9349C98D6381B9AB662E-83E15902D6"],"verification":["TEST-9349C98D6381B9AB662E-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-9349C98D6381B9AB662E-R154-01","test":"TEST-9349C98D6381B9AB662E-R154-01","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R154-02","test":"TEST-9349C98D6381B9AB662E-R154-02","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R193-01","test":"TEST-9349C98D6381B9AB662E-R193-01","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R195-01","test":"TEST-9349C98D6381B9AB662E-R195-01","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R196-01","test":"TEST-9349C98D6381B9AB662E-R196-01","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R196-02","test":"TEST-9349C98D6381B9AB662E-R196-02","status":"NotRun"},{"requirement":"REQ-9349C98D6381B9AB662E-R197-01","test":"TEST-9349C98D6381B9AB662E-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact public profile selector, module graph and durable offline operation interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission."}
---

# Rust contract: crates/samueldb-sync/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/lib.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for sync; bind declared sibling modules (change, checkpoint, conflict, offline, reconciliation, schema_sync, synchronizer), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Keep staged local effect, offered batch, remote disposition and independently obtained acknowledgement evidence distinct. Public import of a checkpoint representation is structural only; it cannot promote local pending work to settled. Reconnecting with the wrong remote incarnation must use owner policy rather than reinterpreting old checkpoints.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenOfflineSurface accepts explicit supported reconnect/inspection/application mode. Expose current authorization, original receipt lookup and new effect submission as separate operations, never auto-resubmit because lookup returned incomplete. An enabled local status interface does not provide a network writer. No implicit transport, filesystem or device grant is acquired at import.

## Paired interface R093 · P07

[Integration rule P07](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p07) · [Counterpart](../../../crates/samueldb-sync/src/reconciliation.contract.md).

P07 consumer boundary for sync/src/reconciliation: expose DeviceIncarnation, OfflineOperation, Conflict and Disposition with provisional and authoritative outcomes represented distinctly. Reauthorize exact current device/group scope before accepting proof or allowing retries; revoked or mismatched proof retains original resolution identity rather than moving edits to a new operation. Unwind refused staging credits safely. Fixture original complete qualified group can settle once, but local completion or singular member receipt does not become authoritative settlement or CDC.

## Implementation acceptance R097-STORAGE-31

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PROVISIONAL-NOT-AUTHORITY: expose OfflineOperation and provisional local disposition, then intentionally invoke qualified terminal lookup using only the local receipt. Refuse transition without authoritative proof; original group remains provisional and visible only as such. Positive settlement with verified group identity and authority yields scoped terminal disposition. Drain local staged borrowers on cancel without rewriting status as accepted.

## End-to-end schedule R102-T06-3

[Implementation schedule T06](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t06) · [Step 1](../../../crates/samueldb-stream/src/lib.contract.md#end-to-end-schedule-r102-t06-1) · [Step 2](../../../crates/samueldb-stream/src/stream.contract.md#end-to-end-schedule-r102-t06-2). Documentary acceptance only; not executed.

T06 · Step 3 of 3. Offer the transport progress to the sync façade as if it were a known terminal OFF1 decision; refuse that substitute and keep pending actions intact. The positive control supplies the separately verified scoped full group receipt before clearing provisional state. Expire old per-session grants without deleting the authoritative decision or another session's pending records.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T06 present the same group first using ordinary stream progress and then using an independently validated exact full OFF1 group receipt. Verify pending rows and watermark directly in the owning state. Negative changes neither; positive may retire exactly the covered group once. A lone delivery position or partial member ACK is not a substitute.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use the qualified offline interface and current exact scope to distinguish provisional work, authoritative decision and known complete original-group resolution. Route an allowed operation to the proper owner, exposing only scoped facts. Generic stream ACKs and even readable committed rows cannot clear local pending effects without exact authorized original group receipt evidence.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An exact authorized original-group terminal receipt can establish resolution in the scoped offline façade. A generic ACK, readable committed row or interrupted lookup cannot retire local pending intent. Close only this attempt's stream/holds and preserve original identifiers on cancellation; reconcile with the authoritative decision owner and replay only under the qualified original identity instead of opening a replacement operation.

## Master clause reconciliation R119 M18-008

[Pinned master clause M18-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L963-L963) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-008). Reviewed-partial; design only, runtime NotRun.

Edge-connected deployment requires its named offline/synchronization profile rather than simply loss of network. Preserve differences between a permitted local staged action and verified authoritative original outcome; an offline device does not acquire a new central authority. An unsupported or unproven session closes without converting pending actions to committed decisions.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

OFF1 requires owning proof of exact full group terminal outcomes before retiring provisional state. A normal stream ACK or partial member receipt must not clear the operation even if its wire shape is familiar. Keep optional sync disabled or pending until exact named transport, current policy and original group resolution agree; G1-V does not supply that authority.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

The sync façade coordinates authorized original-group decisions through allowed transaction/catalog/security/CDC/core/resource/error seams. Do not import stream or protocol as a parallel settlement owner, or add raw storage to clear local pending intent. Without whole original proof and current scope, retain unresolved state rather than reopening a route, removing provisional history or fabricating a terminal receipt.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

For an original OFF1 group of two pending members, compare transport ACK, one matching member's visible row and a matching complete authoritative group receipt. Only the last may retire the whole original pending group. Capture before/after local pending identities and verified terminal owner evidence, with ACK/row observations separate from the count of authorized retirements.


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
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L83: literal candidate | Review context |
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
| REQ-9349C98D6381B9AB662E-813FFB0E44 | 12 | requirement_group |
| REQ-9349C98D6381B9AB662E-6D2BA34116 | 17 | requirement_group |
| TEST-9349C98D6381B9AB662E-A2E94225D0 | 22 | evidence_group |
| TEST-9349C98D6381B9AB662E-55116AEEF9 | 55 | evidence_group |
| TEST-9349C98D6381B9AB662E-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenOfflineSurface accepts explicit supported reconnect/inspection/application mode. Expose current authorization, original receipt lookup and new effect submission as separate operations, never auto-resubmit because lookup returned incomplete. An enabled local status interface does not provide a network writer. No implicit transport, filesystem or device grant is acquired at import. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for sync; bind declared sibling modules (change, checkpoint, conflict, offline, reconciliation, schema_sync, synchronizer), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-9349C98D6381B9AB662E-813FFB0E44, REQ-9349C98D6381B9AB662E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: The sync façade coordinates authorized original-group decisions through allowed transaction/catalog/security/CDC/core/resource/error seams. Do not import stream or protocol as a parallel settlement owner, or add raw storage to clear local pending intent. Without whole original proof and current scope, retain unresolved state rather than reopening a route, removing provisional history or fabricating a terminal receipt.; existing IDs TEST-9349C98D6381B9AB662E-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An exact authorized original-group terminal receipt can establish resolution in the scoped offline façade. A generic ACK, readable committed row or interrupted lookup cannot retire local pending intent. Close only this attempt's stream/holds and preserve original identifiers on cancellation; reconcile with the authoritative decision owner and replay only under the qualified original identity instead of opening a replacement operation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: For an original OFF1 group of two pending members, compare transport ACK, one matching member's visible row and a matching complete authoritative group receipt. Only the last may retire the whole original pending group. Capture before/after local pending identities and verified terminal owner evidence, with ACK/row observations separate from the count of authorized retirements.; existing IDs TEST-9349C98D6381B9AB662E-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-9349C98D6381B9AB662E-813FFB0E44, REQ-9349C98D6381B9AB662E-6D2BA34116 and existing verification identifiers TEST-9349C98D6381B9AB662E-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Side-effect-free sync façade gated by authorized session and candidate profile.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [synchronizer.contract.md](synchronizer.contract.md) · [offline.contract.md](offline.contract.md).

### Normative behaviour and paired acceptance

**REQ-9349C98D6381B9AB662E-R154-01.** Import MUST NOT schedule reconnect, spend grants or create remote effects.

**TEST-9349C98D6381B9AB662E-R154-01 (NotRun; verifies REQ-9349C98D6381B9AB662E-R154-01).** NotRun — Import OfflineOperation in offline test with no session; no network or local spend.

**REQ-9349C98D6381B9AB662E-R154-02.** Façade MUST distinguish provisional acceptance and authoritative recorded disposition.

**TEST-9349C98D6381B9AB662E-R154-02 (NotRun; verifies REQ-9349C98D6381B9AB662E-R154-02).** NotRun — Local queue returns staged receipt; caller cannot obtain committed destination receipt from it.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose separate provisional envelope, submission progress and authoritative destination disposition, not one succeeded boolean. Request explicit approved offline merge/group profile before acquiring sync owner; transport/queue receipts cannot be converted into destination mutation receipt.

Readiness: targeted design refinement only. Exact public profile selector, module graph and durable offline operation interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-9349C98D6381B9AB662E-R193-01.** Sync façade MUST keep unavailable profile or unresolved prior outcome from silently selecting a broader conflict or settlement mode.

**TEST-9349C98D6381B9AB662E-R193-01 (NotRun; verifies REQ-9349C98D6381B9AB662E-R193-01).** Ask for financial merge using available nonfinancial set selector and present local staged receipt; refuse with no target call or committed outcome.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact public profile selector, module graph and durable offline operation interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose pure offline fixture identity, group settlement and set union cardinality/ordinal; no actual queue, destination or mutation owner.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-9349C98D6381B9AB662E-R195-01.** OFF1 fixture facade MUST distinguish provisional, transport and candidate authoritative disposition.

**TEST-9349C98D6381B9AB662E-R195-01 (NotRun; verifies REQ-9349C98D6381B9AB662E-R195-01).** OF0-01 upload alone never confirms destination commit.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9349C98D6381B9AB662E-R196-01.** Preserve exact approved role crates/samueldb-sync/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-9349C98D6381B9AB662E-R196-01 (NotRun; verifies REQ-9349C98D6381B9AB662E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/lib.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. off1-settle0-reference -> tests/fault/offline_reconnect_disposition.rs (relative ../../../tests/fault/offline_reconnect_disposition.rs); off1-settle0-reference -> tests/integration/offline_scope_and_merge.rs (relative ../../../tests/integration/offline_scope_and_merge.rs).

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [offline_reconnect_disposition.contract.md](../../../tests/fault/offline_reconnect_disposition.contract.md) · [offline_scope_and_merge.contract.md](../../../tests/integration/offline_scope_and_merge.contract.md).

**REQ-9349C98D6381B9AB662E-R196-02.** crates/samueldb-sync/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-9349C98D6381B9AB662E-R196-02 (NotRun; verifies REQ-9349C98D6381B9AB662E-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/fault/offline_reconnect_disposition.contract.md, tests/integration/offline_scope_and_merge.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Separate off1-expiry0-reference default-off selector on existing samueldb-sync library; selects only lib.rs and offline.rs, zero direct normal/dev/build/external/proc-macro dependencies. Fixed-size scalar fixture model, no host provider, crypto, durable store or unbounded list. Exact integration test target offline_grant_expiry at ../../tests/fault/offline_grant_expiry.rs relative to crates/samueldb-sync, required off1-expiry0-reference; no other test targets or auto-discovery, actual selected role count three. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
Expose only exact fixed-value expiry/spend fixture evaluator, no live enrollment, credential proof, local transaction, destination call, or real stored charge. Public reference selector not operational admission.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [209-p081-offline-expiry-and-admission.md](../../../docs/implementation/209-p081-offline-expiry-and-admission.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [offline.contract.md](offline.contract.md).

**REQ-9349C98D6381B9AB662E-R197-01.** Sync expiry fixture facade MUST not expose actual authoring or destination authority from candidate arithmetic.

**TEST-9349C98D6381B9AB662E-R197-01 (NotRun; verifies REQ-9349C98D6381B9AB662E-R197-01).** OE0-01 valid window candidate yields only fixture state, no real write/grant. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-9349C98D6381B9AB662E-R235-01.** Default-off exact OFF1-SETTLE0 facade and registered private tests, no actual sync destination. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-9349C98D6381B9AB662E-R235-01 (NotRun in design; verifies REQ-9349C98D6381B9AB662E-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.


## Revision 237 — Selected local implementation evidence

Select offline.rs for independent fixed-size OFF1-EXPIRY0 only; preserve original settle scope and reject union. Actual native selected tests/strict Clippy and prior settlement regression pass. No real signed grant or antirollback operation.
