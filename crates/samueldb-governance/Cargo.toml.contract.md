---
document_id: "SDB-DOC-7FCFBA72BDD201B74A6B"
title: "Build contract: crates/samueldb-governance/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-governance/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-governance/Cargo.toml"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: ["core","types","security","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29","REQ-7FCFBA72BDD201B74A6B-39988937F7","REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3","REQ-7FCFBA72BDD201B74A6B-8BDBFFB283","REQ-7FCFBA72BDD201B74A6B-5831A23246","REQ-7FCFBA72BDD201B74A6B-FA19F47C71","REQ-7FCFBA72BDD201B74A6B-R153-01","REQ-7FCFBA72BDD201B74A6B-R153-02","REQ-7FCFBA72BDD201B74A6B-R195-01","REQ-7FCFBA72BDD201B74A6B-R196-01","REQ-7FCFBA72BDD201B74A6B-R196-02","REQ-7FCFBA72BDD201B74A6B-R235-01"]
test_ids: ["TEST-7FCFBA72BDD201B74A6B-9A8163E88B","TEST-7FCFBA72BDD201B74A6B-R153-01","TEST-7FCFBA72BDD201B74A6B-R153-02","TEST-7FCFBA72BDD201B74A6B-R195-01","TEST-7FCFBA72BDD201B74A6B-R196-01","TEST-7FCFBA72BDD201B74A6B-R196-02","TEST-7FCFBA72BDD201B74A6B-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "77a94ddad3a4a0ee1e94c1b49864081bde48bafc2c324e8981bb83b2b64b614b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5d5e50b3ded190f1aa18d06e70cd7b9c3f31be6275a988033221d0100a40d8e1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29"],"requirements":["REQ-7FCFBA72BDD201B74A6B-39988937F7","REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3"],"dependency":["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29"],"failure":["REQ-7FCFBA72BDD201B74A6B-5831A23246","REQ-7FCFBA72BDD201B74A6B-FA19F47C71"],"verification":["TEST-7FCFBA72BDD201B74A6B-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-7FCFBA72BDD201B74A6B-R153-01","test":"TEST-7FCFBA72BDD201B74A6B-R153-01","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R153-02","test":"TEST-7FCFBA72BDD201B74A6B-R153-02","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R195-01","test":"TEST-7FCFBA72BDD201B74A6B-R195-01","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R196-01","test":"TEST-7FCFBA72BDD201B74A6B-R196-01","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R196-02","test":"TEST-7FCFBA72BDD201B74A6B-R196-02","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R235-01","test":"TEST-7FCFBA72BDD201B74A6B-R235-01","status":"NotRun"}]
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to security and write effects to tx.

Public boundary: Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-governance`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-security`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed governance activation record + pinned workspace policy
   ↓
crates/samueldb-governance/Cargo.toml
   ↓
locked resolved package units + governance crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-governance`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-governance` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-GOVERNANCE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-GOVERNANCE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-GOVERNANCE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to security and write effects to tx. All runtime and Cargo execution remain NotRun.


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
| Security | L3: literal candidate | Review context |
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
| REQ-7FCFBA72BDD201B74A6B-074848E0F6 | 1 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-2649C12C29 | 7 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-39988937F7 | 11 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 | 17 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-8BDBFFB283 | 37 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-5831A23246 | 41 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-FA19F47C71 | 45 | requirement_group |
| TEST-7FCFBA72BDD201B74A6B-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `security`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to se […]; existing IDs REQ-7FCFBA72BDD201B74A6B-074848E0F6, REQ-7FCFBA72BDD201B74A6B-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-security`, `samueldb-error`.; existing IDs REQ-7FCFBA72BDD201B74A6B-39988937F7, REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to se […]; existing IDs REQ-7FCFBA72BDD201B74A6B-074848E0F6, REQ-7FCFBA72BDD201B74A6B-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-governance` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-7FCFBA72BDD201B74A6B-5831A23246, REQ-7FCFBA72BDD201B74A6B-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-GOVERNANCE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-GOVERNANCE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-GOVERNANCE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating […]; existing IDs TEST-7FCFBA72BDD201B74A6B-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7FCFBA72BDD201B74A6B-39988937F7, REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 and existing verification identifiers TEST-7FCFBA72BDD201B74A6B-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed candidate manifest describes governance units and direct dependency ceiling; no state mutation authority.

Controlling and related design paths: [lib.contract.md](src/lib.contract.md) · [governance.md](../../docs/implementation/crates/governance.md).

### Normative behaviour and paired acceptance

**REQ-7FCFBA72BDD201B74A6B-R153-01.** Direct manifest edges MUST NOT include transaction as workaround for physical retention execution.

**TEST-7FCFBA72BDD201B74A6B-R153-01 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R153-01).** NotRun: Add samueldb-transaction direct dev dependency to governance manifest; activation review rejects unapproved edge before builds.

