---
document_id: "SDB-DOC-49E5D7E066701FC0A3BD"
title: "Implementation contract: samueldb-wal"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 151
status: "draft"
implementation_status: "not-assessed"
component: "wal"
contract_level: 2
design_path: "docs/implementation/crates/wal.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["storage-api","encoding","platform","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-49E5D7E066701FC0A3BD-R151-01","REQ-49E5D7E066701FC0A3BD-R151-02"]
test_ids: ["TEST-49E5D7E066701FC0A3BD-EFF5EF978D","TEST-49E5D7E066701FC0A3BD-R151-01","TEST-49E5D7E066701FC0A3BD-R151-02"]
referenced_requirement_ids: ["F11"]
prior_document_sha256: "dba3a2e38d6a6b0c58dfdb13f0659300e1214693265708501f3e5d71998bd967"
source_revision: "Rev145"
coverage_status: "R151 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "48e7fcb471359a6b6a03f46ac7405198ceece4693c6c5b7eb6c8b9333b68acff"
paired_requirement_tests: [{"requirement":"REQ-49E5D7E066701FC0A3BD-R151-01","test":"TEST-49E5D7E066701FC0A3BD-R151-01","status":"NotRun"},{"requirement":"REQ-49E5D7E066701FC0A3BD-R151-02","test":"TEST-49E5D7E066701FC0A3BD-R151-02","status":"NotRun"}]
---

# Implementation contract: samueldb-wal

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** WalWriter,WalRecord,WalPosition,DurableBarrier.
**Behavior:** Append ordered F1 records, report definitive or unknown barrier, parse validated prefix. Does not publish state.
**Allowed direct internal dependencies:** [storage-api](storage-api.md), [encoding](encoding.md), [platform](platform.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F11](../FEATURE-REGISTER.md#f11).
**Authority contracts:** [04-wal-and-local-commit](../04-wal-and-local-commit.md).

## Acceptance and failure handling
Compare active incomplete tail vs sealed corruption; interrupted response cannot flip valid prior commit.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-wal/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-wal/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-wal/src/log.rs` | **log:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-wal/src/record.rs` | CV1 logical effects and F1 kind -> framed TxBegin/Mutation/Intent/Commit; validate strict field/ordinal rules. | Reject bad begin/end span and wrong digest with corruption diagnostics. |
| `crates/samueldb-wal/src/sequence.rs` | **sequence:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-wal/src/writer.rs` | Ordered records + authorized writer fence -> append after checked sizing, then barrier only through flush. | After short write retain safe state; no unqualified ACK. |
| `crates/samueldb-wal/src/reader.rs` | Manifest/segment identity + bounded offsets -> ordered checked records ending at acceptable tail status. | Differentiate sealed corruption and incomplete active tail without skipping required positions. |
| `crates/samueldb-wal/src/flush.rs` | **flush:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-wal/src/archive.rs` | **archive:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-wal/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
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
| Algorithms | L13: literal candidate | Review context |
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
| Persistence | L1: Implementation contract: samueldb-wal | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-49E5D7E066701FC0A3BD-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

WAL owns bounded ordered F1 append/read/validation and returned physical/proven cover evidence under admitted provider identity and resource grants. Direct ceiling storage-api/platform/encoding/core/resource/error; transaction coordinates frozen logical effects and caller publication; recovery, checkpoint and backup select authority/retention.

Controlling and related design paths: [04-wal-and-local-commit.md](../04-wal-and-local-commit.md) · [65-wal-payload-and-chain-encoding.md](../65-wal-payload-and-chain-encoding.md) · [56-terminal-outcome-and-wal-decision-format.md](../56-terminal-outcome-and-wal-decision-format.md) · [90-d1c-genesis-rotation-and-ack.md](../90-d1c-genesis-rotation-and-ack.md) · [346-r051-wal-checkpoint-contract.md](../346-r051-wal-checkpoint-contract.md) · [91-d1c-crash-evidence-matrix.md](../91-d1c-crash-evidence-matrix.md) · [writer.contract.md](../../../crates/samueldb-wal/src/writer.contract.md) · [flush.contract.md](../../../crates/samueldb-wal/src/flush.contract.md) · [reader.contract.md](../../../crates/samueldb-wal/src/reader.contract.md) · [validation.contract.md](../../../crates/samueldb-wal/src/validation.contract.md) · [archive.contract.md](../../../crates/samueldb-wal/src/archive.contract.md).

### Normative behaviour and paired verification

**REQ-49E5D7E066701FC0A3BD-R151-01.** MUST preserve the distinctions admitted logical batch, positively written exact physical extent, validated contiguous terminal evidence, qualified covered barrier, and separately published owner result. WAL cannot issue transactional success or definite abort from append/read/parse. G1-V remains WAL-free.

**TEST-49E5D7E066701FC0A3BD-R151-01 (NotRun; verifies REQ-49E5D7E066701FC0A3BD-R151-01).** Synthetic D1C append complete terminal but lose barrier reply; verify no next ordinary writer and outcome remains unresolved. Recovery qualifies exact scoped persistence and transaction owner may publish original result once; WAL emits no client ACK. Requested G1-V durable mode refuses rather than opening WAL.

**REQ-49E5D7E066701FC0A3BD-R151-02.** MUST stop at invalid required history and preserve abort-only physical terminal and chain coverage separately from logical commit positions. Optional archive extends only verified enrolled lineage; missing proof never reclassified as clean EOF or accepted by contiguous logical positions.

**TEST-49E5D7E066701FC0A3BD-R151-02 (NotRun; verifies REQ-49E5D7E066701FC0A3BD-R151-02).** Sealed chain commits c1 and c2 with an abort-only object between. Remove that member or damage required frame with recognizable later terminal: no complete validated coverage or H1 publication. Separately torn unrequired active suffix remains observation only, no in-place truncation or fabricated abort.

### Applicability and open decisions

Qualified G2 local durable candidate formats; optional H1 and protection independent. No G1-V durability, cross-shard decision owner, checkpoint authority or production deployment.

**Open before D4:** Actual provider, activation, exact versioned public API and independent crash/snapshot/recovery evidence remain unresolved for D4, implementation tests NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.
