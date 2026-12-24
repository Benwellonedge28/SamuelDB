---
document_id: "SDB-DOC-D37FBCC788F7CB96E063"
title: "Rust contract: crates/samueldb-storage-native/src/file.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 229
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/file.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/file.contract.md"
implementation_path: "crates/samueldb-storage-native/src/file.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D37FBCC788F7CB96E063-813FFB0E44","REQ-D37FBCC788F7CB96E063-6D2BA34116","REQ-D37FBCC788F7CB96E063-R151-01","REQ-D37FBCC788F7CB96E063-R151-02","REQ-D37FBCC788F7CB96E063-R159-01","REQ-D37FBCC788F7CB96E063-R160-01","REQ-D37FBCC788F7CB96E063-R161-01","REQ-D37FBCC788F7CB96E063-R162-01","REQ-D37FBCC788F7CB96E063-R224-01","REQ-D37FBCC788F7CB96E063-R226-01","REQ-D37FBCC788F7CB96E063-R227-01","REQ-D37FBCC788F7CB96E063-R228-01","REQ-D37FBCC788F7CB96E063-R229-01"]
test_ids: ["TEST-D37FBCC788F7CB96E063-A2E94225D0","TEST-D37FBCC788F7CB96E063-FEAEA5B23F","TEST-D37FBCC788F7CB96E063-3C46EDE415","TEST-D37FBCC788F7CB96E063-R151-01","TEST-D37FBCC788F7CB96E063-R151-02","TEST-D37FBCC788F7CB96E063-R159-01","TEST-D37FBCC788F7CB96E063-R160-01","TEST-D37FBCC788F7CB96E063-R161-01","TEST-D37FBCC788F7CB96E063-R162-01","TEST-D37FBCC788F7CB96E063-R224-01","TEST-D37FBCC788F7CB96E063-R226-01","TEST-D37FBCC788F7CB96E063-R227-01","TEST-D37FBCC788F7CB96E063-R228-01","TEST-D37FBCC788F7CB96E063-R229-01"]
referenced_requirement_ids: ["F09","F10","F22"]
prior_document_sha256: "02635ae96209c98885ce2cf411d55e4c7d068b9b74ea7ef4c2394a017ef2ed36"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "67718b20489649d4990525496e78a16e5651e67b1733a04a6227b6b6e41eed2b"
paired_requirement_tests: [{"requirement":"REQ-D37FBCC788F7CB96E063-R151-01","test":"TEST-D37FBCC788F7CB96E063-R151-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R151-02","test":"TEST-D37FBCC788F7CB96E063-R151-02","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R159-01","test":"TEST-D37FBCC788F7CB96E063-R159-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R160-01","test":"TEST-D37FBCC788F7CB96E063-R160-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R161-01","test":"TEST-D37FBCC788F7CB96E063-R161-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R162-01","test":"TEST-D37FBCC788F7CB96E063-R162-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R224-01","test":"TEST-D37FBCC788F7CB96E063-R224-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R226-01","test":"TEST-D37FBCC788F7CB96E063-R226-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R227-01","test":"TEST-D37FBCC788F7CB96E063-R227-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R228-01","test":"TEST-D37FBCC788F7CB96E063-R228-01","status":"NotRun"},{"requirement":"REQ-D37FBCC788F7CB96E063-R229-01","test":"TEST-D37FBCC788F7CB96E063-R229-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/file.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/file.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved root handle and generated object identity produce a scoped file handle.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use safe root-relative operations and revalidate identity before positioned access; never follow paths outside the root.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PermissionDenied or Corrupt refuses an escaped path or unexpected object identity.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Present a substituted path outside the approved scope; no bytes are read or written.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Verify reopened names against exact parent and immutable file identity; same basename but substituted volume/object cannot satisfy old data barrier or membership verification. Preserve original identity for diagnostics.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Qualified file open receives independently trusted root capability and expected scoped object reference. Derive only the authorized relative lookup, open using qualified provider primitives, then verify exact identity at handle boundary before positioned operations. Close unqualified handles without touching mutable bytes. Fixture correct-looking replacement at same path but different object identity fails, irrespective of file length.

## Paired interface R091 · H02

[Integration rule H02](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h02) · [Counterpart](../../../crates/samueldb-storage-native/src/page_id.contract.md).

H02 consumer of storage-native/src/page_id: use qualified root-relative open with exact expected identity, qualify the returned handle before positioned access, then bind ownership to that handle rather than performing a new pathname lookup on use. Failed qualification closes the candidate without destructive fallback. Fixture replacement path matches expected spelling and length yet differs in incarnation/digest: refuse it and do not search a directory for a substitute.

## Implementation acceptance R094-STORAGE-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OPEN-BOUND: qualify trusted root and expected relative member reference, acquire actual handle, then verify scope/identity before enabling read or write. Inject replacement after name resolution but before handle verification; reject the substituted handle, close its resources, and leave original ownership and namespace unchanged. Qualified opening of the original preserves its own identity across subsequent pathname change, without permitting a new path-based effect.

## End-to-end schedule R100-S03-2

[Implementation schedule S03](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s03) · [Step 1](../../../crates/samueldb-storage-native/src/page_id.contract.md#end-to-end-schedule-r100-s03-1) · [Step 3](../../../crates/samueldb-storage-native/src/checksum.contract.md#end-to-end-schedule-r100-s03-3). Documentary acceptance only; not executed.

S03 handle binding, phase 2: after expected lookup but before safe root-relative open, replace occupant under the same path, same length and valid local framing. Verify actual expected identity on acquired handle; mismatched handle closes without reading or touching mutable state, rather than checking path text or retrying on newest file. Control matching qualified handle proceeds. Drain failed candidate opener resources while keeping only actual selected reference dependencies.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: in qualified native filesystem target script a location swap between root-relative lookup and handle verification. Record capability scope and actual object/handle identity without exposing rows. Compare independent expected descriptor to same-length swapped bytes carrying valid framing. Any positioned effect on substituted handle, guessed file-path fallback or unclosed failed private handle is a blocker; matching control reads under its exact scope.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume platform-owned qualified root-relative handles and storage-api operation scope before exposing native positioned object access. Derive exact object lookup from already qualified identity and verify acquired handle prior to effects; retain use scope through I/O. A name match cannot replace independently expected identity, and missing whole-path confinement or barrier semantics makes the durable native profile unavailable, not an excuse to use raw backends.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: verified expected capability-relative handle may permit bounded physical reads/writes under its scoped grant; replaced path with wrong immutable identity is no-effect refusal before access. If mutation may be submitted and provider result unknown, close drained local handles without deleting replacement or classifying effect absent. Owning resolver uses original object/operation proof, never same name, file length or re-opened current handle alone.

## Master clause reconciliation R117 M12-005

[Pinned master clause M12-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L615-L615) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-005). Reviewed-partial; design only, runtime NotRun.

A failed scoped read followed by reopening is two distinct qualified file accesses; don't combine a prefix from the old handle with a suffix from a newly opened path unless the same exact expected immutable object and permitted positioned-read continuity are re-established. If provider cannot prove continuity, restart approved bounded verification from its defined boundary, not a guessed byte offset. A changed identity is refusal, not failover to a readable generation.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic local D1C native file operations require scoped Safe Rust root-relative identity/containment, qualified handle and exact media operation proofs. Readable bytes alone may support bounded diagnostic observation, not writer eligibility. Failure to prove containment or byte/directory barrier stops mutation activation; preserve unresolved owner evidence and clean only unadopted inspected handles.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: use approved platform bounded root-relative handle and storage-api expected physical identity; native member lookup stays inside provider side. Do not import recovery to select an earlier root or transaction to arbitrate file outcomes. If race-free containment, handle identity, or named barrier cannot be proved, deny the affected qualified operation, preserving uncertain original evidence instead of opening alternative paths.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-ROOT-REPLACE, NotRun: authorized root-relative lookup and returned handle are independently measured; fixture swaps same-size candidate object at same path between lookup and handle acceptance. Reviewer compares expected immutable identity and observed handle operations; wrong incarnation must refuse before scoped positioned effect. No safe-Rust portability claim until exact provider target proves path confinement and handle binding, not payload parity alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D37FBCC788F7CB96E063-813FFB0E44 | 12 | requirement_group |
| REQ-D37FBCC788F7CB96E063-6D2BA34116 | 17 | requirement_group |
| TEST-D37FBCC788F7CB96E063-A2E94225D0 | 22 | evidence_group |
| TEST-D37FBCC788F7CB96E063-FEAEA5B23F | 55 | evidence_group |
| TEST-D37FBCC788F7CB96E063-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Authorized provisioned root capability plus independently expected immutable identity and access role yield one verified root-relative handle; native file facade controls actual qualified physical opens, never path-derived identity.

Controlling and related design paths: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [io.contract.md](io.contract.md).

### Normative behaviour and paired verification

**REQ-D37FBCC788F7CB96E063-R151-01.** MUST require an admitted provider/root tuple and safe root-relative operations; reject aliases, symlink/outside-root or same-path changed identity before positioned access. D1C controlling spelling Store.meta and stable lock anchor supersede earlier generic examples.

**TEST-D37FBCC788F7CB96E063-R151-01 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R151-01).** Swap same-size obj member at original name after lookup; handle identity differs. Require no reads/writes to replacement and no alternative path fallback; valid original identity control may proceed (NotRun).

**REQ-D37FBCC788F7CB96E063-R151-02.** MUST acquire and retain the qualified stable lock object before writable validation/mutation; never delete, replace or rename live lock anchor. On loss of lease proof fence new mutation, preserve original unknown operation and drain or prove no further effect before releasing handle.

**TEST-D37FBCC788F7CB96E063-R151-02 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R151-02).** Open writer W then attempt contention W2; Busy. Replace lock-name alias or invalidate W proof while operation pending; new writes blocked, no guessed new anchor, drain/resolve original operation before another writer receives ownership (NotRun).

