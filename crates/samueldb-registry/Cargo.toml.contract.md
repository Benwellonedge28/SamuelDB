---
document_id: "SDB-DOC-3D396D0CE541A54F3B47"
title: "Build contract: crates/samueldb-registry/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-registry/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-registry/Cargo.toml"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: ["error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-3D396D0CE541A54F3B47-074848E0F6","REQ-3D396D0CE541A54F3B47-2649C12C29","REQ-3D396D0CE541A54F3B47-39988937F7","REQ-3D396D0CE541A54F3B47-BBFC16FDE3","REQ-3D396D0CE541A54F3B47-8BDBFFB283","REQ-3D396D0CE541A54F3B47-5831A23246","REQ-3D396D0CE541A54F3B47-FA19F47C71","REQ-3D396D0CE541A54F3B47-R149-01","REQ-3D396D0CE541A54F3B47-R149-02","REQ-3D396D0CE541A54F3B47-R160-01","REQ-3D396D0CE541A54F3B47-R196-01","REQ-3D396D0CE541A54F3B47-R223-01"]
test_ids: ["TEST-3D396D0CE541A54F3B47-9A8163E88B","TEST-3D396D0CE541A54F3B47-R149-01","TEST-3D396D0CE541A54F3B47-R149-02","TEST-3D396D0CE541A54F3B47-R160-01","TEST-3D396D0CE541A54F3B47-R196-01","TEST-3D396D0CE541A54F3B47-R223-01"]
referenced_requirement_ids: []
prior_document_sha256: "1be5e979c53ef538ca30c84faee76414196d63893203b21c4a4204e232d20901"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7b2f7d9f1dfaebf3c856af22d1168470f4d7e3712301c3b1f8538a0ef96e4a21"
paired_requirement_tests: [{"requirement":"REQ-3D396D0CE541A54F3B47-R149-01","test":"TEST-3D396D0CE541A54F3B47-R149-01","status":"NotRun"},{"requirement":"REQ-3D396D0CE541A54F3B47-R149-02","test":"TEST-3D396D0CE541A54F3B47-R149-02","status":"NotRun"},{"requirement":"REQ-3D396D0CE541A54F3B47-R160-01","test":"TEST-3D396D0CE541A54F3B47-R160-01","status":"NotRun"},{"requirement":"REQ-3D396D0CE541A54F3B47-R196-01","test":"TEST-3D396D0CE541A54F3B47-R196-01","status":"NotRun"},{"requirement":"REQ-3D396D0CE541A54F3B47-R223-01","test":"TEST-3D396D0CE541A54F3B47-R223-01","status":"NotRun"}]
r196_review: {"disposition":"REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-registry/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-registry`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/registry.md) governs implementation. The planned crate role is: Validate IDs, versions, trust and requested effects; stage and activate uniquely without provider work during inspection.

Public boundary: FeatureId,ProviderDescriptor,InstallPlan,NegotiatedCapabilities.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-composition` or transfer that owner’s authority into `samueldb-registry`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-error`, `samueldb-resource`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed registry activation record + pinned workspace policy
   ↓
crates/samueldb-registry/Cargo.toml
   ↓
locked resolved package units + registry crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-registry`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-registry` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-REGISTRY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-REGISTRY-02: inject a direct normal dependency on `samueldb-composition`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-REGISTRY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Validate IDs, versions, trust and requested effects; stage and activate uniquely without provider work during inspection. All runtime and Cargo execution remain NotRun.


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
| REQ-3D396D0CE541A54F3B47-074848E0F6 | 1 | requirement_group |
| REQ-3D396D0CE541A54F3B47-2649C12C29 | 7 | requirement_group |
| REQ-3D396D0CE541A54F3B47-39988937F7 | 11 | requirement_group |
| REQ-3D396D0CE541A54F3B47-BBFC16FDE3 | 17 | requirement_group |
| REQ-3D396D0CE541A54F3B47-8BDBFFB283 | 37 | requirement_group |
| REQ-3D396D0CE541A54F3B47-5831A23246 | 41 | requirement_group |
| REQ-3D396D0CE541A54F3B47-FA19F47C71 | 45 | requirement_group |
| TEST-3D396D0CE541A54F3B47-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Build owner supplies approved exact package/target selection and reviewed dependency-edge record. Registry manifest declares only its own package target and direct dependencies; build evidence is not a provider activation record. The proposed candidate ceiling is error and resource only.

Controlling and related design paths: [registry.md](../../docs/implementation/crates/registry.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-3D396D0CE541A54F3B47-R149-01.** MUST require approved kind (normal, build or dev), target predicate and feature for each enabled direct internal edge, staying within error/resource ceiling. A convenient dependency on composition, types, core, provider backend or extension execution is not authorized by this manifest.

**TEST-3D396D0CE541A54F3B47-R149-01 (NotRun; verifies REQ-3D396D0CE541A54F3B47-R149-01).** Given two proposed resolved target graphs differing only by registry → composition under an optional dev feature, compare selected edge records to the registry ceiling: the approved graph may advance build review; the graph with composition is refused before qualification. Record actual closure and no pretend profile activation.

**REQ-3D396D0CE541A54F3B47-R149-02.** MUST keep the minimal first-build target separate from unqualified optional packages/features and require Safe Rust evidence for actual transitive/build/generated closure; approval of a manifest or a successful Cargo resolve alone never grants provider capability.

**TEST-3D396D0CE541A54F3B47-R149-02 (NotRun; verifies REQ-3D396D0CE541A54F3B47-R149-02).** With the registry root absent, proposed manifest review gives Blocked rather than an empty successful member. Provide a later source-bearing target and separately inject an unreviewed generated/native linkage edge while retaining the same dependency names; block that tuple without enabling discovery or extension execution.

### Applicability and open decisions

Applies to proposed workspace activation, including static G1-V composition only when approved; Cargo metadata never defines runtime registration identity, capability wire representation or persistence. No versions/feature spellings newly allocated.

**Open before D4:** Exact versions, edition/MSRV, feature selectors, direct edge approval and actual Safe Rust target/closure checks remain open. No manifest/source or executed build follows from this design.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: error, resource. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [registry.md](../../docs/implementation/crates/registry.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

registry is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: error, resource. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-3D396D0CE541A54F3B47-R160-01.** MUST admit only the exact selected registry edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-3D396D0CE541A54F3B47-R160-01 (NotRun; verifies REQ-3D396D0CE541A54F3B47-R160-01).** Proposed NotRun: add registry→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate explicit default-off reg0-observation design-only cell. Select exactly existing source positions discovery.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [registry.md](../../docs/implementation/crates/registry.md) · [discovery.contract.md](src/discovery.contract.md) · [lib.contract.md](src/lib.contract.md) · [01-profiles-and-defaults.md](../../docs/implementation/01-profiles-and-defaults.md) · [16-extensions-foreign-interfaces.md](../../docs/implementation/16-extensions-foreign-interfaces.md).

**REQ-3D396D0CE541A54F3B47-R196-01.** REG0-OBSERVATION build candidate MUST select only named existing positions and zero unreviewed package edges.

**TEST-3D396D0CE541A54F3B47-R196-01 (NotRun; verifies REQ-3D396D0CE541A54F3B47-R196-01).** REG0-GRAPH: only lib+discovery, no provider, registration or network dependency selected.

**Design handoff disposition:** REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-3D396D0CE541A54F3B47-R223-01.** Select d1c-id1 explicitly default-off with exact normal Error/Resource edges and matching d1c-id1 features only. D1C and G1-V mixed selection refuses; no added package, edge, target or runtime discovery.

**TEST-3D396D0CE541A54F3B47-R223-01 (verifies REQ-3D396D0CE541A54F3B47-R223-01).** Check locked native d1c-id1, g1-v, default-off; verify exact metadata/dep-info and mixed-profile compile refusal. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.


## Revision 235 — Local workspace integration

The previously tested exact reg0-observation owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides passive observation normalization only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.

## Rev252 default-off relocation fixture selector
relocation-fixture implies existing d1c-id1 only; no new dependency edge, no default selection or production admission. Actual canonical inert relocation reference is compiled only under this selected library profile (prior direct ordinary D1C tests also exercise reference without exposing module externally).

## Revision 258 — selected private settlement

Separate default-off private-staging-settlement-fixture forwards existing D1C and Resource disposal selector; no ordinary provider activation or new dependency.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Selected private-staging-successor-fixture is default-off and forwards selected private settlement; no new dependency or ordinary provider behavior.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Revision 260 — selected exact private dispatch

Selected default-off private dispatch forwards prior successor only; no new dependency or ordinary provider broadening.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Separate selected post-row recovery fixture forwards existing dispatch only; no new dependency or ordinary access.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev262 exact post-retirement whole-plan disposition (selected local fixture)

**REQ-R262-PRIVATE-PLAN-DISPOSITION-01.** Default-off `private-staging-plan-disposition-fixture` extends the exact preceding private row recovery selector only through existing Core → Registry dependency. The actual original `RowRetiredClaimHeld` record, unchanged rooted binding/StoreID, completed original child and lease disposal receipts, exact prior operation and retained full approved basis/record MUST be checked before a distinct nonreused charged review attempt is selected. Current owner MUST independently re-observe complete real physical bytes, complete exact typed replay and immutable full reviewed plan, and revalidate current independent disposition policy. Complete and remaining are separate nonserving terminal review dispositions; counts do not themselves prove coverage. Remaining MUST preserve the exact independently derived first unsubmitted scoped operation's full canonical identity in a charged original lineage buffer, never a hash-only substitute or newly generated request. No ordinary vacancy, serving lease, receipt, publication, new writer, second append or external authority is created. Unknown selected review or final recheck failure remains sticky and holds original claim and unresolved debt; stale binding, foreign attempt, prior operation reuse, duplicate selection and differing exact record MUST refuse. Actual subsequent-stage custody/publication requires distinct approved and qualified owner transition; no automatic activation. Verification requires actual independent linked fixture and strict selected/ordinary tests; source evidence only, no production claim.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.

### Rev264 exact distinct next private dispatch (selected local fixture)

**REQ-R264-PRIVATE-NEXT-DISPATCH-01.** Separate default-off `private-staging-next-dispatch-fixture` extends exact qualified next-owner selector on existing Core → Registry dependency. Exact fresh selected owner/child/lease, previous retired row and original create identities, immutable retained full S4/plan and exact independently reviewed first unsubmitted operation record MUST match before any selected preparation. Distinct fresh one-use Resource dispatch lineage MUST enter DispatchPrepared before owner preparation; checked current provider-only custody and independent current authorization MUST precede DispatchPending and actual side effect. Actual typed owner MUST verify exact same physical WAL writer/object and original complete current prefix, append only approved next canonical extent, checked independent same-FD barrier and actual distinct readback/typed replay, separate current final authorization. Next transaction must differ from both original create and previous committed row transaction; position previous+1, terminal ordinal previous+positive effect count+2, checked arithmetic and unchanged pair. Known private committed vs independently proven NoSubmission are distinct; neither grants ordinary serving, new dispatch, public receipt or recovered Model ownership. Any selected unknown or current policy/record/physical failure remains sticky and preserves exact fresh counted lease, child and actual owner custody. No retry/new operation or inferred abort; only exact original effect resolution may proceed under a separately approved future lifecycle. Verification uses real linked fixture and strict selected/ordinary tests, no production qualification.
