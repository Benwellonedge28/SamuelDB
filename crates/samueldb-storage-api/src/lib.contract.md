---
document_id: "SDB-DOC-046EE5B2C082AB25F41C"
title: "Rust contract: crates/samueldb-storage-api/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 15
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-api/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-storage-api/src/lib.contract.md"
implementation_path: "crates/samueldb-storage-api/src/lib.rs"
parent_contract: "docs/implementation/crates/storage-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-046EE5B2C082AB25F41C-813FFB0E44","REQ-046EE5B2C082AB25F41C-6D2BA34116","REQ-046EE5B2C082AB25F41C-R150-01","REQ-046EE5B2C082AB25F41C-R150-02","REQ-046EE5B2C082AB25F41C-R162-01","REQ-046EE5B2C082AB25F41C-R223-01","REQ-046EE5B2C082AB25F41C-R224-01","REQ-046EE5B2C082AB25F41C-R226-01","REQ-046EE5B2C082AB25F41C-R227-01","REQ-046EE5B2C082AB25F41C-R227-02","REQ-046EE5B2C082AB25F41C-R227-REOPEN-01","REQ-046EE5B2C082AB25F41C-R228-01","REQ-046EE5B2C082AB25F41C-R229-01","REQ-046EE5B2C082AB25F41C-R241-01","REQ-046EE5B2C082AB25F41C-R243-HISTORY-01","REQ-046EE5B2C082AB25F41C-R246-01"]
test_ids: ["TEST-046EE5B2C082AB25F41C-A2E94225D0","TEST-046EE5B2C082AB25F41C-1559B87472","TEST-046EE5B2C082AB25F41C-988B5DEC8E","TEST-046EE5B2C082AB25F41C-R150-01","TEST-046EE5B2C082AB25F41C-R150-02","TEST-046EE5B2C082AB25F41C-R162-01","TEST-046EE5B2C082AB25F41C-R223-01","TEST-046EE5B2C082AB25F41C-R224-01","TEST-046EE5B2C082AB25F41C-R226-01","TEST-046EE5B2C082AB25F41C-R227-01","TEST-046EE5B2C082AB25F41C-R227-02","TEST-046EE5B2C082AB25F41C-R227-REOPEN-01","TEST-046EE5B2C082AB25F41C-R228-01","TEST-046EE5B2C082AB25F41C-R229-01","TEST-046EE5B2C082AB25F41C-R241-01","TEST-046EE5B2C082AB25F41C-R243-HISTORY-01","TEST-046EE5B2C082AB25F41C-R246-01"]
referenced_requirement_ids: ["F03","F09","F49","F79","P099"]
prior_document_sha256: "5a81a4cceb13368dab178354284952cf57a786bfe8ebe75cad5283d182ef6886"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "553b579ca9650aa17fc0e47a7732f0319ccb3890485387a0b723d172107cc1ae"
paired_requirement_tests: [{"requirement":"REQ-046EE5B2C082AB25F41C-R150-01","test":"TEST-046EE5B2C082AB25F41C-R150-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R150-02","test":"TEST-046EE5B2C082AB25F41C-R150-02","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R162-01","test":"TEST-046EE5B2C082AB25F41C-R162-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R223-01","test":"TEST-046EE5B2C082AB25F41C-R223-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R224-01","test":"TEST-046EE5B2C082AB25F41C-R224-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R226-01","test":"TEST-046EE5B2C082AB25F41C-R226-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R227-01","test":"TEST-046EE5B2C082AB25F41C-R227-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R227-02","test":"TEST-046EE5B2C082AB25F41C-R227-02","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R227-REOPEN-01","test":"TEST-046EE5B2C082AB25F41C-R227-REOPEN-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R228-01","test":"TEST-046EE5B2C082AB25F41C-R228-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R229-01","test":"TEST-046EE5B2C082AB25F41C-R229-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R241-01","test":"TEST-046EE5B2C082AB25F41C-R241-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R243-HISTORY-01","test":"TEST-046EE5B2C082AB25F41C-R243-HISTORY-01","status":"NotRun"},{"requirement":"REQ-046EE5B2C082AB25F41C-R246-01","test":"TEST-046EE5B2C082AB25F41C-R246-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-api/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-api/src/lib.rs` · **Owner:** [storage-api authority](../../../docs/implementation/crates/storage-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F09](../../../docs/implementation/features/F09.md), [F49](../../../docs/implementation/features/F49.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the storage-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for storage-api; bind declared sibling modules (batch, capability, config, engine, error, instance, iterator, media_profile, transaction), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

The public StorePort surface must distinguish decoded request parameters from evidence minted by successful qualification; fence, staged-object and barrier-proof values have no public unchecked constructor or conversion. A plugin may report capability evidence through the qualification interface, not re-export a path or descriptor as proof. Compile-fail fixture: an ordinary caller cannot construct a barrier from a generation integer and use it as durable evidence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-001), [M12-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-002).

Engine-owned storage authority: the native provider owns stable object identity and conditional physical publication, and the transaction coordinator owns logical decisions. Native Safe Rust provider qualification must run without a delegated SQL/database service or provider-generated commit receipt. An object transport may persist bytes only under a separately qualified profile; an available third-party database cannot be used as a fallback authority when the native provider refuses a write.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StorePort exports typed stage, read and barrier interfaces without exposing provider internals or allowing arbitrary proof construction. Check required role/input types at operation admission and retain underlying reservation until owner completion. Fixture compile-time caller can describe an intended byte range but cannot turn that description into proof of durable completion or qualified writer ownership.

## Paired interface R092 · P03

[Integration rule P03](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#p03) · [Counterpart](../../../crates/samueldb-storage-btree/src/lib.contract.md).

P03 common boundary to storage-btree/src/lib: expose qualified storage-port operations accepting opaque provider-issued root/context and separate writer evidence; classify stage and barrier evidence independently of any logical decision. Container construction or trait selection alone cannot mint runtime qualification. Release candidate port acquisition on failed proof. Fixture public consumer can carry an opaque PageRoot reference via qualified B-tree port but cannot use decoded PageId to invoke writer publication.

## Implementation acceptance R096-STORAGE-13

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NO-PROOF-COERCION: compile/profile fixture has distinct requested fence/transfer descriptors, scoped verified provider barriers and logical authority result types. Ordinary callers may construct request but cannot manufacture either proof by conversion, trait import or unchecked deserialization. Probe failed grant before I/O; no side effect and owned request resources returned. Existing admitted proof path still requires exact instance and operation scope.

## End-to-end schedule R101-S04-1

[Implementation schedule S04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s04) · [Step 2](../../../crates/samueldb-storage-memory/src/lib.contract.md#end-to-end-schedule-r101-s04-2) · [Step 3](../../../crates/samueldb-storage-lsm/src/lib.contract.md#end-to-end-schedule-r101-s04-3). Documentary acceptance only; not executed.

S04 explicit capability request, phase 1: through qualified StorePort request one named profile and exact durability semantics before any effect. Fixture asks for durable behavior from only available G1-V implementation; no provider substitution based on capability flags or generic ports. Control independently qualifies its own chosen profile. Refusal returns bounded candidate admission resources without opening writes.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: under enabled storage-api target record request-versus-qualified-proof type boundaries and runtime provider hit counts for refusals. Negative external caller cannot create trusted barrier from ordinary extent metadata; independently assert no mutable operation on actual failed call. Actor can describe intended bytes without minting durability. Release owned candidate grant without invalidating another caller's published/read reference.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: define the scoped port and evidence vocabulary after core identity, error and resource ownership contracts are available, before either memory or native providers implement it. Export operation requests separately from owner-issued qualified proofs; provider qualification and logical decisions remain with callers and owners. Do not import any concrete provider, transaction coordinator or WAL into this crate, and block a profile when evidence cannot represent its mandatory semantics.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: ordinary request fields can represent desired scope, range and fence without minting owner-qualified barrier, stage or admission evidence. Unqualified proof request refuses before mutable operation and unwinds its own grant; admitted valid port remains scoped to named instance. Retry requires acquiring actual upstream qualification and cannot pick other provider from type availability or import/open shortcut.

## Master clause reconciliation R119 M12-001

[Pinned master clause M12-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L607-L607) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m12-001). Reviewed-partial; design only, runtime NotRun.

Qualify the first-party storage seam with a build and operation closure in which no external database service or database-provider dependency participates in physical allocation, selected-root resolution or acknowledgement. A test fake may script the declared StoragePort contract but cannot satisfy implementation qualification. Native Rust authority remains with identified first-party owners; absence of qualifying provider must be explicit refusal, not a hidden default backend.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: the generic StoragePort surface is usable for explicitly qualified G1-V or synthetic D1C only after exact scoped proof owners and operation classes are bound. Public data requests or compiled features cannot create writer/barrier proofs. Keep stronger operation disabled if owner evidence is missing; requalify current provider/instance and named guarantee before dispatch, without switching mode or route implicitly.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: public StoragePort vocabulary uses approved core/encoding/resource/error dependencies only; actual backend qualification is evidence supplied by owning provider. Do not add native, platform or transaction imports to fabricate writer, barrier or committed result access. If mandatory proof does not fit existing interface, stop profile admission and leave route unchanged rather than leak concrete handles.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet NO-FORGED-BARRIER-PORT, NotRun: consumer may construct ordinary bounded write request but must be unable to supply externally fabricated qualified proof to an operation requiring owning provider evidence. Independent scoped control records proper StoragePort acquisition and matched exact barrier. Reviewer retains planned compile-negative and dynamic refused path with zero mutable effects and no direct concrete backend imports or logical result coercion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-storage-api/src/lib.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-046EE5B2C082AB25F41C-813FFB0E44 | 12 | requirement_group |
| REQ-046EE5B2C082AB25F41C-6D2BA34116 | 17 | requirement_group |
| TEST-046EE5B2C082AB25F41C-A2E94225D0 | 22 | evidence_group |
| TEST-046EE5B2C082AB25F41C-1559B87472 | 61 | evidence_group |
| TEST-046EE5B2C082AB25F41C-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Reviewed public façade binds declared storage API sibling modules and narrow opaque provider contract shapes: StorePort, WriterFence, ReadRange, StagedObject, ProviderBarrier. Contract types describe admitted operations and owner-provided evidence, separating inactive descriptions from qualified handles/proofs. Provider handles are injected, not built-ins.

Controlling and related design paths: [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [351-r052-native-physical-evidence.md](../../../docs/implementation/351-r052-native-physical-evidence.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [capability.contract.md](capability.contract.md) · [engine.contract.md](engine.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired verification

**REQ-046EE5B2C082AB25F41C-R150-01.** MUST enforce candidate direct dependency ceiling core/encoding/resource/error and bind only declared sibling modules and explicitly reviewed exports. No concrete backend, platform, transaction, composition, testkit or runtime policy dependency to satisfy a missing role; importing or constructing declarative range/profile metadata cannot open, write or select anything.

**TEST-046EE5B2C082AB25F41C-R150-01 (NotRun; verifies REQ-046EE5B2C082AB25F41C-R150-01).** Review minimum root’s resolved features and normal/dev/build edges after implementation; inject optional storage-memory or native dependency under façade feature and require rejection prior to qualified compile. Import ReadRange under allowed minimal tuple; no provider open, grants or root publication occur; actual source absent remains Blocked.

**REQ-046EE5B2C082AB25F41C-R150-02.** MUST ensure requester can form an intended operation descriptor only, never manufacture WriterFence, qualified provider barrier or terminal visibility by public unchecked construction; expose typed stage/read/barrier distinctions. G1-V façade supplies only qualified volatile classes and unsupported durable role returns explicit refusal.

**TEST-046EE5B2C082AB25F41C-R150-02 (NotRun; verifies REQ-046EE5B2C082AB25F41C-R150-02).** Compile-negative synthetic caller attempts to assert trusted durable barrier from equal in-memory bytes/object hash and fabricated epoch; sealed qualification unavailable, no receipt. Positive qualified volatile injected route admits intended range and gets scoped volatile evidence, verified independently from actual owner publication.

### Applicability and open decisions

Public API is consumer-independent. No storage format layout, host implementation, engine lifecycle or logical receipt owner; imported data types and profile evidence retain parent authorities.

**Open before D4:** Actual Rust export visibility, evidence sealing and frozen manifest/target closure require compilation. No ABI or new format ID allocated.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `batch.rs`, `capability.rs`, `config.rs`, `engine.rs`, `error.rs`, `instance.rs`, `iterator.rs`, `lib.rs`, `transaction.rs`. Exclude from this cell: `media_profile.rs`. Opaque VolatileStorePort and associated read/write/prepared tokens, admitted local capability/config, error, instance and iterator roles; batch.rs selected only for its approved volatile PreparedRootPayload typed physical inventory and extent checks; no durable media, durable batch or physical provider configuration beyond local. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun. The existing storage-api→encoding selected edge may expose only the encoding-owner narrow typed codec interface identified by the Rev157 ports reconciliation. Physical StorePort and provider do not interpret typed values, execute model rules or take codec ownership.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [storage-api.md](../../../docs/implementation/crates/storage-api.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [capability.contract.md](capability.contract.md) · [config.contract.md](config.contract.md) · [engine.contract.md](engine.contract.md) · [error.contract.md](error.contract.md) · [instance.contract.md](instance.contract.md) · [iterator.contract.md](iterator.contract.md) · [transaction.contract.md](transaction.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `batch.rs`, `capability.rs`, `config.rs`, `engine.rs`, `error.rs`, `instance.rs`, `iterator.rs`, `lib.rs`, `media_profile.rs`, `transaction.rs`. Exclude from this cell: none within this src owner tree. Role: Distinct physical native ports with qualified media evidence, checked address/range and exact fence/custody; no logical reservation/terminal outcome authority. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [batch.contract.md](batch.contract.md) · [capability.contract.md](capability.contract.md) · [config.contract.md](config.contract.md) · [engine.contract.md](engine.contract.md) · [error.contract.md](error.contract.md) · [instance.contract.md](instance.contract.md) · [iterator.contract.md](iterator.contract.md) · [media_profile.contract.md](media_profile.contract.md) · [transaction.contract.md](transaction.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Archive-id1 retains the exact ten selected mode3 storage-api modules. Through existing storage-api→encoding, narrowly forward the same encoding-owner StructuralDigest and closed archive domain role identities and their checked methods, not new wrapper logic or independent SHA state. Qualified archive owner can begin/update/finish a private bound stream under the original owned checked grant and exact authorized ranges; no unchecked constructor/state clone, partial digest, arbitrary domain, or raw ungranted provider buffer. The backup owner assembles exact ordered preimages and validates complete member closure, never imports encoding directly. Expose separate archive physical role from engine.contract, alongside mode3 normal ports; this cannot construct a writable DB from archived bytes. Mode3 nonarchive and G1-V selections unchanged, no new module/edge.

Controlling design references: [engine.contract.md](engine.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md) · [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md).

**REQ-046EE5B2C082AB25F41C-R162-01.** Storage-api MUST forward original encoding owner digest roles through the existing edge and distinguish archive physical bytes from durable database authority.

**TEST-046EE5B2C082AB25F41C-R162-01 (NotRun; verifies REQ-046EE5B2C082AB25F41C-R162-01).** NotRun: compile the separate backup cell using forwarded roles and no backup→encoding dependency; compare independent B1 bundle digest, reject arbitrary domain or stale scope, and never create writable EnginePort or duplicate SHA implementation.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — exact D1C physical interface prerequisite

**REQ-046EE5B2C082AB25F41C-R223-01.** Facade selects the precise mode3 existing physical port and inert media/extent carriers, exposes owner Encoding F1 structural functions, no volatile port exports in D1C-only selection. No WAL parse or terminal receipt.

**TEST-046EE5B2C082AB25F41C-R223-01 (NotRun in documentary design; verifies REQ-046EE5B2C082AB25F41C-R223-01).** Compile isolated d1c-id1, check exact ten module names and prior G1-V regression; ensure no raw positive PhysicalStage constructor.

Actual selected local evidence in separate register. No operational StorageNative provider, actual durable transaction or power-loss qualification is asserted.


## Rev224 — shared durable owner handoff

**REQ-046EE5B2C082AB25F41C-R224-01.** Reexport the existing opaque D1C Core identity and attempt types through existing Storage API edge so native owner can compare same instance and original attempt lineage without a direct Core dependency. No raw authority constructor.

**TEST-046EE5B2C082AB25F41C-R224-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R224-01).** Compile exact native dependency graph; refuse foreign original/instance or unrelated receipt, no new Core direct edge on native owner. Actual independent local verification in separate register. No production storage qualification.

The exact selected D1C structural CV1 atom helpers are also forwarded from Encoding through the existing Storage API dependency for checkpoint/recovery owners; no direct extra edge or duplicate wire grammar.


## Rev226 — canonical durable create bytes

**REQ-046EE5B2C082AB25F41C-R226-01.** Forward selected Encoding canonical helpers and initial D1C create descriptor/preimage encode/verify role over existing Storage API → Encoding edge. Storage owns neither canonical wire semantics nor allocation, digest authority, logical publication or readiness.

**TEST-046EE5B2C082AB25F41C-R226-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R226-01).** Compile exact unchanged normal edges; independent transaction owner handoff verifies raw ID1 vectors, nested exact mismatch and resource refusal; no new Storage API authority. Actual selected local evidence in separate register. No production qualification.


## Rev227 — exact borrowed durable descriptor and typed record verification

**REQ-046EE5B2C082AB25F41C-R227-01.** Forward only Encoding owner borrowed descriptor projection, fields, exact key/row and original create decoder through existing selected StorageAPI dependency. StorageAPI owns no semantic wire codec, typed data install, logical authority, result receipt, namespace or catalog mutation.

**TEST-046EE5B2C082AB25F41C-R227-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R227-01).** Verify selected exact crate graph and existing profiles; independently linked consumers use the same exact codec and no invented dependency. Actual scoped local evidence in separate register. No production qualification.


## Rev227 — original durable host identity and post-barrier reinspection

**REQ-046EE5B2C082AB25F41C-R227-02.** Expose narrow Core host/instance identity, DurableOpenPermit and DurableScope through existing StorageApi edge under selected D1C-ID1 only, to permit independently retained host-root projection. No new dependency or caller raw authority.

**TEST-046EE5B2C082AB25F41C-R227-02 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R227-02).** Exact direct graph / default-off / selected build and preexisting profiles verified. Actual execution evidence is recorded separately.


## Rev227 — provider-borrowed reopened comparison

**REQ-046EE5B2C082AB25F41C-R227-REOPEN-01.** Export ReopenedMaterialization only under d1c-id1 using existing storage-api dependencies; no direct dependency or native authority constructor.

**TEST-046EE5B2C082AB25F41C-R227-REOPEN-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R227-REOPEN-01).** Selected native/recovery linked tests and default-off; prior feature graph stays isolated. Scoped runtime evidence archived separately.


## Rev228 — exact row-only durable request codec

**REQ-046EE5B2C082AB25F41C-R228-01.** Forward selected Encoding row-only exact request codec and inert row mutation/effect, descriptor binding and cursor types through existing Storage API dependency. Neither raw descriptor labels nor request digest qualifies provider, actual row visibility/version, transaction retry/outcome, logical publication or receipt. Actual row-only outcomes require separately reviewed nonallocation ledger semantics.

**TEST-046EE5B2C082AB25F41C-R228-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R228-01).** Compile exact unchanged direct edges, actual selected Doc74 V8/V9 golden and invalid sequence semantics, prior profiles unchanged. Actual scoped local evidence in separate register. No production qualification.


## Rev229 — selected typed durable value bridge

**REQ-046EE5B2C082AB25F41C-R229-01.** Forward selected Encoding-owned typed key/KV/row bridge and private charged decoded row/field carriers over the existing StorageAPI→Encoding edge. No duplicate codec or data mutation/visibility/authorization; moving owner-qualified values and publication remains with actual Model/Transaction.

**TEST-046EE5B2C082AB25F41C-R229-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R229-01).** Compile exact graph, use equivalent Doc74 typed value byte vectors and strict refusal/budget controls; prior profiles unchanged. Actual scoped local evidence in separate register. No production qualification.


## Revision 241 — Neutral historical fixture exports

**REQ-046EE5B2C082AB25F41C-R241-01.** Only history-point-fixture exports HistoricalFixtureBinding, HistoryDescriptorInput, HistoryPointInput, HistoryReportedPoint, HistoryDescriptorFixture, HistoricalReadFixture, HistoricalPointFactFixture, HistoryPointKind and HistoricalFixtureCompletion. These are concrete borrowed diagnostic evidence, never Core HistoryCommitAttempt, Security permit, retained source pin, actual provider point proof, HistoryDrainWitness or public ordinary result. No trait or raw positive authority constructor.

**TEST-046EE5B2C082AB25F41C-R241-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R241-01).** Selected tests verify private constructors, moved fact and directly borrowed view lifetime rejection; ordinary builds do not export these fixture names. The host can compare original actual Recovery projected facts from independently checked genesis B1/H1 only inside a separately selected detached fixture; no authority transfer.

