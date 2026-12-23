---
document_id: "SDB-DOC-524F252695DF1130CB18"
title: "Rust contract: crates/samueldb-storage-lsm/src/run.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/run.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/run.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/run.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-524F252695DF1130CB18-813FFB0E44","REQ-524F252695DF1130CB18-6D2BA34116","REQ-524F252695DF1130CB18-R153-01","REQ-524F252695DF1130CB18-R153-02","REQ-524F252695DF1130CB18-R193-01","REQ-524F252695DF1130CB18-R195-01","REQ-524F252695DF1130CB18-R196-01"]
test_ids: ["TEST-524F252695DF1130CB18-A2E94225D0","TEST-524F252695DF1130CB18-1559B87472","TEST-524F252695DF1130CB18-462CB555EF","TEST-524F252695DF1130CB18-R153-01","TEST-524F252695DF1130CB18-R153-02","TEST-524F252695DF1130CB18-R193-01","TEST-524F252695DF1130CB18-R195-01","TEST-524F252695DF1130CB18-R196-01"]
referenced_requirement_ids: ["F48","P099"]
prior_document_sha256: "03b20ffa6bd117587c8b5a1fea67b3d612662bcd53232ab075f3b1f749e42ab6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "acb2eb0b9a1c802a098a37432a977bc7da08ac374511453e1c41346181ed0ddc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-524F252695DF1130CB18-813FFB0E44","REQ-524F252695DF1130CB18-6D2BA34116"],"dependency":["TEST-524F252695DF1130CB18-462CB555EF"],"verification":["TEST-524F252695DF1130CB18-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-524F252695DF1130CB18-R153-01","test":"TEST-524F252695DF1130CB18-R153-01","status":"NotRun"},{"requirement":"REQ-524F252695DF1130CB18-R153-02","test":"TEST-524F252695DF1130CB18-R153-02","status":"NotRun"},{"requirement":"REQ-524F252695DF1130CB18-R193-01","test":"TEST-524F252695DF1130CB18-R193-01","status":"NotRun"},{"requirement":"REQ-524F252695DF1130CB18-R195-01","test":"TEST-524F252695DF1130CB18-R195-01","status":"NotRun"},{"requirement":"REQ-524F252695DF1130CB18-R196-01","test":"TEST-524F252695DF1130CB18-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/run.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/run.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Frozen sorted provider input and qualified comparator/extent plan → sealed private run evidence or explicit noncompletion.

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate exact sorted records, complete registered block coverage and run identity before sealing. Run sealing does not install a manifest or create a transaction outcome.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Typed terminal failure; no partial successful outcome

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Missing or unreadable final required block prevents sealing even if all earlier sorted records verify.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Require complete block enumeration and checked ordering, bounds and expected run identity before return or pruning. A missing final required block is damage, not EOF.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-018).

Validate immutable run order using the qualified logical comparator and existing version ordering, not storage encoding bytes. Keep version/tombstone identity sufficient for exact reconstruction at admitted pinned horizons. Reject a purportedly ordered run with incomparable descriptor or divergent duplicate version content; no fallback to unordered traversal against advertised range guarantees.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

A sorted run builder receives the frozen comparator and admitted exact versions. Validate monotonic keys and version order as records are privately emitted, seal only with complete block inventory, then verify the typed immutable reference for manifest consideration. On a failed required block, close the scan as damage and retain adoption evidence; readable earlier records do not make committed run complete.

## Paired interface R089 · S11

[Integration rule S11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s11) · [Counterpart](../../../crates/samueldb-storage-lsm/src/manifest.contract.md).

S11 producer to storage-lsm/src/manifest: produce a private sealed candidate exact identity, checked comparator/order/coverage and required block evidence from a bounded frozen input; provider run completion alone never changes authoritative membership. Hold run lease until accepted handoff or verified unreachable cleanup. Fixture missing final block fails candidate completeness even when surviving records plus footer name match.

## Implementation acceptance R095-STORAGE-15

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate RUN-BLOCK-TERMINAL: seal a qualified candidate with two required blocks and then truncate final part of second block while leaving index extent plausible. First block diagnostic may verify but run cannot pass full candidate or scan proof. A same-sized block from another run also refuses exact member scope. Return decode scratch; preserve candidate stage evidence while its publication state is unknown.

## End-to-end schedule R100-S06-1

