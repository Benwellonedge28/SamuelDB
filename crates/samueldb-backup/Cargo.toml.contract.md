---
document_id: "SDB-DOC-FD5AE0EE334129353763"
title: "Build contract: crates/samueldb-backup/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 243
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-backup/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-backup/Cargo.toml"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: ["storage-api","checkpoint","wal","recovery","security","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-FD5AE0EE334129353763-074848E0F6","REQ-FD5AE0EE334129353763-2649C12C29","REQ-FD5AE0EE334129353763-39988937F7","REQ-FD5AE0EE334129353763-BBFC16FDE3","REQ-FD5AE0EE334129353763-8BDBFFB283","REQ-FD5AE0EE334129353763-5831A23246","REQ-FD5AE0EE334129353763-FA19F47C71","REQ-FD5AE0EE334129353763-R154-01","REQ-FD5AE0EE334129353763-R154-02","REQ-FD5AE0EE334129353763-R162-01","REQ-FD5AE0EE334129353763-R196-01","REQ-FD5AE0EE334129353763-R197-01","REQ-FD5AE0EE334129353763-R242-01","REQ-FD5AE0EE334129353763-R243-HISTORY-01"]
test_ids: ["TEST-FD5AE0EE334129353763-9A8163E88B","TEST-FD5AE0EE334129353763-R154-01","TEST-FD5AE0EE334129353763-R154-02","TEST-FD5AE0EE334129353763-R162-01","TEST-FD5AE0EE334129353763-R196-01","TEST-FD5AE0EE334129353763-R197-01","TEST-FD5AE0EE334129353763-R242-01","TEST-FD5AE0EE334129353763-R243-HISTORY-01"]
referenced_requirement_ids: []
prior_document_sha256: "fc4aab9a4717eaac44afebce2c63fb63108f06badcdc9527ad61954f097ac853"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99edf1709bec61c00c0fae3bdb429443b4396b88d223909d1cf928eb80f333d3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-FD5AE0EE334129353763-074848E0F6","REQ-FD5AE0EE334129353763-2649C12C29"],"requirements":["REQ-FD5AE0EE334129353763-39988937F7","REQ-FD5AE0EE334129353763-BBFC16FDE3"],"dependency":["REQ-FD5AE0EE334129353763-074848E0F6","REQ-FD5AE0EE334129353763-2649C12C29"],"failure":["REQ-FD5AE0EE334129353763-5831A23246","REQ-FD5AE0EE334129353763-FA19F47C71"],"verification":["TEST-FD5AE0EE334129353763-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-FD5AE0EE334129353763-R154-01","test":"TEST-FD5AE0EE334129353763-R154-01","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R154-02","test":"TEST-FD5AE0EE334129353763-R154-02","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R162-01","test":"TEST-FD5AE0EE334129353763-R162-01","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R196-01","test":"TEST-FD5AE0EE334129353763-R196-01","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R197-01","test":"TEST-FD5AE0EE334129353763-R197-01","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R242-01","test":"TEST-FD5AE0EE334129353763-R242-01","status":"NotRun"},{"requirement":"REQ-FD5AE0EE334129353763-R243-HISTORY-01","test":"TEST-FD5AE0EE334129353763-R243-HISTORY-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-backup/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-backup`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/backup.md) governs implementation. The planned crate role is: Pin/copy/verify/publish or restore to isolated target and expose promotion gate.

Public boundary: BackupJob,ArchiveManifest,RetentionPin,RestoreVerification.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-server` or transfer that owner’s authority into `samueldb-backup`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-checkpoint`, `samueldb-wal`, `samueldb-recovery`, `samueldb-security`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed backup activation record + pinned workspace policy
   ↓
crates/samueldb-backup/Cargo.toml
   ↓
locked resolved package units + backup crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-backup`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-backup` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-BACKUP-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-BACKUP-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-BACKUP-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Pin/copy/verify/publish or restore to isolated target and expose promotion gate. All runtime and Cargo execution remain NotRun.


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
| Recovery | L13: literal candidate | Review context |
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
| REQ-FD5AE0EE334129353763-074848E0F6 | 1 | requirement_group |
| REQ-FD5AE0EE334129353763-2649C12C29 | 7 | requirement_group |
| REQ-FD5AE0EE334129353763-39988937F7 | 11 | requirement_group |
| REQ-FD5AE0EE334129353763-BBFC16FDE3 | 17 | requirement_group |
| REQ-FD5AE0EE334129353763-8BDBFFB283 | 37 | requirement_group |
| REQ-FD5AE0EE334129353763-5831A23246 | 41 | requirement_group |
| REQ-FD5AE0EE334129353763-FA19F47C71 | 45 | requirement_group |
| TEST-FD5AE0EE334129353763-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `storage-api`, `checkpoint`, `wal`, `recovery`, `security`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-backup/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-backup`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/backup.md) governs implementation. The planned crate role is: Pin/copy/verify/publish or restore to isolated target and expose promotion gate.; existing IDs REQ-FD5AE0EE334129353763-074848E0F6, REQ-FD5AE0EE334129353763-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-checkpoint`, `samueldb-wal`, `samueldb-recovery`, `samueldb-security`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-FD5AE0EE334129353763-39988937F7, REQ-FD5AE0EE334129353763-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-backup/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-backup`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/backup.md) governs implementation. The planned crate role is: Pin/copy/verify/publish or restore to isolated target and expose promotion gate.; existing IDs REQ-FD5AE0EE334129353763-074848E0F6, REQ-FD5AE0EE334129353763-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-backup` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-FD5AE0EE334129353763-5831A23246, REQ-FD5AE0EE334129353763-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-BACKUP-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-BACKUP-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-BACKUP-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently […]; existing IDs TEST-FD5AE0EE334129353763-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-FD5AE0EE334129353763-39988937F7, REQ-FD5AE0EE334129353763-BBFC16FDE3 and existing verification identifiers TEST-FD5AE0EE334129353763-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact dependency graph, not active manifest.

Controlling and related design paths: [backup.md](../../docs/implementation/crates/backup.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-FD5AE0EE334129353763-R154-01.** Package declaration MUST block undeclared direct dependency on samueldb-server, including build or dev units.

**TEST-FD5AE0EE334129353763-R154-01 (NotRun; verifies REQ-FD5AE0EE334129353763-R154-01).** NotRun: Introduce server as optional restore-test adapter; graph refuses before constructing runtime.

**REQ-FD5AE0EE334129353763-R154-02.** Backup build MUST keep restore authority and provider qualification separate from selected optional package features.

**TEST-FD5AE0EE334129353763-R154-02 (NotRun; verifies REQ-FD5AE0EE334129353763-R154-02).** NotRun: A durable restore feature compiles against mock volatile provider; mark runtime evidence NotRun and no durable profile accepted.

### Applicability and remaining decisions

Build and graph evidence only; no runtime profile qualification or source activation.

**Open before D4:** Actual lock, toolchain, external version and target/feature qualification remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select exactly storage-api, checkpoint, wal, recovery, security, core, resource, error as normal internal dependencies, zero dev/build. Archive-id1 over d1c-id1 only as recorded in root. Backup uses storage-api for exact scoped immutable bytes, eligible fresh isolated destination and publish/barrier evidence plus narrowly forwarded encoding-owned digest roles; checkpoint for pinned current authoritative cut and allocation ledger; WAL for verified sealed extent and exact record selector/locator; recovery for private exact read-only replay/validation; security for already authorized source/destination custody and scope; core for typed database/profile/lifecycle references; resource for charged pins/budget; error for typed refusal. Backup does not import concrete native provider, transaction, encoding, platform, AP1 or migration. Host alone supplies the selected existing concrete provider and owner factory ports; Core/composition never import backup or add an archive command to ordinary serving Ready. Selected only existing seven src modules listed in backup crate design; no AP1 or direct external SHA; actual import/feature proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md).

**REQ-FD5AE0EE334129353763-R162-01.** MUST constrain backup archive cell to this precise owner edge/module set and exclude AP1/native/direct digest dependency.

**TEST-FD5AE0EE334129353763-R162-01 (NotRun; verifies REQ-FD5AE0EE334129353763-R162-01).** Proposed NotRun: add a direct backup→encoding, then archive-format edge; reject both despite format or digest convenience.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

### Proposed isolated bkp-cut-v1
Select only existing lib.rs, distributed_cut.rs, incremental.rs, protected_cut.rs rooted at lib.rs; explicit default-off bkp-cut-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Synthetic proof bundles supplied by independent fixture authority; no actual coordinator, cryptography, provider or WAL access.

Controlling design references: [backup.md](../../docs/implementation/crates/backup.md) · [lib.contract.md](src/lib.contract.md) · [distributed_cut.contract.md](src/distributed_cut.contract.md) · [incremental.contract.md](src/incremental.contract.md) · [protected_cut.contract.md](src/protected_cut.contract.md).

**REQ-FD5AE0EE334129353763-R196-01.** bkp-cut-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-FD5AE0EE334129353763-R196-01 (NotRun; verifies REQ-FD5AE0EE334129353763-R196-01).** bkp-cut-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-backup/src/protected_cut.rs under exact default-off bkp-cut-v1 selected native library/unit invocation, relative path ../../../tests/integration/protected_media_and_replica_evidence.rs resolves to original tests/integration/protected_media_and_replica_evidence.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Manifest-level graph admission: 19 inherited selected source roles (Backup4+Resource8+Error7), normal Backup→Resource/Error and Resource→Error only, no extra integration target or provider edge. Preserve all normal builds and reject any implicit feature union.

Controlling design references: [backup.md](../../docs/implementation/crates/backup.md) · [protected_media_and_replica_evidence.contract.md](../../tests/integration/protected_media_and_replica_evidence.contract.md) · [protected_cut.contract.md](src/protected_cut.contract.md).

**REQ-FD5AE0EE334129353763-R197-01.** BKP-CUT-V1 manifest MUST preserve its exact selected normal role/edge set, adding only its named private test path with matching cfg.

**TEST-FD5AE0EE334129353763-R197-01 (NotRun; verifies REQ-FD5AE0EE334129353763-R197-01).** PC-GRAPH01: verify actual selected unit path and cfg against 19 inherited selected source roles (Backup4+Resource8+Error7), normal Backup→Resource/Error and Resource→Error only, no extra integration target or provider edge. Normal library omits this child; graph observation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact verification-only attachment to approved BKP-CUT-V1. Actual protected restore, physical replica repair, media extraction, cryptographic digest/tag/key custody and real reader adoption remain unqualified. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact default-off package declaration

**REQ-FD5AE0EE334129353763-R235-MANIFEST-01.** Local default-off package manifest binds only the previously selected exact fixture profiles bkp-cut-v1 and declared normal dependency edges error, resource; g1-v selectors only and dependency defaults disabled. Root workspace membership and lock are separately reconciled, not release or live capability authority. No build/dev/native/external edge or extra Cargo target. Preserve private selected test children only.

**TEST-FD5AE0EE334129353763-R235-MANIFEST-01 (NotRun in design; verifies REQ-FD5AE0EE334129353763-R235-MANIFEST-01).** Verify actual member metadata, separate selected graphs, resource and error feature closure, default-off build, strict Clippy and scoped tests; rejection of forbidden union where applicable. Actual measured evidence archived separately.


## Revision 238 — Detached B1/H1 exact reference fixture

Rev238 exact explicit default-off archive-id1 over d1c-id1, using already registered StorageApi/archive-id1 and WAL/archive-id1 forwarding, Checkpoint, Recovery, Security, Core, Resource and Error d1c-id1 normal edges only. No provider/direct Encoding/Native/Platform or dev/build edges, no unrelated feature union; original BKP-CUT-V1 preserved. Real local selected graph and tests separately recorded. No host deployment, encryption or publication authority.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.

## Rev241 — archive typed genesis fixture selector

The default-off `archive-typed-fixture` selector forwards only existing `archive-id1` and the existing approved Recovery owner edge's `archive-typed-fixture` selector. No added dependency, default feature, direct Encoding/native/provider edge or publishing authority. Independent BKP-CUT-V1 remains mutually exclusive with D1C. The exact fixture selector shall be built and tested independently under the locked graph. This selector does not qualify live backup source enrollment, physical destination restore, retention, temporal authorization, receipt, or protected/encrypted media.


## Revision 242 — Concrete selected historical point fixture adapter

**REQ-FD5AE0EE334129353763-R242-01.** A separately selected default-off archive-history-point-fixture marker forwards archive-typed-fixture and the existing StorageAPI history-point-fixture feature only. No new direct dependency, source path, package, durable activation or cross-crate authority interface. Ordinary archive and default-off remain distinct. The existing Backup→StorageAPI edge carries neutral detached facts; never add a Query→Backup/Recovery edge.

**TEST-FD5AE0EE334129353763-R242-01 (NotRun in design; verifies REQ-FD5AE0EE334129353763-R242-01).** Run selected archive-history-point-fixture and previous archive-typed-fixture/archive-id1/bkp-cut-v1 independently, strict Clippy and default-off, graph verifies only explicit marker forwarding on old edge. Mixed G1-V/durable profiles refuse.

Actual scoped fixture evidence is recorded separately. No historical publication or production qualification.


## Revision 243 — Concrete fixture source lease feature

**REQ-FD5AE0EE334129353763-R243-HISTORY-01.** Default-off archive-history-source-fixture forwards only already selected Backup→Core historical-release fixture and Backup→Security historical-point-policy fixture on existing direct edges, plus archive-history-point-fixture. No runtime activation, new dependency, source path, production lease, role or ordinary profile union.

**TEST-FD5AE0EE334129353763-R243-HISTORY-01 (NotRun as full design evidence; verifies REQ-FD5AE0EE334129353763-R243-HISTORY-01).** Selected archive-history-source-fixture actual owner-host integration, strict Clippy, separate prior archive fixture and default-off checks. No new edges or root lock changes in this overlay.

Actual selected diagnostic evidence is separate; production source, policy and release qualification remain held.

## Rev262 — Selected whole-plan disposition comparison

Default-off `private-staging-plan-disposition-fixture` selects existing `archive-typed-fixture` only. No new direct dependency, no new security, dispatch, transaction, native or ordinary execution authority edge; old archive typed profiles do not expose the new full-roster observation APIs. Actual current scoped authority remains independently required of static host. No default activation.
