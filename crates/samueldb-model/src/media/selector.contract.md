---
document_id: "SDB-DOC-34BD70B866E119D19B8D"
title: "Contract: crates/samueldb-model/src/media/selector.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/selector.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/selector.contract.md"
implementation_path: "crates/samueldb-model/src/media/selector.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-34BD70B866E119D19B8D-R153-01","REQ-34BD70B866E119D19B8D-R153-02","REQ-34BD70B866E119D19B8D-R165-01","REQ-34BD70B866E119D19B8D-R193-01","REQ-34BD70B866E119D19B8D-R195-01","REQ-34BD70B866E119D19B8D-R196-01","REQ-34BD70B866E119D19B8D-R196-02","REQ-34BD70B866E119D19B8D-R235-01"]
test_ids: ["TEST-34BD70B866E119D19B8D-A54EFB93EB","TEST-34BD70B866E119D19B8D-9D3DC7617C","TEST-34BD70B866E119D19B8D-R153-01","TEST-34BD70B866E119D19B8D-R153-02","TEST-34BD70B866E119D19B8D-R165-01","TEST-34BD70B866E119D19B8D-R193-01","TEST-34BD70B866E119D19B8D-R195-01","TEST-34BD70B866E119D19B8D-R196-01","TEST-34BD70B866E119D19B8D-R196-02","TEST-34BD70B866E119D19B8D-R235-01"]
referenced_requirement_ids: ["P092"]
prior_document_sha256: "d50156eb4d032a42e54e58126c406faddbd5b53e798cd014e291081ae7b8ecad"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99ddeef46f08e409586333b1b5fa0ddff44580b12283096001fc612b59fde3b2"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-34BD70B866E119D19B8D-9D3DC7617C"],"verification":["TEST-34BD70B866E119D19B8D-9D3DC7617C"]}}
paired_requirement_tests: [{"requirement":"REQ-34BD70B866E119D19B8D-R153-01","test":"TEST-34BD70B866E119D19B8D-R153-01","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R153-02","test":"TEST-34BD70B866E119D19B8D-R153-02","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R165-01","test":"TEST-34BD70B866E119D19B8D-R165-01","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R193-01","test":"TEST-34BD70B866E119D19B8D-R193-01","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R195-01","test":"TEST-34BD70B866E119D19B8D-R195-01","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R196-01","test":"TEST-34BD70B866E119D19B8D-R196-01","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R196-02","test":"TEST-34BD70B866E119D19B8D-R196-02","status":"NotRun"},{"requirement":"REQ-34BD70B866E119D19B8D-R235-01","test":"TEST-34BD70B866E119D19B8D-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Qualified coordinate mapping, bounds and revision provider"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["MODEL-MEDIA1-range-pure: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-model/src/media/selector.rs

**Revision 045 P092:** [Candidate refinement](../../../../docs/implementation/299-p092-exact-transcript-interchange.md). Existing authority remains controlling.

**Proposed Safe Rust source; not implemented.** Owner: model. [Multimodal model](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Typed byte, Unicode scalar, frame-region and track-tick selector bounds tied to exact source revision coordinates.

## Required acceptance
Reject stale source, unit/axis mismatch or out-of-range span, no best-effort rebinding.

## Multimodal identity and typed coordinates (R081)

Validate half-open selector endpoints after matching the exact revision and representation coordinate descriptor. For decoded scalar sequence A, U+1F600, B, scalar range [1,2) selects exactly the emoji, never one surrogate or one original byte. A region [0,0)×[0,3) is invalid, even if an empty byte selector is registered; orientation change requires a new derived selector with provenance, not silent clamping or rotation.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindTextSpan takes immutable text representation/version, supported normalization profile, authorization and scalar [a,b). First validate exact representation and count or proven scalar-to-byte index, then require range within bounds, then map both endpoints without substituting host UTF-16 indices. Fixture in text Aé😀, [1,3) selects é😀 and corresponds to six UTF-8 bytes; an endpoint 4 or replay against a revised representation refuses rather than clipping.

## Paired interface R089 · N09

[Integration rule N09](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n09) · [Counterpart](../../../../crates/samueldb-model/src/media/revision.contract.md).

N09 ← crates/samueldb-model/src/media/revision.contract.md. BindNamedTextSelector(immutableRepresentationRef,scalarRange,currentScope) checks same representation identity/schema before validating range and bounded scalar-to-byte mapping, then yields a scoped nonmutating selection. Fixture Aé😀 [1,3) corresponds to byte [1,7), but a replacement representation with the same scalar length refuses. Revocation before response admission drops the full pending result.

## Implementation acceptance R094-MODEL-23

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under qualified literal UTF-8 text selectors, source A😀Z range [1,2) gives the four emoji bytes (byte [1,5)); a selector using UTF-16 code-unit offsets to request [1,3) cannot be treated as the same one-character selector. Refuse mismatched coordinate/representation or scope before release; recent revocation drops the complete private buffer rather than allowing a prefix.

## End-to-end schedule R099-N06-1

[Implementation schedule N06](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n06) · [Step 2](../../../../crates/samueldb-model/src/media/extraction_result.contract.md#end-to-end-schedule-r099-n06-2) · [Step 3](../../../../crates/samueldb-model/src/media/review.contract.md#end-to-end-schedule-r099-n06-3). Documentary acceptance only; not executed.

N06 role 1/3 · Pin A/r4 immutable literal UTF-8 representation k for text 'aé😀z'; selector scalar [1,3) maps exact byte [1,7). A replacement k2 with same visible string is still a different representation, and adopting k's selector unchecked refuses. Clean up invalid range scratch and emit no protected snippet.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record R099-N06 pinned A/r4/R1 representation digest and exact literal UTF-8 bytes for aé😀z; independently count scalar-map [1,3)→byte [1,7) and verify selected bytes C3 A9 F0 9F 98 80 under current scope. Test same text length in another immutable representation and revoked authorization before release: no snippet, offset disclosure or retained private result. Matching lengths alone cannot qualify selector reuse.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume immutable source/revision or representation binding, declared coordinate system/edition and exact scoped coverage where required. Check target and current rights before comparing bounds or mapping authorized offsets; hand scoped validated selector to reader/worker owner. No native raster/codec/default coordinate conversion from model; absent exact mapping, mismatched representation or denied range refuses without clipping, revealing bounds or inheriting rights from bytes.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A valid half-open range over one immutable eligible representation can be released only under current rights. Unknown coordinate mapping, stale representation or out-of-range endpoint refuses rather than clipping or guessing after text/source revision. Drop private mapped offsets/result before release on revocation; retry with exact authorized representation and range, never follow the same scalar counts onto another immutable target.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Preserve immutable coordinate representation solely for the selected domain. In Text Aé😀, scalar [1,3) maps to UTF-8 byte [1,7); that does not make the text byte span a selector on original image/file. A crossing requires independently qualified mapping, and same length after normalization or OCR correction is not evidence. Check rights to exact coordinates before disclosing bounds, then verify supported range/encoding/profile.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified media selector/EXTRACT1 coordinates: exact immutable representation, normalization profile and selector coordinate system must qualify before mapping. Unknown representation or unsupported coordinate migration refuses without clipping or offset reuse, with no unauthorized snippet disclosure. Exit with exact UTF-8/scalar and page/track binding/refusal evidence in [155 multimodal selectors and derived lineage](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) and [160 extract1 result envelope and coordinates](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Model accepts scoped immutable representation and coordinate evidence through its declared types/schema/catalog/core/error interfaces and owner-provided authorization. It validates typed bounds in that context, not decoding media, rereading storage or calling an extraction worker. Missing exact mapping or denied representation blocks valid selector and coordinate disclosure instead of clipping range or opening a different media revision.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TEXT-RANGE: literal immutable source "éa😀" has scalar [1,3) corresponding to byte [2,7) and payload 61 F0 9F 98 80. Compare independent UTF-8 offsets against selected representation, then revoke rights or present same-length different source ID to require no snippet. Retain exact source digest, scoped mapping, zero output on stale/failure; no UTF-16 or original media reanchor.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-005 · MediaOriginalByteRange](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-005)
- [TYPE-MED-006 · MediaTextSpan](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-006)
- [TYPE-MED-007 · MediaImageRegion](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-007)
- [TYPE-MED-008 · MediaDocumentPageRegion](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-008)
- [TYPE-MED-009 · MediaAudioTrackSegment](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-009)
- [TYPE-MED-010 · MediaVideoTrackSegment](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-010)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L33: literal candidate | Review context |
| Ownership | L7: Responsibility | Review section |
| Does not own | L71: Dependency and authority boundary R130 | Review section |
| Requirements | L51: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Dependencies | L47: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L17: Implementation handoff R086 | Review section |
| Behaviour | L11: literal candidate | Review context |
| Integration | L17: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L27: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L39: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L53: Failure decisions R114 | Review section |
| Recovery | L53: Failure decisions R114 | Review section |
| Serialization | L51: literal candidate | Review context |
| Compatibility | L65: Release qualification relevance R125 | Review section |
| Observability | L41: Implementation sign-off evidence R103 | Review section |
| Testing | L10: Required acceptance | Review section |
| Acceptance criteria | L10: Required acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-34BD70B866E119D19B8D-A54EFB93EB | 41 | evidence_group |
| TEST-34BD70B866E119D19B8D-9D3DC7617C | 77 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L18–23, Implementation handoff R086; L22: BindTextSpan takes immutable text representation/version, supported normalization profile, authorization and scalar [a,b). First validate exact representation and count or proven scalar-to-byte index, then require range within bounds, then map both endpoints without substituting host UTF-16 indices. Fixture in text Aé😀, [1,3) selects é😀 and corresponds to six UTF-8 bytes; an endpoint 4 or replay against a revised representation refuses rather than clipping. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L72–77, Dependency and authority boundary R130; L76: Model accepts scoped immutable representation and coordinate evidence through its declared types/schema/catalog/core/error interfaces and owner-provided authorization. It validates typed bounds in that context, not decoding media, rereading storage or calling an extraction worker. Missing exact mapping or denied representation blocks valid selector and coordinate disclosure instead of clipping range or opening a different media revision.; existing IDs TEST-34BD70B866E119D19B8D-9D3DC7617C | Review applicability and completeness |
| Failure/recovery | L54–59, Failure decisions R114; L58: A valid half-open range over one immutable eligible representation can be released only under current rights. Unknown coordinate mapping, stale representation or out-of-range endpoint refuses rather than clipping or guessing after text/source revision. Drop private mapped offsets/result before release on revocation; retry with exact authorized representation and range, never follow the same scalar counts onto another immutable target. | Review applicability and completeness |
| Acceptance evidence | L78–83, Implementation evidence packet R134; L82: V134-TEXT-RANGE: literal immutable source "éa😀" has scalar [1,3) corresponding to byte [2,7) and payload 61 F0 9F 98 80. Compare independent UTF-8 offsets against selected representation, then revoke rights or present same-length different source ID to require no snippet. Retain exact source digest, scoped mapping, zero output on stale/failure; no UTF-16 or original media reanchor.; existing IDs TEST-34BD70B866E119D19B8D-9D3DC7617C | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact source revision, coordinate system, typed selector → checked bounds. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [160-extract1-result-envelope-and-coordinates.md](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md).

### Normative behaviour and paired acceptance

**REQ-34BD70B866E119D19B8D-R153-01.** MUST not reinterpret coordinates across representations

**TEST-34BD70B866E119D19B8D-R153-01 (NotRun; verifies REQ-34BD70B866E119D19B8D-R153-01).** Frame rect at r1 width100 must not be used on r2 width200 without admitted mapping. (NotRun).

**REQ-34BD70B866E119D19B8D-R153-02.** MUST distinguish coordinate units and validate bounds

**TEST-34BD70B866E119D19B8D-R153-02 (NotRun; verifies REQ-34BD70B866E119D19B8D-R153-02).** Unicode scalar span [1,2) of "éx" selects x; byte offset span cannot be equated, out-of-range refuses. (NotRun).

### Applicability and remaining decisions

Later media/EXTRACT1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish exact source revision, coordinate system, typed selector under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [154-multimodal-ingestion-and-range-integrity.md](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [159-media-extract1-job-and-admission.md](../../../../docs/implementation/159-media-extract1-job-and-admission.md) · [410-r068-current-media-derivative-generations.md](../../../../docs/implementation/410-r068-current-media-derivative-generations.md).

**REQ-34BD70B866E119D19B8D-R165-01.** Selector MUST preserve declared coordinate family, exact immutable revision and bound convention, and must apply only the admitted operation's zero-span policy rather than reinterpret empty span as full asset or unknown range.

**TEST-34BD70B866E119D19B8D-R165-01 (NotRun; verifies REQ-34BD70B866E119D19B8D-R165-01).** NotRun: For an admitted byte selector with equal bounds at offset 5, verify the operation's empty/refuse contract; never return full payload or reuse the same numbers as Unicode coordinates.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Represent byte/scalar/frame/track selector coordinate kinds distinctly and validate only under the exact leased source revision. A numeric offset never crosses coordinate kinds through a cast. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [299-p092-exact-transcript-interchange.md](../../../../docs/implementation/299-p092-exact-transcript-interchange.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

**REQ-34BD70B866E119D19B8D-R193-01.** Represent byte/scalar/frame/track selector coordinate kinds distinctly and validate only under the exact leased source revision; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-34BD70B866E119D19B8D-R193-01 (NotRun; verifies REQ-34BD70B866E119D19B8D-R193-01).** Range [1,2) byte versus Unicode-scalar selector for multibyte text has distinct interpretation; wrong revision refuses before read.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Qualified coordinate mapping, bounds and revision provider.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use exact bound original-byte coordinate descriptor and target RevisionID; half-open start/end checked against declared length before subtraction/host conversion. Return only checked range descriptor. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [asset.contract.md](asset.contract.md) · [revision.contract.md](revision.contract.md) · [mod.contract.md](mod.contract.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md).

**REQ-34BD70B866E119D19B8D-R195-01.** This media/selector role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-34BD70B866E119D19B8D-R195-01 (NotRun; verifies REQ-34BD70B866E119D19B8D-R195-01).** R1 length5: [1,4)→length3; [5,5)→empty; [4,6) and same bounds on substituted revision fail. No actual byte read or decode. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/media/selector.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-MEDIA1-range-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-34BD70B866E119D19B8D-R196-01.** Preserve exact approved role crates/samueldb-model/src/media/selector.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-34BD70B866E119D19B8D-R196-01 (NotRun; verifies REQ-34BD70B866E119D19B8D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/media/selector.contract.md membership and scope MODEL-MEDIA1-range-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. model-media1-range-pure -> tests/integration/multimodal_assets.rs (relative ../../../../tests/integration/multimodal_assets.rs).

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [multimodal_assets.contract.md](../../../../tests/integration/multimodal_assets.contract.md).

**REQ-34BD70B866E119D19B8D-R196-02.** crates/samueldb-model/src/media/selector.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-34BD70B866E119D19B8D-R196-02 (NotRun; verifies REQ-34BD70B866E119D19B8D-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/multimodal_assets.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-34BD70B866E119D19B8D-R235-01.** Explicit original revision/coordinate half-open native bounds checked before subtraction; empty legal. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-34BD70B866E119D19B8D-R235-01 (NotRun in documentary register; separate local evidence).** Actual [1,4) length3, empty, overrun and substituted revision refusal. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/multimodal_assets.rs only as private cfg(test) child under model-media1-range-pure + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
