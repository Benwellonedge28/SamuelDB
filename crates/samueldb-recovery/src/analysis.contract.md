---
document_id: "SDB-DOC-8C6E1FD553EDFFB3D34C"
title: "Rust contract: crates/samueldb-recovery/src/analysis.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/analysis.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/analysis.contract.md"
implementation_path: "crates/samueldb-recovery/src/analysis.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8C6E1FD553EDFFB3D34C-813FFB0E44","REQ-8C6E1FD553EDFFB3D34C-6D2BA34116","REQ-8C6E1FD553EDFFB3D34C-R151-01","REQ-8C6E1FD553EDFFB3D34C-R151-02","REQ-8C6E1FD553EDFFB3D34C-R159-01","REQ-8C6E1FD553EDFFB3D34C-R160-01","REQ-8C6E1FD553EDFFB3D34C-R162-01","REQ-8C6E1FD553EDFFB3D34C-R163-01","REQ-8C6E1FD553EDFFB3D34C-R224-01"]
test_ids: ["TEST-8C6E1FD553EDFFB3D34C-A2E94225D0","TEST-8C6E1FD553EDFFB3D34C-53324E2052","TEST-8C6E1FD553EDFFB3D34C-F6E841C861","TEST-8C6E1FD553EDFFB3D34C-R151-01","TEST-8C6E1FD553EDFFB3D34C-R151-02","TEST-8C6E1FD553EDFFB3D34C-R159-01","TEST-8C6E1FD553EDFFB3D34C-R160-01","TEST-8C6E1FD553EDFFB3D34C-R162-01","TEST-8C6E1FD553EDFFB3D34C-R163-01","TEST-8C6E1FD553EDFFB3D34C-R224-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "40331a9c219ee092c3958753e514e0b9f9cdc379037071fff2f6529992079e8a"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cfc1eb8f918bf46bb59d81917c90360e3c63a00cfa4bebba34244bd41caffe0f"
paired_requirement_tests: [{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R151-01","test":"TEST-8C6E1FD553EDFFB3D34C-R151-01","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R151-02","test":"TEST-8C6E1FD553EDFFB3D34C-R151-02","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R159-01","test":"TEST-8C6E1FD553EDFFB3D34C-R159-01","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R160-01","test":"TEST-8C6E1FD553EDFFB3D34C-R160-01","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R162-01","test":"TEST-8C6E1FD553EDFFB3D34C-R162-01","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R163-01","test":"TEST-8C6E1FD553EDFFB3D34C-R163-01","status":"NotRun"},{"requirement":"REQ-8C6E1FD553EDFFB3D34C-R224-01","test":"TEST-8C6E1FD553EDFFB3D34C-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-recovery/src/analysis.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/analysis.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified authority, checkpoint and required WAL ranges produce a replay plan and protected frontier.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate required acknowledged history from eligible uncommitted tail using independent evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RecoveryBlocked quarantines gaps or contradictory boundaries.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Provide one missing required ordinal and verify it is not classified as a truncatable suffix.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Repair against the authoritative root (R077)

Enumerate required replay closure from anchored winner: include mandatory WAL, receipts and abort-only links; distinguish independently rebuildable derived artifacts. Uncertain acknowledged prefix leaves the store isolated. No fallback to a complete but older slot.

## Recovery boundary and independently checked evidence (R081)

Classify each required range and dependency using selected manifest membership and profile-specific terminal evidence before authorizing replay. Equal commit positions do not make distinct terminal positions interchangeable. An unclosed unauthorized tail may be observed but never promoted by a readable payload; required missing evidence quarantines rather than reclassifying it as a private tail.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input selected anchored mode-2 root, immutable checkpoint dependencies and observed active/sealed WAL proofs; output replay plan bound to its exact cut, or quarantine. Enumerate required retained members from scope, compare the first suffix's chain/position against its exact predecessor, and distinguish required unavailable from unused private stage. Release inspection buffers but preserve closure pins until handoff ends. A valid unused stage cannot satisfy a missing required member.

## Paired interface R089 · S01

[Integration rule S01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s01) · [Counterpart](../../../crates/samueldb-storage-native/src/recovery.contract.md).

S01 consumer of storage-native/src/recovery: verify observations belong to the selected root and matching scoped attempt, then classify the required closure before issuing ReplayPlan. Wrong-root observations cannot fill missing selected dependencies; return quarantine and retain required pins under recovery ownership. Fixture valid older root plus newer required missing outcome must not reach replay or Ready via the old branch.

## Implementation acceptance R094-STORAGE-15

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate REQUIRED-PLAN: build exact closure from established authoritative candidate and named recovery permissions before handing off work; preserve classification of required damage, unrelated stage and unsupported capability. Fixture same invalid file contents at unreferenced stage versus required outcome member: stage does not block the valid root, but required damage does, with independent proof held until resolution.

## End-to-end schedule R098-S03-3

[Implementation schedule S03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s03) · [Step 1](../../../crates/samueldb-storage-native/src/manifest.contract.md#end-to-end-schedule-r098-s03-1) · [Step 2](../../../crates/samueldb-storage-native/src/recovery.contract.md#end-to-end-schedule-r098-s03-2). Documentary acceptance only; not executed.

S03 logical plan, phase 3: consume g+1 observations and independently required frontier. With missing member quarantine g+1 and reject plan based on g's healthy contents, even if recent row digest matches. Control opens replay only with full selected dependency closure at exact required scope. Release temporary interpretation state, retain evidence for controlled exact repair/resolution and do not adopt a repair here.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build synthetic D1C recovery analysis target and compare recorded required dependency identities versus independently captured selected root baseline with abort-only physical dependency. Remove required dependency and add an unrelated readable private stage. Oracle requires blocked planning with exact protected missing-member scope, not speculative truncation or older root reopen. Temporary inspection charge drains while required proof stays held.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume storage-api physical selection observations plus checkpoint anchors and WAL scoped prefix proofs before constructing an isolated ReplayPlan. Read exact catalog/profile basis needed for typed eligibility but do not let replay or backup become prerequisites of physical availability. Incomplete required effects or receipt coverage quarantines selected scope; a viable older history can serve only through an independently authorized path.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: selected exact rooted closure and verified contiguous scoped prefix permit a bounded isolated replay plan. Selected root with missing required object stays quarantined even when alternate older root reads; unreferenced abandoned stage alone is not selected-root damage. Preserve evidence for recovery owner, return private classification work; no newer speculative suffix acceptance or destructive stage cleanup from analysis.

## Master clause reconciliation R118 M14-044

[Pinned master clause M14-044](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L751-L751) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-044). Reviewed-partial; design only, runtime NotRun.

Classify damage against exact named required scope, so an unselected private stage's malformed bytes do not make the selected valid root unrecoverable, nor may a healthy private stage exonerate a selected damaged member. Persist or report bounded affected identity/range without broadening disclosure. If owner cannot prove whether suspect bytes are required under current authority, keep isolation instead of relabeling possible durable evidence disposable.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic local D1C recovery plan is admissible only after exact winning root, all mandatory member proofs and scoped contiguous physical history qualify. Structural findings or good older root don't establish recovery readiness. Required closure damage stops planning and preserves selected-root isolation and diagnostics; do not announce applied decisions or use later bytes to patch a gap.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: consume approved storage-api physical observations, checkpoint anchor, WAL prefix and catalog context before recovery plan. No concrete native, backup or platform import to discover alternate body or repair provider state. Selected-root required damage leaves plan blocked and protected dependencies held; independently readable prior root cannot become current recovery authority through diagnostics.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-CLOSURE-AUTHORITY, NotRun: independently name required anchored WAL and outcome objects plus unreferenced candidate files, then delete required object while leaving candidate same-size and older healthy descriptor. Reviewer compares scoped required/unused classification and asks for exact unqualified dependency evidence; no replay plan fitting healthier bytes by guessed authority. Temporary probe buffers drain; selected-root protection remains.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L31: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L75: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/analysis.rs | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R122 | Review section |
| Observability | L31: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8C6E1FD553EDFFB3D34C-813FFB0E44 | 12 | requirement_group |
| REQ-8C6E1FD553EDFFB3D34C-6D2BA34116 | 17 | requirement_group |
| TEST-8C6E1FD553EDFFB3D34C-A2E94225D0 | 22 | evidence_group |
| TEST-8C6E1FD553EDFFB3D34C-53324E2052 | 59 | evidence_group |
| TEST-8C6E1FD553EDFFB3D34C-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input selected independently anchored root, exact manifest/terminal and checkpoint proofs, verified provider observation set, matching scoped attempt and budget. Output a root-bound ReplayPlan plus required-member pins and physical cut or blocked/quarantine classification. No application or mutation here.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [validation.contract.md](validation.contract.md) · [replay.contract.md](replay.contract.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [recovery.contract.md](../../samueldb-storage-native/src/recovery.contract.md).

### Normative behaviour and paired verification

**REQ-8C6E1FD553EDFFB3D34C-R151-01.** MUST determine required retained membership from the independently pinned winning root and terminal physical coordinates, including abort-only links. Verify each predecessor identity and continuity, not only logical commit position. A missing required member or unproven selection cannot be relabeled as optional tail.

**TEST-8C6E1FD553EDFFB3D34C-R151-01 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R151-01).** Given old complete root with commit position 20 and newer independently selected descriptor also at 20 but requiring the next physical abort-only record B, remove B. No plan from old root or a readable unrelated staged B. Required gap remains blocked/quarantined per evidence completeness, with selected-root pins preserved.

**REQ-8C6E1FD553EDFFB3D34C-R151-02.** MUST separate bounded private inspection from authoritative append eligibility; report verified required extent, definitively nonterminal unused tail, or unresolved evidence independently. Truncatable-looking suffix may not establish ordinary append permission.

**TEST-8C6E1FD553EDFFB3D34C-R151-02 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R151-02).** Checkpoint physical cursor 90, closed verified required suffix 91, then torn 92 outside the proven required interval; classify 92 separately and do not issue ordinary append permission. Move 92 inside required frontier via authoritative selection and rerun: required gap refuses even though prior logical cut is unchanged. Stop on budget exhaustion with inspection incomplete, not gap-free.

### Applicability and open decisions

D1/D1C recovery only when profile and authority independently verified; optional protected or replicated profiles need their own proof. G1-V volatile reopening is not replay.

**Open before D4:** Exact provider observation shapes, pin ownership and complete recovery harness remain open; no new record tags allocated.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Recovery analysis MUST classify selected authority, required chain and active suffix before admitting any data repair or replay. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-8C6E1FD553EDFFB3D34C-R159-01.** Recovery analysis MUST classify selected authority, required chain and active suffix before admitting any data repair or replay.

**TEST-8C6E1FD553EDFFB3D34C-R159-01 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R159-01).** Old selected active WAL turns out validly sealed at P06; classify sealed and forbid further append there.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Analysis MUST evaluate logical and physical frontiers independently and use older authority only with verified continuity through required reservation and terminal evidence. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-8C6E1FD553EDFFB3D34C-R160-01.** Analysis MUST evaluate logical and physical frontiers independently and use older authority only with verified continuity through required reservation and terminal evidence.

**TEST-8C6E1FD553EDFFB3D34C-R160-01 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R160-01).** Current candidate is torn; older valid slot lacks a required reserve-only suffix with known barrier evidence; do not open it for writes.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-8C6E1FD553EDFFB3D34C-R162-01.** Historical analysis MUST bind the exact external expectation and enrolled B1-ID1/H1-ID1 pair before making a pinned read-only validation plan; no older-slot, later-head or equivalent-frontier fallback.