**REQ-7FCFBA72BDD201B74A6B-R153-02.** Governance selected units MUST have exact reviewed edge kind/target/feature and Safe Rust closure.

**TEST-7FCFBA72BDD201B74A6B-R153-02 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R153-02).** NotRun: Select approved security edge via unreviewed optional target selector; assert activation gate fails and records missing qualification.

### Applicability and remaining decisions

Governance does not own transaction effects or grant enforcement.

**Open before D4:** No active Cargo manifest or dependency qualification established.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

Proposed isolated default-off gov0-evidence feature. Exact selected existing source roles: classification.rs, evidence_scope.rs, lineage.rs, provenance.rs, quality.rs, residency.rs, retention.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [governance.md](../../docs/implementation/crates/governance.md) · [15-adaptive-governance-and-integrity.md](../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](src/classification.contract.md) · [evidence_scope.contract.md](src/evidence_scope.contract.md) · [lineage.contract.md](src/lineage.contract.md) · [provenance.contract.md](src/provenance.contract.md) · [quality.contract.md](src/quality.contract.md) · [residency.contract.md](src/residency.contract.md) · [retention.contract.md](src/retention.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-7FCFBA72BDD201B74A6B-R195-01.** Exact GOV0-EVIDENCE build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-7FCFBA72BDD201B74A6B-R195-01 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R195-01).** EVIDENCE-GRAPH: exact eight roles; adding private_releases or Security/transaction dependencies invalidates isolated reducer cell; no privacy output or publication. NotRun.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Separate explicit default-off gov1-release-resolve design-only cell. Select exactly existing source positions private_releases.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [governance.md](../../docs/implementation/crates/governance.md) · [private_releases.contract.md](src/private_releases.contract.md) · [lib.contract.md](src/lib.contract.md) · [34-privacy-preserving-aggregates.md](../../docs/implementation/34-privacy-preserving-aggregates.md) · [15-adaptive-governance-and-integrity.md](../../docs/implementation/15-adaptive-governance-and-integrity.md).

**REQ-7FCFBA72BDD201B74A6B-R196-01.** GOV1-RELEASE-RESOLVE build candidate MUST select only named existing positions and zero unreviewed package edges.

**TEST-7FCFBA72BDD201B74A6B-R196-01 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R196-01).** GOV1-GRAPH: exact lib+private_releases; inject privacy math/sampler, Security runtime or transaction dependencies and fail; no actual DP0 output.

**Design handoff disposition:** GOV1-RELEASE-RESOLVE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. gov0-evidence: tests/integration/governance_authority.rs from crates/samueldb-governance/src/lib.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [governance.md](../../docs/implementation/crates/governance.md) · [lib.contract.md](src/lib.contract.md) · [governance_authority.contract.md](../../tests/integration/governance_authority.contract.md).

**REQ-7FCFBA72BDD201B74A6B-R196-02.** crates/samueldb-governance/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-7FCFBA72BDD201B74A6B-R196-02 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R196-02).** NotRun: select crates/samueldb-governance's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/governance_authority.rs appear only as child module(s) of crates/samueldb-governance/src/lib.rs. Add tests/integration/governance_authority.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Actual default-off governance crate manifest

**REQ-7FCFBA72BDD201B74A6B-R235-01.** Integrate the exact prior selected source and approved feature/edge graph into the repository manifest, default features empty, no implicit all-features union or new activation. Select gov0-evidence and gov1-release-resolve (independent, combined refusal); preserve root governance, exact edition/toolchain, no extra dev/build dependency or automatic target.

**TEST-7FCFBA72BDD201B74A6B-R235-01 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R235-01).** Build/test selected actual crate from workspace with locked offline graph and strict Clippy; default-off remains inactive, no production release.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
