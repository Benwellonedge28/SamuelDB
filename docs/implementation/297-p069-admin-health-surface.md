---
document_id: "SDB-DOC-DE07F87D2ED41D41D589"
title: "P069 · Profile-aware administrative health (ADMIN-HEALTH1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/297-p069-admin-health-surface"
contract_level: 3
design_path: "docs/implementation/297-p069-admin-health-surface.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-DE07F87D2ED41D41D589-EF2CBE70A6"]
referenced_requirement_ids: ["F26","F30","P069"]
prior_document_sha256: "f7913dce2d727bd3d8ac5f93ca740133a30717eed9d2a495087ca863d4af154a"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "edc7c95bfa94088f1f0c658282eb90727283f36b0ece8588cd5a926ef0f2a8e2"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-DE07F87D2ED41D41D589-EF2CBE70A6"],"verification":["TEST-DE07F87D2ED41D41D589-EF2CBE70A6"]}}
---

# P069 · Profile-aware administrative health (ADMIN-HEALTH1)

**Revision 057:** [Scoped design refinement](386-r057-cluster-operator-contract.md); applies only to the named candidate profiles.

**Revision 054:** [Scoped design refinement](364-r054-admin-command-contract.md); applies only to the named candidate profiles.

**Revision 045 · candidate design, not an implementation.** [F26](features/F26.md) · [F30](features/F30.md) · [Existing owner contract](../../crates/samueldb-observability/src/health.contract.md).

## Scope, authority and contract

Liveness checks supervisor responsiveness only. Authenticated readiness takes a named profile and one captured configuration generation; body gives version, profile, generation, state and authorized checks. Return ready (200) only on fresh mandatory evidence; otherwise 503 with disabled (no probes started), blocked (scoped stable reason), or unknown (incomplete evidence). Hidden or invalid profile uses shared admission. Readiness evidence is keyed by deployment, profile and generation; old evidence does not survive a policy change. Optional dependency failures may show degraded details without overriding mandatory failure. Readiness probes are bounded, nonmutating and redact topology secrets.

## Acceptance evidence

Fixture: disable a provider at generation 9 and invalidate ready from 8; enable at 10 and see unknown until checks run, then blocked on quorum refusal, while liveness stays healthy.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | L15: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | L11: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DE07F87D2ED41D41D589-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: Liveness checks supervisor responsiveness only. Authenticated readiness takes a named profile and one captured configuration generation; body gives version, profile, generation, state and authorized checks. Return ready (200) only on fresh mandatory evidence; otherwise 503 with disabled (no probes started), blocked (scoped stable reason), or unknown (incomplete evidence). Hidden or invalid profile uses shared admission. Readiness evidence is keyed by deployment, profile and generation; old evide […]; existing IDs TEST-DE07F87D2ED41D41D589-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: disable a provider at generation 9 and invalidate ready from 8; enable at 10 and see unknown until checks run, then blocked on quorum refusal, while liveness stays healthy.; existing IDs TEST-DE07F87D2ED41D41D589-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
