---
document_id: "SDB-DOC-3CD14033DDB83BCB7B1C"
title: "Rust contract: crates/samueldb-cdc/src/cursor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/cursor.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/cursor.contract.md"
implementation_path: "crates/samueldb-cdc/src/cursor.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3CD14033DDB83BCB7B1C-813FFB0E44","REQ-3CD14033DDB83BCB7B1C-6D2BA34116","REQ-3CD14033DDB83BCB7B1C-R154-01","REQ-3CD14033DDB83BCB7B1C-R154-02","REQ-3CD14033DDB83BCB7B1C-R165-01","REQ-3CD14033DDB83BCB7B1C-R193-01","REQ-3CD14033DDB83BCB7B1C-R195-01","REQ-3CD14033DDB83BCB7B1C-R196-01"]
test_ids: ["TEST-3CD14033DDB83BCB7B1C-A2E94225D0","TEST-3CD14033DDB83BCB7B1C-53324E2052","TEST-3CD14033DDB83BCB7B1C-5A1D7819C5","TEST-3CD14033DDB83BCB7B1C-R154-01","TEST-3CD14033DDB83BCB7B1C-R154-02","TEST-3CD14033DDB83BCB7B1C-R165-01","TEST-3CD14033DDB83BCB7B1C-R193-01","TEST-3CD14033DDB83BCB7B1C-R195-01","TEST-3CD14033DDB83BCB7B1C-R196-01"]
referenced_requirement_ids: ["F07","F34"]
prior_document_sha256: "fa2e8be6aab1351ee49e234aa6c6a0220ec71ed4a1c4493c145232bf83a88496"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b69d3d45074035e5864dc01c99641dcc0d71f92720879fdf632b6ba86c455ce7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3CD14033DDB83BCB7B1C-813FFB0E44","REQ-3CD14033DDB83BCB7B1C-6D2BA34116"],"dependency":["TEST-3CD14033DDB83BCB7B1C-5A1D7819C5"],"verification":["TEST-3CD14033DDB83BCB7B1C-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-3CD14033DDB83BCB7B1C-R154-01","test":"TEST-3CD14033DDB83BCB7B1C-R154-01","status":"NotRun"},{"requirement":"REQ-3CD14033DDB83BCB7B1C-R154-02","test":"TEST-3CD14033DDB83BCB7B1C-R154-02","status":"NotRun"},{"requirement":"REQ-3CD14033DDB83BCB7B1C-R165-01","test":"TEST-3CD14033DDB83BCB7B1C-R165-01","status":"NotRun"},{"requirement":"REQ-3CD14033DDB83BCB7B1C-R193-01","test":"TEST-3CD14033DDB83BCB7B1C-R193-01","status":"NotRun"},{"requirement":"REQ-3CD14033DDB83BCB7B1C-R195-01","test":"TEST-3CD14033DDB83BCB7B1C-R195-01","status":"NotRun"},{"requirement":"REQ-3CD14033DDB83BCB7B1C-R196-01","test":"TEST-3CD14033DDB83BCB7B1C-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Precise abstract cursor port and profile-specific authenticated receipt representation remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cdc/src/cursor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cdc/src/cursor.rs` · **Owner:** [cdc authority](../../../docs/implementation/crates/cdc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F34](../../../docs/implementation/features/F34.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated scoped cursor, delivered frontier and ACK request → accepted monotone resume state or explicit resnapshot.

This file operates inside the cdc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind stream, tenant, writer incarnation, projection digest, policy epoch and lease; refuse ACK beyond observed delivery and allow replay of unacknowledged data.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidAck, ScopeDenied or ResnapshotRequired never advances a cursor across a gap or another scope.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** ACK frontier 12 after delivering 11, expire lease, then try same token with another tenant; each refuses without dropping observable authorized change 11.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Private progress through filtered stream history (R071)

A private cursor may move through a bounded contiguous verified-empty span, keyed to reader incarnation, pinned semantics, retained source lineage and preceding scan boundary. Movement is never a visible cursor/receipt and cannot pass an unacknowledged visible batch. On restart discard it and rescan from durable visible ACK or return Gap if exact coverage is no longer verifiable.

## Scoped offline and CDC continuity (R079)

Resolve source incarnation and projection semantics before comparing offsets. Equal numeric offset under changed source is incomparable unless a separately qualified exact continuity proof authorizes it.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input scoped saved cursor plus registered projection, current authorization and retained source lineage; output exact qualified successor or rebootstrap/refusal. Compare cursor kind and generation before pinning required suffix; if that range is no longer retainable, release partial acquisitions and refuse rather than skip to latest. A valid token from the old projection does not resume a broader projection even on the same source.

## Paired interface R090 · F07

[Integration rule F07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f07) · [Counterpart](../../../crates/samueldb-stream/src/publisher.contract.md).

F07 consumer of stream/src/publisher: verify stream definition, lease and already eligible delivered identity before accepting ACK or advancing in-memory resume evidence. A duplicate matching ACK returns current result without a new advancement; B or an old-generation receipt cannot advance cursor. Durable checkpoint uses independently qualified C1 and is not implied by live cursor state.

## Implementation acceptance R097-STORAGE-23

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SOURCE-RESUME-RACE: issue an authorized cursor at cutoff, close prior counted lease, and let retention advance just before new pin admission. Reacquisition must fail with the named resnapshot/rebootstrap result when original range not retainable rather than jumping to later frontier. Same cursor with still-retained exact cutoff can resume under qualified scope. Failed attempt closes partially acquired dependencies and starts no new consumer effects.

## End-to-end schedule R100-T04-2

[Implementation schedule T04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t04) · [Step 1](../../../crates/samueldb-cdc/src/change_feed.contract.md#end-to-end-schedule-r100-t04-1) · [Step 3](../../../crates/samueldb-cdc/src/retention.contract.md#end-to-end-schedule-r100-t04-3). Documentary acceptance only; not executed.

T04 · Step 2 of 3. Compare an ACK for c13 to the actual delivered frontier in the exact stream/projection/epoch. Before the suppressed delivery it cannot advance resume; after observed delivery it can advance once. A transport attempt alone cannot count as delivery. An already acknowledged position never moves backward.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Trace R100-T04 c13 through offered, delivered and acknowledged positions for the exact stream/projection/epoch. A wire callback or stale projection ACK cannot advance the cursor; demonstrate independently with reopen from the prior position while retained and authorized. Verify positive advance once with exact application evidence rather than using the submitted ACK as its own oracle.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Bind authenticated scope, delivery evidence, lease and exact cursor identity before evaluating ACK or resume. Validate monotonicity and reject acknowledgment beyond observed authorized delivery; transfer only an accepted position to the checkpoint owner. A send attempt or a token from another projection cannot supplement missing evidence or allow implicit resnapshot with new privileges.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An authenticated matching unexpired cursor and observed delivered position may accept its exact monotone ACK. A credit, transport attempt or mismatched projection cannot advance, and invalid continuity requires the documented explicit disposition rather than a backfilled position. On refusal close only new attempt resources while preserving the exact owner checkpoint; retry uses current authorization and available retained history.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Only qualified documented resume shapes can resolve a cursor, including exact original projection, session/principal scope, admitted position and current disclosure rights. Receipt of a structurally valid cursor from another scope does not authorize probing its existence. A refused authority check may not advance state or retire another subscription’s retention.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

In a qualified scoped feed, prove an observed eligible ACK cannot exceed actual authorized delivery position and does not mix projection, tenant or lease. Partial network evidence is no resume admission. Without independent pre/post cursor state observations during loss and reauthorization, keep that exact feed resume path unqualified, not a guessed next cursor.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use allowed security/core/resource and stream evidence plus authoritative retained progress via existing CDC paths. Do not bring SDK/client or provider dependencies into cursor parsing to decide access or reopen service. A valid byte shape alone cannot advance; unavailable authorization or mismatched profile yields scoped refusal without changing durable position.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Issue a valid shaped CDC acknowledgement token for projection P at scope S and pass it into a request for projection Q with same byte extent/version. Only the same-scope authorized continuation with retained evidence may use its position. Record token/profile/projection matching, zero provider-open or position changes for the mismatch, and independent retention proof for the positive path.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | L63: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3CD14033DDB83BCB7B1C-813FFB0E44 | 12 | requirement_group |
| REQ-3CD14033DDB83BCB7B1C-6D2BA34116 | 17 | requirement_group |
| TEST-3CD14033DDB83BCB7B1C-A2E94225D0 | 22 | evidence_group |
| TEST-3CD14033DDB83BCB7B1C-53324E2052 | 59 | evidence_group |
| TEST-3CD14033DDB83BCB7B1C-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input scoped saved cursor plus registered projection, current authorization and retained source lineage; output exact qualified successor or rebootstrap/refusal. Compare cursor kind and generation before pinning required suffix; if that range is no longer retainable, release partial acquisitions and refuse rather than skip to latest. A valid token from the old projection does not resume a broader projection even on the same source. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind stream, tenant, writer incarnation, projection digest, policy epoch and lease; refuse ACK beyond observed delivery and allow replay of unacknowledged data.; existing IDs REQ-3CD14033DDB83BCB7B1C-813FFB0E44, REQ-3CD14033DDB83BCB7B1C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Use allowed security/core/resource and stream evidence plus authoritative retained progress via existing CDC paths. Do not bring SDK/client or provider dependencies into cursor parsing to decide access or reopen service. A valid byte shape alone cannot advance; unavailable authorization or mismatched profile yields scoped refusal without changing durable position.; existing IDs TEST-3CD14033DDB83BCB7B1C-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: An authenticated matching unexpired cursor and observed delivered position may accept its exact monotone ACK. A credit, transport attempt or mismatched projection cannot advance, and invalid continuity requires the documented explicit disposition rather than a backfilled position. On refusal close only new attempt resources while preserving the exact owner checkpoint; retry uses current authorization and available retained history. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Issue a valid shaped CDC acknowledgement token for projection P at scope S and pass it into a request for projection Q with same byte extent/version. Only the same-scope authorized continuation with retained evidence may use its position. Record token/profile/projection matching, zero provider-open or position changes for the mismatch, and independent retention proof for the positive path.; existing IDs TEST-3CD14033DDB83BCB7B1C-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3CD14033DDB83BCB7B1C-813FFB0E44, REQ-3CD14033DDB83BCB7B1C-6D2BA34116 and existing verification identifiers TEST-3CD14033DDB83BCB7B1C-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authenticated scoped cursor, exact observed delivery frontier and ACK -> monotone resume state or refusal/resnapshot.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [change_feed.contract.md](change_feed.contract.md) · [checkpoint_format.contract.md](checkpoint_format.contract.md) · [retention.contract.md](retention.contract.md).

### Normative behaviour and paired acceptance

**REQ-3CD14033DDB83BCB7B1C-R154-01.** Cursor MUST reject ACK crossing an unobserved visible batch or different scope even if numeric coordinate is monotone.

**TEST-3CD14033DDB83BCB7B1C-R154-01 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R154-01).** NotRun: Try ACK 15 after delivery through 13 with unobserved visible 14; refuse progress and retain original resume point.

**REQ-3CD14033DDB83BCB7B1C-R154-02.** Cursor MUST preserve replay eligibility of unacknowledged delivered record across connection loss under compatible renewed scope.

**TEST-3CD14033DDB83BCB7B1C-R154-02 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R154-02).** NotRun: Drop transport after delivery coordinate 9 and no ACK; reopen compatible cursor and verify same record identity at 9 eligible.

### Applicability and remaining decisions

Cursor acknowledgment does not prove transaction commit, external use or unrestricted retention.

**Open before D4:** Actual cursor sealing, ownership and replay oracle remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [change_feed.contract.md](change_feed.contract.md) · [durable_checkpoint.contract.md](durable_checkpoint.contract.md).

**REQ-3CD14033DDB83BCB7B1C-R165-01.** MUST identify the same scoped feed incarnation and prove the contiguous delivered eligible prefix before advancing checkpoint intent; do not infer eligibility from numeric gaps containing hidden items or across an unknown lease transition. The public refusal must not identify hidden records.

**TEST-3CD14033DDB83BCB7B1C-R165-01 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R165-01).** NotRun: Deliver eligible A, withhold eligible B, then deliver eligible C at a higher internal position. ACK C must not advance past B; a hidden tenant record between A and B must not appear in the response or diagnostics.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep private eligible-prefix scan state separate from delivered stable BatchID and public durable checkpoint. Repeated delivery of the same fully authorized batch can replace ephemeral lease receipt, but a stale receipt does not become a new cursor grant; current receipt must prove exact batch plus unchanged eligible prefix. Do not encode hidden scan positions in public denial.

Readiness: targeted design refinement only. Precise abstract cursor port and profile-specific authenticated receipt representation remain open. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-3CD14033DDB83BCB7B1C-R193-01.** Cursor acknowledgment MUST require the current lease receipt bound to the outstanding stable batch and verified eligible prefix.

**TEST-3CD14033DDB83BCB7B1C-R193-01 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R193-01).** Resume same stable batch B with lease L2 after L1 ended; submit valid old L1 receipt and then L2 receipt. Only L2 may reach the checkpoint owner; no skipped extent or leaked positions.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Precise abstract cursor port and profile-specific authenticated receipt representation remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Advance private covered scan separately from public ACK; exact whole batch current receipt and independently continuous span needed, old lease/gap no advance.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-3CD14033DDB83BCB7B1C-R195-01.** Cursor fixture MUST not publish progress from filtered-only scan or uncovered positions.

**TEST-3CD14033DDB83BCB7B1C-R195-01 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R195-01).** CF0-03 private42 and visible43 leave ACK40 until matching current receipt+coverage.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/cursor.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3CD14033DDB83BCB7B1C-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/cursor.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3CD14033DDB83BCB7B1C-R196-01 (NotRun; verifies REQ-3CD14033DDB83BCB7B1C-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/cursor.contract.md membership and scope CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-3CD14033DDB83BCB7B1C-R234-CDC-01.** Separate private scan from acknowledged candidate, exact current scoped lease, predecessor and affirmative continuous committed span required; matching complete current receipt only advances acknowledged value, repeated exact original receipt existing, no numeric inference, actual ACK/provider held. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-3CD14033DDB83BCB7B1C-R234-CDC-01 (NotRun in design; verifies REQ-3CD14033DDB83BCB7B1C-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
