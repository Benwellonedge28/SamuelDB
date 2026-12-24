---
document_id: "SDB-DOC-A5DB309D1B6B5B76B446"
title: "Build contract: crates/samueldb-core/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-core/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-core/Cargo.toml"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: ["error","resource","registry"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A5DB309D1B6B5B76B446-074848E0F6","REQ-A5DB309D1B6B5B76B446-2649C12C29","REQ-A5DB309D1B6B5B76B446-39988937F7","REQ-A5DB309D1B6B5B76B446-BBFC16FDE3","REQ-A5DB309D1B6B5B76B446-8BDBFFB283","REQ-A5DB309D1B6B5B76B446-5831A23246","REQ-A5DB309D1B6B5B76B446-FA19F47C71","REQ-A5DB309D1B6B5B76B446-R149-01","REQ-A5DB309D1B6B5B76B446-R149-02","REQ-A5DB309D1B6B5B76B446-R160-01","REQ-A5DB309D1B6B5B76B446-R166-01","REQ-A5DB309D1B6B5B76B446-R194-01","REQ-A5DB309D1B6B5B76B446-R215-01","REQ-A5DB309D1B6B5B76B446-R221-K1-01","REQ-A5DB309D1B6B5B76B446-R223-01","REQ-A5DB309D1B6B5B76B446-R241-01","REQ-A5DB309D1B6B5B76B446-R245-01"]
test_ids: ["TEST-A5DB309D1B6B5B76B446-9A8163E88B","TEST-A5DB309D1B6B5B76B446-R149-01","TEST-A5DB309D1B6B5B76B446-R149-02","TEST-A5DB309D1B6B5B76B446-R160-01","TEST-A5DB309D1B6B5B76B446-R166-01","TEST-A5DB309D1B6B5B76B446-R194-01","TEST-A5DB309D1B6B5B76B446-R215-01","TEST-A5DB309D1B6B5B76B446-R221-K1-01","TEST-A5DB309D1B6B5B76B446-R223-01","TEST-A5DB309D1B6B5B76B446-R241-01","TEST-A5DB309D1B6B5B76B446-R245-01"]
referenced_requirement_ids: []
prior_document_sha256: "f15ec56ef50f3a844e587898e4ca120749ad75487bfac931ba8316c5f6981605"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "358fbf6228b738862067e4856551d14b899ea927ace123f0453f2b014d0a69f9"
paired_requirement_tests: [{"requirement":"REQ-A5DB309D1B6B5B76B446-R149-01","test":"TEST-A5DB309D1B6B5B76B446-R149-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R149-02","test":"TEST-A5DB309D1B6B5B76B446-R149-02","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R160-01","test":"TEST-A5DB309D1B6B5B76B446-R160-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R166-01","test":"TEST-A5DB309D1B6B5B76B446-R166-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R194-01","test":"TEST-A5DB309D1B6B5B76B446-R194-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R215-01","test":"TEST-A5DB309D1B6B5B76B446-R215-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R221-K1-01","test":"TEST-A5DB309D1B6B5B76B446-R221-K1-01","status":"Pass"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R223-01","test":"TEST-A5DB309D1B6B5B76B446-R223-01","status":"NotRun"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R241-01","test":"TEST-A5DB309D1B6B5B76B446-R241-01","status":"Pass"},{"requirement":"REQ-A5DB309D1B6B5B76B446-R245-01","test":"TEST-A5DB309D1B6B5B76B446-R245-01","status":"Pass"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-core/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-core`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/core.md) governs implementation. The planned crate role is: Constrain identity, scope and lifecycle. Compose through injected EnginePort; core must not depend on transaction/storage implementation.

Public boundary: DatabaseId,SnapshotId,OpenContext,EnginePort,DatabaseHandle.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-core`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-error`, `samueldb-resource`, `samueldb-registry`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed core activation record + pinned workspace policy
   ↓
crates/samueldb-core/Cargo.toml
   ↓
locked resolved package units + core crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-core`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-core` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CORE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CORE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CORE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Constrain identity, scope and lifecycle. Compose through injected EnginePort; core must not depend on transaction/storage implementation. All runtime and Cargo execution remain NotRun.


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
| REQ-A5DB309D1B6B5B76B446-074848E0F6 | 1 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-2649C12C29 | 7 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-39988937F7 | 11 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-BBFC16FDE3 | 17 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-8BDBFFB283 | 37 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-5831A23246 | 41 | requirement_group |
| REQ-A5DB309D1B6B5B76B446-FA19F47C71 | 45 | requirement_group |
| TEST-A5DB309D1B6B5B76B446-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned manifest declares package identity, exact library root, reviewed normal/dev/build target/feature predicates and direct internal edge ceiling error/resource/registry. Workspace activation and locked closure owners govern qualified build; manifest does not supply runtime authority.

Controlling and related design paths: [core.md](../../docs/implementation/crates/core.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-A5DB309D1B6B5B76B446-R149-01.** MUST activate only reviewed target/feature tuples with corresponding actual source and approved direct normal/dev/build edges in the existing error/resource/registry ceiling; no mandatory or hidden optional direct edge to transaction/storage/platform/catalog/query or unqualified feature activation. Lock/toolchain and selected-unit evidence must match exact basis.

**TEST-A5DB309D1B6B5B76B446-R149-01 (NotRun; verifies REQ-A5DB309D1B6B5B76B446-R149-01).** Future minimal core target checks actual source coverage and direct edge list against declared activation; inject optional transaction and build-specific storage-native edges. Both fail review, independent unchanged approved cell retains its own evidence. Missing root source is Blocked, not successful empty package.

**REQ-A5DB309D1B6B5B76B446-R149-02.** MUST require P-SAFE across selected normal, host/build/dev/generated units and preserve distinct source/checksum/provenance vs runtime qualification; no native hidden linkage or executable acceptance from manifest-only result.

**TEST-A5DB309D1B6B5B76B446-R149-02 (NotRun; verifies REQ-A5DB309D1B6B5B76B446-R149-02).** Change lock digest on a resolved cell or introduce unreviewed generated host unit; fail affected build evidence instead of compiling under prior qualification. Once source is available, compile a qualified minimal fixture and prove import has zero provider/grant hooks; that build observation cannot certify runtime operation.

### Applicability and open decisions

G1-V minimal owner-target build only; no persistent serialization or data model in Cargo declaration, no concrete package versions/features added.

**Open before D4:** Concrete Cargo source, feature IDs/version/edition/MSRV, lockfile and reviewed target closure remain unresolved.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: error, resource, registry. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [core.md](../../docs/implementation/crates/core.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

core is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: error, resource, registry. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-A5DB309D1B6B5B76B446-R160-01.** MUST admit only the exact selected core edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-A5DB309D1B6B5B76B446-R160-01 (NotRun; verifies REQ-A5DB309D1B6B5B76B446-R160-01).** Proposed NotRun: add core→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Proposed default-off q0-read-extension adds only generic Core module behavior under its already selected g1-v source path, no new normal edges or targets. Existing core error/resource/registry ceiling unchanged.

Controlling design references: [database.contract.md](src/database.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../samueldb-transaction/Cargo.toml.contract.md).

**REQ-A5DB309D1B6B5B76B446-R166-01.** Core manifest MUST avoid links to Transaction, Query or storage while permitting registered adapter composition through the externally implemented generic interface.

**TEST-A5DB309D1B6B5B76B446-R166-01 (NotRun; verifies REQ-A5DB309D1B6B5B76B446-R166-01).** NotRun: Build graph test selects Core Q0 extension alone with existing G1-V and three direct owners; inject hidden Core→Transaction feature edge, reject.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Proposed default-off k1-read-extension selects existing Core q0-read-extension owner gate behavior plus the private PointAttempt discriminant in existing database.rs; no new module, normal edge, dev/build/proc-macro target or external dependency. Exact normal dependencies stay error/resource/registry as in the approved G1-V graph. It is not a selector for Q0 query execution, SQL, broader SDL, durable, network, or historic reads. A separate host composition must forward the exact Transaction and Query counterpart selectors; partial selection cannot expose an eligible point result. Actual compiled graph, toolchain lock and host qualification remain separate, not inferred.

Controlling design references: [core.md](../../docs/implementation/crates/core.md) · [138-sdl-k1-exact-key-value-lookup.md](../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [database.contract.md](src/database.contract.md) · [Cargo.toml.contract.md](../samueldb-transaction/Cargo.toml.contract.md).

**REQ-A5DB309D1B6B5B76B446-R194-01.** Core k1-read-extension MUST add only the approved candidate discriminant/entry to its existing generic owner module and not import Query or any parser or provider.

**TEST-A5DB309D1B6B5B76B446-R194-01 (NotRun; verifies REQ-A5DB309D1B6B5B76B446-R194-01).** K1-B1: graph review of core default and q0-read-extension retains previous unit sets. Proposed k1-read-extension includes no additional source, package edge or automatic parser; a manifest with direct Core→Query fails admission.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 215 — Core extension selector

**REQ-A5DB309D1B6B5B76B446-R215-01.** The local candidate MUST expose only an opt-in q0-read-extension feature selecting existing g1-v; default features and dependency edges remain unchanged. This selector alone does not register a qualified adapter, mint Q0 authority or activate Query execution.

**TEST-A5DB309D1B6B5B76B446-R215-01 (NotRun for full acceptance; scoped evidence below).** Confirmed strict workspace all-targets Clippy using g1-v plus explicit Core selector on the isolated candidate; full qualified Q0 integration remains NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.


## Revision 221 — Separate default-off K1 extension over existing Q0 owner machinery

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-A5DB309D1B6B5B76B446-R221-K1-01.** The Core manifest MUST expose explicit k1-read-extension implying only the already selected q0-read-extension and consequently existing g1-v. K1-specific Point class drive/witness methods/types compile only on this selector; Q0-only extension remains sufficient for all scan profiles but cannot qualify K1 point TypedQuery without explicit K1 selection. Existing Core source modules and exact direct deps unchanged, no new crate, graph edge, dev/build/proc macro or default feature.

**TEST-A5DB309D1B6B5B76B446-R221-K1-01 (Pass for named local owner controls only; verifies REQ-A5DB309D1B6B5B76B446-R221-K1-01).** Actual local Core/Registry suites compile/test under ordinary g1-v, q0-read-extension and k1-read-extension and default-off check passes; point_reference_is_selected_only_by_exact_review_and_explicit_typed_query passes requiring K1 specifically. Native strict Clippy in all selected cells and selected K1 rustdoc pass.

Prior document SHA-256 before this amendment: `e5fc755206273013f8248561ac31780e71569b7ea597a9f913e4d6f80b4727eb`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-A5DB309D1B6B5B76B446-R223-01.** Default-off d1c-id1 selects exactly existing Error/Resource/Registry owner edges and their distinct d1c-id1 features, no new package edges or targets. Simultaneous g1-v refuses. Existing volatile modules may supply shared inert structural types needed by approved consumers; volatile open explicitly refuses unless g1-v independently selected.

**TEST-A5DB309D1B6B5B76B446-R223-01 (verifies REQ-A5DB309D1B6B5B76B446-R223-01).** Compare exact selected metadata and mixed selector refusal; independently compile previous volatile/Q0/K1 modes. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.

## Rev241 selected private historical gate fixture
**REQ-A5DB309D1B6B5B76B446-R241-01.** Optional `d1c-historical-release-fixture` implies only the existing D1C-ID1 selector and its exact prior dependency edges. The prototype is unit-test-only inside existing lifecycle.rs. Neither default-off nor normal selected library exports a historical attempt/witness, release interface or live Security binding. No workspace, lock, source registration, production Ready or Q0 changes.
**TEST-A5DB309D1B6B5B76B446-R241-01 (Pass, local selector and compiler controls).** Selected unit tests and strict Clippy; unselected normal D1C and default-off checks, ordinary G1-V/Q0 regression and selected feature negative import. Scope excludes cross-crate historical host approval, actual authentication and persistent source authority (NotRun).

## Rev245 independently enrolled provider diagnostic accounting
**REQ-A5DB309D1B6B5B76B446-R245-01.** Existing d1c-historical-release-fixture forwards only already direct Resource's historical-diagnostic-drain-fixture feature. No new dependency edge, runtime profile, production provider authority or historical Ready. Ordinary D1C/G1-V/default unchanged.
**TEST-A5DB309D1B6B5B76B446-R245-01 (Pass, local graph).** Exact selected Core tests, ordinary D1C, Q0 and off regression, strict Clippy and format; no production historical result.

## Rev252 narrow relocation fixture forwarding
relocation-authority-fixture selects existing d1c-id1 and forwards Registry relocation-fixture using existing Core→Registry edge; no separate provider, dependency, or activation. Core forwards only inert canonical record/phase/endpoint coordinate types for the selected Native local fixture.

## Rev254 selected private staging owner retirement
**REQ-A5DB309D1B6B5B76B446-R254-01.** The separately default-off private-staging-retirement-fixture selects exactly existing d1c-id1, using the same static dependencies and existing admitted graph. No dependencies, lock file, default selector or ordinary feature changes. It is independent of relocation and historical release selectors, and may combine with those selected D1C fixtures without activating production writer admission.
**TEST-A5DB309D1B6B5B76B446-R254-01 (Pass, local selected fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: wrong original store leaves Ready; exact actual owner DecidedUnpublished can retain original operation witness; incomplete retire refuses; exact owner drain confirms local provider retirement while original claim/debt remain; ordinary close/readmission/new dispatch refuse before owner initialization, dropped witness retains custody. Unknown, stale owner dispatch and unexpected Completed return no selected witness. Private witness construction compile-negative. Physical Native inspection, independent held-target replay, next writer admission, external authority and production qualification are separately owned; no production qualification asserted.

## Revision 258 — selected private settlement

Separate default-off private-staging-settlement-fixture forwards only already owned Registry private claim and Resource escrow selectors and the earlier retirement prerequisite. No new direct dependency, ordinary D1C mode or writer activation.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Separate default-off private-staging-successor-fixture forwards existing private settlement and Registry successor selector; ordinary and prior S4 selectors remain independent. No new dependency, writer or production activation.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Revision 260 — selected exact private dispatch

Separate default-off private-staging-dispatch-fixture forwards prior successor and Registry selected dispatch over existing edges; older nonserving closures unchanged. No new dependency, ordinary writer or production admission.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Separate default-off private-staging-row-recovery-fixture forwards existing selected dispatch and Registry row recovery over existing dependencies; no ordinary attempt, serving owner or next-stage activation.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev262 exact post-retirement whole-plan disposition (selected local fixture)

**REQ-R262-PRIVATE-PLAN-DISPOSITION-01.** Default-off `private-staging-plan-disposition-fixture` extends the exact preceding private row recovery selector only through existing Core → Registry dependency. The actual original `RowRetiredClaimHeld` record, unchanged rooted binding/StoreID, completed original child and lease disposal receipts, exact prior operation and retained full approved basis/record MUST be checked before a distinct nonreused charged review attempt is selected. Current owner MUST independently re-observe complete real physical bytes, complete exact typed replay and immutable full reviewed plan, and revalidate current independent disposition policy. Complete and remaining are separate nonserving terminal review dispositions; counts do not themselves prove coverage. Remaining MUST preserve the exact independently derived first unsubmitted scoped operation's full canonical identity in a charged original lineage buffer, never a hash-only substitute or newly generated request. No ordinary vacancy, serving lease, receipt, publication, new writer, second append or external authority is created. Unknown selected review or final recheck failure remains sticky and holds original claim and unresolved debt; stale binding, foreign attempt, prior operation reuse, duplicate selection and differing exact record MUST refuse. Actual subsequent-stage custody/publication requires distinct approved and qualified owner transition; no automatic activation. Verification requires actual independent linked fixture and strict selected/ordinary tests; source evidence only, no production claim.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.

### Rev264 exact distinct next private dispatch (selected local fixture)

**REQ-R264-PRIVATE-NEXT-DISPATCH-01.** Separate default-off `private-staging-next-dispatch-fixture` extends exact qualified next-owner selector on existing Core → Registry dependency. Exact fresh selected owner/child/lease, previous retired row and original create identities, immutable retained full S4/plan and exact independently reviewed first unsubmitted operation record MUST match before any selected preparation. Distinct fresh one-use Resource dispatch lineage MUST enter DispatchPrepared before owner preparation; checked current provider-only custody and independent current authorization MUST precede DispatchPending and actual side effect. Actual typed owner MUST verify exact same physical WAL writer/object and original complete current prefix, append only approved next canonical extent, checked independent same-FD barrier and actual distinct readback/typed replay, separate current final authorization. Next transaction must differ from both original create and previous committed row transaction; position previous+1, terminal ordinal previous+positive effect count+2, checked arithmetic and unchanged pair. Known private committed vs independently proven NoSubmission are distinct; neither grants ordinary serving, new dispatch, public receipt or recovered Model ownership. Any selected unknown or current policy/record/physical failure remains sticky and preserves exact fresh counted lease, child and actual owner custody. No retry/new operation or inferred abort; only exact original effect resolution may proceed under a separately approved future lifecycle. Verification uses real linked fixture and strict selected/ordinary tests, no production qualification.
