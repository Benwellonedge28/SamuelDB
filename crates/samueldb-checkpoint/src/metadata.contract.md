---
document_id: "SDB-DOC-24A65AF340AF5F9DD51E"
title: "Rust contract: crates/samueldb-checkpoint/src/metadata.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 226
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/src/metadata.rs"
contract_level: 4
design_path: "crates/samueldb-checkpoint/src/metadata.contract.md"
implementation_path: "crates/samueldb-checkpoint/src/metadata.rs"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-24A65AF340AF5F9DD51E-813FFB0E44","REQ-24A65AF340AF5F9DD51E-6D2BA34116","REQ-24A65AF340AF5F9DD51E-R151-01","REQ-24A65AF340AF5F9DD51E-R151-02","REQ-24A65AF340AF5F9DD51E-R159-01","REQ-24A65AF340AF5F9DD51E-R160-01","REQ-24A65AF340AF5F9DD51E-R224-CKP-01","REQ-24A65AF340AF5F9DD51E-R225-CKP-01","REQ-24A65AF340AF5F9DD51E-R226-01"]
test_ids: ["TEST-24A65AF340AF5F9DD51E-A2E94225D0","TEST-24A65AF340AF5F9DD51E-8B424E012D","TEST-24A65AF340AF5F9DD51E-FCECD3959D","TEST-24A65AF340AF5F9DD51E-R151-01","TEST-24A65AF340AF5F9DD51E-R151-02","TEST-24A65AF340AF5F9DD51E-R159-01","TEST-24A65AF340AF5F9DD51E-R160-01","TEST-24A65AF340AF5F9DD51E-R224-CKP-01","TEST-24A65AF340AF5F9DD51E-R225-CKP-01","TEST-24A65AF340AF5F9DD51E-R226-01"]
referenced_requirement_ids: ["F11","F19","P099"]
prior_document_sha256: "eb764fc53ddc89ff14a5e121c4df99ef097b275a9ea7da71d78ebf467522171e"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99503c440fde2eaaf3934c8c0a9f550fb113dfeb0ebeb57c8928da3717669eb1"
paired_requirement_tests: [{"requirement":"REQ-24A65AF340AF5F9DD51E-R151-01","test":"TEST-24A65AF340AF5F9DD51E-R151-01","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R151-02","test":"TEST-24A65AF340AF5F9DD51E-R151-02","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R159-01","test":"TEST-24A65AF340AF5F9DD51E-R159-01","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R160-01","test":"TEST-24A65AF340AF5F9DD51E-R160-01","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R224-CKP-01","test":"TEST-24A65AF340AF5F9DD51E-R224-CKP-01","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R225-CKP-01","test":"TEST-24A65AF340AF5F9DD51E-R225-CKP-01","status":"NotRun"},{"requirement":"REQ-24A65AF340AF5F9DD51E-R226-01","test":"TEST-24A65AF340AF5F9DD51E-R226-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-checkpoint/src/metadata.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-checkpoint/src/metadata.rs` · **Owner:** [checkpoint authority](../../../docs/implementation/crates/checkpoint.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Selected scoped roots, cut coordinates and required member references → private checkpoint descriptor candidate.

This file operates inside the checkpoint boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind exact writer/profile, catalog and data cut, physical terminal coverage and applicable receipt dependencies. Descriptor creation alone cannot decide visibility.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse stale identity, incomparable cut or missing metadata dependencies before publication.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Equal logical commit position with a distinct physical abort must not erase its required receipt coverage.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Bind logical frontier and physical terminal range separately along with required non-row dependencies. Durable abort advances latter while data remains unchanged; coverage cannot be asserted from row digest.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-039), [M14-045](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045).

Bind the logical commit cut separately from physical terminal coverage in the published D1C checkpoint metadata under existing format rules. A durable abort beyond the checkpoint terminal range is still required even though comparing row images shows no change. Reject a metadata description that supplies only logical high-water as proof that the WAL no longer has required outcome evidence.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input one admitted D1C cut with coherent schema/catalog, exact commit cut and physical outcome coverage; output private descriptor fields for existing layouts. Validate non-genesis outcome requirements and exact closed-member references, then keep active descriptor distinct from the immutable table. Budget bounded references and release staged metadata on failed verification. Position zero can be clean genesis; position zero after a verified abort cannot omit the required outcome object.

## Paired interface R089 · S04

[Integration rule S04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s04) · [Counterpart](../../../crates/samueldb-checkpoint/src/validation.contract.md).

S04 producer to checkpoint/src/validation: assemble candidate D1C descriptor and exact cut with independently named logical and physical coverage coordinates, required members and receipt dependencies. Output is private; retain source-proof pins through validation or explicit refusal. Fixture prior commit A at c20 and later physical abort B at c20 requires the candidate covering B to name its exact receipt lineage, not only a logical cut.

## Implementation acceptance R094-STORAGE-12

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CUT-FREEZE: bind source root, catalog context, physical terminal and logical commit cut into the existing candidate before verifying inventory. Fixture old cut containing A and later abort B at same logical position, then change expected catalog generation during staging; candidate must not adopt new catalog while retaining the old cut. Keep required evidence until explicit independent validation or refusal and release candidate-only staging after drain.

## End-to-end schedule R099-S02-1

[Implementation schedule S02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s02) · [Step 2](../../../crates/samueldb-checkpoint/src/checkpoint.contract.md#end-to-end-schedule-r099-s02-2) · [Step 3](../../../crates/samueldb-recovery/src/validation.contract.md#end-to-end-schedule-r099-s02-3). Documentary acceptance only; not executed.

S02 cut assembly, phase 1: build two synthetic local D1C metadata candidates at logical commit position zero. One has independently proved clean genesis; the second includes an exact authorized durable abort in its held physical coverage. Genesis may use its permitted absence form, but second must bind required outcome member and exact terminal locator. Do not create stage metadata pretending zero means genesis; retain source closure until validation or discard.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: synthetic D1C metadata target extracts exact logical cut, physical terminal coverage and genesis/outcome dependencies, compared to a separately authored genesis-vs-abort-at-zero fixture. Candidate with position zero after abort but missing outcome evidence cannot qualify as clean genesis. Any descriptor claimed complete from row digest alone or admitted without retained original terminal proof blocks signoff; drain private assembly resources.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: construct exact descriptor from authorized catalog and MVCC cut plus distinct WAL terminal coordinates, after required source scope and liveness are pinned. Return bounded private metadata for checkpoint validation/coordinator; no backup or recovery imports are needed. Position zero does not imply genesis, and incomplete receipt ancestry or incompatible catalog basis prevents completing candidate even with valid rows.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: coherent private metadata at exact cut carries named receipt dependencies and distinct physical/logical coordinates to validator. Missing abort terminal coverage fails before publication even if logical committed position and rows match. No implied clean genesis from logical position zero. Cleanup may discard only private construction scratch; source provenance pins persist until validator/owner safely releases them.

## Master clause reconciliation R117 M14-039

[Pinned master clause M14-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L746-L746) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-039). Reviewed-partial; design only, runtime NotRun.

Checkpoint boundary proof must carry separate exact covered terminal and required following replay dependency, not only a current commit number or an inventory of present files. If later retained frames exist after the proposed terminal anchor, ensure the known first following evidence belongs to the same selected chain when applicable; never absorb it because physical files were copied. Unknown boundary/ancestry blocks full coverage assertion and possible release of its predecessor pins.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C candidate metadata is eligible only with exact frozen catalog/row cut, original physical terminal coverage and scoped outcome references. Logical position zero with a durable abort is not empty genesis; incomplete phase remains private with pins held. Requalify exact prior anchor and independently verified receipt/terminal closure before submitting to owner, not by synthesizing matching row high-water.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: catalog/MVCC supply coherent selected state and WAL supplies exact typed terminal coverage; checkpoint owns private descriptor/evidence binding. Do not add direct transaction or recovery linkage to manufacture missing outcome receipts or classify current service readiness. Logical commit position cannot substitute terminal extent; missing proof blocks candidate without rerecording history from rows.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-ZERO-CUT-OUTCOME, NotRun: compare clean genesis and exact authoritative abort at logical position zero. Independent oracle expects absent OutcomeRef only under clean genesis and required original terminal evidence for abort cut. Matching empty row image cannot qualify both. Review frozen catalog/manifest coordinates and logical/physical cutoff split, with candidate construction separate from slot publication and no retirement.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-24A65AF340AF5F9DD51E-813FFB0E44 | 12 | requirement_group |
| REQ-24A65AF340AF5F9DD51E-6D2BA34116 | 17 | requirement_group |
| TEST-24A65AF340AF5F9DD51E-A2E94225D0 | 22 | evidence_group |
| TEST-24A65AF340AF5F9DD51E-8B424E012D | 61 | evidence_group |
| TEST-24A65AF340AF5F9DD51E-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Given pinned qualified logical StoreID, predecessor generation/identity, catalog/policy epoch, exact committed position and physical coverage cursor, verified object identities/length/digests, and required outcome references, assemble private descriptor in existing D1 candidate layout. Do not mint identities, mutate catalog or assign new format tags.

Controlling and related design paths: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired verification

**REQ-24A65AF340AF5F9DD51E-R151-01.** MUST keep logical data frontier separate from physical terminal coverage and bind all descriptor fields to one admitted source. Include required OutcomeRef except independently proved original clean genesis; later durable abort with unchanged logical position requires exact outcome and terminal locator.

**TEST-24A65AF340AF5F9DD51E-R151-01 (NotRun; verifies REQ-24A65AF340AF5F9DD51E-R151-01).** NotRun: c20/A receipt cut followed by physical abort B still c20. Construct descriptor for cut including B; assert logical c20 unchanged, terminal locator at B and outcome member present. Corrupt only locator to A or omit B dependency; candidate fails eligibility without changing the authoritative predecessor.

**REQ-24A65AF340AF5F9DD51E-R151-02.** MUST validate exact manifest object identities across kinds, lengths and ordered descriptors, ensure unique (WriterID,ObjectID) pairs and sealed chain entries correspond to exact object table entries. Admit mutable active header as separately described scope, not immutable object entry; refuse missing/duplicate references before publication.

**TEST-24A65AF340AF5F9DD51E-R151-02 (NotRun; verifies REQ-24A65AF340AF5F9DD51E-R151-02).** NotRun: supply consistent two segment descriptors and one sealed WAL descriptor, then duplicate its (WriterID,ObjectID) with a different kind, or alter sealed length while retaining table and manifest checksum. Both refuse private descriptor eligibility, with unchanged generation and no pruning; active header must not be added as immutable table entry.

### Applicability and open decisions

Existing D1/D1C manifest and OutcomeRoot byte layouts apply; representation count/length constraints and resource grants are physical limits, not a new semantic data cap. G1-V no durable descriptor; qualified C1 progress not governed here.

**Open before D4:** Exact constructors, checked length/count and provider identity validation with independent format-byte tests remain NotRun; no new field/ID allocated.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Metadata MUST require outcome reference for non-genesis even at logical position zero. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-24A65AF340AF5F9DD51E-R159-01.** Metadata MUST require outcome reference for non-genesis even at logical position zero.

**TEST-24A65AF340AF5F9DD51E-R159-01 (NotRun; verifies REQ-24A65AF340AF5F9DD51E-R159-01).** Construct manifest with an existing verified abort at position zero and missing outcome reference; validation refuses genesis shortcut.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Mode-3 metadata MUST require OutcomeRef for every non-genesis checkpoint including reservation-only or abort-only position zero; validated clean genesis alone permits absent ref and H=1. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-24A65AF340AF5F9DD51E-R160-01.** Mode-3 metadata MUST require OutcomeRef for every non-genesis checkpoint including reservation-only or abort-only position zero; validated clean genesis alone permits absent ref and H=1.

**TEST-24A65AF340AF5F9DD51E-R160-01 (NotRun; verifies REQ-24A65AF340AF5F9DD51E-R160-01).** Submit a non-genesis position-zero manifest with missing OutcomeRef and intact reserves in the old chain; reject it as a qualifying successor.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Scoped D1C-ID1 checkpoint implementation

**REQ-24A65AF340AF5F9DD51E-R224-CKP-01.** Read exact F1 Manifest single frame ordinal0 through Storage API, exact scope/generation/parent/position/catalog/policy and binary descriptor lists. Ordered unique object kind/pair entries; unique sealed descriptors exactly match kind5 table entries and predecessor links; active distinct pair ordinal0 outside immutable object table. Only clean generation0/position0 absent OutcomeRef eligible when entire verified genesis chain is empty; a reserve-only non-genesis at F0 requires exact OutcomeRef. Exact manifest payload hash, no implicit provider qualification. Candidate rejects malformed count before allocation; each list preheld and all bytes checked.

**TEST-24A65AF340AF5F9DD51E-R224-CKP-01 (verifies REQ-24A65AF340AF5F9DD51E-R224-CKP-01).** Doc67 J/O parse and exact emit; mismatched identity, missing refs, descriptor or frame mismatch prevents positive preparation. Actual local structural evidence is recorded separately; runtime NotRun is retained in D0 metadata.


## Revision 225 — Terminal checkpoint and coherent materialization candidate

**REQ-24A65AF340AF5F9DD51E-R225-CKP-01.** Encode ordered exact mode3 Manifest input from fixed selected identity, original predecessor digest and independent object/sealed/active descriptor data, checked u32 counts and exact 153+optional24+66*object_count+114*sealed_count payload extent. Preheld candidate, Storage API F1 encoder, exact reparse before full output. No provider authority.

**TEST-24A65AF340AF5F9DD51E-R225-CKP-01 (verifies REQ-24A65AF340AF5F9DD51E-R225-CKP-01).** Terminal create/abort fixture emits new non-genesis manifest F1 and reparses; descriptor of intact rehashed substituted segment alone cannot justify coherent root. Local scoped verification evidence is recorded separately; D0 runtime NotRun preserved.

Selected create-only reconciliation requires every terminal (including an abort without Begin) to match an exact original previously observed allocation under the same transaction, tenant/client/kind/key/window/digest; unknown reservations stay burned. Structurally well-formed unallocated outcome-only abort syntax does not enter PreparedCheckpoint. Paired fixture independently rebuilds sealed WAL, active chain, OutcomeRoot, terminal and manifest CRC/digest without ID3 reservation: structural bytes parse but checkpoint preparation refuses; positive allocated ID2 commit plus ID3 abort yields H3/F1/E1.


## Rev226 — borrowed materialization and recovery proof

**REQ-24A65AF340AF5F9DD51E-R226-01.** Provide crate-private same-ledger check for both object and sealed inventories used by the qualified materialization comparison.

**TEST-24A65AF340AF5F9DD51E-R226-01 (NotRun in design; verifies REQ-24A65AF340AF5F9DD51E-R226-01).** Reject foreign-ledger revalidation before proof construction; existing exact manifest roundtrip and complete inventories retained. Actual local scoped execution recorded separately.
