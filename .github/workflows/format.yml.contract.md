---
document_id: "SDB-DOC-5DF9E1B0D246BF5E4622"
title: "D0 design format and metadata verification"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/format.yml"
contract_level: 4
design_path: ".github/workflows/format.yml.contract.md"
implementation_path: ".github/workflows/format.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-5DF9E1B0D246BF5E4622-01"]
test_ids: ["TEST-CI-5DF9E1B0D246BF5E4622-01"]
runtime_evidence: "NotRun"
---

# D0 design format and metadata verification

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/format.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Rendering every Markdown document, semantic proof, Rust formatting or Cargo doc.

## Requirement and invariants
**REQ-CI-5DF9E1B0D246BF5E4622-01** — Only trusted verify.py from base runs. It reads Git blob bytes; it does not execute proposed content. Counts and exact policy inventory, duplicate IDs, parent cycles and explicit encryption hold checked. Rust formatting remains NotRun until admitted implementation.

## Integration
```text
Reviewed plan phase and exact candidate Git tree
    ↓
UTF-8 and MSDS metadata/ownership/parent/Rust companion inventory report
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
**TEST-CI-5DF9E1B0D246BF5E4622-01** — Run independent positive and negative metadata fixtures; full known tree yields 669 active and one retired Rust mapping. Missing or duplicate mapping refuses. Hosted execution NotRun.

## Traceability
See [VAL-006, VAL-012, VAL-015, VAL-023](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
