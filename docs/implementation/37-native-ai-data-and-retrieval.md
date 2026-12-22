---
document_id: "SDB-DOC-CDC8420EB25EDA02C461"
title: "Native AI data, semantic retrieval and knowledge graphs"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/37-native-ai-data-and-retrieval"
contract_level: 3
design_path: "docs/implementation/37-native-ai-data-and-retrieval.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F42","F43","F59","F72"]
prior_document_sha256: "b21b2944132647bbbb896f67d0f1b730da03fb122b5ca10ec2e73751e88a9b94"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "47422933a72f2ac7f40c1578be377073feccd70a91658bf149989560c1c01e04"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Native AI data, semantic retrieval and knowledge graphs

**Revision 053:** [Scoped design refinement](358-r053-model-depth-contract.md); applies only to the named candidate profiles.
**F72; G6 after F42/F43/F59.** Prior profiles cover vectors and tensors. This design specifies the missing retrieval/metadata layer. It does not require external AI, inference, training, a model runtime, or cloud access. Query owns the typed plan; schema owns descriptors; indexes are derived; security owns authorization.
 
## Data and interfaces
Use ModelCard(model ID/version, content fingerprint or provider-specific identity, provenance, tokenizer/config, expected inputs, output dimension/dtype, normalization, service policy, residency); EmbeddingSpace(model revision, metric, dimension, dtype, exact/quantization context); ChunkRef(source revision, governed source span/digest and chunker version); EmbeddingRecord(scoped source link, space ID, supplied vector, source/generation state); TensorDescriptor(shape, typed chunk refs and element/layout metadata); KnowledgeEdge(authorized endpoints, relation type, interval and provenance). A new model revision is a different space unless independently proved equivalent. Unknown spaces may hold opaque typed exports but cannot participate in search. Authenticate external sources only with separate scope and approval. Never infer that vector values or source prompts can leave the tenant or device.
 
SearchExact, SearchApprox, SearchHybrid, TraverseKnowledge, ReindexSpace return committed snapshot frontier, actual metric and exact/approximate mode, declared scope, scoring profile, stable tie-break key and authorized provenance. Ranking starts from approved tenant scope and filters. If a provider cannot enforce filter candidates properly, use bounded authorized exact search or reject; do not leak vector presence in counts/diagnostics. Exact first uses squared L2 in its matching context. Cosine declares rounded context and rejects zero norm. Approximation is explicit with per-profile recall measured against exact under the same filters. See [pgvector](https://github.com/pgvector/pgvector#indexing) for prior art on index behavior, not a compatibility claim. Hybrid v1 fuses independently restricted lexical and vector ranks (versioned weighted reciprocal rank, explicit k and candidate bounds, missing rank contributes zero, stable ID tie). Do not add raw scores from different models. Tensor data and semantic search can join relational facts or graph data in one qualified snapshot; graph uses the shared relationship engine.
 
## Activation and acceptance
Stage new model/space and a shadow index, verify precision/dimension and access boundaries, then activate by catalog epoch. Old space requests remain explicit; no source record or secret is sent to an AI service by default. Core read tests run completely offline with supplied vectors. **C-72:** test incompatible source dimensions/models, exact rank/ties, partial ANN when filtered candidates exhaust budget, unknown metric, privacy-safe explanations, shadow swap while readers are pinned and joint relational/graph/vector retrieval. Verify approximate recall and deny unsupported exactness claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Ownership | L4: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | L6: Data and interfaces | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L11: Activation and acceptance | Review section |
| Acceptance criteria | L11: Activation and acceptance | Review section |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L7–11, Data and interfaces; L8: Use ModelCard(model ID/version, content fingerprint or provider-specific identity, provenance, tokenizer/config, expected inputs, output dimension/dtype, normalization, service policy, residency); EmbeddingSpace(model revision, metric, dimension, dtype, exact/quantization context); ChunkRef(source revision, governed source span/digest and chunker version); EmbeddingRecord(scoped source link, space ID, supplied vector, source/generation state); TensorDescriptor(shape, typed chunk refs and element […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–15, Activation and acceptance; L13: Stage new model/space and a shadow index, verify precision/dimension and access boundaries, then activate by catalog epoch. Old space requests remain explicit; no source record or secret is sent to an AI service by default. Core read tests run completely offline with supplied vectors. **C-72:** test incompatible source dimensions/models, exact rank/ties, partial ANN when filtered candidates exhaust budget, unknown metric, privacy-safe explanations, shadow swap while readers are pinned and joint  […] | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
