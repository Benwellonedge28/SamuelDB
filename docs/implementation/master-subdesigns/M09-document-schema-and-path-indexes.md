---
document_id: "SDB-DOC-164D8A79873E81297D29"
title: "M09: Dynamic documents, nested indexes and version lifecycle"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M09-document-schema-and-path-indexes"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M09-document-schema-and-path-indexes.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F38","F46"]
prior_document_sha256: "218ee311345a4f247ec01b33dd2546f7ad633910ee99003d0cc54c098020608b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0ab87db507027f53d9f0c8c894800f36b69e335275ff412e86c69a701652d0cd"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M09: Dynamic documents, nested indexes and version lifecycle

**Revision 049:** [Scoped design refinement](../331-r049-model-and-exact-values-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed G6 extension of [F38](../features/F38.md), [index profile](../features/F46.md), and catalog/MVCC semantics. No new storage, security or type authority. Bind collection identity, declared schema mode/version, authorized paths, exact type rules and index-generation eligibility at a pinned snapshot.

Validated mode checks mandatory members and typed path constraints before commit. Dynamic mode permits new members only under explicitly admitted typed CV1 values, bounds, namespace and security policy; it never implies automatic catalog field, inferred coercion or cross-tenant permission. Unknown required type or schema version rejects. Canonical maps reject duplicate keys. Distinguish absence, present NULL and opaque unknown values; ordinary JSON transport is optional and cannot silently convert exact or otherwise unsupported typed data.

NestedPathIndexDescriptor defines collection ID, explicitly declared path grammar and array behavior, multivalue/dedup semantics, present-null or absent policy, comparator/type, extraction policy, generation and coverage watermark. Initial candidate supports qualified scalar extraction, including declared positional array access; generalized wildcards or recursive descent are separate qualifications. Evaluate extraction against staged full document under checked path/shape budgets. Update document and authoritative index eligibility through ordinary scoped commit. Shadow build from pinned snapshot, apply committed changes through a verified frontier, then activate under catalog policy; if path/comparator/epoch is not eligible, require qualified exact scan/refinement or refuse. Index postings are candidates and never a bypass of document and per-path policy. Explain or count cannot reveal hidden values.

Patches preserve whole-document conflict in the first profile. An accepted mutation advances ordinary MVCC revision and may add a tombstone or new document version; snapshots retain prior versions until policy admits retirement. Schema evolution/renames use existing catalog identity rules; incompatible changes require explicit validation/migration, no inferred in-place rewrite. Failure must not leave new document visible with stale postings declared current.

## Evidence
Verify dynamic member insertion without auto-indexing, required-field rejection in validated mode, present NULL vs absent in indexing/refinement, object member "0" distinct from array position 0, concurrent disjoint patch conflict, old snapshot retaining old typed document, and shadow catch-up interruption leaving no incorrectly qualified index. Denied nested-path reads return no hidden candidate count or metadata.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L1: M09: Dynamic documents, nested indexes and version lifecycle | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | L11: literal candidate | Review context |
| Recovery | L14: literal candidate | Review context |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: M09: Dynamic documents, nested indexes and version lifecycle | Review section |
| Extensibility | L7: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | L13: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
| Testing | L13: Evidence | Review section |
| Implementation plan | L9: literal candidate | Review context |
| Acceptance criteria | L13: Evidence | Review section |
| Traceability | L1: M09: Dynamic documents, nested indexes and version lifecycle | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L11: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L11: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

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
