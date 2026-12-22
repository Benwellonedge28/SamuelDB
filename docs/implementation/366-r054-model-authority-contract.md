---
document_id: "SDB-DOC-36C6003E7471B4FF3517"
title: "Namespace incarnations, exact document history and undirected edge uniqueness"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/366-r054-model-authority-contract"
contract_level: 3
design_path: "docs/implementation/366-r054-model-authority-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F16","F23","F38","F39","F40"]
prior_document_sha256: "fcec605971821983559318a48737419390531b8cbf363adad8e9dae0dd3e6753"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6a61e0f1097629426372548aed8a20bb2890d401f0535fee099489d0ae1eea5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Namespace incarnations, exact document history and undirected edge uniqueness

**Revision 054 candidate · F16/F23/F38/F39/F40.** Refines [KV CAS](194-typed-kv-compare-and-swap.md), [range iteration](195-kv-exact-snapshot-iteration.md), [document schema](master-subdesigns/M09-document-schema-and-path-indexes.md), and [graph relationship integrity](219-p035-relationship-integrity.md).

## KV token names no namespace by display spelling

Bind issued version witnesses, CAS and range cursors to immutable tenant/namespace, key-space identity and comparator/type profile, issuing principal/scope and exact cut where applicable. Binding names occurs once at admission; recreation issues a new identity. Refuse foreign/incarnation token before inspecting key state or count. Rename retaining identity does not rebind an existing cursor and still requires retained cut/current permission. Fixture recreate same namespace name N1→N2 with same key bytes and version-looking numeric value: old witness/cursor cannot read or affect N2; lookups of old outcomes remain separately authorized.

## Exact historical document revision

Optional GetByRevision resolves exact tenant/collection/document/revision under current history and read grants. Retained original descriptor/path semantics control; never reinterpret via newer schema. Explicit authorized retained tombstone yields tagged Tombstone without body. Absent and unauthorized lookups share visibility-safe refusal; exposing retention/pruning needs independently authorized diagnostic rights. Fixture rev3 p=Null, rev4 deletion, rev5 new current content: exact old reads show original Null or Tombstone where retained, never substitute current rev5 on absence or compaction.

## Undirected pair constraint

For qualified simple undirected mode reserve unordered endpoint identity pair (min,max) by canonical stable identifier order, scoped by relation kind and namespace. One live edge per pair; a permitted self-loop occupies one pair. Compare and enforce against final staged row/graph state under transaction authority, not adjacency cache. Race A–B and B–A: one durable live edge at most; historical reverse traversal returns original edge ID from retained history. Parallel edges are a separate explicit multigraph profile, not a fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L15: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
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
