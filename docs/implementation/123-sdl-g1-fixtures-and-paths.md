---
document_id: "SDB-DOC-670C6069286E8AE0605B"
title: "SDL-G1 fixtures, refusals and planned paths"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/123-sdl-g1-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/123-sdl-g1-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1fa5eca2a4447afbe661b4963b65f1b5b410ef58aa8c3aa5472484860633597f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c8b5efd0a93b0fbb686f338fb59ed0afbae28114c027ba3cb8b5d65975ed310b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-G1 fixtures, refusals and planned paths

**Design only.** Seed an authorized graph named ownership at one pinned snapshot with unique opaque identities. For documentation, every numeric EdgeID shorthand below denotes its 16-byte zero-padded big-endian representation; the actual comparator is raw canonical bytes. Kind names are printed like the unquoted examples and canonically ASCII-folded when seeding. No engine execution is implied by the independent result fixture.

| Kind | Node | Declared properties used |
|---|---|---|
| Customer | C1, C2 | name = Ada / Bo |
| Account | A1, A2, A3, A4 | balance = Decimal 12.30 / Decimal 4.00 / Null / Decimal 999; A4 is access-excluded |

Admitted source edges are OWNS from Customer to Account (spelled `OWNS` in queries). Edge 2 = C1→A1 with note Missing; edge 6 = C1→A1 with note Null; edge 9 = C2→A2 with note Text review; edge 10 = C2→A3 with note Missing; edge 11 = C1→A4 with note Text hidden, excluded with endpoint. An additional FOLLOWS kind has a single loop C1→C1 (edge 15) with note Missing. Note permits both Missing and explicit Null, independently. Projection and predicate permissions include the listed properties of eligible inputs only.

Let Q mean `IN GRAPH ownership MATCH (c:Customer)-[e:OWNS]->(a:Account) RETURN c.name, a.balance`; insert WHERE before RETURN, and LIMIT after projection. DEC fixture outputs below show normalized exact values, not retained display scale.

| Case | Query variation | Expected ordered output |
|---|---|---|
| G01 | Q | `[('Ada', 'Decimal 12.3'), ('Ada', 'Decimal 12.3'), ('Bo', 'Decimal 4'), ('Bo', 'NULL')]` |
| G02 | Q LIMIT 1 | `[('Ada', 'Decimal 12.3')]` |
| G03 | Q WHERE e.note IS MISSING | `[('Ada', 'Decimal 12.3'), ('Bo', 'NULL')]` |
| G04 | Q WHERE e.note IS NULL | `[('Ada', 'Decimal 12.3')]` |
| G05 | Q WHERE e.note IS NOT NULL | `[('Ada', 'Decimal 12.3'), ('Bo', 'Decimal 4'), ('Bo', 'NULL')]` |
| G06 | Q WHERE a.balance = DEC "12.3" | `[('Ada', 'Decimal 12.3'), ('Ada', 'Decimal 12.3')]` |
| G07 | Q WHERE a.balance > DEC "15.0" | `[]` |
| G08 | Q WHERE a.balance IS NULL | `[('Bo', 'NULL')]` |
| G09 | Q WHERE e.note = "review" | `[('Bo', 'Decimal 4')]` |
| G10 | MATCH one authorized FOLLOWS loop with both Customer roles; RETURN both names | `[('Ada', 'Ada')]` |

## Required refusal and transition cases

| Case | Setup | Required behavior |
|---|---|---|
| GN01 | Ask for path length, reversed arrow or OPTIONAL MATCH | UnsupportedCapability, no prefix execution. |
| GN02 | Duplicate one EdgeID in the same authorized enumeration | Integrity failure, not two edges or a deduplicated success. |
| GN03 | Admitted edge references a broken required endpoint | Refuse ordinary result if required evidence cannot be established; don't conflate with scope exclusion. |
| GN04 | Think same-kind name in another graph permits cross-scope matching | Refuse wrong graph/tenant/snapshot binding. |
| GN05 | Hidden note used only in WHERE or LIMIT 0 request | Binding authorization still enforced; no inferred visibility. |
| GN06 | Edge cutoff during scan, stale adjacency or comparator version | ResourceExhausted or typed view failure; no empty/partial false success. |
| GN07 | Revocation between candidate materialization and final result | No ordinary disclosure. Previously published results are not recalled. |
| GN08 | Same snapshot old graph examined across concurrent edge addition | Old view excludes new edge, new scope-validated snapshot may include; never combine versions. |
| GN09 | Try to parse as SQL, infer SPARQL compatibility or return raw identities without grant | Refuse mismatched frontend/capability; no implicit compatibility or ID disclosure. |
| GN10 | Memory pressure attempts to use scan arrival order as LIMIT semantics | Refuse or use a qualified ordered path under grant; test exact earliest qualifying rows. |

## Additional planned source paths

| Source path | Owner | Work |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md). Carry versioned unbound directed pattern, named node/edge roles and property references. No authority or provider handle in its request tree. |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md). Parse full SDL-G1 IN GRAPH/MATCH/RETURN statement and optional qualified graph predicate under bounded syntax, without evaluating or reading graph. |
| `crates/samueldb-query/src/execution/graph_match.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/graph_match.contract.md). Execute a bound one-edge pattern on an injected authorized, ordered graph view. Verify snapshot, endpoint visibility and exact property states, then buffer bounded output. |

Reuse [SDL conformance](../../tests/integration/sdl_conformance.contract.md), [model interoperability](../../tests/integration/model_interoperability.contract.md) and [authorization](../../tests/security/authorization.contract.md). No new crate or provider. Core graph capabilities and edge integrity must qualify before attaching SDL-G1.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | L10: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L50: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L1: SDL-G1 fixtures, refusals and planned paths | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: SDL-G1 fixtures, refusals and planned paths | Review section |
| Acceptance criteria | L50: literal candidate | Review context |
| Traceability | L42: Additional planned source paths | Review section |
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
| Failure/recovery | L28–42, Required refusal and transition cases; L30: &#124; Case &#124; Setup &#124; Required behavior &#124; | Review applicability and completeness |
| Acceptance evidence | L2–27, SDL-G1 fixtures, refusals and planned paths; L4: **Design only.** Seed an authorized graph named ownership at one pinned snapshot with unique opaque identities. For documentation, every numeric EdgeID shorthand below denotes its 16-byte zero-padded big-endian representation; the actual comparator is raw canonical bytes. Kind names are printed like the unquoted examples and canonically ASCII-folded when seeding. No engine execution is implied by the independent result fixture. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
