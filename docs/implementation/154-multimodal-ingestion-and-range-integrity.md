---
document_id: "SDB-DOC-4E8BA04F2E5D4A40C588"
title: "Multimodal staging, atomic publication and original bytes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/154-multimodal-ingestion-and-range-integrity"
contract_level: 3
design_path: "docs/implementation/154-multimodal-ingestion-and-range-integrity.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4E8BA04F2E5D4A40C588-R166-01"]
test_ids: ["TEST-4E8BA04F2E5D4A40C588-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "42612f24c6cd426b6f1d1a1be169d1fee13f4d462cfda2fa7eb287a177c85ccf"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "582128c149e11aadc2ae96443736d9b78c751a5c3142d97d16ee8cca9584ce99"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-4E8BA04F2E5D4A40C588-R166-01","test":"TEST-4E8BA04F2E5D4A40C588-R166-01","status":"NotRun"}]
---

# Multimodal staging, atomic publication and original bytes

**Revision 081:** [Pinned source admission](../../crates/samueldb-ingestion/src/source.contract.md) and [revision provenance](../../crates/samueldb-model/src/media/revision.contract.md) reject identity substitution when equivalent bytes or source locations recur.

**Design only.** First verify [opaque revision](153-multimodal-model-and-authority.md) bytes under a qualified scope. The media surface never runs file contents, follows addresses embedded in a document, accepts input as agent instructions or infers safe content from media type or file extension.

| Stage | Required action | Failure rule |
|---|---|---|
| Admit | Authorized tenant/asset intent, explicit source handle, resource budget, retention/classification and storage profile. Pin operation identity and intended audience. | Refuse unknown/unavailable profile; untrusted filenames, content/provider links and legacy role claims cannot grant access. |
| Stage | Stream immutable exact bytes into private stage with checked lengths, sequential offsets or separately negotiated resumable protocol. Track component lengths and digests; qualify scanner/parser separately if policy requires. | No public reads, not a live descriptor, no implicit decompression or claim of decoding. Limit transmitted and decompressed bytes/work separately in future profiles. |
| Verify | Check whole original digest (SHA-256 exact bytes), declared length, candidate immutable layout, chunk coverage-and-order, identity/scope and retention constraints. Build authorized sealed revision proposal referencing content already preserved under qualified provider proof. | Incomplete stage or mismatch = explicit failure/quarantine; no automatic acceptance or partial publish. |
| Publish | Reauthorize and commit descriptor, revision links, access policy association and referenced-object reachability once using transaction. Success only with applicable terminal proof. | Unknown outcome resolves original operation; never republish from input under guessed identity. Quarantine, cleanup and original-byte reclamation are separately authorized/pinned. |

Parts may use existing [chunk design](66-manifest-and-checkpoint-payloads.md) only when a provider qualifies the path. At the logical verification layer record ordered entry (scope-bound part reference, offset, length, digest). Part ranges must cover original bytes exactly with no overlap or gap; checked sum equals total. Use H(media-part, exact part bytes) with the existing SDB1 domain separator for dedicated media part evidence, not an alternative F1 framing digest. An immutable committed revision’s provider/content coverage is authority only after original whole-stream verification and exact scope binding. Logical manifest values are not a new portable binary format in M1. Chunk dedup/pack, compression, encryption and Merkle proofs may be qualified separately; do not equate physical savings with permission. A revoked, missing or held original remains governed, including copies and descendants; no erasure claim based on cache deletion.

## Bounded original byte reads

Admission takes a typed AssetID, exact RevisionID and one half-open interval [lo,hi). Require 0 ≤ lo ≤ hi ≤ original length (no clamping, negative offset or byte-index wrap). Empty authorized interval returns empty Bytes; an unreadable original is not empty and “to end” inference is out of scope. Read from exact original stored representation, not thumbnails, rendered pages, decompressed views or transcoded output. Authorized scope and body resource grants must apply to the whole returned range.

A partial read may use checked part proofs only if the committed verified revision descriptor binds the full original-digest verification, ordered part offsets/lengths/digests, and exact qualified access scope. Verify each touched proof before returning the selected bytes; if proof is unavailable, verify the full original under grant or refuse. An unauthenticated manifest plus matching chunks cannot prove correct content or access rights. Initial range result is bounded and complete; no incremental response if final policy check fails. Later streaming has separate credit, cancellation and terminal status. [HTTP Range semantics](https://www.rfc-editor.org/rfc/rfc9110.html#name-range) use inclusive byte end positions; an HTTP adapter must convert to the half-open internal range with checked arithmetic and separate protocol qualification.

Ownership: [ingestion pipeline](../../crates/samueldb-ingestion/src/pipeline.contract.md), [native segment/chunks](../../crates/samueldb-storage-native/src/segment.contract.md), [commit](../../crates/samueldb-transaction/src/commit.contract.md) and [retention](../../crates/samueldb-governance/src/retention.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L5: literal candidate | Review context |
| Behaviour | L18: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L20: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L18: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L14: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L14: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L14: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Scoped cross-owner design clarification only. Original revision text and byte assignments remain intact. No source, format, provider, graph or profile activation; applicable acceptance remains NotRun.

Controlling design references: [153-multimodal-model-and-authority.md](153-multimodal-model-and-authority.md) · [252-p015-media-payload-retention.md](252-p015-media-payload-retention.md).

**REQ-4E8BA04F2E5D4A40C588-R166-01.** Multimodal intake MUST bind all admitted parts to the same immutable source revision and expected whole coverage before publication; a valid part is neither whole completeness nor authorization for bytes outside its scope.

**TEST-4E8BA04F2E5D4A40C588-R166-01 (NotRun; verifies REQ-4E8BA04F2E5D4A40C588-R166-01).** NotRun: Verify parts 1 and 3 while substituting part 2 from a same-length revision; no immutable whole-revision publication or unauthorized range release.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
