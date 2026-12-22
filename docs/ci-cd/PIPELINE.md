---
document_id: "SDB-DOC-05F86A1473F90B7647CB"
title: "SamuelDB GitHub Actions and CI/CD topology"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/PIPELINE"
contract_level: 1
design_path: "docs/ci-cd/PIPELINE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "1f5a83e24a7425afd82b04f30124491164491b8027d63ca9442343c3eb81ff06"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6e8e7e690455bf56286081cae4faf1d116b6c571b382f0487d7a775f46646a4f"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB GitHub Actions and CI/CD topology

**Revision 139:** [CI/CD evidence invalidation and reopening](../implementation/470-r139-cicd-evidence-invalidation-and-requalification.md) provides 128 requalification decisions; NotRun.

**Revision 138:** [CI/CD job responsibilities and handoffs](../implementation/469-r138-cicd-job-responsibilities-and-handoffs.md) maps all 128 controls to their implementation owners and expected records. NotRun.

**Revision 137:** [CI/CD acceptance cases](../implementation/468-r137-cicd-acceptance-cases-and-evidence.md) indexes 128 paired cases plus eight integrated checks; all NotRun.

**Revision 136 · design only.** This document specifies future workflows. No YAML, jobs, repository settings, credentials, releases or deployments are created by this package. The [pinned main tree](https://github.com/Benwellonedge28/SamuelDB/tree/7f3fa81720bb4f64adade9c1f4fef7de55958b6e) has only the original design, README and license. The ZIP is a separate design candidate. The master’s sections 49–50 name CI and production criteria; this design explains how to turn those criteria into gated checks without widening qualified profiles.

## File and entrypoint ownership

The names below are planned. Check names and job roles are design identifiers, not installed GitHub settings. The lead check reports the required decision; helper workflows do not each become required branch statuses.

| Planned file | Future events and callable boundary | Job/result contract |
|---|---|---|
| `.github/workflows/check.yml` | `pull_request`; `merge_group` when a merge queue is used; protected-main `push` for same-commit evidence after runtime CI is adopted | Plan from event and protected policy; call the selected validation jobs; aggregate expected results for the exact candidate. Stable required check: **SamuelDB CI required**. This is the only emitter of that name. |
| `.github/workflows/format.yml` | Reusable helper with explicit typed inputs; no release permissions | Rust formatting when actual sources exist; Markdown, path, contract and workflow-policy checks as selected by the plan. |
| `.github/workflows/clippy.yml` | Reusable helper | Locked target/features and target-kind matrix; diagnostics and unsupported scope reported explicitly. No implicit all-features build or policy waiver. |
| `.github/workflows/test.yml` | Reusable helper | Unit/integration/conformance results per admitted tuple. A profile proof links to its own independent test oracles. |
| `.github/workflows/fuzz.yml` | Reusable bounded smoke helper and separately reviewed schedule/manual deep gate | Reproducible seed/corpus and resource bounds; unresolved target provenance blocks even a smoke test. Scheduled extra work never substitutes for required checks. |
| `.github/workflows/security.yml` | Reusable security checks; optional base-branch-only dependency schedule | Audit exact sources, actions, permissions, license and resolved dependencies, including compiler/build and generated Rust checks. Scope/age of any offline vulnerability snapshot is explicit. |
| `.github/workflows/release.yml` | Explicit authorised request from a trusted release path; protected ref and same-commit evidence required | Reproduce or independently verify artifact, provenance and inventory, then request separate publication approval. No execution or publication from PR evidence alone. No deployment in this file. |
| `.github/workflows/deploy.yml` | Proposed addition, default absent/disabled until a deployment target and authority exist; explicit approved request only | Consume an already qualified immutable release subject in one named environment. Approval, migration and recovery gates precede mutation. Stable outcomes distinguish staged, active, blocked and unknown. |

GitHub reusable workflows can only keep or reduce permissions along a call chain; never rely on a helper to elevate an insufficient calling token. To support a GitHub merge queue, subscribe to its event so required results can exist for the synthetic candidate. For job dependencies, explicitly arrange the reporting job to inspect failed/skipped upstream results; do not let ordinary dependent-job skipping accidentally look green. [GitHub workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax) · [GitHub trigger events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows) · [Reusing workflows](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows).

## Phase and decision table

| Phase | Preconditions | Evidence/result allowed | Stop condition |
|---|---|---|---|
| D0 · design governance | Exact design inventory and a trusted verifier supplied independently of untrusted candidate content | Documentation-only check record, explicit D0 capability marker | Missing/orphan companion, invalid path or edited decision policy without protected review. No Rust build or runtime claim. |
| CI-1 · first build | Actual tracked workspace, approved lock/toolchain and action refs, resolved P-SAFE closure, admitted G1-V plan | Locked build/validation at exact commit and target; first-build numeric, row completeness and snapshot isolation controls | Missing same-commit evidence, unsupported provider or mismatch between planned scope and actual actions. No network, durability or optional profile inference. |
| CI-2 · optional qualification | Separate named profile, target/provider/runtime coverage and independent evidence | Exact profile qualification only | A skipped/unavailable profile or compromised control cannot be labelled passed. D1C synthetic, durable-host, SDL/SQL and cluster remain separate from G1-V. |
| R · release custody | Trusted same-commit qualification, independent inventory, immutable digest, verification policy and approval | Candidate provenance and approved publish receipt, separately recorded | Unsigned/unverified/ambiguous artifact, stale run or approval for a different digest. No deployment authority. |
| P · deployment | Explicit environment and rollout intent, approved release digest, readiness/backup compatibility and protected permission | Separate staged/active/blocked or unknown operator receipt with exact environment | Abort before mutation when prerequisites fail; after possible mutation resolve original attempt before retry, pointer changes or rollback. |

These phase labels are CI documentation, not engine protocol names. Repository rulesets, merge queue, GitHub-hosted runners, private repository attestations, and protected environment controls depend on actual platform and account capability. Do not assume availability; use an independently approved equivalent or keep the affected gate disabled. [GitHub rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) · [GitHub environment protection](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments).

## Required gate protocol

The expected plan is derived independently of candidate-supplied job results and binds repository identity, event, candidate commit (and base where applicable), profile, policy revision, workflow identity, run/attempt and sorted required tuple IDs. A tuple includes pinned toolchain and dependency lock digest, target triple, feature set, target kind and declared test/qualification suite. Documentation-only changes still run the stable gate; use a positive allowlist and require a machine-readable reason per not-applicable lane. Changes to manifests, feature policy, build inputs, workflow definitions or gate scripts are not treated as documentation-only. For unknown diff, choose the wider applicable matrix or block; never a missing-check bypass.

Expected tuple minus observed same-context required tuple must be empty. Reject stale runs, duplicate contradictory evidence, mixed attempts, and missing/skipped/canceled jobs required by the selected plan. An acceptable expected refusal **inside an executed test** is distinct from skipping the job. On whole-run cancellation the missing/canceled required check remains blocking until a valid new attempt; an in-workflow reporter is not guaranteed to run. Workflows that lack trusted bootstrap cannot prove their own mutation. Pin the gate verifier to a protected revision or independent immutably reviewed control and review updates under separate ownership. Never execute base-privileged validation using untrusted scripts, package builds or runner selection.

Synthetic acceptance suite for the future gate: complete same-SHA plan passes; docs-only plan still emits the check; one expected job Skipped blocks; required result for a neighboring SHA blocks; duplicate success/failure blocks; merge-group uses its synthetic SHA, not cached PR head; release request with passing PR but no trusted same-commit result blocks; deployment with verified artifact but wrong environment approval blocks without target calls. Use the [complete Rust worksheets](../implementation/466-r135-complete-implementation-evidence-index.md#all-active-file-evidence-worksheets) for engine evidence, not as proof that a workflow ran.

## Adoption order and acceptance

1. Review and land the Markdown design separately. Read the tracked Git tree and settings before installing rules. Retain an explicit no-executable-workflow statement for the current ZIP.
2. Once authorized to implement, introduce the least-privileged D0 candidate in a test fixture repository or designated non-release branch; prove negative inventory and permission fixtures and exact report names. Configure required checks only after confirming the expected trigger produces the check, including a merge group if enabled. Require protected review of changes to control workflows and policy.
3. Adopt CI-1 only after the workspace and exact Safe Rust targets exist and the fixture owner can run [G1-V acceptance](../implementation/88-g1v-acceptance-and-release-order.md). G1-V’s one native writer and coherent pinned readers are distinct from runner concurrency controls. Add independently qualified optional profiles separately.
4. Enable release custody, then individual deployment environments under separate approval and only after actual host/provider, compatibility and restore evidence exists. Publish neither example secrets nor default production targets. Keep release and deployment writes unavailable if the platform cannot enforce the policy.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L44: literal candidate | Review context |
| Scope | L42: literal candidate | Review context |
| Ownership | L11: File and entrypoint ownership | Review section |
| Does not own | L26: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L52: literal candidate | Review context |
| Invariants | L26: literal candidate | Review context |
| Architecture | L1: SamuelDB GitHub Actions and CI/CD topology | Review section |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L26: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L46: literal candidate | Review context |
| Behaviour | L44: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L28: Phase and decision table | Review section |
| Integration | L26: literal candidate | Review context |
| Concurrency | L42: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L44: literal candidate | Review context |
| Security | L51: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L26: literal candidate | Review context |
| Reliability | L46: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L42: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L42: literal candidate | Review context |
| Extensibility | L52: literal candidate | Review context |
| Configuration | L42: literal candidate | Review context |
| Observability | L44: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L42: literal candidate | Review context |
| Testing | L48: Adoption order and acceptance | Review section |
| Implementation plan | L42: literal candidate | Review context |
| Acceptance criteria | L48: Adoption order and acceptance | Review section |
| Traceability | L44: literal candidate | Review context |
| Design decisions | L13: literal candidate | Review context |
| Risks | L46: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L26: literal candidate | Review context |
| Revision history | L42: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L12–28, File and entrypoint ownership; L14: The names below are planned. Check names and job roles are design identifiers, not installed GitHub settings. The lead check reports the required decision; helper workflows do not each become required branch statuses. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L12–28, File and entrypoint ownership; L14: The names below are planned. Check names and job roles are design identifiers, not installed GitHub settings. The lead check reports the required decision; helper workflows do not each become required branch statuses. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L49–56, Adoption order and acceptance; L51: 1. Review and land the Markdown design separately. Read the tracked Git tree and settings before installing rules. Retain an explicit no-executable-workflow statement for the current ZIP. | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
