---
document_id: "SDB-DOC-1D21BAC53404BD2ACF29"
title: "Build contract: crates/samueldb-wal/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-wal/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-wal/Cargo.toml"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: ["storage-api","encoding","platform","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-1D21BAC53404BD2ACF29-074848E0F6","REQ-1D21BAC53404BD2ACF29-2649C12C29","REQ-1D21BAC53404BD2ACF29-39988937F7","REQ-1D21BAC53404BD2ACF29-BBFC16FDE3","REQ-1D21BAC53404BD2ACF29-8BDBFFB283","REQ-1D21BAC53404BD2ACF29-5831A23246","REQ-1D21BAC53404BD2ACF29-FA19F47C71","REQ-1D21BAC53404BD2ACF29-R151-01","REQ-1D21BAC53404BD2ACF29-R151-02","REQ-1D21BAC53404BD2ACF29-R160-01","REQ-1D21BAC53404BD2ACF29-R162-01","REQ-1D21BAC53404BD2ACF29-R196-01","REQ-1D21BAC53404BD2ACF29-R197-01","REQ-1D21BAC53404BD2ACF29-R222-01","REQ-1D21BAC53404BD2ACF29-R224-01","REQ-1D21BAC53404BD2ACF29-R238-01"]
test_ids: ["TEST-1D21BAC53404BD2ACF29-9A8163E88B","TEST-1D21BAC53404BD2ACF29-R151-01","TEST-1D21BAC53404BD2ACF29-R151-02","TEST-1D21BAC53404BD2ACF29-R160-01","TEST-1D21BAC53404BD2ACF29-R162-01","TEST-1D21BAC53404BD2ACF29-R196-01","TEST-1D21BAC53404BD2ACF29-R197-01","TEST-1D21BAC53404BD2ACF29-R222-01","TEST-1D21BAC53404BD2ACF29-R224-01","TEST-1D21BAC53404BD2ACF29-R238-01"]
referenced_requirement_ids: []
prior_document_sha256: "34fb8b26516c4da1dba8f1cfebea67eea3c0f7a4801d4a34c4bf591e10483316"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "353b5a2b3ba81471a2e2de4887d8fa25385fbb2db455791310683684c346ee58"
paired_requirement_tests: [{"requirement":"REQ-1D21BAC53404BD2ACF29-R151-01","test":"TEST-1D21BAC53404BD2ACF29-R151-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R151-02","test":"TEST-1D21BAC53404BD2ACF29-R151-02","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R160-01","test":"TEST-1D21BAC53404BD2ACF29-R160-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R162-01","test":"TEST-1D21BAC53404BD2ACF29-R162-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R196-01","test":"TEST-1D21BAC53404BD2ACF29-R196-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R197-01","test":"TEST-1D21BAC53404BD2ACF29-R197-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R222-01","test":"TEST-1D21BAC53404BD2ACF29-R222-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R224-01","test":"TEST-1D21BAC53404BD2ACF29-R224-01","status":"NotRun"},{"requirement":"REQ-1D21BAC53404BD2ACF29-R238-01","test":"TEST-1D21BAC53404BD2ACF29-R238-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure WAL diagnostic projection scope approval pending; real sink, operational field classification, WAL append/replay/decision authority remain unchanged."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-wal/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-wal`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/wal.md) governs implementation. The planned crate role is: Append ordered F1 records, report definitive or unknown barrier, parse validated prefix. Does not publish state.

Public boundary: WalWriter,WalRecord,WalPosition,DurableBarrier.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-wal`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-encoding`, `samueldb-platform`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed wal activation record + pinned workspace policy
   ↓
crates/samueldb-wal/Cargo.toml
   ↓
locked resolved package units + wal crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-wal`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-wal` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-WAL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-WAL-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-WAL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Append ordered F1 records, report definitive or unknown barrier, parse validated prefix. Does not publish state. All runtime and Cargo execution remain NotRun.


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
| REQ-1D21BAC53404BD2ACF29-074848E0F6 | 1 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-2649C12C29 | 7 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-39988937F7 | 11 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-BBFC16FDE3 | 17 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-8BDBFFB283 | 37 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-5831A23246 | 41 | requirement_group |
| REQ-1D21BAC53404BD2ACF29-FA19F47C71 | 45 | requirement_group |
| TEST-1D21BAC53404BD2ACF29-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned package declaration and reviewed target/feature activation edges for WAL. Candidate direct internal ceiling storage-api, encoding, platform, core, resource and error only; package/compile scope does not authorize concrete provider use or runtime profile.

Controlling and related design paths: [wal.md](../../docs/implementation/crates/wal.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-1D21BAC53404BD2ACF29-R151-01.** MUST admit each exact declared target and dependency edge only with reviewed normal/build/dev kind, target predicate and feature within the owner ceiling; no reverse transaction/recovery/checkpoint or concrete provider import, including latent feature activation. No invented crate version or blanket dependency qualification.

**TEST-1D21BAC53404BD2ACF29-R151-01 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R151-01).** Proposed minimal WAL closure resolves approved storage-api and encoding among allowed others after exact activation review. Add transaction as dev edge or storage-native via optional feature: admission rejects both even if tests would compile. Compare frozen lock and actual source targets after implementation.

**REQ-1D21BAC53404BD2ACF29-R151-02.** MUST keep G1-V baseline free of active WAL, qualify named Safe Rust G2 build separately including selected root and host/generated closure, and treat absent implementation or unreviewed target as blocked. No dummy source or default provider activation just for manifest success.

**TEST-1D21BAC53404BD2ACF29-R151-02 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R151-02).** Evaluate actual baseline target closure versus separately qualified durable lane; no WAL initialization from import or feature union. Missing source or changed lock/provenance blocks target; a successful graph resolve alone is not provider barrier, transaction or recovery run evidence.

### Applicability and open decisions

Design-only Cargo companion; actual package versions/edition/feature labels remain subject to existing activation procedure.

**Open before D4:** Actual reviewed manifests/feature selectors, Safe Rust source/toolchain and dependency closure require activation and real tests, all NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

wal is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: storage-api, encoding, core, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. storage-api supplies physical append/barrier and scope evidence, encoding supplies exact F1 frame boundaries, core carries opaque identity, resource/error carry checked budgets and typed failures. The platform ceiling is not selected: no direct platform clock or I/O, storage-api is the sole physical port.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-1D21BAC53404BD2ACF29-R160-01.** MUST admit only the exact selected wal edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-1D21BAC53404BD2ACF29-R160-01 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R160-01).** Proposed NotRun: add wal→platform under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges storage-api, encoding, core, resource, error. Zero selected dev/build, per-edge features follow root matrix. Add only existing src/archive.rs for archive-id1 on top of exact mode3 flush/lib/reader/record/sequence/validation/writer; no log.rs. Verified full sealed extent and exact physical selectors are read-only, no recalculated terminal or new WAL mutation. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-1D21BAC53404BD2ACF29-R162-01.** MUST constrain wal archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-1D21BAC53404BD2ACF29-R162-01 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R162-01).** Proposed NotRun: Compare same F extent with later reserve locator: keep sealed order and refuse terminal selector substitution. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

### Proposed isolated wal-diag-v1
Select only existing lib.rs, log.rs rooted at lib.rs; explicit default-off wal-diag-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. No storage/Encoding/Platform/Core edge, diagnostic-only pure fixture; approved native WAL selector unchanged.

Controlling design references: [wal.md](../../docs/implementation/crates/wal.md) · [lib.contract.md](src/lib.contract.md) · [log.contract.md](src/log.contract.md).

**REQ-1D21BAC53404BD2ACF29-R196-01.** wal-diag-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-1D21BAC53404BD2ACF29-R196-01 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R196-01).** wal-diag-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure WAL diagnostic projection scope approval pending; real sink, operational field classification, WAL append/replay/decision authority remain unchanged..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

New private verification source proposal: exact fuzz/fuzz_targets/wal_replay.rs relative ../../../fuzz/fuzz_targets/wal_replay.rs to crates/samueldb-wal/src/record.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Existing fuzz package target matrix not expanded; this source is a private WAL unit child, not a new runtime or fuzz executable. Ordinary mode3 WAL retains exact seven roles flush, lib, reader, record, sequence, validation, writer; direct normal Storage API, Encoding, Core, Resource, Error under d1c-id1 default-off, zero dev/build and no direct hash/external edge. Keep log/archive omitted. Unit source child adds no owner authority.

Controlling design references: [wal.md](../../docs/implementation/crates/wal.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [wal_replay.contract.md](../../fuzz/fuzz_targets/wal_replay.contract.md) · [record.contract.md](src/record.contract.md).

**REQ-1D21BAC53404BD2ACF29-R197-01.** crates/samueldb-wal/Cargo.toml.contract.md MUST preserve exact previous d1c-id1 ordinary role/edge closure and add only this private test source in matching unit compilation.

**TEST-1D21BAC53404BD2ACF29-R197-01 (NotRun; verifies REQ-1D21BAC53404BD2ACF29-R197-01).** NotRun: compare selected d1c-id1 ordinary graph versus unit graph with source fuzz/fuzz_targets/wal_replay.rs, existing manifest crates/samueldb-wal/Cargo.toml.contract.md; inject separate matching test target or unrelated dependency and reject.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — WAL-DIAG-V1 scoped implementation

**REQ-1D21BAC53404BD2ACF29-R222-01.** R222 selects the default-off wal-diag-v1 with exactly the existing lib.rs and log.rs. The only optional normal edges are Resource and Error with their current g1-v owner APIs; no default expansion, dev/build dependency, runtime writer, provider or sink.

**TEST-1D21BAC53404BD2ACF29-R222-01 (verifies REQ-1D21BAC53404BD2ACF29-R222-01).** Check selected and default-off cargo metadata/source paths and strict compilation; independent verification records exact graph and test outcomes. This companion preserves earlier design claims and keeps wider runtime/release qualification NotRun.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-1D21BAC53404BD2ACF29-R224-01.** Default-off d1c-id1 selects exact Storage API, Encoding, Core, Resource and Error normal edges with same named leaf features; no new foreign or direct host/provider dependency, dev/build edges, target or default activation. Separate wal-diag-v1 and disallow mixed selection. Approved R198 private WAL fuzz record test child only in existing d1c-id1 unit build.

**TEST-1D21BAC53404BD2ACF29-R224-01 (verifies REQ-1D21BAC53404BD2ACF29-R224-01).** Selected and disabled Cargo checks, strict Clippy, mixed refusal and exact source/owner graph. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Revision 238 — Exact archive-id1 structural owner

**REQ-1D21BAC53404BD2ACF29-R238-01.** Select default-off archive-id1 only atop existing d1c-id1 with archive-id1 forwarding through original StorageApi and Encoding edges. No new direct edges, development/build/package or provider activation; adds only registered archive.rs.

**TEST-1D21BAC53404BD2ACF29-R238-01 (NotRun in design; verifies REQ-1D21BAC53404BD2ACF29-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
