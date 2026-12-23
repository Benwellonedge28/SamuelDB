---
document_id: "SDB-DOC-857182EB5B6D53167C46"
title: "Rust contract: crates/samueldb-wal/src/archive.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 239
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/archive.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/archive.contract.md"
implementation_path: "crates/samueldb-wal/src/archive.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-857182EB5B6D53167C46-813FFB0E44","REQ-857182EB5B6D53167C46-6D2BA34116","REQ-857182EB5B6D53167C46-R151-01","REQ-857182EB5B6D53167C46-R151-02","REQ-857182EB5B6D53167C46-R162-01","REQ-857182EB5B6D53167C46-R238-01","REQ-857182EB5B6D53167C46-R239-01"]
test_ids: ["TEST-857182EB5B6D53167C46-A2E94225D0","TEST-857182EB5B6D53167C46-74354F9D29","TEST-857182EB5B6D53167C46-C887F60636","TEST-857182EB5B6D53167C46-R151-01","TEST-857182EB5B6D53167C46-R151-02","TEST-857182EB5B6D53167C46-R162-01","TEST-857182EB5B6D53167C46-R238-01","TEST-857182EB5B6D53167C46-R239-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "e6f66a6658e85efd72c38fc28468c551bf76e1a647b519b9de31d7596adf4f22"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a94d4ad226fd002bbbc0d230af384c10ce8bfbc5d6450a06e426a7d3a990646b"
paired_requirement_tests: [{"requirement":"REQ-857182EB5B6D53167C46-R151-01","test":"TEST-857182EB5B6D53167C46-R151-01","status":"NotRun"},{"requirement":"REQ-857182EB5B6D53167C46-R151-02","test":"TEST-857182EB5B6D53167C46-R151-02","status":"NotRun"},{"requirement":"REQ-857182EB5B6D53167C46-R162-01","test":"TEST-857182EB5B6D53167C46-R162-01","status":"NotRun"},{"requirement":"REQ-857182EB5B6D53167C46-R238-01","test":"TEST-857182EB5B6D53167C46-R238-01","status":"NotRun"},{"requirement":"REQ-857182EB5B6D53167C46-R239-01","test":"TEST-857182EB5B6D53167C46-R239-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-wal/src/archive.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/archive.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Sealed segments, recovery bounds and retention pins produce immutable archive references.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify contiguous predecessors and keep referenced source range until protected readers release it.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ArchiveGap keeps affected chain ineligible for complete restore.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove one sealed predecessor and verify archive cannot mark the claimed interval complete.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Exported sealed retention binds physical terminal interval, object, first/last ordinal and predecessor independently of logical commit range. Abort-only artifact is required evidence and not an empty redundant member.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006).

For H1 local synthetic mode-2, enroll the exact authorized verified B1 base, source lineage and active header identity; require first exact identity sealed and each later full-object predecessor digest. Export cumulative immutable bytes, including abort-only members, with independent verification and destination barriers before recording the published tail. Replacement of a header-only file without the required seal needs a new B1 base, not a synthetic bridge.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-045](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045), [M23-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m23-001).

For the bounded H1 capability, retain exact required source predecessors through qualified publication of a verified cumulative archive extent, as well as any independent replay/backup owners. A successful export does not make source WAL eligible for deletion when another pin persists. Base-only B1 and isolated H1 history are separate capabilities; no time-based coverage or production claims.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input enrolled B1 base, exact captured active header and verified sealed D1C chain; output H1 cumulative immutable extent only for that base. Validate first sealed identity/header and each later predecessor using exact digests; include abort-only members and enforce bounded copying before publication. Keep needed source pins while the admitted attempt is live. A same-ID header under different exact bytes or an unsealed header replacement without bridge must require fresh B1 rather than guessed continuity.

## Paired interface R089 · S07

[Integration rule S07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s07) · [Counterpart](../../../crates/samueldb-backup/src/point_in_time.contract.md).

S07 producer to backup/src/point_in_time: construct H1 coverage only from exact enrolled B1 identity, first sealed object matching captured header, continuous full-object predecessor digests and complete authorized terminal sequence. Publish cumulative bytes before reporting extent; hold required pins through completion or uncertainty. Fixture abort-only member between two commit-bearing objects is neither optional nor replaceable by a new empty header.

## Implementation acceptance R095-STORAGE-26

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate H1-EXACT-FIRST-EDGE: inject two sealed sources with equal logical commit range, one matches enrolled B1 active header identity and predecessor, one uses later replacement header with equivalent visible rows. Only exact anchored first edge may extend; header-only replacement without admitted seal requires new B1 rather than synthetic link. Keep prior immutable extent and owning pins, and release only private staging for failed extension.

## End-to-end schedule R098-S05-1

[Implementation schedule S05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s05) · [Step 2](../../../crates/samueldb-backup/src/incremental.contract.md#end-to-end-schedule-r098-s05-2) · [Step 3](../../../crates/samueldb-backup/src/point_in_time.contract.md#end-to-end-schedule-r098-s05-3). Documentary acceptance only; not executed.

S05 H1 enroll, phase 1: begin from exact verified B1 named active header, slot, scoped lineage and required pins. Provide three candidate sealed objects, with middle abort-only. Control verifies exact first previously active identity/header and full predecessor chain; omit middle object and fail even if committed positions appear consecutive. Hold input dependencies until owner outcome; an unsealed unrelated header-only replacement receives no synthetic bridge.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: optional local H1 source adapter records exact B1 enrolled active header, sealed full-object predecessors, terminal coverage and published extent. Independently replace the first active-header identity with later header while preserving visible rows; extension must refuse without fabricating a seal or advancing archive coverage. Correct control verifies the whole cumulative chain, keeping required source pins through fresh confirmed destination publication.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: optional H1 uses an admitted exact B1 enrollment reference passed through existing owner scope, not a dependency on backup crate. Require independently verified sealed D1C physical identity, predecessor digests and retained interval before returning immutable eligible extent facts to backup coordinator. Active/unsealed replacement or missing abort-only member prevents safe extension, with no bridge fabrication from adjacent logical commit coordinates.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified sealed H1 ancestry bound to original enrolled B1 permits a fresh cumulative extent candidate, not new durable history before qualified publish. Header replacement with no required seal or missing abort-only predecessor refuses; old extent retains its existing coverage. Uncertain publish resolves original attempt and source pins remain as needed. Only explicitly authorized fresh B1 can establish new chain, never fake edge or silent retry.

## Master clause reconciliation R117 M14-045

[Pinned master clause M14-045](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L752-L752) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-045). Reviewed-partial; design only, runtime NotRun.

Archive coverage only removes a retention dependency if the specific owner permits that qualified artifact to satisfy its obligation under exact scoped proof. An archived terminal may still pin native source due to active resolver, eligible A/B root or incomplete independently held recovery requirement. Emit archived range separately from reclaim eligibility and never infer that a copied or newly published file retires another owner's required physical evidence.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional local H1 extent first qualifies from verified B1 enrollment and exact sealed first member/header identity, contiguous full-object predecessor chain and authorized terminal coverage, including abort-only members. Missing seal, changed header-only replacement or unverifiable custody stops extension. Keep previously published extent independent; never invent bridge, promise arbitrary time PITR or infer continuous production shipping.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: optional local H1 archive path reuses allowed core/storage-api/encoding/provider evidence and receives exact enrolled B1 lineage as an owner-scoped input. Do not import backup crate's artifact/job implementation or infer authorized archive history from WAL filenames. Unknown exact anchor, missing sealed predecessor or abort-only frame blocks contiguous extent, leaving published/custody decisions with backup.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet H1-ENROLLED-FIRST-HEADER, NotRun: from independently frozen authorized B1 header choose exact first sealed continuation and alternate later header-only replacement with identical logical frontier. Only exact original enrolled header identity may establish first edge under present H1 rules. Capture chain digests, original active locator and admitted member boundaries; reviewer rejects synthetic bridge, unsealed backfill or new archive coverage announced merely from later valid frames.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-857182EB5B6D53167C46-813FFB0E44 | 12 | requirement_group |
| REQ-857182EB5B6D53167C46-6D2BA34116 | 17 | requirement_group |
| TEST-857182EB5B6D53167C46-A2E94225D0 | 22 | evidence_group |
| TEST-857182EB5B6D53167C46-74354F9D29 | 67 | evidence_group |
| TEST-857182EB5B6D53167C46-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

WAL validates and hands immutable sealed physical extent facts to the admitted archive/backup owner. Inputs: authorized H1 enrollment, exact B1 base and captured active header, source lineage, scoped pinned objects, verified seal and predecessor evidence, copy budget. Output: candidate cumulative extent with distinct physical and commit coordinates; destination publication and restore belong to backup/recovery.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [346-r051-wal-checkpoint-contract.md](../../../docs/implementation/346-r051-wal-checkpoint-contract.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [reader.contract.md](reader.contract.md).

### Normative behaviour and paired verification

**REQ-857182EB5B6D53167C46-R151-01.** MUST require exact enrolled B1 base and first sealed object header identity/bytes, and each later predecessor full-object digest and seal. Include abort-only objects even when their logical commit interval is empty; an unsealed header replacement without exact required seal cannot bridge H1 history.

**TEST-857182EB5B6D53167C46-R151-01 (NotRun; verifies REQ-857182EB5B6D53167C46-R151-01).** Enroll B1 at c20 with exact active header H. Seal abort-only object then commit c21 in its successor. Remove abort-only member while retaining adjacent logical commit coordinates: history extension refuses; original coverage unchanged. Replace H by same ID but altered header, or by an unsealed replacement: no fabricated bridge, fresh explicitly authorized B1 required.

**REQ-857182EB5B6D53167C46-R151-02.** MUST retain all necessary source pins throughout bounded export and independent destination byte/digest/barrier verification; publishing a cumulative extent does not authorize physical retirement, and unknown destination publication resolves the original attempt.

**TEST-857182EB5B6D53167C46-R151-02 (NotRun; verifies REQ-857182EB5B6D53167C46-R151-02).** Copy a complete two-member chain to staging. Inject lost destination-barrier response while an old reader pin remains, verify no published extension or source release inferred. Resolve original attempt to a verified destination and prove reader pin still blocks reclamation; dropping archive scratch alone releases no protected WAL.

### Applicability and open decisions

Optional qualified H1 local synthetic mode-2 only. G1-V does not access WAL; base B1 is a distinct capture capability. No time-based/PITR or destination authority implied.

**Open before D4:** Exact H1 provider/barrier qualification, approved backup owner publication evidence and real copy/restore fault tests remain open; all acceptance cases NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-857182EB5B6D53167C46-R162-01.** H1-ID1 WAL coverage supplier MUST require same-mode enrolled B1-ID1 exact first live-active header now fully sealed, then all verified whole-file predecessors/seals in order, including reserve-only and abort-only objects with empty logical commit intervals; report typed physical coverage, never archive authorization or publication.

**TEST-857182EB5B6D53167C46-R162-01 (NotRun; verifies REQ-857182EB5B6D53167C46-R162-01).** NotRun: First captured header matches, middle object carries only R3 and final object commits C1; omission of middle, substitution of a later header, or a same-F chain with a partial sealed reserve all fail.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 238 — Exact archive-id1 structural owner

**REQ-857182EB5B6D53167C46-R238-01.** Read-only archive-id1 structural owner verifies caller supplied original B1 active 64-byte header, exact first identity/predecessor/store/commit context, original prior sealed object inventory, complete ordered immutable mode3 members via original scanner, seals and whole-object predecessor digest, unique physical object identities (including B1 prior inventory), no empty bridge or truncated slice, independent logical commit frontier and reservation/abort-only member evidence. A valid physical abandoned nonterminal batch is not a terminal. Exact post-base Commit or original WriterID/file/ordinal kind selection only after all members validated. Backup binds verified B1, expected exact H1 footer, source enrollment and pins, external scope/current authorization; Recovery verifies all semantic replay and cutoff, no live restore/publication. Return complete charged scans, explicit nested settlement on success/refusal; cancellation and checked extents, no semantic cap.

**TEST-857182EB5B6D53167C46-R238-01 (NotRun in design; verifies REQ-857182EB5B6D53167C46-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — exact typed multi-member historical regression

REQ-857182EB5B6D53167C46-R239-01: A wholly verified structural H1 chain MUST preserve exact ordered sealed member identities, including abort-only bridges with zero local commit, across distinct WriterIDs. Historical commit and physical allocation/abort lookups MUST resolve the exact intended coordinate without latest fallback, foreign grant or descriptor substitution. Structural proof MUST remain distinct from typed canonical request verification: valid rehashed framing with a changed logical mutation cannot substitute for the original request digest. No cross-segment typed genesis proof, live source enrollment, typed destination restoration, writer retirement or publication is derived by this role.

TEST-857182EB5B6D53167C46-R239-01 (NotRun documentary obligation): Actual owner fixture builds one exact typed Create committed at F1, a second sealed reserve-only allocation plus Abort (H3 with unchanged F/E), followed by a third sealed member containing two typed two-effect row commits F2/F3; compare existing historical Create/row verification and exact locator API, wrong WriterID/kind/descriptor/grant and omitted/corrupt middle or suffix. Fully re-encode/re-hash later mutation against unchanged original request digest; structural chain remains only an inert candidate and typed row verifier refuses altered request. All resource custody settles. Separately link the actual Transaction ReplayState over the first two observed scans, verify exact reserve-only/abort and stale seal transition, conflict and explicitly seeded retirement controls; the existing row-only cross-segment candidate refuses and caller must not fabricate authority. Native fixture evidence remains separate; no new dependency or public authority.
