---
document_id: "SDB-DOC-D75049813B8E01C270D3"
title: "Contract: crates/samueldb-model/src/media/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/mod.contract.md"
implementation_path: "crates/samueldb-model/src/media/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D75049813B8E01C270D3-R153-01","REQ-D75049813B8E01C270D3-R153-02","REQ-D75049813B8E01C270D3-R193-01","REQ-D75049813B8E01C270D3-R195-01","REQ-D75049813B8E01C270D3-R196-01","REQ-D75049813B8E01C270D3-R235-01"]
test_ids: ["TEST-D75049813B8E01C270D3-94D5D9F4B6","TEST-D75049813B8E01C270D3-0B89319A95","TEST-D75049813B8E01C270D3-R153-01","TEST-D75049813B8E01C270D3-R153-02","TEST-D75049813B8E01C270D3-R193-01","TEST-D75049813B8E01C270D3-R195-01","TEST-D75049813B8E01C270D3-R196-01","TEST-D75049813B8E01C270D3-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "e571b821fedb4b43f4f27749d70417ea85908a5dc28cd6e5050e15c7a7aafced"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "924af873d371b435ee9eea58fbca8f9f03239e5d273fb87971bff58547404363"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D75049813B8E01C270D3-0B89319A95"],"verification":["TEST-D75049813B8E01C270D3-0B89319A95"]}}
paired_requirement_tests: [{"requirement":"REQ-D75049813B8E01C270D3-R153-01","test":"TEST-D75049813B8E01C270D3-R153-01","status":"NotRun"},{"requirement":"REQ-D75049813B8E01C270D3-R153-02","test":"TEST-D75049813B8E01C270D3-R153-02","status":"NotRun"},{"requirement":"REQ-D75049813B8E01C270D3-R193-01","test":"TEST-D75049813B8E01C270D3-R193-01","status":"NotRun"},{"requirement":"REQ-D75049813B8E01C270D3-R195-01","test":"TEST-D75049813B8E01C270D3-R195-01","status":"NotRun"},{"requirement":"REQ-D75049813B8E01C270D3-R196-01","test":"TEST-D75049813B8E01C270D3-R196-01","status":"NotRun"},{"requirement":"REQ-D75049813B8E01C270D3-R235-01","test":"TEST-D75049813B8E01C270D3-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Media selected module graph and approved export visibility"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-MEDIA1-range-pure: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-model/src/media/mod.rs

**Proposed Safe Rust source; not implemented.** Owner: model. [Multimodal model](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Typed media module facade for immutable revisions, selectors and derived links. No parser or embedded inference authority.

## Required acceptance
Media kinds do not duplicate catalog storage or model ownership.

## Model façade, authority and relational binding (R082)

Keep original revision reads, typed selector validation, and derivative access separate surfaces. An admitted transcript annotation does not inherently authorize original audio bytes, thumbnail reads, or unrestricted search. A compile-time media model availability flag does not launch an extractor or enable extension egress.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Expose verified original read selectors, inert staged result records and derivative lineage as distinct typed paths; only owner-authorized transaction and egress ports can initiate effects. A media attachment recognized by the description or file suffix never acquires parser/runtime authority at import. Fixture minimal MEDIA1 permits original-byte read at [0,0) on a qualified source but cannot launch EXTRACT1 or return derived text.

## Paired interface R092 · N04

[Integration rule N04](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n04) · [Counterpart](../../../../crates/samueldb-model/src/interoperability.contract.md).

N04 → crates/samueldb-model/src/interoperability.contract.md. SelectMediaExportBasis takes authorized media revision, explicit original/derivative role and requested representation scope. Return a frozen verified projection basis and provenance/policy obligations rather than unqualified export bytes. Fixture OCR text may be independently selected by its declared result role but must not qualify as original image bytes or as permission to export another representation.

## Implementation acceptance R097-MODEL-08

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under qualified MEDIA1 caller can read original three bytes [11,22,33] at [1,3), returning [22,33]. With no EXTRACT1 qualification, requesting text generated from those bytes refuses rather than invoking decoder/worker; original-byte read permissions cannot open a review or derivative port. Negative path retains no output/worker grant and does not alter original object.

## End-to-end schedule R101-N06-2

[Implementation schedule N06](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n06) · [Step 1](../../../../crates/samueldb-model/src/media/revision.contract.md#end-to-end-schedule-r101-n06-1) · [Step 3](../../../../crates/samueldb-encoding/src/validation.contract.md#end-to-end-schedule-r101-n06-3). Documentary acceptance only; not executed.

N06 role 2/3 · Under qualified MEDIA1 select exact original byte interval [1,3) at R3, expected [10,20] (hex); never return decoded or derivative bytes. Inject policy revoke after authorized part verification and before response admission, then discard complete pending buffer and report non-disclosing refusal without changing originals.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N06 independently slice immutable original bytes 08 10 20 30 at [1,3) to expect 10 20 under exact R3 rights. Compare actual original representation and released byte count, not a renderer/transcode's result. Revoke policy after verification before admission and observe zero released bytes, no derivative substitute and private buffer cleanup; any early prefix blocks acceptance.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build MEDIA1 original reads, inert staged derivative records and separately qualified extraction/review entry points as distinct roles. Admit exact scope/profile and representation before dispatching to bounded owners; no default content processing or egress. Lack of EXTRACT1/runtime proof blocks extracting even when original read qualifies; no source locator or embedded content defines permission.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Admitted MEDIA1 original-byte read requires exact committed revision and requested authorized bounds; EXTRACT1 or derivative review separately needs its own profile and attempt/results evidence. Missing extraction qualification refuses without worker/egress work, while original access revoked before release discards full staging buffer. Retry with original exact scope or explicitly qualified separate extraction, never use a derivative as original bytes.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat an authorized empty original-byte interval as an empty output only after confirming committed original representation, range and current release rights. In-range empty selectors do not test protected-object existence from denied or unresolved revision. MEDIA1 original reads do not qualify EXTRACT1 execution, derivative disclosure or media-type assertions; refuse unsupported route before attempting externally supplied processor or ambient decoding.

## Release qualification relevance R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later MEDIA1 original byte reads and independently qualified EXTRACT1 dispatch are separate routes. Missing extraction worker or scoped attempt cannot block an otherwise qualified original read, and must not allow guessed text/processor invocation. Exit with exact original-range and wrong-role denial evidence under [154 multimodal ingestion and range integrity](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) and independently qualified job admission in [159 media extract1 job and admission](../../../../docs/implementation/159-media-extract1-job-and-admission.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Separate admitted MEDIA1 original read, qualified extraction worker results and review proposals through existing owner interfaces; model uses allowed types/schema/catalog/core/error and no native media runtime/egress/network/transaction owner dependency. No profile/representation scope means no effect or substituted route. Original byte authority or MIME metadata does not permit worker launch, current derivative release or review by implication.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-MEDIA1-RANGE: qualified original revision bytes 01 02 03 04 at half-open [2,4) yield 03 04 under exact admitted grant. Request EXTRACT1 processor using only same original read capability: refuse before worker/egress. Retain byte oracle, selected representation and provider side-effect counters; no derivative substituted for original.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L25: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L25: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R111 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L49: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L43: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R116 | Review section |
| Recovery | L51: Failure decisions R116 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L63: Release qualification relevance R126 | Review section |
| Observability | L39: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D75049813B8E01C270D3-94D5D9F4B6 | 39 | evidence_group |
| TEST-D75049813B8E01C270D3-0B89319A95 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Expose verified original read selectors, inert staged result records and derivative lineage as distinct typed paths; only owner-authorized transaction and egress ports can initiate effects. A media attachment recognized by the description or file suffix never acquires parser/runtime authority at import. Fixture minimal MEDIA1 permits original-byte read at [0,0) on a qualified source but cannot launch EXTRACT1 or return derived text. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R129; L74: Separate admitted MEDIA1 original read, qualified extraction worker results and review proposals through existing owner interfaces; model uses allowed types/schema/catalog/core/error and no native media runtime/egress/network/transaction owner dependency. No profile/representation scope means no effect or substituted route. Original byte authority or MIME metadata does not permit worker launch, current derivative release or review by implication.; existing IDs TEST-D75049813B8E01C270D3-0B89319A95 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R116; L56: Admitted MEDIA1 original-byte read requires exact committed revision and requested authorized bounds; EXTRACT1 or derivative review separately needs its own profile and attempt/results evidence. Missing extraction qualification refuses without worker/egress work, while original access revoked before release discards full staging buffer. Retry with original exact scope or explicitly qualified separate extraction, never use a derivative as original bytes. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R134; L80: V134-MEDIA1-RANGE: qualified original revision bytes 01 02 03 04 at half-open [2,4) yield 03 04 under exact admitted grant. Request EXTRACT1 processor using only same original read capability: refuse before worker/egress. Retain byte oracle, selected representation and provider side-effect counters; no derivative substituted for original.; existing IDs TEST-D75049813B8E01C270D3-0B89319A95 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed media routes for original read, selectors and independent extraction/review. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [159-media-extract1-job-and-admission.md](../../../../docs/implementation/159-media-extract1-job-and-admission.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

### Normative behaviour and paired acceptance

**REQ-D75049813B8E01C270D3-R153-01.** MUST avoid requiring extraction provider for original-byte access

**TEST-D75049813B8E01C270D3-R153-01 (NotRun; verifies REQ-D75049813B8E01C270D3-R153-01).** MEDIA1 original r5 verified and worker unavailable: authorized original read remains available, extraction refuses. (NotRun).

**REQ-D75049813B8E01C270D3-R153-02.** MUST not grant extraction/review by importing façade

**TEST-D75049813B8E01C270D3-R153-02 (NotRun; verifies REQ-D75049813B8E01C270D3-R153-02).** Build minimal media interface without EXTRACT1; attempted OCR and review fail without parser/model-runtime calls. (NotRun).

### Applicability and remaining decisions

MEDIA1 and separate EXTRACT1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed media routes for original read, selectors and independent extraction/review under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose immutable asset/revision, selector and derivation records separately from review/extraction ownership; namespace import cannot launch media decoding or model process. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-D75049813B8E01C270D3-R193-01.** Expose immutable asset/revision, selector and derivation records separately from review/extraction ownership; namespace import cannot launch media decoding or model process; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-D75049813B8E01C270D3-R193-01 (NotRun; verifies REQ-D75049813B8E01C270D3-R193-01).** Import media module in descriptor-only build and construct a review reference; no decoder/provider/inference entry occurs.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Media selected module graph and approved export visibility.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose asset/revision and original-byte selector validation only; omit extraction/derivation/review and decoder/provider modules under this pure fixture scope. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [asset.contract.md](asset.contract.md) · [revision.contract.md](revision.contract.md) · [selector.contract.md](selector.contract.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md).

**REQ-D75049813B8E01C270D3-R195-01.** This media/mod role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-D75049813B8E01C270D3-R195-01 (NotRun; verifies REQ-D75049813B8E01C270D3-R195-01).** Construct checked R1 selector through facade; attempt render/OCR/read or attach annotation remains unavailable, no provider or writer call. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/media/mod.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-MEDIA1-range-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D75049813B8E01C270D3-R196-01.** Preserve exact approved role crates/samueldb-model/src/media/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D75049813B8E01C270D3-R196-01 (NotRun; verifies REQ-D75049813B8E01C270D3-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/media/mod.contract.md membership and scope MODEL-MEDIA1-range-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-D75049813B8E01C270D3-R235-01.** Separate original byte-range and lineage-only fixture selectors; no processor/provider. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-D75049813B8E01C270D3-R235-01 (NotRun in documentary register; separate local evidence).** Actual range and typed OCR/review fixture separately. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
