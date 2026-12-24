---
document_id: "SDB-DOC-3071422547DD313B0CAC"
title: "Rust contract: crates/samueldb-cdc/src/retention.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/retention.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/retention.contract.md"
implementation_path: "crates/samueldb-cdc/src/retention.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3071422547DD313B0CAC-9E73E878F3","REQ-3071422547DD313B0CAC-53D0C7ED15","REQ-3071422547DD313B0CAC-R154-01","REQ-3071422547DD313B0CAC-R154-02","REQ-3071422547DD313B0CAC-R193-01","REQ-3071422547DD313B0CAC-R195-01","REQ-3071422547DD313B0CAC-R196-01"]
test_ids: ["TEST-3071422547DD313B0CAC-2B1D6194EB","TEST-3071422547DD313B0CAC-045C4D0ACB","TEST-3071422547DD313B0CAC-65BCA1FC25","TEST-3071422547DD313B0CAC-R154-01","TEST-3071422547DD313B0CAC-R154-02","TEST-3071422547DD313B0CAC-R193-01","TEST-3071422547DD313B0CAC-R195-01","TEST-3071422547DD313B0CAC-R196-01"]
referenced_requirement_ids: ["F34"]
prior_document_sha256: "b8b4245a482c508e9430f0484e9848a9c83125e269d5bea9748ebfe5621525e3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "73694d66af3088a26b0d6165448e02ca78ca859f32d7075f49213f193671d66e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3071422547DD313B0CAC-9E73E878F3","REQ-3071422547DD313B0CAC-53D0C7ED15"],"dependency":["TEST-3071422547DD313B0CAC-65BCA1FC25"],"verification":["TEST-3071422547DD313B0CAC-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-3071422547DD313B0CAC-R154-01","test":"TEST-3071422547DD313B0CAC-R154-01","status":"NotRun"},{"requirement":"REQ-3071422547DD313B0CAC-R154-02","test":"TEST-3071422547DD313B0CAC-R154-02","status":"NotRun"},{"requirement":"REQ-3071422547DD313B0CAC-R193-01","test":"TEST-3071422547DD313B0CAC-R193-01","status":"NotRun"},{"requirement":"REQ-3071422547DD313B0CAC-R195-01","test":"TEST-3071422547DD313B0CAC-R195-01","status":"NotRun"},{"requirement":"REQ-3071422547DD313B0CAC-R196-01","test":"TEST-3071422547DD313B0CAC-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact host clock/lease policy, charge dimensions and WAL retention port remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cdc/src/retention.rs

