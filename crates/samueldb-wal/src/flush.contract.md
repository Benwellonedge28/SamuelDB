---
document_id: "SDB-DOC-9ED76B5258C60E3AE58A"
title: "Rust contract: crates/samueldb-wal/src/flush.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/flush.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/flush.contract.md"
implementation_path: "crates/samueldb-wal/src/flush.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9ED76B5258C60E3AE58A-9E73E878F3","REQ-9ED76B5258C60E3AE58A-53D0C7ED15","REQ-9ED76B5258C60E3AE58A-R151-01","REQ-9ED76B5258C60E3AE58A-R151-02","REQ-9ED76B5258C60E3AE58A-R159-01","REQ-9ED76B5258C60E3AE58A-R160-01","REQ-9ED76B5258C60E3AE58A-R163-01","REQ-9ED76B5258C60E3AE58A-R224-01","REQ-9ED76B5258C60E3AE58A-R227-01","REQ-9ED76B5258C60E3AE58A-R228-01","REQ-9ED76B5258C60E3AE58A-R229-01","REQ-9ED76B5258C60E3AE58A-R230-01","REQ-9ED76B5258C60E3AE58A-R231-01","REQ-9ED76B5258C60E3AE58A-R232-01"]
test_ids: ["TEST-9ED76B5258C60E3AE58A-2B1D6194EB","TEST-9ED76B5258C60E3AE58A-C5E10E3BB0","TEST-9ED76B5258C60E3AE58A-D1764D4AC7","TEST-9ED76B5258C60E3AE58A-R151-01","TEST-9ED76B5258C60E3AE58A-R151-02","TEST-9ED76B5258C60E3AE58A-R159-01","TEST-9ED76B5258C60E3AE58A-R160-01","TEST-9ED76B5258C60E3AE58A-R163-01","TEST-9ED76B5258C60E3AE58A-R224-01","TEST-9ED76B5258C60E3AE58A-R227-01","TEST-9ED76B5258C60E3AE58A-R228-01","TEST-9ED76B5258C60E3AE58A-R229-01","TEST-9ED76B5258C60E3AE58A-R230-01","TEST-9ED76B5258C60E3AE58A-R231-01","TEST-9ED76B5258C60E3AE58A-R232-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "089e2f5d1b91aae71b7d7e8d6f72560e070266326847613916c3738cb65fd219"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bad54ddd9503e292ba98de7a06f93f70371dc7c76d81fd48727a3639f17e80ca"
paired_requirement_tests: [{"requirement":"REQ-9ED76B5258C60E3AE58A-R151-01","test":"TEST-9ED76B5258C60E3AE58A-R151-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R151-02","test":"TEST-9ED76B5258C60E3AE58A-R151-02","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R159-01","test":"TEST-9ED76B5258C60E3AE58A-R159-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R160-01","test":"TEST-9ED76B5258C60E3AE58A-R160-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R163-01","test":"TEST-9ED76B5258C60E3AE58A-R163-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R224-01","test":"TEST-9ED76B5258C60E3AE58A-R224-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R227-01","test":"TEST-9ED76B5258C60E3AE58A-R227-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R228-01","test":"TEST-9ED76B5258C60E3AE58A-R228-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R229-01","test":"TEST-9ED76B5258C60E3AE58A-R229-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R230-01","test":"TEST-9ED76B5258C60E3AE58A-R230-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R231-01","test":"TEST-9ED76B5258C60E3AE58A-R231-01","status":"NotRun"},{"requirement":"REQ-9ED76B5258C60E3AE58A-R232-01","test":"TEST-9ED76B5258C60E3AE58A-R232-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/flush.rs

**Revision 019 D1C seam:** A barrier receipt binds the exact current file and terminal prefix under the admitted fence; file readback is not persistence. The transaction coordinator, not WAL flush, publishes the client outcome. [Provider behavior](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/flush.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Append frontier and qualified provider barrier produce proven, disproven or unresolved durability.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Close writer admission on unresolved persistence until authoritative recovery resolves ordering.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OutcomeUnknown carries scoped resolution identity instead of an automatic retry.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inject uncertain fsync; observe admission blocked and original operation key retained.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact D1C durable-prefix witness (R061)

`ProveDurable(AppendPrefix, WriterFence) → DurablePrefix | BarrierFault`. Provider proof binds same immutable object/open generation, fence, covered end offset and ordinal, and required namespace installation. A barrier covering past prefix A may verify A but not B ending beyond that proof. Return Unresolved if persistence attempted and proof ambiguous or identity changed; close writer admission and retain original append evidence for recovery. Readable bytes in host cache never prove barrier. Flush cannot report transaction Commit or Abort. Fixture late sync completion for prior WAL object does not certify successor, even if numerical byte offset matches.

## Verified WAL and checkpoint replay boundaries (R079)

Barrier receipt binds exact file identity, qualified fence and covered byte prefix. Earlier boundary that ends inside terminal frame cannot prove it even if later readback succeeds. Broad directory sync alone is not data-prefix proof.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-040), [M14-042](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-042).

Associate successful D1C terminal barrier with exact immutable writer handle and positively verified byte interval. Short write confirmed on the same handle continues only from proved progress; ambiguous append/barrier result does not authorize duplicate append, reuse, or ACK. Fixture loses a barrier reply after writing a valid terminal: recovery must resolve that original operation and fence subsequent decisions until known.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input checked write extent, exact terminal cursor and qualified barrier request; output proven covered prefix or scoped uncertainty. Prove writer/object match and expected byte bound; do not widen a prior barrier to cover later bytes. Retain resolution identity and grant necessary for uncertain work until drained, without repeating writes. An earlier proven prefix remains valid for its own range; its barrier cannot ACK a later appended terminal.

## Paired interface R089 · S02

[Integration rule S02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s02) · [Counterpart](../../../crates/samueldb-storage-native/src/io.contract.md).

S02 consumer of storage-native/src/io: for D1C accept only the exact qualified barrier scope and covered interval that can prove the intended terminal extent; keep terminal locator and owner fence and never widen evidence to later bytes. An unresolved or insufficient barrier yields no durable terminal result and keeps the original resolution identity. Fixture valid proof through x cannot acknowledge the terminal ending x+1.

## Implementation acceptance R094-STORAGE-09

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate TERMINAL-BARRIER: compare exact qualified provider scope and covered byte range before durable receipt eligibility. Fixture two writes with terminal boundaries x and y greater than x; delayed proof through x can witness x if otherwise qualified, never y. Lose reply covering y and continue to treat y as unresolved; preserve its effect identity and relevant dependencies, discharge only drained buffers.

## End-to-end schedule R098-S01-2

[Implementation schedule S01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s01) · [Step 1](../../../crates/samueldb-wal/src/writer.contract.md#end-to-end-schedule-r098-s01-1) · [Step 3](../../../crates/samueldb-recovery/src/replay.contract.md#end-to-end-schedule-r098-s01-3). Documentary acceptance only; not executed.

S01 barrier, phase 2: receive A's exact terminal boundary and scoped provider barrier result. Inject positively verified earlier prefix and an unresolved result for the prefix ending in A: the former never qualifies A, and the latter leaves suffix authority fenced. Positive control with exact matching extent and qualified complete barrier supplies only covered-prefix durability proof. Preserve original resolution/proof dependencies, return private barrier buffers after drain.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build tested WAL/provider-barrier seam for synthetic D1C, capturing requested and independently verified object/cursor intervals and terminal outcome. Script two terminal extents x and y and release proof through x only; compare emitted eligible durable prefix and existing held resolution evidence with predetermined witness. Admission of y, refunded unresolved proof charge, or an ACK inferred from durable bytes readback is no-go.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume scoped storage-api/platform barrier evidence and exact WAL writer progress, compare intended object and terminal byte position, then expose only eligible durable-prefix proof to transaction/owners. Never ask transaction crate to supply a dependency for WAL or let an ACK close a proof gap. A local file flush, stale writer identity or verified earlier prefix cannot stand in for a required barrier covering later terminal bytes.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Current exact barrier covers intended terminal means expose eligible durable-prefix proof to transaction owner, not an independent logical decision. Barrier only covers earlier bytes or result lost means terminal is unproved; retain original locator and proof pins, do not write another terminal or ACK by successful readback. Explicit no-effect abort, if provable, must come from owner evidence, not elapsed time or failed waiter.

## Master clause reconciliation R117 M14-040

[Pinned master clause M14-040](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L747-L747) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-040). Reviewed-partial; design only, runtime NotRun.

When eligible waiters share a proved barrier, partition completions by exact scoped object/owner and terminal position covered by that barrier. A later stage enrolled while the barrier is running is not automatically covered; verify its requested physical cursor independently before acknowledging any eligible prefix. Reject reuse of a valid barrier from another incarnation. Maintain unresolved waiter ownership without stretching effect evidence to the next batch.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C durable-prefix evidence begins at independent qualified barrier matching exact scoped writer/object/covered boundary. Earlier prefix proof does not qualify a later terminal; logical result remains transaction-owned. Missing or uncertain required barrier blocks releasing durable acknowledgement and protects original WAL/attempt dependencies. A successful append or provider readback cannot bypass the barrier.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: validate exact positioned-prefix facts and required barriers from qualified StoragePort/platform plus WAL's own record/sequence evidence, then expose covered-terminal proof to transaction caller. Do not import transaction, checkpoint or concrete storage-native to settle logical results or force additional writes. Missing object/fence/terminal alignment remains unresolved; no local ACK or retry from an earlier barrier.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-BARRIER-LOWER-THAN-TERMINAL, NotRun: independently script actual durable proof through x but admitted terminal ends y greater than x. Review exact WriterID/object and reported covered prefix against external observed barrier trace. x evidence cannot prove y; no commit result based on later local readback or earlier barrier. Unknown result holds original resolution identity and source protection until owner decides.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9ED76B5258C60E3AE58A-9E73E878F3 | 14 | requirement_group |
| REQ-9ED76B5258C60E3AE58A-53D0C7ED15 | 19 | requirement_group |
| TEST-9ED76B5258C60E3AE58A-2B1D6194EB | 24 | evidence_group |
| TEST-9ED76B5258C60E3AE58A-C5E10E3BB0 | 67 | evidence_group |
| TEST-9ED76B5258C60E3AE58A-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Inputs: scoped immutable writer/object identity, positive positioned append progress and exact required terminal prefix, current fence and qualified barrier evidence. Output: covered-prefix proof, known refusal before effect, or scoped unresolved persistence. Coordinator owns logical publication and client result.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [writer.contract.md](writer.contract.md).

### Normative behaviour and paired verification

**REQ-9ED76B5258C60E3AE58A-R151-01.** MUST bind a successful barrier to exact writer handle, object, current fence and positively verified terminal byte boundary; a previous proven prefix, readable cache bytes or generic flush does not qualify a later terminal.

**TEST-9ED76B5258C60E3AE58A-R151-01 (NotRun; verifies REQ-9ED76B5258C60E3AE58A-R151-01).** Barrier on object O/writer W verified prefix [0,200]. Append a terminal ending at 240; present old barrier or one for different object O2. No 240 proof or client success. Matching qualified barrier on current O/W covering through 240 yields physical evidence only, not a commit receipt.

**REQ-9ED76B5258C60E3AE58A-R151-02.** MUST fence further writer admission when append/barrier may have persisted but response is unknown; retain original terminal locator and resolution grant until authoritative recovery. Do not retry append, emit synthetic abort, or release needed pins from timeout/readback.

**TEST-9ED76B5258C60E3AE58A-R151-02 (NotRun; verifies REQ-9ED76B5258C60E3AE58A-R151-02).** Lose fsync reply after writing a valid terminal at 240. Prove later writer rejected while uncertain and original operation identity retained. Readable bytes alone remain unresolved; qualified recovery verifies required barrier and scope or remains fenced. Count one terminal write and no WAL-generated ACK.

### Applicability and open decisions

Only qualified native D1/D1C durability lane; G1-V volatile store has no WAL barrier. Provider owns actual durability evidence, transaction owns outcome.

**Open before D4:** Exact Safe Rust provider barrier and write-fence implementation, verified error distinctions and crash instrumentation NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Barriers over earlier prefix incorrectly certify later terminal.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-9ED76B5258C60E3AE58A-R159-01.** Flush MUST accept only qualified barrier over exact required timeline and terminal byte boundary of live scoped handle; ambiguous reply retains attempt rather than authorizing reappend.

**TEST-9ED76B5258C60E3AE58A-R159-01 (NotRun; verifies REQ-9ED76B5258C60E3AE58A-R159-01).** NotRun: Record barrier at prefix n and terminal at n+delta; fail result for new barrier, verify Unknown/fence and no append retry.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Issuance barrier is different from terminal barrier. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-9ED76B5258C60E3AE58A-R160-01.** Mode3 flush MUST qualify the full standalone reservation prefix at exact live handle, active object, scope/fence and end boundary before ID issuance. That proof never qualifies a later Commit or Abort terminal; terminal requires own matching coverage and existing readiness ordering.

**TEST-9ED76B5258C60E3AE58A-R160-01 (NotRun; verifies REQ-9ED76B5258C60E3AE58A-R160-01).** NotRun: Cover reservation R and lose later terminal barrier completion, verify ID stays burned after R but terminal outcome Unknown, writer fenced and no repeat; old prefix prior to R also fails issuance.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-9ED76B5258C60E3AE58A-R163-01.** Protected flush MUST report only exact scoped durable ciphertext coverage for the existing provider role; do not issue IDs, infer CAS success, advance current root or qualify terminal publication.

**TEST-9ED76B5258C60E3AE58A-R163-01 (NotRun; verifies REQ-9ED76B5258C60E3AE58A-R163-01).** NotRun: Same-handle reserve bytes flush successfully but CAS refuses because the writer epoch changed; flush reports coverage only and no ID is issued.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-9ED76B5258C60E3AE58A-R224-01.** Checked original current Core binding and actual opaque Storage provider FilePair writer/object matches (no numeric object-to-physical B16 conversion) before any possible reserve/Begin submission; exact original Reserve phase for reservation, Write phase for Begin, and Write or Commit phase for terminal (never Stage). Exact terminal preparation uses same-ledger complete unsealed SegmentScan last structurally verified terminal, exact original request key/digest/extent and independently selected writer. Actual provider coordinate recheck before and after separate barrier; preserve positively confirmed original prefix under unknown retired coordinate and never infer active barrier or terminal receipt. Fixed semantic reservation/terminal identity copied from original submitted bytes, original scoped key borrowed via Core binding, stage result physical only. Checked pre-submit cancellation disposes private backing; possible-submission failure remains Unknown, no replacement append. Individual mutation/intent/End append held pending actual typed transaction/retirement owner and prefix qualification.

**TEST-9ED76B5258C60E3AE58A-R224-01 (verifies REQ-9ED76B5258C60E3AE58A-R224-01).** Exact retired coordinate prefix controls; actual native integration is verified separately. Structural scanner/writer and synthetic status never qualify production durability. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Rev225 exact contiguous original batch candidate

**REQ-9ED76B5258C60E3AE58A-R225-01.** In Write or Commit phase only, `prepare_batch` accepts one complete unsealed exact scan on the same resource ledger whose last record is the terminal for the supplied first ordinal: Commit begins at its authenticated first logical ordinal, Abort begins at its matching optional Begin or is a standalone outcome-only frame. The scanner has already verified the contiguous batch, record identities, frame and batch digest, original request/key/window and commit position. No unrelated frame, previous reservation, unverified suffix, offset/extent replacement, or alternate terminal is admitted into this append. The structural digest is frozen from the exact scan; first and terminal ordinals and writer/object tuple are immutable stage metadata. These identify candidate bytes, not a logical decision. Transaction independently validates semantic effects and authorization.

**INV-9ED76B5258C60E3AE58A-R225-01.** The exact candidate prefix [0, append_offset) and suffix are preflighted before possible submission using separately charged private backing. Provider must independently compare actual reachable prefix bytes and exact current file length under original fence; unsupported, foreign, stale, mismatched or canceled preflight refuses before submission. Check the actual object coordinate before submission, use one contiguous append, independently reconcile actual original observation, and require a separate exact-file barrier. After possible submission do not retry a replacement; preserve the independently confirmed original prefix under unknown outcomes. Private backing released or accounted as unresolved. Legacy raw Reserve/Begin remains its earlier narrow interface; it is not a complete prefix-qualified transaction batch.

**INV-9ED76B5258C60E3AE58A-R225-02.** End emits only inert structural preparation metadata from complete sealed scan with no open batch and exact extent. No append/conversion API, no seal durability claim, rotation authorization, successor publication or writable reopen. Those remain held until the actual independent closure owner and permanent append-fence qualify. Read-only scanning can still classify historical structurally valid uncommitted sealed bytes under the existing recovery contract.

**TEST-9ED76B5258C60E3AE58A-R225-01.** Named unit tests for exact reserve-containing commit and standalone abort suffix geometry, wrong offset/end/first ordinal, torn suffix, open batch, private prefix charge/cancel/input exhaustion, and existing original-prefix downgrade. Compile-negative End append and stage mutation. Local actual evidence: WAL selected unit and compile-fail suite, strict Clippy. Native cross-owner actual prefix comparison, separate barrier and mismatch refusal are separately integrated and measured; local WAL unit success alone does not qualify native rotation, D1C activation or a logical receipt.

## Rev227 — exact selected Create reserve and terminal physical prefix handoff

**REQ-9ED76B5258C60E3AE58A-R227-01.** The selected full-prefix reservation path takes an exact complete unsealed same-ledger scanned candidate ending with the original Reserve operation's frame. The selected Create batch in Write or Commit only must immediately follow the exact original same-file reservation locator, require the exact one Begin/mutation/Commit grammar, same original operation key/window/digest/transaction, policy0, snapshot successor, catalog-target1 Put on the reserved logical object, canonical descriptor bytes and independently recomputed exact D1C.1 request digest. This is narrower than the general reader grammar. Interleaved/cross-segment allocation, outcome-only terminals, live End and typed semantic publication remain held. No physical operation under Stage. Transaction independently owns H/F/E and authorization, not WAL.

The private charged full candidate must exist before possible submission. Compare its exact pre-append prefix to the actual current reachable native file, submit the exact suffix once and independently acquire and reconcile the original exact-file barrier; additionally require the provider's exact full written-prefix comparison tied to that actual current original barrier/dispatch/object/fence. A private WalStage flag records this physical verification, alongside the frozen digest; only both positive actual observations qualify the selected exact physical stage. A default-refusing provider, canceled, mismatched or stale post-submission check cannot turn original submitted bytes into known absence. Retain the independently confirmed end as UnknownPossibleSubmission and forbid replacement retry. The legacy generic paths are unchanged and cannot claim selected full written-prefix verification. No receipt, stable ID issuance, live rotation/publication, root adoption or writable recovery is conferred.

**TEST-9ED76B5258C60E3AE58A-R227-01 (NotRun in design; verifies REQ-9ED76B5258C60E3AE58A-R227-01).** Exact independent R67 header/reservation/descriptor/request vector, canonical one-create batch positive, equally canonical changed descriptor with recomputed matching batch hash but original different request digest refuses, wrong same-file reservation ordinal/object and cancellation refuse, resource settlement verified. Native linked verification of selected original Reserve and Commit distinct dispatches, exact post-written prefix, stale or changed bytes refusal and original Unknown remains a separately executed local fixture, not a production media dossier.

## Rev228 — exact consecutive selected catalog-only history

**REQ-9ED76B5258C60E3AE58A-R228-01.** In the selected same genesis WAL segment (prior commit zero, preceding seal digest zero), full-prefix typed Reserve and Create preparation MUST independently reconstruct all earlier complete selected groups in order from H1/F0/E0. Each group exactly Reserve→Begin→reserved-target1 create Mutation→Commit, contiguous ordinals, exact independently recomputed canonical original request digest, distinct original checked by existing scanner, monotone H+1/F+1/E+1 with separate checked arithmetic, policy0, and no intragroup extra effect. A new Reserve must be exactly next H+1 and immediately after the complete known prefix; a new typed Create terminal must follow the exact original reservation. Unanchored segment, unresolved/partial earlier group, prior abort or generic mutation remains held rather than inventing a coherent cut. Logical catalog duplicate-name checks, independent owner-state comparison, actual physical and resource authorization are outside this structural prefix rule. Full prefix pre- and post-written checks from Rev227 remain mandatory; uncertainty cannot start a successor allocation. No semantic count limit imposed; revalidating complete retained groups consumes caller grant with linear group iteration and bounded temporary assembly per scanned descriptor. Future checkpoint-anchor optimization must preserve exact prior immutable authority, not assume H/F/E from new segment headers.

verify_historical_create reuses the identical four-record canonical group verifier at an exact commit ordinal of a complete same-ledger scan, including sealed history; its local predecessor is derived from record data only. It reports inert checked reservation, Begin, Mutation and Commit values. Higher-level checkpoint/recovery MUST independently qualify global H/F/E, exact physical continuity and full immutable effects. It is not an append route, live End writer, qualification for row-only writes, or a logical receipt. Row-only append remains held until retry/outcome evidence independent of allocation is implemented and qualified.

**TEST-9ED76B5258C60E3AE58A-R228-01 (NotRun in design; verifies REQ-9ED76B5258C60E3AE58A-R228-01).** Three successive exact catalog-only groups through dynamic ordinals 0..11 verify each allocation and resulting cut H4/F3/E3, skipped H, incomplete prior group and replayed old locator refuse; historical exact terminal verification of early and later sealed groups, End and nonterminal ordinal refusal. Prior request mismatch, post-submission uncertainty and charged settlement controls remain. Linked native/transaction actual multi-create proof remains a separate local verification fixture.

## Rev229 — selected mixed create/row exact WAL candidate and uncertainty custody

**REQ-9ED76B5258C60E3AE58A-R229-01.** Extend the closed same genesis-segment candidate chain from Rev228 to include distinct selected d1c.write row-only groups. Reconstruct H/F/E from H1/F0/E0, verify prior Create groups exactly as before, accumulate granted canonical immutable descriptors from their checked mutation values, and independently validate each nonempty row-only Begin→Mutation(s)→Commit group with no Reserve, Intent or allocation burn. Row Begin window1/policy0, store tenant, exact original operation key, snapshot F and catalog epoch E, all same transaction IDs, contiguous ordinals, exact terminal count and frontier successor. Encoding owner validates exact typed key/value against prior descriptor bindings, physical ordering and unique object/key pair, request grammar and old-position shape; WAL additionally bounds claimed old position by snapshot (not actual version proof) and independently recomputes canonical request and digest, exact expected original bytes for new row prepare. All row terminal candidates advance only checked F+1; H and E unchanged. No semantic count limit; checked ordinal and F1 wire representability with resource grants. Unallocated targets, unresolved prior groups, unsupported effects, abort, cross-segment and unanchored history remain held. The prior catalog-only restriction in Rev228 is narrowed here by exact row validation, not by dropping any previous owner prerequisite.

Selected row preparation only in current Write/Commit binding, using the same full pre-/post-written-prefix path, actual independent exact native barrier, and original exact dispatch. No physical Stage, no logical receipt, no proof of old row values or publication. Historical row verifier accepts complete same-ledger checked scan plus independently established immutable descriptors and exact commit ordinal; verifies local canonical group and request digest but does not establish global H/F/E or actual old versions. The Transaction, Catalog, Model, Checkpoint and Recovery owners independently establish coherent application and distinct row outcome ledger. Any UnknownPossibleSubmission classification after possible append requires asking the provider to poison the exact original retained write fence; failure/refusal of poison call cannot imply absence, permit retry, or alter confirmed original prefix. Native verifies that exact original origin separately. Live End, rotation publication and production owner adoption remain held.

**TEST-9ED76B5258C60E3AE58A-R229-01 (NotRun in design; verifies REQ-9ED76B5258C60E3AE58A-R229-01).** Exact Create followed by Put, update and Delete row groups on independently decoded KV descriptor, resulting H2/F4/E1 and next allocation H3; foreign canonical payload with rehashed valid frame/batch but unchanged original digest refuses; wrong ordinal and missing descriptor refuse, all resources settle. Prior successive Create and historical verification tests remain. Actual physical row write, native poison under exact original current/retired proof, and independent coherent outcome materialization exercised only through separately recorded linked owner tests.


Rev229 final pre-submit authorization refinement: PreparedWalWrite::discard_before_submission consumes exact private suffix and optional prefix custody and attempts both checked settlements even if one errors, without entering any provider submission or returning authority. Transaction revalidates original authorization immediately before append after expensive preparation. An Err from append is exclusively pre-possible-submission (including checked custody settlement refusal); once submit_checked can run, even provider or settlement refusal is returned as an original-scoped WalStage, never Err. Unknown remains uncertain, requests exact original fencing and cannot authorize retry.

## Revision 230 mixed typed relation and multi-effect WAL scope

REQ-9ED76B5258C60E3AE58A-R230-01: The selected create/row history verifier MUST preserve the exact preceding descriptor bytes and independently validate each member of one nonempty typed row-only batch against the matching prior immutable KV or relation descriptor. Multiple objects and multiple distinct physical keys are permitted; the strict order is complete object ID then complete CV1 key bytes. Canonical reconstruction MUST agree with the original request bytes and digest, not merely with the freshly calculated structural batch digest. Relation values MUST have the correct key and positional field representation under their own descriptor; a wrong relation primary key, mismatched descriptor, duplicate physical effect, reordered effect, stale generation/cut or original operation replay MUST NOT produce a positive selected candidate. A complete batch advances one frontier position, not one per member; catalog epoch and allocation watermark remain unchanged. This verification establishes candidate typed bytes only: previous row-version equality remains independently established by the outcome/materialization owner, and live native pre-/post-write prefix qualification and checked cleanup remain required. No new authority, runtime profile, End append or dependency is introduced.

TEST-9ED76B5258C60E3AE58A-R230-01: Extend the selected mixed-history fixture with KV create, subsequent row commits, a later relation create and a three-member KV/Relation Put/Delete batch. Require one frontier increment and unchanged epoch/watermark, exact historical verification using both descriptors and refusal when one is missing. Rehash adversarial frame batches with wrong relation primary key, duplicate and reordered effects, future old version, incorrect original digest, stale snapshot, repeated original operation key and stale epoch; all must refuse before selected preparation. Refuse wrong caller canonical request even for structurally valid exact candidate. Check all charged owners settle. These source-unit obligations do not substitute for an actual retained native file and coordinated logical outcome proof.

## Revision 231 exact read-side structural commit cut

REQ-9ED76B5258C60E3AE58A-R231-01: An exact selected genesis mixed-history commit observation MUST accept only the same-grant complete checked segment, exact segment object and Commit ordinal, exact positive requested frontier, and complete canonical semantic groups across the full observed extent, including all subsequent groups. Zero frontier, wrong ordinal/object, position mismatch, malformed/torn suffix, invalid rehashed later group, open batch, unmatched reservation, abort or unqualified preceding anchor MUST NOT establish an earlier cut. A structurally checked final End may be excluded solely from the semantic group scan; it does not mean native retirement or permission to append End. Retain exact observed extent digest and independent structural sealed digest. Capture historical H/F/E once at the requested group's validated terminal, never substitute latest. Descriptor lookup MUST use the same original grant, exact object and creation epoch at or below that cut, so future or missing descriptors refuse rather than authorizing absence or a replacement interpretation. Expose only privately constructed structural observation and checked disposal; the caller still proves actual native reachability/permanent fence, exact historical row old versions, policy authorization, materialization and any logical outcome. No live seal or rotation, row abort, new dependency, or public logical receipt.

TEST-9ED76B5258C60E3AE58A-R231-01: On the complete mixed KV/Relation fixture, verify several exact distinct historical terminals and their unchanged row-only H/E, precise F, exact context/extent identity and earlier descriptor visibility. Refuse same segment wrong frontier, wrong terminal ordinal, foreign object, nonterminal coordinate, zero, missing descriptor or future relation creation. Repeat at a structural End, requiring unchanged historical cut and structural seal identity without asserting native retirement. Reject all rehashed invalid later groups, omitted mutation frame, torn terminal, torn End and changed final checksum; do not fall back to the valid earlier prefix. Verify settlement and compile-negative direct cut forgery. Native actual state, temporal authorization and logical receipt evidence remain separately owned.

## Revision 232 original-scoped terminal comparison at exact observed extent

REQ-9ED76B5258C60E3AE58A-R232-01: A selected structurally observed original Commit MUST separately bind the independently supplied exact whole current segment byte digest, complete context (store/writer/object/preceding digest/prior commit), expected physical terminal coordinate, exact commit position and original TxID, and the Core inert original store/tenant/client/kind/key/window/request digest against the checked physical Begin/Commit. Then verify all typed selected mixed semantic groups through the entire requested observed extent (including later suffix), retaining exact original cut. No regeneration at newer catalog epoch, generic cut substitution, latest selection, search, inferred NotAdmitted, abort, or replacement attempt. A privately constructed original-scoped match is distinct from a generic cut but still only structural evidence: the native provider independently proves exact current physical presence and barriers, transaction/outcome owner independently proves coherent committed effects, and current policy/receipt authority independently proves active scope including scope revision (not a physical WAL field). Equal inert scope labels are not current permission. A wrong/foreign ledger refuses before charged comparisons; explicit cancellation and checked disposal preserve original resource custody. The selected exact D1C seven-module set is unchanged; archive.rs and separate archive-id1 remain held, no live End or retirement authority.

TEST-9ED76B5258C60E3AE58A-R232-01: On the real complete scanned mixed genesis fixture, verify exact three-effect original row Commit and earlier original Create at its own unchanged digest and cut after later DDL. Refuse changed store/tenant/client/kind/key/window/digest, wrong TxID, writer, segment, terminal or position, and a previous valid extent digest after later append. Refuse a matching old original when a later group is rehashed with invalid semantic contents. Reject independently created foreign resource ledger and cancelled comparison; settle original charged backing and verify compile-negative generic-cut fabrication. These unit observations cannot establish logical receipts or current physical custody.
