---
document_id: "SDB-DOC-085C3F70C6928651452C"
title: "Build contract: crates/samueldb-platform/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-platform/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-platform/Cargo.toml"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: ["error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-085C3F70C6928651452C-074848E0F6","REQ-085C3F70C6928651452C-2649C12C29","REQ-085C3F70C6928651452C-39988937F7","REQ-085C3F70C6928651452C-BBFC16FDE3","REQ-085C3F70C6928651452C-8BDBFFB283","REQ-085C3F70C6928651452C-5831A23246","REQ-085C3F70C6928651452C-FA19F47C71","REQ-085C3F70C6928651452C-R153-01","REQ-085C3F70C6928651452C-R153-02","REQ-085C3F70C6928651452C-R160-01","REQ-085C3F70C6928651452C-R196-01","REQ-085C3F70C6928651452C-R223-01","REQ-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01"]
test_ids: ["TEST-085C3F70C6928651452C-9A8163E88B","TEST-085C3F70C6928651452C-R153-01","TEST-085C3F70C6928651452C-R153-02","TEST-085C3F70C6928651452C-R160-01","TEST-085C3F70C6928651452C-R196-01","TEST-085C3F70C6928651452C-R223-01","TEST-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01"]
referenced_requirement_ids: []
prior_document_sha256: "c0c5bda00638903eed7fe773eb44c3594847728d7e3628eb5cfe01ab8aca12f5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7b38808bb5cee7a8199406e4e07630eb85ffea840a12a5bdbaaca396fa21440e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-085C3F70C6928651452C-074848E0F6","REQ-085C3F70C6928651452C-2649C12C29"],"requirements":["REQ-085C3F70C6928651452C-39988937F7","REQ-085C3F70C6928651452C-BBFC16FDE3"],"dependency":["REQ-085C3F70C6928651452C-074848E0F6","REQ-085C3F70C6928651452C-2649C12C29"],"failure":["REQ-085C3F70C6928651452C-5831A23246","REQ-085C3F70C6928651452C-FA19F47C71"],"verification":["TEST-085C3F70C6928651452C-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-085C3F70C6928651452C-R153-01","test":"TEST-085C3F70C6928651452C-R153-01","status":"NotRun"},{"requirement":"REQ-085C3F70C6928651452C-R153-02","test":"TEST-085C3F70C6928651452C-R153-02","status":"NotRun"},{"requirement":"REQ-085C3F70C6928651452C-R160-01","test":"TEST-085C3F70C6928651452C-R160-01","status":"NotRun"},{"requirement":"REQ-085C3F70C6928651452C-R196-01","test":"TEST-085C3F70C6928651452C-R196-01","status":"NotRun"},{"requirement":"REQ-085C3F70C6928651452C-R223-01","test":"TEST-085C3F70C6928651452C-R223-01","status":"NotRun"},{"requirement":"REQ-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01","test":"TEST-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01","status":"NotRun"}]
r196_review: {"disposition":"PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-platform/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-platform`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/platform.md) governs implementation. The planned crate role is: Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only after negotiation.

Public boundary: HostCapabilities,StorageHost,Clock,EntropySource,Scheduler.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-platform`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-error`, `samueldb-resource`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed platform activation record + pinned workspace policy
   ↓
crates/samueldb-platform/Cargo.toml
   ↓
locked resolved package units + platform crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-platform`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-platform` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-PLATFORM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-PLATFORM-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-PLATFORM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only after negotiation. All runtime and Cargo execution remain NotRun.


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
| REQ-085C3F70C6928651452C-074848E0F6 | 1 | requirement_group |
| REQ-085C3F70C6928651452C-2649C12C29 | 7 | requirement_group |
| REQ-085C3F70C6928651452C-39988937F7 | 11 | requirement_group |
| REQ-085C3F70C6928651452C-BBFC16FDE3 | 17 | requirement_group |
| REQ-085C3F70C6928651452C-8BDBFFB283 | 37 | requirement_group |
| REQ-085C3F70C6928651452C-5831A23246 | 41 | requirement_group |
| REQ-085C3F70C6928651452C-FA19F47C71 | 45 | requirement_group |
| TEST-085C3F70C6928651452C-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `error`, `resource`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-platform/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-platform`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/platform.md) governs implementation. The planned crate role is: Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only aft […]; existing IDs REQ-085C3F70C6928651452C-074848E0F6, REQ-085C3F70C6928651452C-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-error`, `samueldb-resource`.; existing IDs REQ-085C3F70C6928651452C-39988937F7, REQ-085C3F70C6928651452C-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-platform/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-platform`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/platform.md) governs implementation. The planned crate role is: Return qualified safe primitive handles and exact I/O outcomes; optional acceleration only aft […]; existing IDs REQ-085C3F70C6928651452C-074848E0F6, REQ-085C3F70C6928651452C-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-platform` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-085C3F70C6928651452C-5831A23246, REQ-085C3F70C6928651452C-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-PLATFORM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-PLATFORM-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-PLATFORM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an […]; existing IDs TEST-085C3F70C6928651452C-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-085C3F70C6928651452C-39988937F7, REQ-085C3F70C6928651452C-BBFC16FDE3 and existing verification identifiers TEST-085C3F70C6928651452C-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact lock graph for this crate, not an active manifest.

Controlling and related design paths: [platform.md](../../docs/implementation/crates/platform.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-085C3F70C6928651452C-R153-01.** The package MUST refuse an unapproved direct edge to samueldb-storage-api even if reached via optional feature or development unit.

**TEST-085C3F70C6928651452C-R153-01 (NotRun; verifies REQ-085C3F70C6928651452C-R153-01).** NotRun: Propose storage-api build dependency to expose writer logic from primitive adapter; evaluator refuses direct edge beyond error/resource ceiling.

**REQ-085C3F70C6928651452C-R153-02.** Platform package MUST refuse a host/target selected dependency with unsafe/native linkage even if runtime API looks safe.

**TEST-085C3F70C6928651452C-R153-02 (NotRun; verifies REQ-085C3F70C6928651452C-R153-02).** NotRun: Inject native build-script linkage in alternate acceleration feature and retain reference build tuple separately; alternate qualification blocked without marking reference passed.

### Applicability and remaining decisions

Build/dependency evidence only; neither compilation nor a manifest design confers runtime admission.

**Open before D4:** Actual locked graph, external versions, MSRV and enabled target predicates remain to be independently qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: error, resource. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [platform.md](../../docs/implementation/crates/platform.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

platform is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: error, resource. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-085C3F70C6928651452C-R160-01.** MUST admit only the exact selected platform edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-085C3F70C6928651452C-R160-01 (NotRun; verifies REQ-085C3F70C6928651452C-R160-01).** Proposed NotRun: add platform→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate explicit default-off plat0-qualified-metadata design-only cell. Select exactly existing source positions processor.rs, accelerator.rs, network.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [platform.md](../../docs/implementation/crates/platform.md) · [processor.contract.md](src/processor.contract.md) · [accelerator.contract.md](src/accelerator.contract.md) · [network.contract.md](src/network.contract.md) · [lib.contract.md](src/lib.contract.md) · [268-p010-precision-hardware-parity.md](../../docs/implementation/268-p010-precision-hardware-parity.md) · [196-sdk-opaque-operation-and-reconnect.md](../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

**REQ-085C3F70C6928651452C-R196-01.** PLAT0-QUALIFIED-METADATA build candidate MUST select only named existing positions and zero unreviewed package edges.

**TEST-085C3F70C6928651452C-R196-01 (NotRun; verifies REQ-085C3F70C6928651452C-R196-01).** PLAT0-GRAPH: exact lib/processor/accelerator/network only; no provider/filesystem/device or external dependency, no real transport target.

**Design handoff disposition:** PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-085C3F70C6928651452C-R223-01.** Independently selected default-off d1c-id1 forwards only existing Error and Resource d1c-id1 features; no G1-V union, package, dev, build, syscall dependency or runtime target added. Native x86_64 Linux GNU target is required; existing G1-V bytes and dependency selection retained.

**TEST-085C3F70C6928651452C-R223-01 (verifies REQ-085C3F70C6928651452C-R223-01).** Locked offline native selected graph, strict Clippy, default-off and G1-V control; mixed features refuse. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.


## Revision 235 — Local workspace integration

The previously tested exact plat0-qualified-metadata owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides inert exact path/parity/credit facts only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.


## Revision 239 — Selected existing real partial-write fixture

The default-off d1c-process-crash-verify selector inherits only the exact already selected d1c-id1 Platform graph. It introduces no dependency declaration, external package, new source path or ordinary runtime capability. The existing filesystem role alone exposes the narrowly gated partial submission control.

**REQ-085C3F70C6928651452C-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-085C3F70C6928651452C-R239-01 (NotRun in contract; actual local verification recorded separately).** Select ordinary d1c-id1 with no interruption entry, then the exact process verification adjunct and compare source/dependency units; verify mixed G1-V/D1C remains refused.


## Revision 252 — selected local independent authority journal mechanics

**REQ-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01.** Add explicit default-off relocation-authority-fixture = ["d1c-id1"] selecting local private actual journal mechanics, no dependency, workspace/lock or existing profile behavior change. Tests under the intersection with d1c-process-crash-verify allow private isolated serial child interruptions only. Native may forward through existing first-party dependency in selected fixture; no ordinary activation.

**TEST-085C3F70C6928651452C-R252-AUTHORITY-JOURNAL-01 (NotRun in contract; local actual evidence separately).** Explicit selected default-off ordinary profile boundaries, distinct actual endpoint/third-root identities, full predecessor/generation comparison, actual competing lock, stale/wrong equal generation, torn/pending/foreign and same-byte original/predecessor replacement, removed latest/root/endpoint refusal. Trusted-parent exact retained original journal process controller performs independent actual contender and child interruptions with partial pending, complete synced pending, dual names, synced no-pending before observation, and lost reply after current exact record verified; parent resolves exact complete original next and refuses stale/wrong predecessor, incomplete earlier states. Controller and private child ignored ordinary enumeration, controller explicitly serial. No production authority or power-loss claim.

## Revision 260 — separate default-off private staging dispatch fixture

**REQ-085C3F70C6928651452C-R260-PRIVATE-APPEND-01.** Add explicit private-staging-dispatch-fixture = ["d1c-process-crash-verify"] selecting only approved local exact provider-only original-WAL adoption and one physical suffix scope; no new dependency or Cargo.lock change. Previous d1c-process-crash-verify selector retains independent read-only inspection/custody and must not expose new actual writable APIs. Native forwards via its existing first-party selected Platform edge only; ordinary G1-V, D1C, defaults and production activation remain unchanged.

**TEST-085C3F70C6928651452C-R260-PRIVATE-APPEND-01 (NotRun in contract; actual verification separately).** Existing six selected profiles and separate new private fixture test/strict Clippy, intersection with relocation authority only explicitly selected, actual four private process interruption boundaries and no ordinary writer conversion.

## Revision 261 — separate selected physical row recovery witness

**REQ-085C3F70C6928651452C-R261-POSTAPPEND-WITNESS-01.** Explicit default-off private-staging-row-recovery-fixture = ["private-staging-dispatch-fixture"] gates independent actual confirmed postappend physical witness/retirement and fresh exclusive verification only. Forward via existing approved Native feature edge. Previous private dispatch and all earlier profiles retain their existing behavior. No external dependency, Cargo.lock or default activation.

**TEST-085C3F70C6928651452C-R261-POSTAPPEND-WITNESS-01 (NotRun in contract; execution evidence separately).** Earlier selected original profiles plus selected new row recovery and explicit authority intersection tests/strict Clippy, genuine independent process post-retirement original observation and same-byte replacement refusal, no new writer or production authority.

## Revision 262 — separate selected private plan disposition observation

**REQ-085C3F70C6928651452C-R262-HELD-SUCCESSOR-01.** Explicit default-off private-staging-plan-disposition-fixture = ["private-staging-row-recovery-fixture"] gates only consuming held fresh read-only successor observation after exact prior checked physical retirement. Inherit existing qualified physical fixture graph and forward via existing Native edge. No dependency or Cargo.lock change, old row-recovery one-shot API and earlier profiles unchanged, no new effect/writer or ordinary activation.

**TEST-085C3F70C6928651452C-R262-HELD-SUCCESSOR-01 (NotRun in contract; actual evidence separately).** Preserve all previous ten selected scopes, two new selected plan profiles with explicit authority intersection, actual old/fresh lock/process/physical replacement controls, compile-negative conversion and strict Clippy.

## Revision 263 — separate selected next owner fixture

**REQ-085C3F70C6928651452C-R263-NEXT-OWNER-01.** Explicit default-off private-staging-next-owner-fixture = ["private-staging-plan-disposition-fixture"] selects only move-only exact physical nonserving next-owner binding over prior held exclusive read-only postimage. Native forwards via its existing first-party owner edge. No dependency/lock change, previous twelve scopes retain old ownership and no ordinary provider activation or new effect.

**TEST-085C3F70C6928651452C-R263-NEXT-OWNER-01 (NotRun in contract; actual evidence separately).** Previous selected profiles and two new next-owner profiles including explicit authority intersection, strict Clippy, actual transferred lock contender and physical mutation/replacement controls, no ordinary writer conversion.

## Revision 264 — separately selected next private dispatch fixture

**REQ-085C3F70C6928651452C-R264-NEXT-APPEND-01.** Explicit default-off private-staging-next-dispatch-fixture = ["private-staging-next-owner-fixture"] selects provider-only exact next same-inode physical append after prior qualified nonserving custody. Native forwards only via existing first-party selected Platform edge. No new dependency, Cargo.lock change, ordinary activation or writer authority; previous next-owner remains read-only and earlier selected profiles preserve checks.

**TEST-085C3F70C6928651452C-R264-NEXT-APPEND-01 (NotRun in contract; actual evidence separately).** Prior fourteen selected profiles and two new exact next-dispatch profiles including authority intersection, strict Clippy, genuine actual second stage process interruption boundaries and no general writer.
