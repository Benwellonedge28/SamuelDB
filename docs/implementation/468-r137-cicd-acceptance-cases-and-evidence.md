---
document_id: "SDB-DOC-A93593F4A9B5B1F7E4A1"
title: "SamuelDB · CI/CD acceptance cases and evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/468-r137-cicd-acceptance-cases-and-evidence"
contract_level: 3
design_path: "docs/implementation/468-r137-cicd-acceptance-cases-and-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022","SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "a7cb2af1ee9e75b8bd705be8995cba8eb055253b5daa67478f5a508a8ca305a3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "377e73155ebbba110e30936bef49655ac4c70b7d452bd2eaffbef53eeec55021"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · CI/CD acceptance cases and evidence

**Revision 137 · design only.** The package now has 128 paired acceptance cases covering all Revision 136 requirements, plus eight cross-workflow integration cases. The cases are specifications. GitHub Actions and engine execution remain **NotRun**. No pipeline, deployment destination, or production authority is enabled.

Use the [GitHub workflow topology](../ci-cd/PIPELINE.md) for job and merge ownership. Use the [evidence contract and cross-workflow cases](../ci-cd/ACCEPTANCE.md) to see which records can count as proof and how a future reviewer prevents results from crossing tuple, trust, or authority boundaries. The [128 original CI/CD requirements](467-r136-github-workflows-and-cicd-contracts.md) and [669 Rust worksheets](466-r135-complete-implementation-evidence-index.md) are unchanged.

## Exact requirement-to-case map

