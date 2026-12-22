---
document_id: "SDB-DOC-36BF91CCD9FB696A0F62"
title: "SDL-D1: bounded document and hierarchy reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/136-sdl-d1-document-and-hierarchy-profile"
contract_level: 3
design_path: "docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F38","F83"]
prior_document_sha256: "c7121773b6a59c3205a9b580d72ca3db7b933515ab80fd20c92e7b97fb3a12f0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "89460a065dc41fefe2f51246f745612ae148eda29e1a9c8cdae511958a5f7dc3"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-D1: bounded document and hierarchy reads

**Revision 041:** [Bounded refinement](206-p032-exact-document-patch.md) adds exact behavior for the applicable profile; provider qualification is independent.

**Revision 030 design candidate · F38/F83.** SDL-D1 follows a literal, statically bound path from a typed document root through object members and zero-based array slots. This is hierarchy inside one document, not recursive graph search, cross-document joins, full JSONPath, dynamic evaluation, or a new document storage engine. It requires a qualified document-capable view; D1C relational/KV does not silently gain this ability.

```text
document_read = FROM DOCUMENT ident AS ident [WHERE doc_predicate]
                SELECT path AS ident {"," path AS ident} [LIMIT unsigned] [";"] EOF
path = root_alias "[" (string | canonical_unsigned) "]"
       {"[" (string | canonical_unsigned) "]"}
```

SDL-0 quoting, typed literals/parameters and boolean rules apply. Document predicates admit paths instead of bare fields and `IS [NOT] MISSING` on a bound path. DOCUMENT, AS and MISSING are edition-specific. String segments are exact UTF-8 object field names, unnormalized; numeric segments are minimal unsigned ASCII integer array indexes. String `"0"` is an object field, numeric `0` is a slot. Dynamic path segments, wildcards, parent traversal, negative indexes, ranges, recursion and duplicate output aliases refuse before effects. Do not interpret property names as URLs, filesystem paths or script fragments.

Example: `FROM DOCUMENT orders AS o WHERE o["price"] >= DEC "12.30" SELECT o["buyer"]["name"] AS buyer, o["items"][0]["sku"] AS first_sku LIMIT 10`.

1. Bind one model object in one tenant with an immutable authorized schema snapshot. Descriptor defines object fields (name, property ID, type, optionality, nullability), homogeneous arrays and exact scalar leaves. Initial projection accepts only scalar leaves. A path through a primitive or unsupported union by descriptor fails bind; do not discover shapes by examining sensitive rows.
2. Authorize each prefix and property for traversal, projection or filter, including implicit order keys and fields not projected. If the view cannot establish compatible authorized path semantics, refuse. Hidden members are not synthesized as Missing/Null. LIMIT 0 still fully binds and authorizes, then performs no document scan.
3. Scan in qualified ascending typed document identity order. Evaluate WHERE before result cap, with only TRUE included. Output projected alias, declared leaf type and presence state per path. Return whole bounded results only; no early partial success. Scope and authorization are rechecked before publication.
4. This syntax is not [RFC 6901 JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901), and [JSON interchange](https://www.rfc-editor.org/rfc/rfc8259) does not by itself preserve arbitrary exact typed data. A future JSON adapter must separately qualify duplicate names, exact numbers, states and errors.

See [path-state semantics](137-sdl-d1-path-state-and-bounds.md) and [F38](features/F38.md). No general document mutations, unbounded navigation, network traversal or additional physical storage claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L19: literal candidate | Review context |
| Requirements | L21: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L14: literal candidate | Review context |
| Interfaces | L14: literal candidate | Review context |
| Behaviour | L14: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L20: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L18: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L21: literal candidate | Review context |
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
