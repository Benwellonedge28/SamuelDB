---
document_id: "SDB-DOC-CFA2DFCD7645EA12E9C0"
title: "Rust contract: crates/samueldb-storage-lsm/src/compaction.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/compaction.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/compaction.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/compaction.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CFA2DFCD7645EA12E9C0-813FFB0E44","REQ-CFA2DFCD7645EA12E9C0-6D2BA34116","REQ-CFA2DFCD7645EA12E9C0-R152-01","REQ-CFA2DFCD7645EA12E9C0-R152-02","REQ-CFA2DFCD7645EA12E9C0-R193-01","REQ-CFA2DFCD7645EA12E9C0-R195-01","REQ-CFA2DFCD7645EA12E9C0-R196-01","REQ-CFA2DFCD7645EA12E9C0-R196-02"]
test_ids: ["TEST-CFA2DFCD7645EA12E9C0-A2E94225D0","TEST-CFA2DFCD7645EA12E9C0-5C3208C2F6","TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5","TEST-CFA2DFCD7645EA12E9C0-R152-01","TEST-CFA2DFCD7645EA12E9C0-R152-02","TEST-CFA2DFCD7645EA12E9C0-R193-01","TEST-CFA2DFCD7645EA12E9C0-R195-01","TEST-CFA2DFCD7645EA12E9C0-R196-01","TEST-CFA2DFCD7645EA12E9C0-R196-02"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "b265850ef0fc1f7bb2a9e625a4bb9ceacb00d0d8ce200015e92bbd5e59ec3c20"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3577f5044d41cf81fb6a8a28e5161b4426a2f1fda007bcb1d577e2f8587cac1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-CFA2DFCD7645EA12E9C0-813FFB0E44","REQ-CFA2DFCD7645EA12E9C0-6D2BA34116"],"dependency":["TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5"],"verification":["TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R152-01","test":"TEST-CFA2DFCD7645EA12E9C0-R152-01","status":"NotRun"},{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R152-02","test":"TEST-CFA2DFCD7645EA12E9C0-R152-02","status":"NotRun"},{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R193-01","test":"TEST-CFA2DFCD7645EA12E9C0-R193-01","status":"NotRun"},{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R195-01","test":"TEST-CFA2DFCD7645EA12E9C0-R195-01","status":"NotRun"},{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R196-01","test":"TEST-CFA2DFCD7645EA12E9C0-R196-01","status":"NotRun"},{"requirement":"REQ-CFA2DFCD7645EA12E9C0-R196-02","test":"TEST-CFA2DFCD7645EA12E9C0-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/compaction.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/compaction.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified sorted runs and pinned horizon produce a validated immutable merged run.

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve visible versions and tombstones at every retained horizon before manifest swap.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
RetentionBlocked or ComparatorMismatch leaves old runs authoritative.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compact a deleted key while an earlier snapshot is pinned and verify both old value and live absence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Historical admission and cleanup fencing (R074)

Candidate output may omit old versions only under a bounded proof of preserved already-admitted readers and newly offered history floor. Switch read root and floor in one qualified decision; do not move them separately to get transient lower history despite missing bytes. If any relevant pin changed, reverify or abandon stage.

## Exact physical projection and retirement (R080)

Prove complete selected inputs and safe omitted overlap before dropping a tombstone. An upper-run deletion stays while an older value can be visible at any admitted horizon. Do not reclaim inputs after a stale or ambiguous publication compare.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Compaction plan receives exact predecessor manifest, overlap obligations, retention pins and writer fence. Freeze inputs, merge versions preserving all required visible horizons, validate complete coverage then compare expected authority before replacement. Keep inputs during unknown publication; dispose of private output only when proven never installed. Fixture a preexisting older lower-level value remains shadowed after compaction while applicable retained history requires its tombstone.

## Paired interface R091 · H12

[Integration rule H12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h12) · [Counterpart](../../../crates/samueldb-storage-lsm/src/bloom.contract.md).

H12 consumer of storage-lsm/src/bloom only as qualified advisory probing, never as replacement for retention/coverage authority: require exact inputs and independently verified tombstone/version horizon proof before dropping data, with same manifest/writer comparison. On insufficient evidence keep required versions and candidate private, draining uninstalled work. Fixture run A negative plus older value in run B demands authoritative overlap validation; without it the tombstone cannot be dropped.

## Implementation acceptance R095-STORAGE-14

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OLDEST-HORIZON-TOMBSTONE: create old value in a lower run, newer overwrite and tombstone above it; pin reader before that tombstone and require present latest absence. Compare both horizon results before/after isolated compaction. Drop of old version or tombstone without appropriate retention/overlap proof fails plan; lost activation keeps both old inputs and candidate protected until exact resolution.

## End-to-end schedule R100-S06-3

[Implementation schedule S06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s06) · [Step 1](../../../crates/samueldb-storage-lsm/src/run.contract.md#end-to-end-schedule-r100-s06-1) · [Step 2](../../../crates/samueldb-storage-lsm/src/bloom.contract.md#end-to-end-schedule-r100-s06-2). Documentary acceptance only; not executed.

S06 horizon-preserving decision, phase 3: calculate exact proved overlap and retained horizon before considering deletion; control retains required tombstone and versions and validates their visible results across admitted cuts. Fault Bloom-only absence proof may not omit older overlapping value or its suppressing tombstone; keep candidate private and preserve original runs. Unresolved cutover holds old and candidate ownership until exact comparison resolves.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: instrument optional LSM compaction inputs, cutoff horizon and overlapping retained-version/tombstone closure against an independent history oracle showing earlier value and current absence. Remove one relevant lower-run witness and delay manifest compare after proving only live rows. Deleting suppressing tombstone, publishing unresolved candidate or freeing an old pinned run blocks signoff. Control verifies both horizons and conditional replacement.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact admitted source manifest, qualified run records and retention/overlap proof against protected read horizons before merging a replacement. Bloom negatives remain run-scoped advisory, not tombstone elimination authority. Give private verified output to existing conditional manifest owner; if coverage missing or expected root changed keep inputs and return refusal/uncertainty rather than dropping history or editing current runs.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete version/tombstone and overlap proof across retained eligible horizons permits private merged candidate. Missing proof refuses a potentially lossy replacement even with matching current rows. If owner cannot resolve installation, keep original affected run/plan identities and both relevant protections. Retry starts from a newly admitted plan only after exact outcome clears; no dropping source or reclaim while unknown.

## Master clause reconciliation R118 M13-005

[Pinned master clause M13-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L678-L678) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m13-005). Reviewed-partial; design only, runtime NotRun.

An independently eligible retained horizon between two overwrites must still select the earlier visible version after compaction. Verify named pinned horizon boundaries and all relevant projected tombstone visibility, not just observed current and oldest visible row set counts; if coverage of an intermediate admitted horizon cannot be proved using the qualified retention policy, preserve the versions or reject candidate. No layout swap on heuristic sums alone.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later qualified LSM compaction requires exact old manifest, admitted immutable runs and independent verified retained-horizon and overlap proof, including required tombstones. At incomplete history or uncertain activation preserve old/possibly new scopes; never reclaim from candidate evidence. Requalify retention inventory and resolve original conditional manifest outcome before selecting output or retiring inputs.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: use encoding comparator, existing qualified StoragePort/platform proofs and scoped resource accounting while manifest ownership stays inside the LSM provider. No direct native, WAL or transaction import to validate a tombstone or convert flush into commit authority. Require independently provided retained-horizon/overlap proof, else keep old versions and withhold any replacement installation evidence.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet COMPACTION-MIDDLE-HORIZON, NotRun: create three versions including overwrite and later tombstone with retained read scopes before and between events. Independent history oracle checks every named horizon and exact absence after tombstone. Fault removes an intermediate required version while oldest/latest remain unchanged; refuse activation. Reviewer retains retention/overlap and authorized manifest comparison evidence, plus cleanup only of uninstalled candidate output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L27: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | L29: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L27: Historical admission and cleanup fencing (R074) | Review section |
| Serialization | L93: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CFA2DFCD7645EA12E9C0-813FFB0E44 | 12 | requirement_group |
| REQ-CFA2DFCD7645EA12E9C0-6D2BA34116 | 17 | requirement_group |
| TEST-CFA2DFCD7645EA12E9C0-A2E94225D0 | 22 | evidence_group |
| TEST-CFA2DFCD7645EA12E9C0-5C3208C2F6 | 59 | evidence_group |
| TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: Compaction plan receives exact predecessor manifest, overlap obligations, retention pins and writer fence. Freeze inputs, merge versions preserving all required visible horizons, validate complete coverage then compare expected authority before replacement. Keep inputs during unknown publication; dispose of private output only when proven never installed. Fixture a preexisting older lower-level value remains shadowed after compaction while applicable retained history requires its tombstone. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Preserve visible versions and tombstones at every retained horizon before manifest swap.; existing IDs REQ-CFA2DFCD7645EA12E9C0-813FFB0E44, REQ-CFA2DFCD7645EA12E9C0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R126; L94: Dependency boundary: use encoding comparator, existing qualified StoragePort/platform proofs and scoped resource accounting while manifest ownership stays inside the LSM provider. No direct native, WAL or transaction import to validate a tombstone or convert flush into commit authority. Require independently provided retained-horizon/overlap proof, else keep old versions and withhold any replacement installation evidence.; existing IDs TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: Failure decision: complete version/tombstone and overlap proof across retained eligible horizons permits private merged candidate. Missing proof refuses a potentially lossy replacement even with matching current rows. If owner cannot resolve installation, keep original affected run/plan identities and both relevant protections. Retry starts from a newly admitted plan only after exact outcome clears; no dropping source or reclaim while unknown. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Worksheet COMPACTION-MIDDLE-HORIZON, NotRun: create three versions including overwrite and later tombstone with retained read scopes before and between events. Independent history oracle checks every named horizon and exact absence after tombstone. Fault removes an intermediate required version while oldest/latest remain unchanged; refuse activation. Reviewer retains retention/overlap and authorized manifest comparison evidence, plus cleanup only of uninstalled candidate output.; existing IDs TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CFA2DFCD7645EA12E9C0-813FFB0E44, REQ-CFA2DFCD7645EA12E9C0-6D2BA34116 and existing verification identifiers TEST-CFA2DFCD7645EA12E9C0-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Compaction consumes selected immutable runs, exact predecessor manifest, scoped comparator and retention/pin evidence. It returns a privately verified candidate whose activation is controlled by the manifest/fencing contract, not independent logical commit or garbage-collection authority.

Related controlling paths: [manifest.contract.md](manifest.contract.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md).


**REQ-CFA2DFCD7645EA12E9C0-R152-01.** MUST compare visibility before and after compaction at every retained horizon, including old values shadowed by a newer write or tombstone; only independently complete overlap and reader/history evidence permits omission.

**TEST-CFA2DFCD7645EA12E9C0-R152-01 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R152-01).** Run A k=old@c10; run B k=new@c20 followed by tombstone@c30. Admit readers at c15 and c25; latest c35. The old/new/absent oracle must hold respectively after candidate merge. Remove run A overlap evidence while keeping negative filter evidence; refuse omission of tombstone or any required version (NotRun).