| Requirement | Fixture, expected outcomes and evidence |
|---|---|
| [VAL-001](../ci-cd/VALIDATION.md#val-001) | [CASE-VAL-001](../ci-cd/VALIDATION-CASES.md#case-val-001) |
| [VAL-002](../ci-cd/VALIDATION.md#val-002) | [CASE-VAL-002](../ci-cd/VALIDATION-CASES.md#case-val-002) |
| [VAL-003](../ci-cd/VALIDATION.md#val-003) | [CASE-VAL-003](../ci-cd/VALIDATION-CASES.md#case-val-003) |
| [VAL-004](../ci-cd/VALIDATION.md#val-004) | [CASE-VAL-004](../ci-cd/VALIDATION-CASES.md#case-val-004) |
| [VAL-005](../ci-cd/VALIDATION.md#val-005) | [CASE-VAL-005](../ci-cd/VALIDATION-CASES.md#case-val-005) |
| [VAL-006](../ci-cd/VALIDATION.md#val-006) | [CASE-VAL-006](../ci-cd/VALIDATION-CASES.md#case-val-006) |
| [VAL-007](../ci-cd/VALIDATION.md#val-007) | [CASE-VAL-007](../ci-cd/VALIDATION-CASES.md#case-val-007) |
| [VAL-008](../ci-cd/VALIDATION.md#val-008) | [CASE-VAL-008](../ci-cd/VALIDATION-CASES.md#case-val-008) |
| [VAL-009](../ci-cd/VALIDATION.md#val-009) | [CASE-VAL-009](../ci-cd/VALIDATION-CASES.md#case-val-009) |
| [VAL-010](../ci-cd/VALIDATION.md#val-010) | [CASE-VAL-010](../ci-cd/VALIDATION-CASES.md#case-val-010) |
| [VAL-011](../ci-cd/VALIDATION.md#val-011) | [CASE-VAL-011](../ci-cd/VALIDATION-CASES.md#case-val-011) |
| [VAL-012](../ci-cd/VALIDATION.md#val-012) | [CASE-VAL-012](../ci-cd/VALIDATION-CASES.md#case-val-012) |
| [VAL-013](../ci-cd/VALIDATION.md#val-013) | [CASE-VAL-013](../ci-cd/VALIDATION-CASES.md#case-val-013) |
| [VAL-014](../ci-cd/VALIDATION.md#val-014) | [CASE-VAL-014](../ci-cd/VALIDATION-CASES.md#case-val-014) |
| [VAL-015](../ci-cd/VALIDATION.md#val-015) | [CASE-VAL-015](../ci-cd/VALIDATION-CASES.md#case-val-015) |
| [VAL-016](../ci-cd/VALIDATION.md#val-016) | [CASE-VAL-016](../ci-cd/VALIDATION-CASES.md#case-val-016) |
| [VAL-017](../ci-cd/VALIDATION.md#val-017) | [CASE-VAL-017](../ci-cd/VALIDATION-CASES.md#case-val-017) |
| [VAL-018](../ci-cd/VALIDATION.md#val-018) | [CASE-VAL-018](../ci-cd/VALIDATION-CASES.md#case-val-018) |
| [VAL-019](../ci-cd/VALIDATION.md#val-019) | [CASE-VAL-019](../ci-cd/VALIDATION-CASES.md#case-val-019) |
| [VAL-020](../ci-cd/VALIDATION.md#val-020) | [CASE-VAL-020](../ci-cd/VALIDATION-CASES.md#case-val-020) |
| [VAL-021](../ci-cd/VALIDATION.md#val-021) | [CASE-VAL-021](../ci-cd/VALIDATION-CASES.md#case-val-021) |
| [VAL-022](../ci-cd/VALIDATION.md#val-022) | [CASE-VAL-022](../ci-cd/VALIDATION-CASES.md#case-val-022) |
| [VAL-023](../ci-cd/VALIDATION.md#val-023) | [CASE-VAL-023](../ci-cd/VALIDATION-CASES.md#case-val-023) |
| [BLD-001](../ci-cd/BUILD.md#bld-001) | [CASE-BLD-001](../ci-cd/BUILD-CASES.md#case-bld-001) |
| [BLD-002](../ci-cd/BUILD.md#bld-002) | [CASE-BLD-002](../ci-cd/BUILD-CASES.md#case-bld-002) |
| [BLD-003](../ci-cd/BUILD.md#bld-003) | [CASE-BLD-003](../ci-cd/BUILD-CASES.md#case-bld-003) |
| [BLD-004](../ci-cd/BUILD.md#bld-004) | [CASE-BLD-004](../ci-cd/BUILD-CASES.md#case-bld-004) |
| [BLD-005](../ci-cd/BUILD.md#bld-005) | [CASE-BLD-005](../ci-cd/BUILD-CASES.md#case-bld-005) |
| [BLD-006](../ci-cd/BUILD.md#bld-006) | [CASE-BLD-006](../ci-cd/BUILD-CASES.md#case-bld-006) |
| [BLD-007](../ci-cd/BUILD.md#bld-007) | [CASE-BLD-007](../ci-cd/BUILD-CASES.md#case-bld-007) |
| [BLD-008](../ci-cd/BUILD.md#bld-008) | [CASE-BLD-008](../ci-cd/BUILD-CASES.md#case-bld-008) |
| [BLD-009](../ci-cd/BUILD.md#bld-009) | [CASE-BLD-009](../ci-cd/BUILD-CASES.md#case-bld-009) |
| [BLD-010](../ci-cd/BUILD.md#bld-010) | [CASE-BLD-010](../ci-cd/BUILD-CASES.md#case-bld-010) |
| [BLD-011](../ci-cd/BUILD.md#bld-011) | [CASE-BLD-011](../ci-cd/BUILD-CASES.md#case-bld-011) |
| [BLD-012](../ci-cd/BUILD.md#bld-012) | [CASE-BLD-012](../ci-cd/BUILD-CASES.md#case-bld-012) |
| [BLD-013](../ci-cd/BUILD.md#bld-013) | [CASE-BLD-013](../ci-cd/BUILD-CASES.md#case-bld-013) |
| [BLD-014](../ci-cd/BUILD.md#bld-014) | [CASE-BLD-014](../ci-cd/BUILD-CASES.md#case-bld-014) |
| [BLD-015](../ci-cd/BUILD.md#bld-015) | [CASE-BLD-015](../ci-cd/BUILD-CASES.md#case-bld-015) |
| [BLD-016](../ci-cd/BUILD.md#bld-016) | [CASE-BLD-016](../ci-cd/BUILD-CASES.md#case-bld-016) |
| [BLD-017](../ci-cd/BUILD.md#bld-017) | [CASE-BLD-017](../ci-cd/BUILD-CASES.md#case-bld-017) |
| [BLD-018](../ci-cd/BUILD.md#bld-018) | [CASE-BLD-018](../ci-cd/BUILD-CASES.md#case-bld-018) |
| [BLD-019](../ci-cd/BUILD.md#bld-019) | [CASE-BLD-019](../ci-cd/BUILD-CASES.md#case-bld-019) |
| [BLD-020](../ci-cd/BUILD.md#bld-020) | [CASE-BLD-020](../ci-cd/BUILD-CASES.md#case-bld-020) |
| [BLD-021](../ci-cd/BUILD.md#bld-021) | [CASE-BLD-021](../ci-cd/BUILD-CASES.md#case-bld-021) |
| [BLD-022](../ci-cd/BUILD.md#bld-022) | [CASE-BLD-022](../ci-cd/BUILD-CASES.md#case-bld-022) |
| [SEC-001](../ci-cd/SECURITY.md#sec-001) | [CASE-SEC-001](../ci-cd/SECURITY-CASES.md#case-sec-001) |
| [SEC-002](../ci-cd/SECURITY.md#sec-002) | [CASE-SEC-002](../ci-cd/SECURITY-CASES.md#case-sec-002) |
| [SEC-003](../ci-cd/SECURITY.md#sec-003) | [CASE-SEC-003](../ci-cd/SECURITY-CASES.md#case-sec-003) |
| [SEC-004](../ci-cd/SECURITY.md#sec-004) | [CASE-SEC-004](../ci-cd/SECURITY-CASES.md#case-sec-004) |
| [SEC-005](../ci-cd/SECURITY.md#sec-005) | [CASE-SEC-005](../ci-cd/SECURITY-CASES.md#case-sec-005) |
| [SEC-006](../ci-cd/SECURITY.md#sec-006) | [CASE-SEC-006](../ci-cd/SECURITY-CASES.md#case-sec-006) |
| [SEC-007](../ci-cd/SECURITY.md#sec-007) | [CASE-SEC-007](../ci-cd/SECURITY-CASES.md#case-sec-007) |
| [SEC-008](../ci-cd/SECURITY.md#sec-008) | [CASE-SEC-008](../ci-cd/SECURITY-CASES.md#case-sec-008) |
| [SEC-009](../ci-cd/SECURITY.md#sec-009) | [CASE-SEC-009](../ci-cd/SECURITY-CASES.md#case-sec-009) |
| [SEC-010](../ci-cd/SECURITY.md#sec-010) | [CASE-SEC-010](../ci-cd/SECURITY-CASES.md#case-sec-010) |
| [SEC-011](../ci-cd/SECURITY.md#sec-011) | [CASE-SEC-011](../ci-cd/SECURITY-CASES.md#case-sec-011) |
| [SEC-012](../ci-cd/SECURITY.md#sec-012) | [CASE-SEC-012](../ci-cd/SECURITY-CASES.md#case-sec-012) |
| [SEC-013](../ci-cd/SECURITY.md#sec-013) | [CASE-SEC-013](../ci-cd/SECURITY-CASES.md#case-sec-013) |
| [SEC-014](../ci-cd/SECURITY.md#sec-014) | [CASE-SEC-014](../ci-cd/SECURITY-CASES.md#case-sec-014) |
| [SEC-015](../ci-cd/SECURITY.md#sec-015) | [CASE-SEC-015](../ci-cd/SECURITY-CASES.md#case-sec-015) |
| [SEC-016](../ci-cd/SECURITY.md#sec-016) | [CASE-SEC-016](../ci-cd/SECURITY-CASES.md#case-sec-016) |
| [SEC-017](../ci-cd/SECURITY.md#sec-017) | [CASE-SEC-017](../ci-cd/SECURITY-CASES.md#case-sec-017) |
| [SEC-018](../ci-cd/SECURITY.md#sec-018) | [CASE-SEC-018](../ci-cd/SECURITY-CASES.md#case-sec-018) |
| [SEC-019](../ci-cd/SECURITY.md#sec-019) | [CASE-SEC-019](../ci-cd/SECURITY-CASES.md#case-sec-019) |
| [SEC-020](../ci-cd/SECURITY.md#sec-020) | [CASE-SEC-020](../ci-cd/SECURITY-CASES.md#case-sec-020) |
| [SEC-021](../ci-cd/SECURITY.md#sec-021) | [CASE-SEC-021](../ci-cd/SECURITY-CASES.md#case-sec-021) |
| [CFM-001](../ci-cd/CONFORMANCE.md#cfm-001) | [CASE-CFM-001](../ci-cd/CONFORMANCE-CASES.md#case-cfm-001) |
| [CFM-002](../ci-cd/CONFORMANCE.md#cfm-002) | [CASE-CFM-002](../ci-cd/CONFORMANCE-CASES.md#case-cfm-002) |
| [CFM-003](../ci-cd/CONFORMANCE.md#cfm-003) | [CASE-CFM-003](../ci-cd/CONFORMANCE-CASES.md#case-cfm-003) |
| [CFM-004](../ci-cd/CONFORMANCE.md#cfm-004) | [CASE-CFM-004](../ci-cd/CONFORMANCE-CASES.md#case-cfm-004) |
| [CFM-005](../ci-cd/CONFORMANCE.md#cfm-005) | [CASE-CFM-005](../ci-cd/CONFORMANCE-CASES.md#case-cfm-005) |
| [CFM-006](../ci-cd/CONFORMANCE.md#cfm-006) | [CASE-CFM-006](../ci-cd/CONFORMANCE-CASES.md#case-cfm-006) |
| [CFM-007](../ci-cd/CONFORMANCE.md#cfm-007) | [CASE-CFM-007](../ci-cd/CONFORMANCE-CASES.md#case-cfm-007) |
| [CFM-008](../ci-cd/CONFORMANCE.md#cfm-008) | [CASE-CFM-008](../ci-cd/CONFORMANCE-CASES.md#case-cfm-008) |
| [CFM-009](../ci-cd/CONFORMANCE.md#cfm-009) | [CASE-CFM-009](../ci-cd/CONFORMANCE-CASES.md#case-cfm-009) |
| [CFM-010](../ci-cd/CONFORMANCE.md#cfm-010) | [CASE-CFM-010](../ci-cd/CONFORMANCE-CASES.md#case-cfm-010) |
| [CFM-011](../ci-cd/CONFORMANCE.md#cfm-011) | [CASE-CFM-011](../ci-cd/CONFORMANCE-CASES.md#case-cfm-011) |
| [CFM-012](../ci-cd/CONFORMANCE.md#cfm-012) | [CASE-CFM-012](../ci-cd/CONFORMANCE-CASES.md#case-cfm-012) |
| [CFM-013](../ci-cd/CONFORMANCE.md#cfm-013) | [CASE-CFM-013](../ci-cd/CONFORMANCE-CASES.md#case-cfm-013) |
| [CFM-014](../ci-cd/CONFORMANCE.md#cfm-014) | [CASE-CFM-014](../ci-cd/CONFORMANCE-CASES.md#case-cfm-014) |
| [CFM-015](../ci-cd/CONFORMANCE.md#cfm-015) | [CASE-CFM-015](../ci-cd/CONFORMANCE-CASES.md#case-cfm-015) |
| [CFM-016](../ci-cd/CONFORMANCE.md#cfm-016) | [CASE-CFM-016](../ci-cd/CONFORMANCE-CASES.md#case-cfm-016) |
| [CFM-017](../ci-cd/CONFORMANCE.md#cfm-017) | [CASE-CFM-017](../ci-cd/CONFORMANCE-CASES.md#case-cfm-017) |
| [CFM-018](../ci-cd/CONFORMANCE.md#cfm-018) | [CASE-CFM-018](../ci-cd/CONFORMANCE-CASES.md#case-cfm-018) |
| [REL-001](../ci-cd/RELEASE.md#rel-001) | [CASE-REL-001](../ci-cd/RELEASE-CASES.md#case-rel-001) |
| [REL-002](../ci-cd/RELEASE.md#rel-002) | [CASE-REL-002](../ci-cd/RELEASE-CASES.md#case-rel-002) |
| [REL-003](../ci-cd/RELEASE.md#rel-003) | [CASE-REL-003](../ci-cd/RELEASE-CASES.md#case-rel-003) |
| [REL-004](../ci-cd/RELEASE.md#rel-004) | [CASE-REL-004](../ci-cd/RELEASE-CASES.md#case-rel-004) |
| [REL-005](../ci-cd/RELEASE.md#rel-005) | [CASE-REL-005](../ci-cd/RELEASE-CASES.md#case-rel-005) |
| [REL-006](../ci-cd/RELEASE.md#rel-006) | [CASE-REL-006](../ci-cd/RELEASE-CASES.md#case-rel-006) |
| [REL-007](../ci-cd/RELEASE.md#rel-007) | [CASE-REL-007](../ci-cd/RELEASE-CASES.md#case-rel-007) |
| [REL-008](../ci-cd/RELEASE.md#rel-008) | [CASE-REL-008](../ci-cd/RELEASE-CASES.md#case-rel-008) |
| [REL-009](../ci-cd/RELEASE.md#rel-009) | [CASE-REL-009](../ci-cd/RELEASE-CASES.md#case-rel-009) |
| [REL-010](../ci-cd/RELEASE.md#rel-010) | [CASE-REL-010](../ci-cd/RELEASE-CASES.md#case-rel-010) |
| [REL-011](../ci-cd/RELEASE.md#rel-011) | [CASE-REL-011](../ci-cd/RELEASE-CASES.md#case-rel-011) |
| [REL-012](../ci-cd/RELEASE.md#rel-012) | [CASE-REL-012](../ci-cd/RELEASE-CASES.md#case-rel-012) |
| [REL-013](../ci-cd/RELEASE.md#rel-013) | [CASE-REL-013](../ci-cd/RELEASE-CASES.md#case-rel-013) |
| [REL-014](../ci-cd/RELEASE.md#rel-014) | [CASE-REL-014](../ci-cd/RELEASE-CASES.md#case-rel-014) |
| [REL-015](../ci-cd/RELEASE.md#rel-015) | [CASE-REL-015](../ci-cd/RELEASE-CASES.md#case-rel-015) |
| [REL-016](../ci-cd/RELEASE.md#rel-016) | [CASE-REL-016](../ci-cd/RELEASE-CASES.md#case-rel-016) |
| [REL-017](../ci-cd/RELEASE.md#rel-017) | [CASE-REL-017](../ci-cd/RELEASE-CASES.md#case-rel-017) |
| [REL-018](../ci-cd/RELEASE.md#rel-018) | [CASE-REL-018](../ci-cd/RELEASE-CASES.md#case-rel-018) |
| [REL-019](../ci-cd/RELEASE.md#rel-019) | [CASE-REL-019](../ci-cd/RELEASE-CASES.md#case-rel-019) |
| [REL-020](../ci-cd/RELEASE.md#rel-020) | [CASE-REL-020](../ci-cd/RELEASE-CASES.md#case-rel-020) |
| [REL-021](../ci-cd/RELEASE.md#rel-021) | [CASE-REL-021](../ci-cd/RELEASE-CASES.md#case-rel-021) |
| [REL-022](../ci-cd/RELEASE.md#rel-022) | [CASE-REL-022](../ci-cd/RELEASE-CASES.md#case-rel-022) |
| [DEP-001](../ci-cd/DEPLOY.md#dep-001) | [CASE-DEP-001](../ci-cd/DEPLOY-CASES.md#case-dep-001) |
| [DEP-002](../ci-cd/DEPLOY.md#dep-002) | [CASE-DEP-002](../ci-cd/DEPLOY-CASES.md#case-dep-002) |
| [DEP-003](../ci-cd/DEPLOY.md#dep-003) | [CASE-DEP-003](../ci-cd/DEPLOY-CASES.md#case-dep-003) |
| [DEP-004](../ci-cd/DEPLOY.md#dep-004) | [CASE-DEP-004](../ci-cd/DEPLOY-CASES.md#case-dep-004) |
| [DEP-005](../ci-cd/DEPLOY.md#dep-005) | [CASE-DEP-005](../ci-cd/DEPLOY-CASES.md#case-dep-005) |
| [DEP-006](../ci-cd/DEPLOY.md#dep-006) | [CASE-DEP-006](../ci-cd/DEPLOY-CASES.md#case-dep-006) |
| [DEP-007](../ci-cd/DEPLOY.md#dep-007) | [CASE-DEP-007](../ci-cd/DEPLOY-CASES.md#case-dep-007) |
| [DEP-008](../ci-cd/DEPLOY.md#dep-008) | [CASE-DEP-008](../ci-cd/DEPLOY-CASES.md#case-dep-008) |
| [DEP-009](../ci-cd/DEPLOY.md#dep-009) | [CASE-DEP-009](../ci-cd/DEPLOY-CASES.md#case-dep-009) |
| [DEP-010](../ci-cd/DEPLOY.md#dep-010) | [CASE-DEP-010](../ci-cd/DEPLOY-CASES.md#case-dep-010) |
| [DEP-011](../ci-cd/DEPLOY.md#dep-011) | [CASE-DEP-011](../ci-cd/DEPLOY-CASES.md#case-dep-011) |
| [DEP-012](../ci-cd/DEPLOY.md#dep-012) | [CASE-DEP-012](../ci-cd/DEPLOY-CASES.md#case-dep-012) |
| [DEP-013](../ci-cd/DEPLOY.md#dep-013) | [CASE-DEP-013](../ci-cd/DEPLOY-CASES.md#case-dep-013) |
| [DEP-014](../ci-cd/DEPLOY.md#dep-014) | [CASE-DEP-014](../ci-cd/DEPLOY-CASES.md#case-dep-014) |
| [DEP-015](../ci-cd/DEPLOY.md#dep-015) | [CASE-DEP-015](../ci-cd/DEPLOY-CASES.md#case-dep-015) |
| [DEP-016](../ci-cd/DEPLOY.md#dep-016) | [CASE-DEP-016](../ci-cd/DEPLOY-CASES.md#case-dep-016) |
| [DEP-017](../ci-cd/DEPLOY.md#dep-017) | [CASE-DEP-017](../ci-cd/DEPLOY-CASES.md#case-dep-017) |
| [DEP-018](../ci-cd/DEPLOY.md#dep-018) | [CASE-DEP-018](../ci-cd/DEPLOY-CASES.md#case-dep-018) |
| [DEP-019](../ci-cd/DEPLOY.md#dep-019) | [CASE-DEP-019](../ci-cd/DEPLOY-CASES.md#case-dep-019) |
| [DEP-020](../ci-cd/DEPLOY.md#dep-020) | [CASE-DEP-020](../ci-cd/DEPLOY-CASES.md#case-dep-020) |
| [DEP-021](../ci-cd/DEPLOY.md#dep-021) | [CASE-DEP-021](../ci-cd/DEPLOY-CASES.md#case-dep-021) |
| [DEP-022](../ci-cd/DEPLOY.md#dep-022) | [CASE-DEP-022](../ci-cd/DEPLOY-CASES.md#case-dep-022) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L7: Exact requirement-to-case map | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L1: SamuelDB · CI/CD acceptance cases and evidence | Review section |
| Testing | L1: SamuelDB · CI/CD acceptance cases and evidence | Review section |
| Acceptance criteria | L1: SamuelDB · CI/CD acceptance cases and evidence | Review section |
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
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L2–7, SamuelDB · CI/CD acceptance cases and evidence; L6: Use the [GitHub workflow topology](../ci-cd/PIPELINE.md) for job and merge ownership. Use the [evidence contract and cross-workflow cases](../ci-cd/ACCEPTANCE.md) to see which records can count as proof and how a future reviewer prevents results from crossing tuple, trust, or authority boundaries. The [128 original CI/CD requirements](467-r136-github-workflows-and-cicd-contracts.md) and [669 Rust worksheets](466-r135-complete-implementation-evidence-index.md) are unchanged. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
