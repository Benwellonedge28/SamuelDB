---
document_id: "SDB-DOC-E2BB134B1A1959EFD596"
title: "Rust contract: crates/samueldb-storage-columnar/src/encoding.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/encoding.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/encoding.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/encoding.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E2BB134B1A1959EFD596-813FFB0E44","REQ-E2BB134B1A1959EFD596-6D2BA34116","REQ-E2BB134B1A1959EFD596-R153-01","REQ-E2BB134B1A1959EFD596-R153-02","REQ-E2BB134B1A1959EFD596-R193-01","REQ-E2BB134B1A1959EFD596-R195-01","REQ-E2BB134B1A1959EFD596-R196-01"]
test_ids: ["TEST-E2BB134B1A1959EFD596-A2E94225D0","TEST-E2BB134B1A1959EFD596-74354F9D29","TEST-E2BB134B1A1959EFD596-374CE85C3B","TEST-E2BB134B1A1959EFD596-R153-01","TEST-E2BB134B1A1959EFD596-R153-02","TEST-E2BB134B1A1959EFD596-R193-01","TEST-E2BB134B1A1959EFD596-R195-01","TEST-E2BB134B1A1959EFD596-R196-01"]
referenced_requirement_ids: ["F47","P099"]
prior_document_sha256: "234b5f79ab0b64787d8bacef42870b419370913ff9f455bd3d03a47c9a018b3b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "335c3bdfd0a0c645208b03c5c2b2e0e89fbe887c79210a5be5798626ff4b1cae"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E2BB134B1A1959EFD596-813FFB0E44","REQ-E2BB134B1A1959EFD596-6D2BA34116"],"dependency":["TEST-E2BB134B1A1959EFD596-374CE85C3B"],"verification":["TEST-E2BB134B1A1959EFD596-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-E2BB134B1A1959EFD596-R153-01","test":"TEST-E2BB134B1A1959EFD596-R153-01","status":"NotRun"},{"requirement":"REQ-E2BB134B1A1959EFD596-R153-02","test":"TEST-E2BB134B1A1959EFD596-R153-02","status":"NotRun"},{"requirement":"REQ-E2BB134B1A1959EFD596-R193-01","test":"TEST-E2BB134B1A1959EFD596-R193-01","status":"NotRun"},{"requirement":"REQ-E2BB134B1A1959EFD596-R195-01","test":"TEST-E2BB134B1A1959EFD596-R195-01","status":"NotRun"},{"requirement":"REQ-E2BB134B1A1959EFD596-R196-01","test":"TEST-E2BB134B1A1959EFD596-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/encoding.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/encoding.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F47](../../../docs/implementation/features/F47.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Field schema, exact typed values and validity produce a bounded encoded stripe.

This file operates inside the storage-columnar boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check offsets and precision, distinguish null from absence, and do not grant committed-row authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InexactOrUnsupported rejects coercion through a lossy host numeric representation.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Round-trip decimal 12345 at scale 4 with a null row through projection without precision change.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Check actual encoding parameters, declared type and budget. For a dictionary, missing nonnull indices fail while NULL requires no lookup. Exact decimal values never pass through lossy host representation during decoding or compression.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-020), [M12-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-047).

Resolve decoded stripe type and all codec parameters against its qualified schema before admitting it to exact execution. Round-trip differential fixture: decimal and arbitrary-size integer just beyond machine range remain the same declared type and exact value after encode/decode. A codec that can represent only a rounded binary float cannot silently replace the exact profile.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-042](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-042).

For an admitted codec trial, compare exact reversible values under identical canonical schema and data, including dictionary/header/validity bytes and decode resource work. An unsupported value or lost decimal semantics is failure even if compressed size improves. Record the entire qualified cohort, not just its favorable completed encodings; codec recommendation does not activate a new stored encoding.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

A stripe codec receives admitted exact values and schema with output grant; encode only through supported lossless parameters, then prove full decoded type/value round trip on separately read candidate before it can be installed. Release scratch or quarantine unconfirmed stage. Fixture dictionary-encoded nulls need no index lookup; a nonnull missing dictionary index fails rather than coercing or filling null.

## Paired interface R092 · P04

[Integration rule P04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p04) · [Counterpart](../../../crates/samueldb-storage-columnar/src/lib.contract.md).

P04 producer to storage-columnar/src/lib admission through existing scan/provider owner: emit a checked decode result bound to exact registered codec, field type and validity/row extent only after full typed round-trip semantics and checked bounds. Bare stripe bytes or a codec tag do not qualify a ColumnBatch. Release private expansion charges on failure. Fixture representable exact decimal round-trips; nonnull dictionary slot without a valid index does not synthesize NULL.

## Implementation acceptance R095-STORAGE-12

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate EXACT-CODEC-ROUNDTRIP: compare qualified stripe output decoding to independent canonical values containing adjacent integers above machine range and exact decimals under admitted semantics. Compression trial with equal rounded host representation is not equivalent unless exact typed round trip succeeds. Insufficient decode grant is neither rounding permission nor late fallback; drain private codec buffers without installing incompatible layout.

