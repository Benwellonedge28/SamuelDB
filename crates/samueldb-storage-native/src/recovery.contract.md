---
document_id: "SDB-DOC-BB8BACD01E118A83905F"
title: "Rust contract: crates/samueldb-storage-native/src/recovery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/recovery.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/recovery.contract.md"
implementation_path: "crates/samueldb-storage-native/src/recovery.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BB8BACD01E118A83905F-9E73E878F3","REQ-BB8BACD01E118A83905F-53D0C7ED15","REQ-BB8BACD01E118A83905F-R151-01","REQ-BB8BACD01E118A83905F-R151-02","REQ-BB8BACD01E118A83905F-R161-01","REQ-BB8BACD01E118A83905F-R162-01","REQ-BB8BACD01E118A83905F-R163-01","REQ-BB8BACD01E118A83905F-R224-01","REQ-BB8BACD01E118A83905F-R225-01","REQ-BB8BACD01E118A83905F-R226-01","REQ-BB8BACD01E118A83905F-R227-REOPEN-01","REQ-BB8BACD01E118A83905F-R245-01","REQ-BB8BACD01E118A83905F-R246-01","REQ-BB8BACD01E118A83905F-R247-01","REQ-BB8BACD01E118A83905F-R247-02","REQ-BB8BACD01E118A83905F-R248-01","REQ-BB8BACD01E118A83905F-R248-02","REQ-BB8BACD01E118A83905F-R249-01","REQ-BB8BACD01E118A83905F-R250-01","REQ-BB8BACD01E118A83905F-R252-01"]
test_ids: ["TEST-BB8BACD01E118A83905F-2B1D6194EB","TEST-BB8BACD01E118A83905F-1559B87472","TEST-BB8BACD01E118A83905F-988B5DEC8E","TEST-BB8BACD01E118A83905F-R151-01","TEST-BB8BACD01E118A83905F-R151-02","TEST-BB8BACD01E118A83905F-R161-01","TEST-BB8BACD01E118A83905F-R162-01","TEST-BB8BACD01E118A83905F-R163-01","TEST-BB8BACD01E118A83905F-R224-01","TEST-BB8BACD01E118A83905F-R225-01","TEST-BB8BACD01E118A83905F-R226-01","TEST-BB8BACD01E118A83905F-R227-REOPEN-01","TEST-BB8BACD01E118A83905F-R245-01","TEST-BB8BACD01E118A83905F-R246-01","TEST-BB8BACD01E118A83905F-R247-01","TEST-BB8BACD01E118A83905F-R247-02","TEST-BB8BACD01E118A83905F-R248-01","TEST-BB8BACD01E118A83905F-R248-02","TEST-BB8BACD01E118A83905F-R249-01","TEST-BB8BACD01E118A83905F-R250-01","TEST-BB8BACD01E118A83905F-R252-01"]
referenced_requirement_ids: ["F09","F10","F22"]
prior_document_sha256: "c61c6fdae14465c16ce07a6a8c159c5f17d23fc6081019c68625a0163e880806"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a4c1fa0b5d8dfb8b70348c0ac47f34f23523636e38f1754f7d3e1e06ba05c7ed"
paired_requirement_tests: [{"requirement":"REQ-BB8BACD01E118A83905F-R151-01","test":"TEST-BB8BACD01E118A83905F-R151-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R151-02","test":"TEST-BB8BACD01E118A83905F-R151-02","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R161-01","test":"TEST-BB8BACD01E118A83905F-R161-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R162-01","test":"TEST-BB8BACD01E118A83905F-R162-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R163-01","test":"TEST-BB8BACD01E118A83905F-R163-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R224-01","test":"TEST-BB8BACD01E118A83905F-R224-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R225-01","test":"TEST-BB8BACD01E118A83905F-R225-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R226-01","test":"TEST-BB8BACD01E118A83905F-R226-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R227-REOPEN-01","test":"TEST-BB8BACD01E118A83905F-R227-REOPEN-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R245-01","test":"TEST-BB8BACD01E118A83905F-R245-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R246-01","test":"TEST-BB8BACD01E118A83905F-R246-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R247-01","test":"TEST-BB8BACD01E118A83905F-R247-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R247-02","test":"TEST-BB8BACD01E118A83905F-R247-02","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R248-01","test":"TEST-BB8BACD01E118A83905F-R248-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R248-02","test":"TEST-BB8BACD01E118A83905F-R248-02","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R249-01","test":"TEST-BB8BACD01E118A83905F-R249-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R250-01","test":"TEST-BB8BACD01E118A83905F-R250-01","status":"NotRun"},{"requirement":"REQ-BB8BACD01E118A83905F-R252-01","test":"TEST-BB8BACD01E118A83905F-R252-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/recovery.rs

**Revision 017 ownership:** see [cross-crate authority decisions](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/recovery.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped manifest, retained object pins and physical provider evidence → validated object availability, structural diagnostics or authorized provider-local maintenance proposal. No logical ReplayOutcome is returned.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Inspect the physical objects and approved store invariants only. Report missing, unsupported and corrupt required members via storage-api. Do not apply, discard or decide logical mutations, move the logical frontier, or substitute unqualified history. The recovery crate coordinates authoritative replay.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Quarantined or Unsupported; no speculative fallback

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject required-prefix gap and confirm refusal; safe pin remains protected
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Native physical open is not logical replay (R061)

Conceptual OpenPhysical under the qualified root/lease and explicit D1C mode yields validated bootstrap/site identity, selected slot/manifest, reachable immutable members and bounded WAL scan source. It does not infer transaction outcome, apply rows, mint logical Ready, or choose a replacement mode. Report required unavailable/corrupt members as physical evidence; preserve bytes on refusal. A partial active suffix is not a qualified ordinary append path; hand off observations to recovery without silent truncation or salvage. Unrecognized required mode/flag denies before mutable repair. Fixture mode-2 declares unsupported required protected profile: no data-frame decode, unwrap, repair or writable fallback even if bytes would otherwise parse.

## Exact physical projection and retirement (R080)

Return selected root and exact role with physical verification disposition. Distinguish unreachable interrupted stage from a missing required object; valid old bytes cannot justify Ready or truncating WAL when a current required member is missing.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenPhysical consumes admitted native root/lease and returns exact physical member observations without deciding normal service readiness. Verify bootstrap mode, selected descriptor and immutable closure first, then report observed active-prefix limits to the owning recovery coordinator. Preserve bytes and protected pins on ambiguous selected authority. Fixture unreadable required member of selected newer root does not authorize fallback to an older readable slot or automatic truncate.

## Paired interface R089 · S01

[Integration rule S01](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s01) · [Counterpart](../../../crates/samueldb-recovery/src/analysis.contract.md).

S01 producer to recovery/src/analysis: OpenPhysical provides the exact selected descriptor, qualified root/fence, scoped member facts and protected read handles, not interpreted transaction decisions. Transfer or retain counted dependencies until analysis accepts ownership; on failed handoff drain private readers without unpinning required authority. Fixture newer established descriptor with unreadable outcome object produces exact missing-member evidence, never the old readable manifest as an alternate input.

## Implementation acceptance R096-STORAGE-11

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PHYSICAL-CLOSE-READ-ONLY: selected root has valid immutable members but required active suffix position cannot be proved under qualified provider after restart. OpenPhysical reports exact observed prefix and uncertain scope without mutating files or returning logical Ready. Control verifies the qualified physical source and passes it to recovery; even control does not claim replay. Drain unsuccessful private inspections while preserving required root/member pins.

## End-to-end schedule R098-S03-2

[Implementation schedule S03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s03) · [Step 1](../../../crates/samueldb-storage-native/src/manifest.contract.md#end-to-end-schedule-r098-s03-1) · [Step 3](../../../crates/samueldb-recovery/src/analysis.contract.md#end-to-end-schedule-r098-s03-3). Documentary acceptance only; not executed.

S03 physical inspection, phase 2: accept selected g+1 and currently qualified physical handle; test same missing g+1 member plus unrelated healthy unpublished copy at another identity. Return physical damage bound to missing expected member, not a substitute or Ready. Control exact g+1 members can hand off verified role/extent observations; avoid mutating source files and hold dependencies through owner handoff.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: synthetic D1C OpenPhysical target records independently selected descriptor, required physical member set and observed active-prefix boundaries separately from logical replay readiness. Delete one required member from newer authority and provide readable old copy; scoped damage only, no ownership fallback, truncation or Ready. Bound inspection resource use and keep selected-root requirements protected until owner-controlled resolution.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: use scoped native bootstrap, selected manifest and qualified physical member providers to inspect exact required closure and report structural observations via storage-api. Recovery crate consumes the handoff later; native side does not import it or decide application, logical replay or service readiness. Missing required newest member or unknown suffix remains damage/uncertainty and cannot select old readable roots or authorize automatic truncate.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: qualified physical open may report exact verified members and anchored observations, not logical application or global Ready. Newer selected descriptor missing required object isolates that scope even with readable predecessor. Report incomplete active suffix without truncating; drain private read buffers and preserve required ownership proof. Recovery owner controls any repair/reopen, no alternate filename or inferred log rollback.

## Master clause reconciliation R118 M12-013

[Pinned master clause M12-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L623-L623) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m12-013). Reviewed-partial; design only, runtime NotRun.

Physical reopen reports missing selected member with exact expected role and immutable reference separately from a healthy object found at the same relative location. Recovery must receive selected identity plus structural observation, not discovery order or inferred logical outcome. This trace lets the owner distinguish damaged anchored history from harmless unused stages without scanning names as candidate authorities. No independent replay or repair grant.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: local mode-2 D1C physically selected root and required exact members permit bounded OpenPhysical observation only; logical readiness requires separately qualified replay/application and owner activation. Higher established root damage blocks writable/open release without selecting older readable layout. Preserve observed identities and pending suffix, and requalify exact current authority through recovery; no automatic truncate.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: obtain physical root/member observations from owned native code through qualified platform/security and storage-api scope. Export physical availability to the consuming recovery owner; no import of recovery, transaction or WAL logical replay internals back into native. Unreadable required current member is scoped damage, not authority to discard uncertain history, apply rows or select an older root.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PHYSICAL-NEWER-DAMAGED-CURRENT, NotRun: independently establish higher required D1C authority and remove one required role while old predecessor remains readable. Physical OpenPhysical must report exact selected damaged scope and bounded diagnostics, no Ready or mutation/truncation. Reviewer retains authority ordering and actual reads plus before/after source hash; complete structural control may proceed to separate logical recovery, never imply outcome.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | L101: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-storage-native/src/recovery.rs | Review section |
| Serialization | L31: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BB8BACD01E118A83905F-9E73E878F3 | 14 | requirement_group |
| REQ-BB8BACD01E118A83905F-53D0C7ED15 | 19 | requirement_group |
| TEST-BB8BACD01E118A83905F-2B1D6194EB | 24 | evidence_group |
| TEST-BB8BACD01E118A83905F-1559B87472 | 61 | evidence_group |
| TEST-BB8BACD01E118A83905F-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Physical open/inspection consumes qualified selected manifest and live root/member pins, verifies exact required closure and active prefix observations; outputs scoped physical availability/damage only, not logical ReplayOutcome or Ready.

Controlling and related design paths: [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired verification

**REQ-BB8BACD01E118A83905F-R151-01.** MUST report missing/corrupt/unsupported required selected members without interpreting older readable manifest as repair authority. Preserve original required history, source bytes and owner pins. Do not recreate bootstrap based on partial directory or infer complete set from decodable files.

**TEST-BB8BACD01E118A83905F-R151-01 (NotRun; verifies REQ-BB8BACD01E118A83905F-R151-01).** Expose selected higher manifest requiring files A,B,C, remove B but retain complete old manifest and unlisted substitute B2; report missing B, before/after source hash same, ordinary service not Ready, no fallback or copied substitution (NotRun).

**REQ-BB8BACD01E118A83905F-R151-02.** MUST distinguish readable active suffix/prefix from established durable persistence and logical terminal decisions; return anchored exact extent and uncertainty to recovery owner, no automatic in-place truncation, mutation replay or durable abort on local I/O failure.

**TEST-BB8BACD01E118A83905F-R151-02 (NotRun; verifies REQ-BB8BACD01E118A83905F-R151-02).** Provide readable active prefix and incomplete/ambiguous trailing bytes with valid earlier records. Inspect reports prefix and remaining unresolved region, leaves bytes and pins intact; only recovery with verified required history/barriers can classify the suffix. Missing qualified file barrier never becomes durable outcome (NotRun).

### Applicability and open decisions

Native provider side physical diagnosis only; recovery and transaction own replay/readiness and outcomes; do not import them into native provider.

**Open before D4:** Qualified recovery-open host/fence, exact member and prefix diagnostics, interrupted I/O and crash/source-hash fixture execution remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Native recovery seam needs explicit provenance reporting for mode3 incomplete suffix and independent owner qualification. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-BB8BACD01E118A83905F-R161-01.** Native reopen MUST give the owning recovery coordinator exact selected scope/physical extent and required-member facts, precise first unresolved offset and independent barrier/reachability observations. It MUST NOT inspect live catalog IDs to derive H, qualify reservation burn, claim original abort, replace a required object, or truncate and resume after partial reserve; an older readable root needs full owner-proved continuation.

**TEST-BB8BACD01E118A83905F-R161-01 (NotRun; verifies REQ-BB8BACD01E118A83905F-R161-01).** NotRun: A reachable mode3 file has a complete prior prefix and half reservation at boundary n; retain bytes and report exact uncertainty at n. Older root with equal current logical frontier but missing allocation evidence cannot be activated. No in-place repair exposed.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Any read-only native recovery view MUST verify full input history privately but expose only the exact validated selector; never install CURRENT, take a write path, repair a source partial frame, or request writer resumption. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-BB8BACD01E118A83905F-R162-01.** Any read-only native recovery view MUST verify full input history privately but expose only the exact validated selector; never install CURRENT, take a write path, repair a source partial frame, or request writer resumption.

**TEST-BB8BACD01E118A83905F-R162-01 (NotRun; verifies REQ-BB8BACD01E118A83905F-R162-01).** Verify full history ending after selected reserve 02, with later 03 valid; result reports H=2 at exact cursor and no metadata about 03, and source remains unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected restoration and ID1 retained evidence require separate authorities; unrelated successful restore, logical equality or payload authentication cannot qualify same-store activation. Current proposals do not activate any combined restore.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-BB8BACD01E118A83905F-R163-01.** Recovery MUST withhold reader/writer activation and publication when requested combined scope has no approved cross-owner proof. Do not infer a successful retry, verified absence, or reusable allocation from an unverified suffix.

**TEST-BB8BACD01E118A83905F-R163-01 (NotRun; verifies REQ-BB8BACD01E118A83905F-R163-01).** NotRun: Give synthetically successful historical protected restore plus valid-looking but incomplete ID1 reservation suffix. No promotion; leave prior recoverable history intact and unknown unresolved.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-BB8BACD01E118A83905F-R224-01.** Checked original physical F1 frame traversal reports exact first unresolved short suffix byte offset and count of verified structural frames; no partial result ownership, overwrite, truncate, inferred H, logical replay, fallback root or actual recovery qualification. Malformed complete records refuse.

**TEST-BB8BACD01E118A83905F-R224-01 (verifies REQ-BB8BACD01E118A83905F-R224-01).** Actual full prior verified F1 prefix followed by truncated next frame reports original boundary, leaves bytes unchanged. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-BB8BACD01E118A83905F-R225-01.** Concrete physical reopen under reacquired retained original FixtureRoot fence verifies exact Store.meta, both current descriptor slots independently, selects highest adjacent generation with checked parent digest (original genesis sole allowed one-slot case), retains older/selected manifest and exact required immutable physical members with original file/parent sync observations, active exact header and physical prefix diagnostic. Invalid/missing required highest candidate refuses, no older fallback, no arbitrary-root adoption. ReopenInspection only returns opaque retained physical readback, never Ready or writer. StagedRotation may physically create verified immutable supplied objects, successor different-writer header and immutable manifest while incumbent pins retained; checks original complete active header-only or structural terminal seal extent/prefix digest and exact predecessor, no changed logical checkpoint scope or lost prior inventory. No CURRENT change, no actual positive rotation/append admission; independent WAL/recovery/checkpoint outcome/allocation closure bridge remains held.

**TEST-BB8BACD01E118A83905F-R225-01 (verifies REQ-BB8BACD01E118A83905F-R225-01).** Actual original genesis+appended structural frame fixture reacquires same root fence and inspects exact original bytes, then corrupt CURRENT CRC fault refuses despite old physical objects. Actual header-only rotation stages verified immutable outcome-shaped object/fresh WAL header/manifest but original CURRENT.A is byte-identical, CURRENT.B absent, subsequent inspection still selects original active. Independent externally linked real original Core/WAL whole batch fixture observes four exact frames under reacquired fence, readiness false. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.


## Rev226 — exact physical retirement and reinspection

**REQ-BB8BACD01E118A83905F-R226-01.** Expose retained selected-manifest immutable member bytes indexed in exact manifest inventory order; actual independent recheck compares exact bytes and current identity, including both originally absent parity slots and retained existing members. A foreign, missing, modified or stale selection refuses; neither structural checkpoint/recovery nor native physical evidence alone authorizes successor CURRENT or writable admission.

**TEST-BB8BACD01E118A83905F-R226-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R226-01).** Actual reopen and immutable rotation staging fixture regression, stale/corrupt bytes and absent parity refusal, checked resource custody. Actual execution evidence is held separately.


## Rev227 — provider-borrowed reopened comparison

**REQ-BB8BACD01E118A83905F-R227-REOPEN-01.** Implement read-only ReopenedMaterialization by exact retained inspection methods, including actual names, handles, parity and bytes recheck; no fresh native writer, trusted publication or commit authority from generic trait. Existing independently checked retained source remains borrowed. Historical test fixture setup through platform mechanics only, not operational successor publication.

**TEST-BB8BACD01E118A83905F-R227-REOPEN-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R227-REOPEN-01).** Actual two-slot historical selected manifest plus exact retained outcome/catalog/sealed and active reads; wrong reordered view refused by consumer; stale same-path CURRENT bytes mutation refused by native recheck. No writer admitted. Scoped runtime evidence archived separately.

## Revision 238 — read-only bootstrap refusal custody
An incompatible Store.meta (including original mode2 V1) is refused before slot inspection or any writer admission. The exact retained bootstrap member is explicitly released on verification failure; a disposal failure remains conservatively fenced and is propagated. No valid bytes or scope are inferred from a failed verifier, and no fallback or rewrite is allowed. The exact Native owner regression through selected storage_formats validates original mode2 bytes and independent resource ledger settlement; release qualification remains NotRun.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.

## Revision 239 — exact read-only inspection custody and retained-byte projection

The inspection stage now owns each admitted existing member while it validates slot descriptors, original manifest containment, required member extent/digest, active header and checked frame extent, and final live same-root rechecks. On every failure it explicitly releases all known read-only observations, including any member refused before insertion and the independent outer retained inventory; a checked accounting failure is propagated and never represented as successful disposal. This correction does not repair physical writes, change slot selection or reacquire a fenced root. Every successful observation continues to own its original exact file and name custody.

The ReopenedMaterialization trait's optional Store.meta and selected CURRENT bytes are projected from the already-retained concrete original members, never reconstructed from labels or an assumed descriptor. The selected slot is derived from the verified generation/parity; absence cannot be substituted for a different slot. The bytes remain borrowed evidence only; recheck still establishes original retained scope and exact membership, not production authority or a writable root.

**REQ-BB8BACD01E118A83905F-R239-01.** Preserve exact original member custody until successful transfer or checked read-only disposal; malformed and budget-refused inspections MUST NOT publish or modify any member. Retain conservative original fence behavior.

**TEST-BB8BACD01E118A83905F-R239-01 (NotRun pending release qualification).** Actual private native fixture malformed Store.meta, CURRENT.A, manifest, and active WAL each independently refuse, preserve exact fault bytes and settle original read-only ledger; restore only the explicitly owned disposable fixture before the next isolated case. Work and retention budget matrix over freshly provisioned roots exercises refusal and success with exact file bytes unchanged and no writable admission. Positive retained byte getters equal independent original filesystem observations. Local execution evidence archived separately.


## Revision 240 — Private genesis-only readback without adoption

The selected process verification role now consumes an actual captured read-only Platform root and exact independently named original Store.meta/CURRENT.A/CURRENT.B-absence/man-0/active-WAL targets captured while the original writer is live. ReadOnlyGenesisCapture retains those exact descriptor identities; ReadOnlyGenesisInspection consumes capture and genuine shared inspection, using the existing StoreMeta, CurrentDescriptor, verify_manifest, clean_genesis_shape and scan_physical owners. Only generation zero CURRENT.A, absent B, manifest clean genesis/catalog checkpoint shape and the original independently expected active file pair qualify. Selected manifest and active bytes retain actual descriptor/member custody and can be rechecked. Partial active suffix is observational Unresolved, not a smaller current authority. No MediaTuple, provider qualification, ReopenedMaterialization, NativeFence, ordinary ReopenInspection, stage_rotation, synchronization, writable owner or public receipt conversion. No generalized existing-store discovery or ordinary reopen authority. Charge envelopes are independently disposed on refusal/release while retaining the shared lock until the retained observation is released.

**REQ-BB8BACD01E118A83905F-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-BB8BACD01E118A83905F-R240-01 (NotRun in contract; actual local evidence recorded separately).** Actual five process SIGKILL fixtures recheck exact frozen Store.meta/CURRENT/man/WAL bytes via this scoped Native observation and independently selected structural history twice. Wrong Store.meta, byte-identical replacement before first read and newly present B reject; same inode mutation during retained read revalidation refuses. Every independent observation ledger settles.


## Revision 245 — Exact concrete original terminal read disposal

**REQ-BB8BACD01E118A83905F-R245-01.** ReopenInspection MUST recheck actual original selected members and original resource ledger. Capture nonforgeable root witness, exact media/descriptor, and unique actual original retained required-vector Resource custody; no raw tuple or equal-value alternative. Consuming finish_read_checked verifies exact original identity and live retained members, disposes every actual retained file/buffer, including all independent members despite another release error, then invokes original Platform checked unlock and root namespace verification. Any mismatch, failed comparison, accounting or unlock failure yields no positive NativeReadDrained. Result retains exact identity reference and refuses a separately captured equal-looking label; no OS close result is inferred from Rust Drop. The optional marker method MUST verify exact original admitted attempt lineage of the charge against the current grant, consume actual concrete owner first, and settle marker only if both actual Native completion and lineage match; unresolved debt remains on error. Physical ownership disposal is separate from retained historical/pin/source authority, and another writer may change the source after unlock. No production qualification, final result permission, repair, or write/restore authority.

**TEST-BB8BACD01E118A83905F-R245-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R245-01).** Actual fixture proof matches exact source only and permits independent lock reacquisition after checked unlock. Same-descriptor reacquired owner and duplicate labels refused, foreign grant and actual same-inode same-length byte mutation refused, budget-failed final check still settles all known owned members. Same-attempt charge marker corresponds to exact Resource expectation; sibling attempt with same ledger refuses and original marker Drop fences accounting; actual lock disposal independently observed using separate fixture-only budget, not source authority. Compile-negative forge, existing admission/rotation read-only regressions, strict Clippy. Separate scoped actual evidence archived.


## Revision 246 — Original read member drain while original lock remains held

**REQ-BB8BACD01E118A83905F-R246-01.** The selected fixture-only drain_members_retaining_read MUST fully recheck exact original retained inspection and member bytes while original handles remain live, and explicitly settle every original read member under the same exclusive cooperative Platform fence. Separate provider and retention charge markers must share current exact original attempt lineage; only provider charge may settle after member disposal and exact original fence retention. NativeRetainedRead retains the very same lock, original identity reference, and unresolved retention charge through final Core release/refusal. Its borrowed retention_charge accessor MUST expose only the exact still-owned marker for independent Core final-gate comparison, without transfer or settlement. Its recheck compares exact identity, charge lineage and actual original root/anchor/all parent identities/no pending operation; no member bytes are reopened or re-read after their disposal, so hostile direct mutation outside the closed cooperative writer discipline remains unqualified. Postterminal release MUST validate the exact Core permit against this original retention charge and original grant before checked Platform unlock; only then settle the exact retention charge and return concrete NativeReadDrained. On failed or abandoned retention no positive marker; original fixture/Resource debt fenced. This does not supersede ordinary local complete cleanup diagnostics nor establish production read authority, OS close status, general retention pin or writable restoration.

**TEST-BB8BACD01E118A83905F-R246-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R246-01).** Actual fixture competitor cannot acquire original file lock after member disposal; exact retained check succeeds, duplicate identity and sibling attempt refuse, anchor replacement refuses, abandonment disposes local lock but fences original root and Resource ledger. Same-length original member mutation before drain refuses, actual original lock closure observed only as cleanup, no positive marker. Linked actual host separately verifies original lock held through final Core gate, exact postterminal release permit and marker settlement. Scoped local actual evidence recorded separately.