### Applicability and open decisions

D1C private synthetic native root only; no G1-V filesystem and no protected plaintext fallback; platform owns safe OS primitives.

**Open before D4:** Qualified race-free containment, safe advisory lock support, actual mount/device provenance and barrier proof remain target-specific; no unsafe FFI permitted.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-D37FBCC788F7CB96E063-R159-01.** Native file ownership MUST invalidate queued work before it enters the provider after fence loss, while retaining in-flight authority until proven drained; never reopen a queued relative path under the next fence.

**TEST-D37FBCC788F7CB96E063-R159-01 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R159-01).** NotRun: Pause one operation before provider admission and another after submission; revoke fence. The first never reaches the provider and the second retains its original evidence slot until resolved.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-D37FBCC788F7CB96E063-R160-01.** Native staging MUST create fresh immutable objects without replacement, and slot replacement MUST be restricted to the admitted root parent with exact target proof. The active lock anchor cannot be renamed, replaced, or deleted.

**TEST-D37FBCC788F7CB96E063-R160-01 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R160-01).** NotRun: Create an existing immutable object then attempt to stage its duplicate name and a candidate slot from a different parent. Both refuse before replacement; unrelated lock object remains unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Root-relative identity, private staging and stable lock already scoped; ensure exact phase of queued versus already-entered I/O is test-visible on takeover. Clarification applies to the proposed synthetic D1C-ID1 profile only; no new formats or changes to mode1/2 or G1-V.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-D37FBCC788F7CB96E063-R161-01.** Native file owner MUST refuse stale queued mutating work before provider entry while retaining the old live lock/handles through submitted I/O until drained or positively proved unable to affect the old root. An identically named new active WAL, even when root-relative and same-parent, MUST NOT receive old queued or delayed I/O via reopen.

