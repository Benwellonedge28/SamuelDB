---
document_id: "SDB-DOC-766ECB551B1CB8817ADD"
title: "SamuelDB · CI/CD job responsibilities and handoffs"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/469-r138-cicd-job-responsibilities-and-handoffs"
contract_level: 3
design_path: "docs/implementation/469-r138-cicd-job-responsibilities-and-handoffs.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022","SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "ea4531401c4473f7a00c42cf89dd89fb2f0c1a378c721b4a9396399a9fbef7ee"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6ad1e6ba3ca9db55b318747fcc744940a4e9c63830a6a0c94b346691e502be7d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · CI/CD job responsibilities and handoffs

**Revision 138 · design only.** The 128 GitHub Actions and CI/CD controls each have an implementation handoff: logical job owner, authoritative input, decision and emitted proof, and the required stop or cleanup. Each [Revision 137 acceptance case](468-r137-cicd-acceptance-cases-and-evidence.md) and [Revision 136 control](467-r136-github-workflows-and-cicd-contracts.md) remains intact. Nothing in this overlay runs a workflow.

Begin with [the job graph](../ci-cd/JOB-GRAPH.md) and [entrypoint plan](../ci-cd/PIPELINE.md). Logical keys are not required GitHub check IDs; the stable required check remains **SamuelDB CI required**. For D0, no product or durable qualification is claimed. Release and deploy keep independently controlled credentials and custody. Review exact event, profile, candidate subject and attempt before admitting evidence. Runtime, hosted CI and production gates remain **NotRun**.

## Logical job coverage

| Logical job | Mapped control handoffs |
|---|---:|
| `artifact-inspect` | 3 |
| `build-qualify` | 7 |
| `build-reproduce` | 2 |
| `build-resolve` | 8 |
| `case-review` | 3 |
| `ci-plan` | 6 |
| `ci-required` | 9 |
| `clippy-check` | 1 |
| `compatibility-check` | 12 |
| `compatibility-plan` | 1 |
| `compile-check` | 3 |
| `dependency-audit` | 5 |
| `deploy-observe` | 2 |
| `deploy-plan` | 3 |
| `deploy-preflight` | 6 |
| `deploy-promote` | 6 |
| `deploy-resolve` | 3 |
| `deploy-rollback` | 2 |
| `docs-check` | 1 |
| `format-check` | 1 |
| `fuzz-compile` | 1 |
| `fuzz-smoke` | 1 |
| `incident-review` | 1 |
| `integration-test` | 2 |
| `migration-review` | 4 |
| `release-attest` | 1 |
| `release-package` | 4 |
| `release-plan` | 6 |
| `release-publish` | 1 |
| `release-rebuild` | 1 |
| `release-resolve` | 2 |
| `release-verify` | 7 |
| `runner-admit` | 5 |
| `security-audit` | 1 |
| `trust-plan` | 6 |
| `unit-test` | 1 |

## All CI/CD job handoffs

