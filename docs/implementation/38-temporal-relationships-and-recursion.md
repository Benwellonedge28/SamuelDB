---
document_id: "SDB-DOC-9FEB2227DDB2A5340564"
title: "Dependency graphs, recursive traversal and temporal relationships"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/38-temporal-relationships-and-recursion"
contract_level: 3
design_path: "docs/implementation/38-temporal-relationships-and-recursion.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F39","F40","F59","F73"]
prior_document_sha256: "55fed81533c70de51cabd866bcb863f9a36bf92d7de0c562ee39a59886b91b87"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "315c57e2aa08f15f415d580fef673f2579d90d2016b28c0e20f5f71528249285"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Dependency graphs, recursive traversal and temporal relationships

**Revision 074:** [Identity reachability](../../crates/samueldb-query/src/execution/recursive.contract.md) specifies verified frontier exhaustion versus explicit depth bounds, separately from paths and one-hop bags.

**Revision 073:** [Endpoint-version range joins](../../crates/samueldb-model/src/temporal_relationship.contract.md) clip edge and both endpoint versions at one recorded cut, preserving exact interval boundaries.

**Revision 050:** [Scoped design refinement](339-r050-query-evolution-contract.md); this takes precedence for its named first profiles only.
**F73; G6 after F39/F40/F59.** Prior models cover basic integrity and bitemporal values. This design supplies dependency tracking and historical recursion/joins through the shared catalog, model, transaction and query IR. [PostgreSQL WITH queries](https://www.postgresql.org/docs/current/queries-with.html) is reference for recursive evaluation and cycle handling, not dialect parity.
 
EndpointRef = scoped object/key/type, RelationDescriptor = direction, cardinality, endpoint types, cycle and delete policy, EdgeVersion = source+target, fields, valid [start,end), recorded [from,to), schema epoch, DependencyEdge = dependent object/field/version and source object/field/version, kind and provenance. Catalog dependency edges control migration/drop for views, schemas, indexes and codecs. Application relationship data uses graph model; it cannot own catalog truth. Default deletion RESTRICT. CASCADE needs explicit policy, enumerated affected scoped objects and atomic qualified transaction. V1 refuses cross-domain cascading.
 
Recursion binds typed base and bounded monotone recursive term. Process frontier until empty, with conservative work/cycle protections. UNION deduplicates canonical typed projection; UNION ALL preserves declared multiplicities only under explicit limits/cycle policies. Visit key includes stable node, relation stage and qualified time scope. BFS/DFS order not externally claimed unless requested through explicit typed path/depth/tie ordering. The dependency DAG insertion checks cycle through a coherent snapshot and validates concurrent edges at commit. Cycles in allowed data graphs are ordinary. Non-monotone evaluation and algorithm-specific traversal require separate capability.
 
Temporal joins pin a recorded frontier and an independent valid-time point or range. Valid overlaps use interval intersection and empty/adjacent boundary is not overlap. At each traversal hop visible edge and both endpoints must qualify at the same recorded snapshot and access scope. Historical reads do not bypass current permissions. Backdated correction adds a superseding recorded interval, not a rewrite of earlier knowledge. Affected retention gaps return HistoryUnavailable or explicitly qualified partial query, never false completeness. Different time semantics require explicit conversion.
 
**C-73:** recursive diamond dedupe vs multiplicity, cycle and bounded traverse, two concurrent dependency edges that would create a cycle, authorization-hidden endpoint, destructive cascade interrupted, adjacent nonoverlapping intervals, historical correction viewed at two recorded frontiers and retention gap.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L1: Dependency graphs, recursive traversal and temporal relationships | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L14: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L12: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L14: literal candidate | Review context |
| Traceability | L10: literal candidate | Review context |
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
| Ownership/dependency | L2–19, Dependency graphs, recursive traversal and temporal relationships; L9: **F73; G6 after F39/F40/F59.** Prior models cover basic integrity and bitemporal values. This design supplies dependency tracking and historical recursion/joins through the shared catalog, model, transaction and query IR. [PostgreSQL WITH queries](https://www.postgresql.org/docs/current/queries-with.html) is reference for recursive evaluation and cycle handling, not dialect parity. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