**TEST-D37FBCC788F7CB96E063-R161-01 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R161-01).** NotRun: Queue old-generation reserve write Q and submit S; fence loss occurs. Q never enters native I/O; S remains held until proved drained and new writer does not adopt either locator from pathname equality. Verify lock anchor unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Staged files MUST be bounded, isolated and owned by the inspection operation; on refusal or cancellation clean up only positively identified private artifacts, preserving all source bytes and independently retained evidence. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-D37FBCC788F7CB96E063-R162-01.** Staged files MUST be bounded, isolated and owned by the inspection operation; on refusal or cancellation clean up only positively identified private artifacts, preserving all source bytes and independently retained evidence.

**TEST-D37FBCC788F7CB96E063-R162-01 (NotRun; verifies REQ-D37FBCC788F7CB96E063-R162-01).** Inject a member path alias of source file and cancel mid-copy; reject alias, remove only confirmed staging artifacts, and compare original source bytes unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-D37FBCC788F7CB96E063-R224-01.** Mode3 Store.meta exact 68 bytes and CURRENT descriptor exact 100 bytes including immutable mask 7, mode3 and little-endian CRC. Actual fresh closed root and independent provider16/Core fingerprint mapping, one original active WAL header and one Core identity bind, content plus parent barrier. Clean genesis structural manifest physically published only under fresh unbound fixture, exact initial WAL header extent and owner-relative slot. No arbitrary existing root or logical Ready; non-genesis publication held pending independent required-member/outcome/history closure.

