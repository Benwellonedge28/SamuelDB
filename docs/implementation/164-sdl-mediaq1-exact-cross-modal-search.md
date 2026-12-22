---
document_id: "SDB-DOC-AD34A082B55BB728E2B7"
title: "SDL-MEDIAQ1: scoped cross-modal search"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/164-sdl-mediaq1-exact-cross-modal-search"
contract_level: 3
design_path: "docs/implementation/164-sdl-mediaq1-exact-cross-modal-search.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F83","F84"]
prior_document_sha256: "fd2eb8655d1994a04dcbf38881b621e797fef4957bbaa059f3d3bf1c05902538"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fd11f22a13ad2ff3065d7a00ef9c47b68c42c657794524db0a3702a301de8290"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-MEDIAQ1: scoped cross-modal search

**Proposed exact, local, read-only F84/F83 profile.** Search across document, image, audio or video revisions in a registered media collection. A text lane searches already published OCR, transcript or curator text; a vector lane compares separately supplied typed embeddings in a registered shared space. Either can be used separately. No model calls, automatic captions or decoders, cross-tenant candidate sets, historical implicit latest, joins, generated summaries, approximate ranking or remote queries. A collection may contain heterogeneous media even when only the text lane is enabled.

## Syntax and bind

```text
search = SEARCH MEDIA ident [TEXT MATCH param] [VECTOR NEAREST TO param]
         TOP unsigned RETURN REVISIONS [";"] EOF
```

At least one lane is mandatory. Use SDL-0 tokens, typed named parameters and versioned capability negotiation. The text parameter is a typed finite list of nonempty valid Unicode scalar sequences, admitted under byte, scalar and term budget. Repeated identical terms reject rather than gaining weight. Comparison is literal scalar sequence matching, case-sensitive, without tokenization, normalization or language inference. The vector parameter is a fully typed SDL-V1 vector bound to exactly one named embedding-space descriptor; same dimensions alone are insufficient. The vector descriptor declares valid query and asset modalities and exact component/metric/axis semantics. An undeclared modality or space, even of equal dimension, cannot influence results. No implicit conversion or command in a parameter. Unknown typed profile or lane rejects; no silent fallback. TOP 0 performs ordinary capability, parameter, policy and snapshot binding before returning an empty envelope.

A transactionally registered collection descriptor pins member relation, logical result keys, supported modality set, text slot/version and explicit review eligibility, vector slot and exact comparison space, allowed lane combinations, and current policy refs. MEMBER is an explicit immutable (asset, revision) pair; this query never chases a mutable latest pointer. Collection membership is unique per pair at a snapshot. Each member has at most one result representation per requested lane slot at a snapshot. A missing slot does not fall back to another version, a sibling revision or raw bytes. A corrupt duplicate slot is an error only when the relevant member and lane metadata are authorized. Membership and typed slot references publish through existing catalog and transaction ownership; uncommitted jobs and unreviewed results outside the selected review policy are not eligible.

Result is a bounded typed ordered list of authorized (AssetID, RevisionID) pairs. No raw match text, match count, modality label, rank explanation, score, annotation, embedding, asset properties or coverage data is returned. The result order itself is a disclosure: the caller needs explicit rank-use grants for the selected lanes even if no score is projected. Original media read remains a separate SDL-MEDIA1 operation. A matching text segment is not proof that an original image depicted, or an audio clip contained, the phrase.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: SDL-MEDIAQ1: scoped cross-modal search | Review section |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L12: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | L16: literal candidate | Review context |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L14: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
