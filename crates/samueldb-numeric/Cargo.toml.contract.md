---
document_id: "SDB-DOC-8D3F267C5B7EDF0E9835"
title: "Build contract: crates/samueldb-numeric/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-numeric/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-numeric/Cargo.toml"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: ["resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-8D3F267C5B7EDF0E9835-074848E0F6","REQ-8D3F267C5B7EDF0E9835-2649C12C29","REQ-8D3F267C5B7EDF0E9835-39988937F7","REQ-8D3F267C5B7EDF0E9835-BBFC16FDE3","REQ-8D3F267C5B7EDF0E9835-8BDBFFB283","REQ-8D3F267C5B7EDF0E9835-5831A23246","REQ-8D3F267C5B7EDF0E9835-FA19F47C71","REQ-8D3F267C5B7EDF0E9835-R148-01","REQ-8D3F267C5B7EDF0E9835-R148-02","REQ-8D3F267C5B7EDF0E9835-R160-01"]
test_ids: ["TEST-8D3F267C5B7EDF0E9835-9A8163E88B","TEST-8D3F267C5B7EDF0E9835-R148-01","TEST-8D3F267C5B7EDF0E9835-R148-02","TEST-8D3F267C5B7EDF0E9835-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "d61b49c06373a04119f5cdca0ea180cdb30470a3740e2eb76469e65c39bf3b7d"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c6d365912d4229b377eb1d802820cbf8e4ccdbc91efb7bb11ca69353a60e5d18"
paired_requirement_tests: [{"requirement":"REQ-8D3F267C5B7EDF0E9835-R148-01","test":"TEST-8D3F267C5B7EDF0E9835-R148-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R148-02","test":"TEST-8D3F267C5B7EDF0E9835-R148-02","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R160-01","test":"TEST-8D3F267C5B7EDF0E9835-R160-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-numeric/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-numeric`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/numeric.md) governs implementation. The planned crate role is: Implement arithmetic, coercion, comparison and flags with checked limb work; return explicit domain/budget errors.

Public boundary: BigInt,BigDecimal,BigRational,NumericContext,Exactness.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-types` or transfer that owner’s authority into `samueldb-numeric`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed numeric activation record + pinned workspace policy
   ↓
crates/samueldb-numeric/Cargo.toml
   ↓
locked resolved package units + numeric crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-numeric`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-numeric` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-NUMERIC-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-NUMERIC-02: inject a direct normal dependency on `samueldb-types`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-NUMERIC-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Implement arithmetic, coercion, comparison and flags with checked limb work; return explicit domain/budget errors. All runtime and Cargo execution remain NotRun.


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
| REQ-8D3F267C5B7EDF0E9835-074848E0F6 | 1 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-2649C12C29 | 7 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-39988937F7 | 11 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-BBFC16FDE3 | 17 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-8BDBFFB283 | 37 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-5831A23246 | 41 | requirement_group |
| REQ-8D3F267C5B7EDF0E9835-FA19F47C71 | 45 | requirement_group |
| TEST-8D3F267C5B7EDF0E9835-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned manifest selects numeric library target, reviewed exact direct internal dependency ceiling resource/error and explicitly gated optional profiles; path unchanged.

Controlling and related design paths: [numeric.md](../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../docs/implementation/05-numeric-algorithms.md) · [lib.contract.md](src/lib.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-8D3F267C5B7EDF0E9835-R148-01.** MUST enable only approved internal edges and actual declared targets; resource/error ceiling is not an assertion of concrete versions or all features. Baseline cannot silently activate optional approximations or implementation-free targets.

**TEST-8D3F267C5B7EDF0E9835-R148-01 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R148-01).** NotRun: inspect exact isolated manifest/lock graph when source exists, then inject numeric→types via default/optional/build feature; admission rejects each unapproved edge and missing-target fixtures.

**REQ-8D3F267C5B7EDF0E9835-R148-02.** MUST prove Safe Rust closure including selected host/build/dev/generated units, with exact lock/target/profile evidence. Any unresolved selector or provenance blocks affected activation, not a guessed package or broad default feature.

**TEST-8D3F267C5B7EDF0E9835-R148-02 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R148-02).** NotRun: replace a dependency lock checksum and add unreviewed generated host target; independently block each tuple. No successful default/optional build claim based solely on documentation.

### Applicability and open decisions

Build metadata is not wire serialization or database operation/ownership; version and target activations remain governed by root Cargo/lock/build policy.

**Open before D4:** Actual manifest/source, feature names, dependency versions, license/provenance and target-specific Safe Rust build closure need implementation review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: resource, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [numeric.md](../../docs/implementation/crates/numeric.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

numeric is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-8D3F267C5B7EDF0E9835-R160-01.** MUST admit only the exact selected numeric edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-8D3F267C5B7EDF0E9835-R160-01 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R160-01).** Proposed NotRun: add numeric→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