**REQ-CFA2DFCD7645EA12E9C0-R152-02.** MUST revalidate exact predecessor manifest, retention horizon and active reader pin assumptions before activation; unknown activation outcome protects both generations until the original operation resolves.

**TEST-CFA2DFCD7645EA12E9C0-R152-02 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R152-02).** Prepare candidate from manifest M7 with retained floor c20 and no older admitted reader. Before activation observe a lawful pre-existing pin at c18 omitted from initial evidence; reverify against the actual pin set or abandon. In a separate qualified attempt lose the M7→M8 activation response: do not retire M7 or candidate until exact outcome established and readers released (NotRun).

**Applicability:** Optional qualified LSM compaction only; no G1-V/D1C mandatory LSM or proof of runtime persistence. Retention and activation facts are externally supplied, not invented by compaction.

**Open before D4:** Full overlap proofs, pin authority, provider activation/barrier evidence and crash-window tests remain open; no D4 claim.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compaction compares the candidate merge against the predecessor manifest at every retained visibility horizon. For a key, determine retained visibility by authoritative version/tombstone precedence; keep the predecessor-visible witness per retained horizon and any record needed by independently unproved overlap. Checked resource admission occurs before each candidate transfer, and grant exhaustion pauses private merge without weakening horizon coverage. Revalidate all original pin/manifest evidence before one selection.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [manifest.contract.md](manifest.contract.md) · [vacuum.contract.md](../../samueldb-mvcc/src/vacuum.contract.md).

