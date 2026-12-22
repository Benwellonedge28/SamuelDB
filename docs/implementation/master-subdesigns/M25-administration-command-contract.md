---
document_id: "SDB-DOC-AA3A0C9D6446983D001D"
title: "M25: Administration and maintenance command authority"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M25-administration-command-contract"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M25-administration-command-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-AA3A0C9D6446983D001D-E1F46BF1B7"]
referenced_requirement_ids: []
prior_document_sha256: "98a85fca6ee19300fbdbae90eb89efa8eaa5283fc1e7790964efef17adfa71fd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6d7abd4544647e53f2b9f30c22936a93828f8c5ae53fc33cf2e6aa19d6bc63de"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-AA3A0C9D6446983D001D-E1F46BF1B7"]}}
---

# M25: Administration and maintenance command authority

**Revision 054:** [Scoped design refinement](../364-r054-admin-command-contract.md); applies only to the named candidate profiles.

**Revision 047:** [Scoped design refinement](../317-r047-query-wire-evolution.md); this takes precedence for its named first profiles only.

**Design supplement; gates inherited from each subsystem.** Reuse existing CLI, server/admin and operator plan contracts, not filesystem shortcuts. See [operations](../11-backup-migration-ops.md), [wire/admin](../10-wire-sdk-and-studio.md) and [administration baseline](../../operations/ADMINISTRATION.md). Safe Rust only.

## Interfaces and state
AdminCommand binds authenticated scope, operation type, resource IDs, expected catalog/policy/topology and effect classification, precondition digest, approval reference where needed, replay identity and resource budget. Effective command lists creation/config, identity/roles/grants, schema/index/DDL, backup/restore, replicas/cluster, capacity/diagnostics, maintenance and upgrades. Report uses redacted read-only plan or effect receipt with named authority, eligibility and outcome. State Draft → ReadOnlyPreview → Authorized → Executing → Verified/Failed/Unknown; destructive actions require scoped approval and tested relevant recovery before admission.

## Flow
Use role and purpose checks at preview and execute, then route to owner, never direct disk writes or ad hoc user impersonation. Creation qualifies permissions/host and obtains valid writer lifecycle. Config updates validate compatibility before activating; changes to role/grant invalidate stale scope. DDL and indexes publish through catalog/transaction; backup/restore and promotion use separate evidence and fence. Cluster actions remain quorum/epoch controlled. Capacity uses safe measurements, not provisioning by implication. A maintenance job consumes scoped resource grants, records schedule identity and checks pins/holds and current policy before each mutation. Upgrade requires separate staged plan and explicit rollback proof. On unknown ACK resolve the same receipt, not duplicate action.

## Acceptance
Attempt management of a user or role under read-only admin; deny with safe reason. Change catalog/topology between plan and approval and verify stale plan cannot execute. Simulate storage pressure with a pinned reader and verify scheduled compact stops. Verify restore preview shows no actual mutation and clone promotion requires distinct authorized evidence. Lose receipt for admin execution and observe one resolved effect only.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L1: M25: Administration and maintenance command authority | Review section |
| Does not own | L1: M25: Administration and maintenance command authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L7: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Architecture | L7: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Interfaces and state | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: Interfaces and state | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L10: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L10: literal candidate | Review context |
| Persistence | L16: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L10: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Interoperability | L9: Interfaces and state | Review section |
| Compliance | L7: literal candidate | Review context |
| Testing | L15: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L15: Acceptance | Review section |
| Traceability | L13: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-AA3A0C9D6446983D001D-E1F46BF1B7 | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–12, Interfaces and state; L11: AdminCommand binds authenticated scope, operation type, resource IDs, expected catalog/policy/topology and effect classification, precondition digest, approval reference where needed, replay identity and resource budget. Effective command lists creation/config, identity/roles/grants, schema/index/DDL, backup/restore, replicas/cluster, capacity/diagnostics, maintenance and upgrades. Report uses redacted read-only plan or effect receipt with named authority, eligibility and outcome. State Draft →  […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–19, Acceptance; L17: Attempt management of a user or role under read-only admin; deny with safe reason. Change catalog/topology between plan and approval and verify stale plan cannot execute. Simulate storage pressure with a pinned reader and verify scheduled compact stops. Verify restore preview shows no actual mutation and clone promotion requires distinct authorized evidence. Lose receipt for admin execution and observe one resolved effect only.; existing IDs TEST-AA3A0C9D6446983D001D-E1F46BF1B7 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