## Revision 247 — Explicit partial rotation cleanup and isolated target fixture forwarding

**REQ-BB8BACD01E118A83905F-R247-01.** Existing concrete stage_rotation MUST track each initialized retained candidate member, active header, manifest and inventory separately across every fallible step. On any failure, explicitly dispose all initialized candidate and original retained read member handles/accounting, including a single temporary preflight inspection and rejected inventory insertion, even when an earlier checked settlement fails. Before possible immutable creation and successful known cleanup, check actual original fence release; failure to prove release fences the original fixture. After any possible immutable create dispatch, preserve staged physical files unchanged, fence the original fixture, and report unavailable/unresolved rather than infer rollback, absence or retry. Never change CURRENT or publish a candidate as part of refusal. No positive terminal or live rotation qualification is conferred.

**TEST-BB8BACD01E118A83905F-R247-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R247-01).** Actual preflight invalid generation, corrupt existing required member and proposed collision refuse without new target writes, known cleanup and original lock reacquisition. Real work/retained-capacity budget sweep forces refusal before creation, after candidate object, after successor header and after candidate manifest; original CURRENT/manifest/active bytes unchanged, staged remnants retained, possible-write root fenced, actual local lock disposal and zero remaining known charges. Successful existing local structural stage remains unsubmitted to CURRENT. Actual scoped local evidence separately recorded.

