---
document_id: "SDB-DOC-25AF52E8F0F83DC3B413"
title: "Rust contract: crates/samueldb-storage-native/src/io.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/io.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/io.contract.md"
implementation_path: "crates/samueldb-storage-native/src/io.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-25AF52E8F0F83DC3B413-9E73E878F3","REQ-25AF52E8F0F83DC3B413-53D0C7ED15","REQ-25AF52E8F0F83DC3B413-R151-01","REQ-25AF52E8F0F83DC3B413-R151-02","REQ-25AF52E8F0F83DC3B413-R159-01","REQ-25AF52E8F0F83DC3B413-R160-01","REQ-25AF52E8F0F83DC3B413-R162-01","REQ-25AF52E8F0F83DC3B413-R224-01","REQ-25AF52E8F0F83DC3B413-R225-01","REQ-25AF52E8F0F83DC3B413-R227-01","REQ-25AF52E8F0F83DC3B413-R228-01","REQ-25AF52E8F0F83DC3B413-R229-01"]
test_ids: ["TEST-25AF52E8F0F83DC3B413-2B1D6194EB","TEST-25AF52E8F0F83DC3B413-8DBAC4B228","TEST-25AF52E8F0F83DC3B413-36E14C9B42","TEST-25AF52E8F0F83DC3B413-R151-01","TEST-25AF52E8F0F83DC3B413-R151-02","TEST-25AF52E8F0F83DC3B413-R159-01","TEST-25AF52E8F0F83DC3B413-R160-01","TEST-25AF52E8F0F83DC3B413-R162-01","TEST-25AF52E8F0F83DC3B413-R224-01","TEST-25AF52E8F0F83DC3B413-R225-01","TEST-25AF52E8F0F83DC3B413-R227-01","TEST-25AF52E8F0F83DC3B413-R228-01","TEST-25AF52E8F0F83DC3B413-R229-01"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "e7b59c42218ff78f341d2409c820af355f0ff3a166a1411f3c222c0f16fdfea3"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ac8c71dec5995b5a379224f47dec53131f2d99b48368d8bc28ab1c167cf2badf"
paired_requirement_tests: [{"requirement":"REQ-25AF52E8F0F83DC3B413-R151-01","test":"TEST-25AF52E8F0F83DC3B413-R151-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R151-02","test":"TEST-25AF52E8F0F83DC3B413-R151-02","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R159-01","test":"TEST-25AF52E8F0F83DC3B413-R159-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R160-01","test":"TEST-25AF52E8F0F83DC3B413-R160-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R162-01","test":"TEST-25AF52E8F0F83DC3B413-R162-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R224-01","test":"TEST-25AF52E8F0F83DC3B413-R224-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R225-01","test":"TEST-25AF52E8F0F83DC3B413-R225-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R227-01","test":"TEST-25AF52E8F0F83DC3B413-R227-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R228-01","test":"TEST-25AF52E8F0F83DC3B413-R228-01","status":"NotRun"},{"requirement":"REQ-25AF52E8F0F83DC3B413-R229-01","test":"TEST-25AF52E8F0F83DC3B413-R229-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/io.rs

**Revision 019 D1C seam:** Never replace a live lock anchor or continue after losing lease proof. Distinguish known partial progress from ambiguous terminal I/O and bind namespace barriers to the actual containing directory. [Provider behavior](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/io.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped object, checked offset and bytes produce positioned transfer and barrier evidence.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Continue only positively verified short progress on the same qualified handle and known offset. Separate file and namespace/directory barriers; unresolved writes cannot be blindly retried.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
IoUnavailable or OutcomeUnknown never promotes an uncertain barrier to durable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject a short write and failed directory sync; candidate root stays unqualified.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C qualified physical operations (R061)

The port accepts a still-admitted exclusive writer lease with exact provider/root/writer incarnation and fence plus an owned bounded append range. Return physical progress and a scoped barrier witness, not a commit result. Append may be short; reads returning only a prefix of a required object are not successful object reads. File barrier covers only the exact immutable member and confirmed prefix, and namespace/parent-directory barrier covers the named replacement in that qualified root; neither can silently substitute for the other. Old fenced I/O must be unable to modify the active root before another writer admits. Failed/uncertain sync fences writes without guaranteeing no bytes reached medium. Test readable complete terminal with failed sync: no success; matching witnessed recovery can later resolve the original operation.

Exact-range reads/writes check offset≤total then len≤total−offset before host narrowing. Loop only positively verified short progress on the same qualified handle. Zero progress before end is incomplete, not success; an uncertain write offset never automatically retries. Fixture expected 8-byte read 3+5 verifies, 3+0 refuses; namespace barrier failure after replace permits no publication proof.

## Verified WAL and checkpoint replay boundaries (R079)

A qualified short read advances only the proven positive byte count on same handle. Uncertain write offset/effect cannot be transparently retried; reconcile pinned lineage or quarantine rather than guessing continuation.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-044](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-044), [M12-046](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-046).

Record optional measurements per qualified backend and operation class: positioned transfer, short progress, file barrier and namespace barrier separately. Report admitted count and finish/uncertain categories and preserve queueing distinction; an unresolved barrier is not a fast successful write. No profile is promoted based on timing when required correctness evidence remains missing.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input scoped positioned transfer and applicable provider grant; output positively confirmed progress with original offset or unresolved operation evidence. Check offset-plus-size before access; only advance by confirmed bytes under the same verified handle and do not translate ambiguous results into zero progress. Release buffers when scoped I/O drains, retaining authority/retirement pins if uncertain. Fixture short confirmed prefix followed by exact completion works; zero-progress or lost-position completion cannot be called a complete write.

## Paired interface R089 · S02

[Integration rule S02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s02) · [Counterpart](../../../crates/samueldb-wal/src/flush.contract.md).

S02 producer to wal/src/flush: qualified provider returns precise positively covered byte extent bound to handle/object/incarnation and barrier operation kind, or unresolved evidence; don't translate loss into a successful range. Thread any protected I/O lease through receipt delivery or drain, and clear only private buffers on timeout. Fixture sync covers bytes through x while later terminal needs x+1: report only x even if both bytes are now locally readable.

## Implementation acceptance R095-STORAGE-17

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PROGRESS-PROVENANCE: a repeated short-write test first confirms k bytes under one exact handle, then injects a closed/reopened handle before completion. Continue only with proved scope/offset under originally qualified transfer semantics; refusal or uncertainty keeps operation protected without claiming bytes after k. Positively verified short progress on original valid handle may continue normally. Drain private buffers but preserve unresolved effect identity.

## End-to-end schedule R098-S08-1

[Implementation schedule S08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s08) · [Step 2](../../../crates/samueldb-storage-api/src/error.contract.md#end-to-end-schedule-r098-s08-2) · [Step 3](../../../crates/samueldb-recovery/src/undo.contract.md#end-to-end-schedule-r098-s08-3). Documentary acceptance only; not executed.

S08 uncertain progress, phase 1: under qualified native handle attempt bounded write of N bytes, confirm k, then simulate loss on final provider response. Confirmed prefix stays k until exact result resolves; no retry at guessed offset or continued use under replaced handle. Control same positively verified handle continues only at original expected offset plus k. Drain transient buffers without freeing ownership of uncertain extent.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: qualify the existing positioned native I/O provider before building its synthetic D1C fault target. Instrument object/handle identity, checked start, requested and proved byte counts, barrier kind and scope. Independently script a short write followed by moved handle or lost reply; only original scoped confirmed progress appears. Any continue at guessed offset, duplicate write, inferred directory barrier or premature ownership release is no-go.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require qualified platform handle with exact positioned and file/namespace operations, plus StoragePort scope and checked resource extent before native transfer. Report proved prefix or uncertain outcome to the same handle owner; independent barriers retain separate evidence. Never guess progress from file length or redirect to a substitute path; unqualified platform target returns unsupported rather than unsafe/FFI emulation.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Confirmed short progress permits only bounded continuation at exact proved next offset on the same qualified scoped handle. Lost progress proof after write means physical extent and original attempt stay unresolved; the owning publication/transaction resolver, not provider retry, decides next effects. Pre-I/O denial closes private handle and grants without changing selected object. Never infer prefix from file length, or parent barrier from file barrier.

## Master clause reconciliation R118 M12-012

[Pinned master clause M12-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L622-L622) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m12-012). Reviewed-partial; design only, runtime NotRun.

A qualified file-data and parent-namespace durability pair may prove publication only for the same authorized installed identity, not merely the same pathname. When another handle replaces that name between operations, require independent exact authority/result verification; do not attach the parent's later proof to an earlier file barrier by naming coincidence. A successful local write remains physical progress until all required scoped durability facts match.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C positioned physical work requires exact qualified handle, bounded interval and independently matching file versus namespace guarantees. Verified short progress can continue only on authorized confirmed coordinate; ambiguity blocks extending extent or issuing durable proof. Keep original operation/fence, return disposable buffers after drain and requalify actual result via authority owner rather than guessing or switching media.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: safe qualified platform calls and scoped storage-api/resource grants establish positioned progress and specific barriers. No direct transaction, WAL or recovery edge to settle actual committed outcome or choose automatic repair. Loss of identity/offset or unverified barrier suspends affected proof and returns scoped uncertainty rather than retrying guessed offset, replacing handle or announcing durable ACK.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-BARRIER-SPLIT, NotRun: independent fault harness records positioned bytes, file-barrier success and lost directory-barrier report after authority install may have landed. Review provider trace against exact intended operation identity. No reported completed publication or authorized reclaim on lost parent proof; matching control needs both applicable guarantees. Release only drained scratch; no path-based overwrite to manufacture a result.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L31: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L81: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L93: Release qualification relevance R123 | Review section |
| Observability | L69: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-25AF52E8F0F83DC3B413-9E73E878F3 | 14 | requirement_group |
| REQ-25AF52E8F0F83DC3B413-53D0C7ED15 | 19 | requirement_group |
| TEST-25AF52E8F0F83DC3B413-2B1D6194EB | 24 | evidence_group |
| TEST-25AF52E8F0F83DC3B413-8DBAC4B228 | 69 | evidence_group |
| TEST-25AF52E8F0F83DC3B413-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Scoped verified handle/fence and checked exact range plus resource grant yield positioned progress, exact file-content or containing-directory barrier evidence, or unknown receipt tied to original attempt.

Controlling and related design paths: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [file.contract.md](file.contract.md).

### Normative behaviour and paired verification

**REQ-25AF52E8F0F83DC3B413-R151-01.** MUST validate offset plus requested length before I/O; advance only by positively confirmed short progress on same verified handle, offset and fence. Ambiguous or zero-progress result cannot become complete or license guessed retry.

**TEST-25AF52E8F0F83DC3B413-R151-01 (NotRun; verifies REQ-25AF52E8F0F83DC3B413-R151-01).** Admit bytes [100,108), provider confirms 3 then 5 bytes: exactly offsets 100 and 103 with final progress 8. Inject ambiguous second call instead: preserve unknown original range and no fresh offset; drain local buffers under existing accounting (NotRun).

**REQ-25AF52E8F0F83DC3B413-R151-02.** MUST separate exact-file content barrier from containing-directory barrier after namespace change, binding identity, range/sequence and fence to each. Readback or unrelated file/directory receipt is insufficient; potential terminal submission without matching evidence remains unresolved, not durable ACK.

**TEST-25AF52E8F0F83DC3B413-R151-02 (NotRun; verifies REQ-25AF52E8F0F83DC3B413-R151-02).** Stage manifest in destination slot parent, sync file, atomically replace slot, then omit root directory barrier or supply barrier for different directory: no qualified publication. Exact root barrier under same fence passes physical evidence only; coordinator still decides visibility and receipt (NotRun).

### Applicability and open decisions

Qualified storage-api/platform primitives only, not WAL replay or terminal transaction truth; no G1-V disk claims.

**Open before D4:** Exact safe platform capabilities, fence loss, partial progress and crash-injected barrier evidence remain NotRun; no unsafe fallback.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-25AF52E8F0F83DC3B413-R159-01.** The I/O port MUST preserve the confirmed prefix and stop advancement when completion no longer proves the exact next extent; only known pre-effect failure may be classified as not submitted.

**TEST-25AF52E8F0F83DC3B413-R159-01 (NotRun; verifies REQ-25AF52E8F0F83DC3B413-R159-01).** NotRun: At offset 10 request 8 bytes; confirm 3, then receive an ambiguous result for the remaining 5. Preserve confirmed boundary 13, fence further admission and never issue a write from offset 18.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-25AF52E8F0F83DC3B413-R160-01.** For reservation append, native I/O MUST preserve checked exact offset and confirmed progress in the already reachable active file under the fence. It MUST report exact-content barrier and any required namespace reachability independently; readable bytes are insufficient and short progress never emits a reservation receipt.

**TEST-25AF52E8F0F83DC3B413-R160-01 (NotRun; verifies REQ-25AF52E8F0F83DC3B413-R160-01).** NotRun: Write only an initial prefix of a synthetic reservation and inject ambiguous completion; deny prefix advancement past positively confirmed bytes and do not issue the ID even if a readback returns full bytes.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Native I/O evidence MUST not combine file barrier, readback or namespace barrier from different staging objects or operations; uncertainty leaves publication unavailable and never grants a writer. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-25AF52E8F0F83DC3B413-R162-01.** Native I/O evidence MUST not combine file barrier, readback or namespace barrier from different staging objects or operations; uncertainty leaves publication unavailable and never grants a writer.

**TEST-25AF52E8F0F83DC3B413-R162-01 (NotRun; verifies REQ-25AF52E8F0F83DC3B413-R162-01).** File sync is proved for staging A while supplied publication barrier refers to sibling staging B; withhold qualified output even though readback bytes match.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-25AF52E8F0F83DC3B413-R224-01.** NativePort implements actual DurableStorePort original binding from exact full Core instance, live opaque physical root and WAL identity, separate actual field pair writer16/u64 and independent physical object16; original attempt lineage/sequence and checked extent. Synchronous append only at exact current offset with positively confirmed prefix, consume checked candidate; no previous unresolved append may retarget. Positive complete submission retains private exact append token; separate original file barrier and actual already reachable parent evidence before positive stage. Uncertain or retired binding never becomes terminal/absence or safe retry. Pending abandonment fences original fixture.

**TEST-25AF52E8F0F83DC3B413-R224-01 (verifies REQ-25AF52E8F0F83DC3B413-R224-01).** Actual Platform partial/unknown and exact file barrier controls; owner integration tests exercise real original binding and wrong writer/number refusal, no logical receipt implied. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-25AF52E8F0F83DC3B413-R225-01.** Actual DurableStorePort check_exact_prefix verifies exact current original instance, physical WAL coordinate/fence, no pending append and exact extent offset, then compares all original actual prefix bytes with Platform current original file check. Read-only check neither advances physical operation sequence nor invalidates a previously observed append barrier. Same Core attempt rechecked.

**TEST-25AF52E8F0F83DC3B413-R225-01 (verifies REQ-25AF52E8F0F83DC3B413-R225-01).** Actual Platform prefix tamper/short refusal and prior barrier preservation, independent original Core/WAL fixture uses actual owner prefix check; no inferred terminal readiness. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.


## Rev227 — original durable host identity and post-barrier reinspection

**REQ-25AF52E8F0F83DC3B413-R227-01.** Native fixture sole stable identity binding may project the original opening permit or first exact physical attempt onto independently retained identical host-root identity, rather than extend any attempt lifetime. Preserve exact durable scope, persisted store, full provider, generation, incarnation, native root and media. Every actual operation still requires its own live attempt and physical binding, exact same scope/object, independently checked dispatch_sequence as well as child sequence and lineage. New exact written-prefix check MUST use private origin from successful original barrier; clear prior origin before possible subsequent submission, require exact end length, current original root and content. Refuse stale/foreign/current incorrect evidence; no logical authority or writable reopen.

**TEST-25AF52E8F0F83DC3B413-R227-01 (NotRun in design; verifies REQ-25AF52E8F0F83DC3B413-R227-01).** Selected actual write+readback fixture uses same original separate barrier, exact bytes and negative controls; separate host integration must obtain new Core permit per dispatch and retain same physical owner; no receipt/production claimed. Actual execution evidence is recorded separately.


## Rev228 — actual genesis anchor and first physical reserve

**REQ-25AF52E8F0F83DC3B413-R228-01.** Native owner binding requires retained actual private genesis receipt (not caller Boolean); mutable provider operations independently revalidate immutable genesis anchor and original active WAL header under same live fixture root/media/instance. For first Reserve additionally require offset 64, no prior provider sequence/pending/successful append and exact actual header-only prefix. Subsequent provider prefix/submit/barrier/written-prefix require exact current binding and same genesis anchor, with possible-submission anchor failure fenced as original unknown rather than logical receipt. No positive writable recovery or CURRENT successor publication.

**TEST-25AF52E8F0F83DC3B413-R228-01 (NotRun in design; verifies REQ-25AF52E8F0F83DC3B413-R228-01).** Independent actual Reserve fixture checks original positive before first submission, bad metadata/occupied B denied; prior and post-append checks distinguish exact written prefix and lack of clean-genesis status. Strict selected and prior-profile regression. Actual execution evidence is separate.


## Rev229 — exact original uncertainty fencing

**REQ-25AF52E8F0F83DC3B413-R229-01.** Implement exact original uncertainty disposal through existing StorageApi edge. Require NativeInstance exact same retained host root and scope, full media/object and original live cell, private last possible original provider sequence and attempt/dispatch/lineage match. Native must not require a still-live append permit solely for original disposal because cancellation or prior poison may retire it. No false absence proof; repeat same origin is idempotent poison only, stale/foreign or known-absent cannot poison successor. Clear last successful barrier and mark actual retained root unresolved; prevent another physical workflow from proceeding, preserve original pending evidence.

**TEST-25AF52E8F0F83DC3B413-R229-01 (NotRun in design; verifies REQ-25AF52E8F0F83DC3B413-R229-01).** Actual two private filesystem cases: possible complete append then independent genesis parity loss before barrier; actual barrier then failed complete readback; exact same original unknown poison repeated; wrong sequence must refuse without poisoning healthy original; direct physical bytes remain after closure with no reacquisition. State is physical only. Actual execution evidence is separate.


## Rev231 — exact live read-side confirmed prefix

**REQ-25AF52E8F0F83DC3B413-R231-01.** Implement fresh-read exact confirmed-prefix observation using the current nonconstructible Core Read permit and matching resource lineage, no borrowed earlier writer permit, independent exact stable native instance and scope/media/root/coordinate checks, sole current complete prior postbarrier digest and original sequence. Charge existing Encoding structural digest over caller bytes; compare private original digest, recheck actual genesis anchors and exact full WAL bytes with no suffix, then repeat current Core and native identity/provenance checks. No logical commit interpretation, snapshot pin, terminal receipt, namespace publication or writable reopen.

**TEST-25AF52E8F0F83DC3B413-R231-01 (NotRun in design; verifies REQ-25AF52E8F0F83DC3B413-R231-01).** Actual current Read dispatch confirms original physical bytes and refuses changed byte, wrong pair, sequence, shorter prefix, wrong grant, no confirmed prior barrier, external suffix and unexpected parity. No production or hosted evidence. Actual execution evidence is recorded separately.


## Rev232 — exact retained retirement origin

**REQ-25AF52E8F0F83DC3B413-R232-01.** Private Origin supplies immutable comparison for a consumed retirement candidate against the retained physical media, actual object and platform WAL witness, latest physical sequence and complete extent end. Both original last possible and successful barrier coordinates must agree. This is an internal inert comparison used with the exact retained digest and actual current filesystem proof; it cannot extend or manufacture logical authorization or terminal status.

**TEST-25AF52E8F0F83DC3B413-R232-01 (NotRun in design; verifies REQ-25AF52E8F0F83DC3B413-R232-01).** Independent cross-linked exact completed original append retirement and barrier-only refusal, valid-but-substituted bytes, external extension and original parity loss controls. Actual execution evidence is recorded separately.


## Revision 239 — Exact original provider interruption boundaries

The selected process verification constructor accepts one narrowly typed private first-reserve cut (partial append with positive subextent, or full submitted append before file barrier) and a marker/pause callback without provider, object, grant or receipt access. Admit only actual original checked fresh genesis, first sequence, Reserve phase and exact bound head64. Partial: call actual Platform limited write loop; pause only on UnknownPossibleSubmission at precisely the requested physical cutoff, while the original provider invocation and its resource ownership are live. Lost-barrier: require exact original retained pending append and live binding; fence it unresolved and pause before file sync. No positive barrier or ordinary writer authority. If either pause returns, preserve original uncertainty, known eligible scratch cleanup, no confirmed prefix or new append admission. Existing NativePort::new remains ordinary even within selected test build.

**REQ-25AF52E8F0F83DC3B413-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-25AF52E8F0F83DC3B413-R239-01 (NotRun in contract; actual local verification recorded separately).** Actual SIGKILL while each original call is paused; parent exact 80/163 bytes or complete 163 readable bytes and no claimed completed barrier, callback-return control proves unresolved transaction/resource and refused root reacquire, ordinary owner regressions.


## Revision 252 — Actual source-assigned local journal-mediated physical effects

NativeAuthorityFence consumes the exact ordinary freshly provisioned selected fixture NativeFence before any possible append, after exact clean genesis setup, and retains a borrow of the exclusive actual independent third-root LocalAuthorityGuard until disposition. The record is canonical Registry inert typed state, not authority by itself: require exact actual guard generation, exact StoreID, SourceAssigned, full actual projected root identity, same witnessed root and exact original object writer/file witness, and full provider identity. Distinguish external generation from local Core incarnation, qualification and fence sequence. TargetAssigned, FrozenSource, NoWriter and TargetPrepared all refuse here; no new successor-writer qualification. The original physical owner is private, cannot be extracted or passed to ordinary NativePort. The separately selected NativeAuthorityPort is the existing DurableStorePort with this distinct fence type and delegates actual existing Native I/O methods; prior ordinary D1C remains separate.

**REQ-IO-RELOCATION-252-01.** Before and after actual submit, file barrier and exact mutable prefix checks require current actual independent journal/namespace/record and same original ledger plus original attempt binding and physical fence. Exact static observations cannot substitute these checked I/O verification steps. Foreign/mismatched binding refuses before dispatch. If original authority becomes unresolved before dispatch, settle accepted prepared write and refuse; after possible submission preserve original unknown observation, clear positive barrier truth and fence actual original cell, never infer abort or known no-submission. A late fail must not make already-written bytes disappear. Readback refuses and explicitly settles actual charged output on invalid final recheck. No journal generation transition is dispatched by Native. Guard borrow prevents checked release or compare-append through normal Rust owner path until actual selected physical owner disposition. This local closed cooperative fixture is not global production writer exclusion, cannot supervise arbitrary ordinary D1C/OS writers or prove durable restart fencing, and no writable restoration, live target activation, publication, lease, public receipt, or new package edge.

**TEST-IO-RELOCATION-252-01 (NotRun in design; verifies REQ-IO-RELOCATION-252-01).** Linked actual Core/Registry/Platform/Native/WAL/Transaction fixture: source-assigned external generation9 actual reservation and file barrier yield exact golden 227-byte WAL; distinct physical equal StoreID/provider/WAL target cannot bind. Original third-root lock competitor and stale generation request refuse. Mutate actual journal after original prefix read and before typed preflight: actual WAL remains original header64 and same owner refuses even after restoring journal bytes. Mutate actual journal after successful original append before barrier through external test-only delegating port; exact 227 written bytes remain, coordinator explicitly reports Uncertain, no completed Core result or positive barrier and original physical fence unresolved. Compile-negative extraction to ordinary NativeFence. Scoped actual local evidence separate; no genuine transfer or target promotion.

## Rev255 original authority-mediated physical source disposal

Under the existing selected relocation-authority-fixture only, drain_source_fixture consumes the exact NativeAuthorityFence and NativeObject. Require the original SourceAssigned record and actual immutable journal generation, endpoint and concrete active WAL binding before accepting. Use the shared file owner disposal under the same borrowed guard, recheck exact authority/record while the retired member and original physical lock remain held, settle original member before checked lock release, then recheck the original guard again. Return only inert local physical-disposition facts including the original authority generation; no authority CAS, semantic End, old-writer exclusion or new writer handle. A failed journal or physical check cannot return affirmative evidence.

TEST: actual original cooperative source lock blocks independent contender; the checked drain consumes the original concrete owner and retained custody, releases the lock and preserves the unchanged current generation 9 journal under its original guard. Ordinary source dispatch, pending-append poison and separate barrier rules remain unchanged.

## Rev259 approved exact private append effect interface — design only

**REQ-25AF52E8F0F83DC3B413-R259-CONT-01.** Future distinct selected private append port MUST bind actual exclusive original adopted provider-only FD and exact fresh rooted Registry private claim, new Core runtime instance/provider/fence/attempt and one counted dispatch identity, original actual confirmed append/barrier/last sequence provenance and immutable full prefix, current independent Security dispatch proof, complete actual typed original terminal and independently canonical exact first next private operation. No old grant/fence/ordinary NativePort, generic boolean, generic write, raw FD or ordinary conversion. Fresh runtime append sequence checked within a distinct new session anchored to original old sequence/prefix extent and actual last verified persisted frame ordinal; never reset physical ordinal or recreate genesis. Before first possible byte, exact current private selection becomes DispatchPending; verify current complete physical prefix/inventory, new exact owner and independent policy/plan at actual effect. Append only canonical suffix at exact original end, checked resulting extent, no prefix replay or rewrite; independent actual same-FD synchronization and complete full resulting readback, exact original and next typed replay/outcome via authoritative Transaction/Recovery. No ordinary Completed or public receipt.

**REQ-25AF52E8F0F83DC3B413-R259-CONT-02.** NoSubmission must be independently known, distinct from partial/possible append or lost barrier/replay/accounting reply. Any possible effect/failed check keeps exact fresh original next operation, dispatch/sequence/offset/ordinal, confirmed observed prefix only and current private owner/debt fenced; no new operation, retry, inferred absence/abort, truncate, rollback, ordinary release or new stage. Resolve only exact original independently qualified physical/typed/accounting evidence; unknown remains held. No production persistence qualification from local cooperative lock.

**TEST-25AF52E8F0F83DC3B413-R259-CONT-01 (NotRun).** Exact next original canonical suffix physically submitted on captured same inode under unique private sequence and continuous ordinal, actual same-file barrier and full actual typed replay; hostile preflight, partial/lost reply, stale original owner, duplicate private dispatch, post-barrier mutation and unknown accounting controls. Maps to Doc79 CONT-02/04–07.

## Rev260 selected actual private append interface

Under new separate default-off private-staging-dispatch-fixture, the Native physical continuation consumes exact nonserving prior exclusive custody only with Prepared actual opaque Core PrivateDispatchPermit, projects original and fresh exact same host root identities, verifies prior actual old confirmed append/commit physical terminal pair/ordinal, old media and full current original prefix, and retains checked charged complete S4 basis/record and operation identity bytes in separate private owner. Same physical object writer/header, original prefix and current namespace; independent fresh runtime incarnation/provider and one-use private session/dispatch identity remain distinct from old physical sequence. Platform independently adopts only exact existing same inode under same lock; no ordinary NativeFence/ActiveWal/raw writer conversion or bootstrap recreation.

Precharge exact physically framed Begin, one or more Mutation and Commit suffix in Prepared phase; exact continuation ordinal and separately expected terminal ordinal, checked append offset/end; Transaction owns canonical typed request, current semantic replay and full plan; Security actual current independent policy is verified by statically reviewed owner before effect. Native append_once, separate same-FD barrier and fresh retained actual readback require genuine exact current DispatchPending permit, exact fresh/old projected identities and complete immutable original/next operation basis on each operation. Post-semantics recheck_confirmed compares retained actual full bytes to independently expected full image and current actual same-file complete readback, before owner reports private semantic result. No semantic result or public receipt from Native. Failure after possible effect latches original selected physical stage; no replay/new submission/new operation, ordinary writer or release claim. Explicit checked member/buffer and Platform release preserves prior failed/unknown status, no affirmative disposition. Doc79 CONT-02/04/05/06/07. Linked actual composition and process interruption evidence reported separately, production remains NotRun.
