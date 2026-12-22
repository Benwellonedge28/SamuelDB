---
document_id: "SDB-DOC-6747675DE690C48A3C5F"
title: "SamuelDB · CI/CD evidence invalidation and requalification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/470-r139-cicd-evidence-invalidation-and-requalification"
contract_level: 3
design_path: "docs/implementation/470-r139-cicd-evidence-invalidation-and-requalification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6747675DE690C48A3C5F-R166-01"]
test_ids: ["TEST-6747675DE690C48A3C5F-R166-01"]
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022","SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "5ccec24e1ec95f625b2683ccbcac1028e8efc1c5485ce4753b2445948d080efd"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2cdd55f0222699e76598119d15573d758170cc3012d6d48d39f01da998ca2535"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6747675DE690C48A3C5F-R166-01","test":"TEST-6747675DE690C48A3C5F-R166-01","status":"NotRun"}]
---

# SamuelDB · CI/CD evidence invalidation and requalification

**Revision 139 · design only.** All 128 CI/CD controls now specify what makes their proof stale, which records can still be kept for history, and the minimum verification needed to reopen the affected gate. The [invalidation policy](../ci-cd/INVALIDATION.md) gives implementers the order for comparing identity, finding dependent decisions, preserving custody and obtaining fresh proof.

Previous [controls](467-r136-github-workflows-and-cicd-contracts.md), [acceptance cases](468-r137-cicd-acceptance-cases-and-evidence.md) and [job handoffs](469-r138-cicd-job-responsibilities-and-handoffs.md) remain intact. No cross-SHA workflow evidence may count as executed proof. An unresolved effect stays attached to its original intent until authoritative resolution. GitHub and engine execution remain **NotRun**.

## Coverage

| Lane | Requalification contracts |
|---|---:|
| [Merge and CI validation](../ci-cd/VALIDATION-REQUALIFY.md) | 23 |
| [Build qualification and Safe Rust](../ci-cd/BUILD-REQUALIFY.md) | 22 |
| [Trust and defensive controls](../ci-cd/SECURITY-REQUALIFY.md) | 21 |
| [Compatibility and conformance](../ci-cd/CONFORMANCE-REQUALIFY.md) | 18 |
| [Release packaging, publishing and custody](../ci-cd/RELEASE-REQUALIFY.md) | 22 |
| [Deployment and rollback](../ci-cd/DEPLOY-REQUALIFY.md) | 22 |

## All CI/CD requalification contracts

