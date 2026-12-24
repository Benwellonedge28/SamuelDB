---
document_id: "SDB-DOC-DC702A958671CB70FB58"
title: "Build contract: crates/samueldb-transaction/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 224
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-transaction/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-transaction/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-transaction/Cargo.toml"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: ["wal","mvcc","catalog","schema","model","security","storage-api","index-api","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-DC702A958671CB70FB58-074848E0F6","REQ-DC702A958671CB70FB58-2649C12C29","REQ-DC702A958671CB70FB58-39988937F7","REQ-DC702A958671CB70FB58-BBFC16FDE3","REQ-DC702A958671CB70FB58-8BDBFFB283","REQ-DC702A958671CB70FB58-5831A23246","REQ-DC702A958671CB70FB58-FA19F47C71","REQ-DC702A958671CB70FB58-R150-01","REQ-DC702A958671CB70FB58-R150-02","REQ-DC702A958671CB70FB58-R160-01","REQ-DC702A958671CB70FB58-R166-01","REQ-DC702A958671CB70FB58-R170-01","REQ-DC702A958671CB70FB58-R194-01","REQ-DC702A958671CB70FB58-R196-01","REQ-DC702A958671CB70FB58-R215-01","REQ-DC702A958671CB70FB58-R216-01","REQ-DC702A958671CB70FB58-R221-01","REQ-DC702A958671CB70FB58-R221-K1-01","REQ-DC702A958671CB70FB58-R222-01","REQ-DC702A958671CB70FB58-R224-01"]
test_ids: ["TEST-DC702A958671CB70FB58-9A8163E88B","TEST-DC702A958671CB70FB58-R150-01","TEST-DC702A958671CB70FB58-R150-02","TEST-DC702A958671CB70FB58-R160-01","TEST-DC702A958671CB70FB58-R166-01","TEST-DC702A958671CB70FB58-R170-01","TEST-DC702A958671CB70FB58-R194-01","TEST-DC702A958671CB70FB58-R196-01","TEST-DC702A958671CB70FB58-R215-01","TEST-DC702A958671CB70FB58-R216-01","TEST-DC702A958671CB70FB58-R221-01","TEST-DC702A958671CB70FB58-R221-K1-01","TEST-DC702A958671CB70FB58-R222-01","TEST-DC702A958671CB70FB58-R224-01"]
referenced_requirement_ids: []
prior_document_sha256: "b6e7d4e8815b4a4c1a4bc0c3fbb0cc917c4bb73bac4a9e2bbf280b06d581d577"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88326f4a1ae4e25eddb0796065506232f2a65ea794821ba7be272b1f6c39d6ac"
paired_requirement_tests: [{"requirement":"REQ-DC702A958671CB70FB58-R150-01","test":"TEST-DC702A958671CB70FB58-R150-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R150-02","test":"TEST-DC702A958671CB70FB58-R150-02","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R160-01","test":"TEST-DC702A958671CB70FB58-R160-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R166-01","test":"TEST-DC702A958671CB70FB58-R166-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R170-01","test":"TEST-DC702A958671CB70FB58-R170-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R194-01","test":"TEST-DC702A958671CB70FB58-R194-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R196-01","test":"TEST-DC702A958671CB70FB58-R196-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R215-01","test":"TEST-DC702A958671CB70FB58-R215-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R216-01","test":"TEST-DC702A958671CB70FB58-R216-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R221-01","test":"TEST-DC702A958671CB70FB58-R221-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R221-K1-01","test":"TEST-DC702A958671CB70FB58-R221-K1-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R222-01","test":"TEST-DC702A958671CB70FB58-R222-01","status":"NotRun"},{"requirement":"REQ-DC702A958671CB70FB58-R224-01","test":"TEST-DC702A958671CB70FB58-R224-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held."}
r215_prior_document_sha256: "26ce523365befd1d5b9d50fd01292aa45538b857798a633bb39dcee38a8fc963"
r216_prior_document_sha256: "d1a0b835f6f1549874f77a7f94f1d9474ae529ed98e6f3c6f03f435a5f7d3198"
r221_prior_document_sha256: "8f40ceb0bed371035cc49982b3d5120b2765d169199737d29ad56352ee24ec81"
r221_review: {"disposition":"local-build-pass","remaining_gate":"Exact selected host integration and release/hosted qualification tracked separately; prior paired statuses preserved."}
r221_integrated_review: {"join_source":"23c61734f2a5fe4a80e3a7f3f17615f1c3a867223ce5b4aec2e5a863e03d8651","k1_source":"aa13e6d4b4c7d09181a400f058786b00fc4a0fa27bfd8e09a30ec7ab0e5f2231","scope":"Original base contract preserved; both separately scoped implementation candidate clauses, paired tests, and build features retained. Actual host and release evidence recorded separately."}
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


## Revision 215 — Private extension build candidate

**REQ-DC702A958671CB70FB58-R215-01.** The local candidate MAY select q0-read-extension explicitly on this crate to compile the private physical inventory inspection; default remains empty and G1-V alone has unchanged read dispatch. Existing dependency edges only; no Query, new runtime facade, automatic selection or external package. This selector is preparatory and is not activated in the baseline host.

**TEST-DC702A958671CB70FB58-R215-01 (NotRun for complete production contract).** Compile the explicitly selected scratch owner with existing approved dependency closure and strict Clippy; separately check G1-V without extension. Report source-only candidate separately from activated Q0.


## Revision 216 — Explicit static Q0 feature

**REQ-DC702A958671CB70FB58-R216-01.** The selected q0-read-extension MUST enable G1-V and forward only existing Core and Security Q0 selectors on their existing direct edges. No Transaction-to-Query dependency, no new owner dependency, external package or default activation. Authorized Query selects this extension on the existing Query-to-Transaction edge; existing ordinary G1-V remains independent.

**TEST-DC702A958671CB70FB58-R216-01 (NotRun for complete production contract).** Build the reviewed Q0 extension and baseline G1-V separately, verify resolved dependency/feature graph and strict safe build; default-off control remains unchanged.


## Revision 221 — SQL-J1 local reference owner implementation

**REQ-DC702A958671CB70FB58-R221-01.** Add default-off join-read-extension forwarding the existing q0-read-extension on this package; no new dependency, package, provider or build script. Existing q0-read-extension and g1-v do not activate the JoinAdapter. Query SQL-J1 profile selects this named feature only; exact registered class still required at runtime.

**TEST-DC702A958671CB70FB58-R221-01.** Native locked offline selected join-read-extension build and Clippy, plus prior g1-v and q0-read-extension Clippy, checked separately; no hosted CI or remote provider qualification inferred.


## Rev221 — SDL-K1 transaction implementation

**REQ-DC702A958671CB70FB58-R221-K1-01.** The independently selected, default-off k1-read-extension forwards the existing q0-read-extension and Core point-class feature; it adds no package or normal dependency edge. No mixed host specialization, provider feature, durability, storage format or default-profile widening.

**TEST-DC702A958671CB70FB58-R221-K1-01 (verifies REQ-DC702A958671CB70FB58-R221-K1-01).** Compile locked/no-default baseline and K1 independently; compare direct dependency names and reject any unselected host route. Independent final integration evidence is recorded in the separate verification register; hosted CI and production qualification remain NotRun.


### Joint Rev221 integration note

SQL-J1 and SDL-K1 remain separate, default-off statically reviewed roles on the same original Core transfer/cancellation gate. Join requires its exact same-pin left/right replay closure and may not substitute point evidence; K1 requires its exact single point child and may not substitute scan evidence. Both manifest feature selections can compile together without cross-admitting a request. No additional provider, publication gate, or dependency edge is introduced.


## Rev222 — selected TX-PLAN-V1 implementation

**REQ-DC702A958671CB70FB58-R222-01.** The default-off tx-plan-v1 enables only existing optional Resource/Error normal edges with their g1-v owner surfaces; no dependency, lock, target or default selection is added. Mixed tx-plan-v1 and operational g1-v selection is refused at the facade.

**TEST-DC702A958671CB70FB58-R222-01 (verifies REQ-DC702A958671CB70FB58-R222-01).** Selected cargo test and strict Clippy under locked offline native scope; prior g1-v, Q0, JOIN, K1 are separately selected; mixed and default-off checks. Actual local execution evidence is tracked separately; whole-program and production acceptance remain NotRun.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-DC702A958671CB70FB58-R224-01.** Default-off d1c-id1 selects exact prior planned WAL/MVCC/Catalog/Schema/Model/Security/Storage-API/Core/Resource/Error normal owner edges, no dev/build/recovery/index-api edge. No new package or role outside declared transaction paths; simultaneous g1-v and tx-plan-v1 refused. G1V still excludes WAL.

**TEST-DC702A958671CB70FB58-R224-01 (verifies REQ-DC702A958671CB70FB58-R224-01).** Actual scoped compilation plus exact graph/manifest edge selection, previous independently selected profile regressions and mixed selector refusals. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.

## Rev255 — selected private retirement build profile

**REQ-DC702A958671CB70FB58-R255-01.** Add default-off private-staging-retirement-fixture forwarding d1c-id1 and the existing Core dependency's same-name selected feature. No new dependency edge, provider selection, default activation, lockfile modification, normal write admission or production authority. Retain all prior feature exclusions.

## Rev258 — independent default-off settlement-only selected profile

**REQ-DC702A958671CB70FB58-R258-01.** New private-staging-settlement-fixture forwards existing private-staging-retirement-fixture plus the existing Core dependency's separate same-name selected feature. No new direct dependency, lockfile change or default activation. Ordinary d1c-id1, prior retirement and volatile/synthetic feature exclusions remain unchanged.

## Rev259 — separate selected private successor feature

**REQ-DC702A958671CB70FB58-R259-01.** New default-off private-staging-successor-fixture forwards existing private-staging-settlement-fixture plus existing Core dependency's separate same-name selector. No new direct dependency, lockfile change, default activation, ordinary serving or physical write qualification.

## Rev260 — separate selected private dispatch feature

**REQ-DC702A958671CB70FB58-R260-01.** New default-off private-staging-dispatch-fixture forwards existing private-staging-successor-fixture and existing Core dependency's separate same-name feature only. No new direct dependency, lockfile change, ordinary serving/default activation or general Model installation.

## R261 — selected owner recovery forwarding
**REQ-DC702A958671CB70FB58-R261-01.** Default-off private-staging-row-recovery-fixture forwards existing dispatch prerequisite and same-name features on existing Core, Catalog and Model normal dependency edges only. No new direct dependency, lock change, ordinary attempt, writer activation or receipt.

## R262 — whole-roster post-retirement disposition
**REQ-DC702A958671CB70FB58-R262-01.** Default-off private-staging-plan-disposition-fixture forwards existing row recovery and same-name existing Core selector only. No new dependency edge, lockfile change, ordinary serving default, new writer or next submission.

## R263 — fresh private next-owner intent
**REQ-DC702A958671CB70FB58-R263-01.** Default-off private-staging-next-owner-fixture forwards existing plan disposition and the same named selector on the existing Core edge only. No new package dependency, lockfile change, ordinary writer, provider activation, or subsequent append API.

## R264 — separate selected second private dispatch
**REQ-DC702A958671CB70FB58-R264-01.** Default-off private-staging-next-dispatch-fixture forwards only existing next-owner selection and same-name existing Core edge. No direct dependency, lock change, ordinary writer/receipt or production activation.
