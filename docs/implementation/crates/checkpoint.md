---
document_id: "SDB-DOC-377F5032B356754B68CF"
title: "Implementation contract: samueldb-checkpoint"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "checkpoint"
contract_level: 2
design_path: "docs/implementation/crates/checkpoint.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["storage-api","wal","mvcc","catalog","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-377F5032B356754B68CF-R151-01","REQ-377F5032B356754B68CF-R151-02","REQ-377F5032B356754B68CF-R166-01"]
test_ids: ["TEST-377F5032B356754B68CF-EFF5EF978D","TEST-377F5032B356754B68CF-R151-01","TEST-377F5032B356754B68CF-R151-02","TEST-377F5032B356754B68CF-R166-01"]
referenced_requirement_ids: ["F11","F19"]
prior_document_sha256: "3e049aaa2c04e5302cd2b9c78e9d40637f5951d6b348a10c77a1811620da5e25"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39080ccc03a7a5605aff48e929b3810785e52ca15380d6913c49c4f5ed164b43"
paired_requirement_tests: [{"requirement":"REQ-377F5032B356754B68CF-R151-01","test":"TEST-377F5032B356754B68CF-R151-01","status":"NotRun"},{"requirement":"REQ-377F5032B356754B68CF-R151-02","test":"TEST-377F5032B356754B68CF-R151-02","status":"NotRun"},{"requirement":"REQ-377F5032B356754B68CF-R166-01","test":"TEST-377F5032B356754B68CF-R166-01","status":"NotRun"}]
---

# Implementation contract: samueldb-checkpoint

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** CheckpointPlan,SnapshotRoot,Watermark,ReclaimDecision.
**Behavior:** Capture authoritative generation under supplied frontier; publish durable metadata and calculate retention floor.
**Allowed direct internal dependencies:** [storage-api](storage-api.md), [wal](wal.md), [mvcc](mvcc.md), [catalog](catalog.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F11](../FEATURE-REGISTER.md#f11), [F19](../FEATURE-REGISTER.md#f19).
**Authority contracts:** [03-native-storage-protocol](../03-native-storage-protocol.md), [04-wal-and-local-commit](../04-wal-and-local-commit.md).

## Acceptance and failure handling
Kill at each publish barrier; no unsafe old WAL reclamation or receipt loss.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-checkpoint/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-checkpoint/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | **checkpoint:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-checkpoint/src/coordinator.rs` | **coordinator:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-checkpoint/src/metadata.rs` | **metadata:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-checkpoint/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L7: literal candidate | Review context |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L1: Implementation contract: samueldb-checkpoint | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L13: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-377F5032B356754B68CF-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Checkpoint owner accepts coherent authoritative data/catalog/policy and terminal physical cut from existing authorities, defines bounded private candidate and qualified generation handoff, publishes durable metadata under current fenced provider and computes retention eligibility. Logical commit, WAL decision, restore and cleanup decisions remain their owning components.

Controlling and related design paths: [57-restart-checkpoint-and-durability-evidence.md](../57-restart-checkpoint-and-durability-evidence.md) · [346-r051-wal-checkpoint-contract.md](../346-r051-wal-checkpoint-contract.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../412-r069-checkpoint-receipt-evidence-retirement.md) · [coordinator.contract.md](../../../crates/samueldb-checkpoint/src/coordinator.contract.md) · [crash_recovery.contract.md](../../../tests/integration/crash_recovery.contract.md).

### Normative behaviour and paired verification

**REQ-377F5032B356754B68CF-R151-01.** MUST enforce one coherent frozen cut and exact required members including terminal outcomes, then preserve prior authority until all independently verified qualified publication barriers establish selected successor. Active writers may continue under separately retained same-branch history; publication never rewrites a transaction decision or advances logical position on its own.

**TEST-377F5032B356754B68CF-R151-01 (NotRun; verifies REQ-377F5032B356754B68CF-R151-01).** NotRun: pin c20/a20, append abort a21 and committed c21 under writer authority while building candidate. Missing abort a21 blocks successor even if data digest matches expected. Complete exact candidate plus qualified post-base history, fence, member/manifest/slot/namespace proof establishes appropriate checkpoint generation only; independently query commit frontier and outcome identities unchanged by checkpoint.

**REQ-377F5032B356754B68CF-R151-02.** MUST distinguish published checkpoint evidence and separate current retention decision. Prove every surviving authority slot and active chain plus explicit reader/backup/restore/proof dependency before reclaim authorization; actual deletion, accounting credit and recovery readiness require independently owned evidence.

**TEST-377F5032B356754B68CF-R151-02 (NotRun; verifies REQ-377F5032B356754B68CF-R151-02).** NotRun: execute synthetic checkpoint power-loss/namespace-result matrix, keep reader and backup pins through unknown publication. Resolve same attempt then revalidate current roots and protected references, no reclaim until exact owners permit; required old WAL remains despite higher valid generation. Check physical cleanup proof and independent authorized receipt lookup after an eligible WAL retirement.

### Applicability and open decisions

Only explicitly qualified durable profile; no G1-V durability claim, B1 capture or C1 acknowledgement authority. No new direct dependencies or storage formats introduced; dependency ceiling remains storage-api/wal/mvcc/catalog/core/resource/error.

**Open before D4:** Actual engine/authority interfaces, end-to-end durable media/fence qualification, independent epoch and receipt evidence, runtime and D4 review remain open.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../76-d1c-backup-cut-and-publication.md) · [90-d1c-genesis-rotation-and-ack.md](../90-d1c-genesis-rotation-and-ack.md).

**REQ-377F5032B356754B68CF-R166-01.** A mode3 checkpoint handoff MUST bind H and complete sealed/covered allocation evidence independently from F/E and eligible outcomes, and retain required source pins until qualified custody transfer; staged archive does not select a successor or authorize reclaim.

**TEST-377F5032B356754B68CF-R166-01 (NotRun; verifies REQ-377F5032B356754B68CF-R166-01).** NotRun: Supply two position-zero checkpoints with matching rows and H but distinct allocation origin. Candidate missing exact origin cannot replace chosen authority or release retention.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
