---
document_id: "SDB-DOC-903842C51B14339ADA5E"
title: "Rust contract: crates/samueldb-backup/src/snapshot.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/snapshot.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/snapshot.contract.md"
implementation_path: "crates/samueldb-backup/src/snapshot.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-903842C51B14339ADA5E-813FFB0E44","REQ-903842C51B14339ADA5E-6D2BA34116","REQ-903842C51B14339ADA5E-R154-01","REQ-903842C51B14339ADA5E-R154-02","REQ-903842C51B14339ADA5E-R162-01","REQ-903842C51B14339ADA5E-R163-01"]
test_ids: ["TEST-903842C51B14339ADA5E-A2E94225D0","TEST-903842C51B14339ADA5E-4F0E64211D","TEST-903842C51B14339ADA5E-8FD252933C","TEST-903842C51B14339ADA5E-R154-01","TEST-903842C51B14339ADA5E-R154-02","TEST-903842C51B14339ADA5E-R162-01","TEST-903842C51B14339ADA5E-R163-01"]
referenced_requirement_ids: ["F19","F58","F64","F75"]
prior_document_sha256: "2e8e81c82c15b1c881006e17b297ee1b6f4fc83e4683313052527ef5a8c3396d"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "70103de60f8288743a19298828413732b9a3779347811e9a3473f1ab25a1e371"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-903842C51B14339ADA5E-813FFB0E44","REQ-903842C51B14339ADA5E-6D2BA34116"],"dependency":["TEST-903842C51B14339ADA5E-8FD252933C"],"verification":["TEST-903842C51B14339ADA5E-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-903842C51B14339ADA5E-R154-01","test":"TEST-903842C51B14339ADA5E-R154-01","status":"NotRun"},{"requirement":"REQ-903842C51B14339ADA5E-R154-02","test":"TEST-903842C51B14339ADA5E-R154-02","status":"NotRun"},{"requirement":"REQ-903842C51B14339ADA5E-R162-01","test":"TEST-903842C51B14339ADA5E-R162-01","status":"NotRun"},{"requirement":"REQ-903842C51B14339ADA5E-R163-01","test":"TEST-903842C51B14339ADA5E-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-backup/src/snapshot.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/snapshot.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized immutable point and durability/pins → checked generation/frontier

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Freeze named positions and record required redo continuity; publish durable metadata only after healthy inspection

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable/Corrupt on missing evidence

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interruption before authority publication retains previous verified view
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Hold exact admitted snapshot proof until every required inventory and evidence reference is sealed. Compaction pressure can pause/refuse, never trim the captured objects. Record actual acquisition and release in scoped drill evidence.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input B1 authorized current-cut request and qualified exclusive source fence; output immutable cut lease with catalog/policy/receipt evidence. Settle or identify admitted decisions, publish required checkpoint, capture exact header-only active bytes and qualify remaining pins before releasing source admission. Unwind private pins on refusal or cancellation without undoing completed checkpoint. A valid header-only member qualifies; copying only the first bytes from an active file containing records does not.

## Paired interface R089 · S06

[Integration rule S06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s06) · [Counterpart](../../../crates/samueldb-backup/src/archive.contract.md).

S06 producer to backup/src/archive: B1 cut lease contains selected store/manifest coordinates, exact private copies of required metadata and an actually header-only active object plus pinned immutable members. Capture header while exclusive writer excludes appends; don't truncate an active file known to contain frames. Transfer lease once, retaining capture ownership until exporter accepts. Fixture later live appends cannot change captured export bytes.

## Implementation acceptance R094-STORAGE-19

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate B1-FREEZE: qualify authorized current cut under source writer fence, then pin exact immutable members and copy required header-only live metadata only after normal checkpoint rules. Fault mutate active WAL after source admission is released: previously captured header bytes still form the original exact B1 view, and later append is excluded. Cancellation unwinds capture ownership after borrowed copy drains without undoing a completed source checkpoint.

## End-to-end schedule R098-S04-1