**REQ-BB8BACD01E118A83905F-R247-02.** Under existing default-off historical-diagnostic-drain-fixture only, stage_fresh_destination forwards an exact original ReopenInspection borrow, independently rechecked complete retained source, and exact original attempt lineage through the already existing Platform ownership edge. The returned concrete Platform local stage retains that original fence borrow until checked disposition. Only a fresh private disjoint destination with inert fixed-member namespace is permitted; no original source write, adopted existing target, target CURRENT publication, writable promotion, new dependency or production restoration authority.

**TEST-BB8BACD01E118A83905F-R247-02 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R247-02).** Fixture rejects foreign lineage and target nested inside original root before creating anything; actual exact copied member readback, selected same-attempt checks, original independent contender blocked during and after target disposal until original source disposition, zero known remaining charges. Production restoration and arbitrary hostile writer protection remain NotRun.


## Revision 248 — Distinct physical roots and paired retained custody

**REQ-BB8BACD01E118A83905F-R248-01.** Two independently captured concrete fixture roots MUST never substitute physical drain identity or retained read custody even when exact logical store/media descriptors, manifest bytes and active header are identical. Each source has its own original Platform exclusive fence, unique Resource retained-member identity, and independent original attempt provider/retention charge. A wrong-root consuming read drain disposes only its actual consumed owner and emits no positive marker. Paired member disposal leaves both original locks held; neither a foreign identity nor another attempt's charge can qualify a root. An unqualified abandonment affects the abandoned original root and its unresolved charge; a different still-retained root remains physically locked until its own checked terminal/abandonment disposition. A shared Resource ledger may fence both attempts' future work, not silently release another lock. Positive paired release still requires actual exact Core postterminal permits and independent owner settlement; no inferred source enrollment, H1 archive physical provenance, general production authority, or writable restoration.

