---
document_id: "SDB-DOC-E62B6451D5634835B481"
title: "Build contract: crates/samueldb-migration/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-migration/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-migration/Cargo.toml"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: ["ingestion","backup","catalog","security","transaction","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E62B6451D5634835B481-074848E0F6","REQ-E62B6451D5634835B481-2649C12C29","REQ-E62B6451D5634835B481-39988937F7","REQ-E62B6451D5634835B481-BBFC16FDE3","REQ-E62B6451D5634835B481-8BDBFFB283","REQ-E62B6451D5634835B481-5831A23246","REQ-E62B6451D5634835B481-FA19F47C71","REQ-E62B6451D5634835B481-R154-01","REQ-E62B6451D5634835B481-R154-02","REQ-E62B6451D5634835B481-R195-01","REQ-E62B6451D5634835B481-R196-01","REQ-E62B6451D5634835B481-R196-02"]
test_ids: ["TEST-E62B6451D5634835B481-9A8163E88B","TEST-E62B6451D5634835B481-R154-01","TEST-E62B6451D5634835B481-R154-02","TEST-E62B6451D5634835B481-R195-01","TEST-E62B6451D5634835B481-R196-01","TEST-E62B6451D5634835B481-R196-02"]
referenced_requirement_ids: []
prior_document_sha256: "4f88d8664d9c88b665920499b3a08c59506a51c2dc34e323349673c439cac9ed"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "adceff89036965a8c8c7122555594d099311325033099fa2a8fae8292d536d8d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-E62B6451D5634835B481-074848E0F6","REQ-E62B6451D5634835B481-2649C12C29"],"requirements":["REQ-E62B6451D5634835B481-39988937F7","REQ-E62B6451D5634835B481-BBFC16FDE3"],"dependency":["REQ-E62B6451D5634835B481-074848E0F6","REQ-E62B6451D5634835B481-2649C12C29"],"failure":["REQ-E62B6451D5634835B481-5831A23246","REQ-E62B6451D5634835B481-FA19F47C71"],"verification":["TEST-E62B6451D5634835B481-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-E62B6451D5634835B481-R154-01","test":"TEST-E62B6451D5634835B481-R154-01","status":"NotRun"},{"requirement":"REQ-E62B6451D5634835B481-R154-02","test":"TEST-E62B6451D5634835B481-R154-02","status":"NotRun"},{"requirement":"REQ-E62B6451D5634835B481-R195-01","test":"TEST-E62B6451D5634835B481-R195-01","status":"NotRun"},{"requirement":"REQ-E62B6451D5634835B481-R196-01","test":"TEST-E62B6451D5634835B481-R196-01","status":"NotRun"},{"requirement":"REQ-E62B6451D5634835B481-R196-02","test":"TEST-E62B6451D5634835B481-R196-02","status":"NotRun"}]
r195_review: {"disposition":"Pure graph proposal; actual build NotRun","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-migration/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-migration`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/migration.md) governs implementation. The planned crate role is: Compare stage/schema and exact receipts, fence source before release. No irreversible publish without tested rollback scope.

Public boundary: MigrationPlan,SchemaMap,CutoverState,ReconciliationReport.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-migration`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-ingestion`, `samueldb-backup`, `samueldb-catalog`, `samueldb-security`, `samueldb-transaction`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed migration activation record + pinned workspace policy
   ↓
crates/samueldb-migration/Cargo.toml
   ↓
locked resolved package units + migration crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-migration`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-migration` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-MIGRATION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MIGRATION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MIGRATION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Compare stage/schema and exact receipts, fence source before release. No irreversible publish without tested rollback scope. All runtime and Cargo execution remain NotRun.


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
| Data model | L3: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L3: literal candidate | Review context |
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
| REQ-E62B6451D5634835B481-074848E0F6 | 1 | requirement_group |
| REQ-E62B6451D5634835B481-2649C12C29 | 7 | requirement_group |
| REQ-E62B6451D5634835B481-39988937F7 | 11 | requirement_group |
| REQ-E62B6451D5634835B481-BBFC16FDE3 | 17 | requirement_group |
| REQ-E62B6451D5634835B481-8BDBFFB283 | 37 | requirement_group |
| REQ-E62B6451D5634835B481-5831A23246 | 41 | requirement_group |
| REQ-E62B6451D5634835B481-FA19F47C71 | 45 | requirement_group |
| TEST-E62B6451D5634835B481-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `ingestion`, `backup`, `catalog`, `security`, `transaction`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-migration/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-migration`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/migration.md) governs implementation. The planned crate role is: Compare stage/schema and exact receipts, fence source before release. No irreversible publi […]; existing IDs REQ-E62B6451D5634835B481-074848E0F6, REQ-E62B6451D5634835B481-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-ingestion`, `samueldb-backup`, `samueldb-catalog`, `samueldb-security`, `samueldb-transaction`, `samueldb-core`, `samueldb-error`.; existing IDs REQ-E62B6451D5634835B481-39988937F7, REQ-E62B6451D5634835B481-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-migration/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-migration`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/migration.md) governs implementation. The planned crate role is: Compare stage/schema and exact receipts, fence source before release. No irreversible publi […]; existing IDs REQ-E62B6451D5634835B481-074848E0F6, REQ-E62B6451D5634835B481-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-migration` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-E62B6451D5634835B481-5831A23246, REQ-E62B6451D5634835B481-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-MIGRATION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MIGRATION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MIGRATION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating […]; existing IDs TEST-E62B6451D5634835B481-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E62B6451D5634835B481-39988937F7, REQ-E62B6451D5634835B481-BBFC16FDE3 and existing verification identifiers TEST-E62B6451D5634835B481-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact dependency graph, not active manifest.

Controlling and related design paths: [migration.md](../../docs/implementation/crates/migration.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-E62B6451D5634835B481-R154-01.** Migration package MUST reject a direct storage-native dependency even in rollback fixtures; obtain restore evidence from the declared backup boundary and keep cutover effects under transaction/core authority.

**TEST-E62B6451D5634835B481-R154-01 (NotRun; verifies REQ-E62B6451D5634835B481-R154-01).** NotRun: Add a rollback dev target that writes restored native pages directly; reject graph qualification, then verify the declared backup and transaction boundary remains eligible without a native-storage edge.

**REQ-E62B6451D5634835B481-R154-02.** Migration build MUST not turn a compatible dependency graph into approval of cutover or reverse mapping.

**TEST-E62B6451D5634835B481-R154-02 (NotRun; verifies REQ-E62B6451D5634835B481-R154-02).** NotRun: Compile synthetic migration mode with absent reverse-history proof; build evidence distinct from blocked rollback qualification.

### Applicability and remaining decisions

Build and graph evidence only; no runtime profile qualification or source activation.

**Open before D4:** Actual lock, toolchain, external version and target/feature qualification remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Select only existing lib.rs, compatibility.rs, mapping_plan.rs, planner.rs, migration.rs, executor.rs, validator.rs, branch_merge.rs under proposed default-off mig-plan-v1. Direct normal Error only (existing ceiling); no Resource/Catalog/Transaction/Ingestion/Backup actual provider edge, external, dev/build/proc-macro package. Exact profile pure computation on synthetic fixture data and independently admitted context. Caller/test composition supplies retained immutable measured input and move-only preheld fixed output buffers plus finite logical work allotment; module must not allocate or grow buffers, grant resource globally, perform external effects or acquire leases. Caller owns actual backing accounting; incomplete output disposed/fenced until exact cleanup, no partial mutation or publication. No wire/digest assignment. Safe Rust checked arithmetic, native proposed x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2 baseline; existing wider ceiling untouched and actual graph NotRun.

Controlling design references: [migration.md](../../docs/implementation/crates/migration.md) · [lib.contract.md](src/lib.contract.md) · [compatibility.contract.md](src/compatibility.contract.md) · [mapping_plan.contract.md](src/mapping_plan.contract.md) · [planner.contract.md](src/planner.contract.md) · [migration.contract.md](src/migration.contract.md) · [executor.contract.md](src/executor.contract.md) · [validator.contract.md](src/validator.contract.md) · [branch_merge.contract.md](src/branch_merge.contract.md).

**REQ-E62B6451D5634835B481-R195-01.** MIG-PLAN-V1 MUST use exact eight source roles and Error-only normal edge with caller-preheld buffers and no actual publisher.

**TEST-E62B6451D5634835B481-R195-01 (NotRun; verifies REQ-E62B6451D5634835B481-R195-01).** MP-01: actual candidate graph containing new Resource or transaction writer edge fails scoped review even if pure transform result matches. NotRun.

**Design handoff disposition:** Pure graph proposal; actual build NotRun.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

### Proposed isolated mig-moveplan-v1
Select only existing lib.rs, portable_archive.rs, rollback.rs rooted at lib.rs; explicit default-off mig-moveplan-v1; direct normal edges Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Caller retains measured immutable original inputs and moves preheld output under finite work; no allocation or Resource authority in this pure subcell. Existing mig-plan-v1 unchanged; no combined features.

Controlling design references: [migration.md](../../docs/implementation/crates/migration.md) · [lib.contract.md](src/lib.contract.md) · [portable_archive.contract.md](src/portable_archive.contract.md) · [rollback.contract.md](src/rollback.contract.md).

**REQ-E62B6451D5634835B481-R196-01.** mig-moveplan-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-E62B6451D5634835B481-R196-01 (NotRun; verifies REQ-E62B6451D5634835B481-R196-01).** mig-moveplan-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. mig-plan-v1: tests/integration/advanced_feature_contracts.rs from crates/samueldb-migration/src/branch_merge.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [migration.md](../../docs/implementation/crates/migration.md) · [branch_merge.contract.md](src/branch_merge.contract.md) · [advanced_feature_contracts.contract.md](../../tests/integration/advanced_feature_contracts.contract.md).

**REQ-E62B6451D5634835B481-R196-02.** crates/samueldb-migration/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-E62B6451D5634835B481-R196-02 (NotRun; verifies REQ-E62B6451D5634835B481-R196-02).** NotRun: select crates/samueldb-migration's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/advanced_feature_contracts.rs appear only as child module(s) of crates/samueldb-migration/src/branch_merge.rs. Add tests/integration/advanced_feature_contracts.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact default-off package declaration

**REQ-E62B6451D5634835B481-R235-MANIFEST-01.** Local default-off package manifest binds only the previously selected exact fixture profiles mig-plan-v1, mig-moveplan-v1 and declared normal dependency edges error; g1-v selectors only and dependency defaults disabled. Root workspace membership and lock are separately reconciled, not release or live capability authority. No build/dev/native/external edge or extra Cargo target. Preserve private selected test children only.

**TEST-E62B6451D5634835B481-R235-MANIFEST-01 (NotRun in design; verifies REQ-E62B6451D5634835B481-R235-MANIFEST-01).** Verify actual member metadata, separate selected graphs, resource and error feature closure, default-off build, strict Clippy and scoped tests; rejection of forbidden union where applicable. Actual measured evidence archived separately.
