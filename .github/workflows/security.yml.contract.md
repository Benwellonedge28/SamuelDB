---
document_id: "SDB-DOC-3424955698C4662F393C"
title: "D0 CI security lane"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/security.yml"
contract_level: 4
design_path: ".github/workflows/security.yml.contract.md"
implementation_path: ".github/workflows/security.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-3424955698C4662F393C-01"]
test_ids: ["TEST-CI-3424955698C4662F393C-01"]
runtime_evidence: "NotRun"
---

# D0 CI security lane

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/security.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Actual P-SAFE transitive qualification, cryptographic provider approval, incident response, secret access.

## Requirement and invariants
**REQ-CI-3424955698C4662F393C-01** — Only the exact checkout action SHA and local approved reusable workflows are allowed. No write permissions, pull_request_target, inherited secrets or OIDC. Test fixtures come from reviewed control. Full security/unsafe generated/link closure stays NotRun.

## Integration
```text
Reviewed D0 policy, exact Git tree and trusted fixtures
    ↓
pinned action and regular-file/control checks; fixture results
```

## Scalability and resource safety
No semantic limit is imposed on supported document or companion counts by this contract. The current review policy enumerates approved paths; additions require a reviewed inventory revision. Jobs run in disposable hosted environments with bounded execution time; exhausted resources, canceled runs or partial evidence never count as a pass.

## Determinism and evidence
The assessed SHA, trusted control, evaluated tree, policy digest, run and attempt identify D0 evidence. JSON lane records and digest are independent of checkout iteration order. Release/deploy remain Blocked; Rust build and runtime remain NotRun.

## Errors and recovery
Unadmitted or malformed inputs yield a failing job. A canceled or interrupted attempt may be rerun on the same reviewed subject; do not reuse previous job success across attempts. Effectful phases are not activated.

## Security and serialization
Only reviewed read-only control code and permitted GitHub actions may execute; no production credentials or public release writes. Evidence is UTF-8 JSON or GitHub job status, not a product protocol; no secrets are included.

## Testing and acceptance
**TEST-CI-3424955698C4662F393C-01** — Altered control/workflow or executable source is rejected; local fixture suite executes, hosted runner trust and external advisories NotRun.

## Traceability
See [SEC-001–021; BLD-003–012](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
