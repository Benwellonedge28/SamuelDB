---
document_id: "SDB-DOC-DC702A958671CB70FB58"
title: "Build contract: crates/samueldb-transaction/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-transaction/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-transaction/Cargo.toml"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: ["wal","mvcc","catalog","schema","model","security","storage-api","index-api","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-DC702A958671CB70FB58-074848E0F6","REQ-DC702A958671CB70FB58-2649C12C29","REQ-DC702A958671CB70FB58-39988937F7","REQ-DC702A958671CB70FB58-BBFC16FDE3","REQ-DC702A958671CB70FB58-8BDBFFB283","REQ-DC702A958671CB70FB58-5831A23246","REQ-DC702A958671CB70FB58-FA19F47C71","REQ-DC702A958671CB70FB58-R150-01","REQ-DC702A958671CB70FB58-R150-02","REQ-DC702A958671CB70FB58-R160-01","REQ-DC702A958671CB70FB58-R166-01","REQ-DC702A958671CB70FB58-R170-01","REQ-DC702A958671CB70FB58-R194-01","REQ-DC702A958671CB70FB58-R196-01"]
test_ids: ["TEST-DC702A958671CB70FB58-9A8163E88B","TEST-DC702A958671CB70FB58-R150-01","TEST-DC702A958671CB70FB58-R150-02","TEST-DC702A958671CB70FB58-R160-01","TEST-DC702A958671CB70FB58-R166-01","TEST-DC702A958671CB70FB58-R170-01","TEST-DC702A958671CB70FB58-R194-01","TEST-DC702A958671CB70FB58-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "aa22fb2a94997923777136c78ba1456d7d88582da7a57c06f682433a3760b83c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88326f4a1ae4e25eddb0796065506232f2a65ea794821ba7be272b1f6c39d6ac"
paired_requirement_tests: [{"requirement":"REQ-DC702A958671CB70FB58-R150-01","test":"TEST-DC702A958671CB70FB58-R150-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R150-02","test":"TEST-DC702A958671CB70FB58-R150-02","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R160-01","test":"TEST-DC702A958671CB70FB58-R160-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R166-01","test":"TEST-DC702A958671CB70FB58-R166-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R170-01","test":"TEST-DC702A958671CB70FB58-R170-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R194-01","test":"TEST-DC702A958671CB70FB58-R194-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R196-01","test":"TEST-DC702A958671CB70FB58-R196-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-transaction/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-transaction`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/transaction.md) governs implementation. The planned crate role is: Validate scopes and dependencies under serialized decision; attribute WAL marker and publish exact one outcome/frontier.

Public boundary: Transaction,CommitCoordinator,CommitReceipt,OutcomeLookup.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-recovery` or transfer that owner’s authority into `samueldb-transaction`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-wal`, `samueldb-mvcc`, `samueldb-catalog`, `samueldb-schema`, `samueldb-model`, `samueldb-security`, `samueldb-storage-api`, `samueldb-index-api`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed transaction activation record + pinned workspace policy
   ↓
crates/samueldb-transaction/Cargo.toml
   ↓
locked resolved package units + transaction crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-transaction`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-transaction` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-TRANSACTION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-TRANSACTION-02: inject a direct normal dependency on `samueldb-recovery`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-TRANSACTION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Validate scopes and dependencies under serialized decision; attribute WAL marker and publish exact one outcome/frontier. All runtime and Cargo execution remain NotRun.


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
| Data model | L13: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L13: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L9: literal candidate | Review context |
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
| REQ-DC702A958671CB70FB58-074848E0F6 | 1 | requirement_group |
| REQ-DC702A958671CB70FB58-2649C12C29 | 7 | requirement_group |
| REQ-DC702A958671CB70FB58-39988937F7 | 11 | requirement_group |
| REQ-DC702A958671CB70FB58-BBFC16FDE3 | 17 | requirement_group |
| REQ-DC702A958671CB70FB58-8BDBFFB283 | 37 | requirement_group |
| REQ-DC702A958671CB70FB58-5831A23246 | 41 | requirement_group |
| REQ-DC702A958671CB70FB58-FA19F47C71 | 45 | requirement_group |
| TEST-DC702A958671CB70FB58-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned Cargo declaration for exact transaction library root and profile targets; uses owner-approved candidate ceiling and reviewed edge-kind/target/feature records, not existing manifest or runtime activation.

Controlling and related design paths: [transaction.md](../../docs/implementation/crates/transaction.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-DC702A958671CB70FB58-R150-01.** MUST limit all direct internal activated edges to wal, mvcc, catalog, schema, model, security, storage-api, index-api, core, resource and error subject to precise normal/build/dev and feature/target approval. No direct recovery/concrete storage/transport edge even to simplify receipt handling.

**TEST-DC702A958671CB70FB58-R150-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R150-01).** On candidate graph insert optional direct recovery edge or a hidden concrete native provider build edge; validator rejects activation even though unrelated approved workspace uses them. Check actual source existence and profile-specific dependency closure against pinned graph before activation.

**REQ-DC702A958671CB70FB58-R150-02.** MUST select only named eligible source-backed targets, no placeholder package, unrestricted all-features activation or implicit WAL/durable path in G1-V. P-SAFE and lock/toolchain/source provenance govern actual unit closure; compiling target alone is not profile qualification.

**TEST-DC702A958671CB70FB58-R150-02 (NotRun; verifies REQ-DC702A958671CB70FB58-R150-02).** Missing transaction source yields Blocked, not successful manifest validation. After actual source and reviewed edge-kind selectors exist, inspect minimal profile resolved units and invoke volatile fixture; a durable/optional feature introduced via default/unification fails profile validation, no runtime certification.

### Applicability and open decisions

Manifest owns declared package/target selection only, not WAL/transaction decision or profile authority. Exact versions, MSRV and external packages undecided.

**Open before D4:** Approved normal/dev/build edges, feature predicates, source, compilation and qualification evidence remain open.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: mvcc, catalog, schema, model, security, storage-api, core, resource, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. Remaining owner-ceiling edges index-api, wal are explicitly excluded from this first cell; they retain future conditional authority only. The reusable transaction-owned generic volatile adapter depends only on the existing storage-api port; embedding host injects memory provider. The core and model role contracts preserve existing associated types and owner values. No WAL and no index-api activation in this profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [transaction.md](../../docs/implementation/crates/transaction.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

transaction is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: wal, mvcc, catalog, schema, model, security, storage-api, core, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. The selected WAL edge is durable-only; G1-V still excludes WAL and index-api. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. WAL direct owner port carries standalone reservation and terminal record evidence, while MVCC/catalog/schema/model own the coherent frontier and typed object semantics. Security/core/resource/error and storage-api carry the existing scoped admission and ownership; index-api stays excluded.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-DC702A958671CB70FB58-R160-01.** MUST admit only the exact selected transaction edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-DC702A958671CB70FB58-R160-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R160-01).** Proposed NotRun: add transaction→index-api under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Proposed default-off q0-read-extension requires own g1-v plus Core q0-read-extension over already allowed Core normal edge. No new package edge or runtime testkit. Transaction wrapper hides Core runtime types from Query.

Controlling design references: [transaction.contract.md](src/transaction.contract.md) · [Cargo.toml.contract.md](../samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../samueldb-query/Cargo.toml.contract.md).

**REQ-DC702A958671CB70FB58-R166-01.** Transaction selector MUST refuse if its Core or G1-V prerequisite is not selected and cannot activate any durable/archive/provider or Query code transitively.

**TEST-DC702A958671CB70FB58-R166-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R166-01).** NotRun: Remove propagation of Core selector from Transaction graph; refuse and never report capability. Full scoped graph uses existing Core edge only.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Propose default-off j1-read-extension requiring own q0-read-extension and its existing Core q0-read-extension edge only. Same 144 base selected source basis and same package roles; two-role Q0-style JoinAttempt is a separate checked adapter entry, not broadening the public single-relation attempt. No direct Query or parser import. Existing Core lifecycle escrow slot shape and operation permit preserve authoritative handoff and do not add modules.

Controlling design references: [transaction.contract.md](src/transaction.contract.md) · [database.contract.md](../samueldb-core/src/database.contract.md) · [Cargo.toml.contract.md](../samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-DC702A958671CB70FB58-R170-01.** Transaction j1-read-extension MUST reuse exact existing owner modules and normal edge closure, selecting the two-role typed attempt only for the separate host gate.

**TEST-DC702A958671CB70FB58-R170-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R170-01).** NotRun: compare Q0-only versus explicit join-read selectors; Q0 cannot begin two-role read and does not acquire new cursor capability.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Proposed default-off k1-read-extension requires own q0-read-extension over existing G1-V and forwards Core k1-read-extension via the already approved normal Core dependency. The existing transaction.rs, state.rs and manager.rs roles supply private point proof, state and registration; no new source role, normal dependency or test target. The public carrier is the existing narrow transaction-side generic API to its consumer, never Core private token or parser AST. The candidate does not enable J1, native Get profile changes, scanner, other language or durable fallback. Actual resolved graph and runtime qualification remain separately NotRun.

Controlling design references: [transaction.md](../../docs/implementation/crates/transaction.md) · [138-sdl-k1-exact-key-value-lookup.md](../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [transaction.contract.md](src/transaction.contract.md) · [state.contract.md](src/state.contract.md) · [manager.contract.md](src/manager.contract.md) · [Cargo.toml.contract.md](../samueldb-core/Cargo.toml.contract.md).

**REQ-DC702A958671CB70FB58-R194-01.** Transaction k1-read-extension MUST use only existing selected source paths and existing normal Core edge, and expose a distinct checked point-attempt entry.

**TEST-DC702A958671CB70FB58-R194-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R194-01).** K1-B2: compare candidate selected Transaction units/dependency set against existing q0-read-extension; no parser or Query import, no new unit path. Missing Core point-extension selector leaves no eligible K1 dispatch and no native fallback.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 196 — Candidate design closure

### Proposed isolated tx-plan-v1
Select only existing lib.rs, deadlock.rs, job_receipts.rs, savepoint.rs rooted at lib.rs; explicit default-off tx-plan-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Separate pure fixture selector no actual WAL/MVCC/Security/Core/Transaction effects. Existing G1-V and D1C and optional composition untouched.

Controlling design references: [transaction.md](../../docs/implementation/crates/transaction.md) · [lib.contract.md](src/lib.contract.md) · [deadlock.contract.md](src/deadlock.contract.md) · [job_receipts.contract.md](src/job_receipts.contract.md) · [savepoint.contract.md](src/savepoint.contract.md).

**REQ-DC702A958671CB70FB58-R196-01.** tx-plan-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-DC702A958671CB70FB58-R196-01 (NotRun; verifies REQ-DC702A958671CB70FB58-R196-01).** tx-plan-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