**TEST-BB8BACD01E118A83905F-R248-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R248-01).** Two actual distinct privately provisioned namespaces deliberately carry identical store/media descriptor/manifest/header. Wrong left read-drain identity from right refuses, actual left lock releases, right remains blocked for independent contender, then exact right checked release succeeds and all known charges settle. Selected paired fixture uses same ledger and distinct attempt lineages; independent provider marker expectations match only original, retained charge comparisons and exact identity checks reject crossings; both actual lock contenders remain blocked after member drain. Without a valid Core terminal permit abandonment of left alone releases left lock while right remains blocked, original unresolved debt/root fenced; dropping right likewise fences. Integrated positive paired release evidence belongs to concrete owner-linked terminal host. Physical detached H1 archive custody remains independent; equal header or digest is not proof of original media association. Scoped actual local evidence recorded separately.


**REQ-BB8BACD01E118A83905F-R248-02.** For the separately approved closed fixture profile only, the concrete original retained ReopenInspection may enroll one fixed private provider-owned immutable archive member under Data/fixture-h1-archive, through actual fresh exclusive creation, independent exact raw digest and length, file/parent barrier observation, exact retained readback bytes and original file/root identity. Never adopt an existing equal-looking path, arbitrary caller-specified name or detached evidence as media custody. Retain the actual original member handle and charges; full original recheck includes this additional member, and capture/drain identity binds its enrollment state, digest and length before all actual members are disposed. Pre-enrollment identity cannot qualify a later enriched inspection. An uncertain possible create/readback failure fences the original fixture and preserves staged bytes; no repair or publication. Only archive bytes borrowed from this rechecked actual retained physical member may support the separately verified local fixture composition. Native does not interpret H1/B1 semantics, authenticate original historical creation, grant source authority or promote a target. Backup independently checks exact expected footer/base, typed replay and every suffix semantic obligation; the explicit fixture setup can prove local custody of the staged copy, not wider physical provenance.

**TEST-BB8BACD01E118A83905F-R248-02 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R248-02).** Actual fixed member creation with independently pinned raw digest, exact readback, full source recheck; wrong digest or foreign ledger refuse before create, duplicate enrollment refuses, stale pre-enrollment drain label mismatches, same-byte fixed existing file under separately acquired inspection refuses adoption. Same-length actual physical member mutation refuses read/recheck and positive drain, known resource charges settle and original lock disposition checked. Linked typed H1 host separately consumes the actual borrowed member and validates semantic compatibility. Scoped actual evidence recorded separately.


## Revision 249 — Exact original closed source sealed active tail

**REQ-BB8BACD01E118A83905F-R249-01.** The selected local capture_sealed_active_fixture MUST bind actual retained original ReopenInspection source, exact expected first archived sealed member bytes plus pair, length, whole sealed digest, selected manifest predecessor and expected last commit. Require complete physical framed original active extent and exact final End/prefix structure using existing physical validation; recheck actual original same retained owner and same Resource ledger before and after. Result borrows original concrete source and only re-exposes actual retained bytes after exact same-source recheck; no equivalent separately acquired root or detached digest may substitute. A header-only or torn original cannot qualify complete sealed tail. The source fixture may have grown beyond independently verified prior B1; it MUST NOT pass as a current header-only B1 observation. Backup/WAL own complete H1 footer, base relationship and typed semantic history. Original cooperative exclusive lock blocks actual contender while source proof held; no old-writer exclusion, permanent seal, source provenance or write authorization after disposition. No live End append, rotation, publication, or target identity invention. Fresh destination reconstruction remains inert numbered members and exact marker/readback, not Native CURRENT or a production reopen.

