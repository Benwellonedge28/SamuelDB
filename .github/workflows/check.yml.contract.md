---
document_id: "SDB-DOC-8E631E991C47F3A32686"
title: "Required CI orchestration"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/check.yml"
contract_level: 4
design_path: ".github/workflows/check.yml.contract.md"
implementation_path: ".github/workflows/check.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-8E631E991C47F3A32686-01"]
test_ids: ["TEST-CI-8E631E991C47F3A32686-01"]
runtime_evidence: "NotRun"
---

# Required CI orchestration

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/check.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Branch protection, owner approval, runtime activation, artifact publication.

## Requirement and invariants
**REQ-CI-8E631E991C47F3A32686-01** — Reject missing bootstrap, altered protected inputs, failed/cancelled/skipped lanes and mismatched identity digests. PR uses two exact parents; merge-group uses exact synthetic head and base. Push is main-only, subject binds current reviewed commit. One stable check name.

## Integration
```text
Exact candidate/control/proposed SHAs, source event, trusted D0 policy
    ↓
plan, two independent reusable jobs, final stable check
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
**TEST-CI-8E631E991C47F3A32686-01** — Local fixture: PR base/head mismatch refuses; successful two lanes must share plan identity; absent or mismatching output is nonzero. Hosted PR and merge-group checks NotRun.

## Traceability
See [VAL-001–011, VAL-023, SEC-001–006](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
