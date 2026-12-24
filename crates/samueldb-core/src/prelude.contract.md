---
document_id: "SDB-DOC-40F4DEEA9AA4BADC664B"
title: "Rust contract: crates/samueldb-core/src/prelude.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/prelude.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/prelude.contract.md"
implementation_path: "crates/samueldb-core/src/prelude.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-40F4DEEA9AA4BADC664B-813FFB0E44","REQ-40F4DEEA9AA4BADC664B-6D2BA34116","REQ-40F4DEEA9AA4BADC664B-R149-01","REQ-40F4DEEA9AA4BADC664B-R149-02","REQ-40F4DEEA9AA4BADC664B-R214-01","REQ-40F4DEEA9AA4BADC664B-R223-01"]
test_ids: ["TEST-40F4DEEA9AA4BADC664B-A2E94225D0","TEST-40F4DEEA9AA4BADC664B-55116AEEF9","TEST-40F4DEEA9AA4BADC664B-66BC268FF8","TEST-40F4DEEA9AA4BADC664B-R149-01","TEST-40F4DEEA9AA4BADC664B-R149-02","TEST-40F4DEEA9AA4BADC664B-R214-01","TEST-40F4DEEA9AA4BADC664B-R223-01"]
referenced_requirement_ids: ["F01","F04","F20"]
prior_document_sha256: "f2cf4bf438984881b4d144548fab72e99aea3b0dc8df3fd57d8eb898d376822b"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c3d92eb7387f1971ba6111f4b959afe197efc566892c76aceb563ce73032134d"
paired_requirement_tests: [{"requirement":"REQ-40F4DEEA9AA4BADC664B-R149-01","test":"TEST-40F4DEEA9AA4BADC664B-R149-01","status":"NotRun"},{"requirement":"REQ-40F4DEEA9AA4BADC664B-R149-02","test":"TEST-40F4DEEA9AA4BADC664B-R149-02","status":"NotRun"},{"requirement":"REQ-40F4DEEA9AA4BADC664B-R214-01","test":"TEST-40F4DEEA9AA4BADC664B-R214-01","status":"NotRun"},{"requirement":"REQ-40F4DEEA9AA4BADC664B-R223-01","test":"TEST-40F4DEEA9AA4BADC664B-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/prelude.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/prelude.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for core; bind declared sibling modules (capability, context, database, database_builder, database_descriptor, database_id, identity, lib, lifecycle, version), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Publish convenience imports as an explicit allowlist. Changing that list requires public compatibility evidence; it must never pull in a second trait or similarly named provider constructor that changes method resolution implicitly. Compile fixtures with fully qualified and prelude imports to confirm they retain the same canonical public transaction and result types.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Prepare a declared set of type aliases and stable public imports tied to one profile-capable surface; do not reexport provider-owned mutable handles or duplicate authority tokens. In a minimal compile fixture use explicit imports and the prelude for the same typed query result; type identity and semantics remain identical. A new optional feature may not silently shadow an existing method or select a provider on import.

## Paired interface R093 · R02

[Integration rule R02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r02) · [Counterpart](../../../crates/samueldb-core/src/context.contract.md).

R02 façade paired with core/src/context: reexport caller-meaningful abstract handles but no admission validators, owner-only construction or provider capability bypass; do not export an alias that creates a fresh hidden lease from a borrowed read token. Compile and source fixture imports prelude with direct typed read use; exact scope and lifetime are unchanged. Attempt to construct an admitted context from raw integers through prelude must have no supported path.

## Implementation acceptance R096-ROOT-03

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C03. Run compile-surface fixture selecting only approved typed local names; explicit fully qualified import of database and narrow prelude produce the same canonical value and error types. Negative requests direct import of raw lease or unconstrained policy constructor under a prelude convenience name; no callable shortcut should exist. Even valid prelude import invokes no role startup or hidden reader.

## End-to-end schedule R102-T01-2

[Implementation schedule T01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t01) · [Step 1](../../../crates/samueldb-core/src/capability.contract.md#end-to-end-schedule-r102-t01-1) · [Step 3](../../../crates/samueldb-composition/src/lib.contract.md#end-to-end-schedule-r102-t01-3). Documentary acceptance only; not executed.

T01 · Step 2 of 3. Inspect the proposed G1-V consumer boundary with a conforming typed open and request that tries to obtain a writer or durable receipt from the capability evidence alone. Positive can name stable value/configuration types, but the prelude does not re-export provider handles, construction shortcuts, or unqualified issuance paths. Negative opens no session or file.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Use an allowlisted G1-V public import table and compile positive and negative consumer fixtures separately: stable value/configuration types may resolve; provider handles, minting constructors and writer or receipt issuance from capability evidence must not. The prelude owner must retain the compile evidence and zero session/file-open trace for the denied path. Any authority-bearing export or bypass blocks approval.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Freeze the stable public G1-V value/configuration import list with the core API owner before wiring the qualified open entry point. Deliver typed call inputs to explicit host composition only; prelude exports must not supply provider handles, factory shortcuts, writers or durable receipts. Discovery without admission cannot open a session or native file.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Stable public value/config imports can succeed as inert types; attempts to obtain a writer, durable receipt or raw provider handle from those imports or capability evidence have no qualifying construction path. No native session or file opens. A legitimate new operation requires the explicit admitted façade and exact scope, not retry through a convenience export that manufactures authority.

## Master clause reconciliation R120 M37-002

[Pinned master clause M37-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2389-L2389) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m37-002). Reviewed-partial; design only, runtime NotRun.

The foundational prelude may export stable value and scope-facing interfaces, not concrete consumer crates, environment-specific adapters or constructors that bypass open admission. Importing the prelude starts no background work, opens no store and does not enable a language or network. Independent consumers use the same authorized later binding.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

The G1-V embedding boundary needs independently consumable canonical types without ambient access to construction or provider authority. A minimal consumer build must not activate language, network or durable facilities just by importing the prelude. Hidden work or weakened safety blocks first-build release; keep optional exports disabled until independently qualified.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Export only the approved core-owned public surface and types available through already allowed foundation edges. A convenience re-export of transaction, model, provider or query implementation would effectively add a reverse core dependency and broaden feature exposure. Keep unsupported entry points unavailable and import-time surface free from work/authority creation.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-CORE03: Compile the future minimal typed local consumer against only the documented prelude scope, then have the same fixture request a gated adapter's functionality by name without its independent qualification. The independently reviewed export list permits existing scoped portable types and entry points only. Retain import-resolution/build evidence and a service-hook trace showing that re-exports do not construct a provider or bypass profile admission.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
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
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-40F4DEEA9AA4BADC664B-813FFB0E44 | 12 | requirement_group |
| REQ-40F4DEEA9AA4BADC664B-6D2BA34116 | 17 | requirement_group |
| TEST-40F4DEEA9AA4BADC664B-A2E94225D0 | 22 | evidence_group |
| TEST-40F4DEEA9AA4BADC664B-55116AEEF9 | 55 | evidence_group |
| TEST-40F4DEEA9AA4BADC664B-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Convenience import list maps existing eligible core public names to their canonical identities/type aliases; no alternate handle/retry/trait authority or foreign re-export. Feature scope explicit under reviewed root and manifest.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [lib.contract.md](lib.contract.md) · [capability.contract.md](capability.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-40F4DEEA9AA4BADC664B-R149-01.** MUST expose only explicit reviewed allowlist from core-owned or approved direct foundational surfaces; no wildcard import of private validators, provider-owned mutable handles, method shadowing or direct transaction/model/query/provider re-export. Preserve type identity and method resolution between fully qualified and prelude calls.

**TEST-40F4DEEA9AA4BADC664B-R149-01 (NotRun; verifies REQ-40F4DEEA9AA4BADC664B-R149-01).** Compile future identical typed local consumer through prelude and fully qualified core names; independent type identity check and equivalent fixture semantics. Introduce similarly named provider trait into optional prelude draft; export/trait-resolution review fails rather than selecting alternative method, with no runtime hook on import.

**REQ-40F4DEEA9AA4BADC664B-R149-02.** MUST keep import free of side effects and separate compile-time symbol presence from required capability admission. New feature-qualified additions require public API compatibility evidence and cannot silently select an adapter or make unavailable G1-V operation appear admitted.

**TEST-40F4DEEA9AA4BADC664B-R149-02 (NotRun; verifies REQ-40F4DEEA9AA4BADC664B-R149-02).** Instrument provider and grant constructors before loading prelude only: all zero. After explicit volatile open use canonical public result; attempting gated SQL/network/durable operation through convenience import gives unsupported or compile-unavailable according to reviewed surface, no service created. Compare exact requested/effective report with fully qualified path.

### Applicability and open decisions

Prelude is ergonomic namespace only; not provider factory, registry approval, transaction implementation, policy, external ABI or format selector.

**Open before D4:** Reviewed concrete export set and compile-time identity tests, actual feature activation graph and compatibility baselines remain pending.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.

## Revision 214 — Scoped cancellation type aliases

**REQ-40F4DEEA9AA4BADC664B-R214-01.** The ergonomic prelude MUST reexport the same Core writer cancellation and observation types without a parallel implementation, default-on feature, factory, implicit authority or new dependencies.

**TEST-40F4DEEA9AA4BADC664B-R214-01.** Check ordinary g1-v prelude uses exact owner types; default-off compilation retains absence, and no authorization follows from import. Refer to the matching verified-file register for actual executed subsets; broader production and durable claims remain NotRun.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-40F4DEEA9AA4BADC664B-R223-01.** Mode3 named typed durable interface exports alongside shared inert structural types; importing any does not create policy, provider or lease.

**TEST-40F4DEEA9AA4BADC664B-R223-01 (verifies REQ-40F4DEEA9AA4BADC664B-R223-01).** Selected graph compilation, original independently selected Q0/G1V prelude tests. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
