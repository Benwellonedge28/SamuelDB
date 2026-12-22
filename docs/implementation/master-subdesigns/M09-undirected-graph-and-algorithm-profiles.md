---
document_id: "SDB-DOC-39935F0BADED90D1B019"
title: "M09: Undirected relationships, paths and qualified graph algorithms"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M09-undirected-graph-and-algorithm-profiles"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M09-undirected-graph-and-algorithm-profiles.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F39","F73"]
prior_document_sha256: "13f3eaa03b5ae29a8da5ec8f4686384e5f887ea5bb423a3b11bc7bd4f42eb4fd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cb22c60cf9755cf48b21a781c2d9090faccc8fb58bbf186fc43b2732e0d3a841"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M09: Undirected relationships, paths and qualified graph algorithms

**Revision 047:** [Scoped design refinement](../318-r047-model-canonical-and-exact-semantics.md); this takes precedence for its named first profiles only.

**Status:** proposed G6 extension. Reuses [F39](../features/F39.md), [F73](../features/F73.md), and the shared catalog/transaction/query plan. A relation descriptor explicitly declares directed or undirected endpoints, stable identity and property types, multiplicity, referential predicate, delete policy and ordered projection semantics.

An undirected edge is one authoritative record, not duplicate opposite-direction writes. Normalize endpoint pair using registered scoped identity ordering when forming canonical bytes/key; preserve explicit edge ID and parallel edge records. Derived adjacency may name both endpoints, but one logical self-loop does not duplicate edge output unless a separately qualified operator explicitly defines degree treatment. Authorize the edge and both endpoint versions at the same recorded/valid slice before path expansion, distance, degree/cohort output or diagnostics. Local range/time dependencies and cascade/restrict remain ordinary catalog constraints. Store no floating graph-specific ID or private index bypass.

Algorithms are opt-in capability profiles with typed expected metrics, work/depth/visited limits, deterministic tie rules when order requested, and declared completeness. First extension: BFS unweighted shortest path within coherent authorized graph; zero-length eligible self path has length zero; route selection orders by stable edge/node IDs only for a requested deterministic path. Reachability and path projections remain distinct; path count/multiplicity is not inferred from node-deduplicated BFS. Weighted, global analytics, or nonmonotone algorithms remain separately qualified, including negative weights, distributed snapshot evidence and error behavior. Unknown algorithm/profile is Unsupported, not a false empty traversal. If budget expires before a requested complete algorithm can qualify, return typed failure or labeled partial only if specifically permitted; never present partial as proof of no path.

## Evidence
Insert A—B once; traverse either direction and return one stored edge ID. Check parallel edges and A—A loop against declared multiplicity. In a diamond, deterministically choose one shortest path when requested while keeping path projection distinct from node reachability. Delete or revoke B during a pinned request; use established snapshot/auth semantics without leaking hidden degree. Cyclic and budget-limited graphs cannot produce falsely complete no path. Crash during authorized cascade must not expose half of the adjacency representation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L9: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L9: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L1: M09: Undirected relationships, paths and qualified graph algorithms | Review section |
| Dependencies | L7: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Algorithms | L1: M09: Undirected relationships, paths and qualified graph algorithms | Review section |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L9: literal candidate | Review context |
| Reliability | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | L9: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L11: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L9: literal candidate | Review context |
| Open issues | L9: literal candidate | Review context |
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
