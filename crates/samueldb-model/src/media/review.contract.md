---
document_id: "SDB-DOC-767CFB09A411E270A914"
title: "Contract: crates/samueldb-model/src/media/review.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/review.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/review.contract.md"
implementation_path: "crates/samueldb-model/src/media/review.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-767CFB09A411E270A914-R153-01","REQ-767CFB09A411E270A914-R153-02","REQ-767CFB09A411E270A914-R165-01","REQ-767CFB09A411E270A914-R193-01","REQ-767CFB09A411E270A914-R196-01","REQ-767CFB09A411E270A914-R196-02","REQ-767CFB09A411E270A914-R197-01","REQ-767CFB09A411E270A914-R235-01"]
test_ids: ["TEST-767CFB09A411E270A914-6FF1BE9AF5","TEST-767CFB09A411E270A914-F9947EFA6D","TEST-767CFB09A411E270A914-R153-01","TEST-767CFB09A411E270A914-R153-02","TEST-767CFB09A411E270A914-R165-01","TEST-767CFB09A411E270A914-R193-01","TEST-767CFB09A411E270A914-R196-01","TEST-767CFB09A411E270A914-R196-02","TEST-767CFB09A411E270A914-R197-01","TEST-767CFB09A411E270A914-R235-01"]
referenced_requirement_ids: ["P094"]
prior_document_sha256: "2b894d12e4ea2c12411871b12b2ef0f4033b70b6dd4d9a6b28579f089f15a24e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e422f57486ecb5b9bbbc8908adb87f4094c30ef7d5f885957108cfd51fd79327"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-767CFB09A411E270A914-F9947EFA6D"],"verification":["TEST-767CFB09A411E270A914-F9947EFA6D"]}}
paired_requirement_tests: [{"requirement":"REQ-767CFB09A411E270A914-R153-01","test":"TEST-767CFB09A411E270A914-R153-01","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R153-02","test":"TEST-767CFB09A411E270A914-R153-02","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R165-01","test":"TEST-767CFB09A411E270A914-R165-01","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R193-01","test":"TEST-767CFB09A411E270A914-R193-01","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R196-01","test":"TEST-767CFB09A411E270A914-R196-01","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R196-02","test":"TEST-767CFB09A411E270A914-R196-02","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R197-01","test":"TEST-767CFB09A411E270A914-R197-01","status":"NotRun"},{"requirement":"REQ-767CFB09A411E270A914-R235-01","test":"TEST-767CFB09A411E270A914-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Review role and effective overlap/correction semantics"}
r196_review: {"disposition":"Joint owner scope and private test attachment proposal","remaining_gate":"Actual source and test graph NotRun."}
approved_design_scopes: ["MODEL-MEDIA-LINEAGE1-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-model/src/media/review.rs

**Revision 045 P094:** [Candidate refinement](../../../../docs/implementation/301-p094-multimodal-review.md). Existing authority remains controlling.

**Proposed Safe Rust source, not implemented.** Owner: model. [Controlling design](../../../../docs/implementation/161-extract1-review-corrections-and-retention.md) · [Safe Rust governance](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Validate review/correction events, exact-scope references and active review overlap; transaction and security remain authorities.

## Required acceptance
E06/E10/E12; review cannot retarget or grant access.

## Current-source derivative publication (R068)

On correction or retraction atomically switch the selected representation/review binding and invalidate transitive current embedding eligibility. A byte-identical reviewed result still requires its exact review lineage; offsets belong to their immutable representation.

## Derived export custody and destination proof (R078)

Export binds exact accepted representation and review revision, and rechecks withdrawal at final release. Authorized history does not automatically allow issuing a new manifestation of formerly accepted content.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ApplySelectorReview takes authorized actor scope, exact result generation and normalized reviewed selector set, then checks intended accepted/withdrawn edge against existing ownership before yielding an append-only proposal. Delegate reviewed pointer and dependent fencing to the transaction owner; residual overlap requiring unsupported splitting refuses. Fixture withdrawing [0,2) invalidates its descendants but preserves disjoint accepted [4,6), including when both belong to the same result.

## Paired interface R090 · A05

[Integration rule A05](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a05) · [Counterpart](../../../../crates/samueldb-model/src/media/extraction_result.contract.md).

A05 ← crates/samueldb-model/src/media/extraction_result.contract.md. ProposeReviewUnderCAS checks result digest/representation identity and current source/selector rights before constructing a scoped review event under expected review generation. Ordinary EXTRACT1 has no exception for independent derived releases. Fixture two conflicting decisions against same prior edge generation cannot both win and a reviewer cannot apply a seemingly identical range from r1 to r2.

## Implementation acceptance R095-MODEL-26

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under selector-scoped review, accept approved disjoint selectors [0,1) and [4,6) at scoped review generation r, then withdraw [4,6) only after CAS at that exact generation. Ordinary published view retains [0,1); a competing stale withdrawal at r cannot erase the other approved selector or admit old candidate search output. Failure retains no new review edge or authority and does not rewrite source bytes.

## End-to-end schedule R099-N06-3

[Implementation schedule N06](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n06) · [Step 1](../../../../crates/samueldb-model/src/media/selector.contract.md#end-to-end-schedule-r099-n06-1) · [Step 2](../../../../crates/samueldb-model/src/media/extraction_result.contract.md#end-to-end-schedule-r099-n06-2). Documentary acceptance only; not executed.

N06 role 3/3 · Accept exact d7/k selector [1,3) only through scoped review generation comparison. Race authorized withdrawal of that edge against response release, and if withdrawal wins before admission discard full pending snippet/search result. A stale acceptance cannot undo withdrawal or apply approval to k2. Retain authorized historical audit evidence separately from current visibility.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For qualified EXTRACT1 R099-N06 record result d7, exact representation k and scoped selector [1,3) alongside authoritative generation and release decision order. Inject authorized Withdraw before output admission: capture zero admitted snippets/results and disposal of complete private buffer; if admission precedes Withdraw do not claim already admitted bytes were retracted. Stale review applying to k2 or denying only a late child after prefix release blocks the current publication gate.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require immutable qualified result, exact representation/selector set, current source/review rights and prior authoritative review generation. Validate effect and scope before delivering one scoped review proposal under owner CAS; changing acceptance never rewrites original/extracted bytes. Missing or stale review/source evidence blocks release qualification; no cross-revision offset merging, independent EXTRACT1 release by inference or cached approval after withdrawal.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Correct appends a distinct lineage-linked representation under authorized review, whereas Withdraw fences exact accepted selector visibility and does not undo already admitted bytes or erase retained evidence. Stale compare-and-set rejects without replacing approved scope, and a withdrawal winning the response gate drops full pending output. Retry with refreshed authorized basis or resolve original receipt where uncertain; do not reinterpret old offsets or fabricate physical erasure.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/161-extract1-review-corrections-and-retention.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Scope review decision to exact representation and reviewed selector set, not to text equality or full document release. Correction creates new immutable result/selector edges and leaves old offsets historical under permitted policy. When withdrawal wins before result release, drop the complete pending current view under response fence; preserve separately warranted hold evidence without implying retrieval of already admitted bytes or physical erasure.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later EXTRACT1 review candidate: immutable result identity, exact selectors, review/policy authority and withdrawal/publication fence are prerequisites, not implied by MEDIA1 bytes or a verified worker digest. Keep review and current derivative release gated; preserve eligible unreviewed record only according to rights. Exit requires authorized distinct representation/withdrawal race evidence in [ extract1 review corrections and retention](../../../../docs/implementation/161-extract1-review-corrections-and-retention.md); no automatic correction or visibility promotion.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model prepares authorized scoped selector review proposals over exact source/representation and prior generation proof passed from current governance/decision owner. Existing type/schema/catalog/core/error edges suffice; avoid new direct governance/CDC/transaction dependency for making a parallel review state decision. Missing review authorization or stale compare-and-set leaves active review unchanged, and unswept data conveys no visibility after withdrawal.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-EXTRACT-REVIEW-CAS: qualified exact result d8 on representation R, selectors [1,2) and [5,7) accepted at generation g. Withdraw only [5,7) so [1,2) remains eligible; independent edge-set oracle forbids changing original OCR representation. Race stale correction under g or scope revocation before response admission; discard full private output and keep governed history, with no claim to erase already admitted bytes or retarget approval.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-014 · MediaReviewReference](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-014)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | L7: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R129 | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L55: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R110 | Review section |
| Data model | L49: literal candidate | Review context |
| Interfaces | L17: Derived export custody and destination proof (R078) | Review section |
| Behaviour | L8: literal candidate | Review context |
| Integration | L21: Implementation handoff R086 | Review section |
| Concurrency | L67: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | L57: Failure decisions R112 | Review section |
| Recovery | L57: Failure decisions R112 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L69: Release qualification relevance R122 | Review section |
| Observability | L45: Implementation sign-off evidence R104 | Review section |
| Testing | L10: Required acceptance | Review section |
| Acceptance criteria | L10: Required acceptance | Review section |
| Traceability | L13: Current-source derivative publication (R068) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-767CFB09A411E270A914-6FF1BE9AF5 | 45 | evidence_group |
| TEST-767CFB09A411E270A914-F9947EFA6D | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R086; L26: ApplySelectorReview takes authorized actor scope, exact result generation and normalized reviewed selector set, then checks intended accepted/withdrawn edge against existing ownership before yielding an append-only proposal. Delegate reviewed pointer and dependent fencing to the transaction owner; residual overlap requiring unsupported splitting refuses. Fixture withdrawing [0,2) invalidates its descendants but preserves disjoint accepted [4,6), including when both belong to the same result. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R129; L80: Model prepares authorized scoped selector review proposals over exact source/representation and prior generation proof passed from current governance/decision owner. Existing type/schema/catalog/core/error edges suffice; avoid new direct governance/CDC/transaction dependency for making a parallel review state decision. Missing review authorization or stale compare-and-set leaves active review unchanged, and unswept data conveys no visibility after withdrawal.; existing IDs TEST-767CFB09A411E270A914-F9947EFA6D | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R112; L62: Correct appends a distinct lineage-linked representation under authorized review, whereas Withdraw fences exact accepted selector visibility and does not undo already admitted bytes or erase retained evidence. Stale compare-and-set rejects without replacing approved scope, and a withdrawal winning the response gate drops full pending output. Retry with refreshed authorized basis or resolve original receipt where uncertain; do not reinterpret old offsets or fabricate physical erasure. | Review applicability and completeness |
| Acceptance evidence | L82–87, Implementation evidence packet R132; L86: V132-EXTRACT-REVIEW-CAS: qualified exact result d8 on representation R, selectors [1,2) and [5,7) accepted at generation g. Withdraw only [5,7) so [1,2) remains eligible; independent edge-set oracle forbids changing original OCR representation. Race stale correction under g or scope revocation before response admission; discard full private output and keep governed history, with no claim to erase already admitted bytes or retarget approval.; existing IDs TEST-767CFB09A411E270A914-F9947EFA6D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Immutable result identity, scoped review/correction intent and authority → review proposal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [161-extract1-review-corrections-and-retention.md](../../../../docs/implementation/161-extract1-review-corrections-and-retention.md) · [301-p094-multimodal-review.md](../../../../docs/implementation/301-p094-multimodal-review.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [extraction_result.contract.md](extraction_result.contract.md).

### Normative behaviour and paired acceptance

**REQ-767CFB09A411E270A914-R153-01.** MUST bind review to exact result/selector identity

**TEST-767CFB09A411E270A914-R153-01 (NotRun; verifies REQ-767CFB09A411E270A914-R153-01).** Review OCR r3 on selector S1 cannot retarget corrected r4 or S2 despite equal text. (NotRun).

**REQ-767CFB09A411E270A914-R153-02.** MUST respect current review overlap/withdrawal and policy evidence

**TEST-767CFB09A411E270A914-R153-02 (NotRun; verifies REQ-767CFB09A411E270A914-R153-02).** Reviewer withdraws approval before publication; stale approval cannot qualify current derivative or grant access. (NotRun).

### Applicability and remaining decisions

Later EXTRACT1 review. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish immutable result identity, scoped review/correction intent and authority under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [154-multimodal-ingestion-and-range-integrity.md](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [159-media-extract1-job-and-admission.md](../../../../docs/implementation/159-media-extract1-job-and-admission.md) · [410-r068-current-media-derivative-generations.md](../../../../docs/implementation/410-r068-current-media-derivative-generations.md).

**REQ-767CFB09A411E270A914-R165-01.** Media review MUST require current review-slot generation and current scoped rights for release; superseding a review preserves prior correction history and never approves overlapping stale or unreviewed extraction by omission.

**TEST-767CFB09A411E270A914-R165-01 (NotRun; verifies REQ-767CFB09A411E270A914-R165-01).** NotRun: A pending review of output A is superseded by correction B before approval CAS; A receives no public approval and B remains governed by its own decision.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A correction or review must cite the exact prior result and source revision; review of an older result cannot become review of a new extraction with identical text. Resolve overlaps through declared review authority. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [301-p094-multimodal-review.md](../../../../docs/implementation/301-p094-multimodal-review.md) · [161-extract1-review-corrections-and-retention.md](../../../../docs/implementation/161-extract1-review-corrections-and-retention.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

**REQ-767CFB09A411E270A914-R193-01.** A correction or review must cite the exact prior result and source revision; review of an older result cannot become review of a new extraction with identical text; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-767CFB09A411E270A914-R193-01 (NotRun; verifies REQ-767CFB09A411E270A914-R193-01).** Two derived results share text but differ in source revision; prior approval does not advance the second review status.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Review role and effective overlap/correction semantics.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-MEDIA-LINEAGE1-fixture: Validate inert supplied review transition candidate against exact prior decision/source/selector and supplied generation basis, without authority to accept/retract or change visible pointer.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [160-extract1-result-envelope-and-coordinates.md](../../../../docs/implementation/160-extract1-result-envelope-and-coordinates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [asset.contract.md](asset.contract.md) · [revision.contract.md](revision.contract.md) · [selector.contract.md](selector.contract.md) · [mod.contract.md](mod.contract.md) · [derivation.contract.md](derivation.contract.md) · [extraction_result.contract.md](extraction_result.contract.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [301-p094-multimodal-review.md](../../../../docs/implementation/301-p094-multimodal-review.md).

**REQ-767CFB09A411E270A914-R196-01.** This media/review role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-767CFB09A411E270A914-R196-01 (NotRun; verifies REQ-767CFB09A411E270A914-R196-01).** Proposed R1→Accepted candidate valid, R2 retarget invalid; Accepted R1→Retracted valid proposal but no accepted-view state changes. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA-LINEAGE1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Propose one private cfg(test) child attachment of tests/integration/multimodal_qualification.rs (relative ../../../../tests/integration/multimodal_qualification.rs) to crates/samueldb-model/src/media/review.rs only under exact named model-media-lineage1-fixture unit selector. Same Rev196 owner proposal MODEL-MEDIA-LINEAGE1-fixture and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [multimodal_qualification.contract.md](../../../../tests/integration/multimodal_qualification.contract.md).

**REQ-767CFB09A411E270A914-R196-02.** crates/samueldb-model/src/media/review.contract.md MUST select only exact private tests/integration/multimodal_qualification.rs source under model-media-lineage1-fixture and never export it.

**TEST-767CFB09A411E270A914-R196-02 (NotRun; verifies REQ-767CFB09A411E270A914-R196-02).** NotRun: validate model-media-lineage1-fixture ordinary versus unit source graph; duplicate separate tests/integration/multimodal_qualification.rs target or ordinary include fails.

**Design handoff disposition:** Joint owner scope and private test attachment proposal.

**Remaining gate:** Actual source and test graph NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/media/review.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-MEDIA-LINEAGE1-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-767CFB09A411E270A914-R197-01.** Preserve exact approved role crates/samueldb-model/src/media/review.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-767CFB09A411E270A914-R197-01 (NotRun; verifies REQ-767CFB09A411E270A914-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/media/review.contract.md membership and scope MODEL-MEDIA-LINEAGE1-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-767CFB09A411E270A914-R235-01.** Exact prior decision/source/derived/generation and allowed proposed transition, no CAS. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-767CFB09A411E270A914-R235-01 (NotRun in documentary register; separate local evidence).** Actual Proposed→Accepted and Accepted→Retracted candidates; retarget refused. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/multimodal_qualification.rs only as private cfg(test) child under model-media-lineage1-fixture + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
