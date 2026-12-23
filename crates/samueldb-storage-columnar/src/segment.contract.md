---
document_id: "SDB-DOC-891EB5E2008C252E688B"
title: "Rust contract: crates/samueldb-storage-columnar/src/segment.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/segment.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/segment.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/segment.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-891EB5E2008C252E688B-9E73E878F3","REQ-891EB5E2008C252E688B-53D0C7ED15","REQ-891EB5E2008C252E688B-R153-01","REQ-891EB5E2008C252E688B-R153-02","REQ-891EB5E2008C252E688B-R193-01","REQ-891EB5E2008C252E688B-R195-01","REQ-891EB5E2008C252E688B-R196-01"]
test_ids: ["TEST-891EB5E2008C252E688B-2B1D6194EB","TEST-891EB5E2008C252E688B-74354F9D29","TEST-891EB5E2008C252E688B-374CE85C3B","TEST-891EB5E2008C252E688B-R153-01","TEST-891EB5E2008C252E688B-R153-02","TEST-891EB5E2008C252E688B-R193-01","TEST-891EB5E2008C252E688B-R195-01","TEST-891EB5E2008C252E688B-R196-01"]
referenced_requirement_ids: ["F47","P040","P099"]
prior_document_sha256: "bc53f76ba91fd9d0c9b011cf9a910addab6f669d3da230526aa17fda1e653aa8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f3f9228602f252d1fcd46b139f5ec380f51d6d351ec7a092956ba4f37b6cea5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-891EB5E2008C252E688B-9E73E878F3","REQ-891EB5E2008C252E688B-53D0C7ED15"],"dependency":["TEST-891EB5E2008C252E688B-374CE85C3B"],"verification":["TEST-891EB5E2008C252E688B-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-891EB5E2008C252E688B-R153-01","test":"TEST-891EB5E2008C252E688B-R153-01","status":"NotRun"},{"requirement":"REQ-891EB5E2008C252E688B-R153-02","test":"TEST-891EB5E2008C252E688B-R153-02","status":"NotRun"},{"requirement":"REQ-891EB5E2008C252E688B-R193-01","test":"TEST-891EB5E2008C252E688B-R193-01","status":"NotRun"},{"requirement":"REQ-891EB5E2008C252E688B-R195-01","test":"TEST-891EB5E2008C252E688B-R195-01","status":"NotRun"},{"requirement":"REQ-891EB5E2008C252E688B-R196-01","test":"TEST-891EB5E2008C252E688B-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/segment.rs

**Revision 044 P040:** [Candidate refinement](../../../docs/implementation/256-p040-columnar-materialized-views.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/segment.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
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

## Exact-cut materialized view selection (R075)

At admission verify immutable stripe segment identity against the pinned exact manifest and source cut. Preserve typed column boundaries and proofs through all batches. Compaction changes physical backing only under separately proved same read equivalence, not while splicing a caller's active manifest.

## Exact physical projection and retirement (R080)

Verify membership and exact row coordinates across columns plus deletion visibility at the owning cut. Identical row counts with distinct row orderings cannot be zipped. Publish only complete replacement evidence and retain pinned old projections.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-020), [M12-022](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-022), [M12-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-047).

For the optional columnar candidate, pair every declared segment with one authority cut and exact projected row identity coverage. In a future hybrid plan, projected values may be consumed only where the cut and field interpretation match the authoritative base; a null field does not excuse missing row identity. Refuse a candidate with equal record count but reordered coordinates rather than joining by incidental storage position. No independent columnar commit authority.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Segment scan takes one pinned logical cut, verified Segment membership and ordered row identity/field map. Confirm all required projections use the same positions and authority, then release only aligned typed ranges; a stopped partial scan is not proof of complete coverage. Preserve old root pins through replacement read drain. Fixture two stripes with equal row count but swapped identities fail rather than pair by ordinal alone.

## Paired interface R091 · H06

[Integration rule H06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h06) · [Counterpart](../../../crates/samueldb-storage-columnar/src/engine.contract.md).

H06 producer to storage-columnar/src/engine: supply verified projection Segment proof for exact source cut, schema, immutable field identities and row-coordinate alignment, not a scan-ready boolean. Release private decoding memory on incomplete coverage while maintaining root protection for valid outstanding reads. Fixture two same-cardinality stripes with different row permutations do not form complete compatible projection.

## Implementation acceptance R095-STORAGE-13

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROW-ALIGNMENT: prepare two same-cut column stripes with equal row counts and intentionally permute one row identity ordering; reject before pairing field values. A fully aligned stripe set admits only its selected cut, and missing final required stripe cannot report complete success. Cancel scanner during validation and release only its children once drained, preserving another scanner's old segment pin.

## End-to-end schedule R099-S06-2

[Implementation schedule S06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s06) · [Step 1](../../../crates/samueldb-storage-columnar/src/encoding.contract.md#end-to-end-schedule-r099-s06-1) · [Step 3](../../../crates/samueldb-storage-columnar/src/engine.contract.md#end-to-end-schedule-r099-s06-3). Documentary acceptance only; not executed.

S06 row coverage, phase 2: assemble verified exact stripes under one authorized cut and field IDs; separately swap row identity order of one individually exact stripe keeping count and types intact. Reject misaligned candidate despite valid codec proof. Control exact per-row identities produce verified segment coverage. Retain old segment pinned and release private candidate expansion only when independent observers drain.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: qualified Columnar target instrumentation records exact cut, segment/field identities and per-row coordinate coverage. Independent row oracle permutes one same-cardinality correctly decoded stripe. Cross-field mismatches must fail before joining, and no alternate newer segment at same size may fill gaps. Preserve old verified segment for eligible reads and account cleanup of private uninstalled projection separately.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume exact verified chunk/field identities through storage-api and sibling decoding under pinned projection descriptor and typed row coordinates. Validate alignment, required role and complete requested interval before handing a bounded candidate to engine. Do not build missing fields from live base without separate authorized plan; incomplete or unmatched same-size stripe keeps optional projection unavailable for that cut.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete aligned row-identity coverage under selected root can support projected scan; equal count with reordered row basis or omitted field refuses candidate before activation. Safely discard uninstalled buffers only after consumers drain; lost root publication keeps predecessor protections. Valid alternative requires exact owning cut and authority, not independently decodable stripes spliced by label.

## Master clause reconciliation R117 M12-020

[Pinned master clause M12-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L635-L635) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-020). Reviewed-partial; design only, runtime NotRun.

Within the optional exact columnar profile, projected ordinal equality is insufficient after any topology or row-identity change. Require the source cut and stable scoped row/version interpretation when assigning decoded field cells to row coordinates; preserve tombstone and absence interpretation under that cut. If two segment inventories align numerically but differ in authoritative row versions, refuse that alignment instead of constructing mixed-time output.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional exact-cut columnar Segment must prove complete required row-identity/field coverage at admitted schema with valid typed stripes, beyond independently readable lengths. Equal counts with reordered row coordinates block selection, preserve existing selected projection and drain private buffers. Requalify whole exact-cut alignment and publish through qualified owner; do not infer a mixed-cut scan or fallback from partial delivery.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: use sibling chunk/type verification and scoped StoragePort proof for complete exact typed field and row coverage. No direct catalog or query crate needed to supply policy/exact snapshot facts; caller sends already qualified scope. If one stripe mismatches identity, preserve visible projection root and return failure, not scan partial success or patching from a newer base.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet STRIPE-ROW-COORDINATE-PERMUTATION, NotRun: individually exact independently encoded stripes have equal row counts, but negative permutes two stable row identities under one field. Compare to row-wise authoritative oracle at exact cut; reject misalignment even when each local codec round trip succeeds. Reviewer retains root/member proofs, expected field coordinates and private candidate cleanup, no manufactured row association by ordinal alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L63: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-891EB5E2008C252E688B-9E73E878F3 | 14 | requirement_group |
| REQ-891EB5E2008C252E688B-53D0C7ED15 | 19 | requirement_group |
| TEST-891EB5E2008C252E688B-2B1D6194EB | 24 | evidence_group |
| TEST-891EB5E2008C252E688B-74354F9D29 | 67 | evidence_group |
| TEST-891EB5E2008C252E688B-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R088; L48: Segment scan takes one pinned logical cut, verified Segment membership and ordered row identity/field map. Confirm all required projections use the same positions and authority, then release only aligned typed ranges; a stopped partial scan is not proof of complete coverage. Preserve old root pins through replacement read drain. Fixture two stripes with equal row count but swapped identities fail rather than pair by ordinal alone. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check offsets/ordinal/typed representation and build privately before activation; existing IDs REQ-891EB5E2008C252E688B-9E73E878F3, REQ-891EB5E2008C252E688B-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R129; L102: Dependency boundary: use sibling chunk/type verification and scoped StoragePort proof for complete exact typed field and row coverage. No direct catalog or query crate needed to supply policy/exact snapshot facts; caller sends already qualified scope. If one stripe mismatches identity, preserve visible projection root and return failure, not scan partial success or patching from a newer base.; existing IDs TEST-891EB5E2008C252E688B-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Failure decision: complete aligned row-identity coverage under selected root can support projected scan; equal count with reordered row basis or omitted field refuses candidate before activation. Safely discard uninstalled buffers only after consumers drain; lost root publication keeps predecessor protections. Valid alternative requires exact owning cut and authority, not independently decodable stripes spliced by label. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: Worksheet STRIPE-ROW-COORDINATE-PERMUTATION, NotRun: individually exact independently encoded stripes have equal row counts, but negative permutes two stable row identities under one field. Compare to row-wise authoritative oracle at exact cut; reject misalignment even when each local codec round trip succeeds. Reviewer retains root/member proofs, expected field coordinates and private candidate cleanup, no manufactured row association by ordinal alone.; existing IDs TEST-891EB5E2008C252E688B-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-891EB5E2008C252E688B-9E73E878F3, REQ-891EB5E2008C252E688B-53D0C7ED15 and existing verification identifiers TEST-891EB5E2008C252E688B-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified row basis, field coverage and generation to verified segment evidence.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [chunk.contract.md](chunk.contract.md) · [engine.contract.md](engine.contract.md).

### Normative behaviour and paired acceptance

**REQ-891EB5E2008C252E688B-R153-01.** Segment MUST verify aligned row identities and complete required fields, not row count alone.

**TEST-891EB5E2008C252E688B-R153-01 (NotRun; verifies REQ-891EB5E2008C252E688B-R153-01).** NotRun — Field A maps [r1,r2,r3], B maps [r1,r3,r2]; reject segment despite count 3.

**REQ-891EB5E2008C252E688B-R153-02.** Uncertain segment root publication MUST preserve predecessor protections.

**TEST-891EB5E2008C252E688B-R153-02 (NotRun; verifies REQ-891EB5E2008C252E688B-R153-02).** NotRun — Seal segment S2 and lose root publication reply while S1 is pinned; retain S1 and S2 until resolution.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Hold the exact required row and field inventory for one segment generation; independently prove all required chunks and cross-field row identity alignment before seal. Count equal stripes by actual row identity, not positional length. If selection changes or is unknown, preserve both old and staged segment protections until owner settlement.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [column.contract.md](column.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-891EB5E2008C252E688B-R193-01.** Segment completion MUST prove all required field/row pairs at the admitted cut and reject equal-count stripes with divergent row identity.

**TEST-891EB5E2008C252E688B-R193-01 (NotRun; verifies REQ-891EB5E2008C252E688B-R193-01).** Expected A,B,C for F,G. F covers A,B,C; G covers A,C,D with same cardinality. Seal refuses; predecessor stays selected. If selection reply lost on a valid alternate fixture, retain both generations until resolved.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 complete derived segment
Input exact synthetic source snapshot owner (generation nonzero, retained original fixture), independently declared nonzero unique field IDs in requested deterministic order, exact strictly increasing row-ID vector and one value per field/row (Option<i128>, no absent slot). Derived frame-building is pure and immutable: process fields in given order, rows in order; per field choose maximal next positive N with checked chunk length 40+24N+ceil(N/8) ≤ admitted P (binary-search monotonic bound or checked successive increment, no arbitrary global maximum; deterministic largest). If one row cannot fit, admission refusal before field emits; zero rows emits zero chunks. Precompute per-field chunk and exact byte counts via checked arithmetic, hold original snapshot and all fixed vector/byte backing, then encode private chunks, validate exact field/row coverage using column proof. Segment candidate complete only if all required fields supplied exactly once and every expected row matched at same generation. Empty field selection refused; selected rows may be zero; field array order is requested order, not field-label lexical order. No opaque coverage from row count, no compression/Arrow/materialized source storage truth. Failure before complete segment withholds all candidate views, disposes private backing separately, source untouched. Derived segment can be re-admitted as its own immutable fixture with exact expected identities; never published as primary committed root.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [column.contract.md](column.contract.md) · [chunk.contract.md](chunk.contract.md).

**REQ-891EB5E2008C252E688B-R195-01.** COL-V1 segment MUST build deterministic complete aligned immutable chunks from exact independent row/field input and validate all expected pairs before presenting complete derived candidate.

**TEST-891EB5E2008C252E688B-R195-01 (NotRun; verifies REQ-891EB5E2008C252E688B-R195-01).** CO-04: P=89 fits at most two rows (40+48+1=89), N=3→chunk lengths2,1; fields [9,2] kept in request order. Missing field2 or same-label wrong field id refuses. P=64 cannot fit one row (65), no candidate. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/segment.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-891EB5E2008C252E688B-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/segment.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-891EB5E2008C252E688B-R196-01 (NotRun; verifies REQ-891EB5E2008C252E688B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/segment.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-891EB5E2008C252E688B-R234-01.** Deterministic maximal bounded chunk partition over exact unique fields and strictly ordered row IDs, typed full input validation and immutable re-admission. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-891EB5E2008C252E688B-R234-01 (NotRun in design; verifies REQ-891EB5E2008C252E688B-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
