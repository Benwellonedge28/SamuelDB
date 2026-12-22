---
document_id: "SDB-DOC-D2E17E107B28BCA9FFE6"
title: "Rust contract: crates/samueldb-checkpoint/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-checkpoint/src/validation.contract.md"
implementation_path: "crates/samueldb-checkpoint/src/validation.rs"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D2E17E107B28BCA9FFE6-813FFB0E44","REQ-D2E17E107B28BCA9FFE6-6D2BA34116","REQ-D2E17E107B28BCA9FFE6-R151-01","REQ-D2E17E107B28BCA9FFE6-R151-02","REQ-D2E17E107B28BCA9FFE6-R159-01","REQ-D2E17E107B28BCA9FFE6-R160-01","REQ-D2E17E107B28BCA9FFE6-R162-01","REQ-D2E17E107B28BCA9FFE6-R163-01"]
test_ids: ["TEST-D2E17E107B28BCA9FFE6-A2E94225D0","TEST-D2E17E107B28BCA9FFE6-8DBAC4B228","TEST-D2E17E107B28BCA9FFE6-36E14C9B42","TEST-D2E17E107B28BCA9FFE6-R151-01","TEST-D2E17E107B28BCA9FFE6-R151-02","TEST-D2E17E107B28BCA9FFE6-R159-01","TEST-D2E17E107B28BCA9FFE6-R160-01","TEST-D2E17E107B28BCA9FFE6-R162-01","TEST-D2E17E107B28BCA9FFE6-R163-01"]
referenced_requirement_ids: ["F11","F19","P099"]
prior_document_sha256: "c489be7ca2d26e767614038038aa0631f74ccfe2d12fcd3a738943ddcec8e83d"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d9be5b8ebcfbaa644ddd888555aa873dc00b412122e199f2e68586ee6116cfcd"
paired_requirement_tests: [{"requirement":"REQ-D2E17E107B28BCA9FFE6-R151-01","test":"TEST-D2E17E107B28BCA9FFE6-R151-01","status":"NotRun"},{"requirement":"REQ-D2E17E107B28BCA9FFE6-R151-02","test":"TEST-D2E17E107B28BCA9FFE6-R151-02","status":"NotRun"},{"requirement":"REQ-D2E17E107B28BCA9FFE6-R159-01","test":"TEST-D2E17E107B28BCA9FFE6-R159-01","status":"NotRun"},{"requirement":"REQ-D2E17E107B28BCA9FFE6-R160-01","test":"TEST-D2E17E107B28BCA9FFE6-R160-01","status":"NotRun"},{"requirement":"REQ-D2E17E107B28BCA9FFE6-R162-01","test":"TEST-D2E17E107B28BCA9FFE6-R162-01","status":"NotRun"},{"requirement":"REQ-D2E17E107B28BCA9FFE6-R163-01","test":"TEST-D2E17E107B28BCA9FFE6-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-checkpoint/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-checkpoint/src/validation.rs` · **Owner:** [checkpoint authority](../../../docs/implementation/crates/checkpoint.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Candidate checkpoint and authoritative catalog/WAL descriptors produce recoverability evidence.

This file operates inside the checkpoint boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Confirm scope, image digest, exact frontier and all referenced objects before admission.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
CheckpointInvalid rejects stale generation or missing required object.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Delete one referenced immutable extent; qualification fails despite valid manifest checksum.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Restart receipt evidence (R069)

Compare candidate exact outcome inventory with independently derived prior root plus verified physical decisions through the cut. Preserve aborts at unchanged logical position and original locators. Incomplete proof prevents publication; contradiction quarantines. Apply D1C no-pruning and descriptor/receipt proof independently.

## Repair against the authoritative root (R077)

Verify that installed repair candidate is independently replayable with exact winner logical state, required dependencies and receipt inventory, not merely replacement member checksum. Reference test: G8 torn, G7 lacks an acknowledged abort; only complete G8 repair can establish coverage.

## Verified WAL and checkpoint replay boundaries (R079)

Separate physically coherent image from logical replay eligibility and authorized publication. A valid digest cannot allow replay of a mutation whose mandatory descriptor was not established at prior cut.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006).

When a checkpoint is used as the source for a qualified B1/H1 archive, verify profile, selected manifest ancestry, required catalog/row/receipt members and exact anchored active-header evidence before extending with sealed WAL. A matching row digest with a missing durable abort receipt cannot qualify the base; H1 must not compensate for invalid B1 members.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input pinned descriptor and exact object inventory; output typed recoverability facts independently of publication. Verify required references, logical/terminal coverage and canonical membership before granting the replay coordinator access; bounds reserve per-stream scratch and release it on truncated members. Equal catalog/row digest with a copied OutcomeRoot bound to another StoreID fails before Ready; verified members from the selected root remain available for qualified replay.

## Paired interface R089 · S04

[Integration rule S04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s04) · [Counterpart](../../../crates/samueldb-checkpoint/src/metadata.contract.md).

S04 consumer of checkpoint/src/metadata: prove the required receipts independently from pinned prior OutcomeRoot and contiguous physical suffix, then compare each applicable original terminal locator and candidate member binding. Missing abort B or substituted locator refuses even for equal rows, cut and total count. Retain proof pins for any unresolved authority, and never emit publication from structural verification; fixture same c20 and only A fails when candidate claims physical B.

## Implementation acceptance R094-STORAGE-13

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate OUTCOME-CLOSURE: independently derive expected exact outcomes from prior qualified anchor and contiguous suffix, then compare every current required member and original locator. Fixture A and B entries count equal to expected but record B points to A’s terminal: structural parse and counts can pass, outcome proof fails. Refuse publication and retain old proof pins; cleanup uninstalled decode objects without retiring WAL.

## End-to-end schedule R098-S02-1

[Implementation schedule S02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s02) · [Step 2](../../../crates/samueldb-checkpoint/src/coordinator.contract.md#end-to-end-schedule-r098-s02-2) · [Step 3](../../../crates/samueldb-storage-native/src/free_space.contract.md#end-to-end-schedule-r098-s02-3). Documentary acceptance only; not executed.

S02 closure verification, phase 1: prior qualified OutcomeRoot has commit A at c20; script durable abort B later in physical order at same c20. Candidate covers B's exact terminal; give first candidate correct rows/catalog but missing B and control with A/B plus original terminal locators. Independent old-root/suffix oracle rejects first and verifies control privately only. Retain prior provenance pins in both cases until owner handoff/refusal closes.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: for synthetic D1C checkpoint validation, precompute exact prior OutcomeRoot and suffix oracle including later abort at unchanged logical commit cut. Capture every required receipt identity and original physical terminal locator read; compare with candidate using same receipt count but swapped locator. Unknown or missing witness cannot permit success, pruning or leaked receipt content. Return bounded verification memory after refusal without dropping still-required anchor pins.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: compare candidate member inventory and scoped cut to independently qualified native evidence delivered through storage-api and exact WAL coverage. This produces checked checkpoint facts only; coordinator must later prove publication. Preserve outcome root and original terminal evidence requirements, including abort-only boundaries. No dependency on recovery or backup to certify the candidate, and no inference from row equality or checksum alone.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: complete independently reconciled outcome closure yields private verified candidate, never authoritative selection. Missing old anchor, conflicting original receipt locator or incomplete WAL suffix blocks verified coverage despite checksum/count parity. Discovery of a readable published-looking candidate cannot repair evidence gaps; keep affected proof pins under checkpoint owner and return verification scratch only.

## Master clause reconciliation R120 M32-007

[Pinned master clause M32-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1311-L1311) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m32-007). Reviewed-partial; design only, runtime NotRun.

Checkpoint correctness validation must compare tailored negatives at the same logical commit cut but different independently proved physical terminal extent. Keep exact terminal ancestry visible to verifier before accepting row, catalog and outcome closure as coherent. A correct row image with an omitted later same-position abort is not a correct checkpoint. Qualifying this comparison proves candidate integrity only and does not authorize slot installation or protected log retirement.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C first checkpoint proof requires independently matched retained previous outcome anchor and contiguous physical suffix, exact selected logical cut and preserved scoped receipt locators including abort-only terminals. Missing or conflicting required receipt blocks validation despite matching catalog/rows. Tear down temporary decode work, keep underlying evidence protected and never label valid candidate as already published.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: verify exact candidate and prior receipt evidence via approved WAL, StoragePort, catalog/MVCC and bounded resource seam before returning private qualified validation. Backup/recovery may consume later proofs but are not dependencies and cannot make candidate authoritative by using it. Conflicting original receipt locator or incomplete chain prevents verified closure and reclaim eligibility despite correct rows.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-POSITION-COLLISION-RECEIPTS, NotRun: use original qualified A commit plus B abort at same logical position but different physical locator. Candidate with two entries and substituted original locator must fail independent inventory comparison even though object encoding/counts qualify. Reviewer needs exact scope/TxID/digest/coordinate comparison and old proof pins retained on refusal; second correct candidate remains private pending publication.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-020

**Checkpoint live version exactness.**

- **Input and exact expected result:** Synthetic D1C candidate contains complete live set with Integer key 2^128+1 and one required typed value; fault uses 2^128 as logical key while preserving same position and record count. Independently derived typed rows, key/field binding and eligible original receipt closure must agree, so candidate mismatch fails despite shape/count and recomputed byte checks.
- **Scope, failure and reviewer evidence:** Reviewer retains snapshot and receipt anchors separately, plus refusal before successful checkpoint publication or log retirement. Large fixture must fit qualified scope and existing inline format; no arbitrary hardcoded semantics.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L73: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R113 | Review section |
| Serialization | L61: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R122 | Review section |
| Observability | L27: Restart receipt evidence (R069) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D2E17E107B28BCA9FFE6-813FFB0E44 | 12 | requirement_group |
| REQ-D2E17E107B28BCA9FFE6-6D2BA34116 | 17 | requirement_group |
| TEST-D2E17E107B28BCA9FFE6-A2E94225D0 | 22 | evidence_group |
| TEST-D2E17E107B28BCA9FFE6-8DBAC4B228 | 69 | evidence_group |
| TEST-D2E17E107B28BCA9FFE6-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Read pinned candidate descriptor and independent qualified prior OutcomeRoot plus exact contiguous physical decision suffix, required object bytes and catalog/row receipts; return scoped structural and semantic recoverability facts for coordinator, not authoritative selection, replay or readiness.

Controlling and related design paths: [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [replay.contract.md](../../samueldb-recovery/src/replay.contract.md).

### Normative behaviour and paired verification

**REQ-D2E17E107B28BCA9FFE6-R151-01.** MUST derive expected outcome inventory independently from prior verified root and contiguous authenticated physical chain through exact terminal cut, including committed and abort-only decisions; merge in existing canonical scope order and compare exact request digest, TxID, result and original terminal locator, not count or row digest. Absent or exhausted independent proof blocks; proved contradiction quarantines under owner semantics.

**TEST-D2E17E107B28BCA9FFE6-R151-01 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R151-01).** NotRun: prior root A at c20 and durable abort B later at c20; candidate correct A/B count but B points to A's terminal locator, both rows unchanged. Independent exact compare rejects despite matching checksums. Correct B locator and complete proof permit only private verification. Remove suffix member or constrain proof budget: block, not assert corruption or readiness.

**REQ-D2E17E107B28BCA9FFE6-R151-02.** MUST verify full required member extent/identity/digest/ancestry and logical catalog-descriptor/committed-create receipt equivalence under D1C mode 2 as complementary checks. An internally consistent candidate may not stand in for independently trusted prior root, and a damaged newest required member cannot justify fallback to an incomplete older acknowledged cut.

**TEST-D2E17E107B28BCA9FFE6-R151-02 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R151-02).** NotRun: mutate committed create descriptor's valid name, recompute enclosing checksums while preserving original receipt digest; independent owner cross-check refuses. Separately delete required segment or substitute an OutcomeRoot from another StoreID with the same count/row digest: refuse candidate. Hold old proof pins, release only bounded verifier scratch; no ordinary Ready.

