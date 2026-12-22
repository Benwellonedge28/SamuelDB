---
document_id: "SDB-DOC-B864B524948D539F3DB8"
title: "D0 scope and approved inventory"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 1
status: "draft"
implementation_status: "candidate-not-host-qualified"
component: ".github/ci/policy.json"
contract_level: 4
design_path: ".github/ci/policy.json.contract.md"
implementation_path: ".github/ci/policy.json"
parent_contract: "docs/ci-cd/PIPELINE.md"
dependencies: []
requirement_ids: ["REQ-CI-B864B524948D539F3DB8-01"]
test_ids: ["TEST-CI-B864B524948D539F3DB8-01"]
runtime_evidence: "NotRun"
---

# D0 scope and approved inventory

## Ownership
This file owns the CI/CD responsibility for `.github/ci/policy.json`, limited to the current candidate D0 installation.

## Does not own
This file does not own Inventing runtime tuples, authorizing a new companion or provider, consuming candidate policies.

## Requirement and invariants
**REQ-CI-B864B524948D539F3DB8-01** — Exact 670 unique Rust role mappings, including retired C trace and held encryption. Three D0 lanes; no runtime contexts; release/deploy false. Inventory has no semantic file-count limit; additions and stage changes require protected reviewed policy revisions.

## Integration
```text
Reviewed pinned source companion path map and role dispositions
    ↓
verifier plan identity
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
**TEST-CI-B864B524948D539F3DB8-01** — Verifier rejects inventory mismatch, deleted companion or changed held role. Policy read from trusted Git object, hash-bound to attempt.

## Traceability
See [VAL-005–006; BLD-001–002; SEC-001](../../docs/ci-cd/PIPELINE.md), [job graph](../../docs/ci-cd/JOB-GRAPH.md), [acceptance](../../docs/ci-cd/ACCEPTANCE.md), and [invalidation](../../docs/ci-cd/INVALIDATION.md). This candidate does not supersede the 128 governing controls or certify D4/D5 runtime support.
