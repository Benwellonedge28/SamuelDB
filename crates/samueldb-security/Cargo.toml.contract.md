---
document_id: "SDB-DOC-1586EB97B389A8C2712D"
title: "Build contract: crates/samueldb-security/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 162
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-security/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-security/Cargo.toml"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: ["core","types","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29","REQ-1586EB97B389A8C2712D-39988937F7","REQ-1586EB97B389A8C2712D-BBFC16FDE3","REQ-1586EB97B389A8C2712D-8BDBFFB283","REQ-1586EB97B389A8C2712D-5831A23246","REQ-1586EB97B389A8C2712D-FA19F47C71","REQ-1586EB97B389A8C2712D-R153-01","REQ-1586EB97B389A8C2712D-R153-02","REQ-1586EB97B389A8C2712D-R160-01","REQ-1586EB97B389A8C2712D-R162-01"]
test_ids: ["TEST-1586EB97B389A8C2712D-9A8163E88B","TEST-1586EB97B389A8C2712D-R153-01","TEST-1586EB97B389A8C2712D-R153-02","TEST-1586EB97B389A8C2712D-R160-01","TEST-1586EB97B389A8C2712D-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "42b6416b6fec25d5aaa170fdd8511b4d38fa1353c55adcb9ccad6678da63879e"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "16d6681b7f52b419ef9d9a6c3ccd31d26f986ebdef2a5f6ba3bd68a808b67d63"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29"],"requirements":["REQ-1586EB97B389A8C2712D-39988937F7","REQ-1586EB97B389A8C2712D-BBFC16FDE3"],"dependency":["REQ-1586EB97B389A8C2712D-074848E0F6","REQ-1586EB97B389A8C2712D-2649C12C29"],"failure":["REQ-1586EB97B389A8C2712D-5831A23246","REQ-1586EB97B389A8C2712D-FA19F47C71"],"verification":["TEST-1586EB97B389A8C2712D-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-1586EB97B389A8C2712D-R153-01","test":"TEST-1586EB97B389A8C2712D-R153-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R153-02","test":"TEST-1586EB97B389A8C2712D-R153-02","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R160-01","test":"TEST-1586EB97B389A8C2712D-R160-01","status":"NotRun"},{"requirement":"REQ-1586EB97B389A8C2712D-R162-01","test":"TEST-1586EB97B389A8C2712D-R162-01","status":"NotRun"}]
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
