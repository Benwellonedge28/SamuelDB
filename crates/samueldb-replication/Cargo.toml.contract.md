---
document_id: "SDB-DOC-5A30FAE54B86FDB6EA02"
title: "Build contract: crates/samueldb-replication/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-replication/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-replication/Cargo.toml"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: ["cluster","wal","transaction","storage-api","platform","protocol","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-5A30FAE54B86FDB6EA02-074848E0F6","REQ-5A30FAE54B86FDB6EA02-2649C12C29","REQ-5A30FAE54B86FDB6EA02-39988937F7","REQ-5A30FAE54B86FDB6EA02-BBFC16FDE3","REQ-5A30FAE54B86FDB6EA02-8BDBFFB283","REQ-5A30FAE54B86FDB6EA02-5831A23246","REQ-5A30FAE54B86FDB6EA02-FA19F47C71","REQ-5A30FAE54B86FDB6EA02-R154-01","REQ-5A30FAE54B86FDB6EA02-R154-02","REQ-5A30FAE54B86FDB6EA02-R195-01","REQ-5A30FAE54B86FDB6EA02-R196-01"]
test_ids: ["TEST-5A30FAE54B86FDB6EA02-9A8163E88B","TEST-5A30FAE54B86FDB6EA02-R154-01","TEST-5A30FAE54B86FDB6EA02-R154-02","TEST-5A30FAE54B86FDB6EA02-R195-01","TEST-5A30FAE54B86FDB6EA02-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "c0b30cb5741376f82a7ae9baa6738ef7349a8e24f93f07cc7d9fe66a97d2a66a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ec62871c0386bae553ca4a78a560cf095350a25c5eeb9928e73636c7ee6987cd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-5A30FAE54B86FDB6EA02-074848E0F6","REQ-5A30FAE54B86FDB6EA02-2649C12C29"],"requirements":["REQ-5A30FAE54B86FDB6EA02-39988937F7","REQ-5A30FAE54B86FDB6EA02-BBFC16FDE3"],"dependency":["REQ-5A30FAE54B86FDB6EA02-074848E0F6","REQ-5A30FAE54B86FDB6EA02-2649C12C29"],"failure":["REQ-5A30FAE54B86FDB6EA02-5831A23246","REQ-5A30FAE54B86FDB6EA02-FA19F47C71"],"verification":["TEST-5A30FAE54B86FDB6EA02-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-5A30FAE54B86FDB6EA02-R154-01","test":"TEST-5A30FAE54B86FDB6EA02-R154-01","status":"NotRun"},{"requirement":"REQ-5A30FAE54B86FDB6EA02-R154-02","test":"TEST-5A30FAE54B86FDB6EA02-R154-02","status":"NotRun"},{"requirement":"REQ-5A30FAE54B86FDB6EA02-R195-01","test":"TEST-5A30FAE54B86FDB6EA02-R195-01","status":"NotRun"},{"requirement":"REQ-5A30FAE54B86FDB6EA02-R196-01","test":"TEST-5A30FAE54B86FDB6EA02-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-replication/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-replication`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/replication.md) governs implementation. The planned crate role is: Implement persisted votes/logs and leader/follower decisions, confirming replica ACK only after barriers.

Public boundary: Term,LogIndex,ReplicaState,AppendEntries,InstallSnapshot.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-distributed` or transfer that owner’s authority into `samueldb-replication`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-cluster`, `samueldb-wal`, `samueldb-transaction`, `samueldb-storage-api`, `samueldb-platform`, `samueldb-protocol`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed replication activation record + pinned workspace policy
   ↓
crates/samueldb-replication/Cargo.toml
   ↓
locked resolved package units + replication crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-replication`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-replication` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-REPLICATION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-REPLICATION-02: inject a direct normal dependency on `samueldb-distributed`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-REPLICATION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Implement persisted votes/logs and leader/follower decisions, confirming replica ACK only after barriers. All runtime and Cargo execution remain NotRun.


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
| REQ-5A30FAE54B86FDB6EA02-074848E0F6 | 1 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-2649C12C29 | 7 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-39988937F7 | 11 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-BBFC16FDE3 | 17 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-8BDBFFB283 | 37 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-5831A23246 | 41 | requirement_group |
| REQ-5A30FAE54B86FDB6EA02-FA19F47C71 | 45 | requirement_group |
| TEST-5A30FAE54B86FDB6EA02-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `cluster`, `wal`, `transaction`, `storage-api`, `platform`, `protocol`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-replication/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-replication`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/replication.md) governs implementation. The planned crate role is: Implement persisted votes/logs and leader/follower decisions, confirming replica ACK  […]; existing IDs REQ-5A30FAE54B86FDB6EA02-074848E0F6, REQ-5A30FAE54B86FDB6EA02-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-cluster`, `samueldb-wal`, `samueldb-transaction`, `samueldb-storage-api`, `samueldb-platform`, `samueldb-protocol`, `samueldb-core`, `samueldb-error`.; existing IDs REQ-5A30FAE54B86FDB6EA02-39988937F7, REQ-5A30FAE54B86FDB6EA02-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-replication/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-replication`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/replication.md) governs implementation. The planned crate role is: Implement persisted votes/logs and leader/follower decisions, confirming replica ACK  […]; existing IDs REQ-5A30FAE54B86FDB6EA02-074848E0F6, REQ-5A30FAE54B86FDB6EA02-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-replication` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-5A30FAE54B86FDB6EA02-5831A23246, REQ-5A30FAE54B86FDB6EA02-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-REPLICATION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-REPLICATION-02: inject a direct normal dependency on `samueldb-distributed`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-REPLICATION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidat […]; existing IDs TEST-5A30FAE54B86FDB6EA02-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5A30FAE54B86FDB6EA02-39988937F7, REQ-5A30FAE54B86FDB6EA02-BBFC16FDE3 and existing verification identifiers TEST-5A30FAE54B86FDB6EA02-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned replication package/target/feature dependency declaration; not active manifest.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../docs/implementation/crates/replication.md) · [lib.contract.md](src/lib.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-5A30FAE54B86FDB6EA02-R154-01.** replication manifest MUST reject prohibited direct samueldb-distributed edge even when hidden in optional feature for persisted vote and ordered log.

**TEST-5A30FAE54B86FDB6EA02-R154-01 (NotRun; verifies REQ-5A30FAE54B86FDB6EA02-R154-01).** NotRun — Inject direct optional samueldb-distributed under replication feature for persisted vote and ordered log; affected target cannot qualify.

**REQ-5A30FAE54B86FDB6EA02-R154-02.** replication manifest MUST review target selector, dependency kind and invoking feature for samueldb-wal; allowlist is ceiling only.

**TEST-5A30FAE54B86FDB6EA02-R154-02 (NotRun; verifies REQ-5A30FAE54B86FDB6EA02-R154-02).** NotRun — Enable an unreviewed target-specific samueldb-wal dev/build edge in replication fixture for persisted vote and ordered log; fail affected cell, do not invalidate independently unchanged approved cell.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

REPL-MODEL0 proposed package activation design only: The proposed selector repl-model0-reference is default off; exact selected replication roles: lib.rs, acknowledgement.rs, stream.rs, apply.rs, lag.rs, verification.rs, repair.rs, replica.rs. Zero direct normal/dev/build/external/proc-macro dependencies or executable targets; no new source role. Use native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo1.97.1. The cell is a fixed-size scalar transition/reference model accepting a by-value fixture record and one event (or two fixed-size comparison records), no heap, variable-length sequence, clock, I/O, callback, synchronization, credential, actual grant or owner/provider. Constant work per invocation; caller owns test iteration and bounds. Domain-local fixture statuses are not public error codes and never replace Error owner in real deployment. Actual selected normal/test unit graph and P-SAFE/runtime evidence remain NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [replication.md](../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../docs/implementation/376-r056-follower-depth-contract.md) · [lib.contract.md](src/lib.contract.md) · [acknowledgement.contract.md](src/acknowledgement.contract.md) · [stream.contract.md](src/stream.contract.md) · [apply.contract.md](src/apply.contract.md) · [lag.contract.md](src/lag.contract.md) · [verification.contract.md](src/verification.contract.md) · [repair.contract.md](src/repair.contract.md) · [replica.contract.md](src/replica.contract.md).

**REQ-5A30FAE54B86FDB6EA02-R195-01.** REPL-MODEL0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-5A30FAE54B86FDB6EA02-R195-01 (NotRun; verifies REQ-5A30FAE54B86FDB6EA02-R195-01).** REPL-MODEL0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. repl-model0-reference: tests/fault/replica_failure.rs from crates/samueldb-replication/src/lib.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [replication.md](../../docs/implementation/crates/replication.md) · [lib.contract.md](src/lib.contract.md) · [replica_failure.contract.md](../../tests/fault/replica_failure.contract.md).

**REQ-5A30FAE54B86FDB6EA02-R196-01.** crates/samueldb-replication/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-5A30FAE54B86FDB6EA02-R196-01 (NotRun; verifies REQ-5A30FAE54B86FDB6EA02-R196-01).** NotRun: select crates/samueldb-replication's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/fault/replica_failure.rs appear only as child module(s) of crates/samueldb-replication/src/lib.rs. Add tests/fault/replica_failure.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-5A30FAE54B86FDB6EA02-R235-01.** Concrete default-off exact approved synthetic package manifest, no auto-discovered targets or features; only approved dependency graph, private unit attachments and existing inherited workspace fields. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-5A30FAE54B86FDB6EA02-R235-01 (NotRun in design; verifies REQ-5A30FAE54B86FDB6EA02-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
