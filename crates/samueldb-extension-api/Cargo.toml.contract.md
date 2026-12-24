---
document_id: "SDB-DOC-AC9E32BBA38FA9330189"
title: "Build contract: crates/samueldb-extension-api/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-extension-api/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-extension-api/Cargo.toml"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: ["registry","types","core","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-AC9E32BBA38FA9330189-074848E0F6","REQ-AC9E32BBA38FA9330189-2649C12C29","REQ-AC9E32BBA38FA9330189-39988937F7","REQ-AC9E32BBA38FA9330189-BBFC16FDE3","REQ-AC9E32BBA38FA9330189-8BDBFFB283","REQ-AC9E32BBA38FA9330189-5831A23246","REQ-AC9E32BBA38FA9330189-FA19F47C71","REQ-AC9E32BBA38FA9330189-R153-01","REQ-AC9E32BBA38FA9330189-R153-02","REQ-AC9E32BBA38FA9330189-R195-01","REQ-AC9E32BBA38FA9330189-R196-01","REQ-AC9E32BBA38FA9330189-R196-02","REQ-AC9E32BBA38FA9330189-R235-01"]
test_ids: ["TEST-AC9E32BBA38FA9330189-9A8163E88B","TEST-AC9E32BBA38FA9330189-R153-01","TEST-AC9E32BBA38FA9330189-R153-02","TEST-AC9E32BBA38FA9330189-R195-01","TEST-AC9E32BBA38FA9330189-R196-01","TEST-AC9E32BBA38FA9330189-R196-02","TEST-AC9E32BBA38FA9330189-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "99a2bb2a7bb45bb986a154cf619afd223b7eed4da77f1bd4107e4b16f57fabe1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "79fca34add35f7fdc5fc682967a60110438bb362451f75559f4d73d7e0eb3e58"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-AC9E32BBA38FA9330189-074848E0F6","REQ-AC9E32BBA38FA9330189-2649C12C29"],"requirements":["REQ-AC9E32BBA38FA9330189-39988937F7","REQ-AC9E32BBA38FA9330189-BBFC16FDE3"],"dependency":["REQ-AC9E32BBA38FA9330189-074848E0F6","REQ-AC9E32BBA38FA9330189-2649C12C29"],"failure":["REQ-AC9E32BBA38FA9330189-5831A23246","REQ-AC9E32BBA38FA9330189-FA19F47C71"],"verification":["TEST-AC9E32BBA38FA9330189-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-AC9E32BBA38FA9330189-R153-01","test":"TEST-AC9E32BBA38FA9330189-R153-01","status":"NotRun"},{"requirement":"REQ-AC9E32BBA38FA9330189-R153-02","test":"TEST-AC9E32BBA38FA9330189-R153-02","status":"NotRun"},{"requirement":"REQ-AC9E32BBA38FA9330189-R195-01","test":"TEST-AC9E32BBA38FA9330189-R195-01","status":"NotRun"},{"requirement":"REQ-AC9E32BBA38FA9330189-R196-01","test":"TEST-AC9E32BBA38FA9330189-R196-01","status":"NotRun"},{"requirement":"REQ-AC9E32BBA38FA9330189-R196-02","test":"TEST-AC9E32BBA38FA9330189-R196-02","status":"NotRun"},{"requirement":"REQ-AC9E32BBA38FA9330189-R235-01","test":"TEST-AC9E32BBA38FA9330189-R235-01","status":"NotRun"}]
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-extension-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-extension-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/extension-api.md) governs implementation. The planned crate role is: Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped; no unrestricted effects in replay.

Public boundary: ExtensionManifest,HostCapability,PluginState,FuelBudget.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-extension-api`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-registry`, `samueldb-types`, `samueldb-core`, `samueldb-security`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed extension-api activation record + pinned workspace policy
   ↓
crates/samueldb-extension-api/Cargo.toml
   ↓
locked resolved package units + extension-api crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-extension-api`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-extension-api` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-EXTENSION-API-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-EXTENSION-API-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-EXTENSION-API-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped; no unrestricted effects in replay. All runtime and Cargo execution remain NotRun.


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
| Security | L13: literal candidate | Review context |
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
| REQ-AC9E32BBA38FA9330189-074848E0F6 | 1 | requirement_group |
| REQ-AC9E32BBA38FA9330189-2649C12C29 | 7 | requirement_group |
| REQ-AC9E32BBA38FA9330189-39988937F7 | 11 | requirement_group |
| REQ-AC9E32BBA38FA9330189-BBFC16FDE3 | 17 | requirement_group |
| REQ-AC9E32BBA38FA9330189-8BDBFFB283 | 37 | requirement_group |
| REQ-AC9E32BBA38FA9330189-5831A23246 | 41 | requirement_group |
| REQ-AC9E32BBA38FA9330189-FA19F47C71 | 45 | requirement_group |
| TEST-AC9E32BBA38FA9330189-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `registry`, `types`, `core`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-extension-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-extension-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/extension-api.md) governs implementation. The planned crate role is: Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped […]; existing IDs REQ-AC9E32BBA38FA9330189-074848E0F6, REQ-AC9E32BBA38FA9330189-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-registry`, `samueldb-types`, `samueldb-core`, `samueldb-security`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-AC9E32BBA38FA9330189-39988937F7, REQ-AC9E32BBA38FA9330189-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-extension-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-extension-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/extension-api.md) governs implementation. The planned crate role is: Approve and stage versioned provider/plugin capabilities. Host lifecycle scoped […]; existing IDs REQ-AC9E32BBA38FA9330189-074848E0F6, REQ-AC9E32BBA38FA9330189-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-extension-api` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-AC9E32BBA38FA9330189-5831A23246, REQ-AC9E32BBA38FA9330189-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-EXTENSION-API-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-EXTENSION-API-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-EXTENSION-API-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidat […]; existing IDs TEST-AC9E32BBA38FA9330189-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AC9E32BBA38FA9330189-39988937F7, REQ-AC9E32BBA38FA9330189-BBFC16FDE3 and existing verification identifiers TEST-AC9E32BBA38FA9330189-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed manifest activation and workspace policy constrain resolved extension-api units; no active runtime implied.

