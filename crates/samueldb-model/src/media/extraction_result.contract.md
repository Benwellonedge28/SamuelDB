---
document_id: "SDB-DOC-F93CC04E6E9DD1EE54CB"
title: "Contract: crates/samueldb-model/src/media/extraction_result.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/extraction_result.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/extraction_result.contract.md"
implementation_path: "crates/samueldb-model/src/media/extraction_result.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F93CC04E6E9DD1EE54CB-R153-01","REQ-F93CC04E6E9DD1EE54CB-R153-02"]
test_ids: ["TEST-F93CC04E6E9DD1EE54CB-BED7DE933A","TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC","TEST-F93CC04E6E9DD1EE54CB-R153-01","TEST-F93CC04E6E9DD1EE54CB-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "1bfb543ebf6a480e314ecfd4438d84bda5c5a7bbdd387beb7c0e412428b628b8"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e066e9aa845c075d19fe60e306a269f6d14739305bfa797ecdcb9f1334ea68ef"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC"],"verification":["TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R153-01","test":"TEST-F93CC04E6E9DD1EE54CB-R153-01","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R153-02","test":"TEST-F93CC04E6E9DD1EE54CB-R153-02","status":"NotRun"}]
---

# Contract: crates/samueldb-model/src/media/extraction_result.rs

**Proposed Safe Rust source, not implemented.** Owner: model. [Controlling design](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [Safe Rust governance](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate canonical OCR/transcript envelope, source binding, selector geometry/time, coverage and typed immutable text. No decoding, policy or truth authority.

## Required acceptance
E01–E03 and E09; unknown schema, bad bounds or corrupt digest cannot stage.

## Derived export custody and destination proof (R078)

Source coordinates and digests require own release authorization; text export does not grant these. Produce explicitly allowed projection or refuse required metadata, rather than including raw URI, path or source identifier for convenience.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateExtractionEnvelope takes running attempt lease identity, immutable source manifest and canonical payload. Correlate job/attempt/provider/config/source before validating sections; independently validate coordinate bounds, ordinal order and per-domain coverage, then stage typed machine-unreviewed evidence only. Fixture zero OCR segments plus an explicit selected-page status is a valid observation, while zero segments plus omitted page status does not yield complete coverage; a later different digest from the same attempt never replaces the accepted candidate.

## Paired interface R090 · A05

[Integration rule A05](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a05) · [Counterpart](../../../../crates/samueldb-model/src/media/review.contract.md).

A05 → crates/samueldb-model/src/media/review.contract.md. SealReviewableExtraction takes admitted job/attempt, exact source and representation identity/digest, selectors and qualified complete coverage evidence, returning an immutable machine-unreviewed result reference. Fixture exact result [0,2) bound to representation r1 can become a review candidate, while replay with content altered under same attempt may not change the reviewed representation.

## Implementation acceptance R095-MODEL-25

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

For EXTRACT1 text 'Aé B', selected derived text scalar span [1,3) covers é and space, with nonempty admitted source selector and exact Unicode-scalar extent. Exact job attempt/config/source match and requested-page status required; one omitted requested page refuses complete coverage even when digest verifies. Candidate cannot replace previous accepted result; discard private buffers and leave immutable original untouched.

## End-to-end schedule R099-N06-2

[Implementation schedule N06](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n06) · [Step 1](../../../../crates/samueldb-model/src/media/selector.contract.md#end-to-end-schedule-r099-n06-1) · [Step 3](../../../../crates/samueldb-model/src/media/review.contract.md#end-to-end-schedule-r099-n06-3). Documentary acceptance only; not executed.

N06 role 2/3 · Under qualified EXTRACT1 validate running attempt a7, source A/r4, representation k, matching selector and complete explicitly declared selected-page coverage. Produce immutable machine-unreviewed result d7 only after envelope validates. Interrupt before selected-page status check or supply mismatched raster representation: staged text/digest alone cannot give coverage or reviewed eligibility.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R099-N06 record immutable a7 attempt/processor evidence, A/r4, representation k and exact selector mapping; independently compare requested page IDs against explicit observed/unreadable/unsupported coverage entries. Remove one required status or replace raster evidence and require no staged complete d7, reviewed state or released text. Digest parity cannot substitute for proof of source, selector or full declared coverage.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Optional EXTRACT1 requires admitted worker attempt and exact scoped job/provider/version, source revision/representation, coordinate and output envelope evidence. Check identity, typed content and required selected coverage before assembling machine-unreviewed proposal for transaction/review ownership. Missing source proof or page status blocks complete result and does not grant approved text, current search visibility or worker execution from model.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A valid Machine-unreviewed result with explicitly declared Unreadable/Unsupported regions is distinct from a result whose required coverage statements are missing. The former preserves recorded gaps without claiming review or full observation; the latter refuses the requested qualified envelope. Drop private candidate when source/attempt evidence mismatches; do not replace immutable original or replay a different output under same accepted attempt identity.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Validate coverage against the exact requested domain independently of returned text and segment count. An eligible OCR attempt can return zero segments when selected pages each have explicit qualified status, but omitted page coverage cannot substitute for either empty recognition or normal machine-unreviewed output. A replay compares exact same attempt/result digest and full selected coordinate/representation identity; signatures authenticate declared output without confirming accuracy or review.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later EXTRACT1 result envelope: provider attempt identity, exact source/coordinate evidence and declared selected-page/track coverage must qualify before any machine-unreviewed result is staged. On mismatch or incomplete coverage proof withhold publication; never auto-review or borrow provider attestation as accuracy. Exit with exact schema, source, coordinates, gap and cancel controls under [160 extract1 result envelope and coordinates](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md); original-byte MEDIA1 remains distinct.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model owns typed envelope, selector, declared source coverage and logical result qualification, not running a worker or implementing canonical framing/auth transport. Authorized caller supplies bounded validated bytes/attempt evidence, model uses its types/schema/core/catalog/error seams and returns staged logical result only. Missing custody/coordinate or page proof blocks candidate; no direct dependency on codec/network or reinterpretation as reviewed content.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-EXTRACT1-PAGES: qualified attempt a12 for pages [2,4] of one immutable source reports page2 Observed, page4 Unreadable and no segments on page4. Independent coverage oracle recognizes explicit unreadable region, not absence of text fact or whole-source completeness. Dropping page4 status instead fails required coverage; retain exact job/representation/profile evidence, machine-unreviewed result state and refusal withholding of any successful staged result.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-013 · MediaExtractionCandidate](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-013)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R127 | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R110 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L11: Derived export custody and destination proof (R078) | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L73: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R113 | Review section |
| Recovery | L51: Failure decisions R113 | Review section |
| Serialization | L73: literal candidate | Review context |
| Compatibility | L63: Release qualification relevance R124 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F93CC04E6E9DD1EE54CB-BED7DE933A | 39 | evidence_group |
| TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: ValidateExtractionEnvelope takes running attempt lease identity, immutable source manifest and canonical payload. Correlate job/attempt/provider/config/source before validating sections; independently validate coordinate bounds, ordinal order and per-domain coverage, then stage typed machine-unreviewed evidence only. Fixture zero OCR segments plus an explicit selected-page status is a valid observation, while zero segments plus omitted page status does not yield complete coverage; a later differ […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Model owns typed envelope, selector, declared source coverage and logical result qualification, not running a worker or implementing canonical framing/auth transport. Authorized caller supplies bounded validated bytes/attempt evidence, model uses its types/schema/core/catalog/error seams and returns staged logical result only. Missing custody/coordinate or page proof blocks candidate; no direct dependency on codec/network or reinterpretation as reviewed content.; existing IDs TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: A valid Machine-unreviewed result with explicitly declared Unreadable/Unsupported regions is distinct from a result whose required coverage statements are missing. The former preserves recorded gaps without claiming review or full observation; the latter refuses the requested qualified envelope. Drop private candidate when source/attempt evidence mismatches; do not replace immutable original or replay a different output under same accepted attempt identity. | Review applicability and completeness |
| Acceptance evidence | L76–81, Implementation evidence packet R133; L80: V133-EXTRACT1-PAGES: qualified attempt a12 for pages [2,4] of one immutable source reports page2 Observed, page4 Unreadable and no segments on page4. Independent coverage oracle recognizes explicit unreadable region, not absence of text fact or whole-source completeness. Dropping page4 status instead fails required coverage; retain exact job/representation/profile evidence, machine-unreviewed result state and refusal withholding of any successful staged result.; existing IDs TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed OCR/transcript envelope, source/selector and coverage → private candidate. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [160-extract1-result-envelope-and-coordinates.md](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [458-r127-module-dependency-and-authority-round-two.md](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md) · [review.contract.md](review.contract.md) · [selector.contract.md](selector.contract.md).

### Normative behaviour and paired acceptance

**REQ-F93CC04E6E9DD1EE54CB-R153-01.** MUST validate exact attempt, source and covered selectors

**TEST-F93CC04E6E9DD1EE54CB-R153-01 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R153-01).** Attempt for pages 1,2 returns only page1 while claiming complete; withhold staged complete candidate. (NotRun).

**REQ-F93CC04E6E9DD1EE54CB-R153-02.** MUST reject corrupt result and preserve unreviewed status

**TEST-F93CC04E6E9DD1EE54CB-R153-02 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R153-02).** Transcript r3 with digest mismatch refuses; corrected matching digest yields unreviewed candidate only, not reviewed truth. (NotRun).

### Applicability and remaining decisions

Later EXTRACT1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed ocr/transcript envelope, source/selector and coverage under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
