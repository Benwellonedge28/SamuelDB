---
document_id: "SDB-DOC-F79950DB8A14A63DCB9D"
title: "Implementation contract: samueldb-storage-memory"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 150
status: "draft"
implementation_status: "not-assessed"
component: "storage-memory"
contract_level: 2
design_path: "docs/implementation/crates/storage-memory.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["storage-api","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-F79950DB8A14A63DCB9D-R150-01","REQ-F79950DB8A14A63DCB9D-R150-02"]
test_ids: ["TEST-F79950DB8A14A63DCB9D-EFF5EF978D","TEST-F79950DB8A14A63DCB9D-R150-01","TEST-F79950DB8A14A63DCB9D-R150-02"]
referenced_requirement_ids: ["F03"]
prior_document_sha256: "9fc234ece46fc0f82688fa620d38bfd1b02e574f4e30db73b0fe4d81148cb15b"
source_revision: "Rev145"
coverage_status: "R150 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7d2048143d0c66d912b9905247bb369b2c03e4ab6b3695c282daad3b3b3ec152"
paired_requirement_tests: [{"requirement":"REQ-F79950DB8A14A63DCB9D-R150-01","test":"TEST-F79950DB8A14A63DCB9D-R150-01","status":"NotRun"},{"requirement":"REQ-F79950DB8A14A63DCB9D-R150-02","test":"TEST-F79950DB8A14A63DCB9D-R150-02","status":"NotRun"}]
---

# Implementation contract: samueldb-storage-memory

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** MemoryStore,GenerationMap,SnapshotBlob.
**Behavior:** Use deterministic maps and immutable frozen versions; return Unsupported for durable barrier, not synthetic durable receipt.
**Allowed direct internal dependencies:** [storage-api](storage-api.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F03](../FEATURE-REGISTER.md#f03).
**Authority contracts:** [14-storage-provider-qualification](../14-storage-provider-qualification.md).

## Acceptance and failure handling
Common read/write suite and explicit frame truncation simulation in reference harness.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-storage-memory/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-storage-memory/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-storage-memory/src/engine.rs` | **engine:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-storage-memory/src/store.rs` | **store:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-memory/src/snapshot.rs` | **snapshot:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |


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
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L1: Implementation contract: samueldb-storage-memory | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L10: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L7: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L7: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F79950DB8A14A63DCB9D-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Memory provider owner supplies deterministic immutable volatile store/generation/snapshot port only. Engine registers eligible instance and supplies installed root evidence; store prepares complete replacement and transfers accounted ownership; snapshot holds exact counted immutable cut. Caller owns typed validation/comparator and transaction coordinator alone owns logical publication/result. Four-package candidate direct internal ceiling storage-api/core/resource/error.

Controlling and related design paths: [14-storage-provider-qualification.md](../14-storage-provider-qualification.md) · [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../88-g1v-acceptance-and-release-order.md) · [lib.contract.md](../../../crates/samueldb-storage-memory/src/lib.contract.md) · [engine.contract.md](../../../crates/samueldb-storage-memory/src/engine.contract.md) · [store.contract.md](../../../crates/samueldb-storage-memory/src/store.contract.md) · [snapshot.contract.md](../../../crates/samueldb-storage-memory/src/snapshot.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-storage-memory/Cargo.toml.contract.md) · [storage-api.md](storage-api.md) · [transaction.md](transaction.md).

### Normative behaviour and paired verification

**REQ-F79950DB8A14A63DCB9D-R150-01.** MUST order G1-V lifecycle and coherent publication across existing modules: explicit admitted volatile request, current instance registration, current root + exact writer/expected cut, complete private root under checked resource grants, one observed owner-authorized switch, and reader pin acquisition against same cut. Data-only updates retain catalog epoch; old roots remain frozen. Required durability, incomplete candidate, stale comparison or pre-switch cancellation cannot become root switch, logical success or lower-mode substitute.

**TEST-F79950DB8A14A63DCB9D-R150-01 (NotRun; verifies REQ-F79950DB8A14A63DCB9D-R150-01).** Exercise explicit volatile instance with genesis, one qualified CreateRelation root (frontier 1/epoch 1), then one distinct typed row writer (2/1), with a reader at each prior root. Concurrent admission of second writer denied by coordinator. Before third switch inject private build failure and cancellation; both previous views and charges preserved, frontier remains 2. Qualified fresh writer succeeds only on full candidate. Required durable open refused before creating memory store; no WAL or receipt.

**REQ-F79950DB8A14A63DCB9D-R150-02.** MUST keep backing and pin accounting coherent from creation through owner transfer and final drain. For first G1-V reference independent full immutable roots cost their own allocations (no implicit dedup); elapsed time or cancellation cannot remove admitted borrowed protection. Distinguish volatile owner disposition, provider swap evidence and restart loss; absence of root after restart never proves historical nonadmission or durable abort.

**TEST-F79950DB8A14A63DCB9D-R150-02 (NotRun; verifies REQ-F79950DB8A14A63DCB9D-R150-02).** Measure root R retained by two snapshot child borrowers and complete R2 after owner switch, accounting each independent root plus pin metadata. Parent cancellation fences fresh child; draining one still preserves R for other; final old child release refunds old backing exactly once, no stale refund into R2 or fresh instance. Close/drain R2 then open same name as fresh genesis; old operations/handles fail before protected read, with no historical receipt lookup. Witness root switches and actual reservation transitions separately from caller result.

### Applicability and open decisions

G1-V reference only; persistent-memory, native, checkpoint/recovery, compaction, distributed/remote, SQL/SDL and broader profile features remain independently gated. Storage-memory does not duplicate MVCC, Schema, Catalog, Numeric, Types, transaction or resource authorities, even if their logical values enter immutable roots via owner-supplied qualified ports.

**Open before D4:** Actual workspace activation, reviewed safe allocation and synchronization mechanics, exact port signatures and complete independent reference/bounded failure runtime evidence remain missing. No D4/runtime claim; later modes need distinct qualification.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
