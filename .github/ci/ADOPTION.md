---
document_id: "SDB-DOC-CI-D0-ADOPTION-199"
title: "SamuelDB CI/CD installation and phase adoption"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: "GitHub Actions D0 installation"
contract_level: 2
design_path: ".github/ci/ADOPTION.md"
implementation_path: null
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-D0-ADOPTION-01"]
test_ids: ["TEST-CI-D0-ADOPTION-01"]
runtime_evidence: "NotRun"
---

# SamuelDB CI/CD adoption

This candidate targets merged Rev198 (main commit `1cec956910d933f9af1bde58e7d3ef1e8bb28666`, tree `0d3b5acd65cfdb70b294cb6f9ea431a0ae9e51d4`). There was no Cargo workspace, Rust source, or existing workflow in that tree. The eight planned workflow filenames and 128 controls remain governed by [PIPELINE](../../docs/ci-cd/PIPELINE.md), [JOB-GRAPH](../../docs/ci-cd/JOB-GRAPH.md), [ACCEPTANCE](../../docs/ci-cd/ACCEPTANCE.md), and [INVALIDATION](../../docs/ci-cd/INVALIDATION.md).

## Ownership and phase boundary

| Workflow | Executable present behavior | Qualification held |
| --- | --- | --- |
| check.yml | Pull request, merge group and main push; plan, format, security and stable aggregate | Runtime CI-1/CI-2 |
| format.yml | Trusted Git-tree MSDS inventory, IDs and metadata validation | Rustfmt / cargo doc |
| security.yml | Trusted negative fixtures, pin/control/path and privilege screen | Actual dependency safety, generated/link inspection and advisories |
| clippy.yml | Callable, fail-closed admission; not called by D0 | Cargo targets, lock, toolchain and P-SAFE graph |
| test.yml | Callable, fail-closed admission; not called by D0 | Unit/integration/conformance/compatibility runtime |
| fuzz.yml | Callable, fail-closed admission; no schedule | Smoke/deep fuzz target, corpus and budgets |
| release.yml | Manual main admission, nonzero Blocked; no publication | Reproducibility, signing, inventory, approval, read-back |
| deploy.yml | Callable only, no caller; nonzero Blocked | Named environment, qualified immutable release, fencing, backup and recovery |

No semantic limit on document counts is imposed. The policy is a versioned inventory, not an arbitrary cap. No feature-specific implementation is added; the encryption hold and strict P-SAFE remain controlling. A D0 green check does not certify semantic consistency of all designs, runtime, release or production.

## Trust bootstrap and installation

**REQ-CI-D0-ADOPTION-01:** Do not designate the aggregate check as required until the exact bootstrap candidate is independently reviewed and an operator verifies actual repository protection. The current main has no trusted verifier. An initial PR will intentionally block with “reviewed D0 control is not yet installed in the base.” This is not a CI failure to bypass with a dummy check. Review the local candidate and its tests independently; exercise it in a reviewed non-release fixture/repository before adoption. Only the owner may approve an initial control installation. Then configure protected main, review of changes to workflow/control/policy paths by an independent trusted owner, and the exact GitHub check source. A candidate-controlled workflow alone cannot prove its own integrity; a ruleset or externally reviewed required workflow is needed. Do not assume ruleset, merge queue, hosted runner or protection availability. No repository settings are changed by these files.

Once reviewed controls are installed, PR and merge-group jobs extract the trusted verifier, policy and test fixtures from the evaluated base Git object. All proposed documents are inert Git blobs; candidate-controlled code never executes in a privileged context. The entire current D0 permitted surface is checked, not a guessed diff. A modification to protected executable inputs blocks until independently reviewed policy adoption. A main push uses that protected commit after approval; its status is not evidence the branch is protected.

The PR workflow binds exact merge commit parents to the supplied base and submitted head. The merge-group head and ancestry are checked independently. The aggregate checks success of all three named jobs AND equality of the plan, format and security identity digests. Neither a manual admission run nor a neighboring SHA counts as the required check. Cancellation leaves no successful proof.

## Runtime and delivery gating

Do not enable CI-1 because D0 succeeds. First qualify the real workspace, selected Rust toolchain and lock, exact build-target ledger, host/dev/target feature graph and P-SAFE source/generated/link closure. Implement the approved G1-V runtime commands and independent acceptance/fixture inventory, then the optional profiles separately. A blocked lane must not be converted to a skipped pass. Follow the specific [BUILD](../../docs/ci-cd/BUILD.md), [CONFORMANCE](../../docs/ci-cd/CONFORMANCE.md) and [SECURITY](../../docs/ci-cd/SECURITY.md) contracts.
Release and deployment must be enabled through separately reviewed implementation and owner approval, not a YAML flag alone. Follow [RELEASE](../../docs/ci-cd/RELEASE.md) and [DEPLOY](../../docs/ci-cd/DEPLOY.md). Release requires immutable digest, independent evidence, signing/publication intent and custody receipt; deployment requires approved named environment, compatibility, backup and recovery, fencing and authoritative attempt resolution. No automatic publication, deployment or rollback exists in D0.

## Test and evidence

**TEST-CI-D0-ADOPTION-01:** Run trusted unit fixtures and full inventory check on exact input; test real Git-object positive and blocked cases; validate workflow syntax independently; only after human-reviewed installation test PR, merge group if enabled, and main push on GitHub. Runtime, release, deployment and hosted proof are NotRun. Check the separate verification register supplied with the package for actual local evidence.