Controlling and related design paths: [lib.contract.md](src/lib.contract.md) · [extension-api.md](../../docs/implementation/crates/extension-api.md).

### Normative behaviour and paired acceptance

**REQ-AC9E32BBA38FA9330189-R153-01.** Manifest resolution MUST reject a direct edge outside the approved allowlist, including query.

**TEST-AC9E32BBA38FA9330189-R153-01 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R153-01).** NotRun: Propose a direct samueldb-query normal edge; audit resolved direct edges and assert failure before activating the package.

**REQ-AC9E32BBA38FA9330189-R153-02.** Feature activation MUST retain the reviewed kind, target and selected feature tuple for every direct edge.

**TEST-AC9E32BBA38FA9330189-R153-02 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R153-02).** NotRun: Move an allowed registry edge from reviewed normal to unreviewed build kind; assert candidate activation refuses despite unchanged package name.

### Applicability and remaining decisions

The dependency ceiling is not a requirement to import every allowed crate. The manifest neither grants plugin capability nor activates unqualified profiles.

**Open before D4:** Actual Cargo units, external dependency review and Safe Rust closure remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Proposed isolated default-off ext0-bool-desc feature. Exact selected existing source roles: manifest.rs, version.rs, compatibility.rs, capability.rs, pure_validation.rs, pure_eval.rs, portable_function.rs, extension.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [extension-api.md](../../docs/implementation/crates/extension-api.md) · [180-pure-extension-interpreter-profile.md](../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](src/manifest.contract.md) · [version.contract.md](src/version.contract.md) · [compatibility.contract.md](src/compatibility.contract.md) · [capability.contract.md](src/capability.contract.md) · [pure_validation.contract.md](src/pure_validation.contract.md) · [pure_eval.contract.md](src/pure_eval.contract.md) · [portable_function.contract.md](src/portable_function.contract.md) · [extension.contract.md](src/extension.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-AC9E32BBA38FA9330189-R195-01.** Exact EXT0-BOOL-DESC build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-AC9E32BBA38FA9330189-R195-01 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R195-01).** BOOL-DESC-GRAPH: exact nine roles; inject lifecycle or permission module or host/registry dependency and fail independent selected graph; no external interpreter. NotRun.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Separate explicit default-off ext1-metadata-plan design-only cell. Select exactly existing source positions lifecycle.rs, permission.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [extension-api.md](../../docs/implementation/crates/extension-api.md) · [lifecycle.contract.md](src/lifecycle.contract.md) · [permission.contract.md](src/permission.contract.md) · [lib.contract.md](src/lib.contract.md) · [182-pure-extension-registration-and-revocation.md](../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [180-pure-extension-interpreter-profile.md](../../docs/implementation/180-pure-extension-interpreter-profile.md).

**REQ-AC9E32BBA38FA9330189-R196-01.** EXT1-METADATA-PLAN build candidate MUST select only named existing positions and zero unreviewed package edges.

**TEST-AC9E32BBA38FA9330189-R196-01 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R196-01).** EXT1-GRAPH: exact lib/lifecycle/permission; injecting manifest host or registry/runtime edge fails this independent graph.

**Design handoff disposition:** EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. ext0-bool-desc: tests/compatibility/extension_versions.rs from crates/samueldb-extension-api/src/compatibility.rs; ext0-bool-desc: tests/integration/policy_extension_profiles.rs from crates/samueldb-extension-api/src/lib.rs; ext0-bool-desc: tests/integration/portable_functions.rs from crates/samueldb-extension-api/src/portable_function.rs; ext0-bool-desc: tests/security/defensive_assurance.rs from crates/samueldb-extension-api/src/manifest.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [extension-api.md](../../docs/implementation/crates/extension-api.md) · [compatibility.contract.md](src/compatibility.contract.md) · [lib.contract.md](src/lib.contract.md) · [portable_function.contract.md](src/portable_function.contract.md) · [manifest.contract.md](src/manifest.contract.md) · [extension_versions.contract.md](../../tests/compatibility/extension_versions.contract.md) · [policy_extension_profiles.contract.md](../../tests/integration/policy_extension_profiles.contract.md) · [portable_functions.contract.md](../../tests/integration/portable_functions.contract.md) · [defensive_assurance.contract.md](../../tests/security/defensive_assurance.contract.md).

**REQ-AC9E32BBA38FA9330189-R196-02.** crates/samueldb-extension-api/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-AC9E32BBA38FA9330189-R196-02 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R196-02).** NotRun: select crates/samueldb-extension-api's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/compatibility/extension_versions.rs, tests/integration/policy_extension_profiles.rs, tests/integration/portable_functions.rs, tests/security/defensive_assurance.rs appear only as child module(s) of crates/samueldb-extension-api/src/compatibility.rs, crates/samueldb-extension-api/src/lib.rs, crates/samueldb-extension-api/src/portable_function.rs, crates/samueldb-extension-api/src/manifest.rs. Add tests/compatibility/extension_versions.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Actual default-off extension-api crate manifest

**REQ-AC9E32BBA38FA9330189-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select ext0-bool-desc and ext1-metadata-plan (independent, combined refusal); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-AC9E32BBA38FA9330189-R235-01 (NotRun; verifies REQ-AC9E32BBA38FA9330189-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