## End-to-end schedule R099-S06-1

[Implementation schedule S06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s06) · [Step 2](../../../crates/samueldb-storage-columnar/src/segment.contract.md#end-to-end-schedule-r099-s06-2) · [Step 3](../../../crates/samueldb-storage-columnar/src/engine.contract.md#end-to-end-schedule-r099-s06-3). Documentary acceptance only; not executed.

S06 value proof, phase 1: encode bounded same-cut projected fields including exact adjacent large integers and NULL under admitted codec. Control independent exact typed round trip passes. Negative codec run that normalizes adjacent integers to same approximate host value cannot qualify even if byte size improves; scratch returned on refusal. Hand off only exact type/codec and validity evidence, not projection readiness.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: build the optional exact lossless stripe candidate and use independent canonical values with adjacent arbitrary-size integers, typed decimal and NULL. Capture decoded type/value equality, validity consumption and consumed dictionary extent separately from compressed byte count. Any round-off equivalence, wrong nonnull index becoming null or unsupported exact codec activated from its speed result blocks promotion. Return decode grants after failure with prior projection unchanged.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: rely on types-owned exact value semantics and encoding-owned canonical representations before implementing qualified stripe subset. Validate declared schema, validity/offset and resource bounds, then give typed exact result to chunk verifier. Trial gain is never profile activation; unsupported exact codec, dictionary or precision refuses without alternate lossy representation or unconditional NULL.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: admitted lossless codec with exact expected schema and fully verified values may yield typed stripe; unsupported precision, unknown parameter or exhausted grant is no conversion permission. Retire private failed encoder/decoder work without changing selected projection. Requalification requires approved exact codec and owner coverage; never silently round, substitute weaker encoding or mark NULL for malformed dictionary index.

## Master clause reconciliation R119 M12-030

[Pinned master clause M12-030](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L647-L647) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-030). Reviewed-partial; design only, runtime NotRun.

For a qualified compressed representation, bind dictionary/codec configuration, declared typed canonical model and logical/physical extent separately under the existing admitted profile. Bytes decoded under an independently valid but different dictionary are not values of the selected stripe. If lossless exact decoding exceeds its authorized grant, return bounded failure with source preserved; never change scale, precision, validity or codec to claim completion.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional columnar compression path requires named lossless codec/type/precision qualification and scoped exact round-trip evidence before accepting stripe output. Unknown required parameters and inexact coercion leave encoded candidate unselected with bounded cleanup. Requalify codec/version and required exact data corpus under checked grants, never silent approximate types, weaker codec or layout activation based on size reduction.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: approved types/encoding own exact numeric, validity and representation semantics; codec consumes scoped inputs and resource grants from current projection, not query optimizer or catalog internals directly. Unsupported dictionary/version or coercion refuses without private approximate conversion. Verified lossless bytes do not select projection cut, prove same-row coverage, or create independent transaction facts.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet STRIPE-EXACT-NUMERIC-DIFFERENTIAL, NotRun: under optional qualified codec, encode adjacent large integers outside exact host-float range, exact decimal and explicit null. Independent canonical values and declared type oracle compare decode, with negative codec mapping distinct values to same rounded output or using wrong dictionary. Refuse lossy candidate despite size win. Reviewer keeps exact type/value proof, codec fingerprint and read/expansion resource accounting.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-storage-columnar/src/encoding.rs | Review section |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E2BB134B1A1959EFD596-813FFB0E44 | 12 | requirement_group |
| REQ-E2BB134B1A1959EFD596-6D2BA34116 | 17 | requirement_group |
| TEST-E2BB134B1A1959EFD596-A2E94225D0 | 22 | evidence_group |
| TEST-E2BB134B1A1959EFD596-74354F9D29 | 67 | evidence_group |
| TEST-E2BB134B1A1959EFD596-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R087; L48: A stripe codec receives admitted exact values and schema with output grant; encode only through supported lossless parameters, then prove full decoded type/value round trip on separately read candidate before it can be installed. Release scratch or quarantine unconfirmed stage. Fixture dictionary-encoded nulls need no index lookup; a nonnull missing dictionary index fails rather than coercing or filling null. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check offsets and precision, distinguish null from absence, and do not grant committed-row authority.; existing IDs REQ-E2BB134B1A1959EFD596-813FFB0E44, REQ-E2BB134B1A1959EFD596-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Dependency and authority boundary: approved types/encoding own exact numeric, validity and representation semantics; codec consumes scoped inputs and resource grants from current projection, not query optimizer or catalog internals directly. Unsupported dictionary/version or coercion refuses without private approximate conversion. Verified lossless bytes do not select projection cut, prove same-row coverage, or create independent transaction facts.; existing IDs TEST-E2BB134B1A1959EFD596-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Failure decision: admitted lossless codec with exact expected schema and fully verified values may yield typed stripe; unsupported precision, unknown parameter or exhausted grant is no conversion permission. Retire private failed encoder/decoder work without changing selected projection. Requalification requires approved exact codec and owner coverage; never silently round, substitute weaker encoding or mark NULL for malformed dictionary index. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: Worksheet STRIPE-EXACT-NUMERIC-DIFFERENTIAL, NotRun: under optional qualified codec, encode adjacent large integers outside exact host-float range, exact decimal and explicit null. Independent canonical values and declared type oracle compare decode, with negative codec mapping distinct values to same rounded output or using wrong dictionary. Refuse lossy candidate despite size win. Reviewer keeps exact type/value proof, codec fingerprint and read/expansion resource accounting.; existing IDs TEST-E2BB134B1A1959EFD596-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E2BB134B1A1959EFD596-813FFB0E44, REQ-E2BB134B1A1959EFD596-6D2BA34116 and existing verification identifiers TEST-E2BB134B1A1959EFD596-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted lossless codec, schema and typed values to private encoded or decoded stripe.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [column.contract.md](column.contract.md) · [chunk.contract.md](chunk.contract.md).

