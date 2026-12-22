---
document_id: "SDB-DOC-0519FB2C6BE580A5860C"
title: "Build contract: crates/samueldb-storage-memory/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 156
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-memory/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-storage-memory/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-storage-memory/Cargo.toml"
parent_contract: "docs/implementation/crates/storage-memory.md"
parent_basis: "owner crate"
dependencies: ["storage-api","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-0519FB2C6BE580A5860C-074848E0F6","REQ-0519FB2C6BE580A5860C-2649C12C29","REQ-0519FB2C6BE580A5860C-39988937F7","REQ-0519FB2C6BE580A5860C-BBFC16FDE3","REQ-0519FB2C6BE580A5860C-8BDBFFB283","REQ-0519FB2C6BE580A5860C-5831A23246","REQ-0519FB2C6BE580A5860C-FA19F47C71","REQ-0519FB2C6BE580A5860C-R150-01","REQ-0519FB2C6BE580A5860C-R150-02"]
test_ids: ["TEST-0519FB2C6BE580A5860C-9A8163E88B","TEST-0519FB2C6BE580A5860C-R150-01","TEST-0519FB2C6BE580A5860C-R150-02"]
referenced_requirement_ids: []
prior_document_sha256: "022f197cd2a64201450b8e6705706b1261d4955cab992e4624af40a5357abd87"
source_revision: "Rev145"
coverage_status: "R156 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "15aa79c3ddfe29857ffa3f4edef09211e8296b18cfe0dec93c25af28336bf10d"
paired_requirement_tests: [{"requirement":"REQ-0519FB2C6BE580A5860C-R150-01","test":"TEST-0519FB2C6BE580A5860C-R150-01","status":"NotRun"},{"requirement":"REQ-0519FB2C6BE580A5860C-R150-02","test":"TEST-0519FB2C6BE580A5860C-R150-02","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-storage-memory/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-memory`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-memory.md) governs implementation. The planned crate role is: Use deterministic maps and immutable frozen versions; return Unsupported for durable barrier, not synthetic durable receipt.

Public boundary: MemoryStore,GenerationMap,SnapshotBlob.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-storage-memory`. Provider availability is not proof of a logical commit or of a stronger durability profile.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-core`, `samueldb-resource`, `samueldb-error`. Provider availability is not proof of a logical commit or of a stronger durability profile.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed storage-memory activation record + pinned workspace policy
   ↓
crates/samueldb-storage-memory/Cargo.toml
   ↓
locked resolved package units + storage-memory crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-storage-memory`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-memory` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STORAGE-MEMORY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-MEMORY-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-MEMORY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Use deterministic maps and immutable frozen versions; return Unsupported for durable barrier, not synthetic durable receipt. All runtime and Cargo execution remain NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L7: Does not own | Review section |
| Requirements | L11: Invariants | Review section |
| Invariants | L11: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L15: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0519FB2C6BE580A5860C-074848E0F6 | 1 | requirement_group |
| REQ-0519FB2C6BE580A5860C-2649C12C29 | 7 | requirement_group |
| REQ-0519FB2C6BE580A5860C-39988937F7 | 11 | requirement_group |
| REQ-0519FB2C6BE580A5860C-BBFC16FDE3 | 17 | requirement_group |
| REQ-0519FB2C6BE580A5860C-8BDBFFB283 | 37 | requirement_group |
| REQ-0519FB2C6BE580A5860C-5831A23246 | 41 | requirement_group |
| REQ-0519FB2C6BE580A5860C-FA19F47C71 | 45 | requirement_group |
| TEST-0519FB2C6BE580A5860C-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Target-scoped Cargo build selection for storage-memory library root, with reviewed internal direct allowlist storage-api/core/resource/error only; normal/dev/build edge kinds, target predicates and feature eligibility remain explicit activation obligations. Build metadata is not runtime authority.

Controlling and related design paths: [storage-memory.md](../../docs/implementation/crates/storage-memory.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

### Normative behaviour and paired verification

**REQ-0519FB2C6BE580A5860C-R150-01.** MUST reject any undeclared or unauthorized direct dependency even if conditional, optional, dev/build-host-only or hidden behind feature unification: storage-api/core/resource/error ceiling does not automatically enable them all. No storage-native, WAL, transaction or platform/FFI shortcut to emulate durability, typed order, owner authority or memory mapping.

**TEST-0519FB2C6BE580A5860C-R150-01 (NotRun; verifies REQ-0519FB2C6BE580A5860C-R150-01).** Resolve declared supported minimal target in isolated future build and review exact direct edges, feature reasons and host/target units. Add test-only optional storage-native and hidden build-host transaction edge, both refuse qualification even if normal target compiles; compare unchanged approved tuple separately. No runtime claim from resolver success.

**REQ-0519FB2C6BE580A5860C-R150-02.** MUST lock tooling, sources, checksums, target/feature selections and reviewed Safe Rust closure for actual nonempty library root. Missing source or unreviewed generated code/dependency/lock drift is Blocked/Failed according to evidence, not an empty member or an implicit profile downgrade. G1-V remains volatile regardless of selected compatible build options.

**TEST-0519FB2C6BE580A5860C-R150-02 (NotRun; verifies REQ-0519FB2C6BE580A5860C-R150-02).** Try target with missing source (Blocked), then exact source and a changed resolved checksum or unreviewed generated host unit (affected tuple cannot qualify). Only after actual qualified source, independently compile exact tuple and inspect façade; verify explicit durable requirement still refused by implementation test, not Cargo metadata. Record separate build and runtime statuses.

### Applicability and open decisions

No database representation, receipt authority or deployment policy from manifest; concrete package versions/MSRV/feature names and runtime profiles are not allocated by this contract.

**Open before D4:** Exact activated graph, lock/toolchain/feature records and reviewed compiled units are missing; do not certify D4 or execution until reviewed.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: storage-api, core, resource, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [storage-memory.md](../../docs/implementation/crates/storage-memory.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