| Control | Invalidation and reopening specification |
|---|---|
| [VAL-001](../ci-cd/VALIDATION.md#val-001) | [REQUALIFY-VAL-001](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-001) |
| [VAL-002](../ci-cd/VALIDATION.md#val-002) | [REQUALIFY-VAL-002](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-002) |
| [VAL-003](../ci-cd/VALIDATION.md#val-003) | [REQUALIFY-VAL-003](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-003) |
| [VAL-004](../ci-cd/VALIDATION.md#val-004) | [REQUALIFY-VAL-004](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-004) |
| [VAL-005](../ci-cd/VALIDATION.md#val-005) | [REQUALIFY-VAL-005](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-005) |
| [VAL-006](../ci-cd/VALIDATION.md#val-006) | [REQUALIFY-VAL-006](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-006) |
| [VAL-007](../ci-cd/VALIDATION.md#val-007) | [REQUALIFY-VAL-007](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-007) |
| [VAL-008](../ci-cd/VALIDATION.md#val-008) | [REQUALIFY-VAL-008](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-008) |
| [VAL-009](../ci-cd/VALIDATION.md#val-009) | [REQUALIFY-VAL-009](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-009) |
| [VAL-010](../ci-cd/VALIDATION.md#val-010) | [REQUALIFY-VAL-010](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-010) |
| [VAL-011](../ci-cd/VALIDATION.md#val-011) | [REQUALIFY-VAL-011](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-011) |
| [VAL-012](../ci-cd/VALIDATION.md#val-012) | [REQUALIFY-VAL-012](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-012) |
| [VAL-013](../ci-cd/VALIDATION.md#val-013) | [REQUALIFY-VAL-013](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-013) |
| [VAL-014](../ci-cd/VALIDATION.md#val-014) | [REQUALIFY-VAL-014](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-014) |
| [VAL-015](../ci-cd/VALIDATION.md#val-015) | [REQUALIFY-VAL-015](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-015) |
| [VAL-016](../ci-cd/VALIDATION.md#val-016) | [REQUALIFY-VAL-016](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-016) |
| [VAL-017](../ci-cd/VALIDATION.md#val-017) | [REQUALIFY-VAL-017](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-017) |
| [VAL-018](../ci-cd/VALIDATION.md#val-018) | [REQUALIFY-VAL-018](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-018) |
| [VAL-019](../ci-cd/VALIDATION.md#val-019) | [REQUALIFY-VAL-019](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-019) |
| [VAL-020](../ci-cd/VALIDATION.md#val-020) | [REQUALIFY-VAL-020](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-020) |
| [VAL-021](../ci-cd/VALIDATION.md#val-021) | [REQUALIFY-VAL-021](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-021) |
| [VAL-022](../ci-cd/VALIDATION.md#val-022) | [REQUALIFY-VAL-022](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-022) |
| [VAL-023](../ci-cd/VALIDATION.md#val-023) | [REQUALIFY-VAL-023](../ci-cd/VALIDATION-REQUALIFY.md#requalify-val-023) |
| [BLD-001](../ci-cd/BUILD.md#bld-001) | [REQUALIFY-BLD-001](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-001) |
| [BLD-002](../ci-cd/BUILD.md#bld-002) | [REQUALIFY-BLD-002](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-002) |
| [BLD-003](../ci-cd/BUILD.md#bld-003) | [REQUALIFY-BLD-003](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-003) |
| [BLD-004](../ci-cd/BUILD.md#bld-004) | [REQUALIFY-BLD-004](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-004) |
| [BLD-005](../ci-cd/BUILD.md#bld-005) | [REQUALIFY-BLD-005](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-005) |
| [BLD-006](../ci-cd/BUILD.md#bld-006) | [REQUALIFY-BLD-006](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-006) |
| [BLD-007](../ci-cd/BUILD.md#bld-007) | [REQUALIFY-BLD-007](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-007) |
| [BLD-008](../ci-cd/BUILD.md#bld-008) | [REQUALIFY-BLD-008](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-008) |
| [BLD-009](../ci-cd/BUILD.md#bld-009) | [REQUALIFY-BLD-009](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-009) |
| [BLD-010](../ci-cd/BUILD.md#bld-010) | [REQUALIFY-BLD-010](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-010) |
| [BLD-011](../ci-cd/BUILD.md#bld-011) | [REQUALIFY-BLD-011](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-011) |
| [BLD-012](../ci-cd/BUILD.md#bld-012) | [REQUALIFY-BLD-012](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-012) |
| [BLD-013](../ci-cd/BUILD.md#bld-013) | [REQUALIFY-BLD-013](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-013) |
| [BLD-014](../ci-cd/BUILD.md#bld-014) | [REQUALIFY-BLD-014](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-014) |
| [BLD-015](../ci-cd/BUILD.md#bld-015) | [REQUALIFY-BLD-015](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-015) |
| [BLD-016](../ci-cd/BUILD.md#bld-016) | [REQUALIFY-BLD-016](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-016) |
| [BLD-017](../ci-cd/BUILD.md#bld-017) | [REQUALIFY-BLD-017](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-017) |
| [BLD-018](../ci-cd/BUILD.md#bld-018) | [REQUALIFY-BLD-018](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-018) |
| [BLD-019](../ci-cd/BUILD.md#bld-019) | [REQUALIFY-BLD-019](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-019) |
| [BLD-020](../ci-cd/BUILD.md#bld-020) | [REQUALIFY-BLD-020](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-020) |
| [BLD-021](../ci-cd/BUILD.md#bld-021) | [REQUALIFY-BLD-021](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-021) |
| [BLD-022](../ci-cd/BUILD.md#bld-022) | [REQUALIFY-BLD-022](../ci-cd/BUILD-REQUALIFY.md#requalify-bld-022) |
| [SEC-001](../ci-cd/SECURITY.md#sec-001) | [REQUALIFY-SEC-001](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-001) |
| [SEC-002](../ci-cd/SECURITY.md#sec-002) | [REQUALIFY-SEC-002](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-002) |
| [SEC-003](../ci-cd/SECURITY.md#sec-003) | [REQUALIFY-SEC-003](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-003) |
| [SEC-004](../ci-cd/SECURITY.md#sec-004) | [REQUALIFY-SEC-004](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-004) |
| [SEC-005](../ci-cd/SECURITY.md#sec-005) | [REQUALIFY-SEC-005](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-005) |
| [SEC-006](../ci-cd/SECURITY.md#sec-006) | [REQUALIFY-SEC-006](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-006) |
| [SEC-007](../ci-cd/SECURITY.md#sec-007) | [REQUALIFY-SEC-007](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-007) |
| [SEC-008](../ci-cd/SECURITY.md#sec-008) | [REQUALIFY-SEC-008](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-008) |
| [SEC-009](../ci-cd/SECURITY.md#sec-009) | [REQUALIFY-SEC-009](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-009) |
| [SEC-010](../ci-cd/SECURITY.md#sec-010) | [REQUALIFY-SEC-010](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-010) |
| [SEC-011](../ci-cd/SECURITY.md#sec-011) | [REQUALIFY-SEC-011](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-011) |
| [SEC-012](../ci-cd/SECURITY.md#sec-012) | [REQUALIFY-SEC-012](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-012) |
| [SEC-013](../ci-cd/SECURITY.md#sec-013) | [REQUALIFY-SEC-013](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-013) |
| [SEC-014](../ci-cd/SECURITY.md#sec-014) | [REQUALIFY-SEC-014](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-014) |
| [SEC-015](../ci-cd/SECURITY.md#sec-015) | [REQUALIFY-SEC-015](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-015) |
| [SEC-016](../ci-cd/SECURITY.md#sec-016) | [REQUALIFY-SEC-016](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-016) |
| [SEC-017](../ci-cd/SECURITY.md#sec-017) | [REQUALIFY-SEC-017](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-017) |
| [SEC-018](../ci-cd/SECURITY.md#sec-018) | [REQUALIFY-SEC-018](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-018) |
| [SEC-019](../ci-cd/SECURITY.md#sec-019) | [REQUALIFY-SEC-019](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-019) |
| [SEC-020](../ci-cd/SECURITY.md#sec-020) | [REQUALIFY-SEC-020](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-020) |
| [SEC-021](../ci-cd/SECURITY.md#sec-021) | [REQUALIFY-SEC-021](../ci-cd/SECURITY-REQUALIFY.md#requalify-sec-021) |
| [CFM-001](../ci-cd/CONFORMANCE.md#cfm-001) | [REQUALIFY-CFM-001](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-001) |
| [CFM-002](../ci-cd/CONFORMANCE.md#cfm-002) | [REQUALIFY-CFM-002](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-002) |
| [CFM-003](../ci-cd/CONFORMANCE.md#cfm-003) | [REQUALIFY-CFM-003](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-003) |
| [CFM-004](../ci-cd/CONFORMANCE.md#cfm-004) | [REQUALIFY-CFM-004](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-004) |
| [CFM-005](../ci-cd/CONFORMANCE.md#cfm-005) | [REQUALIFY-CFM-005](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-005) |
| [CFM-006](../ci-cd/CONFORMANCE.md#cfm-006) | [REQUALIFY-CFM-006](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-006) |
| [CFM-007](../ci-cd/CONFORMANCE.md#cfm-007) | [REQUALIFY-CFM-007](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-007) |
| [CFM-008](../ci-cd/CONFORMANCE.md#cfm-008) | [REQUALIFY-CFM-008](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-008) |
| [CFM-009](../ci-cd/CONFORMANCE.md#cfm-009) | [REQUALIFY-CFM-009](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-009) |
| [CFM-010](../ci-cd/CONFORMANCE.md#cfm-010) | [REQUALIFY-CFM-010](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-010) |
| [CFM-011](../ci-cd/CONFORMANCE.md#cfm-011) | [REQUALIFY-CFM-011](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-011) |
| [CFM-012](../ci-cd/CONFORMANCE.md#cfm-012) | [REQUALIFY-CFM-012](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-012) |
| [CFM-013](../ci-cd/CONFORMANCE.md#cfm-013) | [REQUALIFY-CFM-013](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-013) |
| [CFM-014](../ci-cd/CONFORMANCE.md#cfm-014) | [REQUALIFY-CFM-014](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-014) |
| [CFM-015](../ci-cd/CONFORMANCE.md#cfm-015) | [REQUALIFY-CFM-015](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-015) |
| [CFM-016](../ci-cd/CONFORMANCE.md#cfm-016) | [REQUALIFY-CFM-016](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-016) |
| [CFM-017](../ci-cd/CONFORMANCE.md#cfm-017) | [REQUALIFY-CFM-017](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-017) |
| [CFM-018](../ci-cd/CONFORMANCE.md#cfm-018) | [REQUALIFY-CFM-018](../ci-cd/CONFORMANCE-REQUALIFY.md#requalify-cfm-018) |
| [REL-001](../ci-cd/RELEASE.md#rel-001) | [REQUALIFY-REL-001](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-001) |
| [REL-002](../ci-cd/RELEASE.md#rel-002) | [REQUALIFY-REL-002](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-002) |
| [REL-003](../ci-cd/RELEASE.md#rel-003) | [REQUALIFY-REL-003](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-003) |
| [REL-004](../ci-cd/RELEASE.md#rel-004) | [REQUALIFY-REL-004](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-004) |
| [REL-005](../ci-cd/RELEASE.md#rel-005) | [REQUALIFY-REL-005](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-005) |
| [REL-006](../ci-cd/RELEASE.md#rel-006) | [REQUALIFY-REL-006](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-006) |
| [REL-007](../ci-cd/RELEASE.md#rel-007) | [REQUALIFY-REL-007](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-007) |
| [REL-008](../ci-cd/RELEASE.md#rel-008) | [REQUALIFY-REL-008](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-008) |
| [REL-009](../ci-cd/RELEASE.md#rel-009) | [REQUALIFY-REL-009](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-009) |
| [REL-010](../ci-cd/RELEASE.md#rel-010) | [REQUALIFY-REL-010](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-010) |
| [REL-011](../ci-cd/RELEASE.md#rel-011) | [REQUALIFY-REL-011](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-011) |
| [REL-012](../ci-cd/RELEASE.md#rel-012) | [REQUALIFY-REL-012](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-012) |
| [REL-013](../ci-cd/RELEASE.md#rel-013) | [REQUALIFY-REL-013](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-013) |
| [REL-014](../ci-cd/RELEASE.md#rel-014) | [REQUALIFY-REL-014](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-014) |
| [REL-015](../ci-cd/RELEASE.md#rel-015) | [REQUALIFY-REL-015](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-015) |
| [REL-016](../ci-cd/RELEASE.md#rel-016) | [REQUALIFY-REL-016](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-016) |
| [REL-017](../ci-cd/RELEASE.md#rel-017) | [REQUALIFY-REL-017](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-017) |
| [REL-018](../ci-cd/RELEASE.md#rel-018) | [REQUALIFY-REL-018](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-018) |
| [REL-019](../ci-cd/RELEASE.md#rel-019) | [REQUALIFY-REL-019](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-019) |
| [REL-020](../ci-cd/RELEASE.md#rel-020) | [REQUALIFY-REL-020](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-020) |
| [REL-021](../ci-cd/RELEASE.md#rel-021) | [REQUALIFY-REL-021](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-021) |
| [REL-022](../ci-cd/RELEASE.md#rel-022) | [REQUALIFY-REL-022](../ci-cd/RELEASE-REQUALIFY.md#requalify-rel-022) |
| [DEP-001](../ci-cd/DEPLOY.md#dep-001) | [REQUALIFY-DEP-001](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-001) |
| [DEP-002](../ci-cd/DEPLOY.md#dep-002) | [REQUALIFY-DEP-002](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-002) |
| [DEP-003](../ci-cd/DEPLOY.md#dep-003) | [REQUALIFY-DEP-003](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-003) |
| [DEP-004](../ci-cd/DEPLOY.md#dep-004) | [REQUALIFY-DEP-004](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-004) |
| [DEP-005](../ci-cd/DEPLOY.md#dep-005) | [REQUALIFY-DEP-005](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-005) |
| [DEP-006](../ci-cd/DEPLOY.md#dep-006) | [REQUALIFY-DEP-006](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-006) |
| [DEP-007](../ci-cd/DEPLOY.md#dep-007) | [REQUALIFY-DEP-007](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-007) |
| [DEP-008](../ci-cd/DEPLOY.md#dep-008) | [REQUALIFY-DEP-008](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-008) |
| [DEP-009](../ci-cd/DEPLOY.md#dep-009) | [REQUALIFY-DEP-009](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-009) |
| [DEP-010](../ci-cd/DEPLOY.md#dep-010) | [REQUALIFY-DEP-010](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-010) |
| [DEP-011](../ci-cd/DEPLOY.md#dep-011) | [REQUALIFY-DEP-011](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-011) |
| [DEP-012](../ci-cd/DEPLOY.md#dep-012) | [REQUALIFY-DEP-012](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-012) |
| [DEP-013](../ci-cd/DEPLOY.md#dep-013) | [REQUALIFY-DEP-013](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-013) |
| [DEP-014](../ci-cd/DEPLOY.md#dep-014) | [REQUALIFY-DEP-014](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-014) |
| [DEP-015](../ci-cd/DEPLOY.md#dep-015) | [REQUALIFY-DEP-015](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-015) |
| [DEP-016](../ci-cd/DEPLOY.md#dep-016) | [REQUALIFY-DEP-016](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-016) |
| [DEP-017](../ci-cd/DEPLOY.md#dep-017) | [REQUALIFY-DEP-017](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-017) |
| [DEP-018](../ci-cd/DEPLOY.md#dep-018) | [REQUALIFY-DEP-018](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-018) |
| [DEP-019](../ci-cd/DEPLOY.md#dep-019) | [REQUALIFY-DEP-019](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-019) |
| [DEP-020](../ci-cd/DEPLOY.md#dep-020) | [REQUALIFY-DEP-020](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-020) |
| [DEP-021](../ci-cd/DEPLOY.md#dep-021) | [REQUALIFY-DEP-021](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-021) |
| [DEP-022](../ci-cd/DEPLOY.md#dep-022) | [REQUALIFY-DEP-022](../ci-cd/DEPLOY-REQUALIFY.md#requalify-dep-022) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Observability | L1: SamuelDB · CI/CD evidence invalidation and requalification | Review section |
| Testing | L1: SamuelDB · CI/CD evidence invalidation and requalification | Review section |
| Acceptance criteria | L1: SamuelDB · CI/CD evidence invalidation and requalification | Review section |
| Traceability | L7: Coverage | Review section |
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


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Invalidate according to actual evidence dependency, not label. Graph/lock/target, required owner proof, provider tuple or expected authorized scope/cut changes invalidate the affected claim and dependents; unaffected valid independently identified claims may be reused. Required missing observation remains NotRun/Blocked; report independently checked scope.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [466-r135-complete-implementation-evidence-index.md](466-r135-complete-implementation-evidence-index.md) · [CONFORMANCE.md](../correctness/CONFORMANCE.md).

**REQ-6747675DE690C48A3C5F-R166-01.** MUST invalidate exact affected evidence after changed graph/profile or authoritative proof without promoting stale records.

**TEST-6747675DE690C48A3C5F-R166-01 (NotRun; verifies REQ-6747675DE690C48A3C5F-R166-01).** Proposed NotRun: unchanged format bytes but changed provider/root in mode3 invalidates physical proof; independently frozen volatile arithmetic evidence remains unaffected.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
