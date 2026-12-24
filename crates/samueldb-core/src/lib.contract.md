---
document_id: "SDB-DOC-C678E1C40DDC585FB889"
title: "Rust contract: crates/samueldb-core/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/lib.contract.md"
implementation_path: "crates/samueldb-core/src/lib.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C678E1C40DDC585FB889-813FFB0E44","REQ-C678E1C40DDC585FB889-6D2BA34116","REQ-C678E1C40DDC585FB889-R149-01","REQ-C678E1C40DDC585FB889-R149-02","REQ-C678E1C40DDC585FB889-R155-01","REQ-C678E1C40DDC585FB889-R156-01","REQ-C678E1C40DDC585FB889-R158-01","REQ-C678E1C40DDC585FB889-R214-01","REQ-C678E1C40DDC585FB889-R216-01","REQ-C678E1C40DDC585FB889-R217-01","REQ-C678E1C40DDC585FB889-R221-K1-01","REQ-C678E1C40DDC585FB889-R223-01","REQ-C678E1C40DDC585FB889-R224-01","REQ-C678E1C40DDC585FB889-R243-01","REQ-C678E1C40DDC585FB889-R244-01","REQ-C678E1C40DDC585FB889-R245-01","REQ-C678E1C40DDC585FB889-R246-01","REQ-C678E1C40DDC585FB889-R247-01","REQ-C678E1C40DDC585FB889-R248-01"]
test_ids: ["TEST-C678E1C40DDC585FB889-A2E94225D0","TEST-C678E1C40DDC585FB889-9FC8F8A341","TEST-C678E1C40DDC585FB889-A565AFE1CA","TEST-C678E1C40DDC585FB889-R149-01","TEST-C678E1C40DDC585FB889-R149-02","TEST-C678E1C40DDC585FB889-R155-01","TEST-C678E1C40DDC585FB889-R156-01","TEST-C678E1C40DDC585FB889-R158-01","TEST-C678E1C40DDC585FB889-R214-01","TEST-C678E1C40DDC585FB889-R216-01","TEST-C678E1C40DDC585FB889-R217-01","TEST-C678E1C40DDC585FB889-R221-K1-01","TEST-C678E1C40DDC585FB889-R223-01","TEST-C678E1C40DDC585FB889-R224-01","TEST-C678E1C40DDC585FB889-R243-01","TEST-C678E1C40DDC585FB889-R244-01","TEST-C678E1C40DDC585FB889-R245-01","TEST-C678E1C40DDC585FB889-R246-01","TEST-C678E1C40DDC585FB889-R247-01","TEST-C678E1C40DDC585FB889-R248-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "5238b686ad8a393f02733a8f7a97cc27cd667904e6d05e87f4bea8d5c092f5f7"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6308f8dbd3d284856009e65a507b7b1703a2fe4368c0b6265aea717f14592991"
paired_requirement_tests: [{"requirement":"REQ-C678E1C40DDC585FB889-R149-01","test":"TEST-C678E1C40DDC585FB889-R149-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R149-02","test":"TEST-C678E1C40DDC585FB889-R149-02","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R155-01","test":"TEST-C678E1C40DDC585FB889-R155-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R156-01","test":"TEST-C678E1C40DDC585FB889-R156-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R158-01","test":"TEST-C678E1C40DDC585FB889-R158-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R214-01","test":"TEST-C678E1C40DDC585FB889-R214-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R216-01","test":"TEST-C678E1C40DDC585FB889-R216-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R217-01","test":"TEST-C678E1C40DDC585FB889-R217-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R221-K1-01","test":"TEST-C678E1C40DDC585FB889-R221-K1-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R223-01","test":"TEST-C678E1C40DDC585FB889-R223-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R224-01","test":"TEST-C678E1C40DDC585FB889-R224-01","status":"NotRun"},{"requirement":"REQ-C678E1C40DDC585FB889-R243-01","test":"TEST-C678E1C40DDC585FB889-R243-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R244-01","test":"TEST-C678E1C40DDC585FB889-R244-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R245-01","test":"TEST-C678E1C40DDC585FB889-R245-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R246-01","test":"TEST-C678E1C40DDC585FB889-R246-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R247-01","test":"TEST-C678E1C40DDC585FB889-R247-01","status":"Pass"},{"requirement":"REQ-C678E1C40DDC585FB889-R248-01","test":"TEST-C678E1C40DDC585FB889-R248-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-core/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/lib.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for core; bind declared sibling modules (capability, context, database, database_builder, database_descriptor, database_id, identity, lifecycle, prelude, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Keep compile-time symbol presence separate from profile admission. The root export surface may expose typed request or result names but cannot offer constructors for sealing an admitted EnginePort or qualifying an otherwise unsupported provider. Add an API-surface check that direct caller creation of a privileged handle is unavailable and that the default embedded façade exposes no automatic network startup.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-001), [M01-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-002), [M01-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-003), [M04-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-001), [M04-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-002), [M56-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-003), [M56-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-004), [M56-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-007), [M57-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-007), [M57-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-016), [M57-046](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-046), [M57-048](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-048).

Expose one application-facing entry to the same catalog, authorization, transaction and capability identities across admitted models. The core import cannot require an application repository, product-specific trait or model engine bootstrap. Qualify an application-free local fixture through the same surface used by a multi-model integration; linkage to Vimbai is neither needed to compile the core nor activated as a fallback. This proves a design boundary, not full feature availability.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Expose caller-safe request/value/outcome types, but only the owning database construction path can return an admitted handle. Exercise two distinct credential-free G1-V fixtures with identical visible configuration: an opaque reader from I1 must not acquire authority through façade I2 even when IDs printed by application coincide. Public constructor audit, internal owner admission, runtime instance routing and mutation count are separate evidence. Fixed-profile refusal must not implicitly load optional network or persistence.

## Paired interface R093 · R01

[Integration rule R01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r01) · [Counterpart](../../../crates/samueldb-core/src/database.contract.md).

R01 façade boundary paired with core/src/database: expose public request, profile and result types but no constructor for proof of successful admission. The façade sends explicit requested profile and scoped grant to the owning operation; it may expose resulting capability observations but must not make a compile feature imply runtime support. Fixture construct a valid request whose durable providers are absent: normal typed Unsupported before store or device opens; no volatile fallback or unscoped test authority.

## Implementation acceptance R096-ROOT-02

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C02. Compare minimal Safe Rust G1-V consumer against minimal plus optional profile symbols in a separate compile check. Same exact typed values return under the approved local façade, and no exported constructor may manufacture mutation/transport/retention authority from scalar or descriptor evidence. Import both variants with inert injected providers and record zero network and durable starts. Presence of an optional type is distinguishable from active admission.

## End-to-end schedule R102-T02-1

[Implementation schedule T02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t02) · [Step 2](../../../crates/samueldb-catalog/src/lib.contract.md#end-to-end-schedule-r102-t02-2) · [Step 3](../../../crates/samueldb-mvcc/src/lib.contract.md#end-to-end-schedule-r102-t02-3). Documentary acceptance only; not executed.

T02 · Step 1 of 3. On a qualified G1-V instance bind typed database identity and snapshot context before calling a model operation. Record old frontier c0 before the sole writer stages privately. Reject a context from another database with identical logical row IDs; root components expose identity, not authorization or independent snapshot selection.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Use the T02 fixture's independent identity/frontier table: database A at published c0 is the only intended snapshot context; database B has the same logical row IDs but is not A. The core owner must capture the successful typed binding and cross-database refusal before a model call. Any row-ID-based aliasing, alternate snapshot selection or visibility of the writer's private stage blocks sign-off.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

First bind the typed database identity and coherent published snapshot evidence supplied by the catalog/MVCC owners for the qualified G1-V request. Give the model caller the same context, not an authorization shortcut or independent frontier selector. Cross-database identity or private writer-stage evidence stops handoff even where logical row IDs match.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A coherent authorized database A context at its published frontier c0 may be passed to the model as scoped input. Database B with identical logical IDs, or a writer's private staged frontier, refuses before model effects or disclosure. Release attempt-owned bindings; restart only with exact current identity and authoritative published snapshot evidence, not fallback to the latest frontier.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

The consumer-facing core may expose the qualified embedded lifecycle and stable typed identities, but importing it must not instantiate a store or load optional query/transport providers. The canonical owner route remains explicit during assembly. Prevent descriptor or context construction from serving as a backdoor to publish effects or reuse stale storage authority.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V should expose typed scope and the independently admitted embedded lifecycle only, with no store creation on import. Require coherent current database and published-context evidence and explicit owner routing before any model handoff. Unauthorized snapshot selection or private writer-state leakage blocks release. Disable the faulty route and requalify scope, then admit only the exact proven profile.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only error/resource/registry as direct internal dependencies while representing embedded lifecycle and typed scope in core. Composition injects admitted owner ports and supplies authoritative context evidence; core must not link platform, storage, catalog or query to manufacture a snapshot or open a store on import. Missing current identity/qualification refuses before typed operation delegation.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-CORE02: Resolve the exact G1-V façade closure and enumerate public entry points against the controlling profile inventory. A positive explicit volatile open is permitted; loading the façade alone cannot reserve a writer or initialize storage, and durable, network, SQL and SDL must not become available through a default feature. Save resolved feature/export inventory and independent provider hooks, separately from later target tests.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C678E1C40DDC585FB889-813FFB0E44 | 12 | requirement_group |
| REQ-C678E1C40DDC585FB889-6D2BA34116 | 17 | requirement_group |
| TEST-C678E1C40DDC585FB889-A2E94225D0 | 22 | evidence_group |
| TEST-C678E1C40DDC585FB889-9FC8F8A341 | 61 | evidence_group |
| TEST-C678E1C40DDC585FB889-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Root crate namespace binds declared capability/context/database/database_builder/database_descriptor/database_id/identity/lifecycle/prelude/version modules. Exposes only reviewed core-owned types such as DatabaseId, SnapshotId, OpenContext, EnginePort and DatabaseHandle via admitted construction; no engine initialization on import.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [prelude.contract.md](prelude.contract.md) · [database.contract.md](database.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-C678E1C40DDC585FB889-R149-01.** MUST keep direct internal dependency ceiling error/resource/registry and no reversed ownership edge to transaction, storage, catalog, policy or query implementations. Public re-export only reviewed owner-safe surfaces, private helpers/validators and unchecked admitted-handle/qualified-port constructors remain inaccessible.

**TEST-C678E1C40DDC585FB889-R149-01 (NotRun; verifies REQ-C678E1C40DDC585FB889-R149-01).** Compile future exact minimal library and inventory direct normal/build/dev edges and exports; inject direct storage-memory or transaction dependency hidden behind optional feature to require activation refusal. Compile-negative caller attempts forge admitted DatabaseHandle from raw ID/offset and qualify unchecked provider; cannot create authority.

**REQ-C678E1C40DDC585FB889-R149-02.** MUST distinguish exported request types/build symbols from actual profile qualification; importing root cannot activate a backend, listener, writer or grants. Effective capability remains explicit request and current owner evidence; no automatic G2/network/SQL/SDL fallback or hidden feature wiring.

**TEST-C678E1C40DDC585FB889-R149-02 (NotRun; verifies REQ-C678E1C40DDC585FB889-R149-02).** Fresh synthetic executable imports only library root with all provider/writer hooks recorded as zero. Then explicitly open a qualified volatile reference instance, expected hooks only for admitted local path. Request durable/SQL as required; refusal before port call even though symbols or optional build flags exist.

### Applicability and open decisions

No provider selection or runtime action on import. Only G1-V admitted local public surface considered; external toolchain/features may not authorize unsupported behavior.

**Open before D4:** Actual crate root, export snapshot and selected Safe Rust dependency graph need compilation/owner review; public ABI and runtime qualification remain open.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

A host's ability to supply an injected EnginePort is not a public ability to mint an admitted or qualified port. Distinguish the host-provided inert candidate interface from the exact scoped evidence checked by the owning open path, and keep the core dependency ceiling unchanged. The existing abstract names are not concrete Rust ABI or evidence-construction signatures. Before D4 of this public seam, record a concrete owner-approved type/trait and evidence issuer contract for how the host supplies the accepted candidate while core checks it, including canonical typed row/key transfer without recreating types or importing a concrete engine. This amendment does not pick a new dependency, expose an arbitrary proof constructor, or require composition for G1-V.

Controlling design references: [database.contract.md](database.contract.md) · [database_builder.contract.md](database_builder.contract.md) · [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-C678E1C40DDC585FB889-R155-01.** Core public exports MUST allow qualified direct host injection without providing a caller-accessible constructor that treats untrusted adapter assertions as admission proof.

**TEST-C678E1C40DDC585FB889-R155-01 (NotRun; verifies REQ-C678E1C40DDC585FB889-R155-01).** NotRun: compile direct embedded embedding fixture with inert candidate and separately admitted evidence; compare negative fixture that attempts ready-handle construction from an arbitrary candidate identity or raw capability label. Only the legitimate path can reach scoped open; no concrete provider dependency in core.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

Export Core EnginePort vocabulary and generic DatabaseHandle/ReadTxn/WriteTxn wrappers through existing public root. Keep permit constructors and associated-token extraction private. Approved transaction-owned adapter implements public trait without direct Core dependency on transaction: associated requests/results select model-owned typed carriers, VolatileCommit selects transaction's own known volatile outcome. No macro, host downcast, Any/type-erased payload, second Value model or private-token re-export. Consumer names owner types through approved host graph; possession of implementor or descriptor does not confer authority against another existing database. Public facade exposes no mutable bootstrap authority, raw provider state or arbitrary proof constructor. Activated first slice remains explicitly selected G1-V only; other symbol presence is not support.

Controlling design references: [database.contract.md](database.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [lib.contract.md](../../samueldb-transaction/src/lib.contract.md) · [lib.contract.md](../../samueldb-model/src/lib.contract.md) · [core.md](../../../docs/implementation/crates/core.md).

**REQ-C678E1C40DDC585FB889-R156-01.** Core facade MUST expose typed generic signature while hiding every constructor minting admission or invocation proofs.

**TEST-C678E1C40DDC585FB889-R156-01 (NotRun; verifies REQ-C678E1C40DDC585FB889-R156-01).** NotRun: compile host use of injected typed adapter; negative consumer compile probes cannot construct context/permit from public fields, extract InstanceToken or invoke EnginePort without owner permit. Importing Core opens no provider.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The selected generic core façade uses owner-selected associated VolatileCommit and VolatileAbort outcomes; public Close uses the fenced borrowed-wrapper form in database and returns its distinct Closed | DrainIncomplete lifecycle observation. No public raw instance/child token access, constructor for permits or adoption proof is exported. Generic associated semantic request/results stay the reviewed model/transaction types chosen by the statically approved binding; a consumer cannot create a new qualified binding by implementing a trait or cast lifecycle observations to a receipt. No new Core → model/types/transaction dependency.

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `capability.rs`, `context.rs`, `database.rs`, `database_builder.rs`, `database_descriptor.rs`, `database_id.rs`, `identity.rs`, `lib.rs`, `lifecycle.rs`, `prelude.rs`, `version.rs`. There are no other existing planned source companions in this crate to select. Inert generic EnginePort and admitted scoped handle lifecycle, local allocated identity and capability checking; version/descriptor vocabulary is not durable or network support. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [database.contract.md](database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [lib.contract.md](../../samueldb-transaction/src/lib.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [capability.contract.md](capability.contract.md) · [context.contract.md](context.contract.md) · [database_builder.contract.md](database_builder.contract.md) · [database_descriptor.contract.md](database_descriptor.contract.md) · [database_id.contract.md](database_id.contract.md) · [identity.contract.md](identity.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [prelude.contract.md](prelude.contract.md) · [version.contract.md](version.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

For the named first profile, extend the reviewed explicit Core façade pass-through only with the exact resource-owned RequestGrant, retained reservation/ownership ticket used by immutable typed allocations (RetainedTicket), and ChargedBuffer<T> pairing fallibly reserved owned buffer capacity with that exact owner ticket, as designated by resource owner. These are the same owner-defined types, not Core wrappers or separate ledgers. Types and model layers already permitted to import Core may consume those original types when carrying charged values and owned results; Core reexports only these exact approved types and their already scoped owner interfaces, never the resource module wildcard, raw counters, unrestricted constructors or a cloned grant. Types owns typed immutable Value/Text/Bytes representation and embeds/moves the exact owner-granted ChargedBuffer and ticket according to owning resource contract; Core does not own typed payload or allocation. If naming varies, preserve identical underlying resource-owner type by reviewed explicit alias, never a duplicate type. Passing a ticket cannot mint another reservation; no independently cloned buffer or grant constructor, raw allocation path or unreviewed re-export.

Controlling design references: [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [lib.contract.md](../../samueldb-resource/src/lib.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-C678E1C40DDC585FB889-R158-01.** The Core façade MUST pass through exact authority-owned resource grant/retention-ticket identity without a new dependency or independent constructor.

**TEST-C678E1C40DDC585FB889-R158-01 (NotRun; verifies REQ-C678E1C40DDC585FB889-R158-01).** NotRun: Compile selected Types using Core-qualified RequestGrant/RetainedTicket/ChargedBuffer imports, attach actual resource-approved retained charge and checked buffer to a typed owned value and transfer to owner result. Compare exact owner type identity and single held charge; attempts to create or clone charge via Core public metadata fail, drop final typed owner releases exact charge once; inspect no Types→Resource direct edge.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `capability.rs`, `context.rs`, `database.rs`, `database_builder.rs`, `database_descriptor.rs`, `database_id.rs`, `identity.rs`, `lib.rs`, `lifecycle.rs`, `prelude.rs`, `version.rs`. Exclude from this cell: none within this src owner tree. Role: Separate typed durable generic open/operation/Resolve port through injected qualified owners, exact scope, lease, cleanup and readiness; existing volatile port remains distinct. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [capability.contract.md](capability.contract.md) · [context.contract.md](context.contract.md) · [database.contract.md](database.contract.md) · [database_builder.contract.md](database_builder.contract.md) · [database_descriptor.contract.md](database_descriptor.contract.md) · [database_id.contract.md](database_id.contract.md) · [identity.contract.md](identity.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [prelude.contract.md](prelude.contract.md) · [version.contract.md](version.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 214 — Scoped cancellation facade

**REQ-C678E1C40DDC585FB889-R214-01.** Reexport only the exact owner-defined WriterCancel type and CancellationObservation from the existing Core database module under g1-v. No raw permit factory, generic cancellation service, durable lookup or activated new profile.

**TEST-C678E1C40DDC585FB889-R214-01.** Compile public G1-V owner-host path using named cancellation rights, check default-off exclusion and negative Clone; no source or graph activation outside g1-v. Refer to the matching verified-file register for actual executed subsets; broader production and durable claims remain NotRun.


## Revision 216 — Default-off static Q0 extension facade

**REQ-C678E1C40DDC585FB889-R216-01.** The existing Core facade MUST reexport only the exact Resource AttemptLineage identity observation and the optional Core-owned checked extension types Q0EnginePort, Q0Binding, Q0AttemptIdentity, Q0AttemptPermit, Q0Staged and synthetic observer/witness under q0-read-extension. Exports are behavior contracts and inert comparisons or owner-issued private-field capabilities, not public authority construction. Query callers receive only a complete checked result through the statically qualified adapter; no Core dependency to Query, no new normal edge, no wire format. Core and Transaction bound static review remains mandatory.

**TEST-C678E1C40DDC585FB889-R216-01 (NotRun for full acceptance; scoped executed evidence below).** Local Core selected tests (19 units and two compile-fail) passed, and actual selected host tests exercise the bound adapter. Default/off and complete graph verification are recorded separately; no broader D5/production claim.

The selected local candidate is default-off; prior G1-V and all existing contract text remain intact. No durable, parser, network, production clock or hosted CI acceptance is asserted.


## Revision 217 — Opt-in move-only Q0 cancellation facade

**REQ-C678E1C40DDC585FB889-R217-01.** The default-off Core facade MUST expose Q0Execution, Q0Cancel and Q0CancellationObservation only under the existing q0-read-extension selector alongside the qualified static owner interface. Names denote one once-consumable ticket, non-retargetable cancellation-only right and inert ordering observation. No constructor from raw metadata, existing profile or extra dependency is authorized. Existing one-shot and G1-V caller contracts remain intact.

**TEST-C678E1C40DDC585FB889-R217-01 (NotRun for full acceptance; scoped executed evidence below).** Selected Core 19 units and four compile-fail doctests passed; 14 host selected actual live-authorization controls passed; final integrated graph and additional tests are reported in the verified-file register. Broader runtime/hosted release evidence remains NotRun.

This amendment changes only the approved native local candidate. No public durable receipt, source format, production qualification, dependency or remote operation is introduced.


## Revision 221 — Narrow owner-only point witness type facade

Owner-approved narrow local native scope. Existing contract body and historical NotRun/runtime status retained.

**REQ-C678E1C40DDC585FB889-R221-K1-01.** The existing Core facade MUST export PointResolution (inert Found/NotFound discriminant), PointResolved and PointChildDrained only with explicit k1-read-extension. Witness fields are private and move-only, issued exclusively through exact bound owner Q0AttemptPermit and validated against actual original attempt+custody/discriminant. No public Get, new callback, public raw point result or new gate. Prior Q0 types, semantics and default-off scope unchanged.

**TEST-C678E1C40DDC585FB889-R221-K1-01 (Pass for named local owner controls only; verifies REQ-C678E1C40DDC585FB889-R221-K1-01).** K1-specific exact point gate and move-only witness compile-fail tests pass; ordinary g1-v and Q0-selected suites compile/test without point types or activation. Strict native checks and rustdoc passed in local selected cells.

Prior document SHA-256 before this amendment: `d0246c3148abadc1a0b41d693fd6131c0dd442d4979811ea66529ac428268316`.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-C678E1C40DDC585FB889-R223-01.** Mode3 exports exact existing modules and a separate DurableEnginePort/Database and owner observation types; no storage dependency, physical proof construction or actual provider selection. Shared resource and inert typed vocabulary do not activate G1V.

**TEST-C678E1C40DDC585FB889-R223-01 (verifies REQ-C678E1C40DDC585FB889-R223-01).** Compile selected durable owner fixture and original independent volatile regressions; mixed selector refused. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.


## Revision 224 — Scoped D1C consuming session owner candidate

**REQ-C678E1C40DDC585FB889-R224-01.** Keep previous exact D1C and G1V selected source graphs; D1C-only session extension exposes move-only typed read/write wrappers, nonterminal stage result, exact child cleanup/drain/abort observation; existing one-call owner trait retained. No new feature, module or edge.

**TEST-C678E1C40DDC585FB889-R224-01 (verifies REQ-C678E1C40DDC585FB889-R224-01).** Compile selected and prior G1V/Q0/K1; compile-fail raw owner token access and permit forgery. Actual provider/host and wider D1C integrated qualification remain NotRun.

## Rev243 linked diagnostic gate
**REQ-C678E1C40DDC585FB889-R243-01.** Only existing `d1c-historical-release-fixture` exports HistoryFixturePoint, HistoricalFixtureRegistration, HistoryFixtureAttempt, HistoryFixtureCancel, HistoryFixturePolicySlot, HistoryFixtureSourceSlot, HistoryFixturePrepared and HistoryFixtureDisposition. No root export by ordinary D1C or G1-V/default. Opaque fixture tokens are move-only and borrow the exact original counted gate; raw point structure is inert. Diagnostic transfer returns no row or authority. No live host role, dependency or qualifier changes.
**TEST-C678E1C40DDC585FB889-R243-01 (Pass, local selector and negative import).** Selected actual linked diagnostic fixtures and ordinary D1C/Q0/off regression; nonselected HistoryFixtureAttempt import E0432. Production historical result is NotRun.

## Rev244 original local source-work debt and settlement
**REQ-C678E1C40DDC585FB889-R244-01.** HistoryFixtureSourceWork is exported only by existing selected d1c-historical-release-fixture. Its private fields and move-only semantics prohibit raw constructor or duplication. It conveys local diagnostic source-work obligation only, never physical provider drain or production result. No new feature/manifest/dependency edges.
**TEST-C678E1C40DDC585FB889-R244-01 (Pass, local selector).** Selected fixture tests and token clone/fabrication compile-fail docs; ordinary D1C import E0432, existing Q0/default regression and strict Clippy.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-C678E1C40DDC585FB889-R245-01.** HistoryFixtureProviderWork root export exists only under current default-off d1c-historical-release-fixture. Move-only exact diagnostic accounting token with no public fields, distinct from existing source-work token. Cannot mint ordinary source authority or provide real physical drain proof. No new graph edge.
**TEST-C678E1C40DDC585FB889-R245-01 (Pass, local selected/default-off).** Actual selected staged diagnostics and ordinary D1C/Q0/off regression, strict lint; nonselected import refused.

## Rev246 original retained-source diagnostic obligation
**REQ-C678E1C40DDC585FB889-R246-01.** Explicit existing d1c-historical-release-fixture alone exports HistoryFixtureRetentionWork and HistoryFixtureRetentionRelease. Move-only diagnostic original Core gate tokens with no public positive constructor, no ordinary result bytes, source authority or provider production qualification. Native may use the separately selected existing StorageAPI reexport without a new direct dependency.
**TEST-C678E1C40DDC585FB889-R246-01 (Pass, local selector).** Selected Core retained diagnostic tests and raw release token construction compile-fail; ordinary D1C token import E0432, Q0/default regression and strict Clippy.

## Rev247 exact paired diagnostic comparison gate
**REQ-C678E1C40DDC585FB889-R247-01.** Existing selected d1c-historical-release-fixture alone exports HistoryFixtureComparison, HistoryFixtureComparisonAdmission and HistoryFixtureComparisonSide. Pair token and prepared operands cannot construct production source authority or ordinary comparison data. No new dependency/profile/role or runtime activation.
**TEST-C678E1C40DDC585FB889-R247-01 (Pass, local selector).** Selected actual Core/Registry gate diagnostics and raw pair constructor compile-fail, normal D1C import E0432, ordinary Q0/default regression and strict Clippy.

## Rev248 exact known paired diagnostic refusal
**REQ-C678E1C40DDC585FB889-R248-01.** Only existing selected d1c-historical-release-fixture exports HistoryFixtureComparisonRefusalSide; its original typed registration/prepared/retention references allow only explicitly known Refused disposition through original pair gate. Omitting an owed candidate/retention never constitutes positive evidence; no new direct dependency, ordinary feature, role or data result.
**TEST-C678E1C40DDC585FB889-R248-01 (Pass, local selector).** Selected actual Core and pair known/unknown refusal tests, ordinary D1C/Q0/off regression, strict Clippy and ordinary import E0432.

## Rev249 selected comparison entitlement gate provenance
The selected default-off comparison fixture can enroll exactly one original derived-disclosure slot before either paired attempt. The slot binds the exact original gate and ordered distinct child identities; neither the slot nor its terminal marker is a Security entitlement, physical pin proof, ordinary result, or authorization to release arbitrary data. Security separately owns independent explicit comparison disclosure rights and original owner rechecks. Query owns privately charged typed comparison custody and must use the exact Security-owned slot and original static selected host, never substitute an ordinary diagnostic disposition. Both current original source roles and separately enrolled slot revocation compete under one original Core mutex. A legacy pair finish cannot bypass enrolled slot; revoked source/slot, cancellation or close first refuses the known pair, disposes candidate accounting outside the gate, and preserves both original retention work obligations until checked terminal release. Foreign/missing/premature/unknown custody remains fail-closed. The marker is move-only, private construction, references the exact slot; it contains no comparison bit or bytes. No Core→Security dependency, public historical result API or production authority added. Production static owner registration and independent semantic source retention remain NotRun.

## Rev250 selected single retained point provenance
Selected original prepared point can consume exact original policy slot, original grant and still-owned retention charge in the existing terminal gate. Require independently completed local source work and provider diagnostic accounting, original current policy/source/cancel/close state and exact candidate custody. Core returns only move-only exact slot-borrowed terminal provenance after existing checked candidate disposal, never typed data or a Security entitlement. Known refusal yields no marker and retains separate postterminal retention work for known independent checked release. Actual Security and Query private selected host must independently prove rights, typed result custody, original concrete Native identity/retention and dispose each original accounting obligation. No public ordinary historical reads, source semantic pin, restore promotion or writer authority qualified; external/static production integration NotRun.

## Rev252 explicit B1 and narrow inert relocation record forwarding
Core reexports only Registry inert selected relocation coordinates under relocation-authority-fixture, no transfer authority. Existing selected historical fixture separately exposes typed HistoryFixtureB1Point and immutable PointKind distinguishing H1 and B1; raw historical_fixture_registration remains H1-only, separate B1 entry checkpoint-only, paired H1-only. No ordinary read or restore admission.

## Rev254 selected private staging owner retirement
**REQ-C678E1C40DDC585FB889-R254-01.** The default-off private-staging-retirement-fixture exports only PrivateStagingInspection and PrivateStagingDrain. Witness private construction, lifetime bound to exact original database and complete borrowed operation; status is only local provider-retirement observation while original unresolved child and Registry claim stay held. No new provider or dependency, receipt or release authority.
**TEST-C678E1C40DDC585FB889-R254-01 (Pass, local selected fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: wrong original store leaves Ready; exact actual owner DecidedUnpublished can retain original operation witness; incomplete retire refuses; exact owner drain confirms local provider retirement while original claim/debt remain; ordinary close/readmission/new dispatch refuse before owner initialization, dropped witness retains custody. Unknown, stale owner dispatch and unexpected Completed return no selected witness. Private witness construction compile-negative. Physical Native inspection, independent held-target replay, next writer admission, external authority and production qualification are separately owned; no production qualification asserted.

## Rev255 exact selected private staging owner consume/drain bridge
**REQ-C678E1C40DDC585FB889-R255-01.** The existing private-staging-retirement-fixture now additionally exports PrivateStagingCleanupPermit, PrivateStagingDrainObservation and PrivateStagingRetirementPort. These selected-only exact owner types do not change ordinary DurableEnginePort, feature graph or dependencies. Private permit construction requires actual original Core selection, exact current local gate and fresh cleanup attempt lineage; no ordinary drain callback may stand in for selected owner physical retirement.
**TEST-C678E1C40DDC585FB889-R255-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: complete original operation and selected current cleanup permit, fresh exact cleanup grant lineage, foreign ledger nonmutation, exact pre-effect incomplete→positive, prior observation without callback replay, uncertain selected callback blocks all retries even after apparent owner repair; caller cannot construct permit or substitute ordinary trait, original unresolved child and adopted Registry claim never settle. Actual Native checked physical drain and independent physical reopen are separately linked owner evidence; no production authority/ordinary writer.

## Rev256 exact selected one-use post-drain diagnostic continuation review
**REQ-C678E1C40DDC585FB889-R256-01.** The existing private-staging-retirement-fixture exports distinct PrivateContinuationReviewPermit, PrivateContinuationReviewObservation, PrivateContinuationReviewPort and inert PrivateContinuationReview status. No feature/dependency/default change. Permit cannot be constructed by caller; static bound owner must validate concrete independently retained actual read-only proof and typed replay. Status never grants ordinary operation or writer admission, resolves original unknown debt or releases Registry claim.
**TEST-C678E1C40DDC585FB889-R256-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: review before actual provider drain and after uncertain retirement refuse without owner callback; independent foreign ledger refuses; exact original selected positive review at most once, failed review permanently held without callback replay; original unresolved child and adopted Registry claim remain held on all paths, no ordinary close/reopen/row dispatch. Private permit construction compile-negative. Actual retained shared physical target/typed replay integration separately recorded; external writer/production qualification NotRun.

## Rev257 exact original private-stage terminal observation
**REQ-C678E1C40DDC585FB889-R257-01.** The existing default-off selected private staging feature exports opaque PrivateStageResolution, PrivateStageResolutionPermit, PrivateStageResolutionObservation, PrivateStageResolutionPort and inert coordinates/nonpositive classification. These typed diagnostics do not change ordinary EnginePort, feature graph, dependency or authority. Only exact original selected owner permit and matching independent typed terminal observation may create a positive opaque result; no ordinary receipt or writer.
**TEST-C678E1C40DDC585FB889-R257-01 (Pass, local Core fixture).** selected_private_staging_owner_drain_retains_original_child_and_claim: positive actual selected owner diagnostic exact original physical coordinates; explicit absent/incomplete/conflicting/unknown retain unresolved; wrong independently observed original key and zero commit position or terminal ordinal refuse; pre-review and after uncertain review/retirement refuse without callback, foreign ledger nonmutation; every selected observation at most once; original child/claim held, ordinary writer/close/reopen denied; opaque result and permit construction compile-negative. Actual Native/Transaction linked current original terminal verification separately recorded. Production settlement/transfer not qualified.

## Revision 258 — selected private settlement

Exports exact selected private settlement permit, static owner contract, private disposition observation and inert pending-successor result only with selected settlement feature. No public receipt or serving port.

Traceability: Doc79 SETTLE-01–06; selected local execution evidence separately recorded, production and S5 NotRun.

## Revision 259 — selected nonserving successor custody

Exports move-only actual pending S4 handoff, selected private successor qualification permit, static owner custody product and opaque nonserving qualification. No ordinary open/dispatch, receipt, or append capability.

Traceability: Doc79 SETTLE-02/04/05/06 and SETTLE-04 future admission acceptance. Scoped fixture custody evidence separately recorded; actual private write/StageNext, production and publication NotRun.

## Revision 260 — selected exact private dispatch

Selected exports genuine fresh private dispatch permit/phase, static reviewed successor owner trait, row-specific terminal coordinates and inert private outcome; no ordinary operation, receipt, further stage or Model serving install.

Traceability: Doc79 CONT-02/05/06/07. Selected fixture evidence separately recorded; production, serving Model adoption, subsequent stages and PublishImport NotRun.

## Revision 261 — exact post-row recovery and owner retirement

Selected exact known-private-row Recovery/Retirement permits, distinct owner traits/observations and actual recovered private ownership wrapper; no public read/write, ordinary result, or next operation admission.

Traceability: Doc79 CONT-06/07; actual selected local owner recovery/disposition evidence separately recorded, new next-operation owner and production/publication NotRun.

### Rev262 exact post-retirement whole-plan disposition (selected local fixture)

**REQ-R262-PRIVATE-PLAN-DISPOSITION-01.** Default-off `private-staging-plan-disposition-fixture` extends the exact preceding private row recovery selector only through existing Core → Registry dependency. The actual original `RowRetiredClaimHeld` record, unchanged rooted binding/StoreID, completed original child and lease disposal receipts, exact prior operation and retained full approved basis/record MUST be checked before a distinct nonreused charged review attempt is selected. Current owner MUST independently re-observe complete real physical bytes, complete exact typed replay and immutable full reviewed plan, and revalidate current independent disposition policy. Complete and remaining are separate nonserving terminal review dispositions; counts do not themselves prove coverage. Remaining MUST preserve the exact independently derived first unsubmitted scoped operation's full canonical identity in a charged original lineage buffer, never a hash-only substitute or newly generated request. No ordinary vacancy, serving lease, receipt, publication, new writer, second append or external authority is created. Unknown selected review or final recheck failure remains sticky and holds original claim and unresolved debt; stale binding, foreign attempt, prior operation reuse, duplicate selection and differing exact record MUST refuse. Actual subsequent-stage custody/publication requires distinct approved and qualified owner transition; no automatic activation. Verification requires actual independent linked fixture and strict selected/ordinary tests; source evidence only, no production claim.

### Rev263 actual next private owner admission (selected local fixture)

**REQ-R263-PRIVATE-NEXT-OWNER-01.** Separate default-off `private-staging-next-owner-fixture` extends exact prior plan disposition only via existing Core → Registry dependency. Fresh static reviewed adapter binding MUST have strictly greater generation and distinct runtime owner/lease sequence, while same original StoreID and scope stay continuously held. Original S4/create and first-row disposition, immutable reviewed full plan and exact previously selected first unsubmitted operation record remain unchanged. Exact old PlanRemainingHeld one committed stage and nonempty suffix, exact original typed terminal and full record, genuine current separately reviewed active binding, distinct grant root, separately charged lease and child MUST be checked before one gate changes the existing counted nonserving slot to fresh pending-private owner. Prior lease identities are never reused; ordinary store claim remains unavailable. Actual static owner MUST independently retain and recheck exact physical current read custody, current independent authorization and original full semantic roster, exact new next-only intent; no append or writer capability. Typed actual custody is moved only after exact current permit and observed next identity validation; produced custody and exact new child/lease remain held when any later result is unknown. Stale, foreign, complete, duplicate, changed record or operation, revoked current proof cannot yield new positive qualification. No public receipt, ordinary open, second stage execution, or production authority. Separate future dispatch and subsequent-stage owner recovery/retirement require independently qualified owner interfaces. Tests cover actual linked remaining and hostile controls; source evidence only, not production validation.

### Rev264 exact distinct next private dispatch (selected local fixture)

**REQ-R264-PRIVATE-NEXT-DISPATCH-01.** Separate default-off `private-staging-next-dispatch-fixture` extends exact qualified next-owner selector on existing Core → Registry dependency. Exact fresh selected owner/child/lease, previous retired row and original create identities, immutable retained full S4/plan and exact independently reviewed first unsubmitted operation record MUST match before any selected preparation. Distinct fresh one-use Resource dispatch lineage MUST enter DispatchPrepared before owner preparation; checked current provider-only custody and independent current authorization MUST precede DispatchPending and actual side effect. Actual typed owner MUST verify exact same physical WAL writer/object and original complete current prefix, append only approved next canonical extent, checked independent same-FD barrier and actual distinct readback/typed replay, separate current final authorization. Next transaction must differ from both original create and previous committed row transaction; position previous+1, terminal ordinal previous+positive effect count+2, checked arithmetic and unchanged pair. Known private committed vs independently proven NoSubmission are distinct; neither grants ordinary serving, new dispatch, public receipt or recovered Model ownership. Any selected unknown or current policy/record/physical failure remains sticky and preserves exact fresh counted lease, child and actual owner custody. No retry/new operation or inferred abort; only exact original effect resolution may proceed under a separately approved future lifecycle. Verification uses real linked fixture and strict selected/ordinary tests, no production qualification.