**TEST-BB8BACD01E118A83905F-R249-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R249-01).** Actual closed fixture installed whole physical framed WAL (not live append); two separately acquired equal-byte roots cannot substitute, wrong predecessor/pair/digest/last commit, foreign ledger, actual same-length mutation, header-only and torn bytes refuse. Independently linked original owner B1 and H1 typed F6/E2/H4 real exact first sealed WAL7 full bytes match actual retained source, prior header-only B1 current comparison refuses grown source, actual contender blocked until read disposition. Prior semantic stale/digest/cancel cases remain refused, known resource settlement and strict Clippy. Scoped actual local evidence separately recorded.


## Revision 250 — Fresh selected-only read-only shaped B1 layout prerequisite

**REQ-BB8BACD01E118A83905F-R250-01.** Doc79/95 mode3 read-only branch only. Require exact retained original current Native source in a closed cooperative fixture, exact header-only active, original selected metadata and CURRENT parity, selected manifest, and complete unique expected original required file roster with provider-derived physical names and bytes. Verify all roles bijectively against independently observed source, no arbitrary archive path, no forged opposite parity descriptor or predecessor manifest; preserve caller expected ordering for Backup independent canonical replay. Materialize exclusively fresh disjoint private shaped target via existing Platform ownership edge, exact actual file/dir observations and lock; retained target borrows original source. NativeReadonlyB1Layout owns no writer or ordinary reopen conversion and does not mint new StoreID/incarnation/fence authority. Actually fresh charged target readbacks must be independently comparable; full original source and complete target recheck before exposure, original source final recheck and explicit output cleanup on failure. Foreign grant refuses before mutation/latch; an original accepted source/target failure latches refusal, even if positions/bytes are restored. Foreign try_release leaves actual owner intact; known authorized cleanup settles independent target owner after any failure, no promotion. This transitional local physical layout requires original retained Native source; detached portable B1 semantic replay remains Backup-owned and detached portable physical source authority is unqualified. Durable cross-process old-writer exclusion is NOT a local lock/Store.meta copy/marker: Doc79 requires external monotonic authority record and full old I/O drain; mode3 explicitly prohibits writable relocation or promotion. No unsupported durable fence or identity policy invented.

**TEST-BB8BACD01E118A83905F-R250-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R250-01).** Actual nonempty selected generation1 physical source with both original slots and predecessor; disjoint target only selected B parity, exact selected manifest/object/header, no A or gen0 ancestor. Wrong parity/foreign lineage rejected before creation; both actual locks block contenders; two distinct charged reads of each actual member equal exact bytes. Existing target cannot be provisioned as ordinary writer. Actual source or target mutation latches refusal even after byte restoration and known cleanup settles; source/target remain physically distinct. Backup independently replays two independently obtained actual B1 rosters and compares full semantic state. Detached physical reopen and writable promotion remain NotRun. Scoped actual local evidence recorded separately.


## Revision 251 — Physically retained detached selected B1 layout

**REQ-BB8BACD01E118A83905F-R251-01.** The existing selected local fixture profile MUST accept only a fresh physically retained Platform detached archive fixture with independently expected exact raw digest, exact original attempt lineage and independently read original archive bytes. No original live database namespace or writer needed. NativeDetachedB1 borrows actual charged archive readback; Backup owns B1 wire grammar, canonical member extraction, expected footer/cut and typed semantic replay. Native verifies strictly ordered disjoint nonempty exact payload subslices of that actual backing, never an equal copy or another physically retained archive. Before materialization require independently expected StoreMeta and CurrentDescriptor, selected parity/store and exact manifest validation, one complete bijective provider-derived immutable object roster and exact header-only active WAL identity. These local Native file-role checks MUST NOT be represented as Backup semantic proof or historical provenance. Existing sealed object validation is structural; typed replay is separately owned. No fabricated opposite parity slot or predecessor manifest.

**REQ-BB8BACD01E118A83905F-R251-02.** NativeDetachedB1Layout holds the exact original detached owner borrow, original roster, expected selected metadata and independent actual Platform target. Recheck original raw digest, actual original physical bytes/namespace, exact Native roles and target before read exposure, and recheck original archive after fresh charged read. Foreign attempt refuses before latching; failed original comparison sticks even after restoration. Disposed actual target remains non-writable; source lock retained while target borrowed, checked target and source disposal independent. No ordinary NativeFence, ReopenInspection, writer/ready/publication, new identity, provider authority, durable old-writer exclusion or automatic archive adoption. Proof concerns locally staged independently pinned bytes, not their archival creation or production authenticity.

**TEST-BB8BACD01E118A83905F-R251-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R251-01 and -02).** Native selected generation1 structural role fixture with no live database; wrong digest/selected parity/foreign lineage/another retained equal-byte archive rejected before creation; actual selected-only shaped target, distinct independent fresh charged reads of actual bytes, original archive and target independent lock contenders denied until checked dispositions. Actual detached archive mutation then restoration refuses sticky; known resource charges settle. Compile-negative conversion to NativeFence. Actual nonempty canonical B1 frozen bytes, full typed semantic replay and independent point checks belong linked Backup host, not Native-only structural fixture. Scoped local evidence recorded separately.


## Revision 252 — Exact original detached archive retained through selected terminal

**REQ-BB8BACD01E118A83905F-R252-01.** The existing selected historical-diagnostic-drain-fixture MUST move the original NativeDetachedB1 into NativeRetainedDetachedB1 only after all borrowed semantic observations end, exact source/raw digest and original attempt lineage/current physical bytes recheck, and both independent charges match the attempt. The consumed transient provider charge represents only completed local transient reads; original archive file/readback/namespace/anchor and its separate retention charge are still owned, not physically closed. The retained wrapper MUST expose no new archive-byte access; exact physical recheck is permitted while lock retained. Only the original typed Core postterminal release dispatch may consume the retained charge after actual checked owner disposition. Refused mutation sticks even after restoration, foreign lineage cannot qualify or invalidate another origin, failed/abandoned disposal cannot emit positive Resource marker. No production authority, archive authenticity, ordinary open or writer qualification.

**TEST-BB8BACD01E118A83905F-R252-01 (NotRun in design; verifies REQ-BB8BACD01E118A83905F-R252-01).** Actual original detached archive under independently pinned bytes and lineage, transient Resource marker matches only original, physical lock remains held, sibling recheck refuses without latching, same-length mutation then restoration refuses, abandonment fences ledger. Static linked B1 selected host requires actual source retention through terminal, late revoke and original checked release, hidden field denied before observation. Scoped local evidence separate.

## Rev253 local relocation physical prerequisites (selected fixture only)

**REQ-BB8BACD01E118A83905F-R253-01.** Under existing default-off relocation-authority-fixture, verify_relocation_closed_source_fixture MUST compare the decoded exact current journal generation/phase/store, physical original source root, target identity, provider and active writer to the retained actual source. Require FrozenSource, NoWriter or TargetPrepared, selected manifest generation and digest, matching checkpoint catalog and policy epochs, frontier not preceding checkpoint, exact sealed active pair and whole object digest, coverage naming final End ordinal, complete F1 framing and correct End prefix, predecessor and frontier. This intentionally narrow physical check refuses alternate coverage/epoch representation and unsealed or unresolved original tails. No proof of logical outcomes, allocation completeness, old-writer exclusion, drain, authentic sealed history, or live sealing is produced.

**REQ-BB8BACD01E118A83905F-R253-02.** verify_relocation_prepared_fixture MUST compare the independently retained original source to the copied target base using exact bytes of Store.meta, both CURRENT roles, selected and older manifest, ordered required inventory and complete sealed active WAL. Require the exact current TargetPrepared record, distinct matching target endpoint, StoreID and provider; require the candidate successor manifest generation/digest/parent and active predecessor, target writer/object and zero ordinal with verified exact 64-byte F1 WAL header. Recheck actual staged members and both retained root scopes with current authority. This is verification of existing immutable stage only, never selection or publication of CURRENT, never TargetAssigned admission, never an exportable authority, rollback or old-source writer cancellation. The actual journal phase in this fixture is merely the typed local record, not independent production authority. No additional dependency or profile activation.

