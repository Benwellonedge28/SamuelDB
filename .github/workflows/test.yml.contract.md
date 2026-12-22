---
document_id: "SDB-DOC-9041C82ED42452E1E997"
title: "Unit, integration and compatibility admission"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/test.yml"
contract_level: 4
design_path: ".github/workflows/test.yml.contract.md"
implementation_path: ".github/workflows/test.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-9041C82ED42452E1E997-01"]
test_ids: ["TEST-CI-9041C82ED42452E1E997-01"]
runtime_evidence: "NotRun"
---

# Unit, integration and compatibility admission

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/test.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Inventing Cargo test targets, qualifying optional features, migration or production effects.

## Requirement and invariants
**REQ-CI-9041C82ED42452E1E997-01** — Future test runner must consume admitted target tuple, independently specified expected test inventory and exact fixture/oracle revision; zero tests, missing shards and wrong target fail. No Cargo or database invocation today.

## Integration
```text
Explicit named profile
    ↓
Blocked in D0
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
**TEST-CI-9041C82ED42452E1E997-01** — Admission script exits 1; no unit or integration pass inferred from design. G1-V/other runtime tests NotRun.

## Traceability
See [VAL-016–018, VAL-021; CON-001–018](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