**TEST-D37FBCC788F7CB96E063-R224-01 (verifies REQ-D37FBCC788F7CB96E063-R224-01).** Actual exclusive private fixture creates Store.meta, WAL, man-0 and CURRENT.A, validates original bytes, rejects wrong profiles/CRC, duplicate manifest publication and stale selection. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Rev226 — exact physical retirement and reinspection

**REQ-D37FBCC788F7CB96E063-R226-01.** Retirement consumes NativeObject from exact active NativeFence, irrevocably closes that native append cell before remaining fallible checks and prevents a second active object even after failure. Pending unresolved native append fences uncertainty. Verify complete physical F1 framing, actual header writer/object, exact complete bytes and original physical digest and same current platform root. The RetiredNativeWal is read-only, not semantic End or rotation authorization.

**TEST-D37FBCC788F7CB96E063-R226-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R226-01).** Actual closed private fixture consumes sole active handle, verifies exact header and digest, live recheck, denies successor in same retired cell, settles resources; no writable exception. Actual execution evidence is held separately.


## Rev227 — original durable host identity and post-barrier reinspection

**REQ-D37FBCC788F7CB96E063-R227-01.** NativeFence retains at most one exact private last-successful original barrier origin; invalidate before a new submission may occur. No positive proof from offset or sequence alone, pending/uncertain remains fenced, and native single active/retired cell stays unchanged.

**TEST-D37FBCC788F7CB96E063-R227-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R227-01).** Actual append then independently checked barrier with exact written-prefix verification, negative mismatched sequence and bytes, no submission before barrier; checked owner evidence not logical completion. Actual execution evidence is recorded separately.


## Rev228 — actual genesis anchor and first physical reserve

**REQ-D37FBCC788F7CB96E063-R228-01.** NativeFence retains private exact genesis anchor only after original actual clean-generation-zero immutable manifest publication and exact same-parent CURRENT.A replacement/barrier; retain exact file identity copies (no raw supplied flag), original bootstrap receipt. Reinspect exact actual Store.meta, selected slot and manifest bytes, active WAL header and same native owner, originally absent B remains absent. Failure after possible slot publication fences uncertainty, never implies clean retry. Retain anchor across same live fixture append cell, not mutable root truth or generic writable reopen.

