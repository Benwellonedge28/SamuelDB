---
document_id: "SDB-DOC-B85AD9EA503673CA220F"
title: "Build contract: crates/samueldb-resource/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-resource/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-resource/Cargo.toml"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: ["error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B85AD9EA503673CA220F-074848E0F6","REQ-B85AD9EA503673CA220F-2649C12C29","REQ-B85AD9EA503673CA220F-39988937F7","REQ-B85AD9EA503673CA220F-BBFC16FDE3","REQ-B85AD9EA503673CA220F-8BDBFFB283","REQ-B85AD9EA503673CA220F-5831A23246","REQ-B85AD9EA503673CA220F-FA19F47C71","REQ-B85AD9EA503673CA220F-R147-01","REQ-B85AD9EA503673CA220F-R147-02","REQ-B85AD9EA503673CA220F-R160-01","REQ-B85AD9EA503673CA220F-R180-01","REQ-B85AD9EA503673CA220F-R195-01","REQ-B85AD9EA503673CA220F-R223-01","REQ-B85AD9EA503673CA220F-R245-01"]
test_ids: ["TEST-B85AD9EA503673CA220F-9A8163E88B","TEST-B85AD9EA503673CA220F-R147-01","TEST-B85AD9EA503673CA220F-R147-02","TEST-B85AD9EA503673CA220F-R160-01","TEST-B85AD9EA503673CA220F-R180-01","TEST-B85AD9EA503673CA220F-R195-01","TEST-B85AD9EA503673CA220F-R223-01","TEST-B85AD9EA503673CA220F-R245-01"]
referenced_requirement_ids: []
prior_document_sha256: "f6b6b63a61a8bb28279065cd47dc5ffd34ee95ae2f0327f2a0867c7ccaacec95"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f1db76830ef1fdce22fb0e4b815fe715ec3ca1ff360f2e528a739790b711102f"
paired_requirement_tests: [{"requirement":"REQ-B85AD9EA503673CA220F-R147-01","test":"TEST-B85AD9EA503673CA220F-R147-01","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R147-02","test":"TEST-B85AD9EA503673CA220F-R147-02","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R160-01","test":"TEST-B85AD9EA503673CA220F-R160-01","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R180-01","test":"TEST-B85AD9EA503673CA220F-R180-01","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R195-01","test":"TEST-B85AD9EA503673CA220F-R195-01","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R223-01","test":"TEST-B85AD9EA503673CA220F-R223-01","status":"NotRun"},{"requirement":"REQ-B85AD9EA503673CA220F-R245-01","test":"TEST-B85AD9EA503673CA220F-R245-01","status":"Pass"}]
r195_review: {"disposition":"RES0-RANK scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-resource/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-resource`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/resource.md) governs implementation. The planned crate role is: Atomically reserve parent+child dimensions, charge usage and release on drop. Explicit exhausted/cancel failure; no implicit large allocation.

Public boundary: Grant,Reservation,Scope,WorkUnits.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-core` or transfer that owner’s authority into `samueldb-resource`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed resource activation record + pinned workspace policy
   ↓
crates/samueldb-resource/Cargo.toml
   ↓
locked resolved package units + resource crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-resource`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-resource` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-RESOURCE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-RESOURCE-02: inject a direct normal dependency on `samueldb-core`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-RESOURCE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Atomically reserve parent+child dimensions, charge usage and release on drop. Explicit exhausted/cancel failure; no implicit large allocation. All runtime and Cargo execution remain NotRun.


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
| Security | L5: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L3: literal candidate | Review context |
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
| REQ-B85AD9EA503673CA220F-074848E0F6 | 1 | requirement_group |
| REQ-B85AD9EA503673CA220F-2649C12C29 | 7 | requirement_group |
| REQ-B85AD9EA503673CA220F-39988937F7 | 11 | requirement_group |
| REQ-B85AD9EA503673CA220F-BBFC16FDE3 | 17 | requirement_group |
| REQ-B85AD9EA503673CA220F-8BDBFFB283 | 37 | requirement_group |
| REQ-B85AD9EA503673CA220F-5831A23246 | 41 | requirement_group |
| REQ-B85AD9EA503673CA220F-FA19F47C71 | 45 | requirement_group |
| TEST-B85AD9EA503673CA220F-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Planned Cargo target for samueldb-resource; direct internal dependency ceiling: error only. Activate only actual sources and the reviewed feature/target tuple.

Controlling sources: [G1-V resources/errors/CV1](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../docs/implementation/crates/resource.md).

### Normative behaviour and paired acceptance

**REQ-B85AD9EA503673CA220F-R147-01.** MUST admit only the declared package root and source companions, with direct internal edges limited to error only. The concrete normal/build/dev edge decisions, versions, feature selectors and target predicates are activation records, not automatically enabled by this ceiling.

**TEST-B85AD9EA503673CA220F-R147-01 (NotRun; verifies REQ-B85AD9EA503673CA220F-R147-01).** Inspect frozen resolved graph for this package in isolation. Inject direct core dependency under optional or build features; admission blocks. Exact source/lock/toolchain/profile must match build evidence.

**REQ-B85AD9EA503673CA220F-R147-02.** MUST require P-SAFE for every selected root and closure, including host/dev/generated units; lock or source drift invalidates only the affected tuple. Source absence blocks, not an empty member.

**TEST-B85AD9EA503673CA220F-R147-02 (NotRun; verifies REQ-B85AD9EA503673CA220F-R147-02).** Attempt verification with missing crate source, then changed lock/checksum and unreviewed generated host unit. Classify Blocked/Failed independently; no Pass or runtime capability asserted.

### Applicability, inherited policy and residual decisions

No database serialization or runtime state; Cargo TOML governs build selection, not data contracts. Root Cargo and lock govern reproducibility.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** No manifest/source exists in repository baseline; concrete version, edition, target and feature activation await build owner review.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [resource.md](../../docs/implementation/crates/resource.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

resource is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-B85AD9EA503673CA220F-R160-01.** MUST admit only the exact selected resource edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-B85AD9EA503673CA220F-R160-01 (NotRun; verifies REQ-B85AD9EA503673CA220F-R160-01).** Proposed NotRun: add resource→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 180 — Proposed native offline fixture build tuple

One proposed normal outgoing edge for U1-F Resource: Error, explicit u1-f and default-off; no other kinds, new allocator, logging, backpressure service or runtime orchestration. This proposed leaf role is subject to separate owner approval and actual exact unit inspection. It does not extend or activate Resource in default workspace.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../samueldb-error/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-B85AD9EA503673CA220F-R180-01.** The proposed U1-F Resource closure MUST not admit a normal or test edge beyond the explicit Error dependency.

**TEST-B85AD9EA503673CA220F-R180-01 (NotRun; verifies REQ-B85AD9EA503673CA220F-R180-01).** A convenience build or test asks for Core or a storage helper from Resource. Reject the cell rather than bypass the Resource authority or expand the closure.


## Revision 195 — Candidate design closure

Proposed isolated default-off res0-rank feature. Exact selected existing source roles: priority.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [resource.md](../../docs/implementation/crates/resource.md) · [01-profiles-and-defaults.md](../../docs/implementation/01-profiles-and-defaults.md) · [priority.contract.md](src/priority.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-B85AD9EA503673CA220F-R195-01.** Exact RES0-RANK build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-B85AD9EA503673CA220F-R195-01 (NotRun; verifies REQ-B85AD9EA503673CA220F-R195-01).** RANK-GRAPH: exact façade and priority role; injecting admission or reservation module or Error dep fails selected no-edge graph; base resource profile not changed. NotRun.

**Design handoff disposition:** RES0-RANK scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-B85AD9EA503673CA220F-R223-01.** Default-off d1c-id1 explicitly forwards sole existing Error edge at d1c-id1, selects only eight reviewed source roles; never activates g1-v or priority scheduler.

**TEST-B85AD9EA503673CA220F-R223-01 (verifies REQ-B85AD9EA503673CA220F-R223-01).** Compare exact direct normal closure and old independent feature selection. Runtime/host qualification and actual durable transaction acceptance remain NotRun.


## Revision 235 — Local workspace integration

The previously tested exact res0-rank owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides private immutable priority ranking only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-B85AD9EA503673CA220F-R245-01.** historical-diagnostic-drain-fixture optional selector implies existing D1C-ID1 only. No new graph edge, default selection or external dependency.
**TEST-B85AD9EA503673CA220F-R245-01 (Pass, local selected/default-off).** Selected Resource exact marker/charge tests, ordinary D1C and G1-V regression, strict Clippy, format; nonselected marker import refused.

## Rev258 — Private disposal selector

private-disposal-fixture opts into existing d1c-id1 Resource exact original disposal escrow, no dependency, default activation or publication edge. Core and Registry independently select/forward this feature only for the approved private settlement path.
