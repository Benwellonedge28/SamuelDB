---
document_id: "SDB-DOC-030A0EC766312257B713"
title: "Build contract: examples/backup_restore/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "examples/backup_restore/Cargo.toml"
contract_level: 4
design_path: "examples/backup_restore/Cargo.toml.contract.md"
implementation_path: "examples/backup_restore/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-030A0EC766312257B713-074848E0F6","REQ-030A0EC766312257B713-DEB313FDFD","REQ-030A0EC766312257B713-5D5D127903","REQ-030A0EC766312257B713-115803FCBB","REQ-030A0EC766312257B713-BF4BC8F06B","REQ-030A0EC766312257B713-8105E7E390","REQ-030A0EC766312257B713-6B83857F5C","REQ-030A0EC766312257B713-R154-01","REQ-030A0EC766312257B713-R154-02","REQ-030A0EC766312257B713-R162-01","REQ-030A0EC766312257B713-R238-01"]
test_ids: ["TEST-030A0EC766312257B713-DFAA566E25","TEST-030A0EC766312257B713-R154-01","TEST-030A0EC766312257B713-R154-02","TEST-030A0EC766312257B713-R162-01","TEST-030A0EC766312257B713-R238-01"]
referenced_requirement_ids: []
prior_document_sha256: "70ca3c3e2680b6017ddaa6a9e212ac542c96bf2206a4fc5f1546ffdd41cdd83a"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9476d4d19260f3546ebe4153409fb849fe7b087c0425c76278828593dd5cf58c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-030A0EC766312257B713-074848E0F6","REQ-030A0EC766312257B713-DEB313FDFD"],"requirements":["REQ-030A0EC766312257B713-5D5D127903","REQ-030A0EC766312257B713-115803FCBB"],"dependency":["REQ-030A0EC766312257B713-074848E0F6","REQ-030A0EC766312257B713-DEB313FDFD"],"failure":["REQ-030A0EC766312257B713-8105E7E390","REQ-030A0EC766312257B713-6B83857F5C"],"verification":["TEST-030A0EC766312257B713-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-030A0EC766312257B713-R154-01","test":"TEST-030A0EC766312257B713-R154-01","status":"NotRun"},{"requirement":"REQ-030A0EC766312257B713-R154-02","test":"TEST-030A0EC766312257B713-R154-02","status":"NotRun"},{"requirement":"REQ-030A0EC766312257B713-R162-01","test":"TEST-030A0EC766312257B713-R162-01","status":"NotRun"},{"requirement":"REQ-030A0EC766312257B713-R238-01","test":"TEST-030A0EC766312257B713-R238-01","status":"NotRun"}]
---

# Ownership