**STREAM2 seam:** Durable C1 pins and active streaming replay span must survive restart if retention authority is qualified; resume refuses if that cannot be verified. [Restart evidence](../../../docs/implementation/130-stream2-retention-and-recovery.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cdc/src/retention.rs` · **Owner:** [cdc authority](../../../docs/implementation/crates/cdc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F34](../../../docs/implementation/features/F34.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Lease renewal, retained-byte grant and WAL protection floor → bounded pin or released/resnapshot state.

This file operates inside the cdc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Charge overlapping leases to policy, expire stale reservations deterministically, and release only this session's pin without overruling backup/recovery protections.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RetentionBudgetExceeded or ResnapshotRequired returns no unbounded retention grant.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Exhaust configured lease budget while backup still pins history; CDC must resnapshot and the backup pin remain intact.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Private progress through filtered stream history (R071)

Pin reclamation compares authority checkpoint/retirement generation, exact source lineage and current dependent pins. Verify release before declaring the interval reclaimable. An internal empty scan, missed subscriber poll or allocation pressure does not change the durable generation.

## Scoped offline and CDC continuity (R079)

Publish offered history floor with the same admission authority used to pin replay bytes. A racing resume pins before cleanup or refuses as expired; cannot issue a cursor into reclaimed bytes.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

PinChangeExtent accepts exact profile/source lineage, acknowledged cut, proven required range and scoped policy. Attach a counted durable or local dependency as appropriate before advancing startup/progress visibility. On lease close release only its own coverage after worker drain, preserving independent backup and required C1 slot references. Fixture expired cursor whose extent was released produces explicit resume refusal, not permission to restart at NOW.

## Paired interface R091 · M10

[Integration rule M10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m10) · [Counterpart](../../../crates/samueldb-stream/src/subscriber.contract.md).

M10 consumer of stream/src/subscriber: count exact retained source/extent dependencies under the verified scope; release only the expired lease after workers and qualifying dependent references allow. In fixture two subscriptions share a protected base; closing A cannot release B's coverage. Gap refusal returns explicit unavailable or required resnapshot outcome for authorized caller, never NOW.

## Implementation acceptance R097-STORAGE-25

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate RETENTION-COORDINATE-OWNERS: require same-scope independent source/checkpoint/backup or eligible reader dependencies before classifying candidate reclaim range. Raise transport consumer's observed cursor but keep required durable replay cutoff pinned; reclaim affected range refuses until owner actually releases. Unknown progress retains file/record proofs; separate scope without any applicable owners may proceed through qualified cleanup, not global truncation.

## End-to-end schedule R100-T04-3

[Implementation schedule T04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t04) · [Step 1](../../../crates/samueldb-cdc/src/change_feed.contract.md#end-to-end-schedule-r100-t04-1) · [Step 2](../../../crates/samueldb-cdc/src/cursor.contract.md#end-to-end-schedule-r100-t04-2). Documentary acceptance only; not executed.

T04 · Step 3 of 3. When that session's lease expires without legal renewal, release only its own retained-byte grant and pin; an independent backup still protecting c12 is unchanged. Resume the expired lease only via the profile's explicit resnapshot path when proof is lost, never an extrapolated ACK. No STREAM2 capability is implied.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

At R100-T04 expiry preserve pre/post grants partitioned by owner and inspect the backing retention floor independently of the subscription map. Expired session's lease and grant close, backup's hold remains, and unsupported continuity is not extrapolated into a live resume. Sign-off requires both no leak and no unauthorized protection release.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take the named session lease and independent retention dimensions/owner floor before retaining required replay history. Measure and renew only under the exact current scoped lease, then return safe lease state to feed/resume. Expiry releases its own relevant protection only; backup and recovery owners remain independently represented in the reclaim fence.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A legal matching lease within its scoped allowance may retain or renew its exact replay dependencies. On expiry or denied renewal, release only that session's authorized hold; any backup, recovery or other session protection stays. If replay proof has fallen outside retention, require the profile's explicit resnapshot rule, not a guessed lower watermark based on remaining bytes.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A post-expiry checkpoint is resume evidence only while current authorization and exact retained coverage still exist under that contract, not an indefinite pin. Lease refresh needs current identity and grant, and expiry hands cleanup only to this consumer’s scoped hold. Backup/writer protection remains independently evaluated before any reclaim.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Gate restart or replay for a named feed on independent session lease ownership plus verified retained coverage, not a persistent cursor alone. Control expiry with a still-active backup hold; releasing the backup protection blocks the feed profile. Close only the expired session's grant, and keep unavailable history at the profile's explicit resnapshot or refusal boundary.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use CDC's allowed scoped WAL/stream and resource/security facts to hold existing replay dependencies. Do not directly depend on backup, recovery or concrete storage to decide which of their pins can be released. Expiry releases only this session's scoped claim; reclaim remains blocked by their separately retained evidence when present or unknown.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-RETF05: With live and archived verified pins at two distinct committed suffix starts, request reclamation including the older pinned range. Show zero reclaimed required history until the independently verified release of the oldest pin, then compare the new eligible range to a handwritten interval table. If live continuity expires, retain the typed resnapshot requirement separately from reclaim eligibility.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3071422547DD313B0CAC-9E73E878F3 | 14 | requirement_group |
| REQ-3071422547DD313B0CAC-53D0C7ED15 | 19 | requirement_group |
| TEST-3071422547DD313B0CAC-2B1D6194EB | 24 | evidence_group |
| TEST-3071422547DD313B0CAC-045C4D0ACB | 61 | evidence_group |
| TEST-3071422547DD313B0CAC-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: PinChangeExtent accepts exact profile/source lineage, acknowledged cut, proven required range and scoped policy. Attach a counted durable or local dependency as appropriate before advancing startup/progress visibility. On lease close release only its own coverage after worker drain, preserving independent backup and required C1 slot references. Fixture expired cursor whose extent was released produces explicit resume refusal, not permission to restart at NOW. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Charge overlapping leases to policy, expire stale reservations deterministically, and release only this session's pin without overruling backup/recovery protections.; existing IDs REQ-3071422547DD313B0CAC-9E73E878F3, REQ-3071422547DD313B0CAC-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use CDC's allowed scoped WAL/stream and resource/security facts to hold existing replay dependencies. Do not directly depend on backup, recovery or concrete storage to decide which of their pins can be released. Expiry releases only this session's scoped claim; reclaim remains blocked by their separately retained evidence when present or unknown.; existing IDs TEST-3071422547DD313B0CAC-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: A legal matching lease within its scoped allowance may retain or renew its exact replay dependencies. On expiry or denied renewal, release only that session's authorized hold; any backup, recovery or other session protection stays. If replay proof has fallen outside retention, require the profile's explicit resnapshot rule, not a guessed lower watermark based on remaining bytes. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: R132-RETF05: With live and archived verified pins at two distinct committed suffix starts, request reclamation including the older pinned range. Show zero reclaimed required history until the independently verified release of the oldest pin, then compare the new eligible range to a handwritten interval table. If live continuity expires, retain the typed resnapshot requirement separately from reclaim eligibility.; existing IDs TEST-3071422547DD313B0CAC-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3071422547DD313B0CAC-9E73E878F3, REQ-3071422547DD313B0CAC-53D0C7ED15 and existing verification identifiers TEST-3071422547DD313B0CAC-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped lease renewal and byte reservation plus WAL protection floor -> bounded pin or resnapshot/release.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [cursor.contract.md](cursor.contract.md) · [change_feed.contract.md](change_feed.contract.md).

### Normative behaviour and paired acceptance

**REQ-3071422547DD313B0CAC-R154-01.** CDC retention MUST charge overlapping live leases independently as policy requires and must not extend expired lease implicitly.

**TEST-3071422547DD313B0CAC-R154-01 (NotRun; verifies REQ-3071422547DD313B0CAC-R154-01).** NotRun: Renew lease A after expiry with lease B still charged; deny stale A, preserve B until its lifecycle closes.

**REQ-3071422547DD313B0CAC-R154-02.** CDC retention MUST release only its own pins, never override backup/recovery floor.

**TEST-3071422547DD313B0CAC-R154-02 (NotRun; verifies REQ-3071422547DD313B0CAC-R154-02).** NotRun: Expire CDC pin at 30 while backup pin at 22 remains; retained evidence through backup-required extent stays protected.

### Applicability and remaining decisions

Retention leases are bounded CDC requests; WAL compaction and backup/recovery pins remain separate owners.

**Open before D4:** Admission accounting and deterministic expiry oracle remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Maintain one entitlement per admitted scoped lease referencing exact required history interval/source, independent of physical de-duplication. Replacement lease must secure its own coverage before releasing predecessor if continuous protection is required. Expiration subtracts only retired entitlement; an unavailable release retains custody; WAL remains authority over safe compaction floor.

Readiness: targeted design refinement only. Exact host clock/lease policy, charge dimensions and WAL retention port remain open. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md).

**REQ-3071422547DD313B0CAC-R193-01.** A replacement retention lease MUST not release its predecessor merely because requested coverage overlaps without positively admitted continuity.

**TEST-3071422547DD313B0CAC-R193-01 (NotRun; verifies REQ-3071422547DD313B0CAC-R193-01).** Lease A covers [10,20], request B [12,25] fails suffix admission. A remains protected until authorized release or expiry; no compaction past independent backup pin at 9.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact host clock/lease policy, charge dimensions and WAL retention port remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute exact minimum required frontier from active in-scope fixture leases and separately held backup/recovery pins; expire only owned eligible lease; failed replacement no release.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-3071422547DD313B0CAC-R195-01.** Retention observation MUST not omit another owner pin or lower required protection via failed replacement.

**TEST-3071422547DD313B0CAC-R195-01 (NotRun; verifies REQ-3071422547DD313B0CAC-R195-01).** CF0-04 obsolete CDC30 leaves backup22 floor.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/retention.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3071422547DD313B0CAC-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/retention.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3071422547DD313B0CAC-R196-01 (NotRun; verifies REQ-3071422547DD313B0CAC-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/retention.contract.md membership and scope CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-3071422547DD313B0CAC-R234-CDC-01.** Conservative minimum inclusive required frontier across exact scoped sorted active CDC/backup/recovery pins, independent monotone fixture tick, exclude expired only owned CDC or independently retired pin. Failed replacement admission cannot release old reference; no actual retention authority. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-3071422547DD313B0CAC-R234-CDC-01 (NotRun in design; verifies REQ-3071422547DD313B0CAC-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
