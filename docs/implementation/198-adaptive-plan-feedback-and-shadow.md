---
document_id: "SDB-DOC-0532C7EC56D3E3E5185B"
title: "ADI-Q1: tenant-private feedback and shadow comparison"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/198-adaptive-plan-feedback-and-shadow"
contract_level: 3
design_path: "docs/implementation/198-adaptive-plan-feedback-and-shadow.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F52","F74"]
prior_document_sha256: "7776b52ec7385790047070bfd5cf2074e4406e0e92f1811771a5d9f78fa8f003"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f07702f4c062f203da657716380b125a06448fd78c4fcee0f750104f132cd654"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# ADI-Q1: tenant-private feedback and shadow comparison

**Revision 079:** [Comparable trials](../../crates/samueldb-adaptive/src/controllers.contract.md) freeze resource/coldness cohorts and keep failures in evidence; trial success is not promotion authority.

**Revision 048:** [Scoped design refinement](326-r048-adaptive-contract.md); this takes precedence for its named first profiles only.

**Proposed F52/F74 profile.** Optimizer can select equivalent physical plans only; catalog owns statistics, security owns permission, resource owns budgets. Feedback cannot change exact types, data semantics, scope, transactions or isolation. Never route confidential workload metrics to an external model or another tenant.

PlanContext binds tenant, normalized typed logical fingerprint (slots, not values), schema/index/policy/semantics generations, capability and execution profile, planner version. Observation records candidate ID, bucketed costs/cardinality, coarse outcome and sampler epoch only. No raw query text, parameters, keys, rows or user identities. Aggregate within tenant/context under configured cohort minimum, local retention and access rights. Expire/invalidate pending observations when governing scope or policy changes. Default export disabled.

Cold-start baseline is deterministic under pinned stats and fixed rules with stable physical ID tie-break. Missing stats is unknown, not zero. Version deterministic local sampling and aggregate in stable order. A proposal pins candidate/baseline, evidence window, equivalence reason and resource envelope. Rebind candidate through exact planner/security/capability checks before shadow. Shadow only side-effect-free authorized reads without volatile calls, locks, external providers or effects. Run both on the same pinned snapshot, typed arguments and scope. Use isolated low-priority resource grant; skip instead of stealing foreground budget. Compare complete canonical ordered rows or unordered canonical multiset with multiplicity; no raw comparison data leave verifier. Incomplete or cancelled score is not evidence.

If policy/snapshot drifts, drop evidence. Any semantic mismatch quarantines candidate for exact context. Test shuffled plan registry under empty history, tenant-A samples cannot affect tenant B, multiplicity mismatch, mid-shadow authority change, and scheduler refusal leaving foreground unaffected. Cohort telemetry does not substitute for authorization or qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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
