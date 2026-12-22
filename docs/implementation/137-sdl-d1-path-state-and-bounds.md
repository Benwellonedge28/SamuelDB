---
document_id: "SDB-DOC-8D450BB3208065A3DC6B"
title: "SDL-D1 path resolution, Missing and Null"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/137-sdl-d1-path-state-and-bounds"
contract_level: 3
design_path: "docs/implementation/137-sdl-d1-path-state-and-bounds.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "8fb01358d7b9365a181b795b12d6774510c9bc70c05466d4c0804caa62e19fa4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7d421a5467ea10489117c2329681f80435796dce001d66dd21943308d6fb7248"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-D1 path resolution, Missing and Null

**Candidate design.** The [document syntax](136-sdl-d1-document-and-hierarchy-profile.md) binds each path to typed steps. The document model owns shape rules; query executes inside one authorized row. Neither path metadata nor property values can be interpreted as executable syntax.

| Condition | Required result | Forbidden shortcut |
|---|---|---|
| Leaf contains valid typed value | Present(TypedValue) | Convert to locale text or host float to compare |
| Leaf is explicitly null and nullable | Null of declared leaf type | Treat it as missing |
| Optional field absent, legal index outside the present array, or nullable ancestor blocks traversal | Missing | Treat descendant as explicitly null; a direct path to null ancestor is Null |
| Required field absent, present item wrong type, or non-nullable leaf null | Integrity/InvalidDocument | Default, skip malformed row, or fabricate Missing |
| Step violates descriptor (member on array, numeric index on object, unknown field) | Bind-time InvalidPath/Unsupported | Scan rows to find a shape that happens to work |
| Hidden field or no right to infer existence | Non-disclosing refusal under policy | Report Missing, enumerate hidden prefix, or leak value in error |

For a present array compare the canonical requested index with checked length before narrowing or allocating. Out of range is Missing; if resource/verification refusal prevents checking, report that refusal instead. A required field in an existing object must exist, while a required child of a legitimately absent optional parent is not corrupted. The known leaf type accompanies Null/Missing. Keep absence a distinct state, not a new CV1 scalar or an SDK JSON null by default.

Ordinary comparison of either Null or Missing is UNKNOWN; only TRUE passes WHERE. `IS NULL` tests explicit Null; `IS MISSING` tests Missing. Negations invert only the corresponding predicate (Missing satisfies IS NOT NULL). Require both negations or a typed value test for usable presence. No auto cast between exact numeric types.

Bind paths and reserve resources before decoding deeply nested values. Account for spans, counts, offset math, depth, field lookup, and returned bytes. A prevalidated view or streaming validator is allowed only when it can prove required shape, exact member uniqueness and schema for this snapshot. Path indexes are hints, not evidentiary replacements. Release query-owned resources on cancel/revocation and publish no partial ordinary result. Use [document path](../../crates/samueldb-model/src/document/path.contract.md) and [query validation](../../crates/samueldb-query/src/validation.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L14: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L14: literal candidate | Review context |
| Recovery | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L16: literal candidate | Review context |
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
