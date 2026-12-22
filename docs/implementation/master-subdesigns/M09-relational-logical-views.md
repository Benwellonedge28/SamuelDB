---
document_id: "SDB-DOC-83ADC928F17B52733615"
title: "M09: Logical relational views and identity-bound dependencies"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M09-relational-logical-views"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M09-relational-logical-views.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F23","F69","F73"]
prior_document_sha256: "277d7fb7dab1d24e80587f822c8e4e49fc9102977e709572b111c53c0f68b7e5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6cad69f2a7f790ecf688de53f31407d0d01561a7e9b373e30d600137a52bc11"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M09: Logical relational views and identity-bound dependencies

**Revision 049:** [Scoped design refinement](../331-r049-model-and-exact-values-contract.md); this takes precedence for its named first profiles only.

**Status:** proposed design; no implementation or automatic capability claim. Catalog owns definitions, query owns typed binding/evaluation, policy owns security, transaction owns changes. Follow [catalog](../06-catalog-schema-and-constraints.md), [query](../features/F17.md), [governance](../features/F23.md), [dependencies](../features/F73.md) and [materialized views](../features/F69.md). A logical view is a registered typed relational projection, not a cached table, independently privileged scope or commit domain.

ViewDefinition binds stable catalog ID, definition version, stored authorized query shape, bound object/field IDs and dependency versions, qualified comparator/security context, projected names/types and declared owner/visibility metadata. Create/alter evaluates typed syntax and dependency closure before staging catalog changes; invalid or unqualified operations reject without publishing a usable view. Use stable identities rather than dynamic search paths, preserve safe physical replan behavior, and refuse accidental replacement if a referenced name is reused for a different identity. Detect cycle before activation under qualified catalog isolation. Qualified rename can retain bound identity; incompatible drop or type change follows dependency RESTRICT or explicit atomic migration/invalidation. Definition remains versioned with readers' catalog snapshots.

Read follows caller/invoker permissions by default. Both view access and contextual authorization of all referenced data and approved projections must hold; expansion cannot elevate privilege. Redacted diagnostics and Explain cannot leak hidden source identity or row counts. Revalidate policy if authorization changes at normal publication/delivery boundaries. No definer escalation, updateable-view write, recursive logical view or optional external computation is implicitly granted in this profile; these need separately named and qualified contracts. A logical definition evaluates the underlying snapshot on request and does not certify freshness through a materialized view watermark. Reusing a cached plan requires all catalog, registry, policy and type-context identifiers to still be eligible.

## Evidence
Create a scoped projection and query it against the same pinned cut as a qualified reference query. Renaming a source field retains identity if compatible; drop and replace with same spelling does not bind a stale definition. Reject a dependency cycle and disallowed recursive references at activation. Grant view but not source access and prove no count or data leaks under invoker default. Revoke path-level permission mid-stream and supply correct terminal state. Unsupported write returns typed failure without changing view or underlying relation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: M09: Logical relational views and identity-bound dependencies | Review section |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L12: literal candidate | Review context |
| Integration | L9: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L9: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L11: Evidence | Review section |
| Interoperability | L9: literal candidate | Review context |
| Compliance | L9: literal candidate | Review context |
| Testing | L11: Evidence | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L11: Evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