[Implementation schedule S06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s06) · [Step 2](../../../crates/samueldb-storage-lsm/src/bloom.contract.md#end-to-end-schedule-r100-s06-2) · [Step 3](../../../crates/samueldb-storage-lsm/src/compaction.contract.md#end-to-end-schedule-r100-s06-3). Documentary acceptance only; not executed.

S06 immutable run proof, phase 1: freeze control input including tombstone plus older version in another required overlapping source; build fully verified version-ordered run and private manifest candidate. Negative advisory case provides otherwise well-formed run but a filter from different immutable run identity; run verification does not attach it as trusted. Keep read/adoption pins required by plan and reclaim private scratch on ruled-out stage.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: optional SortedRun target records exact comparator, data/block extents, authenticated member identity and complete read status. Independent fixture tears last required block yet retains intact earlier readable records and descriptor. Must not report sorted-run completeness, successful EOF or allowed manifest install from prefix. Control same ordered verified run passes; private decode loans drain while owning stage/protection evidence remains.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: use sibling frozen ordered exact span, encoding/comparator and StoragePort read/write semantics to create private immutable run. Verify all block extents, exact terminal closure and typed order before passing sealed candidate to manifest owner. A successful run build is not active-provider proof; invalid last block or unknown publish protects required prior sources rather than letting scan infer EOF or choosing a directory’s newest file.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified complete sealed run can submit for conditional manifest selection; readable prefix or omitted final block refuses verified closure and is not successful scan end. Release private decoder buffers, retain required backing object/plan while adoption uncertain. Retry exact qualified read when provider becomes available, but do not synthesize footer or replace run solely by matching independently decoded keys.

## Master clause reconciliation R118 M12-018

[Pinned master clause M12-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L633-L633) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m12-018). Reviewed-partial; design only, runtime NotRun.

A sorted run's declared range is an optimization bound, not proof that every required version was emitted. Before giving sealed candidate evidence to manifest owner, compare its actual verified termination and exact identity-set coverage to the admitted frozen interval under scope. A broken suffix with plausible first/last keys cannot be repaired by shrinking range bounds; keep frozen authoritative span until independent verified replacement.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional sorted-run provider eligibility needs verified immutable run with exact comparator, required complete block/footer extent and checked payload order. A good prefix and plausible declared range leave run unqualified if any required block missing; preserve existing root and drain decode work. Requalify whole authorized run identity before manifest submission, with no truncation or count-based replacement.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: build/verify bounded SortedRun with encoding, StoragePort/platform proof and resource grants; run-local observations cannot replace manifest owner's current publication or retained visibility decisions. No direct native/WAL/transaction import to fill missing blocks or recover version membership. Incomplete or divergent immutable proof stops manifest handoff and remains scoped corruption/qualification failure as appropriate.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet SORTED-RUN-END-TRUNCATION, NotRun: independently authored optional LSM fixture contains two required sorted blocks and trusted directory. Fault truncates final required block after first is already readable; no complete sealed-run proof, durable promotion or successful scan EOF. Reviewer compares exact comparator, verified extent and expected end proof, with matching complete control and drained scratch without deleting required current input.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-524F252695DF1130CB18-813FFB0E44 | 12 | requirement_group |
| REQ-524F252695DF1130CB18-6D2BA34116 | 17 | requirement_group |
| TEST-524F252695DF1130CB18-A2E94225D0 | 22 | evidence_group |
| TEST-524F252695DF1130CB18-1559B87472 | 61 | evidence_group |
| TEST-524F252695DF1130CB18-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: A sorted run builder receives the frozen comparator and admitted exact versions. Validate monotonic keys and version order as records are privately emitted, seal only with complete block inventory, then verify the typed immutable reference for manifest consideration. On a failed required block, close the scan as damage and retain adoption evidence; readable earlier records do not make committed run complete. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate exact sorted records, complete registered block coverage and run identity before sealing. Run sealing does not install a manifest or create a transaction outcome.; existing IDs REQ-524F252695DF1130CB18-813FFB0E44, REQ-524F252695DF1130CB18-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Dependency check: build/verify bounded SortedRun with encoding, StoragePort/platform proof and resource grants; run-local observations cannot replace manifest owner's current publication or retained visibility decisions. No direct native/WAL/transaction import to fill missing blocks or recover version membership. Incomplete or divergent immutable proof stops manifest handoff and remains scoped corruption/qualification failure as appropriate.; existing IDs TEST-524F252695DF1130CB18-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Failure decision: verified complete sealed run can submit for conditional manifest selection; readable prefix or omitted final block refuses verified closure and is not successful scan end. Release private decoder buffers, retain required backing object/plan while adoption uncertain. Retry exact qualified read when provider becomes available, but do not synthesize footer or replace run solely by matching independently decoded keys. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Worksheet SORTED-RUN-END-TRUNCATION, NotRun: independently authored optional LSM fixture contains two required sorted blocks and trusted directory. Fault truncates final required block after first is already readable; no complete sealed-run proof, durable promotion or successful scan EOF. Reviewer compares exact comparator, verified extent and expected end proof, with matching complete control and drained scratch without deleting required current input.; existing IDs TEST-524F252695DF1130CB18-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-524F252695DF1130CB18-813FFB0E44, REQ-524F252695DF1130CB18-6D2BA34116 and existing verification identifiers TEST-524F252695DF1130CB18-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Frozen input, comparator and extent plan to sealed verified private sorted run.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [manifest.contract.md](manifest.contract.md) · [memtable.contract.md](memtable.contract.md).

