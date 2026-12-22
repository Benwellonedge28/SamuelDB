---
document_id: "SDB-DOC-DEA2F0A136A0DD852E9E"
title: "Branchable data, isolated simulations and reviewed merges"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/28-branch-snapshots-what-if"
contract_level: 3
design_path: "docs/implementation/28-branch-snapshots-what-if.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F65"]
prior_document_sha256: "7e354c72395136c7976aef9f8b62915653f3301d5d22d46b21de878c7836329f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8ced1841f81e54a8c61f1e1a9a5e5ffa45b1313e30cd36b2bd30b4af3235babd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Branchable data, isolated simulations and reviewed merges
**Feature F65. Gate G6.** Revision 005 already provides snapshots, catalog migrations and fenced imports. This feature turns a qualified snapshot into an isolated, writable workspace for what-if work, tests and migration rehearsal. A branch is not an offline replica, not a backup, and never a second writer to the parent namespace. Use [MVCC and local commits](04-wal-and-local-commit.md), [catalog evolution](06-catalog-schema-and-constraints.md) and [P1 storage/key custody](09-security-and-crypto-profile.md).

## Identity, ownership and lifecycle
BranchDescriptor = tenant/scope, branch ID, parent domain + immutable base frontier, base catalog and authorization epochs, origin mapping, writer incarnation, state, retention lease, captured external-reference policy, allowed operations, classification and quota. Branch writes use a fresh transaction domain, writer fence and P1 key namespace, with branch-only receipts. Same physical base blocks can be shared only when owner, encryption scope, residency and immutable retention semantics permit; otherwise create verified qualified copy. An exported branch retains branch-origin evidence, never parent authority. Never execute change feeds, payments, webhooks or environment-side automation from a simulation by default. Branch receipts are tagged non-production; the parent cannot accept them as parent log decisions.

CreateBranch requires an authorized immutable base, grant and bounded retention. Lifecycle: Planned → Copy/Pin → Validate → Ready → FrozenForMerge or Quarantined → Applied/Closed. Writes while Frozen reject. Parent updates continue independently while branch is open. Deleting a branch first revokes active branch authority, then drains/retains pins as policy requires; parent content persists. Branch expiration blocks writes and reports whether an authorized export exists, never silently merges. Cross-tenant fork is not supported in first profile.

## Merge contract
PlanMerge(branch, frozen_branch_head, expected_parent_head, scopes) returns deterministic three-way changes and conflicts using stable object/field IDs, base versions, typed value equality and schema/profile fingerprints. Detect modify/modify, delete/modify, unique-key and referential conflicts, downgrade in accessibility or retention, structurally incompatible DDL, and lost source data. Default eligible fast path: untouched parent object, same schema/policy scope, independent writes, no exit of branch authority. Automatic last-write-wins is prohibited. Where a resolver is permitted, it receives explicit base/parent/branch values and outputs reviewed typed changes; discarded branch evidence remains auditable. Privileged or financially authoritative rows need application-approved domain operations rather than replaying branch effects as ledger postings.

ApplyMerge receives plan digest, expected parent frontier, authenticated authority and scoped idempotency key. Revalidate parent/catalog/policy and every named constraint; any stale parent or altered digest yields MergePlanStale, not best-effort application. Publish a bounded merge in one ordinary transaction with provenance linking branch and base positions. Larger merges use staged validated publish or documented resumable batches with no all-or-nothing claim. Re-applying known receipt returns same outcome. Parent audit records the new parent commit rather than inheriting branch receipts.

**Acceptance A-65:** start synthetic alternative Book branches, show parent unchanged during what-if operations, merge independently updated keys, reject competing changes and FK/unique conflict, refuse deleted/policy-revoked base, test branches and backup pins during compaction and check fresh writer/crypto identity after branch copy. Confirm simulation never invokes external effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L2: literal candidate | Review context |
| Ownership | L4: Identity, ownership and lifecycle | Review section |
| Does not own | L2: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L2: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L2: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L2: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L2: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L2: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | L14: literal candidate | Review context |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L5–9, Identity, ownership and lifecycle; L6: BranchDescriptor = tenant/scope, branch ID, parent domain + immutable base frontier, base catalog and authorization epochs, origin mapping, writer incarnation, state, retention lease, captured external-reference policy, allowed operations, classification and quota. Branch writes use a fresh transaction domain, writer fence and P1 key namespace, with branch-only receipts. Same physical base blocks can be shared only when owner, encryption scope, residency and immutable retention semantics permit; […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L5–9, Identity, ownership and lifecycle; L6: BranchDescriptor = tenant/scope, branch ID, parent domain + immutable base frontier, base catalog and authorization epochs, origin mapping, writer incarnation, state, retention lease, captured external-reference policy, allowed operations, classification and quota. Branch writes use a fresh transaction domain, writer fence and P1 key namespace, with branch-only receipts. Same physical base blocks can be shared only when owner, encryption scope, residency and immutable retention semantics permit; […] | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