| Control | Logical job | Implementation handoff |
|---|---|---|
| [VAL-001](../ci-cd/VALIDATION.md#val-001) | `ci-plan` | [HANDOFF-VAL-001](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-001) |
| [VAL-002](../ci-cd/VALIDATION.md#val-002) | `ci-plan` | [HANDOFF-VAL-002](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-002) |
| [VAL-003](../ci-cd/VALIDATION.md#val-003) | `ci-required` | [HANDOFF-VAL-003](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-003) |
| [VAL-004](../ci-cd/VALIDATION.md#val-004) | `ci-required` | [HANDOFF-VAL-004](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-004) |
| [VAL-005](../ci-cd/VALIDATION.md#val-005) | `ci-plan` | [HANDOFF-VAL-005](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-005) |
| [VAL-006](../ci-cd/VALIDATION.md#val-006) | `ci-plan` | [HANDOFF-VAL-006](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-006) |
| [VAL-007](../ci-cd/VALIDATION.md#val-007) | `ci-plan` | [HANDOFF-VAL-007](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-007) |
| [VAL-008](../ci-cd/VALIDATION.md#val-008) | `compile-check` | [HANDOFF-VAL-008](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-008) |
| [VAL-009](../ci-cd/VALIDATION.md#val-009) | `ci-required` | [HANDOFF-VAL-009](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-009) |
| [VAL-010](../ci-cd/VALIDATION.md#val-010) | `ci-required` | [HANDOFF-VAL-010](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-010) |
| [VAL-011](../ci-cd/VALIDATION.md#val-011) | `ci-plan` | [HANDOFF-VAL-011](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-011) |
| [VAL-012](../ci-cd/VALIDATION.md#val-012) | `format-check` | [HANDOFF-VAL-012](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-012) |
| [VAL-013](../ci-cd/VALIDATION.md#val-013) | `compile-check` | [HANDOFF-VAL-013](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-013) |
| [VAL-014](../ci-cd/VALIDATION.md#val-014) | `clippy-check` | [HANDOFF-VAL-014](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-014) |
| [VAL-015](../ci-cd/VALIDATION.md#val-015) | `docs-check` | [HANDOFF-VAL-015](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-015) |
| [VAL-016](../ci-cd/VALIDATION.md#val-016) | `unit-test` | [HANDOFF-VAL-016](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-016) |
| [VAL-017](../ci-cd/VALIDATION.md#val-017) | `integration-test` | [HANDOFF-VAL-017](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-017) |
| [VAL-018](../ci-cd/VALIDATION.md#val-018) | `integration-test` | [HANDOFF-VAL-018](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-018) |
| [VAL-019](../ci-cd/VALIDATION.md#val-019) | `fuzz-compile` | [HANDOFF-VAL-019](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-019) |
| [VAL-020](../ci-cd/VALIDATION.md#val-020) | `fuzz-smoke` | [HANDOFF-VAL-020](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-020) |
| [VAL-021](../ci-cd/VALIDATION.md#val-021) | `compatibility-check` | [HANDOFF-VAL-021](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-021) |
| [VAL-022](../ci-cd/VALIDATION.md#val-022) | `ci-required` | [HANDOFF-VAL-022](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-022) |
| [VAL-023](../ci-cd/VALIDATION.md#val-023) | `case-review` | [HANDOFF-VAL-023](../ci-cd/VALIDATION-HANDOFFS.md#handoff-val-023) |
| [BLD-001](../ci-cd/BUILD.md#bld-001) | `build-resolve` | [HANDOFF-BLD-001](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-001) |
| [BLD-002](../ci-cd/BUILD.md#bld-002) | `ci-required` | [HANDOFF-BLD-002](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-002) |
| [BLD-003](../ci-cd/BUILD.md#bld-003) | `build-resolve` | [HANDOFF-BLD-003](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-003) |
| [BLD-004](../ci-cd/BUILD.md#bld-004) | `build-resolve` | [HANDOFF-BLD-004](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-004) |
| [BLD-005](../ci-cd/BUILD.md#bld-005) | `build-resolve` | [HANDOFF-BLD-005](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-005) |
| [BLD-006](../ci-cd/BUILD.md#bld-006) | `build-resolve` | [HANDOFF-BLD-006](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-006) |
| [BLD-007](../ci-cd/BUILD.md#bld-007) | `build-resolve` | [HANDOFF-BLD-007](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-007) |
| [BLD-008](../ci-cd/BUILD.md#bld-008) | `build-qualify` | [HANDOFF-BLD-008](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-008) |
| [BLD-009](../ci-cd/BUILD.md#bld-009) | `compile-check` | [HANDOFF-BLD-009](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-009) |
| [BLD-010](../ci-cd/BUILD.md#bld-010) | `build-qualify` | [HANDOFF-BLD-010](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-010) |
| [BLD-011](../ci-cd/BUILD.md#bld-011) | `build-qualify` | [HANDOFF-BLD-011](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-011) |
| [BLD-012](../ci-cd/BUILD.md#bld-012) | `build-qualify` | [HANDOFF-BLD-012](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-012) |
| [BLD-013](../ci-cd/BUILD.md#bld-013) | `build-qualify` | [HANDOFF-BLD-013](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-013) |
| [BLD-014](../ci-cd/BUILD.md#bld-014) | `ci-required` | [HANDOFF-BLD-014](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-014) |
| [BLD-015](../ci-cd/BUILD.md#bld-015) | `build-qualify` | [HANDOFF-BLD-015](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-015) |
| [BLD-016](../ci-cd/BUILD.md#bld-016) | `build-reproduce` | [HANDOFF-BLD-016](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-016) |
| [BLD-017](../ci-cd/BUILD.md#bld-017) | `build-resolve` | [HANDOFF-BLD-017](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-017) |
| [BLD-018](../ci-cd/BUILD.md#bld-018) | `build-reproduce` | [HANDOFF-BLD-018](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-018) |
| [BLD-019](../ci-cd/BUILD.md#bld-019) | `build-qualify` | [HANDOFF-BLD-019](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-019) |
| [BLD-020](../ci-cd/BUILD.md#bld-020) | `ci-required` | [HANDOFF-BLD-020](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-020) |
| [BLD-021](../ci-cd/BUILD.md#bld-021) | `ci-required` | [HANDOFF-BLD-021](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-021) |
| [BLD-022](../ci-cd/BUILD.md#bld-022) | `build-resolve` | [HANDOFF-BLD-022](../ci-cd/BUILD-HANDOFFS.md#handoff-bld-022) |
| [SEC-001](../ci-cd/SECURITY.md#sec-001) | `trust-plan` | [HANDOFF-SEC-001](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-001) |
| [SEC-002](../ci-cd/SECURITY.md#sec-002) | `trust-plan` | [HANDOFF-SEC-002](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-002) |
| [SEC-003](../ci-cd/SECURITY.md#sec-003) | `trust-plan` | [HANDOFF-SEC-003](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-003) |
| [SEC-004](../ci-cd/SECURITY.md#sec-004) | `trust-plan` | [HANDOFF-SEC-004](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-004) |
| [SEC-005](../ci-cd/SECURITY.md#sec-005) | `trust-plan` | [HANDOFF-SEC-005](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-005) |
| [SEC-006](../ci-cd/SECURITY.md#sec-006) | `runner-admit` | [HANDOFF-SEC-006](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-006) |
| [SEC-007](../ci-cd/SECURITY.md#sec-007) | `dependency-audit` | [HANDOFF-SEC-007](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-007) |
| [SEC-008](../ci-cd/SECURITY.md#sec-008) | `dependency-audit` | [HANDOFF-SEC-008](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-008) |
| [SEC-009](../ci-cd/SECURITY.md#sec-009) | `dependency-audit` | [HANDOFF-SEC-009](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-009) |
| [SEC-010](../ci-cd/SECURITY.md#sec-010) | `dependency-audit` | [HANDOFF-SEC-010](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-010) |
| [SEC-011](../ci-cd/SECURITY.md#sec-011) | `dependency-audit` | [HANDOFF-SEC-011](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-011) |
| [SEC-012](../ci-cd/SECURITY.md#sec-012) | `runner-admit` | [HANDOFF-SEC-012](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-012) |
| [SEC-013](../ci-cd/SECURITY.md#sec-013) | `runner-admit` | [HANDOFF-SEC-013](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-013) |
| [SEC-014](../ci-cd/SECURITY.md#sec-014) | `artifact-inspect` | [HANDOFF-SEC-014](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-014) |
| [SEC-015](../ci-cd/SECURITY.md#sec-015) | `runner-admit` | [HANDOFF-SEC-015](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-015) |
| [SEC-016](../ci-cd/SECURITY.md#sec-016) | `artifact-inspect` | [HANDOFF-SEC-016](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-016) |
| [SEC-017](../ci-cd/SECURITY.md#sec-017) | `trust-plan` | [HANDOFF-SEC-017](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-017) |
| [SEC-018](../ci-cd/SECURITY.md#sec-018) | `runner-admit` | [HANDOFF-SEC-018](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-018) |
| [SEC-019](../ci-cd/SECURITY.md#sec-019) | `security-audit` | [HANDOFF-SEC-019](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-019) |
| [SEC-020](../ci-cd/SECURITY.md#sec-020) | `artifact-inspect` | [HANDOFF-SEC-020](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-020) |
| [SEC-021](../ci-cd/SECURITY.md#sec-021) | `incident-review` | [HANDOFF-SEC-021](../ci-cd/SECURITY-HANDOFFS.md#handoff-sec-021) |
| [CFM-001](../ci-cd/CONFORMANCE.md#cfm-001) | `compatibility-plan` | [HANDOFF-CFM-001](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-001) |
| [CFM-002](../ci-cd/CONFORMANCE.md#cfm-002) | `case-review` | [HANDOFF-CFM-002](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-002) |
| [CFM-003](../ci-cd/CONFORMANCE.md#cfm-003) | `compatibility-check` | [HANDOFF-CFM-003](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-003) |
| [CFM-004](../ci-cd/CONFORMANCE.md#cfm-004) | `compatibility-check` | [HANDOFF-CFM-004](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-004) |
| [CFM-005](../ci-cd/CONFORMANCE.md#cfm-005) | `compatibility-check` | [HANDOFF-CFM-005](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-005) |
| [CFM-006](../ci-cd/CONFORMANCE.md#cfm-006) | `compatibility-check` | [HANDOFF-CFM-006](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-006) |
| [CFM-007](../ci-cd/CONFORMANCE.md#cfm-007) | `migration-review` | [HANDOFF-CFM-007](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-007) |
| [CFM-008](../ci-cd/CONFORMANCE.md#cfm-008) | `compatibility-check` | [HANDOFF-CFM-008](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-008) |
| [CFM-009](../ci-cd/CONFORMANCE.md#cfm-009) | `compatibility-check` | [HANDOFF-CFM-009](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-009) |
| [CFM-010](../ci-cd/CONFORMANCE.md#cfm-010) | `compatibility-check` | [HANDOFF-CFM-010](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-010) |
| [CFM-011](../ci-cd/CONFORMANCE.md#cfm-011) | `compatibility-check` | [HANDOFF-CFM-011](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-011) |
| [CFM-012](../ci-cd/CONFORMANCE.md#cfm-012) | `migration-review` | [HANDOFF-CFM-012](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-012) |
| [CFM-013](../ci-cd/CONFORMANCE.md#cfm-013) | `migration-review` | [HANDOFF-CFM-013](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-013) |
| [CFM-014](../ci-cd/CONFORMANCE.md#cfm-014) | `migration-review` | [HANDOFF-CFM-014](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-014) |
| [CFM-015](../ci-cd/CONFORMANCE.md#cfm-015) | `compatibility-check` | [HANDOFF-CFM-015](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-015) |
| [CFM-016](../ci-cd/CONFORMANCE.md#cfm-016) | `compatibility-check` | [HANDOFF-CFM-016](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-016) |
| [CFM-017](../ci-cd/CONFORMANCE.md#cfm-017) | `compatibility-check` | [HANDOFF-CFM-017](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-017) |
| [CFM-018](../ci-cd/CONFORMANCE.md#cfm-018) | `case-review` | [HANDOFF-CFM-018](../ci-cd/CONFORMANCE-HANDOFFS.md#handoff-cfm-018) |
| [REL-001](../ci-cd/RELEASE.md#rel-001) | `release-plan` | [HANDOFF-REL-001](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-001) |
| [REL-002](../ci-cd/RELEASE.md#rel-002) | `release-plan` | [HANDOFF-REL-002](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-002) |
| [REL-003](../ci-cd/RELEASE.md#rel-003) | `release-plan` | [HANDOFF-REL-003](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-003) |
| [REL-004](../ci-cd/RELEASE.md#rel-004) | `release-verify` | [HANDOFF-REL-004](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-004) |
| [REL-005](../ci-cd/RELEASE.md#rel-005) | `release-plan` | [HANDOFF-REL-005](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-005) |
| [REL-006](../ci-cd/RELEASE.md#rel-006) | `release-plan` | [HANDOFF-REL-006](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-006) |
| [REL-007](../ci-cd/RELEASE.md#rel-007) | `release-package` | [HANDOFF-REL-007](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-007) |
| [REL-008](../ci-cd/RELEASE.md#rel-008) | `release-verify` | [HANDOFF-REL-008](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-008) |
| [REL-009](../ci-cd/RELEASE.md#rel-009) | `release-package` | [HANDOFF-REL-009](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-009) |
| [REL-010](../ci-cd/RELEASE.md#rel-010) | `release-package` | [HANDOFF-REL-010](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-010) |
| [REL-011](../ci-cd/RELEASE.md#rel-011) | `release-rebuild` | [HANDOFF-REL-011](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-011) |
| [REL-012](../ci-cd/RELEASE.md#rel-012) | `release-verify` | [HANDOFF-REL-012](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-012) |
| [REL-013](../ci-cd/RELEASE.md#rel-013) | `release-verify` | [HANDOFF-REL-013](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-013) |
| [REL-014](../ci-cd/RELEASE.md#rel-014) | `release-verify` | [HANDOFF-REL-014](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-014) |
| [REL-015](../ci-cd/RELEASE.md#rel-015) | `release-attest` | [HANDOFF-REL-015](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-015) |
| [REL-016](../ci-cd/RELEASE.md#rel-016) | `release-verify` | [HANDOFF-REL-016](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-016) |
| [REL-017](../ci-cd/RELEASE.md#rel-017) | `release-package` | [HANDOFF-REL-017](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-017) |
| [REL-018](../ci-cd/RELEASE.md#rel-018) | `release-verify` | [HANDOFF-REL-018](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-018) |
| [REL-019](../ci-cd/RELEASE.md#rel-019) | `release-plan` | [HANDOFF-REL-019](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-019) |
| [REL-020](../ci-cd/RELEASE.md#rel-020) | `release-publish` | [HANDOFF-REL-020](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-020) |
| [REL-021](../ci-cd/RELEASE.md#rel-021) | `release-resolve` | [HANDOFF-REL-021](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-021) |
| [REL-022](../ci-cd/RELEASE.md#rel-022) | `release-resolve` | [HANDOFF-REL-022](../ci-cd/RELEASE-HANDOFFS.md#handoff-rel-022) |
| [DEP-001](../ci-cd/DEPLOY.md#dep-001) | `deploy-plan` | [HANDOFF-DEP-001](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-001) |
| [DEP-002](../ci-cd/DEPLOY.md#dep-002) | `deploy-plan` | [HANDOFF-DEP-002](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-002) |
| [DEP-003](../ci-cd/DEPLOY.md#dep-003) | `deploy-plan` | [HANDOFF-DEP-003](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-003) |
| [DEP-004](../ci-cd/DEPLOY.md#dep-004) | `deploy-preflight` | [HANDOFF-DEP-004](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-004) |
| [DEP-005](../ci-cd/DEPLOY.md#dep-005) | `deploy-promote` | [HANDOFF-DEP-005](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-005) |
| [DEP-006](../ci-cd/DEPLOY.md#dep-006) | `deploy-preflight` | [HANDOFF-DEP-006](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-006) |
| [DEP-007](../ci-cd/DEPLOY.md#dep-007) | `deploy-preflight` | [HANDOFF-DEP-007](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-007) |
| [DEP-008](../ci-cd/DEPLOY.md#dep-008) | `deploy-promote` | [HANDOFF-DEP-008](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-008) |
| [DEP-009](../ci-cd/DEPLOY.md#dep-009) | `deploy-promote` | [HANDOFF-DEP-009](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-009) |
| [DEP-010](../ci-cd/DEPLOY.md#dep-010) | `deploy-promote` | [HANDOFF-DEP-010](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-010) |
| [DEP-011](../ci-cd/DEPLOY.md#dep-011) | `deploy-promote` | [HANDOFF-DEP-011](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-011) |
| [DEP-012](../ci-cd/DEPLOY.md#dep-012) | `deploy-preflight` | [HANDOFF-DEP-012](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-012) |
| [DEP-013](../ci-cd/DEPLOY.md#dep-013) | `deploy-preflight` | [HANDOFF-DEP-013](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-013) |
| [DEP-014](../ci-cd/DEPLOY.md#dep-014) | `deploy-preflight` | [HANDOFF-DEP-014](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-014) |
| [DEP-015](../ci-cd/DEPLOY.md#dep-015) | `deploy-observe` | [HANDOFF-DEP-015](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-015) |
| [DEP-016](../ci-cd/DEPLOY.md#dep-016) | `deploy-promote` | [HANDOFF-DEP-016](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-016) |
| [DEP-017](../ci-cd/DEPLOY.md#dep-017) | `deploy-resolve` | [HANDOFF-DEP-017](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-017) |
| [DEP-018](../ci-cd/DEPLOY.md#dep-018) | `deploy-resolve` | [HANDOFF-DEP-018](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-018) |
| [DEP-019](../ci-cd/DEPLOY.md#dep-019) | `deploy-rollback` | [HANDOFF-DEP-019](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-019) |
| [DEP-020](../ci-cd/DEPLOY.md#dep-020) | `deploy-rollback` | [HANDOFF-DEP-020](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-020) |
| [DEP-021](../ci-cd/DEPLOY.md#dep-021) | `deploy-observe` | [HANDOFF-DEP-021](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-021) |
| [DEP-022](../ci-cd/DEPLOY.md#dep-022) | `deploy-resolve` | [HANDOFF-DEP-022](../ci-cd/DEPLOY-HANDOFFS.md#handoff-dep-022) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: SamuelDB · CI/CD job responsibilities and handoffs | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L5: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · CI/CD job responsibilities and handoffs | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · CI/CD job responsibilities and handoffs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: Logical job coverage | Review section |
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