**TEST-D37FBCC788F7CB96E063-R228-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R228-01).** Actual fixture denies unqualified bootstrap before publication, confirms exact physical genesis, independently corrupts same-length Store.meta, manifest and CURRENT and verifies refusal, rejects occupied B, separately verifies old scope and retirement. Actual execution evidence is separate.


## Rev229 — exact original uncertainty fencing

**REQ-D37FBCC788F7CB96E063-R229-01.** NativeFence retains exact last possible original submission coordinates independently of last successful barrier, clearing last-possible on known no-submission after checked disposal only. It records last possible before synchronous possible submission. Provider uncertainty disposal irrevocably fences same original closed fixture root, invalidates positive latest barrier authority and retains pending original information rather than treating unknown as absence. No retry or successor authority.

**TEST-D37FBCC788F7CB96E063-R229-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R229-01).** Actual selected Native fixture invokes uncertainty fence after real append and original file barrier, denies repeated active/read/another sequence and re-acquire; prior native genesis/retirement profiles unchanged. Actual execution evidence is separate.


## Rev231 — exact live read-side confirmed prefix

**REQ-D37FBCC788F7CB96E063-R231-01.** The retained private native fence stores an inert complete WAL-object digest from the exact original successful written-prefix comparison, only after actual original file barrier and current original reinspection. It MUST clear this digest before possible subsequent submission and uncertainty fencing; a repeat original comparison MUST NOT replace it with different bytes. This witness has no logical status, carries no new allocation, and MUST NOT survive root/fence retirement or actual namespace failure as positive evidence.

**TEST-D37FBCC788F7CB96E063-R231-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R231-01).** Actual retained-root readback after an original append compares original digest and exact extent; same-length replacement bytes cannot refresh the prior digest. Prior fixture uncertainty controls remain. Actual execution evidence is recorded separately.


## Rev232 — original-confirmed physical retirement

**REQ-D37FBCC788F7CB96E063-R232-01.** For the exact never-submitted original cell, only the 64-byte actual original header may be structurally retired. Once any native append sequence is used, retirement requires the retained original successful barrier coordinates, matching last possible original sequence, exact currently retained media/physical object/witness/extent and complete prior verified WAL-object digest, plus current original genesis anchor. A caller-supplied complete framing or recomputed digest after possible byte substitution is insufficient. Accepting the original handle irreversibly closes admission before remaining fallible validation. Clear active capability and positive digest on every consumed outcome. A failure fences the original physical root instead of producing false positive retirement; no semantic End or successor publication follows.

**TEST-D37FBCC788F7CB96E063-R232-01 (NotRun in design; verifies REQ-D37FBCC788F7CB96E063-R232-01).** Actual closed native fixture retires exact original confirmed append; rejects substituted same-length physically valid frame (CRC recomputed), barrier without original full written-prefix check, external never-submitted extension and newly occupied original absent parity. Every failure consumes local append cell and prevents same-root reacquisition; original bytes and CURRENT remain unmodified by retirement. Actual execution evidence is separate.

## Rev255 checked disposal of original physical append owner

The sole original NativeFence retains its Platform Fence in private optional custody, accessible only via checked private borrows while owned. No ordinary method can take the Platform owner. The existing Native pending-Drop fence remains: any pending Native append poisons the still-retained Platform owner. The successful consuming path takes the Platform Fence only after original object consumption and checked retirement; no panic or unchecked extraction.

The private staging drain MUST verify the actual original bootstrap/manifest/CURRENT and WAL anchor, consume the exact object through the existing retire_active_wal original barrier and exact confirmed prefix verification, independently recheck the retained retired WAL, dispose its read member and charged custody, then consume the exact Platform Fence through its checked read release. A refusal consumes original handles and holds the physical cell unresolved; no replacement, guessed terminal, replay, receipt or writer admission. The cleanup grant can be separate from the earlier append lineage; the original concrete object and actual established barrier/extent/digest remain mandatory. Caller composed Core/Transaction cleanup independently authorizes logical retirement; this component does not determine it.

