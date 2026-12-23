---
document_id: "SDB-DOC-8762FB35EDF118AB485A"
title: "Rust contract: crates/samueldb-config/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-config/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-config/src/lib.contract.md"
implementation_path: "crates/samueldb-config/src/lib.rs"
parent_contract: "docs/implementation/crates/config.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8762FB35EDF118AB485A-813FFB0E44","REQ-8762FB35EDF118AB485A-6D2BA34116","REQ-8762FB35EDF118AB485A-R153-01","REQ-8762FB35EDF118AB485A-R153-02","REQ-8762FB35EDF118AB485A-R193-01","REQ-8762FB35EDF118AB485A-R194-01","REQ-8762FB35EDF118AB485A-R195-01","REQ-8762FB35EDF118AB485A-R195-02"]
test_ids: ["TEST-8762FB35EDF118AB485A-A2E94225D0","TEST-8762FB35EDF118AB485A-E3641F06A0","TEST-8762FB35EDF118AB485A-83E15902D6","TEST-8762FB35EDF118AB485A-R153-01","TEST-8762FB35EDF118AB485A-R153-02","TEST-8762FB35EDF118AB485A-R193-01","TEST-8762FB35EDF118AB485A-R194-01","TEST-8762FB35EDF118AB485A-R195-01","TEST-8762FB35EDF118AB485A-R195-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "a7286f07dc75437b5228f5dc04b59984e7f2b24afb308adcd0ad8ab0355bff34"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7c0441fa5d1950d8d548aa56d35e737498070cacf79c375e630dca408b0dfcfa"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8762FB35EDF118AB485A-813FFB0E44","REQ-8762FB35EDF118AB485A-6D2BA34116"],"dependency":["TEST-8762FB35EDF118AB485A-83E15902D6"],"verification":["TEST-8762FB35EDF118AB485A-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-8762FB35EDF118AB485A-R153-01","test":"TEST-8762FB35EDF118AB485A-R153-01","status":"NotRun"},{"requirement":"REQ-8762FB35EDF118AB485A-R153-02","test":"TEST-8762FB35EDF118AB485A-R153-02","status":"NotRun"},{"requirement":"REQ-8762FB35EDF118AB485A-R193-01","test":"TEST-8762FB35EDF118AB485A-R193-01","status":"NotRun"},{"requirement":"REQ-8762FB35EDF118AB485A-R194-01","test":"TEST-8762FB35EDF118AB485A-R194-01","status":"NotRun"},{"requirement":"REQ-8762FB35EDF118AB485A-R195-01","test":"TEST-8762FB35EDF118AB485A-R195-01","status":"NotRun"},{"requirement":"REQ-8762FB35EDF118AB485A-R195-02","test":"TEST-8762FB35EDF118AB485A-R195-02","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact façade view types, disclosure interface and chosen feature graph."}
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
r195_review: {"disposition":"CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["CFG0-BUDGET-INSPECT: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-config/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-config/src/lib.rs` · **Owner:** [config authority](../../../docs/implementation/crates/config.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the config boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for config; bind declared sibling modules (config, defaults, loader, reload, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Effective configuration and governed telemetry (R080)

Expose typed candidates and immutable validated snapshots; callers cannot manufacture admitted evidence from raw input types. Import and minimal feature builds do not read ambient configuration or activate providers.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**InspectEffectiveConfig(admitted immutable snapshot, field set, disclosure context) → projected provenance or nondisclosing refusal.** Bind requested fields to the snapshot revision; project permits before formatting or exposing source labels. A permitted typed quota returns its recorded source; credential bytes and credential-bearing locators remain private. Release snapshot reference after formatting, including sink failure.

## Paired interface R092 · U06

[Integration rule U06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u06) · [Counterpart](../../../crates/samueldb-server/src/lib.contract.md).

**U06 producer → Server Library (crates/samueldb-server/src/lib.rs).** Expose immutable EffectiveConfig evidence only from validated owner snapshot, separating redacted inspect view and actual admission proof. No library import reads further ambient configuration. A stale inspect result releases its snapshot without configuring a provider or listener.

## Implementation acceptance R096-OPS-08

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C08.** Inspect immutable effective configuration using read-only audit grant for allowed quota and origin fields; show exact qualified quota. Repeat requesting a key-bearing locator or presenting the inspect result to startup as validated configuration: no forbidden field and zero factory activation. End snapshot lease even if caller abandons output.

## End-to-end schedule R100-O01-3

[Implementation schedule O01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o01) · [Step 1](../../../crates/samueldb-config/src/defaults.contract.md#end-to-end-schedule-r100-o01-1) · [Step 2](../../../crates/samueldb-config/src/loader.contract.md#end-to-end-schedule-r100-o01-2). Documentary acceptance only; not executed.

**O01 · Handoff.** Expose only checked immutable config to caller when independently validated; seed plus inert overrides alone cannot start service. Exact supported embedded config remains local. A redacted inspect copy or unsupported profile must cause zero transport factory invocations; release inspection snapshot references whether admission succeeds or is refused.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Admitted-config façade sign-off.** Separately capture validated immutable configuration generation, approved redacted view and actual startup factory counters. Passing an inspect view or unvalidated seed to startup must be refused with zero factory calls; a previously checked exact embedded profile remains local. Release snapshot pins and no hidden effective fields reach output.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Expose immutable EffectiveProfile and ConfigEpoch only after owner admission; separate redacted inspection and typed override construction. Downstream startup consumes authoritative evidence, never a projection meant for diagnostics. Unsupported feature or stale candidate refuses before resources are activated; no ambient environment read or automatic provider load through importing the façade.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Redacted EffectiveProfile view or stale candidate cannot stand in for owner-admitted immutable snapshot. Refuse startup open before provider use and drop provisional view. Configuration inspection failure does not modify active generation. Retry after fresh validated publication with matching proof, not importing old slots, enabling unsupported providers or opening a weaker runtime.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Expose an effective profile and epoch snapshot separately from generation-bound validation and current readiness, with only approved redacted view fields offered to inspection. An effective environment value can be printed without qualifying provider startup. A consumer deriving admission must get approved owner context, not simply reconstruct the inspect view as mutable data or reuse an obsolete epoch.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Admitted immutable EffectiveProfile is required for G1-V direct scope, but hosted setup, live reload and protected provider admission are separate. Verify typed effective snapshot and projected inspection are not interchangeable capability; with unvalidated or unsupported profile open nothing. Requalify the real owner/host binding when adding capabilities instead of inheriting via public introspection.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Expose owned effective snapshot and override surfaces over core/resource/registry/error only, no re-export of server lifecycle, provider internals or writable objects. Validated authority evidence and redacted inspect view are separate. Without exact admitted scope, refuse downstream initialization; imports and public constructors cannot activate a provider or mint effective proof.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Effective profile worksheet.** Build one qualified G1-V immutable admitted profile and separately produce bounded redacted inspection view. Instrument owners to assert approved typed local use consumes admitted profile, while passing inspect view as admission creates no writable/runtime, network or provider context. Record public type/lease proof and actual factory count, keeping hosted/durable paths unrun.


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
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L95: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8762FB35EDF118AB485A-813FFB0E44 | 12 | requirement_group |
| REQ-8762FB35EDF118AB485A-6D2BA34116 | 17 | requirement_group |
| TEST-8762FB35EDF118AB485A-A2E94225D0 | 22 | evidence_group |
| TEST-8762FB35EDF118AB485A-E3641F06A0 | 55 | evidence_group |
| TEST-8762FB35EDF118AB485A-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/config.md](../../../docs/implementation/crates/config.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **InspectEffectiveConfig(admitted immutable snapshot, field set, disclosure context) → projected provenance or nondisclosing refusal.** Bind requested fields to the snapshot revision; project permits before formatting or exposing source labels. A permitted typed quota returns its recorded source; credential bytes and credential-bearing locators remain private. Release snapshot reference after formatting, including sink failure. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for config; bind declared sibling modules (config, defaults, loader, reload, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-8762FB35EDF118AB485A-813FFB0E44, REQ-8762FB35EDF118AB485A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: **Dependency guard:** Expose owned effective snapshot and override surfaces over core/resource/registry/error only, no re-export of server lifecycle, provider internals or writable objects. Validated authority evidence and redacted inspect view are separate. Without exact admitted scope, refuse downstream initialization; imports and public constructors cannot activate a provider or mint effective proof.; existing IDs TEST-8762FB35EDF118AB485A-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: **Failure decisions:** Redacted EffectiveProfile view or stale candidate cannot stand in for owner-admitted immutable snapshot. Refuse startup open before provider use and drop provisional view. Configuration inspection failure does not modify active generation. Retry after fresh validated publication with matching proof, not importing old slots, enabling unsupported providers or opening a weaker runtime. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: **Effective profile worksheet.** Build one qualified G1-V immutable admitted profile and separately produce bounded redacted inspection view. Instrument owners to assert approved typed local use consumes admitted profile, while passing inspect view as admission creates no writable/runtime, network or provider context. Record public type/lease proof and actual factory count, keeping hosted/durable paths unrun.; existing IDs TEST-8762FB35EDF118AB485A-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8762FB35EDF118AB485A-813FFB0E44, REQ-8762FB35EDF118AB485A-6D2BA34116 and existing verification identifiers TEST-8762FB35EDF118AB485A-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Owned config surface exposes admitted immutable effective values/provenance and qualified typed proposal APIs, without provider bootstrap.

Controlling and related design paths: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [validation.contract.md](validation.contract.md) · [loader.contract.md](loader.contract.md).

### Normative behaviour and paired acceptance

**REQ-8762FB35EDF118AB485A-R153-01.** The facade MUST gate effective configuration disclosure using the pinned snapshot and authorized field set, not ambient current values.

**TEST-8762FB35EDF118AB485A-R153-01 (NotRun; verifies REQ-8762FB35EDF118AB485A-R153-01).** NotRun: Inspect epoch 7 while active epoch 8 differs; only explicitly admitted epoch-7 provenance returned, with denied field omitted or refused.

**REQ-8762FB35EDF118AB485A-R153-02.** Public config API MUST exclude private loader/validation handles from broad re-exports.

**TEST-8762FB35EDF118AB485A-R153-02 (NotRun; verifies REQ-8762FB35EDF118AB485A-R153-02).** NotRun: Compile consumer attempting to bypass candidate validation by directly publishing through a loader helper; public surface rejects it.

### Applicability and remaining decisions

Facade owns config presentation and composition only; no direct filesystem or provider authority broadened.

**Open before D4:** Public visibility checks and disclosure projection cases remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose only immutable effective snapshot views bound to a field-scope grant. Copying a view into a narrower scope must project through the owner; it may not clone the loader's candidate representation or reload current field values.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [config.contract.md](config.contract.md) · [loader.contract.md](loader.contract.md).

**REQ-8762FB35EDF118AB485A-R193-01.** A previously authorized view cannot widen its field set when passed across a façade boundary.

**TEST-8762FB35EDF118AB485A-R193-01 (NotRun; verifies REQ-8762FB35EDF118AB485A-R193-01).** Acquire view with public endpoint scope; rotate configuration concurrently; its old scoped view presents old permitted value only, not newly configured secret field or ambient value.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact façade view types, disclosure interface and chosen feature graph..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### CFG0 inert library boundary and fixed projection

Explicitly selected cfg0-budget-inspect has one typed local entry InspectBudgetFixture(borrowed profile/registry, deployment/session/operation entries, HostCaps, Projection) -> InspectionOutcome. Semantic labels, not ABI. Sequential defaults selector -> validation shape/cap -> config scalar composition -> final projection. Request/response local typed scalars and enums only, no provider, callbacks, secret, live state, grant or authorization. Operational config façade/real field-scope grant and Error conversion remain separate. No fixture-to-EffectiveProfile conversion. Same-source private unit-test entry exercises this boundary without consumer/dependency/host. Accepted has two optional fixed facts filtered by Neither/DataOnly/OperationOnly/Both; Some copies exact effective bytes, explicit source, independent cap and historical host flag; unselected None. Rejected has bounded category only, no partial facts, fields or raw labels. Not authorization or live redactor. Always validate complete input regardless of projection, including Neither. No allocation or I/O, formatting/serialization, clock or publication; asynchronous cancellation/persistence/recovery not applicable fixed synchronous pure operation. Borrowed inputs immutable, simultaneous calls fully independent, no shared cache.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [367-r054-config-and-readiness-contract.md](../../../docs/implementation/367-r054-config-and-readiness-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [config.contract.md](config.contract.md) · [defaults.contract.md](defaults.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-8762FB35EDF118AB485A-R194-01.** The façade MUST return only requested valid fixture facts or bounded local refusal; no active grant, owner mutation or runtime secret/config route reachable.

**TEST-8762FB35EDF118AB485A-R194-01 (NotRun; verifies REQ-8762FB35EDF118AB485A-R194-01).** CFG0-L01 (proposed): valid Both yields exact pair; DataOnly/OperationOnly omit other; Neither omits both. Invalid operation rejects even Neither without partial result. Compare concurrent independent inputs with different overrides, no shared state. Static and eventual instrumented selected tests observe no I/O, heap allocation in inspection path or active provider/generation transition.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-config/src/lib.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): CFG0-BUDGET-INSPECT. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [config.contract.md](config.contract.md).

**REQ-8762FB35EDF118AB485A-R195-01.** Preserve the approved role boundary for CFG0-BUDGET-INSPECT; do not use its documented handoff to widen the component or assert execution.

**TEST-8762FB35EDF118AB485A-R195-01 (NotRun; verifies REQ-8762FB35EDF118AB485A-R195-01).** RV195-APPROVAL-lib.contract.md: verify this exact role against Rev194 scope membership CFG0-BUDGET-INSPECT; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 195 — Candidate design closure

For separate CFG1 selection, façade routes only an explicitly requested sterile fixture load/plan/apply adapter through loader and reload (no live API), exposing local typed result rather than conversion from generic CFG0 report. CFG0-alone still exposes only original inert inspection.

Controlling design references: [config.md](../../../docs/implementation/crates/config.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [loader.contract.md](loader.contract.md) · [reload.contract.md](reload.contract.md).

**REQ-8762FB35EDF118AB485A-R195-02.** CFG0-alone façade MUST not expose loader/reload or transition methods merely because CFG1 exists.

**TEST-8762FB35EDF118AB485A-R195-02 (NotRun; verifies REQ-8762FB35EDF118AB485A-R195-02).** With CFG0 alone inspect fixture and verify transition entry unavailable; CFG1 exact source input can create fixture plan, not real config.

**Design handoff disposition:** CFG1-FIXTURE-TRANSITION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 233 — Exact feature-selected inert façade

**REQ-8762FB35EDF118AB485A-R233-CFG-01.** CFG0 exposes the pure typed inspection API only, with fixed projection upon complete validation; CFG1 adds local borrowed fixture load/plan/apply only, requires explicit CFG0, default-off exports neither. The crate is no_std and Safe Rust; no allocator, I/O, host provider, runtime authority, real ConfigEpoch, grant or cross-package Error translation. Same-source fixtures only; no root workspace or lock activation. Scope remains the previously approved CFG0-BUDGET-INSPECT and/or CFG1-FIXTURE-TRANSITION exact local candidate only. No actual repository Cargo activation or deployment qualification.

**TEST-8762FB35EDF118AB485A-R233-CFG-01 (NotRun in design; verifies REQ-8762FB35EDF118AB485A-R233-CFG-01).** CFG0 all projections and invalid Neither, independent concurrent fixtures, CFG1 complete report transition and compiled feature absence, exact selected source/module graphs. Standalone isolated exact source and feature build evidence recorded separately from this design.
