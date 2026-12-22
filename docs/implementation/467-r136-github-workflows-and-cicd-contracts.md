---
document_id: "SDB-DOC-EC251757E9B70F6013EE"
title: "SamuelDB · GitHub workflows and CI/CD contracts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/467-r136-github-workflows-and-cicd-contracts"
contract_level: 3
design_path: "docs/implementation/467-r136-github-workflows-and-cicd-contracts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022","P099","P100","SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "26659e5a24148c27ef99666729d1c42a6a3a418d2fdb768a7a69017b193b5351"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90e217a69468d3de86154fd5f03b6e7cdb2d09503ab392efac772d0f88c1a461"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · GitHub workflows and CI/CD contracts

**Revision 136 · design only.** This ZIP specifies 128 separately indexed CI/CD requirements across six lanes. They supplement, and do not modify, the 669 planned Rust source contracts or their evidence worksheets. The pinned repository has no active workflows at its recorded commit; this package neither installs workflows nor assumes branch protections, cloud credentials, registries, or deployment targets. Workflow execution and runtime remain **NotRun**.

Start with the [workflow topology and enablement order](../ci-cd/PIPELINE.md). That page maps the seven paths from master §35 and the proposed optional deployment path to their events, jobs, results and authority boundaries. Master §49 describes CI expectations; §50 remains a separate statement of production criteria. A successful check is evidence for only the tested commit, profile and target.

## Contract groups

| Group | Requirements | Purpose |
|---|---:|---|
| [Required checks and CI validation](../ci-cd/VALIDATION.md) | 23 | check.yml, format.yml, clippy.yml, test.yml and fuzz.yml |
| [Build closure and Safe Rust qualification](../ci-cd/BUILD.md) | 22 | check.yml, clippy.yml, test.yml and security.yml |
| [Workflow trust and defensive controls](../ci-cd/SECURITY.md) | 21 | check.yml, security.yml and any reusable caller |
| [Compatibility and conformance](../ci-cd/CONFORMANCE.md) | 18 | test.yml, with acceptance consumed by check.yml and release.yml |
| [Release packaging, provenance and custody](../ci-cd/RELEASE.md) | 22 | release.yml |
| [Controlled delivery, deployment and rollback](../ci-cd/DEPLOY.md) | 22 | proposed deploy.yml, disabled by default |

## Pinned master CI crosswalk