The NativeSourceDrained result is move-only inert local physical-disposition evidence with original media, pair, checked length, digest and optional local authority generation. It cannot mint any new handle, terminal meaning, Ready, permanent writer exclusion or durability promise.

TEST: actual clean private staging genesis drain succeeds and contender cannot acquire its lock until disposal; wrong expected prefix and changed actual bytes both refuse and poison original local cell, no CURRENT change, exact Resource held zero after checked disposition. Compile-fail control refuses direct construction of the returned value. Actual nonempty append/terminal composition must be verified by the separate owner host.

## Rev256 retained original physical coordinates for independent read-only verification

In the existing explicitly selected process-verification profile, NativeSourceDrained MUST additionally retain private inert original Platform WalWitness, original checked StoreMeta and selected genesis CurrentDescriptor from the same consumed NativeFence. Capture witness before object consumption, retain original checked genesis descriptor only from that owner, and return these internal fields only after the already-required original object/member checked disposition and lock release. No new resource custody or opened handle is returned. The private fields permit comparison to an independently established read-only capture; they are not continuous physical retention, production freshness, global writer exclusion or reopen authority.

## Rev259 approved exact private WAL continuation — physical owner design only

**REQ-D37FBCC788F7CB96E063-R259-CONT-01.** The future selected fresh new-store private continuation MUST preserve exact original physical StoreID namespace/anchor, existing active WAL writer/object/header and original complete known prefix. Extend successful original retirement capture to retain inert exact old last acknowledged append + matching last-possible sequence, original dispatch/attempt coordinates, offset/end, physical witness, original separately verified same-file barrier and exact complete prefix digest before disabling the old cell. This augments prior NativeSourceDrained only after actual original checks; never reconstruct success from bytes or revive the old R231 live positive digest/fence. Original old owner remains irreversibly non-serving. Shared-read disposition and renewed exclusive capture must verify the full original prefix and roster independently. Unknown prior effect, incomplete provenance or unclosed batch/reservation prevents writable adoption.

**REQ-D37FBCC788F7CB96E063-R259-CONT-02.** A distinct selected private append owner may consume only actual independently qualified exclusive original custody under fresh exact private runtime claim/instance/provider/fence and typed current authorization/plan. Platform alone independently reopens the captured exact existing original WAL as read/write under the SAME retained exclusive lock with verified current inode/namespace/parent and complete bytes, no create/truncate/O_APPEND. No NativeFence::fresh, fabricated GenesisAnchor/old operation receipts, ordinary ActiveWal/NativePort conversion, WAL header/file/WriterID replacement or CURRENT/manifest/Store.meta mutation. Same physical writer/object identity is not old runtime write authority; preserve current physical ordinal and separately anchor fresh checked runtime sequence to actual old last known sequence/extent. This is approved design only, no actual writable capability yet.

**TEST-D37FBCC788F7CB96E063-R259-CONT-01 (NotRun).** Actual original append/barrier provenance, same original exclusive lock across adoption, contender blocked, wrong/changed/foreign/replaced root/WAL and stale prior owner refused, unchanged header and genesis inventory; actual known failure/no action or original unresolved custody, no ordinary writer. Maps to Doc79 CONT-01/03/04.

## Rev260 exact original append provenance capture

The original checked Native retirement now retains selected-process inert NativePriorAppendProvenance from the actual old last-successful and matching last-possible Origin before the retired cell clears live state, only with the original positively verified complete prefix digest and checked old sequence. Capture original media/physical WalWitness, extent, actual attempt/dispatch and physical sequence, exact digest and independently physically scanned last complete frame kind/ordinal. No provenance for never-submitted header-only cell. Successfully consumed old append/read/lock custody remains mandatory before returning original drain. No old identity gives new authorization. Native admission and subsequent physical evidence use this genuine opaque prior proof; no guessed sequence or barrier from valid-looking bytes. Doc79 CONT-01/03/04, actual linked nonempty evidence separately; ordinary writer semantics unchanged.
