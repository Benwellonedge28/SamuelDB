---
document_id: "SDB-DOC-A8F7A656F3D77820EBA1"
title: "SDL-K1: exact typed key-value lookup"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/138-sdl-k1-exact-key-value-lookup"
contract_level: 3
design_path: "docs/implementation/138-sdl-k1-exact-key-value-lookup.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F16","F83"]
prior_document_sha256: "b8562869755a350364d3596149fb3130043322540acf03e76b8c6c61b50a56b0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dae7616215d882feb5b9fd1b18cbe656d3ce53006558beba45ecf44a234ddbf7"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-K1: exact typed key-value lookup

**Revision 030 design candidate · F16/F83.** SDL-K1 exposes one authorized point-read, not a namespace scan, document path merged into a key, write batch or cache bypass. Separately negotiate it over [G1-V](85-g1v-embedded-api-and-snapshots.md) or [D1C KV](73-d1c-rows-keys-and-reads.md) after the corresponding typed path qualifies. D1C values are non-null; SDL-K1 does not introduce a nullable KV type.

```text
lookup = LOOKUP ident KEY key_atom RETURN VALUE [";"] EOF
key_atom = param | int_lit | string
```

SDL-0 lexing and typed parameter declarations apply. Integer, Text and Bytes are admitted key domains when declared by the namespace; Bytes uses a typed bound parameter. No NULL key, implicit textual alias, normalization, prefix or multi-get. Example: `LOOKUP ratios KEY "one-third" RETURN VALUE` can return exact Rational 1/3 from an authorized qualified store.

1. Verify profile, scoped lookup and result rights before revealing names. Bind immutable KV object using the pinned catalog. Check expected exact key type and qualified codec. No cross-scope lookup, searching alternative forms or namespace fallback. Invalid key/profile, budget error or denied access must not be represented as verified absence.
2. Use the existing scoped authoritative point-read/MVCC port. Exact canonical bytes **and type** identify the key; Text and Bytes with similar display are different. Empty bytes/text can be valid within the descriptor. A tombstone or proven absent row maps to NotFound at this snapshot, not an empty value and not proof of absent history.
3. Return tagged Found(TypedValue, authorized visible version evidence) or verified NotFound. Sensitive existence follows the existing non-disclosing authorization policy. A later KV type supporting explicit Null would need distinct Found(Null); this initial profile rejects it. Recheck scope at delivery and release query-owned handles, no mutation or durable receipt.

Use existing [KV model](../../crates/samueldb-model/src/key_value/entry.contract.md), [catalog binding](../../crates/samueldb-catalog/src/catalog.contract.md) and [MVCC visibility](../../crates/samueldb-mvcc/src/visibility.contract.md). No dedicated KV executor or new storage bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L12: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | L12: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: literal candidate | Review context |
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
