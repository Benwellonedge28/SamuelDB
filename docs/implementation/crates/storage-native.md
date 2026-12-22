---
document_id: "SDB-DOC-24EEB007870886FC4BB9"
title: "Implementation contract: samueldb-storage-native"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 151
status: "draft"
implementation_status: "not-assessed"
component: "storage-native"
contract_level: 2
design_path: "docs/implementation/crates/storage-native.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["storage-api","encoding","platform","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-24EEB007870886FC4BB9-R151-01","REQ-24EEB007870886FC4BB9-R151-02"]
test_ids: ["TEST-24EEB007870886FC4BB9-EFF5EF978D","TEST-24EEB007870886FC4BB9-R151-01","TEST-24EEB007870886FC4BB9-R151-02"]
referenced_requirement_ids: ["F09","F10","F22","F49"]
prior_document_sha256: "f7fbf8c11a7bc3f1ce62798198b3943290b963906fd1c85a85db0e94dd3856c3"
source_revision: "Rev145"
coverage_status: "R151 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bed73f372c8252d8e38112e54f1b968b95158427775ac2a0700b8446c325d428"
paired_requirement_tests: [{"requirement":"REQ-24EEB007870886FC4BB9-R151-01","test":"TEST-24EEB007870886FC4BB9-R151-01","status":"NotRun"},{"requirement":"REQ-24EEB007870886FC4BB9-R151-02","test":"TEST-24EEB007870886FC4BB9-R151-02","status":"NotRun"}]
---

# Implementation contract: samueldb-storage-native

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** NativeStore,ManifestDescriptor,Segment,ChunkRef.
**Behavior:** Implement physical generations, durable directory protocol, append-only object formats and provider-specific locking.
**Allowed direct internal dependencies:** [storage-api](storage-api.md), [encoding](encoding.md), [platform](platform.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F09](../FEATURE-REGISTER.md#f09), [F10](../FEATURE-REGISTER.md#f10), [F22](../FEATURE-REGISTER.md#f22), [F49](../FEATURE-REGISTER.md#f49).
**Authority contracts:** [03-native-storage-protocol](../03-native-storage-protocol.md), [14-storage-provider-qualification](../14-storage-provider-qualification.md).

## Acceptance and failure handling
Expose atomic publication and exact-byte recovery fail-closed. Stage refs discarded only when proven unreachable.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-storage-native/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-storage-native/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-storage-native/src/file.rs` | **file:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-native/src/page.rs` | **page:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-storage-native/src/page_id.rs` | **page id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-storage-native/src/segment.rs` | Committed ordered record blob and scope -> F1 segment identity and checksummed immutable entries. | Corrupt middle vs incomplete staging, missing chunks retained as error. |
| `crates/samueldb-storage-native/src/manifest.rs` | Validated staged object descriptors and expected generation -> synced authority descriptor and selected immutable root. | Both parity descriptors, stale epoch, parent digest and failed directory sync. |
| `crates/samueldb-storage-native/src/allocator.rs` | **allocator:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-native/src/free_space.rs` | **free space:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-native/src/checksum.rs` | **checksum:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-storage-native/src/io.rs` | **io:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-native/src/recovery.rs` | **recovery:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |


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
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L13: literal candidate | Review context |
| Persistence | L1: Implementation contract: samueldb-storage-native | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L7: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | L7: literal candidate | Review context |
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
| TEST-24EEB007870886FC4BB9-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Single native provider authority over safe physical handles/ranges, scoped immutable objects, exact structural validation, layout and slot/barrier evidence. Storage-api/encoding/platform/security/resource/error direct ceiling; coordinator owns commit and recovery owns logical replay/ordinary readiness.

Controlling and related design paths: [89-d1c-safe-provider-and-fencing.md](../89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../90-d1c-genesis-rotation-and-ack.md) · [92-d1c-provider-qualification-dossier.md](../92-d1c-provider-qualification-dossier.md) · [168-p1r1-protected-object-format.md](../168-p1r1-protected-object-format.md) · [Cargo.toml.contract.md](../../../crates/samueldb-storage-native/Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-24EEB007870886FC4BB9-R151-01.** MUST qualify exact provider/build/OS/filesystem/mount/device/root tuple and live stable writer fence before durable mutable use; prove exact-range I/O, file barrier, atomic same-parent slot replace and containing-directory barrier independently. Failure/mismatch/uncertainty fences admission; no unsafe/native-link fallback, volatile fallback or inferred persisted success.

**TEST-24EEB007870886FC4BB9-R151-01 (NotRun; verifies REQ-24EEB007870886FC4BB9-R151-01).** D1C genesis sequence: attempt root with stale mount tuple, refuse before write. Valid qualified root: create/sync required members and necessary directories, stage/sync slot in parent, atomically publish slot, sync root and revalidate references. Omit root barrier or swap fence midway; no durable readiness or fabricated receipt, original unresolved proof preserved (NotRun).

**REQ-24EEB007870886FC4BB9-R151-02.** MUST bind exact physical role/member identity and complete required selected authority closure, retaining predecessors and all pins until qualified retirement. Distinguish D1/D1C plain candidate, G1-V memory, and separately admitted protected P1R1 verification; never substitute old root, plaintext or physical check for logical recovery/transaction approval.

**TEST-24EEB007870886FC4BB9-R151-02 (NotRun; verifies REQ-24EEB007870886FC4BB9-R151-02).** Required newer selected manifest missing member while older root readable: report scoped damage, preserve required extents and no truncate/fallback. Request protected required capability in D1C: Unsupported before unwrap. Separate P1R1 valid frame under wrong role rejects without plaintext; even fully verified native member cannot issue Committed or Ready (NotRun).

### Applicability and open decisions

Only scoped physical native provider. Root, epoch, pin, resource and authority facts originate their existing owners; no separate logical state machine, catalog, WAL or recovery direct dependency, no production/provider certification.

**Open before D4:** Actual qualified safe Rust host/provider closure, barrier/namespace crash matrix, target-specific P-SAFE evidence and P1R1 custody/immutability proof remain NotRun before any D4/release promotion.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.
