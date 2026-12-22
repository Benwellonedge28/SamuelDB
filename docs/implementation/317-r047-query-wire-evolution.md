---
document_id: "SDB-DOC-02B985423083847EA0D8"
title: "Query binding, administration schedules and compatibility barriers"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/317-r047-query-wire-evolution"
contract_level: 3
design_path: "docs/implementation/317-r047-query-wire-evolution.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F14","F17","F24","F26","F56","F58","F83"]
prior_document_sha256: "86a99f7e712e565b7b38ed2a33dc2b2bee241862e4c8be3cf2a4b9d65cc29802"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5b80ed74e4ae3d28725c2cf62ae4ff5488feb272aebda195ea63f87d84f6ad0b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Query binding, administration schedules and compatibility barriers

**Revision 075:** [Generation-bound cancellation](../../crates/samueldb-server/src/request.contract.md) distinguishes cooperative signal receipt from an authoritative transaction outcome.

**Revision 072:** [Frozen Bind tickets](../../crates/samueldb-query/src/parameter.contract.md) and [invocation lifetime](../../crates/samueldb-query/src/statement.contract.md) specify a separate optional Bind/Execute interface. This does not negotiate it for W1, SQL0 or G1-V by default.

**Revision 047 candidate · F04/F14/F17/F24/F26/F56/F58/F83.** Refines [prepared statements](master-subdesigns/M15-prepared-statements.md), [evolution](109-sdl-evolution-and-conformance.md), [W1 controls](186-w1-bounded-typed-frames.md), [administration](master-subdesigns/M25-administration-command-contract.md), and [rolling upgrades](master-subdesigns/M26-rolling-upgrade-contract.md).

## Prepared semantic identity

Freeze dialect edition, stable relation/column/function IDs and semantic revisions/digests, ordered parameter and output types/nullability/IDs, numeric/comparator profiles and required features/effects. After current scope authorization, physical replan requires recomputing the exact same logical binding manifest from one catalog snapshot. Otherwise return StalePrepared before effects; no name rebinding. Adding an unrelated ordinary index can change execution without changing semantics. Fixture: drop/recreate a same-shape relation or replace a same-signature function; old handle refuses. Confirm reauthorization at admission and release; identity never grants permission.

## W1 cancel and ordering

Make the per-stream ordered send gate authoritative for cancellation and data publication. Cancel wins against frames not yet irrevocably owned by transport, and no later data may enter; admitted frames can only precede terminal output. Release unsent data and credit once. Terminal uses a separate bounded control lease, not data credit. Repeated cancel is idempotent in authorized scope; unknown cross-scope IDs do not leak existence. Mutation durability always follows the original receipt. Fixture: with zero data credit, cancel discards an unsent row and may still deliver a canceled/incomplete terminal; a frame transferred earlier may only precede it.

## Maintenance occurrence and activation

Schedule only exact UTC origin+k·period with positive period. Durable identity includes schedule ID, immutable revision and k. Atomically claim once and reuse its scoped effect idempotency identity. Explicit skip or coalesce records missed ranges; coalesce runs only the latest eligible occurrence, never replaying prior gaps. Resolve unchanged receipt after a lost reply. Fixture: two schedulers restart after missing 3–4 at 5, so a single occurrence 5 is performed.

Before recognizing a new storage profile, record a monotonic capability epoch in common readable authority with minimum read/write versions, exact scope, plan digest and frontier. Publish by metadata CAS/quorum after every affected shard provides drain/fence and target-readable checkpoint proof plus retained qualified recovery point. Validate authority, supported profiles and writer epoch before open/rejoin; do not lower minimum via config. Existing wire clients negotiate separately and unrelated stores remain available. Crash after activation before new-format write: stale old binary cannot open live storage for write, but an expressly isolated old recovery target may remain qualified.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L21: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L21: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | L13: W1 cancel and ordering | Review section |
| Resource safety | L15: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L15: literal candidate | Review context |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L1: Query binding, administration schedules and compatibility barriers | Review section |
| Observability | L15: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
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
