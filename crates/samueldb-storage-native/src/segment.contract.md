---
document_id: "SDB-DOC-F853E2CF8B1179F23D5C"
title: "Rust contract: crates/samueldb-storage-native/src/segment.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/segment.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/segment.contract.md"
implementation_path: "crates/samueldb-storage-native/src/segment.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F853E2CF8B1179F23D5C-9E73E878F3","REQ-F853E2CF8B1179F23D5C-53D0C7ED15","REQ-F853E2CF8B1179F23D5C-R151-01","REQ-F853E2CF8B1179F23D5C-R151-02","REQ-F853E2CF8B1179F23D5C-R160-01","REQ-F853E2CF8B1179F23D5C-R224-01"]
test_ids: ["TEST-F853E2CF8B1179F23D5C-2B1D6194EB","TEST-F853E2CF8B1179F23D5C-DD428E1A35","TEST-F853E2CF8B1179F23D5C-36E14C9B42","TEST-F853E2CF8B1179F23D5C-R151-01","TEST-F853E2CF8B1179F23D5C-R151-02","TEST-F853E2CF8B1179F23D5C-R160-01","TEST-F853E2CF8B1179F23D5C-R224-01"]
referenced_requirement_ids: ["F09","F10","F22","P013","P099"]
prior_document_sha256: "450a057c0a01469e77bfde1c1f098a5005d80c03f0d50f5670abc6b3553a346d"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "74b2d807f349db74b8d7acfd6759d733f96866385b4e76238dd2adaf76e455be"
paired_requirement_tests: [{"requirement":"REQ-F853E2CF8B1179F23D5C-R151-01","test":"TEST-F853E2CF8B1179F23D5C-R151-01","status":"NotRun"},{"requirement":"REQ-F853E2CF8B1179F23D5C-R151-02","test":"TEST-F853E2CF8B1179F23D5C-R151-02","status":"NotRun"},{"requirement":"REQ-F853E2CF8B1179F23D5C-R160-01","test":"TEST-F853E2CF8B1179F23D5C-R160-01","status":"NotRun"},{"requirement":"REQ-F853E2CF8B1179F23D5C-R224-01","test":"TEST-F853E2CF8B1179F23D5C-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/segment.rs

**Revision 043 P013:** [Candidate refinement](../../../docs/implementation/233-p013-protected-page-reorganization.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/segment.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Ordered typed entries and generation context produce an immutable segment and digest.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve comparator and snapshot positioning; bound frame sizes and publish only through manifest authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt rejects a missing required chunk and reports no partial value.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Read a three-chunk object with its middle chunk absent; no successful reconstructed value appears.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Reject truncated/unsupported required closed members before checkpoint validation. Equivalent row scan cannot replace required byte/terminal evidence. A descriptor digest from a different identity doesn't qualify synthesized footer.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-004).

In the existing immutable segment contract, check selected generation, exact declared ordered member ranges and required member lengths/digests before accepting the sealed segment; maintain exact declared endpoints rather than estimating from surviving records. A missing middle extent or a footer transplant from another segment fails even if the surviving first and last keys match. No D1C layout changes.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-040](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-040), [M12-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-039).

Supply measured stored bytes and range counts only for the exact scoped verified member inventory and corpus revision; separate logical bytes, allocated bytes, and private staged output. An unselected staging duplicate must not inflate attributed logical volume, and a partially scanned corrupt member prevents a claim of complete inventory. This changes no native descriptor bytes.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input scoped D1C Segment ObjDesc and pinned catalog/comparator basis; output verified immutable records. Decode F1 structure, check each record class and canonical CV1 extent, then validate immutable record order and applicability to the pinned descriptor; candidate state stays private until the required member is completely consumed. Charge per bounded decoded record, release private units on error. A row and a separately qualified catalog record can pass; catalog-shaped bytes without a qualified descriptor do not yield CatalogStateReady.

## Paired interface R091 · H04

[Integration rule H04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h04) · [Counterpart](../../../crates/samueldb-storage-native/src/manifest.contract.md).

H04 producer to storage-native/src/manifest: prepare immutable segment metadata only after exact measured lengths, role-qualified records and required full-object digest under existing F1/D1C contract. The result names a candidate object with stage ownership; retain it while publication might have occurred. Fixture digest of only payload without required complete framing is not an acceptable object descriptor even when records independently decode.

## Implementation acceptance R094-STORAGE-05

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate SEGMENT-COMPLETE: stream required immutable records under pinned descriptor and checked budget, validate derived stored length and digest through exact source exhaustion before marking full member verified. Fixture corrupt last required CV1 field after several valid records; only scoped damage is produced and no visibility instruction reaches manifest. Close per-record decode buffers while protecting selected source from reclamation during independent review.

## End-to-end schedule R102-S01-2

[Implementation schedule S01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s01) · [Step 1](../../../crates/samueldb-platform/src/filesystem.contract.md#end-to-end-schedule-r102-s01-1) · [Step 3](../../../tests/integration/physical_adaptation.contract.md#end-to-end-schedule-r102-s01-3). Documentary acceptance only; not executed.

S01 segment phase 2: under held prior root R1 and one planned D1C-layout candidate R2, verify complete staged member identities, original exact retained versions and tombstone closure using admitted type/format rules. Control hands privately verified segment proof to the manifest owner only; fault identical live rows but missing retained tombstone refuses even before parent guarantee. Matching complete bytes plus lost parent barrier still cannot authorize R2 or free R1. Release private decode scratch after drain and retain dependency pins.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: at existing F1/D1C immutable segment target verify full-object measured extent, canonical row/catalog scope and authorized ordered member coverage. Independent final-required CV1 malformed record invalidates private candidate despite many earlier valid records and plausible digest field. Any successful complete member from prefix, catalog readiness without descriptor or publication during validation blocks. Drain decoder scratch, preserving owner proof pins.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: native segments depend on encoding's registered F1 framing and canonical CV1 semantics plus qualified provider/descriptor evidence. Check exact closed member and typed record extents before producing immutable physical member proof; give that proof to manifest construction without interpreting transaction eligibility. A checked partial record prefix stays diagnostic; required catalog/receipt readiness and logical replay are not native segment interfaces.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete ordered qualified segment yields immutable verified physical member evidence, distinct from catalog-ready/replay or root publication. Missing required record or tail refuses completeness even when earlier parsed records valid; report bounded damage with scratch cleaned while source descriptor remains protected. Replacement needs authorized exact repair or new private candidate/compare, not copying nearby decodable member or count parity.

## Master clause reconciliation R117 M12-004

[Pinned master clause M12-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L614-L614) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-004). Reviewed-partial; design only, runtime NotRun.

Separate complete verified segment integrity from logical range coverage across multiple immutable segments. A matching declared min/max key and record count cannot discharge required member obligations or prove absence of holes between extents. Bind verified segment to exact measured byte completion and comparator/role; if its owner has not verified the full expected collection, this partial proof cannot authorize replacing a covered range or purging overlapping history.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C native sealed segment verification first establishes exact immutable descriptor, complete qualified F1/CV1 bytes and required typed role, not catalog readiness or logical decision. Missing tail/unsupported descriptor stops complete-member eligibility while scratch drains and required source pins remain. Requalify exact selected member and role/coverage under independent authority before owner may use it.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: F1/CV1 canonical record facts arrive from encoding and bounded validated handles from allowed StoragePort/platform/security/resource paths. Segment names exact scoped immutable membership; don't import checkpoint/recovery/catalog to fill missing descriptors or claim logical readiness. Missing complete extent, role or ordering proof blocks immutable candidate coverage before manifest consideration.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-CATALOG-ROLE, NotRun: use independently frozen F1/CV1 catalog and row segment examples, then swap one descriptor's physical membership role with equal-extent valid frame. Compare exact type/catalog closure and all accessed members against selected manifest oracle. A decodable member under wrong role/context yields no verified native member/Ready. Byte verification and catalog interpretation must receive distinct witness outputs.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-017

**D1c row key canonical match.**

- **Input and exact expected result:** D1C record class 1 synthetic typed row stores Integer primary field 2^128+1 and separately encoded canonical key for same value. Independent matching control key/row identical frames; fault uses canonical 2^128 as key while row unchanged and framing independently valid. No qualifying checkpoint member closure where key differs.
- **Scope, failure and reviewer evidence:** Capture selected descriptor, intact member evidence and exact original committed position. Physical segment sorting remains distinct from typed scan order; mismatch cannot invent catalog readiness or request a substitute value.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L49: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L81: Failure decisions R115 | Review section |
| Serialization | L49: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R125 | Review section |
| Observability | L69: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F853E2CF8B1179F23D5C-9E73E878F3 | 14 | requirement_group |
| REQ-F853E2CF8B1179F23D5C-53D0C7ED15 | 19 | requirement_group |
| TEST-F853E2CF8B1179F23D5C-2B1D6194EB | 24 | evidence_group |
| TEST-F853E2CF8B1179F23D5C-DD428E1A35 | 69 | evidence_group |
| TEST-F853E2CF8B1179F23D5C-36E14C9B42 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Admitted immutable segment descriptor/role and exact scoped F1/CV1 record extents plus pinned catalog/comparator facts yield complete verified physical member or scoped damage; no logical catalog/readiness authority.

Controlling and related design paths: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired verification

**REQ-F853E2CF8B1179F23D5C-R151-01.** MUST verify exact frame/record extent, selected role, complete required chunk/record closure and pinned ordering before returning immutable member evidence. Valid individual prefix records cannot yield complete member; malformed/missing required record refuses before payload/descriptor publication.

**TEST-F853E2CF8B1179F23D5C-R151-01 (NotRun; verifies REQ-F853E2CF8B1179F23D5C-R151-01).** Require ordered chunks 0,1,2; remove middle chunk 1. Despite valid first/last frames, refuse complete reconstruction, no shortened record. Supply all under proper descriptor and qualified comparator for positive physical proof (NotRun).

**REQ-F853E2CF8B1179F23D5C-R151-02.** MUST keep immutable staging private under checked grant and confirm member digest before manifest consideration. A decodable equal-size member of wrong catalog/row role or descriptor basis fails membership despite local integrity; owner checks logical catalog/data applicability separately.

**TEST-F853E2CF8B1179F23D5C-R151-02 (NotRun; verifies REQ-F853E2CF8B1179F23D5C-R151-02).** Swap two equal-extent individually valid catalog and row segments under original descriptor references: physical role/identity check refuses; never create CatalogStateReady from catalog-shaped bytes. Inject exhausted decode budget midway; release only private scratch and retain selected original pins (NotRun).

### Applicability and open decisions

Admitted native immutable provider lane using Encoding canonical framing, existing typed facts; no new layout/record kinds, no application of records or transaction decision.

**Open before D4:** Actual immutable segment F1/CV1 and selected descriptor fixtures, resource/ordering instrumentation and provider validation remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-F853E2CF8B1179F23D5C-R160-01.** A mode3 checkpoint candidate MUST keep exact outcome-object closure and relevant source pins through verified manifest selection; segment truncation or reclamation MUST NOT substitute for a complete allocation-ledger proof or overwrite prior objects.

**TEST-F853E2CF8B1179F23D5C-R160-01 (NotRun; verifies REQ-F853E2CF8B1179F23D5C-R160-01).** NotRun: Stage a candidate missing one reservation entry but with all live rows and correct segment lengths. Refuse checkpoint selection and keep required WAL pinned.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-F853E2CF8B1179F23D5C-R224-01.** Original manifest descriptor binds exact physical pair/kind/extent and purpose-domain digest of complete immutable bytes, independently verifies F1 header and complete structural frame traversal. No row/catalog semantic compatibility, WAL seal truth, outcome allocation coverage or reclamation from matching hash.

**TEST-F853E2CF8B1179F23D5C-R224-01 (verifies REQ-F853E2CF8B1179F23D5C-R224-01).** Exact segment fixture accepted structurally; short or byte-mutated original refuses. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.
