---
document_id: "SDB-DOC-92C25B1E37F6BC1EB98D"
title: "One typed-write authority from client binding through recovery"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/345-r051-foundation-bindings"
contract_level: 3
design_path: "docs/implementation/345-r051-foundation-bindings.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F11","F13","F14","F15","F25"]
prior_document_sha256: "900ea5ae24309cb19537b9043ff0589720819ec5f82216fe719f2fa7ccd77b5a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "66882df2f3a6a12ea07f6f0be2b947ac72b108c99bbffe529f07663db2d86b8d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# One typed-write authority from client binding through recovery

**Revision 051 candidate · F08/F11/F13/F14/F15/F25.** Refines [catalog records](71-d1c-catalog-records.md), [execution](72-d1c-transaction-execution.md), [typed rows](73-d1c-rows-keys-and-reads.md), and [transaction boundary](340-r050-transaction-boundary-contract.md). This binds existing D1C behavior rather than enabling combined DDL/DML or changing bytes.

## Catalog bindings are versioned input, not permission

An admitted write carries exact store/tenant scope, object and field IDs, registered type/profile and catalog epoch, bound under one authorized snapshot. SDK, query and model adapters may parse input but then share the same catalog-derived descriptor and authoritative canonical row validation. At final admission compare required epoch and identities; any mismatch rejects stale binding before terminal marker or requires an explicit new binding evaluated against the new scope. Do not automatically reinterpret previously typed args under an unrelated/new schema. Resolve any outstanding operation under its original identity/digest before retry with a changed binding. Fixture: warm plan E, unrelated DDL E+1, then stale write; no terminal row from old binding.

## Same value, byte-identical row across frontends

All first-profile adapters produce exactly the same canonical row bytes for the same bound values and omission/null classification. No conversion to host double, unspecified default, or implicit numeric-to-text cast enters the row. A malformed or mismatched typed value leaves no durable row or successful receipt. Fixture: submit Integer 1 to Text through embedded and query interfaces. Both reject; after exact correct typed replacement the same row representation is obtained through both frontends.

## DDL precedes dependent rows durably

Create remains a standalone admitted catalog mutation. A tentative object ID does not authorize rows. After Create commits, a separately admitted mutation may refer to its exact durable descriptor. Recovery demands descriptors established strictly before their dependent row decisions; unknown, equal, or later record is not a valid binding. Fixture fabricate equal position in recovery input: refuse without publishing rows, while verified create then write reconstructs the original state. No provider or cache may create a competing catalog or transaction decision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L1: One typed-write authority from client binding through recovery | Review section |
| Does not own | L1: One typed-write authority from client binding through recovery | Review section |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L1: One typed-write authority from client binding through recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: Catalog bindings are versioned input, not permission | Review section |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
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
