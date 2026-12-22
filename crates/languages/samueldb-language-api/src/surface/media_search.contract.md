---
document_id: "SDB-DOC-301629D47E6324C398F0"
title: "Contract: crates/languages/samueldb-language-api/src/surface/media_search.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/media_search.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/media_search.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/media_search.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-301629D47E6324C398F0-R153-01","REQ-301629D47E6324C398F0-R153-02"]
test_ids: ["TEST-301629D47E6324C398F0-6FF1BE9AF5","TEST-301629D47E6324C398F0-108F977BCC","TEST-301629D47E6324C398F0-R153-01","TEST-301629D47E6324C398F0-R153-02"]
referenced_requirement_ids: ["P093"]
prior_document_sha256: "7021c9f60e83e7213396f5ce7959cb7c5bdb9e176febdf0fd897e96cb0247bd1"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c2b0a152ee29b4df0807af4a01ff21ff2a550724d44ea11c761f1df67178a143"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-301629D47E6324C398F0-108F977BCC"],"verification":["TEST-301629D47E6324C398F0-108F977BCC"]}}
paired_requirement_tests: [{"requirement":"REQ-301629D47E6324C398F0-R153-01","test":"TEST-301629D47E6324C398F0-R153-01","status":"NotRun"},{"requirement":"REQ-301629D47E6324C398F0-R153-02","test":"TEST-301629D47E6324C398F0-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-language-api/src/surface/media_search.rs

**Revision 045 P093:** [Candidate refinement](../../../../../docs/implementation/300-p093-approximate-crossmodal-retrieval.md). Existing authority remains controlling.

**Proposed Safe Rust source, not implemented.** Owner: language-api. [Profile](../../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md) · [Response fence](../../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry one exact scoped collection, explicit rank lanes and typed parameters without capability or authority forgery.

## Required acceptance
Q07/Q12: type and admission failures never downgrade a lane.

## Current-source derivative publication (R068)

Negotiate MEDIA-CURRENT1 explicitly; do not interpret existing historical selectors as current. Distinguish readiness from integrity and an empty exact match result. No counts, hidden slot details or implicit approximation when required work is Pending.

## Typed frontend request boundaries (R081)

Bind every requested rank lane to a distinct declared source slot, metric and model reference where applicable; preserve lane identity through normalization. A repeated lane identifier or type-incompatible parameter refuses before search state is acquired. Never renormalize away an unavailable mandatory lane or declare the remaining subset exact.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredMediaSearchSyntax and explicit metric/quality/target references; output inert exact search descriptor with ordered projections. Preserve current-vs-history role and query representation; validate parameter slot roles before shared binding, not inference. Fixture: requested explicit exact result cannot silently become ANN when provider capability is absent.

## Paired interface R092 · Q04

[Integration rule Q04](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q04) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md).

Q04 consumer of SDL parser/media_search. Preserve declared lineage role, supported modality slots and exact ranking requirement through inert delivery; do not normalize distinct original and extracted representations into one role. Fixture: an exact typed query remains exact and still needs independent source cover; unknown fusion mode refuses before provider access.

## Implementation acceptance R097-LANGUAGE-07

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Forward an SDL-MEDIAQ1 request with distinct text and vector slots, TOP 0 and the REVISIONS result role; assert both rank role dependencies survive and are sent for binding despite zero count. Repeat the VECTOR lane in an otherwise equal candidate: assert no normalized subset and zero search-provider calls.

## End-to-end schedule R100-Q06-2

[Implementation schedule Q06](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q06) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#end-to-end-schedule-r100-q06-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/media_search.contract.md#end-to-end-schedule-r100-q06-3). Documentary acceptance only; not executed.

Q06 role 2. Carry inert exact request and current-source lineage requirements, explicit modality roles and deterministic rank output to binder. A registered modality source in the syntax grants no account access or embedding inference; wrong role/edition refuses without falling back to another mode. Evidence preserves syntax provenance, no candidate list.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Compare with an independent requested-lane table for Q06 that records current-source lineage, exact mode and result roles without carrying a candidate list. The media-search surface owner must retain the positive inert lineage witness and rejected mismatched role/edition plus provider/inference counters. An omitted required lane, fallback mode, extracted candidate or model call blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Agree a registered exact SDL-MEDIAQ1 surface shape with the parser and media-query binder first. Accept completed requested lanes and explicit current-source lineage references, then hand off the same ordered lane roles and result intent without candidates. The binder owns permission and source/space qualification. Wrong edition, duplicate or unsupported lane stops rather than deleting the failing lane.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An exact registered set of lanes with current-source lineage may proceed to independent binding; duplicate or unsupported lane, wrong edition, or wrong space proof never collapses to a successful subset. A qualified empty revision list remains distinct from refusal. Retire inert attempt state without exposing candidates or querying an inference service; submit a newly qualified complete query rather than silently removing a lane.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/166-mediaq1-policy-publication-and-compatibility.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep requested rank role distinct from asset/revision projection and preserve the exact lane set into binding. A requested mixed-lane search cannot be downgraded to one lane by dropping missing review or rank-use evidence, even if those rows are not in provisional TOP. Current authority and complete result fencing belong to binding/release, not the inert surface.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-MEDIAQ1 requires a separately qualified exact collection/provider, registered lanes, original/derived lineage visibility and exact rank-use authority. G1-V does not imply multimodal indexing or inference. Missing declared lane, incomplete cover or failed current-response fence blocks exact release; disable the profile rather than silently using a lane subset or enabling approximate P093.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Represent requested lanes, lineage roles and exact result intent as neutral references; do not link media, ANN/index or model-execution owners into the API to generate embeddings, check cover or search. The qualified query/provider and security owners independently prove source visibility and rank/disclosure. Missing exact lane proof stops the request, not a generic text-only fallback.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-MEDIAQ1 keep explicit text and vector lanes in SEARCH MEDIA archive TEXT MATCH $terms VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS. Compare valid exact binding with otherwise equal vector from an unrelated embedding space; empty cap does not waive space/rank-use qualification. Retain requested lane pair and independent scope/parameter dispositions; no model call, emitted scores or silent text-only path.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L55: literal candidate | Review context |
| Ownership | L7: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R126 | Review section |
| Requirements | L15: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/media_search.rs | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | L21: Implementation handoff R088 | Review section |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L43: literal candidate | Review context |
| Resource safety | L59: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L57: Failure decisions R113 | Review section |
| Recovery | L57: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-301629D47E6324C398F0-6FF1BE9AF5 | 45 | evidence_group |
| TEST-301629D47E6324C398F0-108F977BCC | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R088; L26: Input RegisteredMediaSearchSyntax and explicit metric/quality/target references; output inert exact search descriptor with ordered projections. Preserve current-vs-history role and query representation; validate parameter slot roles before shared binding, not inference. Fixture: requested explicit exact result cannot silently become ANN when provider capability is absent. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R126; L80: Represent requested lanes, lineage roles and exact result intent as neutral references; do not link media, ANN/index or model-execution owners into the API to generate embeddings, check cover or search. The qualified query/provider and security owners independently prove source visibility and rank/disclosure. Missing exact lane proof stops the request, not a generic text-only fallback.; existing IDs TEST-301629D47E6324C398F0-108F977BCC | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R113; L62: An exact registered set of lanes with current-source lineage may proceed to independent binding; duplicate or unsupported lane, wrong edition, or wrong space proof never collapses to a successful subset. A qualified empty revision list remains distinct from refusal. Retire inert attempt state without exposing candidates or querying an inference service; submit a newly qualified complete query rather than silently removing a lane. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R131; L86: Under SDL-MEDIAQ1 keep explicit text and vector lanes in SEARCH MEDIA archive TEXT MATCH $terms VECTOR NEAREST TO $q TOP 0 RETURN REVISIONS. Compare valid exact binding with otherwise equal vector from an unrelated embedding space; empty cap does not waive space/rank-use qualification. Retain requested lane pair and independent scope/parameter dispositions; no model call, emitted scores or silent text-only path.; existing IDs TEST-301629D47E6324C398F0-108F977BCC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Collection and ordered rank-lane shape; no model execution or lookups.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [300-p093-approximate-crossmodal-retrieval.md](../../../../../docs/implementation/300-p093-approximate-crossmodal-retrieval.md) · [164-sdl-mediaq1-exact-cross-modal-search.md](../../../../../docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md).

### Normative behaviour and paired acceptance

**REQ-301629D47E6324C398F0-R153-01.** MUST retain lane identity and exact selected metric or model role without renormalizing duplicate or incompatible lanes

**TEST-301629D47E6324C398F0-R153-01 (NotRun; verifies REQ-301629D47E6324C398F0-R153-01).** NotRun: construct two lane records with duplicate identifier and different metrics, verify failure rather than latest-wins

**REQ-301629D47E6324C398F0-R153-02.** MUST preserve exact/current/approximate profile selection and reject unqualified mode without weak replacement

**TEST-301629D47E6324C398F0-R153-02 (NotRun; verifies REQ-301629D47E6324C398F0-R153-02).** NotRun: request exact cross-modal shape with an unavailable capability and assert no approximate query emitted

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
