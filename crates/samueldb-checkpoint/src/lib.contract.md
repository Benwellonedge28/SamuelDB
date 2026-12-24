---
document_id: "SDB-DOC-A901820808E33B9666AB"
title: "Rust contract: crates/samueldb-checkpoint/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-checkpoint/src/lib.contract.md"
implementation_path: "crates/samueldb-checkpoint/src/lib.rs"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A901820808E33B9666AB-813FFB0E44","REQ-A901820808E33B9666AB-6D2BA34116","REQ-A901820808E33B9666AB-R151-01","REQ-A901820808E33B9666AB-R151-02","REQ-A901820808E33B9666AB-R159-01","REQ-A901820808E33B9666AB-R224-CKP-01","REQ-A901820808E33B9666AB-R225-CKP-01","REQ-A901820808E33B9666AB-R226-01","REQ-A901820808E33B9666AB-R228-TYPED-HISTORY-01","REQ-A901820808E33B9666AB-R240-01"]
test_ids: ["TEST-A901820808E33B9666AB-A2E94225D0","TEST-A901820808E33B9666AB-BD8C88C062","TEST-A901820808E33B9666AB-8FD252933C","TEST-A901820808E33B9666AB-R151-01","TEST-A901820808E33B9666AB-R151-02","TEST-A901820808E33B9666AB-R159-01","TEST-A901820808E33B9666AB-R224-CKP-01","TEST-A901820808E33B9666AB-R225-CKP-01","TEST-A901820808E33B9666AB-R226-01","TEST-A901820808E33B9666AB-R228-TYPED-HISTORY-01","TEST-A901820808E33B9666AB-R240-01"]
referenced_requirement_ids: ["F11","F19"]
prior_document_sha256: "352c970d63eae21d1ebd09114247185e835006808810457935860b1f789ce104"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8d0a56047d60c39c78049f353a31b205b25e5c2a6693fdc212859a6cbbfc9a77"
paired_requirement_tests: [{"requirement":"REQ-A901820808E33B9666AB-R151-01","test":"TEST-A901820808E33B9666AB-R151-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R151-02","test":"TEST-A901820808E33B9666AB-R151-02","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R159-01","test":"TEST-A901820808E33B9666AB-R159-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R224-CKP-01","test":"TEST-A901820808E33B9666AB-R224-CKP-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R225-CKP-01","test":"TEST-A901820808E33B9666AB-R225-CKP-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R226-01","test":"TEST-A901820808E33B9666AB-R226-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R228-TYPED-HISTORY-01","test":"TEST-A901820808E33B9666AB-R228-TYPED-HISTORY-01","status":"NotRun"},{"requirement":"REQ-A901820808E33B9666AB-R240-01","test":"TEST-A901820808E33B9666AB-R240-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-checkpoint/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-checkpoint/src/lib.rs` · **Owner:** [checkpoint authority](../../../docs/implementation/crates/checkpoint.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the checkpoint boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for checkpoint; bind declared sibling modules (checkpoint, coordinator, metadata, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Recovery boundary and independently checked evidence (R081)

Keep private staging and physical image validation distinct from an authoritative published checkpoint in exported surface types. Ordinary callers may consume verified publication evidence but cannot mint it by constructing a descriptor or testing a digest. A valid unpublished object remains only an inspection candidate and library import cannot trigger publication.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Checkpoint façade exposes candidate validation independently of authoritative publication. Use phase-specific evidence to hand off bounded images and qualified published anchors; no unchecked constructor, public mutable scratch handle, or generic successful boolean may stand in for publication. On rejected handoff release private resources while leaving protected predecessor pins. Fixture verified image plus ambiguous coordinator result cannot enter reclaim interface as a published anchor.

## Paired interface R091 · H10

[Integration rule H10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h10) · [Counterpart](../../../crates/samueldb-recovery/src/lib.contract.md).

H10 producer boundary to recovery/src/lib: provide private candidate and published-checkpoint proofs as distinct existing phase types; only the qualified publication authority supplies current checkpoint proof, bound to selected root and exact physical/logical frontier. Failed or unknown publication retains required references. Fixture verified private image is inspectable but cannot satisfy an input demanding published authority, even with all member digests matching.

## Implementation acceptance R096-STORAGE-07

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NO-PUBLIC-PUBLISH-SHORTCUT: simulate qualified candidate and exact selected-slot installation lacking confirmed namespace durability. Exported candidate and structural report remain inspectable but cannot be passed as authoritative published checkpoint. Resolver keeps exact original attempt and protective pins; once independent full proof qualifies, published evidence must refer to that same cut. No public constructor can turn arbitrary descriptor bytes into it.

## End-to-end schedule R100-S08-1

[Implementation schedule S08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s08) · [Step 2](../../../crates/samueldb-recovery/src/recovery_state.contract.md#end-to-end-schedule-r100-s08-2) · [Step 3](../../../crates/samueldb-recovery/src/redo.contract.md#end-to-end-schedule-r100-s08-3). Documentary acceptance only; not executed.

S08 evidence gate, phase 1: present private verified D1C checkpoint image alongside same exact independently published scope/control anchor. Control can pass owner-visible published checkpoint proof into recovery; fault private image plus lost slot result remains inspectable only, and published-proof construction cannot coerce it. Discard unpublished scratch only if proved unreachable; retain validated old coverage pins when outcome uncertain.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: use public checkpoint façade acceptance target to distinguish private descriptor, validated candidate and owner-issued publication proof. Independently script witnessed slot write with lost parent barrier. Static negative cannot construct publication evidence from caller-supplied descriptor, while runtime case remains original cut uncertainty. Gate fails on early Ready, retention release or implicit profile promotion; drain stage borrowers within their own lease.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose private plan, checked candidate and qualified owner publication as distinct checkpoint phases using existing StoragePort, WAL and snapshot vocabulary. Caller recovery/backup consumes only scope-qualified published evidence where authority required; constructible descriptor does not mint it. Interrupted stage may be inspected where permitted but cannot trigger ordinary Ready or reclaim; no dependency back from checkpoint into recovery.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: descriptive image and verified candidate remain separate from owner-issued publication proof. Lost slot/parent barrier status blocks published handoff and any reclaim consumer; preserve old scope and original candidate until owner Resolve. Known never-submitted candidate may release borrower-scoped work; no public conversion, unrelated file or same row high-water may stand in for qualified receipt.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A qualified publication receipt is historical evidence for the exact checkpoint, not timeless authority to use it as the current recovery base or reclaim its predecessor. When another API owner presents the receipt after restart or authority change, require that owner to establish current root eligibility and acquire its own dependency pins before use. Stale-current use refuses without invalidating historical proof or releasing other owners' pins; no facade conversion from publication receipt to reclamation grant.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: public D1C checkpoint status must distinguish private plan, validated image and proven authoritative published scope. Slot/namespace uncertainty denies phase conversion, reclamation and ordinary ready status despite readable candidate bytes. Requalify original attempt using owner evidence and exact current root before handing published facts to recovery/backup; keep old and candidate dependencies while unresolved.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: export scoped CheckpointPlan/SnapshotRoot/Watermark/retirement decision vocabulary only after approved storage/WAL/catalog/MVCC inputs are established. No reverse recovery, backup or native-provider dependency through facade to derive authoritative publication from later inspection. Missing owner-issued slot/namespace completion leaves private evidence descriptive; consumer cannot use it as installed cut or reclamation order.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet CHECKPOINT-PUBLIC-PROOF-GATE, NotRun: present privately verified D1C image and same-image subsequently proved selected publication separately. Independent expected receipt ledger records lost namespace barrier after slot bytes in negative branch. Reviewer tests that validated image cannot enter published-proof route, exact attempt remains unresolved and both dependencies protected; qualified control proof releases only own phase, not retention or ordinary Ready.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A901820808E33B9666AB-813FFB0E44 | 12 | requirement_group |
| REQ-A901820808E33B9666AB-6D2BA34116 | 17 | requirement_group |
| TEST-A901820808E33B9666AB-A2E94225D0 | 22 | evidence_group |
| TEST-A901820808E33B9666AB-BD8C88C062 | 55 | evidence_group |
| TEST-A901820808E33B9666AB-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Narrow reviewed façade for checkpoint/metadata/validation/coordinator siblings and existing CheckpointPlan, SnapshotRoot, Watermark and ReclaimDecision semantics. Keep descriptive candidate, verified private candidate and authority-published evidence distinct; import does not activate provider or effects.

Controlling and related design paths: [checkpoint.md](../../../docs/implementation/crates/checkpoint.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [coordinator.contract.md](coordinator.contract.md) · [validation.contract.md](../../samueldb-recovery/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-A901820808E33B9666AB-R151-01.** MUST expose phase-separated outputs, with published evidence constructible only by qualified publication authority under its exact scope, cut and proof. Do not allow a checksum-valid descriptor, structural report or generic success boolean to satisfy published checkpoint or reclaim input.

**TEST-A901820808E33B9666AB-R151-01 (NotRun; verifies REQ-A901820808E33B9666AB-R151-01).** NotRun: attempt to construct published proof using a validated private image and a successful digest, then try it at recovery/reclaim consumer; constructor/API gate refuses, no provider calls. Actual same-scope coordinator proof is accepted independently without exposing mutable candidate handles.

**REQ-A901820808E33B9666AB-R151-02.** MUST retain only existing reviewed direct internal edges and optional feature gates; no broad re-export of physical/private helper rights or hidden activation. Unknown required profile reports unsupported before obtaining durable resources.

**TEST-A901820808E33B9666AB-R151-02 (NotRun; verifies REQ-A901820808E33B9666AB-R151-02).** NotRun: exercise minimal caller import with G1-V configuration and unsupported durable checkpoint request, then separately a qualified D1C fixture. First obtains no checkpoint/provider handle, no I/O and no grant; second consumes only eligible typed handoffs. Check actual resolved graph and privacy-negative API accesses when implementation exists.

### Applicability and open decisions

Façade only, no separate serialization, WAL mutation, data transaction or recovery authority. Inherits crate activation, P-SAFE and feature qualification.

**Open before D4:** Actual Rust visibility/export snapshot, reviewed optional profile features and compile/integration proof remain open; no runtime evidence.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Checkpoint façade MUST distinguish staged, selected/verified and reclaimable evidence. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-A901820808E33B9666AB-R159-01.** Checkpoint façade MUST distinguish staged, selected/verified and reclaimable evidence.

**TEST-A901820808E33B9666AB-R159-01 (NotRun; verifies REQ-A901820808E33B9666AB-R159-01).** Return a staged manifest whose slot replacement has no directory proof; expose staged only.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `checkpoint.rs`, `coordinator.rs`, `lib.rs`, `metadata.rs`, `validation.rs`. Exclude from this cell: none within this src owner tree. Role: Prepare and verify one coherent cut and retained allocation history, mode3 OutcomeRoot/Entry/coverage, verified manifest publication only via native port, no independent receipt or reclaim. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [checkpoint.contract.md](checkpoint.contract.md) · [coordinator.contract.md](coordinator.contract.md) · [metadata.contract.md](metadata.contract.md) · [validation.contract.md](validation.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Scoped D1C-ID1 checkpoint implementation

**REQ-A901820808E33B9666AB-R224-CKP-01.** Expose only checked borrowed and charged synthetic mode3 Manifest, OutcomeSnapshot, and PreparedCheckpoint structural candidate with exact original cut and inclusive WAL proof; separate inert publication comparison. No authoritative direct receipt, lock, pin, detachment, reclamation, or provider activation. Separate C1 CDC acknowledgement scope unchanged.

**TEST-A901820808E33B9666AB-R224-CKP-01 (verifies REQ-A901820808E33B9666AB-R224-CKP-01).** Doc67 genesis J and reserve-only H/I/N/O byte exact roundtrip, independent physical barrier comparison, incomplete cut and invalid WAL source refusal. Actual local structural evidence is recorded separately; runtime NotRun is retained in D0 metadata.

Recovery may revalidate a previously prepared exact structural prefix against complete freshly parsed WAL scans. An originally clean genesis can have a later matching active suffix without being manufactured anew; a non-genesis checkpoint still requires original inclusive exact coverage. Rev224 actual fixture exercises both repetition and original-clean-genesis with later reservation. No live authority gate is inferred.


## Revision 225 — Terminal checkpoint and coherent materialization candidate

**REQ-A901820808E33B9666AB-R225-CKP-01.** Selected existing mode3 checkpoint role exposes exact ManifestDraft/OutcomeDraft writers and materialization revalidation. Both writers complete measured private bytes and independently reparse before return; draft or structure does not publish. No new dependencies or source roles. The first complete-history terminal checkpoint requires all original committed mutation versions, including nonterminal allocation and terminal outcomes; no discarded historical versions, fences, chunk-reference, unkeyed mutating or provider activation in this cell.

**TEST-A901820808E33B9666AB-R225-CKP-01 (verifies REQ-A901820808E33B9666AB-R225-CKP-01).** Four selected scoped tests include exact source bytes terminal H3/F1/E1, known abort, missing terminal and substituted materialized segment refusal; previous reserve-only and clean genesis unchanged. Local scoped verification evidence is recorded separately; D0 runtime NotRun preserved.

Selected create-only reconciliation requires every terminal (including an abort without Begin) to match an exact original previously observed allocation under the same transaction, tenant/client/kind/key/window/digest; unknown reservations stay burned. Structurally well-formed unallocated outcome-only abort syntax does not enter PreparedCheckpoint. Paired fixture independently rebuilds sealed WAL, active chain, OutcomeRoot, terminal and manifest CRC/digest without ID3 reservation: structural bytes parse but checkpoint preparation refuses; positive allocated ID2 commit plus ID3 abort yields H3/F1/E1.


## Rev226 — borrowed materialization and recovery proof

**REQ-A901820808E33B9666AB-R226-01.** Expose ObservedMaterialization and MaterializedCutProof only in selected D1C-ID1 profile through existing checkpoint module graph; no raw public constructor or source of native writer readiness.

**TEST-A901820808E33B9666AB-R226-01 (NotRun in design; verifies REQ-A901820808E33B9666AB-R226-01).** Compile-negative private proof constructor; selected build and default-off regression. Actual local scoped execution recorded separately.


## Rev228 — selected canonical allocated-create history

**REQ-A901820808E33B9666AB-R228-TYPED-HISTORY-01.** Expose selected historical allocation and derived typed-create history only in default-off D1C-ID1 existing module graph. No new edges, row semantics, live model pin or writer.

**TEST-A901820808E33B9666AB-R228-TYPED-HISTORY-01 (NotRun in design; verifies REQ-A901820808E33B9666AB-R228-TYPED-HISTORY-01).** D1C selected tests and independent linked native typed history, default-off compatibility. Scoped runtime evidence archived separately.


## Revision 229 — Mixed checkpoint exports

**REQ-A901820808E33B9666AB-R229-MIXED-01.** Expose selected separate mixed preparation, inert checked mixed history, typed distinct Created/Written/Aborted/Unknown outcome and historical row projection only. No new dependency, no runtime defaults, no source of live authority. References: implementation/56 terminal evidence, 72 transaction execution and 73 typed keys and rows. Complete-retention slice continues to require exact historical version objects including tombstones, not compaction. Actual native fixture setup is non-production, no publication or receipt authority.

**TEST-A901820808E33B9666AB-R229-MIXED-01 (NotRun in design; verifies REQ-A901820808E33B9666AB-R229-MIXED-01).** Linked actual retained Native fixture with two typed creates, one allocated abort, four exact row commits including put/update/delete/reinsert and one independent standalone row abort. Check H4/F6/E2, eight terminal identities, three allocation records, complete row history including tombstone, and checked resource cleanup. Independently reconstructed stale old-version and original digest substitution must refuse typed comparison. Legacy create-only checkpoint selection remains separate. Scoped measured evidence archived separately.


## Revision 231 — Export original historical descriptor evidence

**REQ-A901820808E33B9666AB-R231-HISTCUT-01.** Expose inert HistoricalDescriptor exact original object, creation position, epoch, coordinate and canonical bytes only. This record has no live installation authority or model access. Preserve previous selected checkpoint and recovery profiles and default-off behavior.

**TEST-A901820808E33B9666AB-R231-HISTCUT-01 (NotRun in design; verifies REQ-A901820808E33B9666AB-R231-HISTCUT-01).** Actual retained Native fixture with exact two distinct create descriptors and allocated abort, four two-model row batches, and standalone row abort. CommitThrough(1) at ordinal3 H2/F1/E1 excludes allocated abort at ordinal5 H3/F1/E1; CommitThrough(2) selects actual later descriptor; CommitThrough(6) excludes standalone abort at unchanged F6. Verify earlier absent object, row absence, typed live and tombstone evidence; wrong terminal kind/End/future position/foreign coordinate unavailable; changed scope incomparable; malformed key refuses; after actual selected CURRENT change original historical handle refuses new projections and reselection. Compiled private handle construction refusal. No B1/H1/SDL/Temporal or production qualification claimed; measured evidence delivered separately.


## Revision 232 — Historical inventory exports

**REQ-A901820808E33B9666AB-R232-HISTINV-01.** Expose separately charged HistoricalCatalog and HistoricalInventory candidate bodies with explicit checked release. Metadata and borrowed typed bytes are inert; no installed catalog, live MVCC pin, writer or public query authority. Preserve prior exact D1C and default-off exports.

**TEST-A901820808E33B9666AB-R232-HISTINV-01 (NotRun in design; verifies REQ-A901820808E33B9666AB-R232-HISTINV-01).** Actual retained Native fixture has two exact committed descriptors, four three-effect row batches and scoped aborts. At first create, complete catalog contains only first name; later name absent, exact case match, correct catalog epoch. At earlier existing empty cut, inventory is present and empty; after mixed commits, expected positive/negative KV keys appear in canonical physical (not numeric) order; tombstone suppresses only its key and reinsert returns latest live value. Resource-short grant, cancellation, stale actual CURRENT and incomplete rehashed member image refuse without partial result; all known resources settled. Scoped measured evidence delivered separately.


## Revision 240 — separate synthetic typed archive genesis fixture candidate

REQ-A901820808E33B9666AB-R240-01: Expose distinct private-field SealedGenesisFixtureHistory plus checked genesis fixture verifier only under archive-typed-fixture, not a materialized-cut proof or writer authority.

TEST-A901820808E33B9666AB-R240-01 (NotRun documentary obligation): Actual independently linked three-sealed-member typed Create, reserve/Abort, two multi-row commits and later pending reservation, verify seven exact independently expected cuts, scoped original outcomes, retained row values/deletion and no future exposure. Require exact member/target/provenance mismatch, stale old-version despite canonical original request, changed later payload with recomputed framing, foreign grant, cancellation and full checked release. Existing d1c-id1 regression and compile-failure proof isolation; no source/provider enrollment or destination materialization/production qualification. Actual local fixture evidence separate; proposed fixture selector does not activate broader H1 or Query graph.

## Rev251 — detached selected archive entry export

Existing d1c-id1 coordinator export `verify_selected_archive_readonly` admits the independently supplied complete archived selected manifest, outcome and physical history to the existing read-only mixed semantic validation. It is distinct from prepared checkpoint or live materialized proof and creates neither a root nor a writer. No new crate edge, feature or stable public archive activation; Backup independently verifies exact archive identity and expected cut/digest, and concrete provider custody stays outside this owner.

## Rev253 — Feature-gated active prefix comparison export

Expose only the existing validation owner's inert complete genesis-prefix verification under archive-typed-fixture. No additional dependency or default feature. This export is not a checkpoint or target authorization, and does not authorize row release, write admission, or publication. Validation and resource requirements are inherited from validation.contract.md.