### Normative behaviour and paired acceptance

**REQ-E2BB134B1A1959EFD596-R153-01.** Codec MUST reject unsupported precision without narrowing values.

**TEST-E2BB134B1A1959EFD596-R153-01 (NotRun; verifies REQ-E2BB134B1A1959EFD596-R153-01).** NotRun — Roundtrip decimal 0.000000000000000000000003 under incompatible fixed scale; return unsupported instead of zero.

**REQ-E2BB134B1A1959EFD596-R153-02.** Codec MUST reject malformed dictionary reference without substituting null.

**TEST-E2BB134B1A1959EFD596-R153-02 (NotRun; verifies REQ-E2BB134B1A1959EFD596-R153-02).** NotRun — Dictionary size 3 and index 7 with valid bitmap; explicit corruption, not absent field.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use the selected exact typed codec registry, including null/absence representation, declared precision and dictionary scope. Decoded dictionary references must be checked against current immutable dictionary extent before value construction; unsupported precision is explicit refusal rather than machine-float fallback. The leaf does not choose compression by silent value transformation.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [chunk.contract.md](chunk.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md).

**REQ-E2BB134B1A1959EFD596-R193-01.** Columnar codec MUST NOT narrow exact values or map invalid dictionary references into an accepted null.

**TEST-E2BB134B1A1959EFD596-R193-01 (NotRun; verifies REQ-E2BB134B1A1959EFD596-R193-01).** Encode then decode exact integer 9007199254740993 under admitted exact Integer mode; equality required. Under unsupported precision refusal. Corrupt dictionary ordinal to one beyond admitted entries; no null, zero or prior value returned.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 exact fixture scalar codec
Scope explicitly synthetic field type nullable i128 mathematical Integer; no generic numeric conversion, arbitrary-precision or SQL coercion; wider Types/Encoding registry still controlling outside. Each slot uses 16 octets signed i128 two's-complement big-endian for present value, explicit validity bit. Null has validity bit 0 and exactly sixteen zero bytes; zero present = bit1+sixteen zeros. Validity map packed LSB first (row i at byte i//8 bit i%8); bytes V=N//8+(N%8!=0), unused high bits in final byte zero, zero rows no bitmap. Reject unknown codec/type, nonzero bytes for null, nonzero padding, short/trailing extent; no absent-as-null. Decode scalar with exact i128 and no rounding, safe fixed array borrow/copy. No compression/dictionary/Arrow or public wire assignment, no host float. Work account actual field bytes and checks. Codec accepts all i128 values within selected fixture domain; larger arbitrary integers remain unsupported, not narrowed.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [chunk.contract.md](chunk.contract.md) · [column.contract.md](column.contract.md).

**REQ-E2BB134B1A1959EFD596-R195-01.** COL-V1 codec MUST preserve explicit null versus signed i128 zero and exact canonical validity/value bytes.

**TEST-E2BB134B1A1959EFD596-R195-01 (NotRun; verifies REQ-E2BB134B1A1959EFD596-R195-01).** CO-01: values [-1,null,0,9007199254740993] → bitmap 0D; -1 all FF, null/zero all 00 distinguished by bit. Set bit7 or null last byte1 → Invalid. Exact i128 MIN/MAX roundtrip, no float. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/encoding.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E2BB134B1A1959EFD596-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/encoding.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E2BB134B1A1959EFD596-R196-01 (NotRun; verifies REQ-E2BB134B1A1959EFD596-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/encoding.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-E2BB134B1A1959EFD596-R234-01.** Canonical LSB validity, null zero payload, exact signed i128 BE values, checked frame lengths and high unused bits. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-E2BB134B1A1959EFD596-R234-01 (NotRun in design; verifies REQ-E2BB134B1A1959EFD596-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
