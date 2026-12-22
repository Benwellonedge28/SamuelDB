---
document_id: "SDB-DOC-FD8009E2DC3F94A90CF5"
title: "Deployment admission, disabled by default"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/deploy.yml"
contract_level: 4
design_path: ".github/workflows/deploy.yml.contract.md"
implementation_path: ".github/workflows/deploy.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-FD8009E2DC3F94A90CF5-01"]
test_ids: ["TEST-CI-FD8009E2DC3F94A90CF5-01"]
runtime_evidence: "NotRun"
---

# Deployment admission, disabled by default

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/deploy.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Production target selection, deployment, migrations, automatic rollback or registry writes.

## Requirement and invariants
**REQ-CI-FD8009E2DC3F94A90CF5-01** — No direct trigger, secrets, environments, writes or caller. Future qualified operator must bind release digest, environment approval, backup, compatibility, fence, readiness, recovery and original attempt resolution. No automatic rollback.

## Integration
```text
Future reusable call binding digest and named environment
    ↓
Blocked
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
**TEST-CI-FD8009E2DC3F94A90CF5-01** — Admission exits 1 without target interactions. Actual deployment and recovery NotRun.

## Traceability
See [DEP-001–022](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