This file owns the future manifest at `examples/backup_restore/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/backup_restore target + profile activation
   ↓
examples/backup_restore/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../../docs/ci-cd/BUILD.md) control admission.

# Scalability

No semantic limit is imposed on qualified workloads, clients or test cases. Bound each actual build and case by a recorded budget, preserving a distinct incomplete result when limits prevent coverage.

# Determinism

Freeze exact target/profile, features, compiler, lock and fixture identity. Record independently the activated dependencies and output evidence; a different host or default feature set is a new evidence cell.

# Resource safety

Isolate build artifacts and inputs; use no production dataset or credentials. Include test, macro, host and generated units in Safe Rust evidence. Cancelled or failed work does not publish a release artifact.

# Errors

Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.

# Serialization

Cargo TOML selects package/target inputs; keep runtime data and protocol representation in their owners. Record manifest/lock hashes and resolved dependency evidence; do not serialize actual secrets or user data into build metadata.

# Testing

**Proposed, NotRun:** TARGET-EXAMPLES-BACKUP_RESTORE-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-BACKUP_RESTORE-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-BACKUP_RESTORE-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L5: Does not own | Review section |
| Requirements | L9: Invariants | Review section |
| Invariants | L9: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L15: Integration | Review section |
| Concurrency | L33: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | L3: literal candidate | Review context |
| Serialization | L43: Serialization | Review section |
| Compatibility | L12: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-030A0EC766312257B713-074848E0F6 | 1 | requirement_group |
| REQ-030A0EC766312257B713-DEB313FDFD | 5 | requirement_group |
| REQ-030A0EC766312257B713-5D5D127903 | 9 | requirement_group |
| REQ-030A0EC766312257B713-115803FCBB | 15 | requirement_group |
| REQ-030A0EC766312257B713-BF4BC8F06B | 35 | requirement_group |
| REQ-030A0EC766312257B713-8105E7E390 | 39 | requirement_group |
| REQ-030A0EC766312257B713-6B83857F5C | 43 | requirement_group |
| TEST-030A0EC766312257B713-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `examples/backup_restore/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-030A0EC766312257B713-074848E0F6, REQ-030A0EC766312257B713-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-030A0EC766312257B713-5D5D127903, REQ-030A0EC766312257B713-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `examples/backup_restore/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-030A0EC766312257B713-074848E0F6, REQ-030A0EC766312257B713-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-030A0EC766312257B713-8105E7E390, REQ-030A0EC766312257B713-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-EXAMPLES-BACKUP_RESTORE-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Offline isolated recovery and archive scope example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-BACKUP_RESTORE-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build.  […]; existing IDs TEST-030A0EC766312257B713-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-030A0EC766312257B713-5D5D127903, REQ-030A0EC766312257B713-115803FCBB and existing verification identifiers TEST-030A0EC766312257B713-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected isolated offline archive restore example manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-030A0EC766312257B713-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this isolated offline archive restore example package; no private bypass.

**TEST-030A0EC766312257B713-R154-01 (NotRun; verifies REQ-030A0EC766312257B713-R154-01).** NotRun: Propose private storage import used to force restored target readiness absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-030A0EC766312257B713-R154-02.** MUST preserve narrow target semantics: read-only verification example cannot imply writable adoption; refuse unsupported cells instead of expanding defaults.

**TEST-030A0EC766312257B713-R154-02 (NotRun; verifies REQ-030A0EC766312257B713-R154-02).** NotRun: Select example without adoption qualification; report supported read-only verification only and adoption excluded.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Propose a distinct native archive-id1 cell for B1-ID1/H1-ID1, fresh synthetic mode3 source and isolated read-only target; retain the exact earlier G1-V and D1C-ID1 invocations, all existing mode2 B1/H1 bytes and feature flags unchanged. Host and target x86_64-unknown-linux-gnu; proposed rustc1.97.1, edition2021 and resolver2 as R161. No toolchain/lock/source/build qualification. Host selects archive-id1 (defaults off), never g1-v; d1c-id1 is mandatory base of this separate archive cell. For packages marked archive-id1, enable d1c-id1 and archive-id1 explicitly, with defaults disabled; all other selected shared owners receive d1c-id1 only. Each owner’s selected internal edges remain exactly listed; if an archive-enabled owner points to another archive-enabled owner request both flags, else request d1c-id1 only. Host normal/dev requests both flags on archive-enabled package edges and only d1c-id1 otherwise. No feature changes in the separate earlier D1C-ID1 cell, no defaults/all-features or workspace-wide feature union. One exact external normal dependency remains encoding-only compute-sha256 =0.0.4 with defaults disabled and no extra feature, pinned registry archive digest b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; do not add another external dependency or expose implementation state. Host has no direct SHA dependency, backup obtains narrow encoding-owned digest roles via existing storage-api→encoding dependency. Runtime and independent vectors remain NotRun.

Use existing examples/backup_restore/Cargo.toml and src/main.rs, package samueldb-example-backup-restore, binary target backup_restore. Embedded host binary and its seven existing tests are not selected in this archive cell; retain all those target definitions unchanged. One explicit integration target backup_restore at tests/integration/backup_restore.rs within this new host manifest, no duplicate target path or automatic discovery. Normal host uses existing mode3 public concrete factory and owner seams plus backup API (no engine duplication); dev-only testkit and encoding direct edges, zero build edges. Testkit remains verification library, no direct backup dependency or normal reachability. Owner libraries select only existing src/lib.rs roots, zero selected dev/build edges. No AP1 archive-format, migration, protected export, remote, backup promotion or new StoreID import branch.

Exact normal edges: core, registry, resource, error, transaction, storage-native, types, numeric, model, schema, security, storage-api, wal, checkpoint, recovery, composition, platform, backup. Dev-only testkit, encoding. Zero build. Backup uses storage-api for exact scoped immutable bytes, eligible fresh isolated destination and publish/barrier evidence plus narrowly forwarded encoding-owned digest roles; checkpoint for pinned current authoritative cut and allocation ledger; WAL for verified sealed extent and exact record selector/locator; recovery for private exact read-only replay/validation; security for already authorized source/destination custody and scope; core for typed database/profile/lifecycle references; resource for charged pins/budget; error for typed refusal. Backup does not import concrete native provider, transaction, encoding, platform, AP1 or migration. Host alone supplies the selected existing concrete provider and owner factory ports; Core/composition never import backup or add an archive command to ordinary serving Ready. No source implementation or actual compile proof.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [main.contract.md](src/main.contract.md) · [backup_restore.contract.md](../../tests/integration/backup_restore.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-030A0EC766312257B713-R162-01.** MUST admit only exact archive host normal/dev edges and existing binary/integration paths, with no duplicate embedded targets or implicit feature activation.

**TEST-030A0EC766312257B713-R162-01 (NotRun; verifies REQ-030A0EC766312257B713-R162-01).** Proposed NotRun: request all targets or declare embedded crash_recovery again under archive host; reject target matrix without changing prior embedded declarations.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 238 — independently narrowed synthetic fixture build proposal

REQ-030A0EC766312257B713-R238-01: The separate proposed default-off host selector `archive-id1-fixture` MUST admit only actual synthetic byte, archive and replay fixture dependencies: Backup, WAL, Transaction, Storage API, Resource, Error. The exact existing `backup_restore` binary and `backup_restore` named integration target share these six direct normal edges, zero direct dev or build edges and no new external dependency. Select D1C-ID1 on each, archive-id1 additionally on Backup, WAL and Storage API; the owner transitive graph remains independently qualified. The existing broader `archive-id1` host contract (including native provider, testkit/encoding and destination custody evidence) is not activated, superseded or claimed by this fixture selector. It MUST report structural proof and no qualified destination materialization. Explicit scoped owner approval remains pending; local candidate compilation alone does not amend the broader admitted design graph.

TEST-030A0EC766312257B713-R238-01 (NotRun documentary obligation): Independently inspect exact Cargo graph and target/dep-info membership, run both named target and actual binary under locked offline native fixture selection, strict all-target Clippy and fmt; require default-off no target. No broad profile selection, production provider publication, restore/vault, writer readiness or deployment. Record actual fixture evidence separately from approval and broader profile completion.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
