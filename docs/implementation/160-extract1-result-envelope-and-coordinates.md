---
document_id: "SDB-DOC-E22625927DBA5AAD2255"
title: "EXTRACT1: bound result envelope and exact coordinates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/160-extract1-result-envelope-and-coordinates"
contract_level: 3
design_path: "docs/implementation/160-extract1-result-envelope-and-coordinates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E22625927DBA5AAD2255-R196-01"]
test_ids: ["TEST-E22625927DBA5AAD2255-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "4f730880d0dfca1e83327e6d1198356bb676982918a236c42df0ed1e0cb17e56"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d204171969205a196ba43bcec84dfcf2d9b46a62834aa7161a5179f356c75209"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E22625927DBA5AAD2255-R196-01","test":"TEST-E22625927DBA5AAD2255-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-MEDIA-LINEAGE1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# EXTRACT1: bound result envelope and exact coordinates

**Logical schema only.** Use existing canonical value primitives and negotiated record schema, not a new unaudited wire encoding. The registered schema ID/version and domain-separated output digest bind the full canonical typed payload; reject unknown mandatory fields, duplicate fields, noncanonical encodings, mismatched content or profile, and unknown versions before staging. Transport/authentication evidence is separately bound to the worker lease and verified by the registered execution boundary. A valid signature or attestation is not an accuracy verdict.

| Group | Required logical fields and validation |
|---|---|
| Identity | schema ID/version, job ID, attempt generation, processor profile ID/version, build/model/config refs, extraction kind; compare all to running attempt evidence. |
| Source | scope-bound AssetID and exact RevisionID, original digest, verified input selector and coordinate evidence, exact input representation digest; match immutable job manifest. |
| Coordinates | Ordered page/frame descriptors with ID, dimensions, orientation/rasterization provenance; or track ID, timebase and selected tick bounds. Existing registered source mapping must prove any derivation; do not infer from MIME or container label. |
| Text | One immutable valid UTF-8 text representation, normalization profile `literal-utf8-v1` with no automatic normalization or case folding; exact Unicode scalar length; digest and schema ID. |
| Segments | Sequence ordinal, interval in text representation and one bounded source selector, optional declared confidence, optionally explicit language observation. Order canonical by ordinal; do not infer spatial order, speaker identity or overlap semantics. |
| Coverage | Requested source domain, per-region status `Observed` or explicit `Unreadable`/`Unsupported`, and register of gap selectors. No unaccounted gaps presented as complete. Lens of coverage is the requested domain, not the entire asset. |
| Custody | output classification candidate, release marker (starts machine-unreviewed), retention binding; server assigns authoritative policy fields rather than trusting worker proposals. |

Validate bounds after canonical parsing under budget. Text ranges are nonempty half-open offsets indexed by Unicode scalar, checked against the exact immutable representation. For OCR, anchor boxes to one page raster with no implicit rotation/rescale; page order comes from the request, and regions use integer half-open pixel edges. Boxes may overlap; do not sort text by box coordinate. A raster-to-source relationship need not be a geometry transform, but it must bind source revision, page identity, dimensions and renderer/config digest. An unsupported transform cannot produce a selector on the original byte stream. Mixed page status or ambiguous coordinates cannot be silently repaired.

For transcripts bind one track, positive exact ticks per second and requested `[lo,hi)`. Every cue's interval has positive extent, lies inside the selection and uses the registered timebase. Cue start times are nondecreasing by ordinal; overlap permitted for independently represented speech. Do not round or auto-convert incompatible timebases; exact conversion requires integer results at both endpoints, checked arithmetic, and a registered mapping. For a text-track adapter, the [W3C WebVTT specification](https://www.w3.org/TR/2026/CRD-webvtt1-20260520/) is an interoperability reference for cue offsets, not an EXTRACT1 parser or conformance claim. HTML/markup is not executed as extracted text. [W3C Web Annotation](https://www.w3.org/TR/annotation-model/) provides analogous position selectors; only export when source identity, normalization and coordinate system agree.

Coverage describes what a provider processed, never absence of subject matter. Require explicit interval partition for a requested audio window and explicit status per selected page for OCR. Additional per-page gap regions may refine status, but unresolved regions prohibit a complete-coverage claim. OCR/transcript results can have zero segments with a validated coverage declaration. Absence of detections is not positive proof of empty content. Optional confidence is a canonical exact rational in [0,1] tied to a provider-defined calibration descriptor; omit when unknown; not comparable across profiles, and no automatic acceptance threshold. A replay must match the staged payload digest, not assume deterministic ML. Competing outputs for a single attempt do not replace an accepted candidate.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L15: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L19: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L15: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L3: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L19: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

MODEL-MEDIA-LINEAGE1-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Positive bounded validation of complete supplied synthetic derivation/extraction record descriptor, matching fixed asset+revision and supplied immutable text representation identity/version, scoped source selector and exact processor/config/attempt profile identity as inert fixture fields; no worker authentication/content digest validation, scheduling or publish. Narrow OCR single synthetic image/page: source raster dimensions positive exact integers, declared orientation/profile match; supplied text valid UTF-8 literal-utf8-v1, compute exact Unicode scalar count by checked iteration. Each segment has distinct consecutive ordinal (canonical zero or one base only if registered; for fixture choose explicitly declared one-based), nonempty text span [lo,hi) in exact scalar count, one half-open integer page region strictly positive extent inside same named page. Validate all bounds before conversion; boxes may overlap, keep ordinal order, no spatial sorting. Coverage one explicitly selected page status Observed/Unreadable/Unsupported; no inference of content absence or authenticity from zero segments; if page not Observed no candidate segment claims observed text for that page. Optional confidence typed exact Rational in closed [0,1] with explicit calibration descriptor; unknown absent, no auto acceptance. Keep supplied digest as opaque metadata, no verification claim; machine-unreviewed marker only, never published/reviewed. Return immutable validated logical record fixture or typed refusal. Derivation output references original immutable source, not newer revision. Review helper separate inert transition sequence: supplied exact prior review identity+source+selector+generation and candidate proposed state, validate source/identity and known transition shape only; no CAS/publication/fence, authority or confidence inference. For first positive fixture Proposed→Accepted or Proposed→Rejected candidate; Accepted→Retracted candidate only if same source/decision basis; no rewrite or approval effect.

Select separate default-off model-media-lineage1-fixture native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only media/asset.rs, media/revision.rs, media/selector.rs, media/mod.rs, media/derivation.rs, media/extraction_result.rs, media/review.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [asset.contract.md](../../crates/samueldb-model/src/media/asset.contract.md) · [revision.contract.md](../../crates/samueldb-model/src/media/revision.contract.md) · [selector.contract.md](../../crates/samueldb-model/src/media/selector.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/media/mod.contract.md) · [derivation.contract.md](../../crates/samueldb-model/src/media/derivation.contract.md) · [extraction_result.contract.md](../../crates/samueldb-model/src/media/extraction_result.contract.md) · [review.contract.md](../../crates/samueldb-model/src/media/review.contract.md) · [155-multimodal-selectors-and-derived-lineage.md](155-multimodal-selectors-and-derived-lineage.md) · [301-p094-multimodal-review.md](301-p094-multimodal-review.md).

**REQ-E22625927DBA5AAD2255-R196-01.** The selected MODEL-MEDIA-LINEAGE1-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-E22625927DBA5AAD2255-R196-01 (NotRun; verifies REQ-E22625927DBA5AAD2255-R196-01).** Synthetic page P size10×10, text "éa" has 2 Unicode scalars (3 UTF-8 bytes), segment ordinal1 text [0,1), box [1,3)×[2,4) valid. Span [0,3) invalid; mismatched revision refuses, absent confidence retained. Review Accepted candidate of R1 cannot retarget R2; retract candidate references prior R1 decision only. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA-LINEAGE1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
