---
document_id: "SDB-DOC-5E138C768FBA52DD44CD"
title: "Rust contract: crates/samueldb-wal/src/reader.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 226
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/reader.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/reader.contract.md"
implementation_path: "crates/samueldb-wal/src/reader.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5E138C768FBA52DD44CD-813FFB0E44","REQ-5E138C768FBA52DD44CD-6D2BA34116","REQ-5E138C768FBA52DD44CD-R151-01","REQ-5E138C768FBA52DD44CD-R151-02","REQ-5E138C768FBA52DD44CD-R159-01","REQ-5E138C768FBA52DD44CD-R160-01","REQ-5E138C768FBA52DD44CD-R162-01","REQ-5E138C768FBA52DD44CD-R163-01","REQ-5E138C768FBA52DD44CD-R224-01","REQ-5E138C768FBA52DD44CD-R226-01"]
test_ids: ["TEST-5E138C768FBA52DD44CD-A2E94225D0","TEST-5E138C768FBA52DD44CD-48C4A42302","TEST-5E138C768FBA52DD44CD-B707C7B799","TEST-5E138C768FBA52DD44CD-R151-01","TEST-5E138C768FBA52DD44CD-R151-02","TEST-5E138C768FBA52DD44CD-R159-01","TEST-5E138C768FBA52DD44CD-R160-01","TEST-5E138C768FBA52DD44CD-R162-01","TEST-5E138C768FBA52DD44CD-R163-01","TEST-5E138C768FBA52DD44CD-R224-01","TEST-5E138C768FBA52DD44CD-R226-01"]
referenced_requirement_ids: ["F64","P099"]
prior_document_sha256: "74df6994d38409565314044cd588ecca1377d3c0ac939a01cd9594cecb8df64c"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ffe86d59406a2055407e728480b63b9ab5ca0c7ccbf8757e6f8c1609f3ef4e33"
paired_requirement_tests: [{"requirement":"REQ-5E138C768FBA52DD44CD-R151-01","test":"TEST-5E138C768FBA52DD44CD-R151-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R151-02","test":"TEST-5E138C768FBA52DD44CD-R151-02","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R159-01","test":"TEST-5E138C768FBA52DD44CD-R159-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R160-01","test":"TEST-5E138C768FBA52DD44CD-R160-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R162-01","test":"TEST-5E138C768FBA52DD44CD-R162-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R163-01","test":"TEST-5E138C768FBA52DD44CD-R163-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R224-01","test":"TEST-5E138C768FBA52DD44CD-R224-01","status":"NotRun"},{"requirement":"REQ-5E138C768FBA52DD44CD-R226-01","test":"TEST-5E138C768FBA52DD44CD-R226-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/reader.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/reader.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized pinned chain and position bounds produce validated sequential frame records.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify sealed predecessor, order and lengths before yielding required-range frames.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CorruptRequiredRange cannot masquerade as an optional incomplete suffix.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Tear an active uncommitted tail and corrupt a sealed range separately; only eligible tail may truncate.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C chain reader returns structural evidence (R061)

Given verified manifest and exact pinned members, read bounded sequential frames under admitted grants and check scope, predecessor, ordinals, complete lengths and known required kinds. Distinguish CompleteFrame, verified end-of-required-range, unresolved/incomplete active suffix, unsupported and required corruption. Never scan past a malformed frame to pick later plausible terminal or interpret truncated required bytes as ordinary end. An active prefix whose bytes happen to parse is not automatically durable; recovery validates current identity/persistence before applying. Maintain physical cursor including aborts; reader does not derive logical committed frontier or receipt. Fixture valid sealed predecessor plus malformed required middle length refuses whole needed recovery, despite later good checksum.

## Verified WAL and checkpoint replay boundaries (R079)

Classify last complete frame versus first incomplete byte in exact object; report verified readable prefix, not durability. An undecodable required boundary refuses. Preserve readable abort before partial next Begin pending actual persistence proof.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006).

Verify H1 members from the enrolled exact header and base ancestry under existing frame/footer rules. Reject a gap, wrong predecessor digest, unsealed member or abort-only omission, even when neighbouring committed positions still appear contiguous. Preserve separately the physical terminal and logical commit coordinates exported to the archive coordinator.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-041), [M14-042](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-042), [M14-043](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-043), [M14-044](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-044).

