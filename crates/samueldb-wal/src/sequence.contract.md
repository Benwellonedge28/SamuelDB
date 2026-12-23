---
document_id: "SDB-DOC-3A2585F96DD742715B58"
title: "Rust contract: crates/samueldb-wal/src/sequence.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/sequence.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/sequence.contract.md"
implementation_path: "crates/samueldb-wal/src/sequence.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3A2585F96DD742715B58-813FFB0E44","REQ-3A2585F96DD742715B58-6D2BA34116","REQ-3A2585F96DD742715B58-R151-01","REQ-3A2585F96DD742715B58-R151-02","REQ-3A2585F96DD742715B58-R159-01","REQ-3A2585F96DD742715B58-R160-01","REQ-3A2585F96DD742715B58-R224-01"]
test_ids: ["TEST-3A2585F96DD742715B58-A2E94225D0","TEST-3A2585F96DD742715B58-8B424E012D","TEST-3A2585F96DD742715B58-FCECD3959D","TEST-3A2585F96DD742715B58-R151-01","TEST-3A2585F96DD742715B58-R151-02","TEST-3A2585F96DD742715B58-R159-01","TEST-3A2585F96DD742715B58-R160-01","TEST-3A2585F96DD742715B58-R224-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "91fae5158456888ea482bbaf1b3c165f5dccc9ba87750aa23c11569e0fdb89d0"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b4f942cbeddd3d051d4aad064ee3f554ecba2407ecb64e54d3b9385efc9a149c"
paired_requirement_tests: [{"requirement":"REQ-3A2585F96DD742715B58-R151-01","test":"TEST-3A2585F96DD742715B58-R151-01","status":"NotRun"},{"requirement":"REQ-3A2585F96DD742715B58-R151-02","test":"TEST-3A2585F96DD742715B58-R151-02","status":"NotRun"},{"requirement":"REQ-3A2585F96DD742715B58-R159-01","test":"TEST-3A2585F96DD742715B58-R159-01","status":"NotRun"},{"requirement":"REQ-3A2585F96DD742715B58-R160-01","test":"TEST-3A2585F96DD742715B58-R160-01","status":"NotRun"},{"requirement":"REQ-3A2585F96DD742715B58-R224-01","test":"TEST-3A2585F96DD742715B58-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/sequence.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/sequence.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified writer/incarnation and current ordinal produce the next checked frame position.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Advance monotonically within the intended chain and never infer order from transaction IDs.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PositionExhausted fences further admission rather than wrapping ordinal.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Allocate at the supported maximum and verify a subsequent request never returns ordinal zero.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Keep logical commit position, file ordinal and physical terminal cursor distinct with qualified inherited rotation anchor. Abort and seal cannot increase logical commit. The next commit after c20 and abort must be c21 despite file switch.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-036](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-036), [M14-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-037), [M14-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-038).

In local D1C, physical ordinal starts at zero per object and increments checked without wrap; commit position is nonzero and follows the qualified commit frontier, while durable abort has no commit position and occupies a physical terminal. A duplicate ordinal or a missing terminal must not be concealed by contiguous logical commits. Commit and terminal ordering remain distinct domains.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ordered checked frames and qualified predecessor frontier; output separate proposed physical progress and commit position. Compare next ordinal and object identity first, then advance commit only for typed qualified Commit, and prove seal predecessor independently; carry terminal ordinals through abort-only files. Conflicting duplicate terminal observation retains its evidence and releases only disposable decode state. Fixture abort between two commits advances physical coverage while reserving no new logical commit position.

## Paired interface R090 · B04

[Integration rule B04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b04) · [Counterpart](../../../crates/samueldb-wal/src/writer.contract.md).

B04 producer to wal/src/writer: derive next permitted physical frame slot from exact WriterID/object and admitted predecessor evidence, advancing checked ordinal without wrapping. Do not advance logical commit frontier merely for a next physical slot or for an abort-only unit. Do not recycle a slot where an append may have happened. Fixture final representable coordinate cannot generate a wrapped slot, and durable abort claims no logical commit position.

## Implementation acceptance R094-STORAGE-08

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PHYSICAL-AND-LOGICAL: validate object-local ordinal and chain anchor for each frame; advance named logical commit coordinate only for qualified commit and keep distinct terminal identity. Fixture first sealed object contains abort only, second valid first ordinal zero under its own identity and follows predecessor; rotation accepted only under verified ancestry. Reusing ordinal zero within same object rejects, and no logical position is assigned to abort as cleanup.

## End-to-end schedule R100-S07-2

[Implementation schedule S07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s07) · [Step 1](../../../crates/samueldb-wal/src/lib.contract.md#end-to-end-schedule-r100-s07-1) · [Step 3](../../../crates/samueldb-wal/src/log.contract.md#end-to-end-schedule-r100-s07-3). Documentary acceptance only; not executed.

S07 position classification, phase 2: register expected physical ordinal for accepted object, then pause after possible terminal append and lose positive progress proof. Preserve exact original operation and do not create fresh slot/wrap; control verified terminal advances according to named profile, with abort physical identity distinct from logical commit position. Drain per-slot work while maintaining original unresolved proof and fence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: synthetic D1C WAL sequence target records separate physical object/ordinal, exact predecessor and logical commit position. Independent trace puts abort-only sealed member between committed files and attempts to reuse an ordinal within one file. Unchanged logical frontier cannot permit losing the abort, and acceptance of wrapped/duplicated physical identity is no-go. Intentional valid ordinal reset occurs only at qualified new object under verified ancestry.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: take object-qualified writer or accepted reader context and current physical locator; derive checked next ordinal within existing object and retain distinct logical commit/terminal position domains for validator/writer. Source authority confirms predecessor chain through typed observations. Overflow, ambiguous append or unknown required predecessor blocks advancement; no reassigning writer epoch or commit position to make a physical gap appear contiguous.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: fresh exact next ordinal under admitted writer/lineage may support the existing append request; exhausting ordinal refuses before effects. Earlier attempted append with unknown progress freezes that slot and writer/operation scope until owning resolver qualifies exact continued action. Never reset ordinal on same object, translate durable abort to logical commit advance, or reuse slot from elapsed lease alone.

## Master clause reconciliation R118 M14-036

[Pinned master clause M14-036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L743-L743) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-036). Reviewed-partial; design only, runtime NotRun.

Physical order across rotation depends on authoritative complete sealed predecessor and qualified next header, not comparing ordinal numbers from different objects. A replayed older object with legal contiguous local ordinals cannot satisfy next required rotation; same physical coordinate appearing twice in alleged chain is not benign duplicate input. Keep logical commit sequence distinct, including cases with no commit advancement across an abort-only member.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C physical cursor advances only under exact scoped object/writer and verified predecessor relationship; durable abort can move its terminal position without new logical commit. Unproved append or missing rotation ancestry blocks next-slot qualification and terminal outcome. Requalify original attempt and exact anchored continuation before allowing fresh frames; no sequence wrap, guessed progress or refill from another object.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: core scoped identity, encoding/header records and existing StoragePort evidence constrain physical object and ordinal progression. No checkpoint/recovery/transaction dependency to infer current next ordinal from highest logical commit or active rows. Ambiguous append and unverified rotation predecessor keep sequencer fenced until same-scope owner proof; no ordinal wrap or reuse from a timeout.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-ABORT-ROTATION, NotRun: independently construct two sealed chained synthetic objects separated by exact full-object predecessor proof; first contains durable abort-only terminal and second starts ordinal zero under new identity. Review both physical terminal identity and logical commit sequence; no commit increment for abort, no ordinal reset in same object, and source ancestry mismatch refuses even if commit positions look adjacent.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L41: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3A2585F96DD742715B58-813FFB0E44 | 12 | requirement_group |
| REQ-3A2585F96DD742715B58-6D2BA34116 | 17 | requirement_group |
| TEST-3A2585F96DD742715B58-A2E94225D0 | 22 | evidence_group |
| TEST-3A2585F96DD742715B58-8B424E012D | 61 | evidence_group |
| TEST-3A2585F96DD742715B58-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Sequencer consumes scoped writer or pinned reader identity, verified object/chain and current ordinal/terminal/commit frontier. Returns next checked physical locator and separate observed logical coordinates; no transaction scheduling/decision authority.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [writer.contract.md](writer.contract.md) · [reader.contract.md](reader.contract.md).

### Normative behaviour and paired verification

**REQ-3A2585F96DD742715B58-R151-01.** MUST use checked physical u64 ordinal progression starting at 0 per object, preserving distinct nonzero advancing committed positions and terminal physical positions including abort-only objects. A duplicate/gap or exhaustion may not wrap nor derive from TxID.

**TEST-3A2585F96DD742715B58-R151-01 (NotRun; verifies REQ-3A2585F96DD742715B58-R151-01).** Independent fixture object O: TxBegin ordinal0, Mutation1, Commit2 c1, TxAbort3 with no commit, End4. Physical terminal includes abort while commit frontier remains c1; duplicate ordinal2 in place of 3 rejects. Synthetic checked next after max u64 refuses and never returns 0 in O.

**REQ-3A2585F96DD742715B58-R151-02.** MUST freeze attempted ordinal on ambiguous append and authorize continuation/new object only from positively verified scoped progress and qualified lineage/fence. New writer identity cannot overwrite or reuse an old ambiguous slot, and header-only replacement is not an End edge.

**TEST-3A2585F96DD742715B58-R151-02 (NotRun; verifies REQ-3A2585F96DD742715B58-R151-02).** Ambiguous append at ordinal7; caller retries or switches writer generation and attempts ordinal7: refuse absent original resolution. Qualifying new successor only after required old evidence/seal/reachability is verified starts ordinal0 in distinct object; same old slot remains protected.

### Applicability and open decisions

D1/D1C physical coordinate representation only; no semantic transaction-count limit, no G1-V WAL. Registry assigns no new widths.

**Open before D4:** Concrete representation/checked overflow and provider-progress/rotation evidence to be qualified; actual tests NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Reusing attempted ordinal or inventing frontier for abort-only file.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-3A2585F96DD742715B58-R159-01.** An ambiguous append MUST freeze its physical ordinal and not reserve a substitute, and a verified abort-only object MUST not advance commit frontier.

**TEST-3A2585F96DD742715B58-R159-01 (NotRun; verifies REQ-3A2585F96DD742715B58-R159-01).** NotRun: Simulate unknown terminal at ordinal n and attempt new same-slot write; deny. In separate approved abort-only case ordinal advances while frontier unchanged.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Physical ordinal, logical commit position and allocated object high-water differ. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-3A2585F96DD742715B58-R160-01.** Mode3 WAL sequence MUST advance physical ordinal for each verified complete record, never logically commit reservation, and treat allocation H as independently checked owner state. Ambiguous reserve freezes original physical position and cannot permit speculative later H or reused ID.

**TEST-3A2585F96DD742715B58-R160-01 (NotRun; verifies REQ-3A2585F96DD742715B58-R160-01).** NotRun: In one fixture reserve2 then abort with qualified barrier; ordinal grows twice, commit frontier unchanged, qualified next create privately proposes3. Torn case authorizes neither next ordinal nor next issued object.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-3A2585F96DD742715B58-R224-01.** Physical WAL locator ordinal and object file identity are separate u64 coordinates; checked successor never wraps. Candidate allocation high-water uses opaque BE u128 and checked successor independently of commit frontier. No receipt, allocator authority or physical ID conversion.

**TEST-3A2585F96DD742715B58-R224-01 (verifies REQ-3A2585F96DD742715B58-R224-01).** High-water at max refuses; segment ordinal monotonic and terminal positions separately tested. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.