**TEST-BB8BACD01E118A83905F-R253-01.** Local actual fixture test constructs exact non-genesis manifest chain with physically closed WAL and independently copied target inventory; compares actual journal FrozenSource, NoWriter and TargetPrepared through process-local durable compare/append. Reject equal physical bytes under wrong root, obsolete journal generation, NoWriter as prepared, and changed successor physical header. Confirm original target CURRENT remains untouched, no successful activation and zero held Resource quantities after checked disposition. This does not test production writer authority or semantic recovery.

## Rev254 exact read-only prepared-stage reacquisition

**REQ-BB8BACD01E118A83905F-R254-01.** ReopenInspection::reopen_relocation_prepared_fixture MUST consume the newly acquired concrete target base inspection and accept only the current exact TargetPrepared journal with matching physical target endpoint. Caller supplies independently retained exact expected successor descriptor and complete manifest bytes; match actual candidate manifest and exact header-only active WAL, read the actual required inventory with checked retained custody, compare each member against its descriptor, then reuse the existing complete source/target prepared-stage recheck. The same structural candidate checker is used by initial staging and read-only reacquisition. No immutable object creation or replacement, no orphan adoption by enumeration, no CURRENT mutation, no repair/retry on missing or changed members, no source or target writer admission. This verifies present bytes in fresh local fences, not continuous inode identity since original disposition, process-restart authority, semantic recovery, nor rollback resistance.

**REQ-BB8BACD01E118A83905F-R254-02.** The selected relocation prepared check MUST preserve the original source outcome pointer and exact complete prior object membership in canonical descriptor order, adding exactly one sealed original active WAL descriptor; any substituted outcome or extra unrelated object is refused. This is an additional physical preservation requirement, not a qualification of outcome contents or semantic coverage.

**TEST-BB8BACD01E118A83905F-R254-01.** Extend the existing actual selected relocation fixture to dispose concrete source, staged target, and journal guard, then acquire new source/target fences and the exact prepared journal generation. Refuse wrong independently supplied manifest; verify successful reacquisition without CURRENT publication. Mutate the actual successor header, refuse both retained and fresh reacquisition, then remove it and refuse again with no implicit recreation. Confirm unchanged original CURRENT and zero retained resource custody after all checked dispositions. These are actual local handle reacquisitions, not a production restart or activation test. The finite test allowance is sized for repeated physical evidence checks; no runtime semantic limit changes.

## Rev255 private test integration

The existing actual process-local Native recovery fixture uses checked Native platform-owner accessors when setting up its test-only synthetic physical append. No change to recovery semantics, prepared-stage reacquisition or any ordinary writer authorization; the original physical test sequence and exact evidence remain intact.

## Rev256 independently captured exact retired physical prefix

Under the existing explicitly selected process-verification profile, ReadOnlyGenesisInspection::verify_drained_fixture MUST independently recheck the currently retained shared-lock inspection, compare its originally captured physical root/WAL identity with the opaque witness from the actual prior NativeSourceDrained using the Platform owner, validate exact prior StoreMeta and selected genesis CURRENT descriptor, expected active pair, complete current framing, and checked full actual byte extent and digest against both prior drain and independently expected full bytes. Repeat the retained-member and physical witness checks before success. Captured member descriptors are held from the original exclusive writer lifetime through fresh shared lock; a byte-identical replacement is refused. The method compares original root/WAL identities, not a reused old fence counter or current authority-journal generation; other captured namespace members are checked for exact retained physical identities and original expected bytes/descriptor, not invented new semantic authority. No lease/claim settlement, transaction replay from structural frames, production restart qualification or writer admission. An unrelated identical StoreID and bytes are never enough.

TEST: actual physically separate identical roots captured during original exclusive writer; shared reads denied until checked local drain. Independently acquire resulting shared read locks, compare each genuine prior physical receipt, refuse cross-root substitution and wrong expected bytes, refuse actual changed source bytes while retaining inspection and byte-identical replacement before fresh shared read. Settle all original capture/read custody; zero held Resource. Original volatile or durable semantic readiness remains independent.

## Rev257 original-bound physical input custody for independent terminal replay

ReadOnlyGenesisInspection::capture_drained_fixture MUST first establish the complete prior checked drain equality and actual currently held shared-read physical proof from Rev256. Its private move-only NativeDrainedRead keeps the exact original NativeSourceDrained, current concrete inspection and independently supplied expected bytes borrowed together. The source cannot be disposed while this proof remains in use. Its read method rechecks actual current physical evidence and returns only the four retained original member byte slices (Store.meta, selected CURRENT descriptor, manifest and WAL), never substitute copies from the expected input or a semantic outcome. A separate owner may perform complete typed terminal replay over these inputs and must recheck this exact proof after its processing. check_exact_source refuses different concrete inspection or different concrete prior drain, even if the observable bytes and tuple agree.

A failed recheck of an already-bound proof latches original inspection refusal; restoring bytes, changing grants or recapturing on that same owner cannot revive it. An unrelated proof substitution is refused without changing legitimate original binding. No new writer authority, replay execution, settlement, outcome promotion, persistent claim or release of resources/permissions by this proof. A returned byte view is inert data, not a future freshness guarantee.

TEST: existing actual two-root shared-read fixture now verifies all four actual member byte slices from the bound original proof; rejects foreign actual inspection/receipt; mutates and restores original WAL and proves subsequent read and recapture refuse. Independent wrong Resource ledger latches the second original proof, cannot recover by using the correct grant; all read custody settles with zero Resource held. Compile-fail controls forbid external construction and owner disposal with outstanding proof use.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-BB8BACD01E118A83905F-R257-SETTLE-01.** Doc79 SETTLE-01/03 actual independent physical custody design only: exact original append owner checked consumed, complete prior physical WAL identity and barrier/prefix, genuine original retained descriptors and current independent shared inspection of Store.meta/CURRENT, manifests/WAL/data and complete expected namespace roster; exact original physical identity and no unresolved/pending provider effect. Actual equal bytes from another root, same-byte replaced member, unknown effect, dropped owner or missing original proof refuse. Shared-read proof and exact owner drain are prerequisites, not writer grant or semantic settlement. The future independent qualified pending-private successor must take the actual original exact target native exclusive lock and under it recheck complete root/member identities/roster, metadata/CURRENT, original exact prefix/typed terminal/cut and independently authorized next preimage and owner qualification before selected admission. If relinquishing old shared lock, the post-acquisition complete current revalidation is mandatory; no assumption of continuity during lock gap. Change, substitute, overlap, stale generation/qualification, revoked policy or uncertainty keeps pending claim held/non-serving. No ordinary writable adoption, public receipt, external permanent exclusion or production power-loss qualification.
**TEST-BB8BACD01E118A83905F-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Rev258 selected exact physical settlement inventory and checked independent read disposition

For Doc79 S0–S3 physical prerequisites, NativeDrainedRead::recheck_complete_inventory MUST recheck the exact currently retained original-bound physical evidence and the independently captured complete selected genesis namespace through Platform's exact present/absent membership operation. All five captured targets (Store.meta, CURRENT.A, absent CURRENT.B, manifest0 and active WAL) and the exact original root infrastructure and directory populations are required; an unrelated extra name, missing target, replaced identity or changed original bytes refuses. Check actual original physical evidence again after complete membership. read_complete_inventory returns actual retained four member slices only while that proof is current; no semantic outcome. The original inspection latches a failed bound observation.

ReadOnlyGenesisInspection::dispose_private_settlement_fixture MUST consume only the actual original shared-read observation after current complete physical proof matches the genuine prior drained receipt and independently expected full bytes. Settle every retained member and captured target with checked accounting while the physical read lock is retained, then explicitly check release of the original Platform lock; no positive result after any prior or cleanup failure. NativePrivateReadDisposed is opaque move-only inert physical disposition of this original independent read owner and compares the full original opaque WAL identity plus media, pair, length, digest, metadata, descriptor and optional journal generation to the prior NativeSourceDrained. It is not the original counted Core/Registry claim, typed terminal, generic settlement authority, Resource proof for unrelated owners or acknowledgement of S1–S4. Ordinary discovery remains the responsibility of Core/Registry interlock.

