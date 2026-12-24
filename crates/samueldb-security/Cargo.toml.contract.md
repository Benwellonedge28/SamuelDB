---
document_id: "SDB-DOC-1586EB97B389A8C2712D"
title: "Build contract: crates/samueldb-security/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 243
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-security/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-security/Cargo.toml"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: ["core","types","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29","REQ-1586EB97B389A8C2712D-39988937F7","REQ-1586EB97B389A8C2712D-BBFC16FDE3","REQ-1586EB97B389A8C2712D-8BDBFFB283","REQ-1586EB97B389A8C2712D-5831A23246","REQ-1586EB97B389A8C2712D-FA19F47C71","REQ-1586EB97B389A8C2712D-R153-01","REQ-1586EB97B389A8C2712D-R153-02","REQ-1586EB97B389A8C2712D-R160-01","REQ-1586EB97B389A8C2712D-R162-01","REQ-1586EB97B389A8C2712D-R195-01","REQ-1586EB97B389A8C2712D-R196-01","REQ-1586EB97B389A8C2712D-R216-01","REQ-1586EB97B389A8C2712D-R223-01","REQ-1586EB97B389A8C2712D-R235-01","REQ-1586EB97B389A8C2712D-R241-01","REQ-1586EB97B389A8C2712D-R243-01"]
test_ids: ["TEST-1586EB97B389A8C2712D-9A8163E88B","TEST-1586EB97B389A8C2712D-R153-01","TEST-1586EB97B389A8C2712D-R153-02","TEST-1586EB97B389A8C2712D-R160-01","TEST-1586EB97B389A8C2712D-R162-01","TEST-1586EB97B389A8C2712D-R195-01","TEST-1586EB97B389A8C2712D-R196-01","TEST-1586EB97B389A8C2712D-R216-01","TEST-1586EB97B389A8C2712D-R223-01","TEST-1586EB97B389A8C2712D-R235-01","TEST-1586EB97B389A8C2712D-R241-01","TEST-1586EB97B389A8C2712D-R243-01"]
referenced_requirement_ids: []
prior_document_sha256: "42b6416b6fec25d5aaa170fdd8511b4d38fa1353c55adcb9ccad6678da63879e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "afaed1c941a67d08f93aeed06616dc473ced61e53f863e041f42d23e2dc1311c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29"],"requirements":["REQ-1586EB97B389A8C2712D-39988937F7","REQ-1586EB97B389A8C2712D-BBFC16FDE3"],"dependency":["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29"],"failure":["REQ-1586EB97B389A8C2712D-5831A23246","REQ-1586EB97B389A8C2712D-FA19F47C71"],"verification":["TEST-1586EB97B389A8C2712D-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-1586EB97B389A8C2712D-R153-01","test":"TEST-1586EB97B389A8C2712D-R153-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R153-02","test":"TEST-1586EB97B389A8C2712D-R153-02","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R160-01","test":"TEST-1586EB97B389A8C2712D-R160-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R162-01","test":"TEST-1586EB97B389A8C2712D-R162-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R195-01","test":"TEST-1586EB97B389A8C2712D-R195-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R196-01","test":"TEST-1586EB97B389A8C2712D-R196-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R216-01","test":"TEST-1586EB97B389A8C2712D-R216-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R223-01","test":"TEST-1586EB97B389A8C2712D-R223-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R235-01","test":"TEST-1586EB97B389A8C2712D-R235-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R241-01","test":"TEST-1586EB97B389A8C2712D-R241-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R243-01","test":"TEST-1586EB97B389A8C2712D-R243-01","status":"NotRun"}]
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-security/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-security`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/security.md) governs implementation. The planned crate role is: Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key ports. Never own catalog or commit.

Public boundary: PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-security`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-platform`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed security activation record + pinned workspace policy
   ↓
crates/samueldb-security/Cargo.toml
   ↓
locked resolved package units + security crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-security`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-security` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-SECURITY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SECURITY-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SECURITY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key ports. Never own catalog or commit. All runtime and Cargo execution remain NotRun.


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
| REQ-1586EB97B389A8C2712D-074848E0F6 | 1 | requirement_group |
| REQ-1586EB97B389A8C2712D-2649C12C29 | 7 | requirement_group |
| REQ-1586EB97B389A8C2712D-39988937F7 | 11 | requirement_group |
| REQ-1586EB97B389A8C2712D-BBFC16FDE3 | 17 | requirement_group |
| REQ-1586EB97B389A8C2712D-8BDBFFB283 | 37 | requirement_group |
| REQ-1586EB97B389A8C2712D-5831A23246 | 41 | requirement_group |
| REQ-1586EB97B389A8C2712D-FA19F47C71 | 45 | requirement_group |
| TEST-1586EB97B389A8C2712D-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `resource`, `platform`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-security/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-security`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/security.md) governs implementation. The planned crate role is: Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key […]; existing IDs REQ-1586EB97B389A8C2712D-074848E0F6, REQ-1586EB97B389A8C2712D-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-platform`, `samueldb-error`.; existing IDs REQ-1586EB97B389A8C2712D-39988937F7, REQ-1586EB97B389A8C2712D-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-security/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-security`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/security.md) governs implementation. The planned crate role is: Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key […]; existing IDs REQ-1586EB97B389A8C2712D-074848E0F6, REQ-1586EB97B389A8C2712D-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-security` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-1586EB97B389A8C2712D-5831A23246, REQ-1586EB97B389A8C2712D-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-SECURITY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SECURITY-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SECURITY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an in […]; existing IDs TEST-1586EB97B389A8C2712D-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1586EB97B389A8C2712D-39988937F7, REQ-1586EB97B389A8C2712D-BBFC16FDE3 and existing verification identifiers TEST-1586EB97B389A8C2712D-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed security manifest candidate determines package identity, exact target root and declared direct dependency graph; no active session implied.

Controlling and related design paths: [lib.contract.md](src/lib.contract.md) · [security.md](../../docs/implementation/crates/security.md).

### Normative behaviour and paired acceptance

**REQ-1586EB97B389A8C2712D-R153-01.** Manifest MUST reject unapproved direct transaction edge rather than assume commit ownership.

**TEST-1586EB97B389A8C2712D-R153-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R153-01).** NotRun: Propose security direct transaction build dependency; assert activation refuses before any target resolution qualification.

**REQ-1586EB97B389A8C2712D-R153-02.** Selected normal/dev/build units MUST remain within reviewed target/feature scope and Safe Rust closure.

**TEST-1586EB97B389A8C2712D-R153-02 (NotRun; verifies REQ-1586EB97B389A8C2712D-R153-02).** NotRun: Resolve an approved platform package through an unreviewed target-specific feature; assert no activation despite matching package identity.

### Applicability and remaining decisions

Security owns policy and security ports, not commit/catalog. Manifest is only design evidence.

**Open before D4:** Actual Cargo build and exact feature/MSRV review remain open.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, types, resource, platform, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [security.md](../../docs/implementation/crates/security.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

security is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, types, resource, platform, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-1586EB97B389A8C2712D-R160-01.** MUST admit only the exact selected security edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-1586EB97B389A8C2712D-R160-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R160-01).** Proposed NotRun: add security→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges core, types, resource, platform, error. Zero selected dev/build, per-edge features follow root matrix. Keep selected five mode3 synthetic modules only; additional source archive read and isolated destination inspection require current exact custody through existing scoped permission, no generic hosted/protected authority. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-1586EB97B389A8C2712D-R162-01.** MUST constrain security archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-1586EB97B389A8C2712D-R162-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R162-01).** Proposed NotRun: Copy an inert authorized source descriptor into a differently scoped destination record; deny without conveying authority. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

Proposed isolated default-off sec0-fact-projection feature. Exact selected existing source roles: policy_expression.rs, classification.rs, masking.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [security.md](../../docs/implementation/crates/security.md) · [172-auth1-permission-and-policy-decision.md](../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [09-security-and-crypto-profile.md](../../docs/implementation/09-security-and-crypto-profile.md) · [policy_expression.contract.md](src/policy_expression.contract.md) · [classification.contract.md](src/classification.contract.md) · [masking.contract.md](src/masking.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-1586EB97B389A8C2712D-R195-01.** Exact SEC0-FACT-PROJECTION build candidate MUST select its listed source positions and declared graph independently, not implicitly import existing default or runtime roles.

**TEST-1586EB97B389A8C2712D-R195-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R195-01).** FACT-PROJECTION-GRAPH: exact façade and three leaves; injected actual policy/principal/provider/crypto module or dependency invalidates scope; no G1-V/AUTH1 graph union. NotRun.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Separate explicit default-off sec1-local-custody design-only cell. Select exactly existing source positions policy_admin.rs, policy_fence.rs, privacy.rs, share_grant.rs, retention.rs, audit.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

KEY0-METADATA is independently selected default-off key0-metadata; exact lib.rs, key_management.rs, key_registry.rs only, zero package edges, no encryption or security SEC1 selected role union. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1; actual source/graph/Safe Rust/toolchain/manifest/lock and tests NotRun.

Controlling design references: [security.md](../../docs/implementation/crates/security.md) · [policy_admin.contract.md](src/policy_admin.contract.md) · [policy_fence.contract.md](src/policy_fence.contract.md) · [privacy.contract.md](src/privacy.contract.md) · [share_grant.contract.md](src/share_grant.contract.md) · [retention.contract.md](src/retention.contract.md) · [audit.contract.md](src/audit.contract.md) · [lib.contract.md](src/lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../docs/implementation/286-p048-signed-audit-records.md) · [key_management.contract.md](src/key_management.contract.md) · [key_registry.contract.md](src/key_registry.contract.md) · [169-p1r1-key-registry-and-rotation.md](../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../docs/implementation/354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-1586EB97B389A8C2712D-R196-01.** SEC1-LOCAL-CUSTODY build candidate MUST select only named existing positions and zero unreviewed package edges. Distinct KEY0 must select three exact source roles independently, and never enable encryption or provider.

**TEST-1586EB97B389A8C2712D-R196-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R196-01).** SEC1-GRAPH: exactly lib plus admin/fence/privacy/share/retention/audit source roles; no encryption/key provider or Security other profile union. KEY0-GRAPH: local key metadata cells do not select SEC1 audit/privacy/fence or actual encryption; any provider/crypto unit or dependency fails qualification.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 216 — Exact default-off static owner feature forwarding

**REQ-1586EB97B389A8C2712D-R216-01.** The explicitly selected `q0-read-extension` Security feature MUST include existing G1-V and forward `samueldb-core/q0-read-extension` on the existing direct Core edge only. No new package, normal/dev/build edge, optional module, external dependency, cryptography, FFI, build script or proc macro. Baseline feature default remains empty and G1-V-only does not select this extension. The selected static owner embedding is still independently qualified and no arbitrary runtime plugin activation follows from a Cargo feature.

**TEST-1586EB97B389A8C2712D-R216-01.** Verify exact default-off, G1-V-only and selected Q0 build/strict Clippy, compare graph edge identity and selected features, and compile the supported scoped tests. Actual broad production and hosted CI qualification remain NotRun.

This refinement applies only to the approved explicitly selected static synthetic Q0 owner. Existing G1-V semantics, document identities and unqualified profiles remain unchanged.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-1586EB97B389A8C2712D-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-1586EB97B389A8C2712D-R223-01 (verifies REQ-1586EB97B389A8C2712D-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.

## Revision 235 — Actual independent sterile Security selectors

**REQ-1586EB97B389A8C2712D-R235-01.** Integrate previously implemented approved SEC0/SEC1/KEY0 cells with three explicit default-off feature names and zero additional selected package edges. Existing G1V and D1C feature definitions unchanged; no encryption selection.

**TEST-1586EB97B389A8C2712D-R235-01 (NotRun; verifies REQ-1586EB97B389A8C2712D-R235-01).** Selected new and existing cells locked offline, strict Clippy; mixed sterile/active or multiple sterile cells refused.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.


## Revision 241 — Local historical point policy verification selector

**REQ-1586EB97B389A8C2712D-R241-01.** Default-off historical-point-policy-fixture implies existing d1c-id1 owner edges; verification-only unit module is compiled exclusively by cfg(test). No new dependency edge, profile, provider registration or authority. Existing sterile selectors remain incompatible with the D1C selection.

**TEST-1586EB97B389A8C2712D-R241-01 (NotRun documentary obligation; verifies REQ-1586EB97B389A8C2712D-R241-01).** Build default-off, D1C, new fixture and Clippy. Refuse mixed sterile and fixture; external consumer cannot import candidate permit.

Earlier contract body preserved. Actual local verification evidence is tracked separately; no production qualification.


## Revision 243 — Linked diagnostic feature selection

**REQ-1586EB97B389A8C2712D-R243-01.** Existing default-off historical-point-policy-fixture forwards samueldb-core/d1c-historical-release-fixture along the existing Security-to-Core normal dependency; no new package edge, dependency, ordinary runtime profile or encryption. Builds isolated from G1V and sterile metadata selectors.

**TEST-1586EB97B389A8C2712D-R243-01 (NotRun documentary obligation; verifies REQ-1586EB97B389A8C2712D-R243-01).** Selected Security test/Clippy plus ordinary D1C/off and incompatible selectors; external actual Core counted diagnostic host.

Older contract body preserved. Local scoped actual verification evidence is separate; no production qualification.

## Rev258 selected private settlement authority

The explicit default-off `private-staging-settlement-fixture` forwards existing `d1c-id1` and the existing direct Core edge's `private-staging-settlement-fixture` only; no new dependency, version or default. It exposes the exact selected current private target policy prerequisite and does not activate any ordinary or production authority. Verify independent selected graph and unchanged preexisting ordinary graphs.

## Rev259 selected successor Security prerequisite

The default-off `private-staging-successor-fixture` forwards only the existing selected private settlement prerequisite and Core's new exact successor-only feature on an existing edge. No dependency/default/ordinary authority expansion; prior selected graphs unchanged. Verify separate profile and mixed selected local owner fixture.

## Rev260 private dispatch Security selector

The default-off `private-staging-dispatch-fixture` forwards only the existing selected successor feature and Core's new exact private dispatch feature on an existing approved edge. No dependency/default/ordinary action expansion; previous 196 selected graphs unchanged. Verify separate selected profile and actual composed owner controls, not admission to production.

## Rev261 selected private post-row recovery authorization

The default-off `private-staging-row-recovery-fixture` selector enables only the existing dispatch fixture and forwards the exact corresponding Core feature on the existing edge. No previous selector, default, dependency, ordinary runtime right, production recovery, public receipt, or new writer is introduced.

## Rev262 selected whole-plan classification authorization

The default-off `private-staging-plan-disposition-fixture` forwards only the corresponding existing Core selector and retains the row-recovery fixture. No existing feature, default, dependency, ordinary action or publication authority changes.

## Rev263 selected fresh next private owner qualification

The default-off `private-staging-next-owner-fixture` enables the existing plan-disposition selector and forwards only the corresponding Core selector on the existing dependency. No previous selected feature, default, ordinary action, provider, writer or dependency changes.

## Rev264 selected second private dispatch

The default-off `private-staging-next-dispatch-fixture` enables only the existing next-owner selector and forwards the corresponding Core selector on the existing edge. No previous selected feature, default, ordinary action, dependency or production provider changes.
