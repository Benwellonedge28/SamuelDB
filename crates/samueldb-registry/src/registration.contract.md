---
document_id: "SDB-DOC-333B12F65B39806C79AD"
title: "Rust contract: crates/samueldb-registry/src/registration.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 161
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/registration.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/registration.contract.md"
implementation_path: "crates/samueldb-registry/src/registration.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-333B12F65B39806C79AD-813FFB0E44","REQ-333B12F65B39806C79AD-6D2BA34116","REQ-333B12F65B39806C79AD-R149-01","REQ-333B12F65B39806C79AD-R149-02","REQ-333B12F65B39806C79AD-R158-01","REQ-333B12F65B39806C79AD-R161-01"]
test_ids: ["TEST-333B12F65B39806C79AD-A2E94225D0","TEST-333B12F65B39806C79AD-9FC8F8A341","TEST-333B12F65B39806C79AD-462CB555EF","TEST-333B12F65B39806C79AD-R149-01","TEST-333B12F65B39806C79AD-R149-02","TEST-333B12F65B39806C79AD-R158-01","TEST-333B12F65B39806C79AD-R161-01"]
referenced_requirement_ids: ["F01","F53","P099"]
prior_document_sha256: "55f061dcc7af91cd8239ab7036a93f73078bc4c09336f1f44d2fdbf663aa6339"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e8114bd784a73c79aa4034a0ea5d6ebec0fffbdc3fd716cc35d632770c120edf"
paired_requirement_tests: [{"requirement":"REQ-333B12F65B39806C79AD-R149-01","test":"TEST-333B12F65B39806C79AD-R149-01","status":"NotRun"},{"requirement":"REQ-333B12F65B39806C79AD-R149-02","test":"TEST-333B12F65B39806C79AD-R149-02","status":"NotRun"},{"requirement":"REQ-333B12F65B39806C79AD-R158-01","test":"TEST-333B12F65B39806C79AD-R158-01","status":"NotRun"},{"requirement":"REQ-333B12F65B39806C79AD-R161-01","test":"TEST-333B12F65B39806C79AD-R161-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/registration.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/registration.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Provider manifest, exact version and trust/effect evidence yield a staged install plan with no executable authority.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check uniqueness, supported kind, trust and declared effects before staging; activation is a separately authorized transition.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Duplicate IDs, unsupported format or unverifiable evidence leave no executable registration, partial installation or external effect.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Provide two different descriptors claiming the same identity and confirm the second never becomes discoverable as active.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Hold exact artifact identity from inspect through activation; recheck digest, generation and authorization at the activation fence. Replacing artifact bytes after validation must leave the old active binding unchanged.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-021](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-021), [M05-023](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-023), [M56-021](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-021).

Validate canonical role key and qualified effect set before activation with current registry version. Adding entries under approved budget is semantic extension rather than a fixed globally enumerable ceiling. A staged manifest containing aliases for an active required binding cannot shadow it, and rejection leaves the previous authority and capability discovery intact.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**StageRegistration(manifest, verified artifact/effect evidence, catalog generation) → immutable staged registration or refusal.** Validate advertised effects and exact provider kind before writing staged evidence. A validly signed storage descriptor pointing to unqualified native glue refuses under Safe Rust closure; staging never loads arbitrary code or activates the provider.

## Paired interface R089 · O05

[Integration rule O05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o05) · [Counterpart](../../../crates/samueldb-extension-api/src/manifest.contract.md).

**O05 consumer ← Extension Manifest (crates/samueldb-extension-api/src/manifest.rs).** Verify attribution matches artifact and exact capability declaration, then apply registry profile ownership and expected generation before producing staging metadata. Valid inert candidate may stage; one unqualified runtime edge refuses before activation or resource loading. No private inspection resource crosses as a provider handle.

## Implementation acceptance R096-OPS-19

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C19.** Exact approved profile and artifact/effect proof produce one inert staged descriptor at generation E. Replace artifact bytes without replacing proof or assert an unsupported effect: no staged entry or live provider initialization. Drop temporary trust metadata; successful staging does not allocate a callable implementation or publish a new generation.

## End-to-end schedule R099-O05-2

[Implementation schedule O05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o05) · [Step 1](../../../crates/samueldb-registry/src/descriptor.contract.md#end-to-end-schedule-r099-o05-1) · [Step 3](../../../crates/samueldb-registry/src/provider.contract.md#end-to-end-schedule-r099-o05-3). Documentary acceptance only; not executed.

**O05 · Stage authorized candidate.** Match descriptor and exact artifact proof to approved catalog context, then publish inert staging only. Introduce a mismatched artifact before registration: zero stage and zero activation. Return owner status and canonical candidate identity; release temporary trust evidence.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Registration sign-off.** Capture exact descriptor, artifact/effect proof and owner stage record, plus independent activated-view before/after. Valid staging yields no executable path, while signature with mismatched digest or unqualified effect refuses before stage. Verify zero loader/port calls and no published generation on the negative control.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Check approved descriptor/artifact/effect and trust evidence at the registry boundary, then return inert InstallPlan keyed to exact predecessor or registration scope. Active owner publication is a later explicit transition, not implied by decoding, discovery or stage output. Missing critical compatibility/Safe Rust evidence blocks staging without loading code or selecting native glue.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Candidate with exact signature but mismatched artifact or missing qualification is refused without stage/activation; release inspection refs. If successfully staged plan is stale by later use, revalidate under current owner generation and never install automatically. Missing activation response requires owner disposition lookup under original request identity before reattempt, not an inferred active binding.

## Master clause reconciliation R118 M22-009

[Pinned master clause M22-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1107-L1107) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m22-009). Reviewed-partial; design only, runtime NotRun.

Registration policy shall establish exact descriptor identity, required trust/effect evidence and candidate scope before recording inert InstallPlan. Valid review in a test or isolated profile does not authorize production binding. Mark registration separately from activation generation, including when source and target have the same friendly name; unauthorized or stale stage cannot be repaired by implicit provider loading.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V may use explicitly admitted volatile provider on its static first slice; optional registration/install plans are separate and inert. Require trusted exact descriptor/artifact/effect qualification plus stage-vs-activation owner evidence before exposing that path. If absent, registration/staging remains unavailable or inert only as qualified, without loading or activating provider.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Registry receives externally validated artifact/effect/trust evidence, using only existing resource/error edges to stage InstallPlan. No direct extension API, core, security or platform import to verify/execute code or approve its own lifecycle. Unsupported registration refuses before staging; inert accepted plan does not confer active provider privileges.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Registration evidence worksheet.** Matching approved artifact/effect witness and exact immutable descriptor can produce one staged owner registration at generation R. Replace artifact without proof or request unqualified effect in controls, requiring no stage record or code/port startup. Independently inspect registry activation generation and gather stage/cleanup records without confusing InstallPlan with runtime readiness.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-005 · User-defined semantic value](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-005)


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
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-333B12F65B39806C79AD-813FFB0E44 | 12 | requirement_group |
| REQ-333B12F65B39806C79AD-6D2BA34116 | 17 | requirement_group |
| TEST-333B12F65B39806C79AD-A2E94225D0 | 22 | evidence_group |
| TEST-333B12F65B39806C79AD-9FC8F8A341 | 61 | evidence_group |
| TEST-333B12F65B39806C79AD-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Validated immutable descriptor plus exact artifact identity, trust/effect/conformance evidence and expected registry generation → bounded private staged InstallPlan or refusal. Registration checks supplied authoritative evidence, but security/qualification owners decide trust and effects; only registry publication performs authorized activation.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [descriptor.contract.md](descriptor.contract.md) · [registry.contract.md](registry.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md).

### Normative behaviour and paired verification

**REQ-333B12F65B39806C79AD-R149-01.** MUST validate required descriptor metadata, uniqueness, supported kind/effects, matching artifact digest, external trust/qualification and applicable Safe Rust closure before staging. Signed artifact is publisher/provenance evidence, not authorization or executable readiness. Stage only exact bytes/evidence under scoped budget, with no provider work.

**TEST-333B12F65B39806C79AD-R149-01 (NotRun; verifies REQ-333B12F65B39806C79AD-R149-01).** Stage synthetic version v1 digest D with matching approved evidence at R when its qualified profile permits stage. Present same ID/version with different digest D2, then a signed but unsupported effect/native linkage; both refuse without replacing D or starting code. Verify the retained stage references exact digest and independent factory/port counters remain zero.

**REQ-333B12F65B39806C79AD-R149-02.** MUST keep InstallPlan immutable, nonexecuting and predecessor-bound; later activation rechecks exact digest, authorization, current generation and eligibility. Invalid/stale plan cannot be replayed under a new generation or treated as successful activation because a response is missing; resolve any actual owner activation by original scope/identity.

**TEST-333B12F65B39806C79AD-R149-02 (NotRun; verifies REQ-333B12F65B39806C79AD-R149-02).** Stage P at generation 6, replace the artifact bytes before use and advance generation independently. Registration plan remains P and cannot authorize replacement or stale CAS. Inject lost response only after a separate activation attempt; owner lookup for original request is required rather than automatic restart, and action count must not duplicate.

### Applicability and open decisions

Explicit dynamic staging/activation is optional and not part of baseline G1-V; only reviewed static metadata may feed that profile. No native glue, extension execution, credential lookup, network operation or product effect is admitted from manifest inspection.

**Open before D4:** Exact plan representation and qualified artifact/effect evidence, authorized publication/resolve interfaces and retirement policy require review in their named profiles. All registration/runtime cases remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For the explicit G1-V module cell registration is only the inert exact approved local-static binding metadata handoff into the registry owner; use approved compiled adapter identity, descriptor/effect/role scope and current predecessor evidence as defined by registry R156/R157. No package download, discovery, signature verifier, native loading, install plan execution or dynamic activation is part of this source branch. General external-artifact InstallPlan obligations remain for separately qualified profiles; they do not create first-profile constructors or bypass bootstrap authority. Metadata validation returns exact candidate or refusal, with no lease or Ready; registry alone checks active binding and Pending→Adopted.

Controlling design references: [registry.contract.md](registry.contract.md) · [provider.contract.md](provider.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-333B12F65B39806C79AD-R158-01.** G1-V registration MUST use approved static candidate evidence without activating external/dynamic artifact installation or admitting provider from inert metadata.

**TEST-333B12F65B39806C79AD-R158-01 (NotRun; verifies REQ-333B12F65B39806C79AD-R158-01).** NotRun: Submit reviewed static binding A with exact descriptor, observe candidate only and zero adapter calls until owner binding/open. Supply dynamic install request with matching role label, assert Unsupported with zero downloader/discovery/loader calls and no lease or active generation change.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For mode3 use existing static registration as inert owner input: exact adapter/build/profile/root-scope/role provenance and reviewed predecessor generation, plus independent provider evidence references. This is a catalogue candidate, not an active provider, no package load, no credential fetch, no external installation. Registry owner separately publishes an admitted binding and controls lease adoption; physical provider qualifies writer/root separately. A mode2 registration cannot be relabelled as mode3.

Controlling design references: [registry.contract.md](registry.contract.md) · [provider.contract.md](provider.contract.md) · [provider_set.contract.md](../../samueldb-composition/src/ports/provider_set.contract.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-333B12F65B39806C79AD-R161-01.** MUST keep mode3 static metadata registration separate from live binding and physical provider qualification.

**TEST-333B12F65B39806C79AD-R161-01 (NotRun; verifies REQ-333B12F65B39806C79AD-R161-01).** Proposed NotRun: submit a valid inert mode3 registration with absent active owner binding or mismatched provider proof; record only candidate/refusal, no acquired port or Ready.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
