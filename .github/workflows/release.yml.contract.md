---
document_id: "SDB-DOC-460FE4A2AEC383956E3B"
title: "Release custody admission"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/release.yml"
contract_level: 4
design_path: ".github/workflows/release.yml.contract.md"
implementation_path: ".github/workflows/release.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-460FE4A2AEC383956E3B-01"]
test_ids: ["TEST-CI-460FE4A2AEC383956E3B-01"]
runtime_evidence: "NotRun"
---

# Release custody admission

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/release.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Release artifact construction, registry publication, signatures, release approval or deployment.

## Requirement and invariants
**REQ-CI-460FE4A2AEC383956E3B-01** — Separate release plan, package, rebuild, attestation, verification, publication and read-back once qualified. Current job is read-only admission with empty permissions; exact main ref and request must agree, then independently missing evidence blocks. No tags, credentials, artifacts or release mutation.

## Integration
```text
Explicit manual main request binding exact current SHA
    ↓
Blocked in D0, no write effect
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
**TEST-CI-460FE4A2AEC383956E3B-01** — Correct and mismatched request both fail before effects; syntax and bash checked locally. Independent build/release execution NotRun.

## Traceability
See [REL-001–022; P099–P100](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
