---
document_id: "SDB-DOC-C6D611D921A27AEEB6A2"
title: "M21: Stewardship, purpose and compliance evidence"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M21-governance-evidence"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M21-governance-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F28"]
prior_document_sha256: "aa81e1dd48351ffe39c6d712b6eaefc7643eabf1362339d74163d1269dbcb06a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6e6b07936879f80e22c767cf24e9c9738ac24d38d2bdae787728e3ab774209b4"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M21: Stewardship, purpose and compliance evidence

**Revision 055:** [Scoped design refinement](../373-r055-transfer-governance-contract.md); applies only to the named candidate profiles.

**Proposed governance profile; no legal compliance certification.** Apply [retention and proofs](../features/F28.md), [ingest and lineage](../13-sync-cdc-and-ingestion.md) and [share scopes](../33-governed-data-sharing.md). Reuse catalog, governance and observability modules; Safe Rust only.

## Inputs and decisions
Stewardship metadata binds tenant, dataset/column scope, catalog epoch, owner role reference, accountable steward, provenance, classification and reviewed effective interval. Ownership is responsibility, not automatic permission. Purpose grants bind approved purpose vocabulary/version, lineage restrictions, approved principal, operation, expiry and destination; user-supplied purpose never grants privileges independently. An evidence report binds named policy control, source proofs/checkpoints, requested scope, measurement window and classified findings (Verified, Missing, Inapplicable, Blocked or Unmeasured).

## Flow and state
Propose owner/grant changes via authorized catalog/policy plan, independently approve if required, then activate at one qualified epoch and revalidate on reads, derivatives, export and purge. Preserve lineage relationships and obligations in derived data; if propagation unknown, reject the action or classify conservatively. Report generation is read-only and redacted; scope catalog, retention, hold, residency, integrity and freshness claims separately. Signed output attests to tested or documented controls at the stated epoch, not legal compliance. Erasure records authorized effects, affected copy classes, residual backup/offline limits and holds without personal payload. Reports can be revoked/expired as circulation policy allows; already delivered plaintext cannot be remotely erased.

## Failures and acceptance
Fail closed on unknown owner policy, unresolved provenance, unsupported purpose or stale evidence presented as current. Change owner without grants and verify no new access. Compare same person under two differently allowed purposes; deny one and ensure masked results/report do not expose rows. Test hold plus queued erasure, missing backup evidence and expired proof, and confirm each yields distinct redacted findings and no misleading compliance success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: M21: Stewardship, purpose and compliance evidence | Review section |
| Scope | L5: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L5: literal candidate | Review context |
| Algorithms | L14: literal candidate | Review context |
| State management | L10: Flow and state | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L13: Failures and acceptance | Review section |
| Reliability | L13: Failures and acceptance | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L5: literal candidate | Review context |
| Observability | L1: M21: Stewardship, purpose and compliance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L1: M21: Stewardship, purpose and compliance evidence | Review section |
| Testing | L1: M21: Stewardship, purpose and compliance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L1: M21: Stewardship, purpose and compliance evidence | Review section |
| Traceability | L8: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L13: Failures and acceptance | Review section |
| Open issues | L8: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, M21: Stewardship, purpose and compliance evidence; L6: **Proposed governance profile; no legal compliance certification.** Apply [retention and proofs](../features/F28.md), [ingest and lineage](../13-sync-cdc-and-ingestion.md) and [share scopes](../33-governed-data-sharing.md). Reuse catalog, governance and observability modules; Safe Rust only. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L14–17, Failures and acceptance; L15: Fail closed on unknown owner policy, unresolved provenance, unsupported purpose or stale evidence presented as current. Change owner without grants and verify no new access. Compare same person under two differently allowed purposes; deny one and ensure masked results/report do not expose rows. Test hold plus queued erasure, missing backup evidence and expired proof, and confirm each yields distinct redacted findings and no misleading compliance success. | Review applicability and completeness |
| Acceptance evidence | L14–17, Failures and acceptance; L15: Fail closed on unknown owner policy, unresolved provenance, unsupported purpose or stale evidence presented as current. Change owner without grants and verify no new access. Compare same person under two differently allowed purposes; deny one and ensure masked results/report do not expose rows. Test hold plus queued erasure, missing backup evidence and expired proof, and confirm each yields distinct redacted findings and no misleading compliance success. | Review applicability and completeness |

Open evidence-location review: requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
