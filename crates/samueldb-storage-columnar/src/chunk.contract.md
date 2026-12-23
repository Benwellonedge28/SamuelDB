---
document_id: "SDB-DOC-19374D2788BEFBC30CBA"
title: "Rust contract: crates/samueldb-storage-columnar/src/chunk.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/chunk.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/chunk.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/chunk.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-19374D2788BEFBC30CBA-813FFB0E44","REQ-19374D2788BEFBC30CBA-6D2BA34116","REQ-19374D2788BEFBC30CBA-R153-01","REQ-19374D2788BEFBC30CBA-R153-02","REQ-19374D2788BEFBC30CBA-R193-01","REQ-19374D2788BEFBC30CBA-R195-01","REQ-19374D2788BEFBC30CBA-R196-01"]
test_ids: ["TEST-19374D2788BEFBC30CBA-A2E94225D0","TEST-19374D2788BEFBC30CBA-BD8C88C062","TEST-19374D2788BEFBC30CBA-83E15902D6","TEST-19374D2788BEFBC30CBA-R153-01","TEST-19374D2788BEFBC30CBA-R153-02","TEST-19374D2788BEFBC30CBA-R193-01","TEST-19374D2788BEFBC30CBA-R195-01","TEST-19374D2788BEFBC30CBA-R196-01"]
referenced_requirement_ids: ["F47"]
prior_document_sha256: "3af6da3ca361482f4691345f4abc0ae2f7c3dcecafbdd6660e40d7f2c986b326"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "907608a2100397f4080b058324e32e41e71286d09e34cf2aa93eff449c4f62e5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-19374D2788BEFBC30CBA-813FFB0E44","REQ-19374D2788BEFBC30CBA-6D2BA34116"],"dependency":["TEST-19374D2788BEFBC30CBA-83E15902D6"],"verification":["TEST-19374D2788BEFBC30CBA-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-19374D2788BEFBC30CBA-R153-01","test":"TEST-19374D2788BEFBC30CBA-R153-01","status":"NotRun"},{"requirement":"REQ-19374D2788BEFBC30CBA-R153-02","test":"TEST-19374D2788BEFBC30CBA-R153-02","status":"NotRun"},{"requirement":"REQ-19374D2788BEFBC30CBA-R193-01","test":"TEST-19374D2788BEFBC30CBA-R193-01","status":"NotRun"},{"requirement":"REQ-19374D2788BEFBC30CBA-R195-01","test":"TEST-19374D2788BEFBC30CBA-R195-01","status":"NotRun"},{"requirement":"REQ-19374D2788BEFBC30CBA-R196-01","test":"TEST-19374D2788BEFBC30CBA-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/chunk.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/chunk.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F47](../../../docs/implementation/features/F47.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded region of typed records plus expected generation → layout fragment or verified decoded range

This file operates inside the storage-columnar boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check offsets/ordinal/typed representation and build privately before activation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/ResourceExhausted on invalid boundary; never truncate committed visible bytes

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Near maximum/padded malformed length safely refuses without excessive allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Bind segment, field, schema and row interval, validating offsets, value extent and validity count. Refuse same-length chunks for the wrong field and never fill missing coverage from a newer segment.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Chunk decoder accepts exact StripeDescriptor-authorized field, ordinal interval and codec grant. Check declared row count and validity extents before expansion, verify dependency identity and complete output, then deliver only aligned values. A stopped expansion releases private scratch. Fixture checksum-valid stripe for a different field at identical ordinal/length is not an interchangeable chunk.

## Paired interface R090 · B06

[Integration rule B06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b06) · [Counterpart](../../../crates/samueldb-storage-columnar/src/column.contract.md).

B06 producer to storage-columnar/src/column: produce verified bounded chunk values with exact segment, field, schema and row-ordinal interval plus validated validity semantics. Return actual materialized interval separately from requested range on refusal; only privately allocated scratch drains on failure. Fixture valid bytes from adjacent chunk of same length and encoding cannot cover the intended interval or satisfy complete projection.

## Implementation acceptance R095-STORAGE-11

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VALIDITY-ORDINAL: prepare two equal-length chunks, one entirely NULL and one with mixed validity, same codec but distinct row interval. Substitute all-null chunk where mixed interval required; reject before returning type-correct-looking NULLs. Legitimate all-null chunk for matching interval passes. On malformed offset and exact grant exhaustion, release private expansion memory without dropping other projection pins.

## End-to-end schedule R100-S05-1

[Implementation schedule S05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s05) · [Step 2](../../../crates/samueldb-storage-columnar/src/column.contract.md#end-to-end-schedule-r100-s05-2) · [Step 3](../../../crates/samueldb-storage-columnar/src/lib.contract.md#end-to-end-schedule-r100-s05-3). Documentary acceptance only; not executed.

S05 exact column input, phase 1: under admitted projection at cut C, read same-encoded chunks for distinct exact field/ordinal intervals. Control verifies complete role, extent and validity map; fault supplies adjacent interval of same byte count and all-NULL payload. Verify expected identity before materializing a purported matching interval and release decode scratch on refusal without dropping other readers' root pins.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: optional columnar checked chunk fixture compares recorded segment/field/ordinal plus bitmap and bounded expand usage to independent expected row map. Swap valid all-NULL chunk into another required interval with same size and codec. Any completed column, manufactured NULL for missing role, or budget bypass is no-go; stage return drains only owned buffers while holding other exact-cut read pins.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume bounded exact member extent through StoragePort and expected segment/field/ordinal reference before invoking sibling encoder/decoder. Verify row count, canonical identity and coverage before giving owning column assembly one typed checked chunk. Unsupported registration or wrong interval leaves missing coverage; no cargo dependency on catalog or planner internals, and no filling partially verified fields from an unrelated segment.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact qualified field, ordinal interval and validity produce verified private chunk evidence. Wrong-interval equal-size or malformed bitmap refuses with no implicit NULL, and interrupted expansion leaves missing coverage. Drain decoder scratch only, keeping owning segment pin while reads continue. Re-read original eligible chunk or use separately admitted same-cut plan, never use next interval to fill the hole.

## Master clause reconciliation R120 M12-039

[Pinned master clause M12-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L660-L660) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m12-039). Reviewed-partial; design only, runtime NotRun.

When reporting advisory record characteristics, classify bounded physical stripe extent, typed field layout and observed validity/error outcomes separately under exact admitted scope. Unsupported decoding or withheld rows must not be characterized as all-null or unusually compressible data. A complete observation includes applicable lengths and completion status; this scoped evidence cannot justify implicit schema change, field coercion or provider adoption.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later optional exact columnar projection needs qualified codec, precise declared schema and verified chunk extent, role and exact row interval at pinned target cut. Wrong field/ordinal or missing validity leaves projected range unqualified; drop candidate scratch, no default NULL or scan success. Requalify matching source member and audited decode/profile, not equal count or identical shape from another cut.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: use allowed encoding/types to check exact typed stripe and StoragePort/resource for bounded authorized input; sibling ownership supplies expected field and ordinal. Do not import catalog, query or concrete backend to choose default fields, a new projection or row-cut. Invalid or missing role/validity stops column proof, never produces a partial result reported complete.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet CHUNK-ADJACENT-NULL-EXTENT, NotRun: same-size valid all-null chunk for neighboring interval substitutes expected chunk with real values. Independent segment-field/ordinal map distinguishes placement before interpreting validity; negative must leave required interval incomplete and not supply NULL values. Reviewer retains exact row coordinate comparator, codec/validity proof and owned decode budget restoration, with matching scoped all-null control also succeeding.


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
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L65: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-19374D2788BEFBC30CBA-813FFB0E44 | 12 | requirement_group |
| REQ-19374D2788BEFBC30CBA-6D2BA34116 | 17 | requirement_group |
| TEST-19374D2788BEFBC30CBA-A2E94225D0 | 22 | evidence_group |
| TEST-19374D2788BEFBC30CBA-BD8C88C062 | 55 | evidence_group |
| TEST-19374D2788BEFBC30CBA-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Chunk decoder accepts exact StripeDescriptor-authorized field, ordinal interval and codec grant. Check declared row count and validity extents before expansion, verify dependency identity and complete output, then deliver only aligned values. A stopped expansion releases private scratch. Fixture checksum-valid stripe for a different field at identical ordinal/length is not an interchangeable chunk. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check offsets/ordinal/typed representation and build privately before activation; existing IDs REQ-19374D2788BEFBC30CBA-813FFB0E44, REQ-19374D2788BEFBC30CBA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Dependency check: use allowed encoding/types to check exact typed stripe and StoragePort/resource for bounded authorized input; sibling ownership supplies expected field and ordinal. Do not import catalog, query or concrete backend to choose default fields, a new projection or row-cut. Invalid or missing role/validity stops column proof, never produces a partial result reported complete.; existing IDs TEST-19374D2788BEFBC30CBA-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: exact qualified field, ordinal interval and validity produce verified private chunk evidence. Wrong-interval equal-size or malformed bitmap refuses with no implicit NULL, and interrupted expansion leaves missing coverage. Drain decoder scratch only, keeping owning segment pin while reads continue. Re-read original eligible chunk or use separately admitted same-cut plan, never use next interval to fill the hole. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet CHUNK-ADJACENT-NULL-EXTENT, NotRun: same-size valid all-null chunk for neighboring interval substitutes expected chunk with real values. Independent segment-field/ordinal map distinguishes placement before interpreting validity; negative must leave required interval incomplete and not supply NULL values. Reviewer retains exact row coordinate comparator, codec/validity proof and owned decode budget restoration, with matching scoped all-null control also succeeding.; existing IDs TEST-19374D2788BEFBC30CBA-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-19374D2788BEFBC30CBA-813FFB0E44, REQ-19374D2788BEFBC30CBA-6D2BA34116 and existing verification identifiers TEST-19374D2788BEFBC30CBA-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Expected field, ordinal interval, typed extent and validity to verified private chunk.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [column.contract.md](column.contract.md) · [segment.contract.md](segment.contract.md).

### Normative behaviour and paired acceptance

**REQ-19374D2788BEFBC30CBA-R153-01.** Chunk MUST reject equal-size bytes from another ordinal interval.

**TEST-19374D2788BEFBC30CBA-R153-01 (NotRun; verifies REQ-19374D2788BEFBC30CBA-R153-01).** NotRun — Expected rows [15,19) but block covers [19,23); counts match yet no verified chunk.

**REQ-19374D2788BEFBC30CBA-R153-02.** Chunk MUST NOT default missing or invalid validity representation to NULL.

**TEST-19374D2788BEFBC30CBA-R153-02 (NotRun; verifies REQ-19374D2788BEFBC30CBA-R153-02).** NotRun — Five-row chunk has bitmap for four rows; fail decode and retain segment pin until borrower drain.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind chunk extent and validity representation to exact field identity, segment generation and row-coordinate interval before decode. Length parity does not authorize reusing an equal-size chunk from another interval. Present null only through validated explicit validity encoding, and fail before constructing row values for malformed validity or count mismatch.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [column.contract.md](column.contract.md) · [encoding.contract.md](encoding.contract.md).

**REQ-19374D2788BEFBC30CBA-R193-01.** Chunk MUST reject absent or malformed validity information and any row-coordinate interval that differs from the admitted chunk identity.

**TEST-19374D2788BEFBC30CBA-R193-01 (NotRun; verifies REQ-19374D2788BEFBC30CBA-R193-01).** Chunk for rows 4–6 has same length as rows 1–3; substitute it while requesting 1–3. Refuse before exposing first row. Remove validity region from a valid nullable chunk: not all-null success.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 private chunk frame
Frame [ASCII CLV1 four octets][type:u8=1, nullable i128][3 reserved zero][generation:u64 BE nonzero][field_id:u64 BE nonzero][start:u64 BE][count:u64 BE], 40-byte header. Then count row IDs u64 BE in strictly increasing order, V=ceil(count/8) validity bytes (see encoding), count*16 scalar bytes. Exact checked total 40+8N+V+16N; use successive remaining length checks/checked products/host convert. Match independent expected generation, field, start/count before data exposure; checked start+count within independent segment rows, actual row-ID sequence equals expected slice; no partial output. For nonempty segment chunk count>0; empty segment exact zero chunks per field, no fabricated all-null extent. Keep immutable source and independent expected-row proof through validation. Encode into preadmitted measured byte-capacity backing, no growth. Frame has no checksum; sealed in-memory fixture structural proof only, not persistent integrity. Each field chunks exact byte ordinal partition, no embedded offsets or dictionary. Frame bound P comes from actual grant; largest suitable count chosen by segment builder's exact length test, no arbitrary semantic cap. Invalid/malformed data vs grant denial separate.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [encoding.contract.md](encoding.contract.md) · [column.contract.md](column.contract.md) · [segment.contract.md](segment.contract.md).

**REQ-19374D2788BEFBC30CBA-R195-01.** COL-V1 chunk MUST validate exact fixed frame shape, explicit null rules, original field/generation and row identity interval before returning a view.

**TEST-19374D2788BEFBC30CBA-R195-01 (NotRun; verifies REQ-19374D2788BEFBC30CBA-R195-01).** CO-02: four rows count4 frame 40+32+1+64=137 bytes, bitmap0D as CO-01. Substitute row ID equal count or field generation, append trailing byte, short bitmap, nonzero padding: reject whole chunk. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/chunk.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-19374D2788BEFBC30CBA-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/chunk.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-19374D2788BEFBC30CBA-R196-01 (NotRun; verifies REQ-19374D2788BEFBC30CBA-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/chunk.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-19374D2788BEFBC30CBA-R234-01.** CLV1 exact header, independent row identity and bounds, charged immutable byte frame, complete validation before view. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-19374D2788BEFBC30CBA-R234-01 (NotRun in design; verifies REQ-19374D2788BEFBC30CBA-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
