---
document_id: "SDB-DOC-2B96B93011465F5E9668"
title: "SDL-G1 typed identity, properties and access boundary"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/121-sdl-g1-identity-and-policy"
contract_level: 3
design_path: "docs/implementation/121-sdl-g1-identity-and-policy.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e42c8034b10ab5b110ef731f7c461ca3e3237fa0b20926cdc16097e8779e5f95"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1df1452b23719099beb4261c2d5b4581de9e83950fa821763b3349f0c8f63981"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-G1 typed identity, properties and access boundary

**Design only.** Bind a graph, typed endpoint kinds and edge kind to immutable existing graph/model and catalog IDs in one tenant and coherent snapshot. Query owns binding, not the parser. Graph/model owns identity and linkage, security owns authorization, and a derived index cannot grant either.

## Graph and property contracts

Each eligible edge has an immutable identity inside the graph, directed source/target identities, registered edge kind and version. Endpoint IDs are distinct in type from edge IDs and never imported as writable authority from RDF or external text. The directed source/target kind obligations come from the registered descriptor. Bind the query using the roles (left node, edge, right node) + expected kind + authorized property IDs and exact type/comparator versions. Contradictory kind declaration is rejected; it is not an implicit projection over all edge types. Do not invent labels or treat graph-name reuse as same graph ID.

| Field state | Comparison | `IS NULL` | `IS MISSING` |
|---|---|---|---|
| Exact present typed value | compare in declared domain; no implicit cross-type cast | false | false |
| Explicit Null | UNKNOWN in ordinary comparison | true | false |
| Optional property not present | UNKNOWN in ordinary comparison | false | true |
| Not authorized to inspect | no evaluation for this audience; reject unsupported policy | not a null result | not a missing result |
| Required slot absent or invalid | integrity/type failure | no evaluation | no evaluation |

`IS NOT NULL` negates only the explicit-null test, so Missing satisfies it. To require a value, use `IS NOT NULL AND ... IS NOT MISSING`. WHERE admits only Boolean true; the existing SDL three-valued Boolean contract applies to predicate results. Use result fields typed with explicit Present/Null/Missing state, preserving declared metadata. Never coerce missing, hidden or unbound external data into database null. A nullable field may store Null; optionality and nullability are different permissions on the descriptor. No arithmetic or new implicit conversion in this profile.

## Authorization and integrity

1. Negotiate a graph-capable, tenant-bound read view with a coherent source snapshot and current policy. Require graph and kind visibility before detailed binding and permissions to filter/project referenced properties on all three roles; authorize even for LIMIT 0 or a short-circuited predicate. Denied discovery is reported without leaking labels or ID existence.
2. Candidate eligibility requires visibility for edge **and both endpoints** at the same snapshot. An authorized policy-filtered view may omit relationships cleanly, provided the authoritative view can distinguish `ScopeExcluded` from `BrokenRequiredReference` without exposing denied identities. If that separation is not qualified, deny this profile for that scope. Hidden endpoints do not produce placeholder rows, errors visible as existence proofs, or silently masked values.
3. Required integrity contradictions (missing physically required endpoints, duplicate edge identities, mismatched kind or scope in the admitted graph) never count as clean EOF or normal no-match. Refuse ordinary success when required evidence is absent or invalid, with redacted diagnostics. Audit structural violations through separately authorized channels. The model check does not pretend to prove against arbitrary timing or throughput side channels; deployments requiring that need separate policy and tested evidence.
4. Before buffered result publication, verify current authorization and scope. Expired/revoked qualifications or cancellation after building private output release it with no rows. Published authorized output is not retroactively recalled.

Existing owners: [node contract](../../crates/samueldb-model/src/graph/node.contract.md), [edge contract](../../crates/samueldb-model/src/graph/edge.contract.md), [query validation](../../crates/samueldb-query/src/validation.contract.md) and [authorization](../../crates/samueldb-security/src/authorization.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L1: SDL-G1 typed identity, properties and access boundary | Review section |
| Requirements | L23: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L24: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L19: Authorization and integrity | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L23: literal candidate | Review context |
| Testing | L17: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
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
