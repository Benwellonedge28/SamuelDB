---
document_id: "SDB-DOC-4DCD15462091E48B88BC"
title: "Build contract: crates/samueldb-model/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-model/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-model/Cargo.toml"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: ["types","schema","catalog","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29","REQ-4DCD15462091E48B88BC-39988937F7","REQ-4DCD15462091E48B88BC-BBFC16FDE3","REQ-4DCD15462091E48B88BC-8BDBFFB283","REQ-4DCD15462091E48B88BC-5831A23246","REQ-4DCD15462091E48B88BC-FA19F47C71","REQ-4DCD15462091E48B88BC-R153-01","REQ-4DCD15462091E48B88BC-R153-02","REQ-4DCD15462091E48B88BC-R160-01"]
test_ids: ["TEST-4DCD15462091E48B88BC-9A8163E88B","TEST-4DCD15462091E48B88BC-R153-01","TEST-4DCD15462091E48B88BC-R153-02","TEST-4DCD15462091E48B88BC-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "272498ec255ade0b557a1f5a09d81161306b0e5fcc7d81f28fa1018a55711bec"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f71ef887393728d039dbf8beead757e60c66deaabe6581af3ba9626fe4c7649a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29"],"requirements":["REQ-4DCD15462091E48B88BC-39988937F7","REQ-4DCD15462091E48B88BC-BBFC16FDE3"],"dependency":["REQ-4DCD15462091E48B88BC-074848E0F6","REQ-4DCD15462091E48B88BC-2649C12C29"],"failure":["REQ-4DCD15462091E48B88BC-5831A23246","REQ-4DCD15462091E48B88BC-FA19F47C71"],"verification":["TEST-4DCD15462091E48B88BC-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-4DCD15462091E48B88BC-R153-01","test":"TEST-4DCD15462091E48B88BC-R153-01","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R153-02","test":"TEST-4DCD15462091E48B88BC-R153-02","status":"NotRun"},{"requirement":"REQ-4DCD15462091E48B88BC-R160-01","test":"TEST-4DCD15462091E48B88BC-R160-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific constraints and unsupported cases.

Public boundary: ModelDescriptor,LogicalMutation,ModelOp,ModelPredicate.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-model`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-schema`, `samueldb-catalog`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed model activation record + pinned workspace policy
   ↓
crates/samueldb-model/Cargo.toml
   ↓
locked resolved package units + model crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-model`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-model` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-MODEL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MODEL-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MODEL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific constraints and unsupported cases. All runtime and Cargo execution remain NotRun.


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
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L3: literal candidate | Review context |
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
| REQ-4DCD15462091E48B88BC-074848E0F6 | 1 | requirement_group |
| REQ-4DCD15462091E48B88BC-2649C12C29 | 7 | requirement_group |
| REQ-4DCD15462091E48B88BC-39988937F7 | 11 | requirement_group |
| REQ-4DCD15462091E48B88BC-BBFC16FDE3 | 17 | requirement_group |
| REQ-4DCD15462091E48B88BC-8BDBFFB283 | 37 | requirement_group |
| REQ-4DCD15462091E48B88BC-5831A23246 | 41 | requirement_group |
| REQ-4DCD15462091E48B88BC-FA19F47C71 | 45 | requirement_group |
| TEST-4DCD15462091E48B88BC-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `types`, `schema`, `catalog`, `core`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific con […]; existing IDs REQ-4DCD15462091E48B88BC-074848E0F6, REQ-4DCD15462091E48B88BC-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-schema`, `samueldb-catalog`, `samueldb-core`, `samueldb-error`.; existing IDs REQ-4DCD15462091E48B88BC-39988937F7, REQ-4DCD15462091E48B88BC-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-model/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-model`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/model.md) governs implementation. The planned crate role is: Map representations to typed logical operations, not stores. Declare scope, lineage, model-specific con […]; existing IDs REQ-4DCD15462091E48B88BC-074848E0F6, REQ-4DCD15462091E48B88BC-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-model` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-4DCD15462091E48B88BC-5831A23246, REQ-4DCD15462091E48B88BC-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-MODEL-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-MODEL-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-MODEL-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independent […]; existing IDs TEST-4DCD15462091E48B88BC-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4DCD15462091E48B88BC-39988937F7, REQ-4DCD15462091E48B88BC-BBFC16FDE3 and existing verification identifiers TEST-4DCD15462091E48B88BC-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Model package declaration and reviewed selected build tuple → eligible resolved unit graph. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../docs/implementation/crates/model.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-4DCD15462091E48B88BC-R153-01.** MUST enforce types/schema/catalog/core/error direct-edge ceiling in normal/dev/build targets

**TEST-4DCD15462091E48B88BC-R153-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R153-01).** A dev harness imports samueldb-transaction directly despite allowed normal graph: reject selected target's activation. (NotRun).

**REQ-4DCD15462091E48B88BC-R153-02.** MUST verify safe Rust closure and not activate optional runtime by default feature

**TEST-4DCD15462091E48B88BC-R153-02 (NotRun; verifies REQ-4DCD15462091E48B88BC-R153-02).** Optional provider requires unqualified FFI build dependency; fail qualification rather than defaulting to another provider. (NotRun).

### Applicability and remaining decisions

Manifest planning only; source and lock evidence unavailable. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish model package declaration and reviewed selected build tuple under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: types, schema, catalog, core, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [model.md](../../docs/implementation/crates/model.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

model is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: types, schema, catalog, core, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-4DCD15462091E48B88BC-R160-01.** MUST admit only the exact selected model edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-4DCD15462091E48B88BC-R160-01 (NotRun; verifies REQ-4DCD15462091E48B88BC-R160-01).** Proposed NotRun: add model→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
