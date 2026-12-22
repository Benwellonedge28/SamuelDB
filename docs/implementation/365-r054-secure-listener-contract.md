---
document_id: "SDB-DOC-78EB7A105FBD4CB9A1B8"
title: "Embedded and W1 credential audiences after authentication"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/365-r054-secure-listener-contract"
contract_level: 3
design_path: "docs/implementation/365-r054-secure-listener-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F23","F24","F26"]
prior_document_sha256: "9a1b2d4cfeff80091011a178763b980fe0c41fbad1a8c4ff26c57fa7593d6a5a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0510bfb9401e8e3ea74428f59c6ee2c4db9344d56058ed915622a58e8578e716"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Embedded and W1 credential audiences after authentication

**Revision 054 defensive candidate · F21/F23/F24/F26.** Refines [authenticated binding](185-w1-authenticated-session-binding.md), [auth policy](172-auth1-permission-and-policy-decision.md), [secrets custody](master-subdesigns/M20-secrets-custody-and-admission.md) and [preauth scopes](348-r051-tenant-extension-boundaries.md). Does not enable a new transport or cipher.

## No borrowing trust across interfaces

Select exact EmbeddedHost or W1Server profile. Embedded requires host-verified injected typed principal envelope for StoreID/tenant/config and current issuance generation. Never derive an operator from environment, file ownership or CLI arguments, or treat embedded as fallback when W1 is unavailable. W1 requires qualified current transport security and session evidence binding listener audience to the intended instance and tenant; absent qualification refuses before application dispatch. Security maps this evidence to principal and independently evaluates object/action rights. A client transport credential does not imply admin capability. Distinct administrator and workload audiences are not interchangeable; pooled or retried work never inherits another context.

## Rotate auth independently of storage custody

A successful authorized authentication configuration transition advances the applicable issuance/policy generation. After queued dispatch check current expiry and generation at existing commit and result publication fences, not just at session open. Unavailable epoch authority fails closed. An already committed effect remains committed and is independently resolvable with authorized original identity. Retiring auth credentials does not rotate file keys; P1R1 custody remains independent.

Fixtures: rotate during a queued item so stale generation cannot reach final write/result, but an earlier committed item resolves unchanged. Reuse same display credential/object name across different tenants or admin/workload audiences: scope-safe refusal with no alternate mode; authorized correct bindings still work.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: No borrowing trust across interfaces | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: No borrowing trust across interfaces | Review section |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Scope/interface | L6–9, No borrowing trust across interfaces; L8: Select exact EmbeddedHost or W1Server profile. Embedded requires host-verified injected typed principal envelope for StoreID/tenant/config and current issuance generation. Never derive an operator from environment, file ownership or CLI arguments, or treat embedded as fallback when W1 is unavailable. W1 requires qualified current transport security and session evidence binding listener audience to the intended instance and tenant; absent qualification refuses before application dispatch. Securit […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