[Implementation schedule S04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s04) · [Step 2](../../../crates/samueldb-backup/src/archive.contract.md#end-to-end-schedule-r098-s04-2) · [Step 3](../../../crates/samueldb-backup/src/restore.contract.md#end-to-end-schedule-r098-s04-3). Documentary acceptance only; not executed.

S04 B1 capture, phase 1: under authorized synthetic local D1C current cut, freeze same-root catalog/row/outcome and wait for exact header-only active state while writer admission is excluded. Release writer only after immutable proof/buffers and required pins are ready. Inject source append immediately after gate; admitted bundle uses original header, not subsequent bytes. Control rejects deriving header-only state by truncating an active object with records; drain owned staging on refusal.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: synthetic D1C-B1 capture target records exact cut identity, exclusive source admission window and scoped copies of metadata/header-only active bytes. Independent fixture appends immediately after verified capture fence release. Match frozen expected byte digest and receipt/terminal cutoff; any newer bytes or synthesized header from already-framed source fail. Drain copied-member borrowers before releasing pins, without undoing committed checkpoint.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: for synthetic B1 require authorized current source scope and eligible checkpoint plus WAL capture proof under existing ownership. Freeze exact store/manifest/cut and required immutable members, then release writer admission only after captured copies/pins are owned and immutable. Output frozen cut lease to export, not archive completion. Missing actual header-only active state or incomplete receipt coverage cannot be patched by truncation or source refresh.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: exact frozen B1 cut owned with complete source refs can pass capture lease to exporter but is not a completed backup. Missing required outcome or unproved active header identity refuses before handing off; do not substitute later cut or fabricate header-only by dropping frames. Release failed private capture buffers after borrowers drain, preserving completed normal checkpoint and any independent source protection.

## Master clause reconciliation R117 M23-007

[Pinned master clause M23-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1126-L1126) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m23-007). Reviewed-partial; design only, runtime NotRun.

