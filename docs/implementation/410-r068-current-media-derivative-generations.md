---
document_id: "SDB-DOC-0FE4431C4A5F2FD8B1DC"
title: "Current-source OCR and embedding publication"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/410-r068-current-media-derivative-generations"
contract_level: 3
design_path: "docs/implementation/410-r068-current-media-derivative-generations.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "d24967c927df5f0129c478cafa3a43610c6ac8b88ef852fceba13bf5cbfa7e23"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "669d1f8e77f734bd2fcc0e50f94d0b11c9cda4fc5eb54afde24aa8cf9cc8d123"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Current-source OCR and embedding publication

**Revision 068 · design-only candidate.** MEDIA-CURRENT1 is a separately negotiated selector for exact current-source discovery in one qualified collection. Refines [immutable derivative lineage](155-multimodal-selectors-and-derived-lineage.md), [corrections](161-extract1-review-corrections-and-retention.md) and the [MEDIAQ1 release fence](166-mediaq1-policy-publication-and-compatibility.md). It does not change pinned historical access, model execution, rights or approximate retrieval. First profile allows a registered single-asset dependency chain: source → selected OCR/transcript representation → embedding. Multi-asset or opaque external dependency graphs need separate qualification.

## Manifest and replacement transitions

An authoritative immutable slot manifest binds tenant/collection/asset, source revision and digest, selector and exact coordinate context, selected representation ID/digest, applicable review projection generation, and for a vector lane the exact named model/config/space version, input representation digest and embedding digest. Scope, expected previous active pointer and policy generation are validated by the existing transaction coordinator. Confidence is not review authority. A vector computed directly from media must declare a different admitted input lane; it cannot stand in for a text-derived vector.

- **Source revision replaced:** compare the expected authoritative asset-head generation, require the new immutable revision to be fully verified, and advance the source pointer and current collection membership generation in the same commit as withdrawing the displaced current lane manifests. New generation's required slots start Pending unless already covered by verified complete compatible staged results.
- **OCR correction, review retraction or withdrawal:** on the same source revision, advance the governing review/representation generation and clear the affected downstream current slot bindings in the same decision. A byte-identical correction still needs current review lineage. A corrected text span uses its own immutable coordinate system. No embedding attached only by AssetID or by matching dimensions.
- **Worker result:** publish a new active manifest only by compare-and-set of exact current source revision, parent representation, review generation, expected slot and active descriptor, under current policy. Validate staged digests, qualified processor and coordinate metadata. A late worker can attach immutable history to its original parent only if the existing history profile and current rights allow it; it cannot fill a pending slot for another parent. Unknown commit resolves the original terminal identity and never admits a second manifest on a guess.
- **Hard deletion and retention:** removing current eligibility is immediate at the authority boundary and is not physical erasure. Apply separately qualified history visibility, holds and cleanup. Never use a stale index collector or background processor as the authority that withdraws a slot.

The first profile rejects any dependency edge that cannot be enumerated within the qualified single-asset manifest. Use a finite typed inventory of required lanes from the collection descriptor; charge stage/hash/index work. Make index additions and invalidation recoverable observations from the authoritative decision, not two independently successful commits. The observable proof for a lane is the live manifest, not a queued invalidation job.

## Exact selection, pending and release

Pin collection descriptor, data cut and current membership/review generation when reading; first apply source and lane visibility gates, then inspect slots. **Pending** means a required authorized artifact is not yet verifiably active. It is different from an explicit descriptor-defined absent optional lane; a missing expected Ready object is integrity failure. In the initial exact profile, a Pending required lane among eligible authorized assets prevents a complete result for that query: return a scoped readiness outcome without candidate counts, or wait only within an explicitly admitted deadline and start a fresh attempt at a fresh cut. No mixed-generation rows, no partial top-k advertised as exact, no fallback to historical derivatives. A hidden asset's Pending status does not itself block or reveal its existence to the caller. Explicitly requesting an independent lane need not await an unrelated derivative if the requested descriptor never needs it.

Index hits must join back to authoritative manifest identities and the relevant visibility floor before candidate membership, snippets or scoring. An index that lags replacement can miss a valid new candidate; require independently verified complete coverage for the pinned current lane or use a qualified exact authoritative scan; otherwise no ordinary success. Buffer full authorized result. At response admission compare the pinned **whole collection** membership generation, descriptor, relevant policy and review/withdrawal generation under the existing release guard. A changed generation fences the whole result even if only an unreturned candidate changed. This stricter release rule is confined to MEDIA-CURRENT1; existing pinned revision reads never follow a replacement during a range read. A caller wanting older immutable material must request history explicitly and pass current access, erasure and retention policy.

## Fault fixtures and ownership

- Source R1 OCR “10” → vector E1. Correct OCR to “100” on R1: text lane can serve the correction when qualified, but exact combined search must not accept E1 during the required vector gap. Completion of an old “10” worker must not fill the gap. After corrected E2 activates, lagging index must not omit it and still certify exact coverage.
- Replace R1 with R2; a stale result buffer must abort at release even when changed asset was outside its returned top-k. Authorized history can still name R1 but the new slot must never combine R2 and R1's representation or vector. Revoke the source while a candidate is staged; no current or history publication may bypass the resulting scope check.
- Crash after active-pointer commit but before index cleanup. Restart observes current manifests and suppresses old candidates; uncertain worker retry resolves original identity. An inaccessible asset with a Pending lane produces no readiness oracle.
- [Revision](../../crates/samueldb-model/src/media/revision.contract.md), [review](../../crates/samueldb-model/src/media/review.contract.md) and [derivation](../../crates/samueldb-model/src/media/derivation.contract.md) own identity and transitions. [Worker](../../crates/samueldb-ingestion/src/media_extract_job.contract.md), [search](../../crates/samueldb-query/src/execution/media_search.contract.md), [surface](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md) and [qualification tests](../../tests/integration/multimodal_qualification.contract.md) own the remaining seams.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L22: Fault fixtures and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L14: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | L10: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L26: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L22: Fault fixtures and ownership | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L1: Current-source OCR and embedding publication | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L23–30, Fault fixtures and ownership; L25: - Source R1 OCR “10” → vector E1. Correct OCR to “100” on R1: text lane can serve the correction when qualified, but exact combined search must not accept E1 during the required vector gap. Completion of an old “10” worker must not fill the gap. After corrected E2 activates, lagging index must not omit it and still certify exact coverage. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L23–30, Fault fixtures and ownership; L25: - Source R1 OCR “10” → vector E1. Correct OCR to “100” on R1: text lane can serve the correction when qualified, but exact combined search must not accept E1 during the required vector gap. Completion of an old “10” worker must not fill the gap. After corrected E2 activates, lagging index must not omit it and still certify exact coverage. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L23–30, Fault fixtures and ownership; L25: - Source R1 OCR “10” → vector E1. Correct OCR to “100” on R1: text lane can serve the correction when qualified, but exact combined search must not accept E1 during the required vector gap. Completion of an old “10” worker must not fill the gap. After corrected E2 activates, lagging index must not omit it and still certify exact coverage. | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
