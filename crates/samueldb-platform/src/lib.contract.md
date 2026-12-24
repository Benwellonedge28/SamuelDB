---
document_id: "SDB-DOC-327FCE96BFB73EF300DF"
title: "Rust contract: crates/samueldb-platform/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 18
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/lib.contract.md"
implementation_path: "crates/samueldb-platform/src/lib.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-327FCE96BFB73EF300DF-813FFB0E44","REQ-327FCE96BFB73EF300DF-6D2BA34116","REQ-327FCE96BFB73EF300DF-R153-01","REQ-327FCE96BFB73EF300DF-R153-02","REQ-327FCE96BFB73EF300DF-R196-01","REQ-327FCE96BFB73EF300DF-R223-01","REQ-327FCE96BFB73EF300DF-R224-01","REQ-327FCE96BFB73EF300DF-R225-01","REQ-327FCE96BFB73EF300DF-R226-01","REQ-327FCE96BFB73EF300DF-R246-RETENTION-01","REQ-327FCE96BFB73EF300DF-R247-STAGING-01","REQ-327FCE96BFB73EF300DF-R248-READBACK-01","REQ-327FCE96BFB73EF300DF-R249-MARKER-01","REQ-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01","REQ-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01","REQ-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01"]
test_ids: ["TEST-327FCE96BFB73EF300DF-A2E94225D0","TEST-327FCE96BFB73EF300DF-55116AEEF9","TEST-327FCE96BFB73EF300DF-83E15902D6","TEST-327FCE96BFB73EF300DF-R153-01","TEST-327FCE96BFB73EF300DF-R153-02","TEST-327FCE96BFB73EF300DF-R196-01","TEST-327FCE96BFB73EF300DF-R223-01","TEST-327FCE96BFB73EF300DF-R224-01","TEST-327FCE96BFB73EF300DF-R225-01","TEST-327FCE96BFB73EF300DF-R226-01","TEST-327FCE96BFB73EF300DF-R246-RETENTION-01","TEST-327FCE96BFB73EF300DF-R247-STAGING-01","TEST-327FCE96BFB73EF300DF-R248-READBACK-01","TEST-327FCE96BFB73EF300DF-R249-MARKER-01","TEST-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01","TEST-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01","TEST-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01"]
referenced_requirement_ids: ["F03","F20","F50","F79"]
prior_document_sha256: "4683b5e2b541d38bcd77724aa53dd0cbf03c2e0576cad31662b124eb5e13a9f8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3ea3bbb9f832209e8231ea738448873f2a74d72d5bb487a52ee85a5b7f6c55d8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-327FCE96BFB73EF300DF-813FFB0E44","REQ-327FCE96BFB73EF300DF-6D2BA34116"],"dependency":["TEST-327FCE96BFB73EF300DF-83E15902D6"],"verification":["TEST-327FCE96BFB73EF300DF-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-327FCE96BFB73EF300DF-R153-01","test":"TEST-327FCE96BFB73EF300DF-R153-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R153-02","test":"TEST-327FCE96BFB73EF300DF-R153-02","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R196-01","test":"TEST-327FCE96BFB73EF300DF-R196-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R223-01","test":"TEST-327FCE96BFB73EF300DF-R223-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R224-01","test":"TEST-327FCE96BFB73EF300DF-R224-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R225-01","test":"TEST-327FCE96BFB73EF300DF-R225-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R226-01","test":"TEST-327FCE96BFB73EF300DF-R226-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R246-RETENTION-01","test":"TEST-327FCE96BFB73EF300DF-R246-RETENTION-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R247-STAGING-01","test":"TEST-327FCE96BFB73EF300DF-R247-STAGING-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R248-READBACK-01","test":"TEST-327FCE96BFB73EF300DF-R248-READBACK-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R249-MARKER-01","test":"TEST-327FCE96BFB73EF300DF-R249-MARKER-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01","test":"TEST-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01","test":"TEST-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01","status":"NotRun"},{"requirement":"REQ-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01","test":"TEST-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01","status":"NotRun"}]
r196_review: {"disposition":"PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Rust contract: crates/samueldb-platform/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/lib.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for platform; bind declared sibling modules (accelerator, capabilities, filesystem, memory, memory_provider, network, platform, processor, provider), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Sealed profile wiring and provider boundaries (R080)

Keep host discovery side-effect-free until an explicit profile requests acquisition. Stable exports identify capability classes and typed evidence, not raw mutable handles that bypass qualification. Verify enabling an optional accelerator adapter does not select it by default and does not change canonical numerical results or provider support reporting.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

HostSurface exposes inspection capabilities and scoped leased adapters but no direct writable authority or retained raw handles. A safe import has no provider scans/listeners and no side effects. Compile-check: without a qualified platform role, typed introspection can describe unsupported providers, but neither constructor nor default boot can produce a filesystem operation.

## Paired interface R092 · R04

[Integration rule R04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r04) · [Counterpart](../../../crates/samueldb-platform/src/accelerator.contract.md).

R04 consumer of platform/src/accelerator: expose typed eligible acceleration separately from observed hardware without silently modifying requested semantics. Select compatible fallback only when explicit logical profile admits it. Fixture device available but missing exact proof returns unsupported accelerator operation, while qualified CPU reference or data-only inspection remains available via its own authority.

## Implementation acceptance R097-ROOT-05

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D05. Import minimal target façade with inert fixture ports and compare runtime activity counters before/after import plus passive capability inspection. No listener, optional provider acquisition or writer opens. Attempt qualification of an unavailable mapped provider and require explicit Unsupported without RAM advertised as automatically persistent. Actual qualified heap memory can be requested under separate explicit role.

## End-to-end schedule R102-S03-1

[Implementation schedule S03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s03) · [Step 2](../../../crates/samueldb-platform/src/platform.contract.md#end-to-end-schedule-r102-s03-2) · [Step 3](../../../crates/samueldb-platform/src/network.contract.md#end-to-end-schedule-r102-s03-3). Documentary acceptance only; not executed.

S03 façade phase 1: pass explicit selected profile and scoped requested network capability to existing platform admission seam rather than open sockets on import or from default availability. Control configuration explicitly requests qualified server transport, negative uses embedded G1-V profile without network entitlement; request remains unsupported and no handle/credit is borrowed. Use deterministic synthetic instrumented opener to assert failed admission makes zero I/O.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: check minimal and independently qualified platform façade build targets, recording resolved features and runtime call trace on import versus explicit admitted open. Independent expectation supplies default no-I/O assembly and a named qualified operation control; unapproved caller must not construct privileged host handle through public convenience API or link FFI/unsafe dependency accidentally. No implicit provider or host fallback on absent feature; discharge only attempted private admission work.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Freeze the host profile and selected features with composition before giving any consumer a platform façade. Import exposes inert API roles only; native-provider handles follow an explicit admitted operation under matching proof and target. No eligible feature or unsafe/unqualified dependency stops that construction, without host fallback or an ambient privileged handle.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A minimal façade import is inert; explicit admitted open on a frozen qualified host profile may construct only the scoped provider role requested. Absent capability, mismatched target or unqualified dependency yields no privileged handle or host fallback. Retire private assembly state without touching existing users; retry only with a separately verified current selection and qualified dependency closure.

## Master clause reconciliation R119 M36-025

[Pinned master clause M36-025](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2377-L2377) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m36-025). Reviewed-partial; design only, runtime NotRun.

Expose registered provider capabilities without embedding hardware policy in foundational core. Discovery, qualification and operational authorization are separate phases; actual hosts with differing memory/network/storage support must refuse the unsupported requirement rather than changing database meaning or selecting a hidden provider. The facade exposes no private device authority.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

For first G1-V verify that façade import is inert and only explicit scoped volatile assembly starts approved providers. Unrequested I/O, an implicit privileged handle, or construction of network/durable providers blocks the embedding release. Leave optional adapters unregistered; they require exact later profile and target proof plus separate operation authorization before being exposed.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose host facts and admitted provider roles behind the platform façade with only error/resource as direct internal edges. Composition owns explicit activation; platform must not import core, storage or server to open a service or engine on discovery. Without matching instance proof and scoped authority, return the appropriate refusal and expose no native privileged handle.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H04: Load only the selected profile's façade in the future resolved target and independently trace filesystem, process, allocation boundary and network provider initializations. Import alone cannot initialize a store or listener; an admitted explicit host operation is the positive control. Retain the actual target graph and owner trace rather than matching declaration names.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-327FCE96BFB73EF300DF-813FFB0E44 | 12 | requirement_group |
| REQ-327FCE96BFB73EF300DF-6D2BA34116 | 17 | requirement_group |
| TEST-327FCE96BFB73EF300DF-A2E94225D0 | 22 | evidence_group |
| TEST-327FCE96BFB73EF300DF-55116AEEF9 | 55 | evidence_group |
| TEST-327FCE96BFB73EF300DF-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: HostSurface exposes inspection capabilities and scoped leased adapters but no direct writable authority or retained raw handles. A safe import has no provider scans/listeners and no side effects. Compile-check: without a qualified platform role, typed introspection can describe unsupported providers, but neither constructor nor default boot can produce a filesystem operation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for platform; bind declared sibling modules (accelerator, capabilities, filesystem, memory, memory_provider, network, platform, processor, provider), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-327FCE96BFB73EF300DF-813FFB0E44, REQ-327FCE96BFB73EF300DF-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Expose host facts and admitted provider roles behind the platform façade with only error/resource as direct internal edges. Composition owns explicit activation; platform must not import core, storage or server to open a service or engine on discovery. Without matching instance proof and scoped authority, return the appropriate refusal and expose no native privileged handle.; existing IDs TEST-327FCE96BFB73EF300DF-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A minimal façade import is inert; explicit admitted open on a frozen qualified host profile may construct only the scoped provider role requested. Absent capability, mismatched target or unqualified dependency yields no privileged handle or host fallback. Retire private assembly state without touching existing users; retry only with a separately verified current selection and qualified dependency closure. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: R134-H04: Load only the selected profile's façade in the future resolved target and independently trace filesystem, process, allocation boundary and network provider initializations. Import alone cannot initialize a store or listener; an admitted explicit host operation is the positive control. Retain the actual target graph and owner trace rather than matching declaration names.; existing IDs TEST-327FCE96BFB73EF300DF-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-327FCE96BFB73EF300DF-813FFB0E44, REQ-327FCE96BFB73EF300DF-6D2BA34116 and existing verification identifiers TEST-327FCE96BFB73EF300DF-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Owned platform facade exposes qualified observation and safe scoped leased adapters without implicit device discovery or activation.

Controlling and related design paths: [platform.md](../../../docs/implementation/crates/platform.md) · [platform.contract.md](platform.contract.md) · [provider.contract.md](provider.contract.md).

### Normative behaviour and paired acceptance

**REQ-327FCE96BFB73EF300DF-R153-01.** Platform library MUST be inert at import and MUST NOT open host resources by feature discovery alone.

**TEST-327FCE96BFB73EF300DF-R153-01 (NotRun; verifies REQ-327FCE96BFB73EF300DF-R153-01).** NotRun: Use instrumented test environment and import public capability types; assert zero device/transport/filesystem open operations.

**REQ-327FCE96BFB73EF300DF-R153-02.** Platform facade MUST exclude raw or independently writable provider handles from public exports.

**TEST-327FCE96BFB73EF300DF-R153-02 (NotRun; verifies REQ-327FCE96BFB73EF300DF-R153-02).** NotRun: Compile consumer attempting to extract an unrestricted filesystem root from qualified scoped adapter; public API provides no such conversion.

### Applicability and remaining decisions

Primitive facade not storage lifecycle, transaction or profile assembly authority.

**Open before D4:** Export allowlist, build tuples and inert-import test remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `capabilities.rs`, `lib.rs`, `memory.rs`, `memory_provider.rs`, `platform.rs`, `provider.rs`. Exclude from this cell: `accelerator.rs`, `filesystem.rs`, `network.rs`, `processor.rs`. Safe standard API local memory allocation and static trusted host capability evidence only; no native linkage, physical filesystem, network or processor/accelerator selection. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [platform.md](../../../docs/implementation/crates/platform.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [capabilities.contract.md](capabilities.contract.md) · [memory.contract.md](memory.contract.md) · [memory_provider.contract.md](memory_provider.contract.md) · [platform.contract.md](platform.contract.md) · [provider.contract.md](provider.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `capabilities.rs`, `filesystem.rs`, `lib.rs`, `memory.rs`, `memory_provider.rs`, `platform.rs`, `provider.rs`. Exclude from this cell: `accelerator.rs`, `network.rs`, `processor.rs`. Role: Qualified private synthetic native filesystem interface, exact lock and barrier evidence, safe memory allocation and host capabilities; no network, accelerator or processor-specific extension. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [capabilities.contract.md](capabilities.contract.md) · [filesystem.contract.md](filesystem.contract.md) · [memory.contract.md](memory.contract.md) · [memory_provider.contract.md](memory_provider.contract.md) · [platform.contract.md](platform.contract.md) · [provider.contract.md](provider.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

PLAT0 root exposes only bounded private context selectors, parity observation/proposal and exclusive local metadata channel state. No capabilities/provider/network handles or actual device calls; platform base and protected paths remain separate.

Controlling design references: [platform.md](../../../docs/implementation/crates/platform.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [processor.contract.md](processor.contract.md) · [accelerator.contract.md](accelerator.contract.md) · [network.contract.md](network.contract.md) · [268-p010-precision-hardware-parity.md](../../../docs/implementation/268-p010-precision-hardware-parity.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).

**REQ-327FCE96BFB73EF300DF-R196-01.** PLAT0 façade MUST distinguish inspected qualification/credit from live host primitive binding.

**TEST-327FCE96BFB73EF300DF-R196-01 (NotRun; verifies REQ-327FCE96BFB73EF300DF-R196-01).** PLAT0-LIB: successful parity comparator and credit send do not open actual socket or execute kernel; no conversion to host capabilities.

**Design handoff disposition:** PLAT0-QUALIFIED-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-327FCE96BFB73EF300DF-R223-01.** D1C-ID1 selects exact seven existing source roles capabilities/filesystem/lib/memory/memory_provider/platform/provider. Filesystem exposes only synthetic private mechanics, not actual durable capability; same safe memory backing retained. Explicit incompatible feature/target refusal; no activation of network, accelerator, processor or crypto.

**TEST-327FCE96BFB73EF300DF-R223-01 (verifies REQ-327FCE96BFB73EF300DF-R223-01).** Actual selected compiler dep-info and strict tests; G1-V regression and unselected facade. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-327FCE96BFB73EF300DF-R224-01.** Existing mode3-only filesystem facade adds opaque active WAL receipt/root/WAL witnesses, original append prefix and distinct file barrier APIs. Other profile modules and dependency graph unchanged.

**TEST-327FCE96BFB73EF300DF-R224-01 (verifies REQ-327FCE96BFB73EF300DF-R224-01).** Actual native selected tests, prior G1-V and isolated profile checks, no new provider role. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-327FCE96BFB73EF300DF-R225-01.** Mode3-only facade exposes ExistingMember as independent actual retained file/name/bytes observation under original root/fence, not write or production capability; exact prefix compare remains readonly and does not mint/alter append barrier. No scope/edge/target additions.

**TEST-327FCE96BFB73EF300DF-R225-01 (verifies REQ-327FCE96BFB73EF300DF-R225-01).** Selected native tests include actual prefix match/mismatch and retained member stale fence recheck, existing G1-V unchanged. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.


## Rev226 — exact physical retirement and reinspection

**REQ-327FCE96BFB73EF300DF-R226-01.** Selected D1C-only RetiredWal export is opaque read-only physical evidence; no logical proof or append resurrection authority. Existing volatile exports/feature graph unchanged.

**TEST-327FCE96BFB73EF300DF-R226-01 (NotRun in design; verifies REQ-327FCE96BFB73EF300DF-R226-01).** Selected and G1-V independent build, test, strict Clippy; private proof compile-negative. Actual execution evidence is held separately.


## Revision 235 — Local workspace integration

The previously tested exact plat0-qualified-metadata owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides inert exact path/parity/credit facts only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.


## Revision 240 — Selected fixture read-only type surface

Only d1c-process-crash-verify exports DisposableReadParent, CapturedFixtureRead, FixtureReadTarget, FixtureReadInspection and FixtureReadMember from the existing filesystem owner. No projection into writable FixtureRoot/Fence, provider or synchronization evidence. Parent exclusively creates new disposable namespace, target capture is live-writer-bound and readback shared-lock-only. Ordinary D1C remains unchanged.

**REQ-327FCE96BFB73EF300DF-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-327FCE96BFB73EF300DF-R240-01 (NotRun in contract; actual local evidence recorded separately).** Selected exact private process target compiles; normal/default-off cannot import captured read-only exports or construct writer authority from selected observation.


## Revision 246 — distinct actual local read namespace retention

**REQ-327FCE96BFB73EF300DF-R246-RETENTION-01.** Re-export the exact move-only filesystem ReadRetention type only under existing d1c-id1. It is not a new provider, normal default/G1-V export, receipt, authorization, generic trait or writable conversion. Member drain and terminal host gate semantics remain respective owner contracts.

**TEST-327FCE96BFB73EF300DF-R246-RETENTION-01 (NotRun in contract; actual evidence separately).** Actual retained original lock excludes independent contender before and after recheck, unlock only after explicit terminal release. Foreign and successor witness, pending/queued, changed parent and anchor, restored namespace and abandonment controls; check independent charge settlement and ordinary process-crash regressions. No live provider authority.


## Revision 247 — bounded actual fresh isolated copy staging

**REQ-327FCE96BFB73EF300DF-R247-STAGING-01.** Expose concrete LocalRestoreStage under existing d1c-id1 only. No dependency, default or G1-V graph change; not a database layout, live restored reader, writable promotion, approval, policy or synthetic provider proof. Actual source selection and semantic archive verification remain their respective owners.

**TEST-327FCE96BFB73EF300DF-R247-STAGING-01 (NotRun in contract; local evidence recorded separately).** Actual isolated target writes and independent exact readback with independent contender lock; source/descendant/existing/alias target, foreign original grant, repeated ordinal, extra/missing member, same-length byte corruption and same-byte replacement, hardlink, destination and source containing parent replacement, bounded actual failed submission preserves incomplete bytes and refuses retry. No live result or promotion.


## Revision 248 — exact retained destination readback and original disposition

**REQ-327FCE96BFB73EF300DF-R248-READBACK-01.** Expose concrete LocalRestoreReadback under existing d1c-id1 alongside LocalRestoreStage; original stage borrow and private charged backing prevent premature transfer, no arbitrary readback bytes as provenance nor new writable/promotion or live reader interface. Existing default-off and normal G1-V remain unchanged.

**TEST-327FCE96BFB73EF300DF-R248-READBACK-01 (NotRun in contract; local evidence separately).** Actual two independent complete destination captures, source/destination lock contenders held until correct terminal, mutation/replaced root during replay and sticky restored bytes refusal, discard and abandonment, foreign recoverable intact tokens and terminal forfeiture ledger fence, bounded partial readback cleanup; compile-negative stage release and readback disposal while borrowed facts live. Local scoped tests do not attest semantic replay or production authority.


## Revision 249 — exact inert local no-overwrite candidate marker

**REQ-327FCE96BFB73EF300DF-R249-MARKER-01.** Re-export concrete LocalRestoreMarkerObservation only under existing d1c-id1 alongside owner LocalRestoreReadback and Stage. Exact actual independent borrowed reread bytes do not establish semantic validity, current policy, provider receipt, production CURRENT, writable open, promotion, or delayed recovery adoption. No graph or runtime feature expansion.

**TEST-327FCE96BFB73EF300DF-R249-MARKER-01 (NotRun in contract; local evidence separately).** Actual exact borrowed roster and marker reread; foreign/copied roster, preexisting marker, changed/replaced/aliased ready file, duplicate publication refusal, bounded known/possible submission failures preserve original pending/ready bytes and no retry. Real isolated process exit after partial pending write, pending sync, two-name hard link, own pending removal, prior to final observation; inspect exact names, inode link counts, bytes and source preservation without successor adoption. Compile-negative marker observation cannot survive readback. No production authority.


## Revision 250 — actual isolated selected-only read-only scratch layout

**REQ-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01.** Export concrete ReadonlyRestoreLayout, RestoreLayoutMember and RestoreLayoutName under existing d1c-id1 only; no new graph/default/runtime selector, no conversion to writer FixtureRoot/Fence/Native ordinary open. Native selected fixture owner derives/verifies exact selected-only semantic physical names and bytes; Platform proof only actual independent local copy and original locks, not production or old-writer exclusion. Existing marker observation now consumes exact original semantic input identity but remains diagnostic.

**TEST-327FCE96BFB73EF300DF-R250-READONLY-SHAPE-01 (NotRun in contract; scoped local evidence separately).** Actual same original source/target lock contention and independent twice readback; selected parity only, fresh source/descendant/existing/alias and duplicate/root roster refusal, changed/replaced target, extra opposite slot, hardlink, containing parent/anchor replacement, foreign return and matched release, bounded real incomplete stage preservation and no adopter. Compile-negative writer conversion and source release while target borrowed. Exact originating marker input pointer vs equal detached copy refusal. No ordinary public writable/restore authority.


## Revision 251 — actual detached private archive source custody

**REQ-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01.** Re-export concrete DetachedArchiveFixture only under existing default-off d1c-id1. Existing ReadonlyRestoreLayout retains private actual archive source or prior original Fence source; no external trait, package, direct dependency, ordinary writable root/open, public release or production archive provider. Archive semantic expected digest/roster and replay remain respective owners.

**TEST-327FCE96BFB73EF300DF-R251-DETACHED-ARCHIVE-01 (NotRun in contract; scoped actual evidence separately).** Real detached archive no live database, actual mode and independent raw backing, source/target lock contenders and twice independent target reads; source/descendant/existing and equal detached slices refuse; actual same-length corrupt/restore, same-content replacement, root alias, hardlink, foreign source/target return and checked matching disposition; bounded failed source creation preserves bytes without adopter. Compile-negative ordinary writer conversion and source release with target active. Prior marker and selected-layout actual process controllers regressions retained.


## Revision 252 — selected local independent authority journal mechanics

**REQ-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01.** Export concrete AuthorityEndpoint, LocalAuthorityJournal and LocalAuthorityGuard only under explicit default-off relocation-authority-fixture. Old ordinary D1C, G1-V and default do not expose authority APIs. Endpoint local root projection no production identity; actual typed Registry transition and Native effect mediation own respective semantics. No production writer admission or provider qualification.

**TEST-327FCE96BFB73EF300DF-R252-AUTHORITY-JOURNAL-01 (NotRun in contract; local actual evidence separately).** Explicit selected default-off ordinary profile boundaries, distinct actual endpoint/third-root identities, full predecessor/generation comparison, actual competing lock, stale/wrong equal generation, torn/pending/foreign and same-byte original/predecessor replacement, removed latest/root/endpoint refusal. Trusted-parent exact retained original journal process controller performs independent actual contender and child interruptions with partial pending, complete synced pending, dual names, synced no-pending before observation, and lost reply after current exact record verified; parent resolves exact complete original next and refuses stale/wrong predecessor, incomplete earlier states. Controller and private child ignored ordinary enumeration, controller explicitly serial. No production authority or power-loss claim.

## Revision 253 — selected historical journal witness export

**REQ-327FCE96BFB73EF300DF-R253-HISTORICAL-JOURNAL-01.** Export opaque LocalAuthorityWitness only under existing default-off relocation-authority-fixture; no feature or dependency changes. Exact full original physical envelope/descriptor witness borrows the original live journal. Historical resolution yields inert local observation only under the actual current process lock and does not mint a current guard, typed original operation result, receipt, permission, provider, writer or production authority. Semantic operation identity and phase remain their respective owners.

**TEST-327FCE96BFB73EF300DF-R253-HISTORICAL-JOURNAL-01 (NotRun in contract; local execution evidence separately).** Complete original/descendant chain and historical witness comparison, actual independent process successor with lost reply, contention, coordinated same-byte intermediate replacement and repaired descendant predecessor refusal; compile-negative current guard conversion, strict selected-feature tests/Clippy and unchanged ordinary profiles.

## Revision 254 — selected local dual-endpoint exclusion scope

**REQ-327FCE96BFB73EF300DF-R254-QUIESCENCE-01.** Export opaque LocalAuthorityQuiescence only under existing default-off relocation-authority-fixture. Borrow exact current mutable LocalAuthorityGuard and hold both original actual endpoint anchors; no semantic phase inference, writable endpoint conversion, prior effect settlement, production no-writer proof or target writer activation. Preserve all prior profiles and owner boundaries; internal-directory identity roster strengthens original endpoint custody.

**TEST-327FCE96BFB73EF300DF-R254-QUIESCENCE-01 (NotRun in contract; execution evidence separately).** Exact original dual-anchor lock exclusion under actual third-root journal lock, partial lock failure release, changed internal-directory refusal and sticky scope failure, actual independent higher-generation child lost-reply completion and original retained historical record observation; compile-negative writer conversion and profile strict Clippy.

## Revision 255 — selected exact original physical closed-cut scope

**REQ-327FCE96BFB73EF300DF-R255-CLOSED-CUT-01.** Export LocalAuthorityClosedCut only under existing default-off relocation-authority-fixture. Borrow exact mutable original LocalAuthorityQuiescence and two independent expected physical rosters, retain original read-only members, compare complete actual physical names/bytes/identities before and after opaque append. Not semantic transaction closure, host drain, externally qualified authority or target writer activation; no new dependency or feature.

**TEST-327FCE96BFB73EF300DF-R255-CLOSED-CUT-01 (NotRun in contract; execution evidence separately).** Actual nonempty exact source and target member roster and original held descriptor comparison, changed or replaced member and extra/omitted name refusal; real independent child higher-generation closed-cut lost reply and surviving parent exact original member identity, compile-negative conversion and strict selected profile Clippy.

## Revision 256 — selected independently retained original source witness

**REQ-327FCE96BFB73EF300DF-R256-ORIGINAL-SOURCE-01.** Export LocalAuthoritySourceWitness only under existing default-off relocation-authority-fixture. Original full physical roster/descriptor witness survives consuming prior local fence unlock without borrowing it, permits only exact current original source byte/identity comparison under original authority journal and actual source lock or dual-endpoint quiescence. Existing process-crash selected inspection adds exact prior WAL object identity comparison under actual captured shared read lock. Neither scope attests semantic drain, durable authority, historical writer generation equivalence, production permanent exclusion or target writer. No new dependency or default feature.

**TEST-327FCE96BFB73EF300DF-R256-ORIGINAL-SOURCE-01 (NotRun in contract; executed evidence separately).** Real retained original cut before checked unlock, current exact guard after later record and independent process lost reply, original physical replacement refusal, actual captured shared inspection matches prior WAL object and refuses wrong/absent/replaced member, compile-negative writer conversion and selected strict Clippy.

## Revision 258 — selected complete read-only captured roster and exclusive observation

**REQ-327FCE96BFB73EF300DF-R258-EXACT-EXCLUSIVE-01.** The existing selected d1c-process-crash-verify CapturedFixtureRead/FixtureReadInspection export now supports explicitly acquired actual original exclusive read-only observation in addition to shared (supersedes earlier shared-only observation wording for this selected profile). Exact captured present/absent roster and explicit consuming checked read-lock release remain local read-only operations. No new export type, dependency or feature; no arbitrary path adoption, writer conversion, permanent exclusion or semantic/production admission. Ordinary D1C unchanged.

**TEST-327FCE96BFB73EF300DF-R258-EXACT-EXCLUSIVE-01 (NotRun in contract; execution evidence separately).** Actual exact original captured roster under both genuine shared and exclusive read-only custody, original checked releases and contender refusals, actual independent process exit/reacquire and same-byte member replacement refusal, compile-negative Fence conversion and selected strict Clippy.

## Revision 259 — selected exact private exclusive candidate custody export

**REQ-327FCE96BFB73EF300DF-R259-PRIVATE-CUSTODY-01.** Export FixtureAppendEvidence and move-only FixtureAppendCustody only under existing default-off d1c-process-crash-verify; independent exact current captured physical byte/roster and original retained Resource backing comparison under same actual exclusive observation. Inert private S5 prerequisite only; no writer, raw descriptor, append/barrier, claim adoption, production external authority or terminal publication. Ordinary D1C remains unchanged.

**TEST-327FCE96BFB73EF300DF-R259-PRIVATE-CUSTODY-01 (NotRun in contract; execution evidence separately).** Genuine exclusive consuming qualification, exact original moved Resource backing, shared/prefix/sibling/physical replacement refusal, actual independent child lock contention and original process exit/reacquire, checked disposal and compile-negative writer conversion; selected strict Clippy.

## Revision 260 — separately selected exact private physical append types

**REQ-327FCE96BFB73EF300DF-R260-PRIVATE-APPEND-01.** Export FixturePrivateWritableCustody, FixturePrivateAppendSelection and FixturePrivateWalAppend only under separate default-off private-staging-dispatch-fixture, inheriting exact prior process verification. Consume actual original exclusive read custody without unlock, only same original existing WAL inode, one exact nonoverlapping prepared suffix, separate actual same-FD file sync and independent actual readback/recheck. Projected Native owner coordinates are inert binding, not semantic authorization. No ordinary Fence/ActiveWal/raw File, generic IO, production authority, old runtime identity reuse or public receipt.

**TEST-327FCE96BFB73EF300DF-R260-PRIVATE-APPEND-01 (NotRun in contract; actual evidence separately).** Exact actual same-inode no-change adoption, selected exact suffix and separate barrier/full actual readback, wrong/overlap/repeated/partial/unknown and actual selected child interruption controls, compile-negative ordinary writer conversion; preserve previous selectors and strict Clippy.

## Revision 261 — selected exact confirmed postappend retirement witness

**REQ-327FCE96BFB73EF300DF-R261-POSTAPPEND-WITNESS-01.** Export FixturePrivatePostAppendWitness only under separate default-off private-staging-row-recovery-fixture; preserve exact original independently observed actual postimage backing, original captured physical member identities and immutable non-WAL readbacks, old checked owner disposal and independently re-acquired actual exclusive physical observation. No moving old writer into new scope, no ordinary provider or public authority. Explicit unresolved disposal never confirms retirement.

**TEST-327FCE96BFB73EF300DF-R261-POSTAPPEND-WITNESS-01 (NotRun in contract; separate actual execution evidence).** Actual original selected write/barrier/readback, retained original image/custody, exact checked physical retirement and separate fresh exclusive, equal backing substitute/refused release and actual process exit/replacement controls; compile-negative writer conversion and profile strict Clippy.

## Revision 262 — selected held fresh physical successor observation

**REQ-327FCE96BFB73EF300DF-R262-HELD-SUCCESSOR-01.** Export FixturePrivateSuccessorObservation only under separate default-off private-staging-plan-disposition-fixture. Consuming exact original retired witness and independently acquired exclusive observation retains current actual separately read WAL bytes, complete original physical roster and actual exclusive anchor through typed owner verification; selected current check/checked dependent disposal before unlock. No new writable API, effect, ordinary Fence, semantic authority, old-writer permanent exclusion or public outcome.

**TEST-327FCE96BFB73EF300DF-R262-HELD-SUCCESSOR-01 (NotRun in contract; actual evidence separately).** Actual separate fresh WAL backing, concurrent reader/writer and child process contention, hostile same-byte original member replacement/sticky mutation, checked disposal, compile-negative writable conversion, unchanged previous profile and strict Clippy.

## Revision 263 — selected exact next private physical owner transfer

**REQ-327FCE96BFB73EF300DF-R263-NEXT-OWNER-01.** Export opaque FixturePrivateNextCustody only under separate default-off private-staging-next-owner-fixture. Consume held original fresh physical observation, verify exact actual full original same-inode postimage and intact immutable roster, bind exact independently qualified next owner coordinates while retaining same exclusive read-only lock. No ordinary writable FD, second append, effect, semantic permit or production authority.

**TEST-327FCE96BFB73EF300DF-R263-NEXT-OWNER-01 (NotRun in contract; actual evidence separately).** Actual next-owner transfer with same lock/nonoverlap, old/foreign/overlap coordinates refusal, physical changes sticky, real independent process contender after transfer, checked disposal, prior profiles and compile-negative writer conversion.

**REQ-327FCE96BFB73EF300DF-R263-NEXT-OWNER-02.** Explicit selected unresolved physical disposal after dependent typed-owner failure cannot qualify successful retirement even when all physical resources and lock dispose successfully. No resubmission or new ordinary authority.

## Revision 264 — selected next private physical append scope

**REQ-327FCE96BFB73EF300DF-R264-NEXT-APPEND-01.** Export move-only FixturePrivateNextWalAppend only under separate default-off private-staging-next-dispatch-fixture. Consume exact held next custody into exact same original WAL inode private writable descriptor, one selected immutable nonoverlapping suffix, actual separate same-FD sync and independent actual returned backing recheck. Explicit checked/unresolved disposition without semantic authority, no ordinary writer/raw FD or subsequent generic effect.

**TEST-327FCE96BFB73EF300DF-R264-NEXT-APPEND-01 (NotRun in contract; actual evidence separately).** Actual exact second suffix, checked no-submit and unknown failure controls, independent same-FD barrier/readback and exact backing, four actual child exits and independent lock contender, prior scopes and strict Clippy, compile-negative ordinary writer.