**REQ-CFA2DFCD7645EA12E9C0-R193-01.** Compaction MUST NOT omit a newer tombstone or older value if any retained horizon or unproved overlapping input still needs it.

**TEST-CFA2DFCD7645EA12E9C0-R193-01 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R193-01).** Key K values at t=2 and t=8, tombstone t=6; retained horizons 4 and 7 respectively see original value and absence. Compaction retaining only t=8 is invalid at both horizons. Introduce overlapping unqualified run before selection; refuse even if candidate merge locally matches those horizons.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 finite exact compaction
Require source manifest complete and authorized immutable lower retained horizon F, all exposed snapshots H≥F (caller supplies minimum of retained horizons; unknown additional older pin refuses). Prototype conservatively preserves every possible snapshot at or above F, not only listed reads. Use one checked private cursor per verified original run (preheld measured capacity R), deterministic repeated k-way merge: inspect current head of every non-exhausted run in increasing ordinal, choose least (key ascending, version descending); collect all heads with exact same key/version, compare op+payload, if equal coalesce once and advance each matching cursor, if divergent refuse whole candidate. No arbitrary preference by level or arrival. Preserve every unique record version≥F; for each key retain first version<F as predecessor if any, drop older versions only; keep tombstones including below floor predecessor (no bottom-level deletion optimization). This ensures visibility for every H≥F: first record with version≤H retained either ≥F or newest below F. For F=0 retain all; no subtraction overflow. Proof assumes complete declared source inventory, no unknown overlap, same qualified comparator; with missing proof refuse, no lossy fallback. Count retained records via first full pass, second identical original source pass fills preheld measured fixed candidate run backing; compare exact count and original identity, verify complete sealed output frame before private handoff. Resource work per head comparison/advance and copied record; O(total record observations*R) time and O(R) cursor scratch plus charged original/output. No actual root activation; no prior source deletion. Snapshot read H<F unsupported in new compact candidate but remains available from original retained scope when separately allowed. Denial/cancel drains private stage only.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [manifest.contract.md](manifest.contract.md) · [run.contract.md](run.contract.md).

