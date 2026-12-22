---
document_id: "SDB-DOC-37A6F50FA2A303CABA76"
title: "Implementation contract: samueldb-backup"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "backup"
contract_level: 2
design_path: "docs/implementation/crates/backup.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["storage-api","checkpoint","wal","recovery","security","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-37A6F50FA2A303CABA76-R154-01","REQ-37A6F50FA2A303CABA76-R154-02","REQ-37A6F50FA2A303CABA76-R162-01"]
test_ids: ["TEST-37A6F50FA2A303CABA76-EFF5EF978D","TEST-37A6F50FA2A303CABA76-R154-01","TEST-37A6F50FA2A303CABA76-R154-02","TEST-37A6F50FA2A303CABA76-R162-01"]
referenced_requirement_ids: ["F19","F27","F58"]
prior_document_sha256: "4d2046deaf193d747b13b2d82f57ea5383e0f660204a1a1d1f678374d35adbec"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe712153dea9ff8635ca0dcb8d7e478bc29352076ec2fa2a427c73281305774b"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-37A6F50FA2A303CABA76-EFF5EF978D"],"dependency":["TEST-37A6F50FA2A303CABA76-EFF5EF978D"],"failure":["TEST-37A6F50FA2A303CABA76-EFF5EF978D"],"verification":["TEST-37A6F50FA2A303CABA76-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-37A6F50FA2A303CABA76-R154-01","test":"TEST-37A6F50FA2A303CABA76-R154-01","status":"NotRun"},{"requirement":"REQ-37A6F50FA2A303CABA76-R154-02","test":"TEST-37A6F50FA2A303CABA76-R154-02","status":"NotRun"},{"requirement":"REQ-37A6F50FA2A303CABA76-R162-01","test":"TEST-37A6F50FA2A303CABA76-R162-01","status":"NotRun"}]
---

# Implementation contract: samueldb-backup

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** BackupJob,ArchiveManifest,RetentionPin,RestoreVerification.
**Behavior:** Pin/copy/verify/publish or restore to isolated target and expose promotion gate.
**Allowed direct internal dependencies:** [storage-api](storage-api.md), [checkpoint](checkpoint.md), [wal](wal.md), [recovery](recovery.md), [security](security.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F19](../FEATURE-REGISTER.md#f19), [F27](../FEATURE-REGISTER.md#f27), [F58](../FEATURE-REGISTER.md#f58).
**Authority contracts:** [11-backup-migration-ops](../11-backup-migration-ops.md).

## Acceptance and failure handling
Chain gap, interrupted upload, wrong key and checksum mismatch cannot produce success.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-backup/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-backup/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-backup/src/backup.rs` | **backup:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-backup/src/snapshot.rs` | **snapshot:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-backup/src/incremental.rs` | **incremental:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-backup/src/archive.rs` | **archive:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-backup/src/restore.rs` | Verified manifest, bound and new target -> isolated replay evidence, never source mutation. | Key/log gap blocks promotion; new namespace and evidence required. |
| `crates/samueldb-backup/src/point_in_time.rs` | **point in time:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-backup/src/verification.rs` | **verification:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L8: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-37A6F50FA2A303CABA76-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `storage-api`, `checkpoint`, `wal`, `recovery`, `security`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** BackupJob,ArchiveManifest,RetentionPin,RestoreVerification.; existing IDs TEST-37A6F50FA2A303CABA76-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** BackupJob,ArchiveManifest,RetentionPin,RestoreVerification.; existing IDs TEST-37A6F50FA2A303CABA76-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Chain gap, interrupted upload, wrong key and checksum mismatch cannot produce success.; existing IDs TEST-37A6F50FA2A303CABA76-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Chain gap, interrupted upload, wrong key and checksum mismatch cannot produce success.; existing IDs TEST-37A6F50FA2A303CABA76-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized capture/restore lifecycle from exact pin/cut -> verified archive publication or isolated read-only restore evidence.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-backup/Cargo.toml.contract.md) · [backup.contract.md](../../../crates/samueldb-backup/src/backup.contract.md) · [restore.contract.md](../../../crates/samueldb-backup/src/restore.contract.md).

### Normative behaviour and paired acceptance

**REQ-37A6F50FA2A303CABA76-R154-01.** Backup crate MUST require exact source/cut/chain and custody evidence before published-restorable classification.

**TEST-37A6F50FA2A303CABA76-R154-01 (NotRun; verifies REQ-37A6F50FA2A303CABA76-R154-01).** NotRun: Supply valid objects covering all but one mandatory log coordinate; no successful backup.

**REQ-37A6F50FA2A303CABA76-R154-02.** Backup crate MUST refuse writer promotion absent independent exclusion of old writer and fresh approved writer proof.

**TEST-37A6F50FA2A303CABA76-R154-02 (NotRun; verifies REQ-37A6F50FA2A303CABA76-R154-02).** NotRun: Restore valid B1 into isolated target while original writer remains admitted; read-only state only.

### Applicability and remaining decisions

Backup owns capture/restore orchestration, not original commit, security, provider or writer authority.

**Open before D4:** Actual Safe Rust builds, verified backup bytes and cold isolated restores remain runtime obligations.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

For separately selected archive-id1 only admit lib.rs, backup.rs, archive.rs, snapshot.rs, restore.rs, verification.rs and point_in_time.rs. Exclude distributed_cut.rs, incremental.rs, protected_cut.rs; no AP1, migration or remote/export protection. Backup uses storage-api for exact scoped immutable bytes, eligible fresh isolated destination and publish/barrier evidence plus narrowly forwarded encoding-owned digest roles; checkpoint for pinned current authoritative cut and allocation ledger; WAL for verified sealed extent and exact record selector/locator; recovery for private exact read-only replay/validation; security for already authorized source/destination custody and scope; core for typed database/profile/lifecycle references; resource for charged pins/budget; error for typed refusal. Backup does not import concrete native provider, transaction, encoding, platform, AP1 or migration. Host alone supplies the selected existing concrete provider and owner factory ports; Core/composition never import backup or add an archive command to ordinary serving Ready. B1-ID1 exact current cut and H1-ID1 verified full historical extent/typed selectors preserve complete allocation evidence; restored target is read-only inspection, never writer-ready or promoted. Keep original mode2 B1/H1 design untouched. No new source path.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-backup/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-backup/src/lib.contract.md) · [backup.contract.md](../../../crates/samueldb-backup/src/backup.contract.md) · [archive.contract.md](../../../crates/samueldb-backup/src/archive.contract.md) · [snapshot.contract.md](../../../crates/samueldb-backup/src/snapshot.contract.md) · [restore.contract.md](../../../crates/samueldb-backup/src/restore.contract.md) · [verification.contract.md](../../../crates/samueldb-backup/src/verification.contract.md) · [point_in_time.contract.md](../../../crates/samueldb-backup/src/point_in_time.contract.md).

**REQ-37A6F50FA2A303CABA76-R162-01.** MUST select only seven existing backup source modules and reject writer promotion, unsupported profile, or out-of-scope direct owner edge.

**TEST-37A6F50FA2A303CABA76-R162-01 (NotRun; verifies REQ-37A6F50FA2A303CABA76-R162-01).** Proposed NotRun: attempt import of protected_cut or incremental and offer writer promotion after structural archive success; reject both branch and promotion without changing archived bytes.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