Actual selected local evidence is maintained separately; production historical qualification and CI admission remain held.


## Revision 243 — Neutral original marker export

**REQ-046EE5B2C082AB25F41C-R243-HISTORY-01.** Export HistoricalFixtureOrigin only under existing history-point-fixture; inert marker with no authority or proof conversion. Concrete source owner keeps marker private; an independent caller can construct its own fixture marker, never impersonate retained source. No new edge.

**TEST-046EE5B2C082AB25F41C-R243-HISTORY-01 (NotRun as full design evidence; verifies REQ-046EE5B2C082AB25F41C-R243-HISTORY-01).** Exact selected build, tests and compile-negative private constructor. Prior profile compatibility retains older unbound diagnostics.

Actual selected diagnostic evidence is separate; production source, policy and release qualification remain held.


## Revision 246 — Exact postterminal permit reexport

**REQ-046EE5B2C082AB25F41C-R246-01.** Under historical-diagnostic-drain-fixture only, reexport Core-owned HistoryFixtureRetentionRelease unchanged; no local mint, synthetic attestation, new authority or direct cross-owner dependency. Native uses this precise opaque type to validate exact independent retention accounting charge before local physical unlock; Core owns one-shot postterminal dispatch and final accounting completion.

**TEST-046EE5B2C082AB25F41C-R246-01 (NotRun in design; verifies REQ-046EE5B2C082AB25F41C-R246-01).** Actual selected host passes opaque Core postterminal permit to concrete Native retained owner, exact marker settlement after checked release; forged permit compile-negative and preterminal/foreign controls refuse. Scoped local actual evidence recorded separately.