| Master §49 item | Controlling workflow contract |
|---|---|
| Formatting | [VAL-012](../ci-cd/VALIDATION.md#val-012) |
| Compilation | [VAL-013](../ci-cd/VALIDATION.md#val-013) |
| Unit tests | [VAL-016](../ci-cd/VALIDATION.md#val-016) |
| Integration tests | [VAL-017](../ci-cd/VALIDATION.md#val-017) |
| Clippy | [VAL-014](../ci-cd/VALIDATION.md#val-014) |
| Dependency security | [SEC-009](../ci-cd/SECURITY.md#sec-009) |
| Fuzz smoke tests | [VAL-020](../ci-cd/VALIDATION.md#val-020) |
| Compatibility tests | [VAL-021](../ci-cd/VALIDATION.md#val-021) |
| Documentation builds | [VAL-015](../ci-cd/VALIDATION.md#val-015) |
| Release packaging | [REL-010](../ci-cd/RELEASE.md#rel-010) |

The [first-build acceptance order](88-g1v-acceptance-and-release-order.md), [Safe Rust policy](52-safe-rust-and-contract-governance.md), and [complete evidence worksheets](466-r135-complete-implementation-evidence-index.md#all-active-file-evidence-worksheets) remain the source of engine-level obligations. This overlay adds pipeline evidence custody and decision rules. It does not reclassify any of the 1,403 pinned master audit rows or close P099/P100.

## All CI/CD requirement IDs

| ID | Control |
|---|---|
| [VAL-001](../ci-cd/VALIDATION.md#val-001) | validation pr subject |
| [VAL-002](../ci-cd/VALIDATION.md#val-002) | validation merge group |
| [VAL-003](../ci-cd/VALIDATION.md#val-003) | validation check identity |
| [VAL-004](../ci-cd/VALIDATION.md#val-004) | validation always report |
| [VAL-005](../ci-cd/VALIDATION.md#val-005) | validation frozen plan |
| [VAL-006](../ci-cd/VALIDATION.md#val-006) | validation design only |
| [VAL-007](../ci-cd/VALIDATION.md#val-007) | validation matrix coverage |
| [VAL-008](../ci-cd/VALIDATION.md#val-008) | validation exact environment |
| [VAL-009](../ci-cd/VALIDATION.md#val-009) | validation lane contract |
| [VAL-010](../ci-cd/VALIDATION.md#val-010) | validation no false green |
| [VAL-011](../ci-cd/VALIDATION.md#val-011) | validation rerun |
| [VAL-012](../ci-cd/VALIDATION.md#val-012) | validation format |
| [VAL-013](../ci-cd/VALIDATION.md#val-013) | validation check compile |
| [VAL-014](../ci-cd/VALIDATION.md#val-014) | validation clippy |
| [VAL-015](../ci-cd/VALIDATION.md#val-015) | validation doc build |
| [VAL-016](../ci-cd/VALIDATION.md#val-016) | validation unit discovery |
| [VAL-017](../ci-cd/VALIDATION.md#val-017) | validation integration fixtures |
| [VAL-018](../ci-cd/VALIDATION.md#val-018) | validation runtime build modes |
| [VAL-019](../ci-cd/VALIDATION.md#val-019) | validation fuzz build |
| [VAL-020](../ci-cd/VALIDATION.md#val-020) | validation fuzz smoke |
| [VAL-021](../ci-cd/VALIDATION.md#val-021) | validation compatibility fixtures |
| [VAL-022](../ci-cd/VALIDATION.md#val-022) | validation artifact custody |
| [VAL-023](../ci-cd/VALIDATION.md#val-023) | validation check acceptance |
| [BLD-001](../ci-cd/BUILD.md#bld-001) | profile tuple |
| [BLD-002](../ci-cd/BUILD.md#bld-002) | required matrix |
| [BLD-003](../ci-cd/BUILD.md#bld-003) | resolved unit graph |
| [BLD-004](../ci-cd/BUILD.md#bld-004) | normal dev build split |
| [BLD-005](../ci-cd/BUILD.md#bld-005) | target cfg resolution |
| [BLD-006](../ci-cd/BUILD.md#bld-006) | feature unification |
| [BLD-007](../ci-cd/BUILD.md#bld-007) | fresh lock validation |
| [BLD-008](../ci-cd/BUILD.md#bld-008) | source attestation |
| [BLD-009](../ci-cd/BUILD.md#bld-009) | crate root lint |
| [BLD-010](../ci-cd/BUILD.md#bld-010) | macro host closure |
| [BLD-011](../ci-cd/BUILD.md#bld-011) | build script obligations |
| [BLD-012](../ci-cd/BUILD.md#bld-012) | generated input inventory |
| [BLD-013](../ci-cd/BUILD.md#bld-013) | linkage inspection |
| [BLD-014](../ci-cd/BUILD.md#bld-014) | unsafe negative controls |
| [BLD-015](../ci-cd/BUILD.md#bld-015) | trusted platform exclusions |
| [BLD-016](../ci-cd/BUILD.md#bld-016) | offline input plan |
| [BLD-017](../ci-cd/BUILD.md#bld-017) | toolchain identity |
| [BLD-018](../ci-cd/BUILD.md#bld-018) | reproducible comparison |
| [BLD-019](../ci-cd/BUILD.md#bld-019) | g1v cut check |
| [BLD-020](../ci-cd/BUILD.md#bld-020) | later profile separation |
| [BLD-021](../ci-cd/BUILD.md#bld-021) | evidence envelope |
| [BLD-022](../ci-cd/BUILD.md#bld-022) | review invalidations |
| [SEC-001](../ci-cd/SECURITY.md#sec-001) | event trust |
| [SEC-002](../ci-cd/SECURITY.md#sec-002) | privileged events |
| [SEC-003](../ci-cd/SECURITY.md#sec-003) | manual inputs |
| [SEC-004](../ci-cd/SECURITY.md#sec-004) | token default |
| [SEC-005](../ci-cd/SECURITY.md#sec-005) | token delegation |
| [SEC-006](../ci-cd/SECURITY.md#sec-006) | no ci identity |
| [SEC-007](../ci-cd/SECURITY.md#sec-007) | action origin |
| [SEC-008](../ci-cd/SECURITY.md#sec-008) | nested actions |
| [SEC-009](../ci-cd/SECURITY.md#sec-009) | dependency policy |
| [SEC-010](../ci-cd/SECURITY.md#sec-010) | advisory snapshot |
| [SEC-011](../ci-cd/SECURITY.md#sec-011) | safe build input |
| [SEC-012](../ci-cd/SECURITY.md#sec-012) | runner isolation |
| [SEC-013](../ci-cd/SECURITY.md#sec-013) | runner reuse |
| [SEC-014](../ci-cd/SECURITY.md#sec-014) | cache trust |
| [SEC-015](../ci-cd/SECURITY.md#sec-015) | cache write |
| [SEC-016](../ci-cd/SECURITY.md#sec-016) | artifact input |
| [SEC-017](../ci-cd/SECURITY.md#sec-017) | event data |
| [SEC-018](../ci-cd/SECURITY.md#sec-018) | egress |
| [SEC-019](../ci-cd/SECURITY.md#sec-019) | audit drift |
| [SEC-020](../ci-cd/SECURITY.md#sec-020) | log retention |
| [SEC-021](../ci-cd/SECURITY.md#sec-021) | incident handoff |
| [CFM-001](../ci-cd/CONFORMANCE.md#cfm-001) | qualified baseline pair |
| [CFM-002](../ci-cd/CONFORMANCE.md#cfm-002) | oracle provenance |
| [CFM-003](../ci-cd/CONFORMANCE.md#cfm-003) | cv1 exact wide vector |
| [CFM-004](../ci-cd/CONFORMANCE.md#cfm-004) | cv1 adversarial byte delta |
| [CFM-005](../ci-cd/CONFORMANCE.md#cfm-005) | structural vs protected fixture |
| [CFM-006](../ci-cd/CONFORMANCE.md#cfm-006) | bootstrap mode isolation |
| [CFM-007](../ci-cd/CONFORMANCE.md#cfm-007) | schema consumer obligation |
| [CFM-008](../ci-cd/CONFORMANCE.md#cfm-008) | old sdk outcome contract |
| [CFM-009](../ci-cd/CONFORMANCE.md#cfm-009) | unknown fields direction |
| [CFM-010](../ci-cd/CONFORMANCE.md#cfm-010) | logical exactness not wire layout |
| [CFM-011](../ci-cd/CONFORMANCE.md#cfm-011) | scope denial parity |
| [CFM-012](../ci-cd/CONFORMANCE.md#cfm-012) | precut shadow separation |
| [CFM-013](../ci-cd/CONFORMANCE.md#cfm-013) | rollback type preservation |
| [CFM-014](../ci-cd/CONFORMANCE.md#cfm-014) | rollback negative acknowledgement |
| [CFM-015](../ci-cd/CONFORMANCE.md#cfm-015) | archive role negative |
| [CFM-016](../ci-cd/CONFORMANCE.md#cfm-016) | query language conformance edge |
| [CFM-017](../ci-cd/CONFORMANCE.md#cfm-017) | cross target repeatability |
| [CFM-018](../ci-cd/CONFORMANCE.md#cfm-018) | reviewable evidence record |
| [REL-001](../ci-cd/RELEASE.md#rel-001) | release kind separation |
| [REL-002](../ci-cd/RELEASE.md#rel-002) | source identity pin |
| [REL-003](../ci-cd/RELEASE.md#rel-003) | authorized target matrix |
| [REL-004](../ci-cd/RELEASE.md#rel-004) | safe rust entire closure |
| [REL-005](../ci-cd/RELEASE.md#rel-005) | dependency lock and toolchain |
| [REL-006](../ci-cd/RELEASE.md#rel-006) | untrusted build isolation |
| [REL-007](../ci-cd/RELEASE.md#rel-007) | immutable staging unit |
| [REL-008](../ci-cd/RELEASE.md#rel-008) | output membership manifest |
| [REL-009](../ci-cd/RELEASE.md#rel-009) | deterministic design zip |
| [REL-010](../ci-cd/RELEASE.md#rel-010) | deterministic product package |
| [REL-011](../ci-cd/RELEASE.md#rel-011) | independent rebuild check |
| [REL-012](../ci-cd/RELEASE.md#rel-012) | profile notrun honesty |
| [REL-013](../ci-cd/RELEASE.md#rel-013) | release evidence join |
| [REL-014](../ci-cd/RELEASE.md#rel-014) | sbom and license proof |
| [REL-015](../ci-cd/RELEASE.md#rel-015) | scoped attestation subject |
| [REL-016](../ci-cd/RELEASE.md#rel-016) | independent attestation verification |
| [REL-017](../ci-cd/RELEASE.md#rel-017) | secret free evidence packet |
| [REL-018](../ci-cd/RELEASE.md#rel-018) | candidate release ledger |
| [REL-019](../ci-cd/RELEASE.md#rel-019) | audience and channel intent |
| [REL-020](../ci-cd/RELEASE.md#rel-020) | atomic no overwrite publish |
| [REL-021](../ci-cd/RELEASE.md#rel-021) | publish uncertainty resolution |
| [REL-022](../ci-cd/RELEASE.md#rel-022) | deployment packet boundary |
| [DEP-001](../ci-cd/DEPLOY.md#dep-001) | release custody only |
| [DEP-002](../ci-cd/DEPLOY.md#dep-002) | disabled by default |
| [DEP-003](../ci-cd/DEPLOY.md#dep-003) | target inventory |
| [DEP-004](../ci-cd/DEPLOY.md#dep-004) | stage approval |
| [DEP-005](../ci-cd/DEPLOY.md#dep-005) | production approval |
| [DEP-006](../ci-cd/DEPLOY.md#dep-006) | segregated deployment identity |
| [DEP-007](../ci-cd/DEPLOY.md#dep-007) | oidc claim binding |
| [DEP-008](../ci-cd/DEPLOY.md#dep-008) | short lived credential custody |
| [DEP-009](../ci-cd/DEPLOY.md#dep-009) | artifact binding |
| [DEP-010](../ci-cd/DEPLOY.md#dep-010) | plan fingerprint |
| [DEP-011](../ci-cd/DEPLOY.md#dep-011) | change intake lock |
| [DEP-012](../ci-cd/DEPLOY.md#dep-012) | preflight durability |
| [DEP-013](../ci-cd/DEPLOY.md#dep-013) | preflight cluster |
| [DEP-014](../ci-cd/DEPLOY.md#dep-014) | rolling mixed version gate |
| [DEP-015](../ci-cd/DEPLOY.md#dep-015) | progressive rollout |
| [DEP-016](../ci-cd/DEPLOY.md#dep-016) | private stage is not publish |
| [DEP-017](../ci-cd/DEPLOY.md#dep-017) | cancellation before effect |
| [DEP-018](../ci-cd/DEPLOY.md#dep-018) | cancellation after possible effect |
| [DEP-019](../ci-cd/DEPLOY.md#dep-019) | rollback eligibility |
| [DEP-020](../ci-cd/DEPLOY.md#dep-020) | rollback no automatic downgrade |
| [DEP-021](../ci-cd/DEPLOY.md#dep-021) | deployment completion |
| [DEP-022](../ci-cd/DEPLOY.md#dep-022) | delivery audit and cleanup |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L35: All CI/CD requirement IDs | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L1: SamuelDB · GitHub workflows and CI/CD contracts | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L33: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L33: literal candidate | Review context |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