Scan sequentially with the governing frame lengths, ordinal and checksum; never jump across a failed range in search of the next recognizable prefix. Distinguish torn suffix outside an independently proved required boundary from corruption in required history. A readable terminal after a torn required record cannot validate recovery or be assumed to belong to a fresh chain.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input pinned scoped file and authoritative requirement for active or sealed role; output verified prefix observations without selecting authority. Bound each read, consume one contiguous F1 frame only after format checks, then distinguish exact accepted EOF from incomplete framing and report last verified boundary. Drop the per-frame buffers on stop while protecting the pinned object for owner resolution. Exact complete active prefix scans; finding a valid later frame after a bad required one cannot extend that prefix.

## Paired interface R089 · S03

[Integration rule S03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s03) · [Counterpart](../../../crates/samueldb-recovery/src/replay.contract.md).

S03 producer to recovery/src/replay: expose contiguous checked F1 observations tied to the anchored object, its predecessor, exact physical terminal bounds and stop classification. A malformed middle frame means all further byte positions are unverified; do not recover framing by seeking magic. Release buffers on stop while retaining source pins until consumer disposition. Fixture valid prefix, truncated required frame, then valid-looking terminal: only prefix and damage observation.

## Implementation acceptance R094-STORAGE-11

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PREFIX-CLASSIFY: under qualified expected scope scan strictly ordered F1 frames and classify stop relative to independently known required terminal boundary. Run the same physical truncation at byte n against two expected boundaries, one ending before n, one requiring the truncated frame: report damage for required case and separately classify unproved suffix for other. Neither case authorizes automatic repair or skipping to following valid-looking data.

## End-to-end schedule R099-S01-2

[Implementation schedule S01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s01) · [Step 1](../../../crates/samueldb-wal/src/record.contract.md#end-to-end-schedule-r099-s01-1) · [Step 3](../../../crates/samueldb-wal/src/validation.contract.md#end-to-end-schedule-r099-s01-3). Documentary acceptance only; not executed.

S01 scan, phase 2: place the modified record in the middle of required contiguous WAL between otherwise valid frames. Stop at last verified prior boundary and report required damage, without seeking later magic or calling shorter scan complete. Control exact records advances physically through the known end. Drain failed frame reads but retain the owning anchored prefix pin for upstream classification.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build the F1/D1C WAL reader and feed independently fixed bytes with a truncated required middle record followed by plausible framing. Trace exact last accepted boundary and all source reads. Oracle compares available physical extent and independently required end; no accepted post-gap record even if its CRC qualifies. Fault case may preserve required root/prefix pins, but private read accounting must drain without unapproved truncation or salvage.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume scoped StoragePort source, exact expected ordered header/anchor and encoding-owned F1 parsing before yielding contiguous physical observations to sequence/validation, later recovery. Stop at first malformed or incomplete required extent; remaining bytes are not evidence even if frame-looking. Reader owns observed physical state, not checkpoint eligibility, logical terminal selection or speculative salvage from adjacent valid records.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: observed complete anchored physical prefix hands exact coordinates to validator; incomplete required record preserves prior progress but blocks qualified closure and later-frame shortcuts. A potentially unrequired torn tail does not authorize truncate, healing or published terminal evidence. Drain private reads, protect anchored dependencies and let native/recovery owner determine any later qualified maintenance.

## Master clause reconciliation R117 M14-042

[Pinned master clause M14-042](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L749-L749) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-042). Reviewed-partial; design only, runtime NotRun.

Classify truncation separately from unconfirmed I/O or budget exhaustion: after a short transfer, record positively observed bytes and whether provider proved physical extent or ordinary EOF. Only independent required-boundary evidence can determine that a short observed frame is torn required history versus an unverified observation. A timeout or caller-imposed read bound cannot prove absence of terminal bytes and must not authorize truncation or synthesized end-of-segment.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C F1 reader can release checked contiguous physical observations only on exact authorized source, accepted header/role and bounded canonical frames. Plausible terminal beyond damaged required history remains unproved. Stop affected scan while retaining prior observed boundary and source dependencies; requalify authoritative replay cut independently and do not treat torn tail handling as permission to truncate.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: WAL reader consumes allowed StoragePort scoped source, encoding/core and resource bounds. It supplies contiguous checked physical observations; no direct native provider, recovery or transaction linkage to synthesize missing decisions or invoke cleanup after an incomplete read. Torn required history stops at verified boundary and retains evidence for actual authority owner, not scan-forward salvage.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-REQUIRED-TEAR, NotRun: put valid F1 frames before and after a truncated/corrupted required frame, with independently known required coverage. Trace reader's proved contiguous range and physical stop. No acceptance of later recognizable terminal or treating required damage as ordinary EOF. Separate fixture truncates only beyond independently required boundary; distinct diagnostic, no automatic salvage/authority selection in reader.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-019