A qualified frozen backup lease protects both exact selected immutable members and deliberately copied small mutable authorities from the admitted cut; later modifications to mutable source labels are irrelevant once the bounded copies are made. Recheck current exporter authorization separately from exact captured metadata before exposing artifact, but do not retarget the captured snapshot to latest. Missing proof or revoked authority refuses export while independent source checkpoint remains valid.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: local B1 capture first accepts a specifically authorized frozen current D1C cut including exact immutable inventory, true header-only active object and retained terminal receipt dependencies. Cut lease is not backup publication. Missing required frozen copy or unresolved authority refuses exporter handoff, draining known-private copy work without undoing a completed source checkpoint or recapturing a different cut as equivalent.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: use authorized source and eligible checkpoint/WAL proofs plus scoped provider and security context under existing allowed dependencies. Backup cannot import transaction or native implementation to pause effects and choose unsupported source state; owner-supplied fence/qualified header freeze is essential. Missing proven coherent inventory at frozen cut stops capture rather than sampling subsequent WAL or inventing header-only state.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet B1-ACTIVE-HEADER-FREEZE, NotRun: qualified local D1C source captures exact checkpoint cut and actually header-only active WAL while scoped writer excluded. Independent expected header bytes and matching receipt coverage set precede capture. Append after fence release; reviewer requires exported cut lease remain unchanged, and rejects alternate attempt that copies a framed file prefix as supposed header-only state. Drain borrowed inputs without undoing existing checkpoint.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L4: literal candidate | Review context |
| Scalability | L77: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-903842C51B14339ADA5E-813FFB0E44 | 12 | requirement_group |
| REQ-903842C51B14339ADA5E-6D2BA34116 | 17 | requirement_group |
| TEST-903842C51B14339ADA5E-A2E94225D0 | 22 | evidence_group |
| TEST-903842C51B14339ADA5E-4F0E64211D | 55 | evidence_group |
| TEST-903842C51B14339ADA5E-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Input B1 authorized current-cut request and qualified exclusive source fence; output immutable cut lease with catalog/policy/receipt evidence. Settle or identify admitted decisions, publish required checkpoint, capture exact header-only active bytes and qualify remaining pins before releasing source admission. Unwind private pins on refusal or cancellation without undoing completed checkpoint. A valid header-only member qualifies; copying only the first bytes from an active file containing recor […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Freeze named positions and record required redo continuity; publish durable metadata only after healthy inspection; existing IDs REQ-903842C51B14339ADA5E-813FFB0E44, REQ-903842C51B14339ADA5E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Dependency check: use authorized source and eligible checkpoint/WAL proofs plus scoped provider and security context under existing allowed dependencies. Backup cannot import transaction or native implementation to pause effects and choose unsupported source state; owner-supplied fence/qualified header freeze is essential. Missing proven coherent inventory at frozen cut stops capture rather than sampling subsequent WAL or inventing header-only state.; existing IDs TEST-903842C51B14339ADA5E-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: Failure decisions: exact frozen B1 cut owned with complete source refs can pass capture lease to exporter but is not a completed backup. Missing required outcome or unproved active header identity refuses before handing off; do not substitute later cut or fabricate header-only by dropping frames. Release failed private capture buffers after borrowers drain, preserving completed normal checkpoint and any independent source protection. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Worksheet B1-ACTIVE-HEADER-FREEZE, NotRun: qualified local D1C source captures exact checkpoint cut and actually header-only active WAL while scoped writer excluded. Independent expected header bytes and matching receipt coverage set precede capture. Append after fence release; reviewer requires exported cut lease remain unchanged, and rejects alternate attempt that copies a framed file prefix as supposed header-only state. Drain borrowed inputs without undoing existing checkpoint.; existing IDs TEST-903842C51B14339ADA5E-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-903842C51B14339ADA5E-813FFB0E44, REQ-903842C51B14339ADA5E-6D2BA34116 and existing verification identifiers TEST-903842C51B14339ADA5E-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized immutable point and durable pin evidence -> frozen named generation/frontier and checked redo coverage.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [backup.contract.md](backup.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-903842C51B14339ADA5E-R154-01.** Snapshot capture MUST bind metadata to the exact frozen generation and not substitute newer catalog observations.

**TEST-903842C51B14339ADA5E-R154-01 (NotRun; verifies REQ-903842C51B14339ADA5E-R154-01).** NotRun: Hold cut at generation 40 then advance catalog to 41 before verification; do not publish mixed-generation descriptor.

**REQ-903842C51B14339ADA5E-R154-02.** Snapshot publication MUST preserve prior verified view on incomplete new continuity proof.

**TEST-903842C51B14339ADA5E-R154-02 (NotRun; verifies REQ-903842C51B14339ADA5E-R154-02).** NotRun: Interrupt new snapshot after data copy but before redo closure; prior verified manifest remains authoritative, new stage not Published.

### Applicability and remaining decisions

Snapshot owns capture evidence only, not transaction commit, checkpoint authority or durable writer grant.

**Open before D4:** Actual durable publication and snapshot pin tests remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.
A same-writer cut means one exact current source admission fence and coherent selected authority, not requiring all historical immutable objects or allocation origins to carry the same WriterID. Retained predecessor and original receipt/allocation locators may legitimately span qualified previous WriterIDs; reject substitution or unproved ancestry, not a verified cross-writer predecessor link. The prior capture may publish an ordinary checkpoint; copying it under the exact lease does not alter logical data.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-903842C51B14339ADA5E-R162-01.** Snapshot MUST bind the selected same-writer cut to exact pinned member identities, logical receipt coverage and physical allocation provenance, withholding success if proof comes from different writer epochs. Source owner may progress separately after pins acquired; no mixing cuts.

**TEST-903842C51B14339ADA5E-R162-01 (NotRun; verifies REQ-903842C51B14339ADA5E-R162-01).** NotRun: Hold F/E/policy/H and counts equal but substitute a different, unproved allocation locator from another writer generation. No qualified capture; original pinned snapshot remains available.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Snapshot MUST bind the entire closed exact cut, keeping a required allocation ledger independent of visible objects or terminal outcomes; unselected protected ID1 stays held. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-903842C51B14339ADA5E-R163-01.** Snapshot MUST bind the entire closed exact cut, keeping a required allocation ledger independent of visible objects or terminal outcomes; unselected protected ID1 stays held.

**TEST-903842C51B14339ADA5E-R163-01 (NotRun; verifies REQ-903842C51B14339ADA5E-R163-01).** Synthetic scope has one reserve-only allocation and zero new rows; omitted allocation witness cannot pass completeness, regardless of equal row counts.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 238 — Detached B1/H1 exact reference fixture

Compare exact separately supplied expected B1 cut and complete ordered original member bytes with retained archive owner. Parse immutable current/meta/manifest/outcome and original member identities, compute exact F0/E0 empty catalog/rows/terminal state plus all original reserve-only WAL allocation evidence and H. BoundSnapshot is private-constructed detached structural binding, never provider pin or source authorization. For other state profiles explicitly report empty_state_checked=false; no claim typed logical state. Actual Doc80 reserve-only H2/F0/E0 positive, missing expected member refuses.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — Exact retained-source archive observation

Rev239 exact reopened source observation compares independently supplied media/cut and current immutable native view before and after. Manifest-selected objects mapped to B1 kinds, complete canonical roster with original Store.meta and selected CURRENT bytes and exact header-only active WAL; absent bootstrap, omitted/foreign/corrupt bytes, later active suffix, wrong media/cut or recheck failure refuses. Charged finite roster; exact source borrow retained in ReopenedSnapshot; recheck compares full original archive again. Require fully recomputed F0/E0 empty/allocated-only state; typed nonempty state held. No positive native authority created by trait, source publication, independent writer or provider qualification.


## Revision 240 — Exact typed B1 state observation

Rev240 verify_reopened_typed_b1 binds the same exact retained source, archive, Checkpoint MaterializedCutProof, independently expected media/cut/H/physical coverage; checks source before/after, complete canonical B1 member bytes and exact checked mixed history with all original terminals known. TypedReopenedSnapshot stores private facts and original borrowed proof/source/archive; recheck repeats matching, including typed state digest. Nonempty typed result not available from structural-only facade or raw caller claims. Wrong expectation, stale actual same-path CURRENT mutation, inadequate work and unqualified owner history refuse. Local separately composed actual native fixture only, no live read/pin/receipt authority.

## Rev242 — typed B1 retention for H1 continuation

The original privately constructed `TypedReopenedSnapshot` retains its exact reopened source, materialized Checkpoint proof, B1 archive and independently expected media/cut/H/coverage. The crate-private `archive` reference allows the Backup H1 structural owner to bind the original independently verified B1 footer, raw manifest and header-only active bytes; no new public authority or raw grant. Consumers cannot create or substitute a typed snapshot merely by supplying a digest or a detached nonempty B1 metadata comparison. Recheck must reproduce the entire verified typed state facts against actual source before and after structural H1 observation. Changed source, stale CURRENT/manifest, different member, missing original physical bytes, insufficient work, cancellation or foreign ledger refuses. The API neither acquires a live source pin nor grants restore/write/read authorization. Existing B1 format and previous standalone empty/reserve-only paths unchanged.

## Rev243 — exact original proof borrow for typed continuation
Only within the existing `archive-typed-fixture` selector, the typed snapshot owner exposes its exact retained Checkpoint proof to the crate-private H1 continuation owner. No public raw proof replacement or detached seed. The original snapshot remains borrowed, so a continuation cannot substitute a separately reconstructed, byte-equal proof. Physical source recheck remains mandatory; this accessor is not a live pin, grant or independent authority.

## Revision 248 — original proof borrow for archive-ID1 staged readback

The existing crate-private original proof accessor is available to the ordinary archive-id1 fixture as well as the archive-typed-fixture continuation. It binds destination readback to the exact original independently verified typed snapshot. Backup obtains fresh sealed and active scans from staged report bytes and asks Checkpoint to repeat exact materialized comparison and full mixed replay. It does not reinterpret original cached typed facts as destination evidence, expose a public proof replacement or expand production authority. Other source recheck requirements remain.
