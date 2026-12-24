---
document_id: "SDB-DOC-131A74F939C4741E1C9A"
title: "Build contract: crates/samueldb-config/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-config/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-config/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-config/Cargo.toml"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: ["core","resource","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-131A74F939C4741E1C9A-074848E0F6","REQ-131A74F939C4741E1C9A-2649C12C29","REQ-131A74F939C4741E1C9A-39988937F7","REQ-131A74F939C4741E1C9A-BBFC16FDE3","REQ-131A74F939C4741E1C9A-8BDBFFB283","REQ-131A74F939C4741E1C9A-5831A23246","REQ-131A74F939C4741E1C9A-FA19F47C71","REQ-131A74F939C4741E1C9A-R153-01","REQ-131A74F939C4741E1C9A-R153-02","REQ-131A74F939C4741E1C9A-R194-01","REQ-131A74F939C4741E1C9A-R195-01","REQ-131A74F939C4741E1C9A-R235-01"]
test_ids: ["TEST-131A74F939C4741E1C9A-9A8163E88B","TEST-131A74F939C4741E1C9A-R153-01","TEST-131A74F939C4741E1C9A-R153-02","TEST-131A74F939C4741E1C9A-R194-01","TEST-131A74F939C4741E1C9A-R195-01","TEST-131A74F939C4741E1C9A-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "67be2197cb33fd44bf3db866a378c9f2cda5dacea132f3d99711d74200c09167"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e0134cabf5a7be48b13177255881bc5a7f8515a0d69c49eaa8d07fc55a48e3fc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-131A74F939C4741E1C9A-074848E0F6","REQ-131A74F939C4741E1C9A-2649C12C29"],"requirements":["REQ-131A74F939C4741E1C9A-39988937F7","REQ-131A74F939C4741E1C9A-BBFC16FDE3"],"dependency":["REQ-131A74F939C4741E1C9A-074848E0F6","REQ-131A74F939C4741E1C9A-2649C12C29"],"failure":["REQ-131A74F939C4741E1C9A-5831A23246","REQ-131A74F939C4741E1C9A-FA19F47C71"],"verification":["TEST-131A74F939C4741E1C9A-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-131A74F939C4741E1C9A-R153-01","test":"TEST-131A74F939C4741E1C9A-R153-01","status":"NotRun"},{"requirement":"REQ-131A74F939C4741E1C9A-R153-02","test":"TEST-131A74F939C4741E1C9A-R153-02","status":"NotRun"},{"requirement":"REQ-131A74F939C4741E1C9A-R194-01","test":"TEST-131A74F939C4741E1C9A-R194-01","status":"NotRun"},{"requirement":"REQ-131A74F939C4741E1C9A-R195-01","test":"TEST-131A74F939C4741E1C9A-R195-01","status":"NotRun"},{"requirement":"REQ-131A74F939C4741E1C9A-R235-01","test":"TEST-131A74F939C4741E1C9A-R235-01","status":"NotRun"}]
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-config/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-config`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/config.md) governs implementation. The planned crate role is: Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow not silently weaken.

Public boundary: EffectiveProfile,HostLimits,ConfigEpoch,Overrides.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-server` or transfer that owner’s authority into `samueldb-config`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-resource`, `samueldb-registry`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed config activation record + pinned workspace policy
   ↓
crates/samueldb-config/Cargo.toml
   ↓
locked resolved package units + config crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-config`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-config` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CONFIG-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CONFIG-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CONFIG-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow not silently weaken. All runtime and Cargo execution remain NotRun.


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
| REQ-131A74F939C4741E1C9A-074848E0F6 | 1 | requirement_group |
| REQ-131A74F939C4741E1C9A-2649C12C29 | 7 | requirement_group |
| REQ-131A74F939C4741E1C9A-39988937F7 | 11 | requirement_group |
| REQ-131A74F939C4741E1C9A-BBFC16FDE3 | 17 | requirement_group |
| REQ-131A74F939C4741E1C9A-8BDBFFB283 | 37 | requirement_group |
| REQ-131A74F939C4741E1C9A-5831A23246 | 41 | requirement_group |
| REQ-131A74F939C4741E1C9A-FA19F47C71 | 45 | requirement_group |
| TEST-131A74F939C4741E1C9A-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `resource`, `registry`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-config/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-config`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/config.md) governs implementation. The planned crate role is: Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow no […]; existing IDs REQ-131A74F939C4741E1C9A-074848E0F6, REQ-131A74F939C4741E1C9A-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-resource`, `samueldb-registry`, `samueldb-error`.; existing IDs REQ-131A74F939C4741E1C9A-39988937F7, REQ-131A74F939C4741E1C9A-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-config/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-config`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/config.md) governs implementation. The planned crate role is: Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow no […]; existing IDs REQ-131A74F939C4741E1C9A-074848E0F6, REQ-131A74F939C4741E1C9A-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-config` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-131A74F939C4741E1C9A-5831A23246, REQ-131A74F939C4741E1C9A-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-CONFIG-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CONFIG-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CONFIG-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently […]; existing IDs TEST-131A74F939C4741E1C9A-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-131A74F939C4741E1C9A-39988937F7, REQ-131A74F939C4741E1C9A-BBFC16FDE3 and existing verification identifiers TEST-131A74F939C4741E1C9A-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact lock graph for this crate, not an active manifest.

Controlling and related design paths: [config.md](../../docs/implementation/crates/config.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-131A74F939C4741E1C9A-R153-01.** The package MUST refuse an unapproved direct edge to samueldb-server even if reached via optional feature or development unit.

**TEST-131A74F939C4741E1C9A-R153-01 (NotRun; verifies REQ-131A74F939C4741E1C9A-R153-01).** NotRun: Declare server dependency only for configuration integration tests; graph validation refuses until an independently approved boundary exists.

**REQ-131A74F939C4741E1C9A-R153-02.** Configuration package MUST keep host environment acquisition as an admitted input, not enable a hidden concrete provider through a default feature.

**TEST-131A74F939C4741E1C9A-R153-02 (NotRun; verifies REQ-131A74F939C4741E1C9A-R153-02).** NotRun: Evaluate hypothetical default feature activating remote provider bootstrap on import; refuse package activation and require inert public config surface.

### Applicability and remaining decisions

Build/dependency evidence only; neither compilation nor a manifest design confers runtime admission.

**Open before D4:** Actual locked graph, external versions, MSRV and enabled target predicates remain to be independently qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

### Exact standalone CFG0-BUDGET-INSPECT build cell (candidate)

Proposed narrow selection, not actual TOML. Existing package samueldb-config chooses only library src/lib.rs and modules src/config.rs, src/defaults.rs, src/validation.rs, same-source private unit tests only. No loader.rs/reload.rs, binary, example, integration test source, benchmark, host adapter or new file. Proposed default-off feature cfg0-budget-inspect; no all-features or implicit feature union. Exact direct deps zero normal, dev, build; no proc macro, build script, codegen or external crate. Core/resource/registry/error allowed in other owner-reviewed scopes excluded here; local fixture refusal not replacement Error authority. Safe Rust core operations and same-source test harness only; no I/O/native bridge/unsafe. Native x86_64-unknown-linux-gnu host/target, edition2021 resolver2, proposed Rust/Cargo 1.97.1 as existing native pattern. Actual workspace, unit graph, source/manifest/lock/toolchain fingerprints, test harness and P-SAFE verified before accepting build/runtime evidence. Not inferred from another feature's build. Future activation record/actual manifests/CI unchanged and need separate action. No new package/edge or actual feature metadata.

Controlling design references: [config.md](../../docs/implementation/crates/config.md) · [367-r054-config-and-readiness-contract.md](../../docs/implementation/367-r054-config-and-readiness-contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [config.contract.md](src/config.contract.md) · [defaults.contract.md](src/defaults.contract.md) · [validation.contract.md](src/validation.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-131A74F939C4741E1C9A-R194-01.** Exact selected library cell MUST contain four roles and zero direct package edges, without loader/reload or broader feature union.

**TEST-131A74F939C4741E1C9A-R194-01 (NotRun; verifies REQ-131A74F939C4741E1C9A-R194-01).** CFG0-B01 (proposed): independently inspect selected normal and same-source test unit graph after implementation. Four source roles selected only; injected loader, dev/build dep or default feature union fails qualification; all-features build cannot substitute.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

Proposed isolated default-off cfg1-fixture-transition feature. Exact selected existing source roles: loader.rs, reload.rs, lib.rs, config.rs, defaults.rs, validation.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed. This selected feature includes the already approved cfg0-budget-inspect feature and its four exact roles, plus loader/reload only; original CFG0-alone graph and its scope remain unchanged.

Controlling design references: [config.md](../../docs/implementation/crates/config.md) · [01-profiles-and-defaults.md](../../docs/implementation/01-profiles-and-defaults.md) · [367-r054-config-and-readiness-contract.md](../../docs/implementation/367-r054-config-and-readiness-contract.md) · [loader.contract.md](src/loader.contract.md) · [reload.contract.md](src/reload.contract.md) · [lib.contract.md](src/lib.contract.md) · [config.contract.md](src/config.contract.md) · [defaults.contract.md](src/defaults.contract.md) · [validation.contract.md](src/validation.contract.md).

**REQ-131A74F939C4741E1C9A-R195-01.** Exact CFG1-FIXTURE-TRANSITION build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-131A74F939C4741E1C9A-R195-01 (NotRun; verifies REQ-131A74F939C4741E1C9A-R195-01).** CFG1-GRAPH: select CFG0 four roles + loader/reload only; injected filesystem/platform edge or other target fails qualification; prior cfg0-only still exactly four. NotRun.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.

## Revision 235 — Actual default-off config crate manifest

**REQ-131A74F939C4741E1C9A-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select cfg0-budget-inspect and cfg1-fixture-transition (the latter requires the former); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-131A74F939C4741E1C9A-R235-01 (NotRun; verifies REQ-131A74F939C4741E1C9A-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
