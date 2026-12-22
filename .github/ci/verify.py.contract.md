---
document_id: "SDB-DOC-0A45548C6A381A899F40"
title: "Trusted D0 verifier"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/ci/verify.py"
contract_level: 4
design_path: ".github/ci/verify.py.contract.md"
implementation_path: ".github/ci/verify.py"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-0A45548C6A381A899F40-01"]
test_ids: ["TEST-CI-0A45548C6A381A899F40-01"]
runtime_evidence: "NotRun"
---

# Trusted D0 verifier

## Ownership
This file owns the CI/CD responsibility for `.github/ci/verify.py`, limited to the current candidate D0 installation.

## Does not own
This file does not own Authorizing protected branches, generic YAML validation, semantic design equivalence, application implementation.

## Requirement and invariants
**REQ-CI-0A45548C6A381A899F40-01** — Only exact regular Git blobs; positive allowlist, no symlinks/submodules/executable inputs or unadmitted source; control identity and current parent/link IDs checked; no interpretation of candidate scripts. Malformed input blocks. D0 metadata schema is one-line JSON-compatible fields in existing front matter, not a general YAML reader.

## Integration
```text
Git commit objects, trusted policy and explicit event identity
    ↓
deterministic JSON lane results and same-attempt digest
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
**TEST-CI-0A45548C6A381A899F40-01** — Run all trusted fixtures locally and inspect full baseline plus bootstrap Git fixture. Host actions and engine tests NotRun.

## Traceability
See [VAL-001–011, VAL-022–023, SEC-001–006](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
