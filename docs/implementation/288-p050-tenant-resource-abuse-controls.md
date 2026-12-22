---
document_id: "SDB-DOC-0C168924E2A4343999B7"
title: "P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/288-p050-tenant-resource-abuse-controls"
contract_level: 3
design_path: "docs/implementation/288-p050-tenant-resource-abuse-controls.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-0C168924E2A4343999B7-F2FAF05352"]
referenced_requirement_ids: ["F02","F23","P050"]
prior_document_sha256: "0944a245ed2dfb2f703b81053fe37023d1dc9f59a9e83d1df992a5ecd1a7679d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bc08424c9c68d1a019d642478a49769d41e3d067582baf235dabb9186063b69c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-0C168924E2A4343999B7-F2FAF05352"],"verification":["TEST-0C168924E2A4343999B7-F2FAF05352"]}}
---

# P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1)

**Revision 045 · candidate design, not an implementation.** [F02](features/F02.md) · [F23](features/F23.md) · [Existing owner contract](../../crates/samueldb-resource/src/admission.contract.md).

## Scope, authority and contract

Global, tenant and session limits apply to reservations before admitting work; one authority atomically charges every affected ancestor or none. Schedule eligible tenant queues by weighted deficit round robin with policy-controlled positive weights and metered resource quanta; within a class preserve admission order, except canceled or currently ineligible requests. Bound store allocations with byte quota as well as step credits. Charge spill and background work to their initiating or explicit system scope; keep configured emergency capacity separate for cleanup and durable decision resolution. Cancellation never revokes capacity needed to settle an uncertain write. Refusals expose caller scope and class, not another tenant's queue or secret resource totals.

## Acceptance evidence

Fixture: a tenant with a saturated memory account cannot borrow another tenant's quota; a runnable request from the latter executes and finally frees its reservation exactly once.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1) | Review section |
| Ownership | L5: Scope, authority and contract | Review section |
| Does not own | L5: Scope, authority and contract | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1) | Review section |
| Security | L7: literal candidate | Review context |
| Errors | L1: P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1) | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Observability | L9: Acceptance evidence | Review section |
| Testing | L9: Acceptance evidence | Review section |
| Acceptance criteria | L9: Acceptance evidence | Review section |
| Traceability | L1: P050 · Tenant fairness and scoped resource refusal (FAIR-ADM1) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-0C168924E2A4343999B7-F2FAF05352 | 9 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–9, Scope, authority and contract; L8: Global, tenant and session limits apply to reservations before admitting work; one authority atomically charges every affected ancestor or none. Schedule eligible tenant queues by weighted deficit round robin with policy-controlled positive weights and metered resource quanta; within a class preserve admission order, except canceled or currently ineligible requests. Bound store allocations with byte quota as well as step credits. Charge spill and background work to their initiating or explicit s […]; existing IDs TEST-0C168924E2A4343999B7-F2FAF05352 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L10–16, Acceptance evidence; L12: Fixture: a tenant with a saturated memory account cannot borrow another tenant's quota; a runnable request from the latter executes and finally frees its reservation exactly once.; existing IDs TEST-0C168924E2A4343999B7-F2FAF05352 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
