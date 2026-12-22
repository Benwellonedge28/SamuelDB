---
document_id: "SDB-DOC-897777F539326336B6AD"
title: "Multimodal media model and authority"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/153-multimodal-model-and-authority"
contract_level: 3
design_path: "docs/implementation/153-multimodal-model-and-authority.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F84"]
prior_document_sha256: "1315b85d85b393958b4d5463b91b63dcc7e58963b254cfe39476064b1623ed50"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a8d213f999921cb50d64c179eb5ec50b44bd2e1fae339bff9c75c12d26079272"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Multimodal media model and authority

**Revision 034 design candidate · F84.** SamuelDB stores and queries original and derived material across text, documents, images, audio, video, binary artifacts and optional sensor representations using the same scoped catalog, type system, transactions and policies. Media is a model and associated workflow, not a separate database, AI service, payment or application feature. The first design target is synthetic bundled media and typed annotations. Actual decoded formats, inference, persistence and provider support are independently qualified.

## Records and separation of facts

| Record | Identity and content | Authority |
|---|---|---|
| Asset | Immutable typed AssetID within TenantID; references approved revisions and optional current revision. Labels, source links, ownership and visibility are metadata, not content identity. | Existing model/catalog under transaction. |
| AssetRevision | Typed RevisionID; exact original byte length and full digest, media-type claim and optional separately verified decoded type, storage profile, declared dimensions/tracks/timebase and approved provenance. | Immutable after publication. New or transcoded bytes always produce a different revision; never replace the old package by mutating it. |
| Representation | Typed output of one transformation (e.g. extracted text, thumbnail, rendition, transcript, waveform, embedding or structured observation), bound to original source RevisionID and versioned derivation. | Stored as its own record/revision with separate authorization and evidence; derivation not interpreted as original fact. |
| Annotation | Typed fact/claim and its status, selector, exact source revision or derived representation identity, producer, transformation/version, confidence/evidence and approved publication epoch. | Model validates shape, lineage and target existence; scoped transaction publishes. |
| Link | From/to typed object+revision where necessary, relation kind, scope and optional selector. | Shared model/graph reference authority. No implicit join across tenants or app-specific domain rules. |

Media type supplied by user/provider is a claim. Sniffed format, decoded visual/audio facts, security validation and model inference are distinct observations and require independently qualified components. Detection failure does not label active content as safe. Original binary can be stored opaquely within authorized profiles without any decoder. Content digest, physical chunk identity, authorization and publisher identity are separate. Equal bytes do not equal an asset, revision, access permission or trust. No cross-tenant content-existence oracle or billing shortcut tied to deduplication.

## Initial and later scopes

- **M1:** verified logical assets and revision anchors, bounded reads of original bytes, typed metadata and explicitly admitted annotations. Use existing storage/transaction ports. D1C’s minimal unprotected profile does not automatically support media chunking or publish customer assets. Protected key custody, larger object protocols and format-specific parsing must qualify separately.
- **Derived facts:** OCR, speech-to-text, image/video detections, captioning, time references and embeddings have typed lineage and evidence. They are not required dependencies to use the database and never execute a transaction as parser side effects.
- **Mixed retrieval:** existing document, graph, vector, time-series and spatial features can participate only under compatible qualified scopes. No hardcoded domains/providers, forced cloud calls, raw private paths or independent ACL store. See [mixed search design](157-multimodal-query-and-quality-gates.md).

Model owns stable descriptors; ingestion owns typed stage/copy/verification; storage owns opaque persistence, transaction publishes, security/governance own access and retention; query owns binding and read results; processors are optional scoped adapters. Extend these crates using [planned files](158-multimodal-fixtures-and-paths.md), not a new authority.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: Initial and later scopes | Review section |
| Ownership | L1: Multimodal media model and authority | Review section |
| Does not own | L1: Multimodal media model and authority | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L20: literal candidate | Review context |
| Dependencies | L20: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L19: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L15: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L19: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Acceptance criteria | L19: literal candidate | Review context |
| Traceability | L20: literal candidate | Review context |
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