**Wal large prefix tail stop.**

- **Input and exact expected result:** Feed qualified contiguous D1C WAL holding a large admitted Integer mutation, then fault short-read within its low-magnitude byte at a required frame boundary, leaving a later plausible terminal prefix. Independent observation ends before incomplete required frame; control with exact complete bytes can reach subsequent validated evidence.
- **Scope, failure and reviewer evidence:** Do not infer numeric zero-padding, seek past damage or synthesize later data from magnitude width. Reviewer retains exact physical cutoff and grant versus independent requirement; no automatic truncate or durable status from scan.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L99: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R113 | Review section |
| Serialization | L51: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R123 | Review section |
| Observability | L27: D1C chain reader returns structural evidence (R061) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5E138C768FBA52DD44CD-813FFB0E44 | 12 | requirement_group |
| REQ-5E138C768FBA52DD44CD-6D2BA34116 | 17 | requirement_group |
| TEST-5E138C768FBA52DD44CD-A2E94225D0 | 22 | evidence_group |
| TEST-5E138C768FBA52DD44CD-48C4A42302 | 71 | evidence_group |
| TEST-5E138C768FBA52DD44CD-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Reader consumes authorized pinned StoragePort source, exact authoritative header/anchor and expected active/sealed role and required range, with format/resource grant. It yields only sequential checked physical records/last verified boundary and exact incomplete/failed observations, not selected recovery authority or a decision.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [validation.contract.md](validation.contract.md) · [archive.contract.md](archive.contract.md).

### Normative behaviour and paired verification

**REQ-5E138C768FBA52DD44CD-R151-01.** MUST read sequentially: check expected header role/identity and predecessor when required, shortest exact field lengths, bounded frame extent, CRC and checked expected ordinal. Stop at first invalid or incomplete required frame, never scan forward over damage to plausible magic or a later Commit.

**TEST-5E138C768FBA52DD44CD-R151-01 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R151-01).** Create valid F1 TxBegin ordinal 0, truncated required Mutation ordinal 1 and recognizable valid Commit ordinal 2 beyond damage; require range through 2. Reader returns only contiguous proved prefix to 0 and required-range refusal, not Commit; no salvage or normal write state.

**REQ-5E138C768FBA52DD44CD-R151-02.** MUST distinguish exact clean EOF, structurally checked sealed closure, and an incomplete active suffix outside an independently proved required range. Even a discountable incomplete suffix grants no truncation/reopen or durable proof; retain exact source for owning recovery.

**TEST-5E138C768FBA52DD44CD-R151-02 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R151-02).** Compare two cuts: partial next frame in active object beyond separately proved history, versus same partial bytes inside a sealed/required range. First reports incomplete suffix observation with no right to truncate; second required damage/quarantine. Old selected manifest naming exact valid sealed file active never permits append beyond End.

### Applicability and open decisions

G2 synthetic D1/D1C; H1 additionally requires admitted enrolled lineage and sealed members. No G1-V filesystem access, recovery selection or physical repair.

**Open before D4:** Real positioned reader, checked budget traces, provider-specific torn/error distinction and recovery handoff qualification NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Readable terminal or discardable suffix mistaken for writable Ready.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-5E138C768FBA52DD44CD-R159-01.** The reader MUST report exact sequentially verified prefix and suffix class only; no recovered durable result or in-place resume by read or discount of incomplete suffix.

**TEST-5E138C768FBA52DD44CD-R159-01 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R159-01).** NotRun: Provide valid prefix followed by partial terminal and structurally valid later bytes; stop at partial, no skipped frame, no ordinary Ready.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Readable reserve is not irreversible issue proof. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-5E138C768FBA52DD44CD-R160-01.** Mode3 sequential reader MUST retain exact original identity and terminal-free reservation scope in read evidence without supplying proof of durable burn or ID issue before qualified provider persistence/reachability; stop at torn reserve and do not seek past it.

