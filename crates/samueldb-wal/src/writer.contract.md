---
document_id: "SDB-DOC-920B0B895E6565F4108E"
title: "Rust contract: crates/samueldb-wal/src/writer.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 226
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/writer.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/writer.contract.md"
implementation_path: "crates/samueldb-wal/src/writer.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-920B0B895E6565F4108E-813FFB0E44","REQ-920B0B895E6565F4108E-6D2BA34116","REQ-920B0B895E6565F4108E-R151-01","REQ-920B0B895E6565F4108E-R151-02","REQ-920B0B895E6565F4108E-R159-01","REQ-920B0B895E6565F4108E-R160-01","REQ-920B0B895E6565F4108E-R163-01","REQ-920B0B895E6565F4108E-R224-01","REQ-920B0B895E6565F4108E-R226-01"]
test_ids: ["TEST-920B0B895E6565F4108E-A2E94225D0","TEST-920B0B895E6565F4108E-1865E8E7DD","TEST-920B0B895E6565F4108E-7D0995E982","TEST-920B0B895E6565F4108E-R151-01","TEST-920B0B895E6565F4108E-R151-02","TEST-920B0B895E6565F4108E-R159-01","TEST-920B0B895E6565F4108E-R160-01","TEST-920B0B895E6565F4108E-R163-01","TEST-920B0B895E6565F4108E-R224-01","TEST-920B0B895E6565F4108E-R226-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "d6e72aebe1c734b8ca409601c746784511ea9a6aa8ee2dd3d7d4aa879ddeee04"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1919a84257677977f749798dd24f1e3b7117cc1cbe99e97f48167b5abdcaab5e"
paired_requirement_tests: [{"requirement":"REQ-920B0B895E6565F4108E-R151-01","test":"TEST-920B0B895E6565F4108E-R151-01","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R151-02","test":"TEST-920B0B895E6565F4108E-R151-02","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R159-01","test":"TEST-920B0B895E6565F4108E-R159-01","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R160-01","test":"TEST-920B0B895E6565F4108E-R160-01","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R163-01","test":"TEST-920B0B895E6565F4108E-R163-01","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R224-01","test":"TEST-920B0B895E6565F4108E-R224-01","status":"NotRun"},{"requirement":"REQ-920B0B895E6565F4108E-R226-01","test":"TEST-920B0B895E6565F4108E-R226-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/writer.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/writer.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Frozen validated batch and exclusive writer fence produce append or rotation evidence.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reserve complete batch fit, rotate first if needed, and never append partial business visibility.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse known before-I/O NoSpace or StaleAuthority without new effects; no success evidence is returned for an ambiguous short write, and any possible physical mutation fences the writer.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Fill tail below batch requirement and verify one qualified successor holds the entire batch.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen D1C append prefix (R061)

`AppendBatch(FrozenWalBatch, WriterFence) → AppendPrefix | AppendFault`. Verify batch fit and physical ordinals without wrap before I/O; if needed rotate first through qualified namespace/manifest publication. AppendPrefix binds StoreID, immutable file generation and writer fence, first/last ordinals, terminal end offset and expected prefix/decision digest. It certifies physical submission only, never durability or visibility. An incomplete/ambiguous attempt closes writer admission and returns MayHaveWritten with original evidence; no blind caller retry, rotate-and-replay or speculative abort. Known before-I/O refusal may return defined retry advice without a decision. Fixture one byte short of fit: qualified rotate with untouched old tail; then forced short append on successor cannot yield completed prefix.

## Verified WAL and checkpoint replay boundaries (R079)

Takeover excludes previous provider I/O before new append epoch/nonce use. Unresolved authority publication blocks use of either guessed target; readability never establishes old append authorization.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-034](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-034), [M14-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-037), [M14-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-038).

Write only a frozen qualified D1C payload: Commit references the exact inclusive contiguous logical-frame range and binds request/batch digest, while TxAbort has its scoped replay identity and no commit position. A bad range through an unrelated TxID or an abort pointing at another transaction's TxBegin refuses; same logical count is not structural evidence. No new record kind or encoding.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input frozen accepted batch plus current scoped write fence and private append grant; output staged record extent or typed unresolved evidence. Validate payloads and calculate every framing/ordinal charge first, append only in accepted order under the same qualified handle, then report last positively written position separately from requested terminal. On cancellation after possible effects retain original pending operation and release only drained buffers. A bounded legal abort record emits no commit position; an attempted sequence wrap refuses before bytes.

## Paired interface R090 · B04

[Integration rule B04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b04) · [Counterpart](../../../crates/samueldb-wal/src/sequence.contract.md).

B04 consumer of wal/src/sequence: accept only matching slot, exact durable-profile writer fence and frozen record plan; distinguish verified append progress from attempted extent. If terminal append is uncertain, retain same operation and protected evidence barring reuse until owner resolves. Fixture no legal next ordinal means no append; timeout after attempting a valid terminal never permits another encoding under that same ordinal.

## Implementation acceptance R094-STORAGE-07

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate APPEND-PROVEN: D1C frozen writer/operation and legal expected frame slots are checked before writes; track confirmed byte count and possible terminal separately. Fault after emitting complete terminal bytes but before provider reports extent, then try another append: the ambiguous first identity remains protected and qualifying second terminal must not append until owner resolves. Free scratch after drain, not the effect/fence evidence.

## End-to-end schedule R098-S01-1

[Implementation schedule S01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s01) · [Step 2](../../../crates/samueldb-wal/src/flush.contract.md#end-to-end-schedule-r098-s01-2) · [Step 3](../../../crates/samueldb-recovery/src/replay.contract.md#end-to-end-schedule-r098-s01-3). Documentary acceptance only; not executed.

S01 writer, phase 1: seed a qualified synthetic local D1C root and give the writer accepted frozen operation A, exact active WAL identity and legal ordinal range. Script full terminal emission followed by lost extent reply; compare a control that positively proves all bytes. Writer can report requested/confirmed range observations or ambiguity, not durable ACK. Release drained encode buffers but hold operation A identity and ownership; don't reappend merely because reply was lost.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: in the qualified synthetic D1C WAL writer fixture, instrument provider write handoff and independent terminal-byte observer; force loss of the final write response after a complete terminal is copied. Compare owner operation identity and actual append count to independently scripted trace. No durable ACK, retry under fresh identity or duplicate terminal bytes may appear while status unresolved. Drain transient buffers without releasing protected original attempt.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: compose checked record encoding, verified ordinal progression and scoped StoragePort writer with resource reservation before issuing any append. Return exact proved write extent to WAL flush; do not import concrete native provider or borrow logical transaction responsibility. Uncertain provider response retains original operation context; without positioned progress and current qualified fence neither next ordinal reuse nor automatic append continuation is allowed.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Refused before append means no candidate write on the qualified handle and no need to infer an outcome; clean only private planned buffers and let transaction owner classify request. Terminal possibly appended after lost progress means retain original exact request and terminal locator/fence, no ordinal reuse, guessed continuation or synthetic abort. Confirmed append proves bytes only, not durability or completion until named barrier and owner decision qualify.

## Master clause reconciliation R118 M14-038

[Pinned master clause M14-038](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L745-L745) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-038). Reviewed-partial; design only, runtime NotRun.

A durable D1C abort-only outcome must use the existing qualified scoped replay identity and optional verified same-transaction Begin reference rules. In particular an aborted pre-effect refusal lacking authorized durable replay scope cannot be silently rewritten as an outcome-only durable record just to populate history. Keep known pre-effect refusal separate from unresolved terminal append; neither a timeout nor missing Begin bytes prove definitive abort.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C append eligibility begins only with a frozen admitted request, exact scoped writer/fence, legal physical coordinates and qualified positioned provider. Report positively confirmed extent separately from eventual covered barrier and logical decision. Lost terminal response fences further incompatible writes pending same original operation resolution. Do not reuse ordinals, submit fresh attempt or silently downgrade to G1-V.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: own WAL writer uses admitted StoragePort/qualified platform proof with encoding, core and resource scopes. Transaction layer supplies frozen approved operation input without reverse WAL-to-transaction dependency. Unknown terminal append preserves original coordinates and blocks reuse/ACK; do not import native filesystem, force open a different writer or interpret local write progress as successful logical application.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-LOST-TERMINAL-EXTENT, NotRun: inject accepted frozen first-profile submission and lose provider's terminal write reply after possible append. Independent byte observer captures actual events with original writer/ordinal/request. Reviewer requires same operation held unresolved, no fresh key, duplicate terminal append or assumed no-effect abort. Durability/terminal decision evidence is owned downstream; drop drained encode buffers only.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L4: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R112 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R122 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-920B0B895E6565F4108E-813FFB0E44 | 12 | requirement_group |
| REQ-920B0B895E6565F4108E-6D2BA34116 | 17 | requirement_group |
| TEST-920B0B895E6565F4108E-A2E94225D0 | 22 | evidence_group |
| TEST-920B0B895E6565F4108E-1865E8E7DD | 65 | evidence_group |
| TEST-920B0B895E6565F4108E-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Writer takes coordinator-frozen scoped qualified batch, current exclusive provider fence and resource grant, current reachable WAL and checked ordinal/append bound. Returns positive positioned progress or scoped before-effect/uncertain evidence; never durable or logical completion by write alone.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [sequence.contract.md](sequence.contract.md) · [flush.contract.md](flush.contract.md).

### Normative behaviour and paired verification

**REQ-920B0B895E6565F4108E-R151-01.** MUST reserve and validate complete atomic batch fit, logical range/digest and writer scope before any append. If tail insufficient, complete qualified rotation/reachability first; do not split one batch across files. Checked NoSpace/StaleAuthority before effect leaves original writer bytes unchanged.

**TEST-920B0B895E6565F4108E-R151-01 (NotRun; verifies REQ-920B0B895E6565F4108E-R151-01).** Current reachable O has 100 bytes remaining; frozen framed batch requires 120 including terminal under existing bounds. Verify qualified seal/successor publication completes before first batch append; all frames one successor. Force rotation failure or grant119: no partial new batch start.

**REQ-920B0B895E6565F4108E-R151-02.** MUST issue ordered positioned writes under exact live fence and continue short write only from positively proved same-handle byte progress. Ambiguous provider response/cancel after possible effects freezes original attempt and ordinal, preserving locator/pin; no guessed continuation or automatic retry.

**TEST-920B0B895E6565F4108E-R151-02 (NotRun; verifies REQ-920B0B895E6565F4108E-R151-02).** Append 80 bytes; provider proves 30 written on exact O/W, continue remaining50 only from offset30 while current fence. Separate response loss with unknown progress: no continued writes or duplicate terminal, no ACK. Preserve original pending evidence for authoritative recovery; return drained scratch only.

### Applicability and open decisions

D1/D1C G2 provider append lane; G1-V remains memory-only. Physical rotation and persistence/provider qualify separately from logical publication.

**Open before D4:** Exact file/provider and fence behavior, checked estimate/frame grant and deterministic fault/barrier integration tests NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Qualified namespace rotation and physical continuation distinct.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-920B0B895E6565F4108E-R159-01.** Writer MUST append a full supported terminal batch only within already reachable active authority and exact live fence; rotation MUST qualify successor before activation and ambiguous progress MUST preserve old bytes/identity.

**TEST-920B0B895E6565F4108E-R159-01 (NotRun; verifies REQ-920B0B895E6565F4108E-R159-01).** NotRun: Use insufficient tail and interrupt successor before namespace barrier; no acknowledged successor append and no partial cross-file batch.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Stand-alone reservation sequencing and no hidden allocation. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-920B0B895E6565F4108E-R160-01.** Under separately qualified mode 3, WAL writer MUST validate owner-issued descriptor and complete positioned reservation-frame fit before any submission, append as a standalone F1 physical frame to already reachable live-fenced authority, and return progress not ID issuance. Use existing safe rotation before reservation when required; do not split frame or place inside transaction batch.

**TEST-920B0B895E6565F4108E-R160-01 (NotRun; verifies REQ-920B0B895E6565F4108E-R160-01).** NotRun: Filled tail, rotate and stop before successor authority barrier; no reservation submission or ID disclosure. Repeat with adequate reachable tail, interrupt write after possible bytes; freeze original locator and never reappend automatically.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](../../samueldb-recovery/src/protected_authority.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-920B0B895E6565F4108E-R163-01.** Protected WAL writer MUST refuse pre-submission when protected allocation compatibility or required root/writer/key epoch admission is absent. If staging may have occurred, preserve original evidence and use existing authority resolution; never retry by appending a replacement reservation.

**TEST-920B0B895E6565F4108E-R163-01 (NotRun; verifies REQ-920B0B895E6565F4108E-R163-01).** NotRun: Provide local mode3 authority but no protected selection: no submission. Then a qualified fixture loses staging/publication observation: preserve original key and no replacement append.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-920B0B895E6565F4108E-R224-01.** Exact frozen request D32 computed with Encoding SDB1/request domain; reservation body assembled via Encoding CV1 atom outputs and exact LE LP lengths, then exact F1. End framing independent prefix digest and raw logical payload frame encoding all rechecked as syntax. No caller-supplied raw framing, native receipt, ID issuance or barrier implied. Work charged before measured assembly, cancellation checked in chunks. Terminal physical preparation requires checked complete candidate SegmentScan; typed model semantics and original already persisted prefix independently qualified by owner.

**TEST-920B0B895E6565F4108E-R224-01 (verifies REQ-920B0B895E6565F4108E-R224-01).** Independent Doc67 digest and byte-for-byte ID1-F/G reencoding, checked commit/abort frame validation; no activation. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Rev226 — typed exact WAL writer and shared batch digest

**REQ-920B0B895E6565F4108E-R226-01.** Typed WAL framing consumes typed Begin, Mutation, Intent, Commit and Abort records through exact canonical CV1 atoms and bounded checked little-endian payload assembly, revalidated via the existing record parser before output. Optional fields preserve canonical presence byte; dynamic values preserve exact already validated bytes, without introducing a parallel CV1 or descriptor codec. Batch digest validates an exact consecutive Begin-led sequence with matching transaction and ordinal, Intent local ordinal monotone, no terminal frames; shared internal checked_batch_digest defines the exact single byte-order domain algorithm used by both typed producer and existing reader. Neither digest nor frame independently grants physical submission, semantic authorization, stable identity, logical receipt, or End rotation. Resource grants cover measured prefix, frame and retained custody; cancellation releases temporaries and refuses before returning candidate.

**TEST-920B0B895E6565F4108E-R226-01 (NotRun in design; verifies REQ-920B0B895E6565F4108E-R226-01).** Round-trip exact independently pinned Begin/Mutation/Commit/Abort goldens; typed Intent and traced Abort round-trip exact; shared digest equals independent expected Commit batch digest and reader; reordered, wrong ordinal, wrong tx, terminal in batch, invalid optional field, and cancellation refuse. Grant released with no retained charges. Actual local evidence separately recorded.
