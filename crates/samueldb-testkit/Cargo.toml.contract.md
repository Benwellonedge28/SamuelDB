---
document_id: "SDB-DOC-574281A18BC743CD3710"
title: "Build contract: crates/samueldb-testkit/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-testkit/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-testkit/Cargo.toml"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: ["core","platform","resource","storage-memory","types","numeric","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-574281A18BC743CD3710-074848E0F6","REQ-574281A18BC743CD3710-2649C12C29","REQ-574281A18BC743CD3710-39988937F7","REQ-574281A18BC743CD3710-BBFC16FDE3","REQ-574281A18BC743CD3710-8BDBFFB283","REQ-574281A18BC743CD3710-5831A23246","REQ-574281A18BC743CD3710-FA19F47C71","REQ-574281A18BC743CD3710-R154-01","REQ-574281A18BC743CD3710-R154-02","REQ-574281A18BC743CD3710-R160-01","REQ-574281A18BC743CD3710-R162-01","REQ-574281A18BC743CD3710-R238-01"]
test_ids: ["TEST-574281A18BC743CD3710-9A8163E88B","TEST-574281A18BC743CD3710-R154-01","TEST-574281A18BC743CD3710-R154-02","TEST-574281A18BC743CD3710-R160-01","TEST-574281A18BC743CD3710-R162-01","TEST-574281A18BC743CD3710-R238-01"]
referenced_requirement_ids: []
prior_document_sha256: "6872a4ca7d55f57e620bea154e61f9ba97bbcf2588eed5b295ed573cbe50cef4"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3787746c9190e8e1e8e610040aca31f76b8428d01c47bc042d2f8d37c0cbe48"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-574281A18BC743CD3710-074848E0F6","REQ-574281A18BC743CD3710-2649C12C29"],"requirements":["REQ-574281A18BC743CD3710-39988937F7","REQ-574281A18BC743CD3710-BBFC16FDE3"],"dependency":["REQ-574281A18BC743CD3710-074848E0F6","REQ-574281A18BC743CD3710-2649C12C29"],"failure":["REQ-574281A18BC743CD3710-5831A23246","REQ-574281A18BC743CD3710-FA19F47C71"],"verification":["TEST-574281A18BC743CD3710-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-574281A18BC743CD3710-R154-01","test":"TEST-574281A18BC743CD3710-R154-01","status":"NotRun"},{"requirement":"REQ-574281A18BC743CD3710-R154-02","test":"TEST-574281A18BC743CD3710-R154-02","status":"NotRun"},{"requirement":"REQ-574281A18BC743CD3710-R160-01","test":"TEST-574281A18BC743CD3710-R160-01","status":"NotRun"},{"requirement":"REQ-574281A18BC743CD3710-R162-01","test":"TEST-574281A18BC743CD3710-R162-01","status":"NotRun"},{"requirement":"REQ-574281A18BC743CD3710-R238-01","test":"TEST-574281A18BC743CD3710-R238-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-testkit/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-testkit`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/testkit.md) governs implementation. The planned crate role is: Inject deterministic clocks, scheduler, faults and independent oracle. Test-only dependency in production shapes.

Public boundary: Seed,Schedule,Oracle,FaultPoint,FixtureReport.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-server` or transfer that owner’s authority into `samueldb-testkit`. The crate is a test/qualification dependency only; no packaged production runtime may reach it.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-platform`, `samueldb-resource`, `samueldb-storage-memory`, `samueldb-types`, `samueldb-numeric`, `samueldb-error`. The crate is a test/qualification dependency only; no packaged production runtime may reach it.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed testkit activation record + pinned workspace policy
   ↓
crates/samueldb-testkit/Cargo.toml
   ↓
locked resolved package units + testkit crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-testkit`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-testkit` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-TESTKIT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-TESTKIT-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-TESTKIT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Inject deterministic clocks, scheduler, faults and independent oracle. Test-only dependency in production shapes. All runtime and Cargo execution remain NotRun.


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
| REQ-574281A18BC743CD3710-074848E0F6 | 1 | requirement_group |
| REQ-574281A18BC743CD3710-2649C12C29 | 7 | requirement_group |
| REQ-574281A18BC743CD3710-39988937F7 | 11 | requirement_group |
| REQ-574281A18BC743CD3710-BBFC16FDE3 | 17 | requirement_group |
| REQ-574281A18BC743CD3710-8BDBFFB283 | 37 | requirement_group |
| REQ-574281A18BC743CD3710-5831A23246 | 41 | requirement_group |
| REQ-574281A18BC743CD3710-FA19F47C71 | 45 | requirement_group |
| TEST-574281A18BC743CD3710-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `platform`, `resource`, `storage-memory`, `types`, `numeric`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-testkit/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-testkit`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/testkit.md) governs implementation. The planned crate role is: Inject deterministic clocks, scheduler, faults and independent oracle. Test-only dependency in pr […]; existing IDs REQ-574281A18BC743CD3710-074848E0F6, REQ-574281A18BC743CD3710-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-platform`, `samueldb-resource`, `samueldb-storage-memory`, `samueldb-types`, `samueldb-numeric`, `samueldb-error`. The crate is a test/qualification dependency only; no packaged production runtime may reach it.; existing IDs REQ-574281A18BC743CD3710-39988937F7, REQ-574281A18BC743CD3710-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-testkit/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-testkit`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/testkit.md) governs implementation. The planned crate role is: Inject deterministic clocks, scheduler, faults and independent oracle. Test-only dependency in pr […]; existing IDs REQ-574281A18BC743CD3710-074848E0F6, REQ-574281A18BC743CD3710-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-testkit` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-574281A18BC743CD3710-5831A23246, REQ-574281A18BC743CD3710-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-TESTKIT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-TESTKIT-02: inject a direct normal dependency on `samueldb-server`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-TESTKIT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independen […]; existing IDs TEST-574281A18BC743CD3710-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-574281A18BC743CD3710-39988937F7, REQ-574281A18BC743CD3710-BBFC16FDE3 and existing verification identifiers TEST-574281A18BC743CD3710-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed build graph and test-only activation tuple → eligible harness package. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../docs/implementation/18-conformance-and-implementation-order.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-574281A18BC743CD3710-R154-01.** MUST restrict direct internal edges to core/platform/resource/storage-memory/types/numeric/error and approved kinds

**TEST-574281A18BC743CD3710-R154-01 (NotRun; verifies REQ-574281A18BC743CD3710-R154-01).** Harness dev dependency imports live native store directly despite manifest ceiling; reject selected tuple. (NotRun).

**REQ-574281A18BC743CD3710-R154-02.** MUST keep qualification artifacts test-owned and verify Safe Rust closure including generated units

**TEST-574281A18BC743CD3710-R154-02 (NotRun; verifies REQ-574281A18BC743CD3710-R154-02).** Default harness imports approved memory fixture; unsafe generated hook or production dependency on test verdict fails qualification, not hidden feature fallback. (NotRun).

### Applicability and remaining decisions

Test/qualification declaration only. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, platform, resource, storage-memory, types, numeric, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. This library participates only in the explicit first verification cell through the embedding host package’s dev edge; it is never a dependency reachable from the normal host build. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [testkit.md](../../docs/implementation/crates/testkit.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

testkit is a verification-only library; no normal reachability from host in the proposed native D1C-ID1 cell. Exact direct normal edges: core, platform, resource, types, numeric, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. The storage-memory ceiling edge remains excluded from durable verification; G1-V testkit selection retains it. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Core supplies public fixture interface, platform qualified synthetic fixture target observations, resource exact fixture budgets, types/numeric typed reference oracles, error expected outcomes. No storage-memory dependency in this verification cell; testkit never reachable by runtime.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-574281A18BC743CD3710-R160-01.** MUST admit only the exact selected testkit edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-574281A18BC743CD3710-R160-01 (NotRun; verifies REQ-574281A18BC743CD3710-R160-01).** Proposed NotRun: add testkit→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges core, platform, resource, types, numeric, error. Zero selected dev/build, per-edge features follow root matrix. Verification-only existing module set, no new normal host reachability; one backup_restore integration target uses public host/backup owner seam and independent expected bytes/cuts. No testkit→backup or storage-memory edge. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-574281A18BC743CD3710-R162-01.** MUST constrain testkit archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-574281A18BC743CD3710-R162-01 (NotRun; verifies REQ-574281A18BC743CD3710-R162-01).** Proposed NotRun: Feed matching row counts but missing allocation entry in fixture; independent expected evidence refuses qualification. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 238 — Proposed private D1C verification fixture (pending grouped approval)

Proposed pending grouped owner approval: default-off d1c-recovery-fixture with exact R160 six first-party edges Core, Platform, Resource, Types, Numeric, Error all d1c-id1, no StorageMemory. Only lib/recovery selected; prior ten-role broad D1C testkit closure remains unqualified; owner-only G1V selection unchanged. No public provider or runtime host edge.

**REQ-574281A18BC743CD3710-R238-01.** Preserve the exact scoped independent fixture and withheld public authority; no approval follows from tested draft.

**TEST-574281A18BC743CD3710-R238-01 (NotRun contractual register; verifies REQ-574281A18BC743CD3710-R238-01).** Reproduce the named selected actual owner/private observations and independent negative cases; separately record local draft tests. No production or hosted readiness follows.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