**REQ-CFA2DFCD7645EA12E9C0-R195-01.** LSM-V1 compaction MUST preserve exact first-visible winner or tombstone at every admitted H≥F while rejecting contradictory identities and incomplete retention/inventory proof.

**TEST-CFA2DFCD7645EA12E9C0-R195-01 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R195-01).** LS-04: K versions10=Put100,8=Delete,5=Put50,2=Put20; F=6 retains10,8,5 only. H6,7→50; H8,9→absence; H10→100. F=0 retains all. Compare exact independent sequence on all boundary horizons. Divergent duplicate v8 refuses before candidate; deny second pass retains predecessor intact. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/compaction.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CFA2DFCD7645EA12E9C0-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/compaction.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-CFA2DFCD7645EA12E9C0-R196-01 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/compaction.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. lsm-v1 -> tests/integration/storage_reorganization_and_repair.rs (relative ../../../tests/integration/storage_reorganization_and_repair.rs).

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [storage_reorganization_and_repair.contract.md](../../../tests/integration/storage_reorganization_and_repair.contract.md).

**REQ-CFA2DFCD7645EA12E9C0-R196-02.** crates/samueldb-storage-lsm/src/compaction.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-CFA2DFCD7645EA12E9C0-R196-02 (NotRun; verifies REQ-CFA2DFCD7645EA12E9C0-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/storage_reorganization_and_repair.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-CFA2DFCD7645EA12E9C0-R234-01.** Two-pass deterministic charged k-way merge with equal duplicate coalescing, conflicting identities refuse, preserve all records at/above floor and first predecessor including tombstone. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-CFA2DFCD7645EA12E9C0-R234-01 (NotRun in design; verifies REQ-CFA2DFCD7645EA12E9C0-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
