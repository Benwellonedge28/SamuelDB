---
document_id: "SDB-DOC-C23F43B417E85480642D"
title: "D0 verifier fixtures"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/ci/test_verify.py"
contract_level: 4
design_path: ".github/ci/test_verify.py.contract.md"
implementation_path: ".github/ci/test_verify.py"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-C23F43B417E85480642D-01"]
test_ids: ["TEST-CI-C23F43B417E85480642D-01"]
runtime_evidence: "NotRun"
---

# D0 verifier fixtures

## Ownership
This file owns the CI/CD responsibility for `.github/ci/test_verify.py`, limited to the current candidate D0 installation.

## Does not own
This file does not own Testing engine runtime, P-SAFE proof or hosted branch protection.

## Requirement and invariants
**REQ-CI-C23F43B417E85480642D-01** — Exercise metadata, whole-tree surface, exact PR/push/merge-group identity and refusal for source/manifests/control mutations. Mocked Git values prove verifier logic only; actual Git object integration checked separately. No network, subprocess effects from candidate content or product tests.

## Integration
```text
Trusted standard-library test cases
    ↓
positive and negative assertions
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
**TEST-CI-C23F43B417E85480642D-01** — 27 local unit fixtures execute through unittest; tests are collected by separate suite, not declared as runtime proofs. Hosted execution NotRun.

## Traceability
See [VAL-004–011; SEC-001–006](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
