---
document_id: "SDB-DOC-F93CC04E6E9DD1EE54CB"
title: "Contract: crates/samueldb-model/src/media/extraction_result.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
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
requirement_ids: ["REQ-F93CC04E6E9DD1EE54CB-R153-01","REQ-F93CC04E6E9DD1EE54CB-R153-02","REQ-F93CC04E6E9DD1EE54CB-R193-01","REQ-F93CC04E6E9DD1EE54CB-R196-01","REQ-F93CC04E6E9DD1EE54CB-R196-02","REQ-F93CC04E6E9DD1EE54CB-R197-01","REQ-F93CC04E6E9DD1EE54CB-R235-01"]
test_ids: ["TEST-F93CC04E6E9DD1EE54CB-BED7DE933A","TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC","TEST-F93CC04E6E9DD1EE54CB-R153-01","TEST-F93CC04E6E9DD1EE54CB-R153-02","TEST-F93CC04E6E9DD1EE54CB-R193-01","TEST-F93CC04E6E9DD1EE54CB-R196-01","TEST-F93CC04E6E9DD1EE54CB-R196-02","TEST-F93CC04E6E9DD1EE54CB-R197-01","TEST-F93CC04E6E9DD1EE54CB-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "1bfb543ebf6a480e314ecfd4438d84bda5c5a7bbdd387beb7c0e412428b628b8"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88694d41d52c01f21557504e67c913ad95372d72d29d61b95cb98c9a5f70aa7d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC"],"verification":["TEST-F93CC04E6E9DD1EE54CB-F3BC8883CC"]}}
paired_requirement_tests: [{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R153-01","test":"TEST-F93CC04E6E9DD1EE54CB-R153-01","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R153-02","test":"TEST-F93CC04E6E9DD1EE54CB-R153-02","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R193-01","test":"TEST-F93CC04E6E9DD1EE54CB-R193-01","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R196-01","test":"TEST-F93CC04E6E9DD1EE54CB-R196-01","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R196-02","test":"TEST-F93CC04E6E9DD1EE54CB-R196-02","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R197-01","test":"TEST-F93CC04E6E9DD1EE54CB-R197-01","status":"NotRun"},{"requirement":"REQ-F93CC04E6E9DD1EE54CB-R235-01","test":"TEST-F93CC04E6E9DD1EE54CB-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Canonical extraction envelope, selector and coverage qualification"}
r196_review: {"disposition":"Joint owner scope and private test attachment proposal","remaining_gate":"Actual source and test graph NotRun."}
approved_design_scopes: ["MODEL-MEDIA-LINEAGE1-fixture: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Validate selector against source revision and coordinate domain before staging text/annotation coverage. Empty extracted text is not proof of original source range coverage; coverage evidence remains separate. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [160-extract1-result-envelope-and-coordinates.md](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-F93CC04E6E9DD1EE54CB-R193-01.** Validate selector against source revision and coordinate domain before staging text/annotation coverage; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-F93CC04E6E9DD1EE54CB-R193-01 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R193-01).** Two OCR results with identical text but one wrong source revision: wrong source refuses regardless of text equality.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Canonical extraction envelope, selector and coverage qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-MEDIA-LINEAGE1-fixture: Validate narrow one-page OCR inert fixture envelope, exact literal UTF-8 scalar spans and half-open bounded pixel regions with explicit coverage and optional typed confidence. No accepted/publication claim.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [160-extract1-result-envelope-and-coordinates.md](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [asset.contract.md](asset.contract.md) · [revision.contract.md](revision.contract.md) · [selector.contract.md](selector.contract.md) · [mod.contract.md](mod.contract.md) · [derivation.contract.md](derivation.contract.md) · [review.contract.md](review.contract.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [301-p094-multimodal-review.md](../../../../docs/implementation/301-p094-multimodal-review.md).

**REQ-F93CC04E6E9DD1EE54CB-R196-01.** This media/extraction_result role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-F93CC04E6E9DD1EE54CB-R196-01 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R196-01).** Text éa exactly two scalars, span[0,1) valid, [0,3) invalid; overlapping boxes retain ordinal order, unsupported page with segments refuses. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA-LINEAGE1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Propose one private cfg(test) child attachment of tests/integration/media_extraction.rs (relative ../../../../tests/integration/media_extraction.rs) to crates/samueldb-model/src/media/extraction_result.rs only under exact named model-media-lineage1-fixture unit selector. Same Rev196 owner proposal MODEL-MEDIA-LINEAGE1-fixture and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [media_extraction.contract.md](../../../../tests/integration/media_extraction.contract.md).

**REQ-F93CC04E6E9DD1EE54CB-R196-02.** crates/samueldb-model/src/media/extraction_result.contract.md MUST select only exact private tests/integration/media_extraction.rs source under model-media-lineage1-fixture and never export it.

**TEST-F93CC04E6E9DD1EE54CB-R196-02 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R196-02).** NotRun: validate model-media-lineage1-fixture ordinary versus unit source graph; duplicate separate tests/integration/media_extraction.rs target or ordinary include fails.

**Design handoff disposition:** Joint owner scope and private test attachment proposal.

**Remaining gate:** Actual source and test graph NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/media/extraction_result.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-MEDIA-LINEAGE1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F93CC04E6E9DD1EE54CB-R197-01.** Preserve exact approved role crates/samueldb-model/src/media/extraction_result.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F93CC04E6E9DD1EE54CB-R197-01 (NotRun; verifies REQ-F93CC04E6E9DD1EE54CB-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/media/extraction_result.contract.md membership and scope MODEL-MEDIA-LINEAGE1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-F93CC04E6E9DD1EE54CB-R235-01.** Complete single-page literal UTF-8 scalar count and ordinal segments, bounded half-open pixel boxes, explicit coverage and exact typed Rational confidence via canonical numerator/positive denominator compared by existing Types Integer comparator. No publish. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-F93CC04E6E9DD1EE54CB-R235-01 (NotRun in documentary register; separate local evidence).** Actual éa two scalars, overlapping boxes, 1/2 confidence, bad span/coverage refusal. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/media_extraction.rs only as private cfg(test) child under model-media-lineage1-fixture + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
