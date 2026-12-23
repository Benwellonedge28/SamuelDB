---
document_id: "SDB-DOC-90C6ED2E25505BBA6619"
title: "Build contract: crates/samueldb-mvcc/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-mvcc/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-mvcc/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-mvcc/Cargo.toml"
parent_contract: "docs/implementation/crates/mvcc.md"
parent_basis: "owner crate"
dependencies: ["core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-90C6ED2E25505BBA6619-074848E0F6","REQ-90C6ED2E25505BBA6619-2649C12C29","REQ-90C6ED2E25505BBA6619-39988937F7","REQ-90C6ED2E25505BBA6619-BBFC16FDE3","REQ-90C6ED2E25505BBA6619-8BDBFFB283","REQ-90C6ED2E25505BBA6619-5831A23246","REQ-90C6ED2E25505BBA6619-FA19F47C71","REQ-90C6ED2E25505BBA6619-R150-01","REQ-90C6ED2E25505BBA6619-R150-02","REQ-90C6ED2E25505BBA6619-R160-01","REQ-90C6ED2E25505BBA6619-R196-01","REQ-90C6ED2E25505BBA6619-R197-01","REQ-90C6ED2E25505BBA6619-R222-01","REQ-90C6ED2E25505BBA6619-R223-01","REQ-90C6ED2E25505BBA6619-R237-01"]
test_ids: ["TEST-90C6ED2E25505BBA6619-9A8163E88B","TEST-90C6ED2E25505BBA6619-R150-01","TEST-90C6ED2E25505BBA6619-R150-02","TEST-90C6ED2E25505BBA6619-R160-01","TEST-90C6ED2E25505BBA6619-R196-01","TEST-90C6ED2E25505BBA6619-R197-01","TEST-90C6ED2E25505BBA6619-R222-01","TEST-90C6ED2E25505BBA6619-R223-01","TEST-90C6ED2E25505BBA6619-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "6a88aeb05a88f05ba2aedf48d5f1b66638e510d16926be31c0f52aaf2ab78977"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5c1b1dffaa5b08e57057ec536f8f2de6422823b7f60dbc9ea23e8b64067bda88"
paired_requirement_tests: [{"requirement":"REQ-90C6ED2E25505BBA6619-R150-01","test":"TEST-90C6ED2E25505BBA6619-R150-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R150-02","test":"TEST-90C6ED2E25505BBA6619-R150-02","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R160-01","test":"TEST-90C6ED2E25505BBA6619-R160-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R196-01","test":"TEST-90C6ED2E25505BBA6619-R196-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R197-01","test":"TEST-90C6ED2E25505BBA6619-R197-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R222-01","test":"TEST-90C6ED2E25505BBA6619-R222-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R223-01","test":"TEST-90C6ED2E25505BBA6619-R223-01","status":"NotRun"},{"requirement":"REQ-90C6ED2E25505BBA6619-R237-01","test":"TEST-90C6ED2E25505BBA6619-R237-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-mvcc/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-mvcc`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/mvcc.md) governs implementation. The planned crate role is: Select visible versions, track point/range dependencies and pins, reclaim only eligible versions.

Public boundary: Version,Snapshot,ReadDependency,RetentionFloor.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-mvcc`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed mvcc activation record + pinned workspace policy
   ↓
crates/samueldb-mvcc/Cargo.toml
   ↓
locked resolved package units + mvcc crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-mvcc`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-mvcc` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-MVCC-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MVCC-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MVCC-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Select visible versions, track point/range dependencies and pins, reclaim only eligible versions. All runtime and Cargo execution remain NotRun.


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
| Concurrency | L5: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L5: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-90C6ED2E25505BBA6619-074848E0F6 | 1 | requirement_group |
| REQ-90C6ED2E25505BBA6619-2649C12C29 | 7 | requirement_group |
| REQ-90C6ED2E25505BBA6619-39988937F7 | 11 | requirement_group |
| REQ-90C6ED2E25505BBA6619-BBFC16FDE3 | 17 | requirement_group |
| REQ-90C6ED2E25505BBA6619-8BDBFFB283 | 37 | requirement_group |
| REQ-90C6ED2E25505BBA6619-5831A23246 | 41 | requirement_group |
| REQ-90C6ED2E25505BBA6619-FA19F47C71 | 45 | requirement_group |
| TEST-90C6ED2E25505BBA6619-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned MVCC crate target and direct-edge activation contract. Existing candidate direct ceiling core/types/resource/error only; each active edge requires reviewed kind, target predicate and feature record. No active Cargo file added.

Controlling and related design paths: [mvcc.md](../../docs/implementation/crates/mvcc.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-90C6ED2E25505BBA6619-R150-01.** MUST admit only explicitly selected source/target/toolchain/profile tuples with matching owner-local contracts; normal, dev, build and generated closure must satisfy P-SAFE and frozen lock provenance. Do not introduce direct transaction, storage, query, encoding or provider dependencies or enable optional MVCC extensions transitively to resolve a consumer.

**TEST-90C6ED2E25505BBA6619-R150-01 (NotRun; verifies REQ-90C6ED2E25505BBA6619-R150-01).** NotRun: resolve reviewed minimal MVCC target and inspect graph; inject transaction build/dev edge or concrete storage optional feature, and compare declared versus compiled closure. Both unauthorized edge and unreviewed host unit block selected target; no blanket all-features or fallback.

**REQ-90C6ED2E25505BBA6619-R150-02.** MUST separate package graph evidence from actual semantics and runtime readiness. Candidate ceiling is not an assertion that every edge already exists; absent required source/manifest or lock mismatch blocks build, and passing one build cannot activate history/branch/OCC or certify another target.

**TEST-90C6ED2E25505BBA6619-R150-02 (NotRun; verifies REQ-90C6ED2E25505BBA6619-R150-02).** NotRun: present missing src/lib.rs alongside contract, expect Blocked/NotRun. After real source exists, alter lock/source feature tuple and confirm old verification scope no longer qualifies changed target; independently unchanged tuple remains distinct. Then verify runtime scope separately, never infer durability from successful compilation.

### Applicability and open decisions

No durable state, runtime qualification, identity registration, serialization or external version approval from TOML. Root activation/lock/BUILD govern evidence.

**Open before D4:** Concrete features, edition, versions, target selectors and reviewed resolved graph require activation record; actual Cargo compile remains NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, types, resource, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mvcc.md](../../docs/implementation/crates/mvcc.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

mvcc is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, types, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-90C6ED2E25505BBA6619-R160-01.** MUST admit only the exact selected mvcc edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-90C6ED2E25505BBA6619-R160-01 (NotRun; verifies REQ-90C6ED2E25505BBA6619-R160-01).** Proposed NotRun: add mvcc→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

### Proposed isolated mvcc-plan-v1
Select only existing lib.rs, branch_base.rs, vacuum.rs rooted at lib.rs; explicit default-off mvcc-plan-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Only pure checked scope/template version metadata using Resource/Error, preserve existing D1C/G1-V roles and exact graphs.

Controlling design references: [mvcc.md](../../docs/implementation/crates/mvcc.md) · [lib.contract.md](src/lib.contract.md) · [branch_base.contract.md](src/branch_base.contract.md) · [vacuum.contract.md](src/vacuum.contract.md).

**REQ-90C6ED2E25505BBA6619-R196-01.** mvcc-plan-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-90C6ED2E25505BBA6619-R196-01 (NotRun; verifies REQ-90C6ED2E25505BBA6619-R196-01).** mvcc-plan-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure branch-base and retention plan approval pending; actual branch isolated authority, native conditional removal, physical erasure and distributed/tenant handling remain separate..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Separate predicate-fence0-reference selector on samueldb-mvcc default off; exactly lib.rs and conflict.rs, normal direct Resource/g1-v and Error/g1-v only (defaults off), Resource→Error/Error→none; no Core/Types, actual MVCC provider or normal g1-v feature union. Test target serializable_predicate_fences at ../../tests/fault/serializable_predicate_fences.rs from crates/samueldb-mvcc with required selector; no new files, dev/build/external dependency or extra target. Exact 18 selected source paths 2 MVCC+15 inherited+1 test, x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [mvcc.md](../../docs/implementation/crates/mvcc.md) · [serializable_predicate_fences.contract.md](../../tests/fault/serializable_predicate_fences.contract.md) · [205-p021-serializable-predicate-conflicts.md](../../docs/implementation/205-p021-serializable-predicate-conflicts.md) · [lib.contract.md](src/lib.contract.md) · [conflict.contract.md](src/conflict.contract.md).

**REQ-90C6ED2E25505BBA6619-R197-01.** Manifest MUST select only two MVCC fixture roles plus exact inherited Resource/Error, existing fault test path and no actual concurrent/transaction activation.

**TEST-90C6ED2E25505BBA6619-R197-01 (NotRun; verifies REQ-90C6ED2E25505BBA6619-R197-01).** PFV-05 compare exact source graph and reject real storage/transaction/Core/Types or default feature union. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent P021 exact fixture conflict evaluator/verification selector. Actual LOCAL-OCC1 multiwriter reservation, retained real journal, serialized decision, WAL/recovery and typed comparator activation remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — MVCC-PLAN-V1 scoped local implementation

**REQ-90C6ED2E25505BBA6619-R222-01.** Separate default-off mvcc-plan-v1 selects exactly lib.rs, branch_base.rs and vacuum.rs, forwarding only existing Resource/g1-v and Error/g1-v optional edges. Existing G1-V selection unchanged. This is not a native branch or maintenance capability.

**TEST-90C6ED2E25505BBA6619-R222-01 (verifies REQ-90C6ED2E25505BBA6619-R222-01).** Verify exact isolated selected graph and default-off source; separately run the seven legacy G1-V tests with strict Clippy. Local selected-source evidence lives in the separate revision register; D0 metadata retains runtime NotRun, and production activation remains excluded.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-90C6ED2E25505BBA6619-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-90C6ED2E25505BBA6619-R223-01 (verifies REQ-90C6ED2E25505BBA6619-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.


## Revision 237 — Selected owner-scoped implementation

Added independent default-off predicate-fence0-reference with optional Resource/g1-v and Error/g1-v direct dependencies only, exact existing serializable_predicate_fences target. No Core, Types, storage or real writer graph. Mixed G1-V/D1C/plan selectors compile-refuse.

**REQ-90C6ED2E25505BBA6619-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-90C6ED2E25505BBA6619-R237-01 (NotRun contract register; verifies REQ-90C6ED2E25505BBA6619-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.
