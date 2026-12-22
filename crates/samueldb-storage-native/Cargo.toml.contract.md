---
document_id: "SDB-DOC-518C3ABE7706A62CABEC"
title: "Build contract: crates/samueldb-storage-native/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-storage-native/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-storage-native/Cargo.toml"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: ["storage-api","encoding","platform","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-518C3ABE7706A62CABEC-074848E0F6","REQ-518C3ABE7706A62CABEC-2649C12C29","REQ-518C3ABE7706A62CABEC-39988937F7","REQ-518C3ABE7706A62CABEC-BBFC16FDE3","REQ-518C3ABE7706A62CABEC-8BDBFFB283","REQ-518C3ABE7706A62CABEC-5831A23246","REQ-518C3ABE7706A62CABEC-FA19F47C71","REQ-518C3ABE7706A62CABEC-R151-01","REQ-518C3ABE7706A62CABEC-R151-02","REQ-518C3ABE7706A62CABEC-R160-01","REQ-518C3ABE7706A62CABEC-R162-01"]
test_ids: ["TEST-518C3ABE7706A62CABEC-9A8163E88B","TEST-518C3ABE7706A62CABEC-R151-01","TEST-518C3ABE7706A62CABEC-R151-02","TEST-518C3ABE7706A62CABEC-R160-01","TEST-518C3ABE7706A62CABEC-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "eba816dc905b0ae2f5abec84b3de2b5c543faba86535919cf14e8ecbcf13cb31"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "081829c37f7022b8493a72fdd6dc63ce0b0375822001153e847164a75290f840"
paired_requirement_tests: [{"requirement":"REQ-518C3ABE7706A62CABEC-R151-01","test":"TEST-518C3ABE7706A62CABEC-R151-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R151-02","test":"TEST-518C3ABE7706A62CABEC-R151-02","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R160-01","test":"TEST-518C3ABE7706A62CABEC-R160-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R162-01","test":"TEST-518C3ABE7706A62CABEC-R162-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-storage-native/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-native`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-native.md) governs implementation. The planned crate role is: Implement physical generations, durable directory protocol, append-only object formats and provider-specific locking.

Public boundary: NativeStore,ManifestDescriptor,Segment,ChunkRef.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-storage-native`. Provider availability is not proof of a logical commit or of a stronger durability profile.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-encoding`, `samueldb-platform`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. Provider availability is not proof of a logical commit or of a stronger durability profile.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed storage-native activation record + pinned workspace policy
   ↓
crates/samueldb-storage-native/Cargo.toml
   ↓
locked resolved package units + storage-native crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-storage-native`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-native` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STORAGE-NATIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-NATIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-NATIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Implement physical generations, durable directory protocol, append-only object formats and provider-specific locking. All runtime and Cargo execution remain NotRun.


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
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L13: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-518C3ABE7706A62CABEC-074848E0F6 | 1 | requirement_group |
| REQ-518C3ABE7706A62CABEC-2649C12C29 | 7 | requirement_group |
| REQ-518C3ABE7706A62CABEC-39988937F7 | 11 | requirement_group |
| REQ-518C3ABE7706A62CABEC-BBFC16FDE3 | 17 | requirement_group |
| REQ-518C3ABE7706A62CABEC-8BDBFFB283 | 37 | requirement_group |
| REQ-518C3ABE7706A62CABEC-5831A23246 | 41 | requirement_group |
| REQ-518C3ABE7706A62CABEC-FA19F47C71 | 45 | requirement_group |
| TEST-518C3ABE7706A62CABEC-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Native provider target declaration, dependency admission and reviewed profile build tuples; manifests are not runtime durability proofs.

Controlling and related design paths: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-518C3ABE7706A62CABEC-R151-01.** MUST constrain activated direct internal edges to the owner-approved storage-api, encoding, platform, security, resource and error ceiling, independently checking selected target, normal/dev/build kinds and features. No recovery, transaction, WAL or checkpoint direct edge for logical authority.

**TEST-518C3ABE7706A62CABEC-R151-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R151-01).** Reject a selected dev/build target importing recovery or WAL internals even if default native build graph closes; verify exact allowed selected graph and lock evidence when source exists (NotRun).

**REQ-518C3ABE7706A62CABEC-R151-02.** MUST enforce P-SAFE target closure, including host/generated build units; reject unqualified native linking or FFI and do not activate D1C/P1R1 through a feature flag alone.

**TEST-518C3ABE7706A62CABEC-R151-02 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R151-02).** Supply a hypothetical selected build dependency requiring unsafe OS linkage; block native qualification without rewriting the requested profile to memory; independently missing source is Blocked (NotRun).

### Applicability and open decisions

No runtime store, namespace, barrier or format ownership at manifest declaration. P1R1 remains separately qualified.

**Open before D4:** Actual source, lockfile, target triples, reviewed feature/dependency admission and qualified safe provider operations remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

storage-native is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: storage-api, encoding, platform, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. storage-api supplies scoped physical range/handle contracts; encoding validates exact member layout; platform supplies filesystem/provider and fence qualification; resource/error carry budgets and typed physical refusal. Security direct edge stays excluded for this plain synthetic profile; no protected P1 processing.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-518C3ABE7706A62CABEC-R160-01.** MUST admit only the exact selected storage-native edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-518C3ABE7706A62CABEC-R160-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R160-01).** Proposed NotRun: add storage-native→security under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges storage-api, encoding, platform, resource, error. Zero selected dev/build, per-edge features follow root matrix. Reuse existing mode3 native file/io/manifest/segment/recovery and structural validation for scoped archive staging and same-parent publication; no protected/free-space/page module, no new owner dependency. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-518C3ABE7706A62CABEC-R162-01.** MUST constrain storage-native archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-518C3ABE7706A62CABEC-R162-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R162-01).** Proposed NotRun: Provide destination publication observation lacking parent barrier; do not return confirmed publication. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
