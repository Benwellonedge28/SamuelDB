---
document_id: "SDB-DOC-FC85EB908F9A50EDABCA"
title: "Versioned training records, mixed-domain manifests and complete results"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/358-r053-model-depth-contract"
contract_level: 3
design_path: "docs/implementation/358-r053-model-depth-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F37","F43","F57","F72","F77"]
prior_document_sha256: "524762cac9130616072c316a1d8546e44a24bc4421ab19f064d6edeb4b4aef2b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2fc73c51226779457d7d6ba0582a4994391456730f0c309a5555355c73e49e7a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Versioned training records, mixed-domain manifests and complete results

**Revision 053 candidate · F37/F43/F57/F72/F77.** Refines [AI data](37-native-ai-data-and-retrieval.md), [scientific interchange](302-p095-scientific-observations.md) and [future computing data](../design/38-future-computing-profiles.md). These are preservation and verification profiles, not training, device control or distributed execution substrate qualifications.

## Inert training lineage

ML-LINEAGE1 binds tenant/run/revision, exact dataset manifest, immutable sample/revision split membership, declared architecture/tokenizer revisions, configuration digest, optional seed and typed artifact roles. Training/validation/test sets are disjoint by stable sample identity, even when revisions differ; exact sample revisions remain in lineage. Each checkpoint lists unique stable parameter IDs with declared shape, dtype and digest matching the admitted immutable tensor manifest. Reject unknown required metadata or overlapping sets before catalog publication. Authorize provenance independently of artifact bytes. A seed is not reproducibility proof and no artifact is automatically loaded. Fixture train sample a@3 and test a@4 conflicts; shape [2,3] vs [3,2] rejects despite equal length.

## Typed mixed-domain artifact graph

HYBRID-ART1 stores one immutable DAG; each stage and port has stable identity, versioned descriptor and artifact digest where applicable. Required nonexternal inputs have exactly one producer. Edges require exact descriptor binding or a separately recorded explicit conversion stage with reviewed input/output descriptors. Verify node/edge identities, acyclicity and authorized artifact provenance before atomic publication. Opaque transport is allowed only where independently requested and never asserts typed or executable graph support. Fixture QuantumShotCounts→DenseTensor without explicit conversion refuses; duplicate producer or cycle refuses without activating any stage.

## Complete distributed result is a verified manifest

DIST-RESULT1 pins exact input cut, operator version and explicit partition domain. Each result receipt binds run, partition ID, cut, operator version and output digest. Verify exactly one eligible receipt for every expected partition and no out-of-scope inclusion before seal. Identical evidence replay is harmless; different evidence for the same partition requires fresh attempt authority and cannot replace the accepted receipt silently. Canonically order by partition ID. Cancel/failure before seal yields no complete result. Fixture B@9 cannot complete A+B@10, and replaying A does not stand in for B; permuted arrival produces identical manifest bytes when complete.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L15: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L11: literal candidate | Review context |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: Versioned training records, mixed-domain manifests and complete results | Review section |
| Observability | L15: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L15: literal candidate | Review context |
| Traceability | L15: literal candidate | Review context |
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
