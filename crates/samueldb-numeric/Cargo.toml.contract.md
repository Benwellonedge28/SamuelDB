---
document_id: "SDB-DOC-8D3F267C5B7EDF0E9835"
title: "Build contract: crates/samueldb-numeric/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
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
requirement_ids: ["REQ-8D3F267C5B7EDF0E9835-074848E0F6","REQ-8D3F267C5B7EDF0E9835-2649C12C29","REQ-8D3F267C5B7EDF0E9835-39988937F7","REQ-8D3F267C5B7EDF0E9835-BBFC16FDE3","REQ-8D3F267C5B7EDF0E9835-8BDBFFB283","REQ-8D3F267C5B7EDF0E9835-5831A23246","REQ-8D3F267C5B7EDF0E9835-FA19F47C71","REQ-8D3F267C5B7EDF0E9835-R148-01","REQ-8D3F267C5B7EDF0E9835-R148-02","REQ-8D3F267C5B7EDF0E9835-R160-01","REQ-8D3F267C5B7EDF0E9835-R194-01","REQ-8D3F267C5B7EDF0E9835-R195-01","REQ-8D3F267C5B7EDF0E9835-R196-01","REQ-8D3F267C5B7EDF0E9835-R223-01","REQ-8D3F267C5B7EDF0E9835-R235-01"]
test_ids: ["TEST-8D3F267C5B7EDF0E9835-9A8163E88B","TEST-8D3F267C5B7EDF0E9835-R148-01","TEST-8D3F267C5B7EDF0E9835-R148-02","TEST-8D3F267C5B7EDF0E9835-R160-01","TEST-8D3F267C5B7EDF0E9835-R194-01","TEST-8D3F267C5B7EDF0E9835-R195-01","TEST-8D3F267C5B7EDF0E9835-R196-01","TEST-8D3F267C5B7EDF0E9835-R223-01","TEST-8D3F267C5B7EDF0E9835-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "d61b49c06373a04119f5cdca0ea180cdb30470a3740e2eb76469e65c39bf3b7d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7dc65ad16c65828e42e1fbb3104893fd82e0bbc0fa403cb53b0ce4672ee69db"
paired_requirement_tests: [{"requirement":"REQ-8D3F267C5B7EDF0E9835-R148-01","test":"TEST-8D3F267C5B7EDF0E9835-R148-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R148-02","test":"TEST-8D3F267C5B7EDF0E9835-R148-02","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R160-01","test":"TEST-8D3F267C5B7EDF0E9835-R160-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R194-01","test":"TEST-8D3F267C5B7EDF0E9835-R194-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R195-01","test":"TEST-8D3F267C5B7EDF0E9835-R195-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R196-01","test":"TEST-8D3F267C5B7EDF0E9835-R196-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R223-01","test":"TEST-8D3F267C5B7EDF0E9835-R223-01","status":"NotRun"},{"requirement":"REQ-8D3F267C5B7EDF0E9835-R235-01","test":"TEST-8D3F267C5B7EDF0E9835-R235-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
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


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

One new default-off selector per candidate is specified here as a proposed design change to the manifest contract only. No Cargo.toml, lock or Rust source creation, no toolchain install and no run. Candidate tests remain private unit fixtures selected within the same intended library target; no public CLI or example entry. Rejected graph mismatch is a documentary blocker, not permission to add an edge.

Controlling design references: [numeric.md](../../docs/implementation/crates/numeric.md) · [lib.contract.md](src/lib.contract.md) · [rounding.contract.md](src/rounding.contract.md) · [complex.contract.md](src/complex.contract.md) · [interval.contract.md](src/interval.contract.md) · [lib.contract.md](../samueldb-resource/src/lib.contract.md) · [lib.contract.md](../samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../samueldb-error/Cargo.toml.contract.md).

**REQ-8D3F267C5B7EDF0E9835-R194-01.** Selected build unit MUST contain baseline 13 plus only the selected leaf; actual selected graph requires native unit/provenance checks independently of design approval.

**TEST-8D3F267C5B7EDF0E9835-R194-01 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R194-01).** For RND-Q1 resolve exact desired leaf rounding; inclusion of interval.rs or an index edge fails. CRAT-LOCAL1 and IRAT-LOCAL1 similarly select one leaf. Reject a hidden default feature enabling any candidate in ordinary G1-V.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

Candidate selector matrix: numeric-bf-local1→bigfloat,rounding; numeric-dag-ad-local1→symbolic,expression; numeric-unit-meas-local1→units,measurement_context,interval. Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell. Private fixture and kernel exposure only; public G1-V surface unchanged. Source/manifest not created.

Manifest contract owner: match exact default-off selector, source-target and direct/transitive closure; no actual manifest, source, install or lock change. Actual compile feature closure remains NotRun.

Controlling design references: [numeric.md](../../docs/implementation/crates/numeric.md) · [bigfloat.contract.md](src/bigfloat.contract.md) · [symbolic.contract.md](src/symbolic.contract.md) · [expression.contract.md](src/expression.contract.md) · [units.contract.md](src/units.contract.md) · [measurement_context.contract.md](src/measurement_context.contract.md).

**REQ-8D3F267C5B7EDF0E9835-R195-01.** New selector MUST be separately admitted, only selected modules compiled, and default/public surface remains unchanged.

**TEST-8D3F267C5B7EDF0E9835-R195-01 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R195-01).** Review three exact proposed native selectors: numeric-bf-local1 adds only bigfloat+rounding; numeric-dag-ad-local1 only symbolic+expression; numeric-unit-meas-local1 only units+measurement_context+interval. Reject a Numeric→Types edge, unexpected complex leaf or joint selectors. Actual graph observation NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. numeric-unit-meas-local1: tests/integration/exact_intervals_and_units.rs from crates/samueldb-numeric/src/measurement_context.rs; numeric-unit-meas-local1: tests/integration/exact_units_and_comparison.rs from crates/samueldb-numeric/src/units.rs; numeric-crat-local1: tests/integration/numeric_extended_profiles.rs from crates/samueldb-numeric/src/complex.rs; numeric-dag-ad-local1: tests/integration/rounded_symbolic_and_ad.rs from crates/samueldb-numeric/src/expression.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [numeric.md](../../docs/implementation/crates/numeric.md) · [measurement_context.contract.md](src/measurement_context.contract.md) · [units.contract.md](src/units.contract.md) · [complex.contract.md](src/complex.contract.md) · [expression.contract.md](src/expression.contract.md) · [exact_intervals_and_units.contract.md](../../tests/integration/exact_intervals_and_units.contract.md) · [exact_units_and_comparison.contract.md](../../tests/integration/exact_units_and_comparison.contract.md) · [numeric_extended_profiles.contract.md](../../tests/integration/numeric_extended_profiles.contract.md) · [rounded_symbolic_and_ad.contract.md](../../tests/integration/rounded_symbolic_and_ad.contract.md).

**REQ-8D3F267C5B7EDF0E9835-R196-01.** crates/samueldb-numeric/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-8D3F267C5B7EDF0E9835-R196-01 (NotRun; verifies REQ-8D3F267C5B7EDF0E9835-R196-01).** NotRun: select crates/samueldb-numeric's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/exact_intervals_and_units.rs, tests/integration/exact_units_and_comparison.rs, tests/integration/numeric_extended_profiles.rs, tests/integration/rounded_symbolic_and_ad.rs appear only as child module(s) of crates/samueldb-numeric/src/measurement_context.rs, crates/samueldb-numeric/src/units.rs, crates/samueldb-numeric/src/complex.rs, crates/samueldb-numeric/src/expression.rs. Add tests/integration/exact_intervals_and_units.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-8D3F267C5B7EDF0E9835-R223-01.** Default-off d1c-id1 explicitly forwards only existing Error and Resource normal edges under their d1c-id1 features; same thirteen role source closure as G1V, no additional feature or dependency.

**TEST-8D3F267C5B7EDF0E9835-R223-01 (verifies REQ-8D3F267C5B7EDF0E9835-R223-01).** Compare actual exact selected graph and old G1V. Runtime/host qualification and actual durable transaction acceptance remain NotRun.


## R235 actual selected local owner integration

Activate only explicitly selected, default-off private Numeric candidate cells: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1, numeric-unit-meas-local1, numeric-dag-ad-local1 and numeric-bf-local1, each implying existing g1-v dependencies and rejecting all mixed optional cells and d1c-id1. No new direct dependency or target, no public rounded/complex/interval/symbolic/unit protocol or Value activation. Ordinary G1-V/D1C graphs remain 13 Numeric source roles. Approved shared interval/rounding leaves compile only under exact named candidate feature memberships; CRAT, DAG and UNIT test child additions are the existing approved registered paths, no independent Cargo target.

REQ-8D3F267C5B7EDF0E9835-R235-01 / TEST-8D3F267C5B7EDF0E9835-R235-01 — runtime observation remains separate from this contract.