For the distinct inert S5 physical prerequisite, verify_private_exclusive_fixture requires actual independently acquired exclusive *read-only* observation on the exact retained physical capture, original matching checked disposition and genuine prior NativeSourceDrained, full current exact prefix and complete roster again. It rejects shared observation, wrong disposition or actual alteration/extra names and latches a failed bound check. A competing lock blocks physical acquisition. release_read_observation_checked settles all read members and target captures before checked release of the selected shared/exclusive lock. This does not mint an active writer, prove typed replay/policy, adopt the pending Registry claim, or qualify StageNext or ordinary open. Unknown effect and production restart/external authority remain held.

TEST: actual private complete inventory, original shared evidence and checked lock disposal, independent exclusive read-only recheck, real contender blocked while shared/exclusive held, refusal while contender holds exclusive anchor, an actual added unrelated member before shared disposal and during exclusive recheck, sticky refusal after removal, exact prior disposition rejects equal logical different root; unchanged CURRENT and WAL, zero retained Resource. Compile-fail external disposition construction. Existing process-only and ordinary fixture semantics retained.

## Rev259 inert exclusive successor custody, selected new-store prerequisite

ReadOnlyGenesisInspection::qualify_private_successor_fixture MUST consume the exact prior NativeSourceDrained and NativePrivateReadDisposed and actual fresh exclusive read-only inspection, reject any journal-mediated same-store relocation receipt, and re-establish original opaque physical identity, complete captured exact current roster, exact original metadata/CURRENT/manifest and complete WAL bytes against the independently expected full prefix. Convert only the original Platform exclusive observation into its independently checked nonserving FixtureAppendCustody with exact original member/target resource identities; retain all existing charged observations and prior receipts in the new opaque move-only NativePrivateSuccessorCustody. No unlock/reacquire gap during this local custody conversion, no ordinary NativeFence exposure, creation or reopening of ActiveWal, no append/truncation, no new instance, ordinary writer or publication.

NativePrivateSuccessorCustody::recheck verifies the whole original current physical roster and all original retained members through the exact Platform binding; check_exact_expected additionally compares the independently retained complete expected prefix with current observed bytes. A failed check latches refusal even after physical restoration or corrected caller input. read gives only actual original four read-only retained slices after recheck. Getters give inert original drain/disposition references, not authority. Exclusive custody remains physically nonserving; the static reviewed Core/Registry/Security/Transaction owner separately binds exact pending private claim, fresh provider identity, current policy, typed original terminal and immutable next plan before any private adoption. This Native candidate is only a physical custody prerequisite, not the independently qualified private append writer required for actual StageNext. No typed proof of new owner or permission is minted here.

On qualification refusal preserve original exclusive observation until its dependent captured/read members are settled and explicit checked original lock release attempted; conversion failure returns exact original Platform observation rather than silently dropping it. On custody disposal settle all exact original retained read members and captures before the checked Platform release; failed custody cannot report affirmative successful release even when known local cleanup completes. No claim release, unknown effect settlement or writer follows.

TEST: extend actual shared/exclusive fixture with a genuine move-only conversion holding the same exclusive lock continuously; independent contender blocked before/after conversion; exact physical bytes available only through recheck. Wrong expected qualification prefix refuses with checked cleanup; extra actual member or mutated actual WAL and restored bytes, or changed independent expected prefix, latches refusal. Successful known release and failure-path release tested; CURRENT and original WAL unchanged; zero Resource held. Compile-fail conversion to NativeFence. Production authority and actual private append remain unqualified.

## Rev259 approved same physical active-WAL continuation — recovery evidence design only

**REQ-BB8BACD01E118A83905F-R259-CONT-01.** Preserve existing nonserving NativePrivateSuccessorCustody and exact original shared/exclusive observation boundary. A new selected private writable adoption must consume that exact original healthy exclusive custody with no unlock gap into distinct private capability, matching original actual prior drain and independent read disposal, complete captured original member/Resource identities, exact original root/anchor/inode and all full current raw bytes, original verified known last append/barrier/sequence and exact current semantic original terminal/census, current independently approved successor claim/policy and first exact planned operation. No new header/WriterID/manifest/CURRENT, same-store relocation mode, ordinary writer conversion, synthetic prospective image as actual effect or inferred replay success. Actual last persisted ordinal and full prefix length continue; new runtime owner does not inherit old fence, grant or rights.

**REQ-BB8BACD01E118A83905F-R259-CONT-02.** Separate current complete actual original replay from independently planned postimage. After actual exact append and separately observed actual same-file barrier under the exact original exclusive owner, re-read actual full resulting prefix and unchanged original inventory; independent complete typed replay must match original census plus exact new private terminal and planned row effects at checked new position, preserving E/H for first insert-only stage. Only exact private known stage effect may proceed under original new operation; unclear effects retain exact physical and logical debt, no new operation or ordinary release. Complete prefix, digest or F1 framing alone do not establish terminal semantics/authority. New actual effect/recovery and later public visibility remain unqualified.

**TEST-BB8BACD01E118A83905F-R259-CONT-01 (NotRun).** Actual retained original full bytes and typed terminal before adoption and full actual prefix after one exact private append/barrier; no change to original bytes/namespace, hostile extra/replace/alter/order, stale plan and policy, incomplete/unknown physical effect and replay/receipt mismatch refuse. Verify exact current original identity rather than replaying or inventing original operation. Maps to Doc79 CONT-01/03–07. All new runtime remains NotRun, existing R259 physical custody separately verified.

## Rev260 selected exact physical writable continuation and retained readback

Existing process-only read observations remain read-only; actual writable adoption and one-use exact suffix stage are visible only under separately default-off private-staging-dispatch-fixture. NativePrivateSuccessorCustody consumes actual same original exclusive heterogeneous captured roster, genuine prior original drain including known nonempty last append/barrier/prefix provenance, independent prior read disposition and valid Prepared private dispatch permit. Match actual old physical terminal frame kind Commit, old original extent/digest/pair/last ordinal and old Core media fields; fresh same target different runtime incarnation and exact new reviewed owner bound through actual same-root projection and independently retained complete basis/operation bytes. The selected physical Prepared state allocates one immutable suffix, verifies continued physical F1 frame ordinals and exact Begin/Mutation/Commit shape and independently expected terminal ordinal, and delegates exact current actual physical adoption/append/barrier to Platform. No old witness as authority or new header/manifest/CURRENT.

The selected append owner retains original members and charged postread after current exact Pending permit and actual separate barrier, compares current actual full physical image to independent expected bytes following separate typed replay, then settles exact original retained buffers before checked physical release. Failure after any possible effect stays latched; actual same-operation resolution and semantic/claim/debt owner obligations remain separate. Prior structural scan now additionally retains last observed kind for selected inert old provenance without changing ordinary PhysicalScan interface. Actual semantic owner remains Transaction/Recovery, Native structural frames do not prove a typed terminal.

TEST: physical suffix exact ordinal and required Begin/one-or-more Mutation/Commit; wrong first/last ordinal, End, incomplete suffix or empty batch refuse. Existing header-only drain produces no prior append provenance. Genuine actual old nonempty append/barrier and new selected physical write/replay host evidence is linked separately; no production/restart external authority. Doc79 CONT-01/03–07.

## Rev261 exact selected post-row recovery and checked physical retirement

Native retains actual original private row append owner and actual charged returned postimage while Core closes its selected dispatch outcome. Revalidate the distinct current Core poststage permit during Recovery or Retirement, including exact original/fresh host instance, provider/generation, operation scopes/windows/kinds/keys/digests, settlement, full reviewed basis/record, original create terminal and fresh child. Match actual new terminal physical pair, expected continued ordinal and effect-count/position checks; compare independently expected full prefix with the exact actual original returned ByteBuffer and current same-FD postimage under the same actual exclusive lock. Native owns structural and physical verification, not independent typed row semantics or security policy. No repeated effect.

