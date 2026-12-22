---
document_id: "SDB-DOC-1673615EA70F4EB73E99"
title: "SDL document and KV fixture, refusal cases, and paths"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/140-sdl-document-kv-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/140-sdl-document-kv-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "32fded3c9ed5babb1d6428fcd90e23208fcf7dc475061c76fd28c5cbc81ad1cf"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fdda0b0875651ceca4a87ecdee510f202cf09adebab1e8863866b948c542393d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL document and KV fixture, refusal cases, and paths

**Design only.** Seed test documents using qualified typed fixture input; no new write syntax. Optional nullable buyer object has required Text name when present. Price is optional nullable Decimal. Required items array contains objects with a required Text sku.

| Document | buyer | price | items |
|---|---|---|---|
| 1 | {name: Ada} | Decimal 12.30 | [{sku: a}] |
| 2 | Null | Null | [] |
| 3 | Missing | Missing | [{sku: é}] |

For KV seed a ratios namespace with exact Rational 1/3 at Text one-third, exact -3/4 at decomposed Text e plus combining acute, and no other keys. Seed a Bytes-key blobs namespace with Bytes FF at empty Bytes key. Granted fixture rights are not production authorizations.

| Case | Bound input | Expected observation |
|---|---|---|
| D01 | doc 1 buyer.name | `Present(Ada)` |
| D02 | doc 2 buyer | `Null` |
| D03 | doc 2 buyer.name | `Missing` |
| D04 | doc 3 buyer | `Missing` |
| D05 | doc 2 items[0].sku | `Missing` |
| D06 | doc 3 items[0].sku | `Present(é)` |
| D07 | price = DEC "12.3" | `[1]` |
| D08 | price IS NULL / price IS MISSING | `[2] / [3]` |
| K01 | LOOKUP ratios KEY "one-third" RETURN VALUE | `Present(1/3)` |
| K02 | Lookup decomposed Text e+acute | `Present(-3/4)` |
| K03 | Lookup precomposed Text é | `NotFound` |
| K04 | Lookup empty Bytes in blobs | `ff` |

| Group | Required failure assertions |
|---|---|
| D1-A | Refuse dynamic path, negative index, scalar ancestor, recursive operator and duplicate output aliases. Refuse missing rights even for LIMIT 0. |
| D1-B | Required child missing from a present object is corruption; descendant behind a legitimately absent parent is Missing. Denied property never appears as Null or Missing. |
| D1-C | Budget/cancel during validation emits no partial result. Snapshot pin and current authorization are verified separately. |
| K1-A | Lossy/invalid key, wrong domain, bad descriptor or hidden key never becomes successful ordinary NotFound. A concurrent insertion cannot modify old snapshot semantics. |
| K1-B | Text/Bytes distinct; empty key/value is not absence; raw JSON is not canonical exact transfer. |

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md). Carry bounded unbound typed KV point or literal document-path requests with explicit presence semantics and scope references, not executable handles. |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md). Parse gated FROM DOCUMENT and only literal member/index steps to EOF. Do not traverse the stored row or resolve data in syntax analysis. |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md). Parse bounded LOOKUP namespace KEY exact atom RETURN VALUE; distinguish literals from typed parameter references. |
| `crates/samueldb-query/src/execution/document_path.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/document_path.contract.md). Evaluate scoped descriptor-bound path steps to Present, Null or Missing without bypassing denied fields or malformed-source errors. |

Reference checks are expected outcomes, not a running engine. Reuse [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [model interoperability](../../tests/integration/model_interoperability.contract.md) and [authorization](../../tests/security/authorization.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L43: literal candidate | Review context |
| Errors | L1: SDL document and KV fixture, refusal cases, and paths | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: SDL document and KV fixture, refusal cases, and paths | Review section |
| Acceptance criteria | L43: literal candidate | Review context |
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
| Failure/recovery | L2–46, SDL document and KV fixture, refusal cases, and paths; L4: **Design only.** Seed test documents using qualified typed fixture input; no new write syntax. Optional nullable buyer object has required Text name when present. Price is optional nullable Decimal. Required items array contains objects with a required Text sku. | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
