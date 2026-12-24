---
document_id: "SDB-DOC-4F254235D074DB894567"
title: "Build contract: crates/samueldb-storage-api/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-storage-api/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-storage-api/Cargo.toml"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: ["core","encoding","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-4F254235D074DB894567-074848E0F6","REQ-4F254235D074DB894567-2649C12C29","REQ-4F254235D074DB894567-39988937F7","REQ-4F254235D074DB894567-BBFC16FDE3","REQ-4F254235D074DB894567-8BDBFFB283","REQ-4F254235D074DB894567-5831A23246","REQ-4F254235D074DB894567-FA19F47C71","REQ-4F254235D074DB894567-R150-01","REQ-4F254235D074DB894567-R150-02","REQ-4F254235D074DB894567-R160-01","REQ-4F254235D074DB894567-R162-01","REQ-4F254235D074DB894567-R223-01","REQ-4F254235D074DB894567-R238-01","REQ-4F254235D074DB894567-R241-01","REQ-4F254235D074DB894567-R246-01"]
test_ids: ["TEST-4F254235D074DB894567-9A8163E88B","TEST-4F254235D074DB894567-R150-01","TEST-4F254235D074DB894567-R150-02","TEST-4F254235D074DB894567-R160-01","TEST-4F254235D074DB894567-R162-01","TEST-4F254235D074DB894567-R223-01","TEST-4F254235D074DB894567-R238-01","TEST-4F254235D074DB894567-R241-01","TEST-4F254235D074DB894567-R246-01"]
referenced_requirement_ids: []
prior_document_sha256: "dc98ac60f5502a7d1f55e1b5c553cb4b99595a74d4cc3b8bae8102cedcdbab16"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1ab57bb050779b8179f5039ff7d7d29d2b6d854e5533959655625f0da12fda53"
paired_requirement_tests: [{"requirement":"REQ-4F254235D074DB894567-R150-01","test":"TEST-4F254235D074DB894567-R150-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R150-02","test":"TEST-4F254235D074DB894567-R150-02","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R160-01","test":"TEST-4F254235D074DB894567-R160-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R162-01","test":"TEST-4F254235D074DB894567-R162-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R223-01","test":"TEST-4F254235D074DB894567-R223-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R238-01","test":"TEST-4F254235D074DB894567-R238-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R241-01","test":"TEST-4F254235D074DB894567-R241-01","status":"NotRun"},{"requirement":"REQ-4F254235D074DB894567-R246-01","test":"TEST-4F254235D074DB894567-R246-01","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-storage-api/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-api`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-api.md) governs implementation. The planned crate role is: Specify positioned read/stage/sync/publish/retire with exact capability reports; no commit authority.

Public boundary: StorePort,WriterFence,ReadRange,StagedObject,ProviderBarrier.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-memory` or transfer that owner’s authority into `samueldb-storage-api`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-encoding`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed storage-api activation record + pinned workspace policy
   ↓
crates/samueldb-storage-api/Cargo.toml
   ↓
locked resolved package units + storage-api crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-storage-api`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-api` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STORAGE-API-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-API-02: inject a direct normal dependency on `samueldb-storage-memory`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-API-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Specify positioned read/stage/sync/publish/retire with exact capability reports; no commit authority. All runtime and Cargo execution remain NotRun.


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
| REQ-4F254235D074DB894567-074848E0F6 | 1 | requirement_group |
| REQ-4F254235D074DB894567-2649C12C29 | 7 | requirement_group |
| REQ-4F254235D074DB894567-39988937F7 | 11 | requirement_group |
| REQ-4F254235D074DB894567-BBFC16FDE3 | 17 | requirement_group |
| REQ-4F254235D074DB894567-8BDBFFB283 | 37 | requirement_group |
| REQ-4F254235D074DB894567-5831A23246 | 41 | requirement_group |
| REQ-4F254235D074DB894567-FA19F47C71 | 45 | requirement_group |
| TEST-4F254235D074DB894567-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Future Cargo package declaration for reviewed storage API target, package identity, conditional features and exact dependency edge kind/target selector. Candidate internal allowlist core, encoding, resource, error; ceiling is not automatic activation or approved current concrete features. No source or active manifest shipped.

Controlling and related design paths: [storage-api.md](../../docs/implementation/crates/storage-api.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired verification

**REQ-4F254235D074DB894567-R150-01.** MUST restrict every selected direct internal normal/dev/build edge to the existing candidate ceiling and require independent activation records for exact feature and target predicates, source/checksum and actual selected target. No optional concrete storage-provider dependency, transitive runtime testkit route, reverse transaction owner edge, empty member or unreviewed feature unification.

**TEST-4F254235D074DB894567-R150-01 (NotRun; verifies REQ-4F254235D074DB894567-R150-01).** After source exists inspect minimum G1-V selected unit graph, lock/digest and recorded edge approvals; inject optional storage-native edge through default feature and build-only storage-memory edge. Both reject despite other eligible targets compiling; no activation or runtime route. Source absent remains Blocked, not a successful empty build.

**REQ-4F254235D074DB894567-R150-02.** MUST freeze exact source/toolchain/lock/profile/target and full actual Safe Rust host/dev/macro/build/generated closure; verify exact reviewed exports and profile cells without all-features substitution. Changed lock or unsupported provider selection invalidates only affected qualification, no new source or capability implied.

**TEST-4F254235D074DB894567-R150-02 (NotRun; verifies REQ-4F254235D074DB894567-R150-02).** For same target/cfg declare candidate graph but alter resolved provider-adapter checksum in host unit or enable unreviewed generated cfg/link input. Mark changed build cell blocked; separately unchanged admitted cell remains independent. Verify after actual source exists with reviewed root lint and locked compile, still no runtime durability claim.

### Applicability and open decisions

Build contract only; no backend implementation, actual provider activation, version/format semantics or transaction result. G1-V declares minimal volatile subset; future profiles require separate target/feature evidence.

**Open before D4:** Concrete dependency versions, MSRV, feature names, target triples and root source remain unapproved until activation review; all Cargo and runtime tests NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, encoding, resource, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [storage-api.md](../../docs/implementation/crates/storage-api.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

storage-api is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, encoding, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-4F254235D074DB894567-R160-01.** MUST admit only the exact selected storage-api edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-4F254235D074DB894567-R160-01 (NotRun; verifies REQ-4F254235D074DB894567-R160-01).** Proposed NotRun: add storage-api→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges core, encoding, resource, error. Zero selected dev/build, per-edge features follow root matrix. Use existing scoped provider read/stage/publish and immutable-range roles; extend narrow encoding-owned structural digest forwarding over existing edge, no exposed raw state or duplicate hashing. No new module. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-4F254235D074DB894567-R162-01.** MUST constrain storage-api archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-4F254235D074DB894567-R162-01 (NotRun; verifies REQ-4F254235D074DB894567-R162-01).** Proposed NotRun: Supply a source range whose declared length exceeds authorized input; reject inert verification before digest output. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-4F254235D074DB894567-R223-01.** D1C-ID1 explicitly forwards only Core, Encoding, Resource and Error d1c-id1, defaults disabled; no G1-V feature forwarding, no dev/build edges, no direct Registry or Platform edge and no provider install. Exact ten selected owner source roles.

**TEST-4F254235D074DB894567-R223-01 (NotRun in documentary design; verifies REQ-4F254235D074DB894567-R223-01).** Independently resolve selected Cargo package graph and compiler dep-info; block unexpected owner edge, mode/feature union or new target. Previous G1-V selection remains independent.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Revision 238 — Exact archive-id1 structural owner

**REQ-4F254235D074DB894567-R238-01.** Select default-off archive-id1 on existing d1c-id1, forwarding Encoding archive-id1 through original dependency with existing structural_digest/DigestPurpose re-export. No new role, graph edge, provider or archive authority.

**TEST-4F254235D074DB894567-R238-01 (NotRun in design; verifies REQ-4F254235D074DB894567-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 241 — Historical fixture-only selector

**REQ-4F254235D074DB894567-R241-01.** The default-off history-point-fixture selector implies only existing d1c-id1 and existing Core/Encoding/Resource/Error direct edges. No new dependency or source position. No live source, historical release, standalone Temporal, reverse dependency or ordinary D1C activation. Mixed G1-V refuses through existing mutually exclusive owner guards.

**TEST-4F254235D074DB894567-R241-01 (NotRun in design; verifies REQ-4F254235D074DB894567-R241-01).** Run selected history-point-fixture, ordinary D1C, archive-ID1, G1-V and default-off independently; strict all-target Clippy, exact graph and failed incompatible union. Verify existing lock and roots unchanged. Separate scope review is required for live composition.

Actual selected local evidence is maintained separately; production historical qualification and CI admission remain held.


## Revision 246 — Narrow local postterminal permit selector

**REQ-4F254235D074DB894567-R246-01.** Default-off historical-diagnostic-drain-fixture implies existing d1c-id1 and forwards only Core d1c-historical-release-fixture along existing direct dependency. No new package/edge, workspace or ordinary profile admission.

**TEST-4F254235D074DB894567-R246-01 (NotRun in design; verifies REQ-4F254235D074DB894567-R246-01).** Native selected and ordinary D1C build, feature graph retains existing direct dependencies, strict Clippy. Scoped local actual evidence recorded separately.


## Revision 252 — Existing-edge inert Registry record forwarding

The separate default-off relocation-authority-fixture implies d1c-id1 and forwards only the existing Core relocation-authority-fixture selector for the inert canonical Registry record types. No new direct dependency or ordinary activation. Actual lock/physical provider qualification remains Native and Platform owned.

## Rev260 selected private dispatch permit forwarding

The separate default-off private-staging-dispatch-fixture forwards only existing d1c-id1 and existing Core private-staging-dispatch-fixture dependency edge. No new dependency or ordinary profile selection. This exposes the exact opaque selected Core authority to concrete provider owners, not new StorageAPI authority or ordinary write. Doc79 CONT-02/04/06.

## Rev261 private post-row permit forwarding

The separately selected `private-staging-row-recovery-fixture` forwards the existing Core dependency's exact same feature over the existing selected private dispatch contract. Defaults and earlier profiles are unchanged; no actual owner authority is issued by this crate. Exact graph and disabled-feature checks are separate.

## Rev262 selected exact plan-disposition forwarding

`private-staging-plan-disposition-fixture` selects existing private row recovery and forwards only the same selected Core feature along the existing dependency. No new dependency, ordinary default capability, or writable successor authority.

## Rev263 selected fresh private next-owner forwarding

`private-staging-next-owner-fixture` selects existing private plan disposition and forwards only the same selected Core feature on the existing dependency. No new edge/default or effect permission. Ordinary and previous selected scopes unchanged.

## Rev264 separately selected exact next dispatch

`private-staging-next-dispatch-fixture` implies the prior next-owner scope and forwards only the same new selected Core feature on its existing dependency. Defaults and old profile closures unchanged; no new dependency or ordinary writer/public authority.
