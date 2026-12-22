---
document_id: "SDB-DOC-85883F14C29F705D81DE"
title: "Fuzz smoke and deep qualification admission"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/workflows/fuzz.yml"
contract_level: 4
design_path: ".github/workflows/fuzz.yml.contract.md"
implementation_path: ".github/workflows/fuzz.yml"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-85883F14C29F705D81DE-01"]
test_ids: ["TEST-CI-85883F14C29F705D81DE-01"]
runtime_evidence: "NotRun"
---

# Fuzz smoke and deep qualification admission

## Ownership
This file owns the CI/CD responsibility for `.github/workflows/fuzz.yml`, limited to the current candidate D0 installation.

## Does not own
This file does not own Fuzz target generation, unapproved nightly toolchain, production corpus or unbounded work.

## Requirement and invariants
**REQ-CI-85883F14C29F705D81DE-01** — Require verified target/source, seed/corpus, resource policy, exact planned tuple and reproducible crash evidence before enabling smoke or scheduled deep jobs. No schedule or fuzz execution today.

## Integration
```text
Requested named profile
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
**TEST-CI-85883F14C29F705D81DE-01** — Admission exits 1. No fuzz outcome or coverage claim; runtime NotRun.

## Traceability
See [VAL-019–020; BLD-001–007](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
