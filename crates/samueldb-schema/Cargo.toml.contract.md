---
document_id: "SDB-DOC-DC7CFC26633DC8BAC086"
title: "Build contract: crates/samueldb-schema/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-schema/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-schema/Cargo.toml"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: ["types","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-DC7CFC26633DC8BAC086-074848E0F6","REQ-DC7CFC26633DC8BAC086-2649C12C29","REQ-DC7CFC26633DC8BAC086-39988937F7","REQ-DC7CFC26633DC8BAC086-BBFC16FDE3","REQ-DC7CFC26633DC8BAC086-8BDBFFB283","REQ-DC7CFC26633DC8BAC086-5831A23246","REQ-DC7CFC26633DC8BAC086-FA19F47C71","REQ-DC7CFC26633DC8BAC086-R149-01","REQ-DC7CFC26633DC8BAC086-R149-02","REQ-DC7CFC26633DC8BAC086-R160-01","REQ-DC7CFC26633DC8BAC086-R196-01","REQ-DC7CFC26633DC8BAC086-R223-01"]
test_ids: ["TEST-DC7CFC26633DC8BAC086-9A8163E88B","TEST-DC7CFC26633DC8BAC086-R149-01","TEST-DC7CFC26633DC8BAC086-R149-02","TEST-DC7CFC26633DC8BAC086-R160-01","TEST-DC7CFC26633DC8BAC086-R196-01","TEST-DC7CFC26633DC8BAC086-R223-01"]
referenced_requirement_ids: []
prior_document_sha256: "8df05a3307b6fe6a78c9cdb6fd286dd382117d91f11a963d13b9d3d89110a718"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3e5a7dad1002532a015b782fa6da04329ca38fe25d3fd3d4ff602a212d68be6"
paired_requirement_tests: [{"requirement":"REQ-DC7CFC26633DC8BAC086-R149-01","test":"TEST-DC7CFC26633DC8BAC086-R149-01","status":"NotRun"},{"requirement":"REQ-DC7CFC26633DC8BAC086-R149-02","test":"TEST-DC7CFC26633DC8BAC086-R149-02","status":"NotRun"},{"requirement":"REQ-DC7CFC26633DC8BAC086-R160-01","test":"TEST-DC7CFC26633DC8BAC086-R160-01","status":"NotRun"},{"requirement":"REQ-DC7CFC26633DC8BAC086-R196-01","test":"TEST-DC7CFC26633DC8BAC086-R196-01","status":"NotRun"},{"requirement":"REQ-DC7CFC26633DC8BAC086-R223-01","test":"TEST-DC7CFC26633DC8BAC086-R223-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-schema/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-schema`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/schema.md) governs implementation. The planned crate role is: Validate typed field and constraint definitions and evaluate compatibility; no authority to publish catalog.

Public boundary: SchemaVersion,FieldDescriptor,Constraint,CompatibilityDelta.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-catalog` or transfer that owner’s authority into `samueldb-schema`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed schema activation record + pinned workspace policy
   ↓
crates/samueldb-schema/Cargo.toml
   ↓
locked resolved package units + schema crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-schema`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-schema` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-SCHEMA-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SCHEMA-02: inject a direct normal dependency on `samueldb-catalog`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SCHEMA-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Validate typed field and constraint definitions and evaluate compatibility; no authority to publish catalog. All runtime and Cargo execution remain NotRun.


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
| Behaviour | L3: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DC7CFC26633DC8BAC086-074848E0F6 | 1 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-2649C12C29 | 7 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-39988937F7 | 11 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-BBFC16FDE3 | 17 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-8BDBFFB283 | 37 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-5831A23246 | 41 | requirement_group |
| REQ-DC7CFC26633DC8BAC086-FA19F47C71 | 45 | requirement_group |
| TEST-DC7CFC26633DC8BAC086-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Future declaration of exact samueldb-schema package and reviewed feature/target closure. Candidate internal direct dependency ceiling: samueldb-types, samueldb-core, samueldb-error. Each normal/dev/build edge, feature, target, version and source must be explicitly qualified; no activated manifest in this design.

Controlling and related design paths: [schema.md](../../docs/implementation/crates/schema.md) · [lib.contract.md](src/lib.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-DC7CFC26633DC8BAC086-R149-01.** MUST keep the direct dependency closure within the owner ceiling and record exact kind/feature/target predicates, selected roots and locked provenance. No direct catalog, transaction, encoding, resource implementation, migration executor or storage package import to resolve another owner’s role; do not create empty members or broaden default feature union as workaround.

**TEST-DC7CFC26633DC8BAC086-R149-01 (NotRun; verifies REQ-DC7CFC26633DC8BAC086-R149-01).** NotRun: selected minimal actual G1-V schema build rejects an injected optional catalog edge or dev/build migration runner edge even if source compiles; approved types/core/error edge candidates still require activation record. Missing source root or undeclared feature leaves blocked, not passing.

**REQ-DC7CFC26633DC8BAC086-R149-02.** MUST require P-SAFE and reproducible lock/toolchain/profile evidence for host/build/dev and target units; no hidden native linkage, unchecked generation or enabling wider optional schema capabilities merely to compile. Rejected or interrupted build cannot be cited as runtime schema readiness.

**TEST-DC7CFC26633DC8BAC086-R149-02 (NotRun; verifies REQ-DC7CFC26633DC8BAC086-R149-02).** NotRun: prepare exact minimal target with approved edge record and lock, then mutate lock checksum or add unreviewed generated host unit. Compare deterministic blocked/failure evidence and selected graph; unrelated qualified build results stay distinct. No tests of schema semantics inferred from compilation alone.

### Applicability and open decisions

Cargo only declares build inputs; does not execute schema logic, assign descriptor formats, define migration policy or grant transaction authority. No exact external version/edition asserted yet.

**Open before D4:** Actual manifest/source, versions, toolchain, activated edge kinds and target qualifiers pending owner approval; compile and resolved closure remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: types, core, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [schema.md](../../docs/implementation/crates/schema.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

schema is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: types, core, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-DC7CFC26633DC8BAC086-R160-01.** MUST admit only the exact selected schema edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-DC7CFC26633DC8BAC086-R160-01 (NotRun; verifies REQ-DC7CFC26633DC8BAC086-R160-01).** Proposed NotRun: add schema→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Exact proposed schema-draft1 native selector graph only. SCHEMA-DRAFT1 default-off proposed selector schema-draft1, existing schema g1-v baseline eight roles compatibility,constraint,field,lib,schema,schema_id,schema_version,validation plus exactly evolution,migration. Schema→Types,Core,Error, all existing g1-v defaults off; inherited base55 exact roles and Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. 65 exact source roles; native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external edge or Catalog import. Private draft operations only, no DDL/cutover/backend. Input immutable admitted old/new relation descriptor, expected catalog epoch, independent complete fixture dependency/consumer list with per-consumer versioned requirements. FieldIDs owner-supplied exact identities, no allocation or by-name equality. Scope/profile/stop/grant before inspection, original resource through Core narrow reexport; copies checked measured and charged, complete result once, partial failure cleanup before refund. Validate full field list duplicate IDs/names and exact current typed descriptor. Local class supports same relation, unchanged primary key/constraint/comparator, identical existing field type/nullability/default. New field only nullable/no default, old relational rows use explicit read-Null, not document Missing. Same-ID rename needs matching name-bound consumer alias to same ID and type, stable-ID consumers preserve ordered declared projection. Exact existing normalized names pinned; no new normalization. Closed dependency roster required; unknown not no dependencies. Complete draft stores old/new identity and epoch, field IDs/ordinals, required consumers, no-change alternative, proof obligations. Aggregate strongest class Identity/MetadataRename/RelationalNullableReadDefault/RequiresSeparateTransition. No effect authorization, implicit cast, actual backfill or new rule registry.

Controlling design references: [schema.md](../../docs/implementation/crates/schema.md) · [evolution.contract.md](src/evolution.contract.md) · [migration.contract.md](src/migration.contract.md).

**REQ-DC7CFC26633DC8BAC086-R196-01.** Schema manifest MUST choose exact ten source roles and existing three direct normal edges only.

**TEST-DC7CFC26633DC8BAC086-R196-01 (NotRun; verifies REQ-DC7CFC26633DC8BAC086-R196-01).** SGM01 schema8+evolution,migration, inherited55; reject direct Catalog/Resource or default activation. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-DC7CFC26633DC8BAC086-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-DC7CFC26633DC8BAC086-R223-01 (verifies REQ-DC7CFC26633DC8BAC086-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.


## Revision 235 — Local workspace integration

The previously tested exact schema-draft1 owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides private schema draft and recipe only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.