## Revision 252 — Inert selected relocation record reexports

Only under relocation-authority-fixture, reexport the existing Core projections RelocationRecord, RelocationPhase, RelocationEndpoint, RelocationRoot, RelocationWriter and RelocationStore. These canonical typed Registry record shapes do not mint physical authority or qualify a writer, new incarnation, restart, or transfer. Native selected provider must bind actual independent journal guard and real original root/object/attempt separately. No direct Registry dependency.

## Rev260 opaque selected Core dispatch permit reexport

Reexport exact existing Core PrivateDispatchPermit, PrivateDispatchPhase and PrivateStageCommitCoordinates only under the new private-staging-dispatch-fixture. No wrapper, caller bool, permit construction, grant/claim/ordinary writer authority or direct dependency addition. Existing D1C exports unchanged. Doc79 CONT-02/04/06.

## Rev261 selected Core post-stage identity reexports

Under `private-staging-row-recovery-fixture` only, forward the actual opaque Core `PrivatePostStagePermit`, its phase and inert typed row commit coordinates. The original dispatch permit is not current after its callback; this separate Recovery or Retirement permit, including its current owner/Registry state, is never reconstructed by StorageAPI. No authority or effect is inferred from raw commit coordinates.

## Rev262 exact selected private plan disposition permit

Under `private-staging-plan-disposition-fixture` only, forward actual opaque `PrivatePlanDispositionPermit` from Core. The permit binds the current retired row owner and exact reviewed original basis, not a new writer or another operation. StorageAPI does not mint a permit or transfer old authorization.

## Rev263 actual new owner permit identity reexport

Under the distinct selected next-owner fixture only, forward the actual opaque Core `PrivateNextOwnerPermit`. It binds new independently qualified runtime lease and exact unsubmitted typed operation against the original create and preceding committed row; raw identity/ordinal or record alone conveys no authority. StorageAPI neither invents the new permit nor transfers prior rights.

## Rev264 exact fresh next dispatch permit reexports

Forward opaque `PrivateNextDispatchPermit` and its distinct Prepared/DispatchPending phase only under the new selected next-dispatch fixture. The previous selected owner permit is not effect authorization. Current exact new independent dispatch lineage and original reviewed immutable operation/claim are retained by Core; StorageAPI does not mint them or infer semantic completion.
