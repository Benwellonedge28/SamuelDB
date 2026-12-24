---
document_id: "SDB-DOC-B316904F8E783A6E5A46"
title: "Build contract: crates/samueldb-composition/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-composition/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-composition/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-composition/Cargo.toml"
parent_contract: "docs/implementation/crates/composition.md"
parent_basis: "owner crate"
dependencies: ["core","config","registry","platform","storage-api","index-api","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B316904F8E783A6E5A46-074848E0F6","REQ-B316904F8E783A6E5A46-2649C12C29","REQ-B316904F8E783A6E5A46-39988937F7","REQ-B316904F8E783A6E5A46-BBFC16FDE3","REQ-B316904F8E783A6E5A46-8BDBFFB283","REQ-B316904F8E783A6E5A46-5831A23246","REQ-B316904F8E783A6E5A46-FA19F47C71","REQ-B316904F8E783A6E5A46-R153-01","REQ-B316904F8E783A6E5A46-R153-02","REQ-B316904F8E783A6E5A46-R160-01","REQ-B316904F8E783A6E5A46-R235-01"]
test_ids: ["TEST-B316904F8E783A6E5A46-9A8163E88B","TEST-B316904F8E783A6E5A46-R153-01","TEST-B316904F8E783A6E5A46-R153-02","TEST-B316904F8E783A6E5A46-R160-01","TEST-B316904F8E783A6E5A46-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "fde9f90900ff610a2f7d9f6bdc636def42ed79ffd61f5d17b884496d07dbc430"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4159a84d6f0f4fcaab3dab4e31babe3891da029ca74ecdee433e079b0494ef6f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-B316904F8E783A6E5A46-074848E0F6","REQ-B316904F8E783A6E5A46-2649C12C29"],"requirements":["REQ-B316904F8E783A6E5A46-39988937F7","REQ-B316904F8E783A6E5A46-BBFC16FDE3"],"dependency":["REQ-B316904F8E783A6E5A46-074848E0F6","REQ-B316904F8E783A6E5A46-2649C12C29"],"failure":["REQ-B316904F8E783A6E5A46-5831A23246","REQ-B316904F8E783A6E5A46-FA19F47C71"],"verification":["TEST-B316904F8E783A6E5A46-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-B316904F8E783A6E5A46-R153-01","test":"TEST-B316904F8E783A6E5A46-R153-01","status":"NotRun"},{"requirement":"REQ-B316904F8E783A6E5A46-R153-02","test":"TEST-B316904F8E783A6E5A46-R153-02","status":"NotRun"},{"requirement":"REQ-B316904F8E783A6E5A46-R160-01","test":"TEST-B316904F8E783A6E5A46-R160-01","status":"NotRun"},{"requirement":"REQ-B316904F8E783A6E5A46-R235-01","test":"TEST-B316904F8E783A6E5A46-R235-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-composition/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-composition`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/composition.md) governs implementation. The planned crate role is: Freeze matching config and registry epochs, bind qualified opaque provider handles and consume an assembly plan once.

Public boundary: ProfileRequest, BoundProviderSet, AssemblyPlan, ReadinessEvidence, AssembledEngine.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-composition`. Concrete provider factory injection is above this manifest; do not add an implementation dependency to obtain a handle.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-config`, `samueldb-registry`, `samueldb-platform`, `samueldb-storage-api`, `samueldb-index-api`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. Concrete provider factory injection is above this manifest; do not add an implementation dependency to obtain a handle.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed composition activation record + pinned workspace policy
   ↓
crates/samueldb-composition/Cargo.toml
   ↓
locked resolved package units + composition crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-composition`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-composition` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-COMPOSITION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-COMPOSITION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-COMPOSITION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Freeze matching config and registry epochs, bind qualified opaque provider handles and consume an assembly plan once. All runtime and Cargo execution remain NotRun.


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
| REQ-B316904F8E783A6E5A46-074848E0F6 | 1 | requirement_group |
| REQ-B316904F8E783A6E5A46-2649C12C29 | 7 | requirement_group |
| REQ-B316904F8E783A6E5A46-39988937F7 | 11 | requirement_group |
| REQ-B316904F8E783A6E5A46-BBFC16FDE3 | 17 | requirement_group |
| REQ-B316904F8E783A6E5A46-8BDBFFB283 | 37 | requirement_group |
| REQ-B316904F8E783A6E5A46-5831A23246 | 41 | requirement_group |
| REQ-B316904F8E783A6E5A46-FA19F47C71 | 45 | requirement_group |
| TEST-B316904F8E783A6E5A46-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/composition.md](../../docs/implementation/crates/composition.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `config`, `registry`, `platform`, `storage-api`, `index-api`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-composition/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-composition`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/composition.md) governs implementation. The planned crate role is: Freeze matching config and registry epochs, bind qualified opaque provider handles an […]; existing IDs REQ-B316904F8E783A6E5A46-074848E0F6, REQ-B316904F8E783A6E5A46-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-config`, `samueldb-registry`, `samueldb-platform`, `samueldb-storage-api`, `samueldb-index-api`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. Concrete provider factory injection is above this manifest; do not add an implementation dependency to obtain a handle.; existing IDs REQ-B316904F8E783A6E5A46-39988937F7, REQ-B316904F8E783A6E5A46-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-composition/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-composition`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/composition.md) governs implementation. The planned crate role is: Freeze matching config and registry epochs, bind qualified opaque provider handles an […]; existing IDs REQ-B316904F8E783A6E5A46-074848E0F6, REQ-B316904F8E783A6E5A46-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-composition` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-B316904F8E783A6E5A46-5831A23246, REQ-B316904F8E783A6E5A46-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-COMPOSITION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-COMPOSITION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-COMPOSITION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invali […]; existing IDs TEST-B316904F8E783A6E5A46-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B316904F8E783A6E5A46-39988937F7, REQ-B316904F8E783A6E5A46-BBFC16FDE3 and existing verification identifiers TEST-B316904F8E783A6E5A46-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact lock graph for this crate, not an active manifest.

Controlling and related design paths: [composition.md](../../docs/implementation/crates/composition.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-B316904F8E783A6E5A46-R153-01.** The package MUST refuse an unapproved direct edge to a concrete storage implementation even if reached via optional feature or development unit.

**TEST-B316904F8E783A6E5A46-R153-01 (NotRun; verifies REQ-B316904F8E783A6E5A46-R153-01).** NotRun: Propose concrete storage import under optional durable build kind; require no activation despite capability label.

**REQ-B316904F8E783A6E5A46-R153-02.** Composition build MUST keep injected engine-factory and abstract storage/index ports within its approved owner dependency ceiling.

**TEST-B316904F8E783A6E5A46-R153-02 (NotRun; verifies REQ-B316904F8E783A6E5A46-R153-02).** NotRun: Propose build-only concrete engine crate as code-generation dependency to resolve a missing adapter; deny activation and leave profile unsupported.

### Applicability and remaining decisions

Build/dependency evidence only; neither compilation nor a manifest design confers runtime admission.

**Open before D4:** Actual locked graph, external versions, MSRV and enabled target predicates remain to be independently qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

composition is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, registry, platform, storage-api, security, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Core receives the effect-free scoped assembly plan; registry owns coherent qualified role selection; platform provides scoped provider qualification metadata; storage-api supplies abstract physical interface; security supplies existing typed policy scope, resource/error provide grant and refusal. Config/index-api not selected; concrete implementation adapters are injected from host.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-B316904F8E783A6E5A46-R160-01.** MUST admit only the exact selected composition edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-B316904F8E783A6E5A46-R160-01 (NotRun; verifies REQ-B316904F8E783A6E5A46-R160-01).** Proposed NotRun: add composition→config under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 235 — Actual default-off composition crate manifest

**REQ-B316904F8E783A6E5A46-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select d1c-id1 (exact seven selected normal owner edges, no extra direct deps); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-B316904F8E783A6E5A46-R235-01 (NotRun; verifies REQ-B316904F8E783A6E5A46-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
