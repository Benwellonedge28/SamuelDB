---
document_id: "SDB-DOC-A8C2C10832115DF0A079"
title: "Build contract: crates/samueldb-storage-lsm/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-storage-lsm/Cargo.toml"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: ["storage-api","encoding","platform","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A8C2C10832115DF0A079-074848E0F6","REQ-A8C2C10832115DF0A079-2649C12C29","REQ-A8C2C10832115DF0A079-39988937F7","REQ-A8C2C10832115DF0A079-BBFC16FDE3","REQ-A8C2C10832115DF0A079-8BDBFFB283","REQ-A8C2C10832115DF0A079-5831A23246","REQ-A8C2C10832115DF0A079-FA19F47C71","REQ-A8C2C10832115DF0A079-R153-01","REQ-A8C2C10832115DF0A079-R153-02","REQ-A8C2C10832115DF0A079-R195-01","REQ-A8C2C10832115DF0A079-R196-01"]
test_ids: ["TEST-A8C2C10832115DF0A079-9A8163E88B","TEST-A8C2C10832115DF0A079-R153-01","TEST-A8C2C10832115DF0A079-R153-02","TEST-A8C2C10832115DF0A079-R195-01","TEST-A8C2C10832115DF0A079-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "de643b7dd6aa63eef3c5acb3f7df0b07ce4a3c8c262f1d48d160f4fed2192d8c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e797ff9b79aecc05fc21429ac44b1a506483f75e8b3752cd7217d02d44c3ddc3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-A8C2C10832115DF0A079-074848E0F6","REQ-A8C2C10832115DF0A079-2649C12C29"],"requirements":["REQ-A8C2C10832115DF0A079-39988937F7","REQ-A8C2C10832115DF0A079-BBFC16FDE3"],"dependency":["REQ-A8C2C10832115DF0A079-074848E0F6","REQ-A8C2C10832115DF0A079-2649C12C29"],"failure":["REQ-A8C2C10832115DF0A079-5831A23246","REQ-A8C2C10832115DF0A079-FA19F47C71"],"verification":["TEST-A8C2C10832115DF0A079-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-A8C2C10832115DF0A079-R153-01","test":"TEST-A8C2C10832115DF0A079-R153-01","status":"NotRun"},{"requirement":"REQ-A8C2C10832115DF0A079-R153-02","test":"TEST-A8C2C10832115DF0A079-R153-02","status":"NotRun"},{"requirement":"REQ-A8C2C10832115DF0A079-R195-01","test":"TEST-A8C2C10832115DF0A079-R195-01","status":"NotRun"},{"requirement":"REQ-A8C2C10832115DF0A079-R196-01","test":"TEST-A8C2C10832115DF0A079-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Scoped build design reference; no actual graph","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-storage-lsm/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-lsm`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-lsm.md) governs implementation. The planned crate role is: Build derived sorted levels and retention-aware merge; WAL remains supplied by higher coordinator.

Public boundary: LsmProvider,SortedRun,CompactionPlan,RunManifest.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-wal` or transfer that owner’s authority into `samueldb-storage-lsm`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-encoding`, `samueldb-platform`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed storage-lsm activation record + pinned workspace policy
   ↓
crates/samueldb-storage-lsm/Cargo.toml
   ↓
locked resolved package units + storage-lsm crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-storage-lsm`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-lsm` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STORAGE-LSM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-LSM-02: inject a direct normal dependency on `samueldb-wal`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-LSM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Build derived sorted levels and retention-aware merge; WAL remains supplied by higher coordinator. All runtime and Cargo execution remain NotRun.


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
| REQ-A8C2C10832115DF0A079-074848E0F6 | 1 | requirement_group |
| REQ-A8C2C10832115DF0A079-2649C12C29 | 7 | requirement_group |
| REQ-A8C2C10832115DF0A079-39988937F7 | 11 | requirement_group |
| REQ-A8C2C10832115DF0A079-BBFC16FDE3 | 17 | requirement_group |
| REQ-A8C2C10832115DF0A079-8BDBFFB283 | 37 | requirement_group |
| REQ-A8C2C10832115DF0A079-5831A23246 | 41 | requirement_group |
| REQ-A8C2C10832115DF0A079-FA19F47C71 | 45 | requirement_group |
| TEST-A8C2C10832115DF0A079-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `storage-api`, `encoding`, `platform`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-storage-lsm/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-lsm`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-lsm.md) governs implementation. The planned crate role is: Build derived sorted levels and retention-aware merge; WAL remains supplied by higher […]; existing IDs REQ-A8C2C10832115DF0A079-074848E0F6, REQ-A8C2C10832115DF0A079-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-encoding`, `samueldb-platform`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-A8C2C10832115DF0A079-39988937F7, REQ-A8C2C10832115DF0A079-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-storage-lsm/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-lsm`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-lsm.md) governs implementation. The planned crate role is: Build derived sorted levels and retention-aware merge; WAL remains supplied by higher […]; existing IDs REQ-A8C2C10832115DF0A079-074848E0F6, REQ-A8C2C10832115DF0A079-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-lsm` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-A8C2C10832115DF0A079-5831A23246, REQ-A8C2C10832115DF0A079-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-STORAGE-LSM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-LSM-02: inject a direct normal dependency on `samueldb-wal`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-LSM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an i […]; existing IDs TEST-A8C2C10832115DF0A079-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A8C2C10832115DF0A079-39988937F7, REQ-A8C2C10832115DF0A079-BBFC16FDE3 and existing verification identifiers TEST-A8C2C10832115DF0A079-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned storage-lsm package, feature and target selectors to reviewed dependency activation evidence; not active Cargo manifest.

Controlling and related design paths: [14-storage-provider-qualification.md](../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../docs/implementation/crates/storage-lsm.md) · [lib.contract.md](src/lib.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-A8C2C10832115DF0A079-R153-01.** The storage-lsm manifest MUST reject the prohibited direct samueldb-wal authority edge regardless of optional selector.

**TEST-A8C2C10832115DF0A079-R153-01 (NotRun; verifies REQ-A8C2C10832115DF0A079-R153-01).** NotRun — Inject optional direct samueldb-wal dependency in the storage-lsm target used for selected-run and frozen-memory fixture; qualified cell rejects even when normally disabled.

**REQ-A8C2C10832115DF0A079-R153-02.** The storage-lsm manifest MUST review kind, feature and target predicate for samueldb-platform before activating it; candidate allowlist membership is insufficient.

**TEST-A8C2C10832115DF0A079-R153-02 (NotRun; verifies REQ-A8C2C10832115DF0A079-R153-02).** NotRun — In storage-lsm enable samueldb-platform only as an unreviewed target-specific build edge while selecting selected-run and frozen-memory fixture; affected cell refuses, unchanged separately qualified cells retain their evidence.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### Proposed isolated lsm-v1 reference target
Select existing lib.rs and exactly lib.rs, memtable.rs, run.rs, manifest.rs, compaction.rs, bloom.rs, engine.rs; explicit default-off lsm-v1 selector. Only direct normal first-party edges to Resource and Error (within existing ceiling; use admitted fixed logical memory/work and typed failure), both existing scoped support surfaces from prior selected design. Resource→Error and Error→none. No external package, Storage API/provider, Encoding, Platform, Types, Core, query, WAL, dev/build/proc-macro, native or integration-test target needed for this pure synthetic diagnostic reference. Existing wider ceilings remain available only after separate approval; do not modify dependencies to reach an owner bypass. Use private in-crate tests through same true reference code. Ordinary absent selector does not activate any provider. Safe Rust only; inherited checked allocations/arithmetics. Proposed baseline native x86_64-unknown-linux-gnu Rust 1.97.1/edition2021/resolver2, overflow checks on, defaults disabled; actual graph and toolchain selection qualified separately. No Cargo manifest created or runtime/provider activation. Private candidate frame layouts (where defined) are only reference fixtures, never a registered production format or fallback. Measure logical backing via actual admitted capacities and fixed records, not RSS or claimed universal OOM recovery.

Controlling design references: [storage-lsm.md](../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../docs/implementation/14-storage-provider-qualification.md) · [lib.contract.md](src/lib.contract.md) · [memtable.contract.md](src/memtable.contract.md) · [run.contract.md](src/run.contract.md) · [manifest.contract.md](src/manifest.contract.md) · [compaction.contract.md](src/compaction.contract.md) · [bloom.contract.md](src/bloom.contract.md) · [engine.contract.md](src/engine.contract.md).

**REQ-A8C2C10832115DF0A079-R195-01.** The lsm-v1 candidate pure cell MUST select exactly 7 named source roles and only Resource/Error direct normal edges without enabling general provider authority.

**TEST-A8C2C10832115DF0A079-R195-01 (NotRun; verifies REQ-A8C2C10832115DF0A079-R195-01).** Resolve future lsm-v1 graph with one extra Encoding/Storage API edge and refuse this scope; actual matching graph still requires independent build and private oracle tests for storage-lsm. NotRun.

**Design handoff disposition:** Scoped build design reference; no actual graph.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. lsm-v1: tests/integration/storage_reorganization_and_repair.rs from crates/samueldb-storage-lsm/src/compaction.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [storage-lsm.md](../../docs/implementation/crates/storage-lsm.md) · [compaction.contract.md](src/compaction.contract.md) · [storage_reorganization_and_repair.contract.md](../../tests/integration/storage_reorganization_and_repair.contract.md).

**REQ-A8C2C10832115DF0A079-R196-01.** crates/samueldb-storage-lsm/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-A8C2C10832115DF0A079-R196-01 (NotRun; verifies REQ-A8C2C10832115DF0A079-R196-01).** NotRun: select crates/samueldb-storage-lsm's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/storage_reorganization_and_repair.rs appear only as child module(s) of crates/samueldb-storage-lsm/src/compaction.rs. Add tests/integration/storage_reorganization_and_repair.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered default-off package manifest

**REQ-A8C2C10832115DF0A079-R235-01.** Concrete manifest selects only independently approved synthetic reference profiles (lsm-v1), default-off, inherited exact workspace package/lints, no auto-discovered executable, external integration target or build script; only approved Resource/Error optional normal edges with g1-v defaults off. Existing gated source role and private unit attachments preserved. No native provider, live runtime or production authority.

**TEST-A8C2C10832115DF0A079-R235-01 (NotRun in design; verifies REQ-A8C2C10832115DF0A079-R235-01).** Check exact selected compiler role graph and dependency closure, neutral inert package and strict profile execution; separate actual local evidence.