Retirement alone may consume the original slot. Preflight refusal preserves the owned stage (sticky failure on actual mismatch), never makes a second request. Actual retirement retention moves the exact returned postimage backing into an independent Platform witness and preserves original roster/descriptor/identity; compute exact complete WalObject digest before consuming. Settle all prior dependent captured members, targets and full binding, then checked release the actual original private stage. On any failure no positive retirement or semantic settlement. A preflight failure retains the original stage. After taking the original stage, any checked cleanup or lock/permit uncertainty retains the exact witnessed postimage and original coordinates in caller-owned `NativePrivateRowRetirementHeld`: no affirmative retirement call follows a dependent cleanup error; explicit unresolved provider disposal is used, and only accounting cleanup (not semantic resolution) is available. A returned move-only Native row retirement witness retains exact actual new row terminal, fresh runtime selection/sequence, unchanged physical pair, length, full digest and independent observed bytes; never a writer or permission to transfer an old owner. Independently recapture a read-only exclusive original root and complete roster, compare same original descriptor identities and exact current full bytes, F1 complete Commit kind/ordinal and digest, explicitly check dependent/lock release, and latch changed evidence. No ordinary Fence creation, new header/CURRENT, publication, semantic receipt, or unknown debt release.

TEST (actual linked selected): original poststage Recovery current exact replay, retirement denied outside its phase and exact owner, single exact stage retirement with original exclusive lock checked disposal; fresh independent read-only exact original full prefix and inode recheck, changed bytes or replacement refused/sticky, competing lock refusal, retained custody checked cleanup. Raw candidate receipt construction must fail to compile. Separate execution evidence records only actual tests run.

## Rev262 exact original retired row to retained fresh nonserving read prerequisite

`retire_confirmed_for_plan` is distinct from prior `retire_confirmed` (existing signature/authority unchanged even under mixed profiles). After exact current poststage validation, independently precharge and retain the exact inert original and fresh rooted instance projections, providers/generations, original and row operation full scopes/kinds/keys/digests, prior create terminal, exact settlement/child and complete immutable reviewed basis/record. Old dispatch binding is still disposed before original actual exclusive lock is checked released. New selected binding captures no live writer permit; the host root projection lifetime cannot outlive its original host. Failed retirement does not mint this qualifier; original unresolved evidence remains separately held.

`capture_next_fixture` requires actual original qualified retired receipt and genuine current Core plan-disposition permit; validate exact retained binding and current complete expected committed prefix before acquiring the actual new exclusive original read-only lock. Consume old receipt into actual provider-owned independent newly read full original postimage and retained original inode/roster witness under the same held lock. Check the real current readback (not only retained old bytes), unchanged original pair/header, extent, digest and full complete Commit kind and exact terminal ordinal. Revalidate current actual permit and full basis after physical observation. Keep move-only actual new observation separately; no old receipt also remains. Before conversion refusal preserves original owner slot; uncertain conversion keeps original sticky-failed and checked releases only the attempted lock; failure after conversion retains sticky-failed observation in caller-owned output slot, not a positive proof. Held new observation must be rechecked under the same current exact permit before independent typed replay/disposition and its actual checked dependent backing disposal precedes the final checked unlock. No next owner creation, writable conversion, ordinary dispatch, row replay or publication, unknown debt release, or transfer of original grants.

TEST: verify exact continued physical pair/header/ordinal/length/digest and complete structural Commit versus changed/truncated/foreign/wrong ordinal; compile-negative fabricated actual read. Actual linked owner tests independently read same original inode, compare current typed replay, reject foreign/changed/replaced actual physical member and preserve ownership on failure; no effect or stale permit reuse. Exact execution evidence separate.

## Rev263 exact newly qualified next nonserving owner

A previously retained `NativePrivateNextRead` is not a new writer and its old plan-disposition permit expires. The distinct current `PrivateNextOwnerPermit` must bind the complete exact retained predecessor and original create rooted instances, provider/qualification generations, operation scopes/windows/kinds/keys/digests, original terminal, original complete reviewed basis/record and settlement. Verify actual preceding row terminal, previous physical selection, unchanged original StoreID/WAL pair/header, complete actual retained postimage length/digest/Commit ordinal and current same-inode complete roster under the still-held original exclusive lock. Independently precharge a fresh inert exact host-root projection and full next-operation record/kind/key; bind validated fresh independent same selected provider, strictly newer runtime incarnation, qualification generation, fresh child sequence, exact next scope/request digest and exact reviewed remaining census. The new runtime fence coordinate is distinct from the old physical WAL identity; first prospective ordinal is checked previous Commit ordinal plus one, expected offset exact prior full byte length. No arbitrary count limit, no inferred new request from bytes alone.

Consume the actual prior selected observation into Platform next read-only custody without releasing the same original anchor lock, and independently recheck exact full current actual bytes plus new permit and retained exact preimages. Preflight refusal keeps original slot; failed conversion returns its exact old owner (sticky failure), releases only newly charged binding; postconversion failure retains new sticky-failed owner slot for checked disposition, never a positive proof. Checked successful disposition settles both logical binding backings plus actual original and fresh physical members before checked release. Failed dependency settlement or any sticky prior recheck invokes explicitly unresolved Platform disposition (never ordinary affirmative release), leaving the exact Core claim unresolved even after physical accounting/lock cleanup. Native owns only physical and exact owner-scope prerequisites; Transaction independently checks canonical future suffix and Security current policy. No second append, new physical FD, ordinary writer, old grant replay, header/CURRENT change, public receipt, production authority or semantic completion. New permit exact recheck required before use, old stale permit cannot qualify.

TEST: raw next owner fabrication and conversion to writable owner compile-negative; actual integrated selected next owner with exact earlier original create/row retirement, genuine fresh permit, held competing exclusion, independent actual complete prior image and exact next intended offset/ordinal. Stale/foreign/mutated/restored or wrong next identity refusal and no second effect, checked cleanup. Record exact separately run evidence; no production qualification.

## Rev264 actual next exact second private same-WAL append

`NativePrivateNextCustody::prepare_next_append` requires genuine current Prepared next-dispatch permit, exact retained original create and prior committed row rooted identities/providers/generations and complete reviewed basis/record, current independently qualified fresh owner and exact next record/kind/key/scope/digest/census and continued ordinal. Bind separate dispatch AttemptLineage to exact actual grant (both current permit and captured lineage), previous selected physical scope and fresh exact selection. Check actual complete preceding prefix against independently expected bytes, same original unchanged physical pair/header/extent/digest and preceding Commit ordinal under retained original exclusive lock. Check exact prospective suffix contiguous physical Begin, nonempty ordered Mutation frames and Commit at checked expected terminal ordinal and checked nonoverlapping end. Platform consumes same held custody into qualified provider-only exact original-inode read/write descriptor and immutable charged selected suffix; no creation, truncation, ordinary writer or write during Prepared. Preflight refusal or adoption failure keeps exact original slot; postadoption failure retains sticky failed output for checked disposition.

Only distinct current DispatchPending permit and captured exact dispatch lineage authorize the selected actual single append, actual separate same-FD barrier, and independent new actual full readback. Recheck complete exact prior prefix physical coordinates/bytes (Platform compares exact actual old prefix and same inode; Native additionally compares prior structural Commit ordinal/digest/header) and full actual F1 complete Commit count/terminal ordinal. Retain actual charged readback despite failure. Independent Transaction replay owns exact semantic row result; compare independent expected full result and original actual returned backing, exact same physical current complete bytes and same permit after replay. No success solely from a write/barrier or expected candidate. No second callback/effect on the same stage; a known no-submission path remains distinguishable from possible effect. Any uncertain post-effect, missing independently confirmed recheck, sticky failure or dependent cleanup error invokes explicitly unresolved Platform disposition, no affirmative semantic/physical completion or next owner. Accounting cleanup and actual lock release alone do not settle the Core claim; unknown stays held. No ordinary/public receipt, PublishImport, third owner, or production authority. Current exact source selection fixture continues prior row ordinal 6 to second batch 7–9 (general checked physical extent, no arbitrary semantic limit).

TEST: actual integrated selected second private row append, separate barrier, exact full independent typed replay, continued original pair/offset/ordinal and no source or CURRENT mutation; pre-effect no-write vs stale/revoked/foreign or repeated effect, changed prefix/replacement/unknown refusal and checked cleanup. Raw stage fabrication and conversion to general writable owner compile-negative. Record exact execution outcomes separately; no production qualification.
