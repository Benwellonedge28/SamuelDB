---
document_id: "SDB-DOC-C87D980E44B5D1AB30B0"
title: "Typed media selectors, extraction and derived lineage"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/155-multimodal-selectors-and-derived-lineage"
contract_level: 3
design_path: "docs/implementation/155-multimodal-selectors-and-derived-lineage.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "b097c4030eb815e54847c42950f1449d5d62db6a1f943e4e4dadd9b24647e77e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "77e2024b169fc74313e1a114af0b57cff8e9e389d8dd0ffd103dacfdf9a71ed8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Typed media selectors, extraction and derived lineage

The narrower [EXTRACT1 profile](159-media-extract1-job-and-admission.md) now controls local OCR/transcription job and result specifics; this document still governs shared lineage and selectors.

**Design only.** An annotation is a typed statement targeting immutable source revision identity, optionally by an exact selector. Externally generated content is untrusted data; an output string cannot make a grant, launch a worker, alter policy or produce a canonically posted fact just by being extracted or labelled. Retraction or correction appends provenance rather than altering original bytes or old selector meaning.

| Selector | Exact anchoring convention | Refusal |
|---|---|---|
| Original bytes | [start,end) in the exact original byte stream of one RevisionID | Overrun, ambiguous target or unsupported representation |
| Text span | Half-open Unicode scalar offsets in a named **immutable text representation** and exact normalization/profile version; not UTF-8 bytes, UTF-16 units or grapheme positions | No auto mapping across new OCR results, text edits or normalization; refuse unsupported coordinate system |
| Image/page region | Named page or image representation, stable orientation/frame/profile provenance; half-open pixel edges [x0,x1)×[y0,y1), exact integer bounds in that representation | No implicit rotation/crop/rescale or bounds clamping |
| Timed segment | Named audio/video track and versioned exact discrete ticks with declared scale; half-open start/end in that track, not wall time or encoded byte address | Refuse unsupported timescale/track or mapping between renditions |
| Structured observation | Typed measurement/schema, unit and exact semantic axis (sample, coordinate or tensor view) with source revision | Refuse inferred CRS/time/unit or implicit exactness conversion |

Selectors validate exact target type/size and coordinate context before publication. Empty selector is allowed only where registered (e.g. an exact zero-width byte/text reference); regions and timed segments must have positive extent in the initial descriptor. Metadata sizes are separately authorized; even returning selector bounds can reveal sensitive dimensions or speech duration. [W3C Web Annotation selectors](https://www.w3.org/TR/annotation-model/) are reference semantics, not conformance; conversion requires agreement on text normalization, encoding, version and source identity. No text/region follows an edit by guess.

## Optional extraction flow and provenance

1. An authorized host/policy schedules registered processor type against fixed source ID and content evidence (OCR for document/image; transcript for audio/video; caption/object labels; thumbnails/waveforms; optional embedding). Processor/version and config digest are registered; diverse model and runtime providers have separate qualifications. Core makes no invisible hosted calls. External work needs the approved egress/custody boundary, no ambient file access/network or ad hoc shell workflow.
2. Give the isolated processor only authorized bytes/segments and bounded execution. Reject unqualified parser/decoder dependencies or sandbox profiles rather than using an unsafe native shim in core. Do not act on embedded hyperlinks, models, macros or prompt-shaped content. Optional outputs are staged, typed, independently validated and classified; resource/quarantine/uncertainty does not become successful annotations.
3. Persist derivation record with exact input AssetID+RevisionID (all inputs when multimodal), representation digest, selector/coordinate descriptors, processor identity+version, config and model digest/reference, output/version, uncertainty/status, coverage and policy epoch. Timestamp/actor are provenance, not proof of truth. Confidence and transcript text do not establish correctness; define when review occurred and preserve it without conflating with machine-derived output.
4. Attach outputs through a single authorized transaction. A result computed after original revision changes may be attached only to the originally verified revision if still authorized, never silently applied to the replacement. Derived access is independently checked **and** shares the current source eligibility floor; lack of access to a source blocks revealing its annotation, thumbnail, count, embedding or snippets unless a separately approved derived-release policy explicitly governs that output. Propagate revocation and retention to references/search indexes under verified scope; do not claim erasure of outside copies.

Never infer a spoken/rendered interpretation from raw bytes if no qualified processor ran. No mandatory recognition, face identification or automatic posting workflow is implied. Existing lineage, media and search qualification remains separate from human review of the content itself.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | L22: literal candidate | Review context |
| Dependencies | L20: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L15: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L20: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L20: literal candidate | Review context |
| Security | L15: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L5: literal candidate | Review context |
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