### Normative behaviour and paired acceptance

**REQ-524F252695DF1130CB18-R153-01.** Run seal MUST require total registered block coverage and qualified logical ordering.

**TEST-524F252695DF1130CB18-R153-01 (NotRun; verifies REQ-524F252695DF1130CB18-R153-01).** NotRun — Advertised blocks 1–4 but last block missing; readable prefix cannot seal.

**REQ-524F252695DF1130CB18-R153-02.** Run verifier MUST reject divergent content for identical version identity.

**TEST-524F252695DF1130CB18-R153-02 (NotRun; verifies REQ-524F252695DF1130CB18-R153-02).** NotRun — Same row/version occurs twice with different payloads in sorted block; no sealed candidate.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Run seal binds exact admitted sorted input, block order, expected identities and comparator. Check continuous covered extent and terminal source evidence; preserve deterministic authoritative version ordering among equal keys. If a block duplicates a version with divergent content, refuse without a usable run view. A checksum-valid block from an unrelated generation cannot repair missing coverage.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [manifest.contract.md](manifest.contract.md) · [memtable.contract.md](memtable.contract.md).

**REQ-524F252695DF1130CB18-R193-01.** Run seal MUST establish complete original block coverage and authoritative version ordering before exposing a selectable run reference.

**TEST-524F252695DF1130CB18-R193-01 (NotRun; verifies REQ-524F252695DF1130CB18-R193-01).** Expected blocks 0,1,2; supply 0 and 2 plus valid block1 from other run identity. No seal despite total byte count. Separate fixture has same authoritative K version with conflicting values across adjacent blocks: no selectable run.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 exact private sorted-run frame
Frame [ASCII LSV1 four octets][four reserved zero][generation:u64 BE nonzero][ordinal:u64 BE][record_count:u64 BE] = 32 header octets. Records 32 bytes: key:u64 BE, version:u64 BE nonzero, kind:u8 (0 Delete/1 Put), seven zero reserved, payload:u64 BE (Delete exactly zero, Put any u64). Exact total 32+32count checked products/sums against admitted original slice and actual host index; no trailing, padding outside reserved or hidden checksum. Strict order key ascending/version descending, no duplicate identity within sealed run (same-value duplicates handled only before encoding); empty run allowed. Immutable synthetic frame source original identity/generation/ordinal independently bound, no public persistence or integrity promise. Encode in preheld measured byte backing, validate exact same frame and expected identity before seal. Caller cannot substitute frame from another generation despite identical rows. Lookup cursor scans only original verified records; typed errors distinct from key absence. Resource checked actual visited work and fixed scalar metadata.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [memtable.contract.md](memtable.contract.md) · [manifest.contract.md](manifest.contract.md).

**REQ-524F252695DF1130CB18-R195-01.** LSM-V1 run MUST seal and decode complete original fixed-frame identity and ordered unique records with canonical tombstone representation.

**TEST-524F252695DF1130CB18-R195-01 (NotRun; verifies REQ-524F252695DF1130CB18-R195-01).** LS-02: record key1,v3 Delete = BE(1),BE(3),00 + 7 zero + BE(0); count1 frame64 bytes. Set nonzero tombstone payload, duplicate identity, v=0, reserved nonzero or trailing byte → Invalid; same frame wrong admitted generation refuses. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/run.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-524F252695DF1130CB18-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/run.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-524F252695DF1130CB18-R196-01 (NotRun; verifies REQ-524F252695DF1130CB18-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/run.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-524F252695DF1130CB18-R234-01.** Canonical LSV1 fixed-width sorted-run frame with exact generation/ordinal, tombstone zero encoding and unique key/version order. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-524F252695DF1130CB18-R234-01 (NotRun in design; verifies REQ-524F252695DF1130CB18-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