### Applicability and open decisions

Verify D1C mode 2 complete unpruned retry epoch 1 under qualified provider; neither backup nor recovery owner is replaced. G1-V has no durable outcome inventory.

**Open before D4:** Actual exact-scope streaming verifier, independent receipt/reference oracle, physical I/O and resource-fault fixture execution remain unqualified.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Validation MUST reject checkpoint coverage beyond the verified inclusive WAL prefix before it can shorten retention. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-D2E17E107B28BCA9FFE6-R159-01.** Validation MUST reject checkpoint coverage beyond the verified inclusive WAL prefix before it can shorten retention.

**TEST-D2E17E107B28BCA9FFE6-R159-01 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R159-01).** At byte cut I set last covered ordinal to verified last plus one with otherwise valid object descriptors; reject and preserve WAL.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Checkpoint validation MUST check H, count H−1 in checked representation, IDs 2..H, strict order, unique scoped identity, exact reservation tuple/origin and verified physical coverage; current-live-object count is irrelevant. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-D2E17E107B28BCA9FFE6-R160-01.** Checkpoint validation MUST check H, count H−1 in checked representation, IDs 2..H, strict order, unique scoped identity, exact reservation tuple/origin and verified physical coverage; current-live-object count is irrelevant.

**TEST-D2E17E107B28BCA9FFE6-R160-01 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R160-01).** Replace reservation 02 with another scope's tuple at the same ordinal while keeping H/count; reject coverage and retain old WAL.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**REQ-D2E17E107B28BCA9FFE6-R162-01.** Validation MUST verify exact payload/locator lineage and covered prefix before archive handoff, distinguishing prior reserve-only entries from eligible terminal entries; equal H/count and an intact archive digest are insufficient.

**TEST-D2E17E107B28BCA9FFE6-R162-01 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R162-01).** NotRun: Change ordinal of one retained allocation to a later physical coordinate while preserving its key, H and counts. Reject cut and do not drop required history.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-D2E17E107B28BCA9FFE6-R163-01.** Checkpoint validation MUST compare the allocation ledger and physical endpoint against the exact independently verified selected root, not only manifest-local H, row equivalence or a prior authentic root.

**TEST-D2E17E107B28BCA9FFE6-R163-01 (NotRun; verifies REQ-D2E17E107B28BCA9FFE6-R163-01).** NotRun: Candidate and expected roots have same rows, F/E and H but distinct original reservation locator; reject candidate and retain proof.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