**TEST-5E138C768FBA52DD44CD-R160-01 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R160-01).** NotRun: Read complete reservation from still-reachable cache with no matching barrier, and separately truncate its frame followed by simulated later valid bytes; readable case remains unqualified for issuance and torn case stops/fences.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-5E138C768FBA52DD44CD-R162-01.** Archive WAL reader MUST consume only checked complete sealed members in pinned scoped order, observe 0x0016 as standalone, and keep all beyond-cut observations private to validation; EOF before verified seal is required corruption and authorizes no repair.

**TEST-5E138C768FBA52DD44CD-R162-01 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R162-01).** NotRun: Select R2 but tear a later reserve in a declared sealed object; refuse inspection with no output and leave source bytes intact.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [protected_authority.contract.md](../../samueldb-recovery/src/protected_authority.contract.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-5E138C768FBA52DD44CD-R163-01.** Protected WAL reader MUST consume an owner-scoped expected member/range only inside the verified root-selected prefix and return bounded structural observations; no staged-suffix promotion, earlier-generation fallback or raw plaintext disposal channel.

**TEST-5E138C768FBA52DD44CD-R163-01 (NotRun; verifies REQ-5E138C768FBA52DD44CD-R163-01).** NotRun: Read valid reserve frame just beyond accepted endpoint; no accepted observation from that range and no earlier slot substituted when current verification fails.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-5E138C768FBA52DD44CD-R224-01.** Verify exact expected store/writer/object and WAL header through Encoding; preflight declared extents without resynchronization; checked retained exact record count; full original ordinal sequence. Reject duplicate reservation/terminal and conflicting scope/tx associations, separately exact batch digest with ordered logical-frame preimage under independently recomputed header digest, exact range/count and next commit position. Validate End only at exact EOF and compare independent preceding digest, original full prefix hash and last local commit position; exact observed digest binds raw immutable bytes even torn, distinct from sealed digest. Complete means structurally complete extent, not physically reachable or terminal-authoritative. Torn reports valid complete prefix only, no inferred missing outcome or resumption. Typed ChunkRef and model semantics/physical completeness stay independent.

**TEST-5E138C768FBA52DD44CD-R224-01 (verifies REQ-5E138C768FBA52DD44CD-R224-01).** Doc67 reserve-only E+F+G exact digest; independent constructed batch frame digest and abort, duplicate/stale/corruption/truncation and budget/cancel controls. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Rev225 exact observed prefix / batch boundary

The scan retains the structural open-Begin state as a private boolean exposed by `has_open_batch`. This does not assert a physical writer is quiescent, a transaction committed, or that an unresolved historical suffix has been repaired. Exact complete candidate suffix geometry derives offsets from scanned record extents and requires the last record end to equal the observed byte length; a torn or foreign-coordinate suffix cannot supply the append boundary. Prefix validation and provider durability remain separate.

Acceptance: exact golden reservation/Begin/mutation/Commit fixture splits at the reservation ending offset 227, yields contiguous Begin through terminal ordinals 1 through 3; one-byte wrong offset/end or wrong first ordinal refuses; torn commit candidate refuses; scan of exact Begin-only prefix reports open batch; same exact standalone Abort suffix yields terminal ordinal 1. Actual owner unit tests run locally; live write admission and rotation are not inferred from a parser result.


## Rev226 — typed exact WAL writer and shared batch digest

**REQ-5E138C768FBA52DD44CD-R226-01.** Reader continues independent batch sequence/identity/coverage and commit position checks; exact canonical batch preimage byte assembly now delegates to the same checked-record digest helper as typed writer so no duplicate digest algorithm. Typed writer remains unable to issue read authorization or terminal receipts. Prior scanner End remains structural only; no live physical End append, authority publication or writable reopen.

**TEST-5E138C768FBA52DD44CD-R226-01 (NotRun in design; verifies REQ-5E138C768FBA52DD44CD-R226-01).** Run previously independent golden and torn/invalid suffix tests, typed writer roundtrip, wrong tx/ordinal/terminal/Intent sequence checks, exact shared digest comparison, cancel/resource zero. Prior diagnostic profile remains isolated. Actual local evidence separately recorded.
