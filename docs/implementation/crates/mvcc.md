---
document_id: "SDB-DOC-6172AA873C6692E57A10"
title: "Implementation contract: samueldb-mvcc"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "mvcc"
contract_level: 2
design_path: "docs/implementation/crates/mvcc.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-6172AA873C6692E57A10-R150-01","REQ-6172AA873C6692E57A10-R150-02","REQ-6172AA873C6692E57A10-R197-01"]
test_ids: ["TEST-6172AA873C6692E57A10-EFF5EF978D","TEST-6172AA873C6692E57A10-R150-01","TEST-6172AA873C6692E57A10-R150-02","TEST-6172AA873C6692E57A10-R197-01"]
referenced_requirement_ids: ["F12","F13"]
prior_document_sha256: "7a4d26e14305f7750844548133ec131276247cd04562deab25e2c113a01044cf"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4185e799d46722c60660d22fc3b1710ebe306d634c9d1dd8466fe60fc4c318e8"
paired_requirement_tests: [{"requirement":"REQ-6172AA873C6692E57A10-R150-01","test":"TEST-6172AA873C6692E57A10-R150-01","status":"NotRun"},{"requirement":"REQ-6172AA873C6692E57A10-R150-02","test":"TEST-6172AA873C6692E57A10-R150-02","status":"NotRun"},{"requirement":"REQ-6172AA873C6692E57A10-R197-01","test":"TEST-6172AA873C6692E57A10-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
---

# Implementation contract: samueldb-mvcc

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Version,Snapshot,ReadDependency,RetentionFloor.
**Behavior:** Select visible versions, track point/range dependencies and pins, reclaim only eligible versions.
**Allowed direct internal dependencies:** [core](core.md), [types](types.md), [resource](resource.md), [error](error.md).
**Feature work:** [F12](../FEATURE-REGISTER.md#f12), [F13](../FEATURE-REGISTER.md#f13).
**Authority contracts:** [04-wal-and-local-commit](../04-wal-and-local-commit.md).

## Acceptance and failure handling
Long reader sees old values under checkpoint; snapshot never reads future commit/tombstone.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-mvcc/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-mvcc/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-mvcc/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-mvcc/src/snapshot.rs` | **snapshot:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-mvcc/src/visibility.rs` | Version chain, snapshot and staged own writes -> exact visible value/tombstone, or explicit missing. | Pinned reader during vacuum, read-your-writes, future version excluded. |
| `crates/samueldb-mvcc/src/conflict.rs` | Observed versions, predicates and current frontier -> definite conflict, no conflict or unavailable coverage. | Missing history reports retry; no false Serializable claim. |
| `crates/samueldb-mvcc/src/retention.rs` | Reader, backup, replica, CDC and undo/outcome pins -> minimum safe reclaim frontier. | Oldest protected point survives generation cutover; never reclaim on undefined pin. |
| `crates/samueldb-mvcc/src/vacuum.rs` | **vacuum:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | **garbage collection:** Apply named operator to qualified typed inputs and immutable snapshot/profile; stage effects or return bounded result. Preserve authoritative state and deterministic key semantics. | Compare with reference scan/oracle, test wrong snapshot or profile, and release pins/spill under cancellation. |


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
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L7: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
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
| TEST-6172AA873C6692E57A10-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

MVCC owns exact immutable scoped Version and Snapshot interpretation, counted lease references, complete read/write dependency evidence and conservative retained-root eligibility. Core supplies identity/profile, Types exact logical/comparator semantics, Resource grants and Error dispositions; owner decision and physical provider remain transaction/storage. Consumers receive scoped evidence, not authority to publish.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [MVCC.md](../../transactions/MVCC.md) · [ISOLATION.md](../../transactions/ISOLATION.md) · [403-r062-native-concurrent-writer-profile.md](../403-r062-native-concurrent-writer-profile.md) · [234-p014-compaction-retention-proof.md](../234-p014-compaction-retention-proof.md) · [02-core-api-identities.md](../02-core-api-identities.md) · [28-branch-snapshots-what-if.md](../28-branch-snapshots-what-if.md) · [lib.contract.md](../../../crates/samueldb-mvcc/src/lib.contract.md) · [snapshot.contract.md](../../../crates/samueldb-mvcc/src/snapshot.contract.md) · [visibility.contract.md](../../../crates/samueldb-mvcc/src/visibility.contract.md) · [conflict.contract.md](../../../crates/samueldb-mvcc/src/conflict.contract.md) · [retention.contract.md](../../../crates/samueldb-mvcc/src/retention.contract.md) · [garbage_collection.contract.md](../../../crates/samueldb-mvcc/src/garbage_collection.contract.md) · [vacuum.contract.md](../../../crates/samueldb-mvcc/src/vacuum.contract.md) · [version.contract.md](../../../crates/samueldb-mvcc/src/version.contract.md) · [branch_base.contract.md](../../../crates/samueldb-mvcc/src/branch_base.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-mvcc/Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-6172AA873C6692E57A10-R150-01.** MUST enforce G1-V coherent snapshot acquisition and current scope before read. Single active serialized writer sees only own private overlay and exact pinned base; committed root/frontier/catalog switch is transaction/memory owner. Older pins remain exact until drain; new readers see one complete successor, missing/pin expiry never moves to head. No branch, historical restart, OCC, conditional Put or durable receipt by default.

**TEST-6172AA873C6692E57A10-R150-01 (NotRun; verifies REQ-6172AA873C6692E57A10-R150-01).** NotRun: run LV2/LV3/LV6/LV7 scoped oracle. Genesis R0, CreateRelation commit to root/frontier 1/catalog 1; writer stages wide Integer/Decimal row while read snapshot stays prior, fresh read after commit sees exact row at frontier 2/epoch 1. Tombstone and old pin show different legitimate values; old root charge retired only after last counted reader drains.

**REQ-6172AA873C6692E57A10-R150-02.** MUST qualify optional LOCAL-OCC1 and durable/history/branch protection independently: exact original witness and complete (S,H] journal, scope, generation and comparator under coordinator admission; conservative conflict/retention when incomplete. Keep per-owner protection in native domains, revalidate late attachments, detach vs confirmed removal vs accounting separate. No guessed no-conflict or destruction authority.

**TEST-6172AA873C6692E57A10-R150-02 (NotRun; verifies REQ-6172AA873C6692E57A10-R150-02).** NotRun: independent two-writer OCC fixture starts from absent k and interleaves insert→delete; old candidate cannot claim no-conflict despite current absence. Separate durable-history fixture links one child to two qualified roots and adds late backup hold during compaction. Missing history/coverage blocks affected decision, child retained while any owner persists, no refund until confirmed release/removal.

### Applicability and open decisions

G1-V reference uses local immutable state and finite grants, not durable recovery or performance guarantee. Distributed frontier, branch F65 and concurrent writer LOCAL-OCC1, compaction, backup and CDC retention require separate approved evidence; no implicit qualification. Candidate direct edge ceiling only core/types/resource/error.

**Open before D4:** Exact Rust types and dependency graph, safe synchronization/retention counter ownership, proof interfaces and actual implementation/acceptance evidence require review. D4 not granted.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 197 — Candidate design closure

Separate predicate-fence0-reference selector on samueldb-mvcc default off; exactly lib.rs and conflict.rs, normal direct Resource/g1-v and Error/g1-v only (defaults off), Resource→Error/Error→none; no Core/Types, actual MVCC provider or normal g1-v feature union. Test target serializable_predicate_fences at ../../tests/fault/serializable_predicate_fences.rs from crates/samueldb-mvcc with required selector; no new files, dev/build/external dependency or extra target. Exact 18 selected source paths 2 MVCC+15 inherited+1 test, x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
Separate bounded fixture comparison only; actual single-writer G1-V and D1C/LOCAL-OCC1 admission unchanged. Conflict owner owns exact comparison; tests merely supply synthetic evidence, no engine gates.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [205-p021-serializable-predicate-conflicts.md](../205-p021-serializable-predicate-conflicts.md) · [Cargo.toml.contract.md](../../../crates/samueldb-mvcc/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-mvcc/src/lib.contract.md) · [conflict.contract.md](../../../crates/samueldb-mvcc/src/conflict.contract.md).

**REQ-6172AA873C6692E57A10-R197-01.** MVCC reference selector MUST never activate actual concurrent writer or provider.

**TEST-6172AA873C6692E57A10-R197-01 (NotRun; verifies REQ-6172AA873C6692E57A10-R197-01).** PFV-04 pair of synthetic ordered validations produces expected conflict only, not actual commit. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
