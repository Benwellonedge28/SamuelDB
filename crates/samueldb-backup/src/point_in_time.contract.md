---
document_id: "SDB-DOC-A6178336836DED38903D"
title: "Rust contract: crates/samueldb-backup/src/point_in_time.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/point_in_time.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/point_in_time.contract.md"
implementation_path: "crates/samueldb-backup/src/point_in_time.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A6178336836DED38903D-F7DBDA700C","REQ-A6178336836DED38903D-DBDCF8E3CB","REQ-A6178336836DED38903D-R154-01","REQ-A6178336836DED38903D-R154-02","REQ-A6178336836DED38903D-R162-01"]
test_ids: ["TEST-A6178336836DED38903D-14F7D18269","TEST-A6178336836DED38903D-C5E10E3BB0","TEST-A6178336836DED38903D-C887F60636","TEST-A6178336836DED38903D-R154-01","TEST-A6178336836DED38903D-R154-02","TEST-A6178336836DED38903D-R162-01"]
referenced_requirement_ids: ["F19","F58","F64","F75","P019","P099"]
prior_document_sha256: "02804687e522d1c2bed93d5756a965efbd6462fe1d6820c4c7f76cb15bfe20b4"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88dc97934b7f8a9141e4e63c400ee7cd1a8bfe7fa1b0376bcbe93b27ee0126ea"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A6178336836DED38903D-F7DBDA700C","REQ-A6178336836DED38903D-DBDCF8E3CB"],"dependency":["TEST-A6178336836DED38903D-C887F60636"],"verification":["TEST-A6178336836DED38903D-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-A6178336836DED38903D-R154-01","test":"TEST-A6178336836DED38903D-R154-01","status":"NotRun"},{"requirement":"REQ-A6178336836DED38903D-R154-02","test":"TEST-A6178336836DED38903D-R154-02","status":"NotRun"},{"requirement":"REQ-A6178336836DED38903D-R162-01","test":"TEST-A6178336836DED38903D-R162-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/point_in_time.rs

**Revision 045 P019:** [Candidate refinement](../../../docs/implementation/269-p019-wall-clock-restore-targeting.md). Existing authority remains controlling.

**SDL-T1 seam:** Expose exact immutable selected-state evidence to authorized historical read consumers; never resolve a missing target to live or a nearest snapshot. [Historical binding](../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md).

**H1 seam:** H1 selects BaseCheckpoint, CommitThrough(n), or a verified terminal cursor. Do not approximate time, infer a missing target, or promote a historical view to writer. [H1 design](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/point_in_time.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized cut coordinate and backup chain/key profile → isolated validation and restore status

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve explicit frontier, check continuous logs and fresh writer/key epoch, leave source untouched

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
AmbiguousTarget or Corrupt on missing/incompatible chain

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Restore to named early position only, newer corrupted range does not silently pass
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Drill records requested selector and actual physical terminal boundary including mapping basis. Compare target and qualified adjacent boundary without exposing later protected receipts. Abort sharing commit position distinguishes CommitThrough from TerminalThrough even if row digest is unchanged.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006).

H1 restore accepts the explicit in-range commit or terminal selector only after validating source/base/extent identity and exact continuity. Resolve terminal at an abort-only boundary with correct original receipt evidence, not merely equivalent rows. Refuse a time guess or a request beyond the verified archived tail. Result remains isolated and read-only.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input authorized isolated destination, verified B1/H1 ancestry and explicit supported selector; output read-only exact-cut state. Resolve commit versus terminal mapping from proved coverage before opening replay workspace, pin source evidence through its consumed horizon and discharge scratch on failed attempts. Exact abort terminal distinguishes equal-row cuts by receipt visibility; a desired later clock time unsupported by H1 does not pick a nearest commit.

## Paired interface R089 · S07

[Integration rule S07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s07) · [Counterpart](../../../crates/samueldb-wal/src/archive.contract.md).

S07 consumer of wal/src/archive verified extent: verify current authority, exact enrolled B1/H1 identities and physical continuity before mapping admitted selector, then apply only the requested qualified horizon into isolated read-only staging. Missing abort-only member fails even with consecutive commit positions; drain temporary staging and retain only required evidence. Fixture TerminalThrough on abort distinguishes same-row cuts; no nearest commit or wall-clock fallback.

## Implementation acceptance R094-STORAGE-22

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NAMED-CUT: match permitted selector and exact verified available commit/terminal boundary before isolated replay. Fixture adjacent targets show equal visible rows but different eligible durable abort receipt; expected terminal-aware inspection results must differ. Request one terminal beyond published H1 tail fails without opening normal readiness or selecting a wall-clock approximation. Drain isolated buffers without consuming source pins needed by concurrent protection owners.

## End-to-end schedule R098-S05-3

[Implementation schedule S05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s05) · [Step 1](../../../crates/samueldb-wal/src/archive.contract.md#end-to-end-schedule-r098-s05-1) · [Step 2](../../../crates/samueldb-backup/src/incremental.contract.md#end-to-end-schedule-r098-s05-2). Documentary acceptance only; not executed.

S05 H1 inspect, phase 3: ask for commit and exact terminal selectors on either side of abort-only boundary; use only complete verified new extent under authorized isolated read-only session. Control equal visible rows differ in eligible scoped abort receipt across terminal boundary; omitted-middle or uncertain extend cannot support requested later selector and no wall-clock nearest fallback. Release failed scratch; do not erase source pins required by other readers.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: for optional named H1 local synthetic inspection, compare actual selected commit and terminal cut and requested original scoped receipt lookup against independently enumerated sealed-member inventory. Fixture two cuts yield identical rows but one has durable abort receipt; exact terminal inspection results differ accordingly. Beyond-tail or clock-based unsupported selector cannot choose a nearby commit or writable destination. Cleanup isolated scratch on refusal without changing source.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact authorized verified B1/H1 pair, published retained extent and explicit supported commit/terminal selector before acquiring isolated target and submitting replay to recovery. Return read-only inspected scope and named cutoff if full proof succeeds, not writer lease. Beyond range, missing sealed dependency or unsupported time selector refuses without using nearest commit or live source state.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: eligible named H1 commit/terminal selector inside verified extent can drive isolated inspected state; unsupported selector or out-of-range physical terminal refuses, even when adjacent cut rows match. Qualified bytes but unresolved original archive publication cannot extend advertised history. Release private target scratch on refusal; source stays unchanged and original inspection/backup owner must requalify, never choose nearest time or writer promotion.

## Master clause reconciliation R118 M23-008

[Pinned master clause M23-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1127-L1127) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-008). Reviewed-partial; design only, runtime NotRun.

For bounded H1, selector resolution must preserve the declared selector type in returned inspection evidence. If two accepted terminal boundaries share one logical position, a terminal-target cannot reinterpret it as CommitThrough to avoid showing missing eligible receipt. Distinguish requested boundary, actual verified physical selection and applicable history in redacted output. An unprovable mapping refuses, never estimates using clock or nearest known rows.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: H1 named terminal/commit inspection requires authorized exact base and proved published sealed coverage plus separately scoped isolated destination. Commit and terminal selection cannot be collapsed; equal rows do not override distinct receipt eligibility. Out-of-coverage or unsupported wall-clock requests stop without closest-cut fallback or writable release, leaving already verified published history usable at its existing scope.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: optional H1 consumes known verified exact B1/extent, WAL cutoff evidence and authorized isolated recovery through allowed recovery/storage/security seams. No direct query/schema migration or service ready ownership to reopen writable or select wall-clock default. Unavailable terminal range stops exact target qualification; do not pick nearest commit or silently borrow later live history.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet H1-COMMIT-VS-TERMINAL, NotRun: authorized isolated selectors target a commit and later abort-only physical terminal at unchanged committed position. Independently list expected same rows and distinct eligible receipt presence. Bound parsed selector, exact artifact/cut and actual result; reviewer refuses any selector conflation, beyond-tail nearest cut, implicit wall-clock PITR or stronger writer readiness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A6178336836DED38903D-F7DBDA700C | 18 | requirement_group |
| REQ-A6178336836DED38903D-DBDCF8E3CB | 23 | requirement_group |
| TEST-A6178336836DED38903D-14F7D18269 | 28 | evidence_group |
| TEST-A6178336836DED38903D-C5E10E3BB0 | 67 | evidence_group |
| TEST-A6178336836DED38903D-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: Input authorized isolated destination, verified B1/H1 ancestry and explicit supported selector; output read-only exact-cut state. Resolve commit versus terminal mapping from proved coverage before opening replay workspace, pin source evidence through its consumed horizon and discharge scratch on failed attempts. Exact abort terminal distinguishes equal-row cuts by receipt visibility; a desired later clock time unsupported by H1 does not pick a nearest commit. | Review applicability and completeness |
| Required behaviour | L19–23, Behavior and invariants; L20: Resolve explicit frontier, check continuous logs and fresh writer/key epoch, leave source untouched; existing IDs REQ-A6178336836DED38903D-F7DBDA700C, REQ-A6178336836DED38903D-DBDCF8E3CB | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R128; L102: Dependency check: optional H1 consumes known verified exact B1/extent, WAL cutoff evidence and authorized isolated recovery through allowed recovery/storage/security seams. No direct query/schema migration or service ready ownership to reopen writable or select wall-clock default. Unavailable terminal range stops exact target qualification; do not pick nearest commit or silently borrow later live history.; existing IDs TEST-A6178336836DED38903D-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: Failure decisions: eligible named H1 commit/terminal selector inside verified extent can drive isolated inspected state; unsupported selector or out-of-range physical terminal refuses, even when adjacent cut rows match. Qualified bytes but unresolved original archive publication cannot extend advertised history. Release private target scratch on refusal; source stays unchanged and original inspection/backup owner must requalify, never choose nearest time or writer promotion. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R132; L108: Worksheet H1-COMMIT-VS-TERMINAL, NotRun: authorized isolated selectors target a commit and later abort-only physical terminal at unchanged committed position. Independently list expected same rows and distinct eligible receipt presence. Bound parsed selector, exact artifact/cut and actual result; reviewer refuses any selector conflation, beyond-tail nearest cut, implicit wall-clock PITR or stronger writer readiness.; existing IDs TEST-A6178336836DED38903D-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A6178336836DED38903D-F7DBDA700C, REQ-A6178336836DED38903D-DBDCF8E3CB and existing verification identifiers TEST-A6178336836DED38903D-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit authorized selector and qualified backup chain/key context -> isolated exact-cut result or refusal.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [incremental.contract.md](incremental.contract.md) · [restore.contract.md](restore.contract.md).

### Normative behaviour and paired acceptance

**REQ-A6178336836DED38903D-R154-01.** Point-in-time resolution MUST refuse ambiguous selection instead of choosing newest surviving backup.

**TEST-A6178336836DED38903D-R154-01 (NotRun; verifies REQ-A6178336836DED38903D-R154-01).** NotRun: Use two incomparable source histories with same display timestamp and no exact selector; return ambiguous without target creation.

**REQ-A6178336836DED38903D-R154-02.** Point-in-time restore MUST validate continuous required interval through selected cut and avoid replay beyond it.

**TEST-A6178336836DED38903D-R154-02 (NotRun; verifies REQ-A6178336836DED38903D-R154-02).** NotRun: Select commit 27 from continuous through 29; ensure commit 28 and 29 effects absent in isolated view.

### Applicability and remaining decisions

Recovery executes under corresponding qualified reader; no writer promotion or source mutation.

**Open before D4:** Selector semantics and replay oracle per profile remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-A6178336836DED38903D-R162-01.** Point-in-time coordinator MUST require authorized exact B1-ID1 and H1-ID1 cuts, privately prove the full sealed extent, and publish only the exact isolated read-only selection with F/E/policy/H, allocation digest, last included physical position and separate receipt eligibility.

**TEST-A6178336836DED38903D-R162-01 (NotRun; verifies REQ-A6178336836DED38903D-R162-01).** NotRun: Range contains reserve R2, commit C1, abort A, reserve R3; AllocationThrough(R2), CommitThrough(C1), TerminalThrough(A), and BaseCheckpoint report distinct exact cuts and do not expose R3.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 238 — Detached B1/H1 exact reference fixture

Actual H1-ID1 exact 104-byte header, 112-byte prefixes and independent expected footer; require fully recomputed empty/allocated-only B1 base, exact base active header, manifest ancestry and prior sealed IDs, complete actual selected WAL-owner sealed scans, predecessor/first-last bounds and global reserve H monotonicity including later suffix. Structural CommitThrough or exact physical allocation/commit/abort locator only, no approximate selection. Actual private assembler writes verified sealed original member extents into charged bytes, self-checking structure only; independent footer required to bind inspection. Does not provide catalog/row old-version/receipt replay or target authority.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.

## Rev242 — nonempty typed B1 structural continuation

The private B1/H1 fixture profile admits structural suffix inspection only from the already owner-verified `TypedReopenedSnapshot`; detached nonempty `BoundSnapshot` remains insufficient. `assemble_typed_base_h1` and `inspect_typed_base_h1` use the same single H1 structural wire codec as prior empty/allocated-only B1, no duplicate format or unreviewed dependency. The selected old F/H and exact B1 footer/header/writer/object/store, original manifest predecessor and entire ordered earlier sealed-object list constrain new suffix scans. H increments only on contiguous independent Reservation records. A later row commit increments F without falsely allocating. A later abort shares F but has its own physical identity; no inferred terminal proof from the coordinates. The caller separately pins the expected footer for inspection; generated footer alone is not authority.

`TypedBaseH1` retains the original typed B1 owner borrow and immutable H1 checked history. `checked_history` and `select` recheck actual original source, same resource grant ledger, exact B1/H1 identity and selected structural facts; inaccessible or changed source refuses subsequent observation. No structural selection implies typed replay, semantic state, authorized read, promotion, retention or writable destination. A separate Recovery owner may consume the exact checked history while independently verifying the complete prior owner-proved B1 and same original suffix; no reconstruction of typed state from H/F/E or a seed label. Checked cleanup after every failed post-check, no serialization changes or fixed semantic limits.

Acceptance: actual Native reopened typed B1 with F6/E2/H4 and complete original WAL7, actual header-only active WAL8, structurally valid F7 mixed typed write at ordinal3, reservation ID5 ordinal4, later abort ordinal5, End6. Verify original independent B1 and H1 byte/hash values, select F7 with H4 then H5 and distinct terminal kinds, refuse recycled H4 despite rehashed exact frames, prior-position selection, wrong prior IDs, wrong predecessor/position/footer, untyped nonempty B1, stale physical CURRENT, insufficient work and cancellation. Recovery's separate exact combined replay may qualify the fixture's actual resulting relation and KV rows, not confer public authority. Existing genesis and reserve-only structural profiles continue to pass.

## Rev243 — same-source typed continuation owner handoff
The existing `TypedBaseH1` structural owner exposes only crate-private exact original proof and original B1 cut for the selected typed fixture wrapper when `archive-typed-fixture` is admitted. The wrapper uses original borrow identity, not a public caller-supplied substitute. Structural H1 inspection and selection remain semantic-neutral; no direct Recovery/native/Encoding edge added. Original reopened source, independent B1 footer, manifest and active scope, exact sealed suffix and requested actual cut remain checked. A stale source cannot confer a fresh typed observation.
