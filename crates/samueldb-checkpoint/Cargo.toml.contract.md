---
document_id: "SDB-DOC-4E1DBE628EDC6943D2FB"
title: "Build contract: crates/samueldb-checkpoint/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-checkpoint/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-checkpoint/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-checkpoint/Cargo.toml"
parent_contract: "docs/implementation/crates/checkpoint.md"
parent_basis: "owner crate"
dependencies: ["storage-api","wal","mvcc","catalog","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-4E1DBE628EDC6943D2FB-074848E0F6","REQ-4E1DBE628EDC6943D2FB-2649C12C29","REQ-4E1DBE628EDC6943D2FB-39988937F7","REQ-4E1DBE628EDC6943D2FB-BBFC16FDE3","REQ-4E1DBE628EDC6943D2FB-8BDBFFB283","REQ-4E1DBE628EDC6943D2FB-5831A23246","REQ-4E1DBE628EDC6943D2FB-FA19F47C71","REQ-4E1DBE628EDC6943D2FB-R151-01","REQ-4E1DBE628EDC6943D2FB-R151-02","REQ-4E1DBE628EDC6943D2FB-R160-01","REQ-4E1DBE628EDC6943D2FB-R162-01","REQ-4E1DBE628EDC6943D2FB-R224-CKP-01","REQ-4E1DBE628EDC6943D2FB-R240-01"]
test_ids: ["TEST-4E1DBE628EDC6943D2FB-9A8163E88B","TEST-4E1DBE628EDC6943D2FB-R151-01","TEST-4E1DBE628EDC6943D2FB-R151-02","TEST-4E1DBE628EDC6943D2FB-R160-01","TEST-4E1DBE628EDC6943D2FB-R162-01","TEST-4E1DBE628EDC6943D2FB-R224-CKP-01","TEST-4E1DBE628EDC6943D2FB-R240-01"]
referenced_requirement_ids: []
prior_document_sha256: "f522df6fbd3edaa46fbe045ec24f8a2b018000990b0ec6d7a87b49bf6f4086ae"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "35e81d967a7b3a7431adb227cbea9912d9a208d2c10a00c9b113b2bfbcc48242"
paired_requirement_tests: [{"requirement":"REQ-4E1DBE628EDC6943D2FB-R151-01","test":"TEST-4E1DBE628EDC6943D2FB-R151-01","status":"NotRun"},{"requirement":"REQ-4E1DBE628EDC6943D2FB-R151-02","test":"TEST-4E1DBE628EDC6943D2FB-R151-02","status":"NotRun"},{"requirement":"REQ-4E1DBE628EDC6943D2FB-R160-01","test":"TEST-4E1DBE628EDC6943D2FB-R160-01","status":"NotRun"},{"requirement":"REQ-4E1DBE628EDC6943D2FB-R162-01","test":"TEST-4E1DBE628EDC6943D2FB-R162-01","status":"NotRun"},{"requirement":"REQ-4E1DBE628EDC6943D2FB-R224-CKP-01","test":"TEST-4E1DBE628EDC6943D2FB-R224-CKP-01","status":"NotRun"},{"requirement":"REQ-4E1DBE628EDC6943D2FB-R240-01","test":"TEST-4E1DBE628EDC6943D2FB-R240-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-checkpoint/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-checkpoint`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/checkpoint.md) governs implementation. The planned crate role is: Capture authoritative generation under supplied frontier; publish durable metadata and calculate retention floor.

Public boundary: CheckpointPlan,SnapshotRoot,Watermark,ReclaimDecision.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-checkpoint`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-wal`, `samueldb-mvcc`, `samueldb-catalog`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed checkpoint activation record + pinned workspace policy
   ↓
crates/samueldb-checkpoint/Cargo.toml
   ↓
locked resolved package units + checkpoint crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-checkpoint`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-checkpoint` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CHECKPOINT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CHECKPOINT-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CHECKPOINT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Capture authoritative generation under supplied frontier; publish durable metadata and calculate retention floor. All runtime and Cargo execution remain NotRun.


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
| Security | L39: literal candidate | Review context |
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
| REQ-4E1DBE628EDC6943D2FB-074848E0F6 | 1 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-2649C12C29 | 7 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-39988937F7 | 11 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-BBFC16FDE3 | 17 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-8BDBFFB283 | 37 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-5831A23246 | 41 | requirement_group |
| REQ-4E1DBE628EDC6943D2FB-FA19F47C71 | 45 | requirement_group |
| TEST-4E1DBE628EDC6943D2FB-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned Cargo package declaration selects reviewed source roots, qualified profile/target/features and dependency kinds. Direct internal ceiling is storage-api/wal/mvcc/catalog/core/resource/error; neither transaction nor recovery may become a dependency by importing a convenient decision helper.

Controlling and related design paths: [checkpoint.md](../../docs/implementation/crates/checkpoint.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired verification

**REQ-4E1DBE628EDC6943D2FB-R151-01.** MUST admit each resolved direct edge only against the owner ceiling and exact reviewed normal/dev/build kind, target and feature. Reject graph cycles and missing activation without enabling an alternative feature or broad default.

**TEST-4E1DBE628EDC6943D2FB-R151-01 (NotRun; verifies REQ-4E1DBE628EDC6943D2FB-R151-01).** NotRun: select a synthetic checkpoint target and inject a recovery dependency through a target-specific dev edge, then a transaction dependency through optional normal support. Both fail graph qualification; leave an independently selected approved minimal graph unchanged.

**REQ-4E1DBE628EDC6943D2FB-R151-02.** MUST separate pinned source, lock and Safe Rust build closure evidence from runtime publication qualification. Do not activate a source-less module or accept an unqualified dependency version, generated unit or native linkage.

**TEST-4E1DBE628EDC6943D2FB-R151-02 (NotRun; verifies REQ-4E1DBE628EDC6943D2FB-R151-02).** NotRun: remove actual source root, then separately change resolved checksum or generated build unit provenance; each target cell is blocked or failed as appropriate. A successful locked minimal graph never supplies a checkpoint receipt or Ready.

### Applicability and open decisions

Design-only manifest; no physical checkpoint or runtime state is owned here. Root lock/activation/Safe Rust rules govern selected builds.

**Open before D4:** Actual source/package activation, version and MSRV selections and profile-specific graph/compilation evidence remain unqualified.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

checkpoint is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: storage-api, wal, mvcc, catalog, core, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. storage-api supplies physical immutable layout and publication evidence; WAL supplies exact physical coverage including allocation records; MVCC/catalog provide the same pinned coherent data/catalog cut; core/resource/error carry scope, retention accounting, typed refusal.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-4E1DBE628EDC6943D2FB-R160-01.** MUST admit only the exact selected checkpoint edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-4E1DBE628EDC6943D2FB-R160-01 (NotRun; verifies REQ-4E1DBE628EDC6943D2FB-R160-01).** Proposed NotRun: add checkpoint→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges storage-api, wal, mvcc, catalog, core, resource, error. Zero selected dev/build, per-edge features follow root matrix. Pin and expose exact same current coherent cut and physical allocation coverage from existing coordinator/metadata/validation; no new module, no backup direct dependency. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-4E1DBE628EDC6943D2FB-R162-01.** MUST constrain checkpoint archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-4E1DBE628EDC6943D2FB-R162-01 (NotRun; verifies REQ-4E1DBE628EDC6943D2FB-R162-01).** Proposed NotRun: Return an old retained logical cut with newer allocation H; freeze refuses mismatched evidence. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 224 — Scoped D1C-ID1 checkpoint implementation

**REQ-4E1DBE628EDC6943D2FB-R224-CKP-01.** The separately selected default-off d1c-id1 library uses exact existing seven direct normal edges Storage API, WAL, MVCC, Catalog, Core, Resource and Error, explicit feature forwarding and no extra dev/build/target edge. Encoding access solely through Storage API forwarded owner APIs; no new package external edge. The five existing planned source paths only; no CDC C1, archive, old modes or provider activation.

**TEST-4E1DBE628EDC6943D2FB-R224-CKP-01 (verifies REQ-4E1DBE628EDC6943D2FB-R224-CKP-01).** Resolve actual selected graph and native source inventory; locked offline 1.97.1 tests and strict Clippy; default-off compile. Actual local structural evidence is recorded separately; runtime NotRun is retained in D0 metadata.


## Revision 240 — separate synthetic typed archive genesis fixture candidate

REQ-4E1DBE628EDC6943D2FB-R240-01: Select archive-typed-fixture default-off only; use already declared D1C-ID1 feature and existing WAL archive-id1 direct dependency, no new edge or ordinary source role.

TEST-4E1DBE628EDC6943D2FB-R240-01 (NotRun documentary obligation): Actual independently linked three-sealed-member typed Create, reserve/Abort, two multi-row commits and later pending reservation, verify seven exact independently expected cuts, scoped original outcomes, retained row values/deletion and no future exposure. Require exact member/target/provenance mismatch, stale old-version despite canonical original request, changed later payload with recomputed framing, foreign grant, cancellation and full checked release. Existing d1c-id1 regression and compile-failure proof isolation; no source/provider enrollment or destination materialization/production qualification. Actual local fixture evidence separate; proposed fixture selector does not activate broader H1 or Query graph.
