---
document_id: "SDB-DOC-C1462552FE6747C12311"
title: "Build contract: crates/samueldb-catalog/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 251
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-catalog/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-catalog/Cargo.toml"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: ["core","schema","types","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-C1462552FE6747C12311-074848E0F6","REQ-C1462552FE6747C12311-2649C12C29","REQ-C1462552FE6747C12311-39988937F7","REQ-C1462552FE6747C12311-BBFC16FDE3","REQ-C1462552FE6747C12311-8BDBFFB283","REQ-C1462552FE6747C12311-5831A23246","REQ-C1462552FE6747C12311-FA19F47C71","REQ-C1462552FE6747C12311-R149-01","REQ-C1462552FE6747C12311-R149-02","REQ-C1462552FE6747C12311-R160-01","REQ-C1462552FE6747C12311-R223-01","REQ-C1462552FE6747C12311-R251-01"]
test_ids: ["TEST-C1462552FE6747C12311-9A8163E88B","TEST-C1462552FE6747C12311-R149-01","TEST-C1462552FE6747C12311-R149-02","TEST-C1462552FE6747C12311-R160-01","TEST-C1462552FE6747C12311-R223-01","TEST-C1462552FE6747C12311-R251-01"]
referenced_requirement_ids: []
prior_document_sha256: "80644b8210857b85032768a97027e833ccad29cb88a3914f1cae35330036b7cb"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3c4ed110f22f523850d9d86ce628f6f5ba198915672634ceaac7db5f9be6f931"
paired_requirement_tests: [{"requirement":"REQ-C1462552FE6747C12311-R149-01","test":"TEST-C1462552FE6747C12311-R149-01","status":"NotRun"},{"requirement":"REQ-C1462552FE6747C12311-R149-02","test":"TEST-C1462552FE6747C12311-R149-02","status":"NotRun"},{"requirement":"REQ-C1462552FE6747C12311-R160-01","test":"TEST-C1462552FE6747C12311-R160-01","status":"NotRun"},{"requirement":"REQ-C1462552FE6747C12311-R223-01","test":"TEST-C1462552FE6747C12311-R223-01","status":"NotRun"},{"requirement":"REQ-C1462552FE6747C12311-R251-01","test":"TEST-C1462552FE6747C12311-R251-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-catalog/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-catalog`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/catalog.md) governs implementation. The planned crate role is: Accept version-bound proposals and apply only validated transaction decision under new epoch; own ID and name maps.

Public boundary: CatalogSnapshot,ObjectDescriptor,CatalogDelta,SchemaEpoch.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-catalog`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-schema`, `samueldb-types`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed catalog activation record + pinned workspace policy
   ↓
crates/samueldb-catalog/Cargo.toml
   ↓
locked resolved package units + catalog crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-catalog`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-catalog` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CATALOG-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CATALOG-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CATALOG-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Accept version-bound proposals and apply only validated transaction decision under new epoch; own ID and name maps. All runtime and Cargo execution remain NotRun.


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
| REQ-C1462552FE6747C12311-074848E0F6 | 1 | requirement_group |
| REQ-C1462552FE6747C12311-2649C12C29 | 7 | requirement_group |
| REQ-C1462552FE6747C12311-39988937F7 | 11 | requirement_group |
| REQ-C1462552FE6747C12311-BBFC16FDE3 | 17 | requirement_group |
| REQ-C1462552FE6747C12311-8BDBFFB283 | 37 | requirement_group |
| REQ-C1462552FE6747C12311-5831A23246 | 41 | requirement_group |
| REQ-C1462552FE6747C12311-FA19F47C71 | 45 | requirement_group |
| TEST-C1462552FE6747C12311-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned package declaration owns selected catalog library target, reviewed direct dependency/feature/kind/target tuples and locked build evidence. It is design-only, not an active Cargo manifest; crate owner cap remains core/schema/types/error and excludes transaction implementation.

Controlling and related design paths: [catalog.md](../../docs/implementation/crates/catalog.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-C1462552FE6747C12311-R149-01.** MUST constrain every activated direct internal edge to the existing owner ceiling core/schema/types/error and independently reviewed normal/dev/build kind, target predicate and feature. A successful candidate resolve does not activate catalog runtime capability; never import transaction, WAL, query or provider to close a reverse dependency.

**TEST-C1462552FE6747C12311-R149-01 (NotRun; verifies REQ-C1462552FE6747C12311-R149-01).** NotRun: after source exists inspect target-specific locked direct graph; minimal candidate subset admitted only with corresponding activation records. Inject samueldb-transaction direct optional edge then enable, or undeclared build/dev edge; verification blocks selected target before qualified compile even if another cell is valid.

**REQ-C1462552FE6747C12311-R149-02.** MUST keep exact planned root path and P-SAFE closure including host/generated/test units, match source and lock checksum/profile, and treat missing source or unresolved external versions/edition as Blocked not Pass. No empty workspace member, hidden code generator or all-features fallback.

**TEST-C1462552FE6747C12311-R149-02 (NotRun; verifies REQ-C1462552FE6747C12311-R149-02).** NotRun: run candidate verifier with same active direct edges but modified lock digest; affected cell invalidated, independent unchanged cell evidence remains separate. Missing src/lib.rs and unresolved build dependency each produce Blocked; no synthetic catalog readiness or default feature activation.

### Applicability and open decisions

Manifest defines future build selection only; no runtime admission, database format, persistence, authorization or provider policy. Qualified root contract inherits workspace and lock reviews.

**Open before D4:** Open: actual Cargo source/manifest, versions, edition/MSRV, activated target/feature tuples, resolved closure and executed build evidence.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, schema, types, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [catalog.md](../../docs/implementation/crates/catalog.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

catalog is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, schema, types, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-C1462552FE6747C12311-R160-01.** MUST admit only the exact selected catalog edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-C1462552FE6747C12311-R160-01 (NotRun; verifies REQ-C1462552FE6747C12311-R160-01).** Proposed NotRun: add catalog→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-C1462552FE6747C12311-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-C1462552FE6747C12311-R223-01 (verifies REQ-C1462552FE6747C12311-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.


## R251 Default-off new-store mapping evidence

**REQ-C1462552FE6747C12311-R251-01.** The separately scoped `new-store-mapping-fixture` forwards existing `d1c-id1` only. No new declared dependency, dev dependency, external package, default selection, root lock change, runtime mutation, target writer profile or source WAL replay. Resource admission for independent actual owner verification remains in the separate scratch host, never a new direct Catalog dependency.

**TEST-C1462552FE6747C12311-R251-01 (NotRun; verifies REQ-C1462552FE6747C12311-R251-01).** Selected build and compile-negative private constructor; independent external host uses exact Catalog selected source and actual Resource owner. Prior D1C and G1-V graph unchanged. Actual selected local source evidence recorded separately.

## R261 — selected recovered private Catalog owner
**REQ-C1462552FE6747C12311-R261-01.** Default-off private-staging-row-recovery-fixture forwards existing d1c-id1 and the same Core selector on the existing normal edge only. No new dependency, ordinary create, writer admission or serving activation.
