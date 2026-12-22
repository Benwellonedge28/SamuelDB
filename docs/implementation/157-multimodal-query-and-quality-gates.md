---
document_id: "SDB-DOC-E41395D44B3C7C918460"
title: "Multimodal retrieval and qualification boundaries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/157-multimodal-query-and-quality-gates"
contract_level: 3
design_path: "docs/implementation/157-multimodal-query-and-quality-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "d8484704d6043c64895fb57bc10cd7430a3816a612b0a8c80874f643b10f433d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c34ccda6ffa62d1671e9674454ef0931e31bd77e7a158ef6977a66cca214c938"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Multimodal retrieval and qualification boundaries

**Revision 036:** [MEDIAQ1](164-sdl-mediaq1-exact-cross-modal-search.md) specifies authorized exact mixed retrieval. Approximate search, external processors and deployed provider qualification remain open.

[EXTRACT1](159-media-extract1-job-and-admission.md) now specifies optional OCR/transcription and review inputs; authorized mixed ranking is not yet specified at that depth.

**Roadmap, design only.** Build mixed retrieval from each qualified model/operator rather than making multimodal mean “send everything to a model.” Every path lowers through [shared UIR](107-sdl-universal-ir-and-authority.md), retains approved scope/revision, and reports what it could actually prove. Start with synthetic assets and no external processor dependency.

| Lane | Representative behavior | Required evidence before enabling |
|---|---|---|
| Original metadata/bytes | Query typed media and exact original ranges, link to permitted records | Verified revision, completeness, scope, byte proof, known output modality. No proof from extension or MIME claim alone. |
| Derived text | OCR text, PDF page text, transcript spans, image descriptions as explicit derived data | Source revision and selector validation, named producer/version, quality/review status, no hidden inference on source reads. OCR is not transcription proof; unsupported language/layout or unreadable span remains unknown. |
| Audio/video and sensor | Select track/time slices, waveform/transcript intervals, timestamps cross-referenced with exact sensor observations | Versioned timescale, anchored mapping and exact/nonexact status; distinguish device, valid and recorded clocks. Playback and transcoding are separate providers. |
| Image/spatial | Match region annotations, compare known image geometry or approved georeferencing | Pin dimensions/orientation/frame source; [exact spatial profile](145-sdl-sp1-spatial-query-profile.md) only where its typed planar semantics apply. Do not infer latitude from pixel positions. |
| Semantic/vector | Compare approved same-space typed embeddings for images/text/audio when descriptor intentionally supports that comparison | Embedding space, model/version and score/coverage type registered. Exact ranking proves vector order only; it does not prove captions/meaning or let one model compare unrelated modalities by dimension. |
| Hybrid or graph | Join authorized object/media references; optionally combine separately qualified typed filters, text matches, numeric/timing and vector scores | Both modalities’ scopes at coherent snapshots, declared ranking/fusion, stable ties and explicit approximation. Keep graph connectivity and search caches non-authoritative. |

A pushdown or derived index must bind exact source revisions, current authorization and named descriptor/epoch. Stale extraction is an available artifact of the original revision, not query truth for the new revision. A failed processor, absent transcript, explicit null, processing not requested, missing coverage and inaccessible output are different states. Preserve these distinctions when authorized; do not show hidden aggregate counts or model-score clues across denied assets. For annotation text/search or embedding, guard source and derived visibility at both candidate generation and final fetch. Query reproducibility records scoped input identities, transformations and approved versions, not raw restricted payload by default.

## Qualification order

1. Validate opaque asset creation/reads, failure and custody semantics with synthetic fixture. Qualify protected at-rest/transit, large-object storage, backup and restore before real customer material.
2. Validate selectors and manually registered typed annotations; verify revocation and exact revision pinning. Validate an isolated decoder/processor with format bounds, resource limits and independent expected outputs case-by-case.
3. Qualify text search over vetted authorized outputs; separately qualify exact or approximate vector/hybrid profiles under same-source policy. Publish accuracy/coverage on stated data and uncertainty. Never label model-generated output “confirmed” because it has a signature, a score or fully verified provenance.
4. Add cross-media temporal/spatial alignment, durable streaming and interchange only under explicit type and coordinate mapping. Restore verifies original bytes and permitted descendants with no new extraction side effects, while current rights remain in force. Binary archive, codecs, indexes, vectors and generated annotations have distinct release evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L24: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | L24: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L18: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | L22: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L23: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L23: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L25: literal candidate | Review context |
| Testing | L22: literal candidate | Review context |
| Acceptance criteria | L22: literal candidate | Review context |
| Traceability | L18: literal candidate | Review context |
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
