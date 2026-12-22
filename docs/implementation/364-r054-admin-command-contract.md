---
document_id: "SDB-DOC-74CCC7F04F9B63577BD0"
title: "Server administration: configuration CAS, principal disable and learner enrollment"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/364-r054-admin-command-contract"
contract_level: 3
design_path: "docs/implementation/364-r054-admin-command-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F23","F26","F30","F56","F75"]
prior_document_sha256: "66df9a7792370acb449dc3135d6c598844e7585006ea926327f0db35d2bc205c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6529191fcb4714ca5c1a17b50ad27f0405f310e1cde361242e334964fd83f1b6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Server administration: configuration CAS, principal disable and learner enrollment

**Revision 054 candidate · F21/F23/F26/F30/F56/F75.** Refines [admin commands](master-subdesigns/M25-administration-command-contract.md), [readiness](297-p069-admin-health-surface.md), [credential purpose](316-r047-security-and-artifact-admission.md), and [membership evidence](315-r047-transaction-recovery-contract.md).

## Live-safe config changes

Accept only typed catalog-registered live-safe tunables in one canonical patch. ApplyConfig binds expected generation, patch digest and scoped operation identity. Validate all values before owner CAS, and publish the entire generation once or none. Provider, wire or durability changes require an explicit restart/migration plan, never hidden staging. Newly admitted work sees new config; existing budget debits stay accounted for until drain; a policy revocation still uses current publication checks. Same operation/digest resolves original, different digest conflicts. Fixture two operators expect generation 7; exactly one patch applies, stale patch changes no fields, lost response resolves generation 8.

## Disable distinct from erasure

DisablePrincipal is separately authorized, takes exact scoped ID and expected principal generation, and commits disabled state and new generation atomically. Existing sessions and dispatch fail generation checks; buffered result release and any transaction decision use existing revocation/commit arbitration. Disable neither erases credentials nor rewrites past outcomes. Earlier receipts still require current independent lookup right. Fixture a stale session with buffered rows loses release after disable; same display name in another tenant is unaffected, and same-key retry returns the original disable receipt.

## AddReplica admits a learner only

Request binds approved node identity, group lineage, expected config generation, policy/placement evidence and operation identity. Stage snapshot and verify complete exact applied-log catchup before reporting ReadyLearner. Enrollment does not grant vote or promote; separate membership command requires exact current placement and admitted quorum rules. Unknown cutover resolves original enrollment; prepublication cancel can discard private stage, postpublication requires authorized retirement. Fixture snapshot at 120 plus entry 122 without 121 never proves caught-up; a qualified learner remains nonvoting.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L11: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L15: literal candidate | Review context |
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