**TEST-8C6E1FD553EDFFB3D34C-R162-01 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R162-01).** NotRun: Expected file A and found file B have the same F and rows but different allocation-only tails; refuse rather than pick B.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](protected_authority.contract.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-8C6E1FD553EDFFB3D34C-R163-01.** Protected analysis MUST select only externally proved current root and exact required prefix; stale authenticated roots, archive anchors and local slots may supply evidence but cannot select live replay.

**TEST-8C6E1FD553EDFFB3D34C-R163-01 (NotRun; verifies REQ-8C6E1FD553EDFFB3D34C-R163-01).** NotRun: A valid old root H=4 remains readable after new root H=5, while current proof is unavailable; refuse writer readiness, do not replay from H4.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-8C6E1FD553EDFFB3D34C-R224-01.** Separate logical F/E and allocation H from exact inclusive physical writer/file/ordinal. Current intact missing dependency fences incomplete; higher conflicting authority corrupt; only positively observed torn current permits older review, still exact required continuity. Independent fixture classifications do not establish authority.

**TEST-8C6E1FD553EDFFB3D34C-R224-01 (verifies REQ-8C6E1FD553EDFFB3D34C-R224-01).** Current intact missing dependency and older torn candidate classification; exact required suffix comparison in replay. Actual integrated evidence is recorded in the separate register.
