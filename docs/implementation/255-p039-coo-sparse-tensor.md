---
document_id: "SDB-DOC-A5A918E46296643DB0FA"
title: "P039: exact sparse COO tensors"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/255-p039-coo-sparse-tensor"
contract_level: 3
design_path: "docs/implementation/255-p039-coo-sparse-tensor.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A5A918E46296643DB0FA-R195-01"]
test_ids: ["TEST-A5A918E46296643DB0FA-R195-01"]
referenced_requirement_ids: ["F43","P039"]
prior_document_sha256: "72eb6491d9f341d4ade2571d3e5b954982073d080fe65e5c4125b82f4fa4c800"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ac5e93c9f537ef2b309fbef9f05c2f8018d48917572880b3e03fc1edd662dc7"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A5A918E46296643DB0FA-R195-01","test":"TEST-A5A918E46296643DB0FA-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
---

# P039: exact sparse COO tensors

**Revision 077:** [COO-RESHAPE1](../../crates/samueldb-model/src/tensor/shape.contract.md) is optional, preserves exact compatible fill semantics without densification, and [maps explicit coordinates by ordinal](../../crates/samueldb-model/src/tensor/sparsity.contract.md).

**F43 candidate.** Descriptor binds scope/revision, rank, ordered finite shape, exact element type, typed implicit fill and canonical axis order. COO chunk stores checked tuple count then exact index tuple and typed value per entry, strictly lexicographic ordinal coordinate. Reject duplicate/out-of-range coordinate, overlapping chunk key coverage, unsupported equality/fill, missing proof or oversized lengths. Rank zero has one potential cell at empty tuple, any zero-length axis has none. Exclude explicit values identical to fill under pinned exact equality; noncanonical encoders do not silently remove them.

A sparse slice validates half-open bounds against descriptor, pins revision, consumes exact contained coordinates and remaps in logical axes. Unstored coordinate returns fill, not Missing; this edition does not admit implicit Null. Sparse arithmetic only under a qualified exact operation whose fill function and output bounding behavior are explicit. No densification to validate; reserve count/shape/index work, emitted bytes and pinned lifetime. Publish through ordinary immutable chunk/descriptor authority.

Acceptance: exact rational sparse/dense parity; duplicates, shape overflow and zero-axis coordinates refuse; slicing gap preserves fill; cancel leaves no stale pin or incomplete export success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Separate positive sparse COO fixture from dense scope. Supplied exact shape descriptor, homogeneous non-null Integer domain, defined exact Integer default fill, immutable scope/version and complete finite supplied coordinate/value sequence. Validate shape (rank zero one possible empty tuple, any zero length axis no cells) and each tuple exact rank, nonnegative coordinate < same axis extent before host conversion, strictly ascending lexicographic ordinal coordinate and unique tuple. Refuse explicit value equal fill (noncanonical), not silently eliminate; all values domain exact. No multiplication/densification to validate or lookup. For valid requested tuple compare to sorted supplied entries by exact per-axis comparator; binary-search insertion position over checked host index length using mid=lo+(hi-lo)//2; exact tuple hit returns explicit value, proven absent from this complete supplied synthetic sequence returns declared fill. No hidden provider extent, incomplete history or cross-generation fill inference. Zero-axis shape permits no requested coordinate; rank zero tuple [] permitted. No sparse arithmetic, update, slice export or generic underlying storage format. Checked work/retention for sequence scan and comparisons; source immutable, no synthesized Null/zero unless fill actually zero.

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions tensor/dimension.rs, tensor/shape.rs, tensor/sparsity.rs, tensor/tensor.rs, tensor/mod.rs under separate default-off model-coo1-lookup-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [dimension.contract.md](../../crates/samueldb-model/src/tensor/dimension.contract.md) · [shape.contract.md](../../crates/samueldb-model/src/tensor/shape.contract.md) · [sparsity.contract.md](../../crates/samueldb-model/src/tensor/sparsity.contract.md) · [tensor.contract.md](../../crates/samueldb-model/src/tensor/tensor.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/tensor/mod.contract.md).

**REQ-A5A918E46296643DB0FA-R195-01.** The MODEL-COO1-lookup-pure scope MUST implement the exact positive fixture algorithm, preserve typed context and expose no unqualified database or mutation result.

**TEST-A5A918E46296643DB0FA-R195-01 (NotRun; verifies REQ-A5A918E46296643DB0FA-R195-01).** Shape [2,3], fill=7, complete COO [([0,1],9),([1,2],-1)], lookup [0,1]→9, [1,0]→7; requesting [2,0], duplicate tuple or explicit stored 7 refuses. Zero-axis no coordinate; scalar rank zero [] with complete empty sequence returns declared 7, never allocate dense extent. Governing acceptance compares complete typed artifact and all authority/resource negatives; actual tests NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-COO1-lookup-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
