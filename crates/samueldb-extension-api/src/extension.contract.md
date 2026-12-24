---
document_id: "SDB-DOC-0CBC30E9E55072FEB890"
title: "Rust contract: crates/samueldb-extension-api/src/extension.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/extension.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/extension.contract.md"
implementation_path: "crates/samueldb-extension-api/src/extension.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0CBC30E9E55072FEB890-813FFB0E44","REQ-0CBC30E9E55072FEB890-6D2BA34116","REQ-0CBC30E9E55072FEB890-R153-01","REQ-0CBC30E9E55072FEB890-R153-02","REQ-0CBC30E9E55072FEB890-R193-01","REQ-0CBC30E9E55072FEB890-R195-01","REQ-0CBC30E9E55072FEB890-R196-01","REQ-0CBC30E9E55072FEB890-R233-01"]
test_ids: ["TEST-0CBC30E9E55072FEB890-A2E94225D0","TEST-0CBC30E9E55072FEB890-054E306228","TEST-0CBC30E9E55072FEB890-462CB555EF","TEST-0CBC30E9E55072FEB890-R153-01","TEST-0CBC30E9E55072FEB890-R153-02","TEST-0CBC30E9E55072FEB890-R193-01","TEST-0CBC30E9E55072FEB890-R195-01","TEST-0CBC30E9E55072FEB890-R196-01","TEST-0CBC30E9E55072FEB890-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "29dbdeaa13d39c9ce0523982c9814f715b7566fc5dc9d91a0f899ac2a5748b46"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d482749a8d412ae20f2a6d03f1bc8ea988ecf8310a6b923033f6d49459cc5c99"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0CBC30E9E55072FEB890-813FFB0E44","REQ-0CBC30E9E55072FEB890-6D2BA34116"],"dependency":["TEST-0CBC30E9E55072FEB890-462CB555EF"],"verification":["TEST-0CBC30E9E55072FEB890-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-0CBC30E9E55072FEB890-R153-01","test":"TEST-0CBC30E9E55072FEB890-R153-01","status":"NotRun"},{"requirement":"REQ-0CBC30E9E55072FEB890-R153-02","test":"TEST-0CBC30E9E55072FEB890-R153-02","status":"NotRun"},{"requirement":"REQ-0CBC30E9E55072FEB890-R193-01","test":"TEST-0CBC30E9E55072FEB890-R193-01","status":"NotRun"},{"requirement":"REQ-0CBC30E9E55072FEB890-R195-01","test":"TEST-0CBC30E9E55072FEB890-R195-01","status":"NotRun"},{"requirement":"REQ-0CBC30E9E55072FEB890-R196-01","test":"TEST-0CBC30E9E55072FEB890-R196-01","status":"NotRun"},{"requirement":"REQ-0CBC30E9E55072FEB890-R233-01","test":"TEST-0CBC30E9E55072FEB890-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Qualified safe host graph, actual execution/artifact interface and result release barrier."}
r195_review: {"disposition":"EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["EXT0-BOOL-DESC: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/extension.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/extension.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized signed manifest and bounded typed input → validated result or activation proposal

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check deterministic imports, Safe Rust host/runtime profile, charge resources and validate output before use

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported/Denied on missing safe runtime or unapproved capability

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Plugin attempting unauthorized effect denied with no mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Extension identity and pure execution (R081)

Bind execution to exact validated artifact, implementation profile and typed invocation, and hand result to normal publication gates only after type and resource checks. A candidate manifest that validates but is not activated cannot run. A trap or malformed output releases the private result and cannot trigger fallback provider execution.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M29-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-007), [M29-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m29-008).

Separate extension operator lowering and frontend parsing from engine admission: language adapters create inert typed candidates; operator requests need a qualified effect and semantic definition. Unknown operator law or unsupported lowering refuses the candidate instead of executing host code inferred from the language name.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BindExtensionInvocation(active artifact, scoped typed input, reservation budget, frozen context) → invocation proof or refusal.** Verify exact artifact identity and granted interface before reserving and dispatching, then retain no foreign effects on refusal. Valid qualified pure invocation reaches its sandbox; losing active qualification blocks entry without fallback to native code.

## Paired interface R091 · K10

[Integration rule K10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k10) · [Counterpart](../../../crates/samueldb-extension-api/src/lifecycle.contract.md).

**K10 consumer ← Extension Lifecycle (crates/samueldb-extension-api/src/lifecycle.rs).** Match ActivationBinding with current generation and invocation scope and reserve budget before executing admitted profile. Binding from staged or revoked generation fails before host work; trap drops private output with no native fallback.

## Implementation acceptance R096-OPS-10

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C10.** A qualified immutable pure artifact and correctly typed inputs can produce one private typed result under its invocation lease. Replace expected artifact digest or remove publication rights mid-flight: either no execution on digest mismatch or no published value on late denial. No native substitute executes, and release both input reservation and staged result buffers.

## End-to-end schedule R099-O06-3

[Implementation schedule O06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o06) · [Step 1](../../../crates/samueldb-extension-api/src/manifest.contract.md#end-to-end-schedule-r099-o06-1) · [Step 2](../../../crates/samueldb-extension-api/src/lifecycle.contract.md#end-to-end-schedule-r099-o06-2). Documentary acceptance only; not executed.

**O06 · Execute reserved scope.** Match current activated binding, typed input and budget before sandbox execution; positive gives one private checked return value. Revoked/different artifact fails before entry or output according to transition point; no native fallback and no runtime profile enabled by this schedule. Release invocation and result reservations.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Invocation sign-off.** Under a separately qualified optional fixture bind actual activation generation and runtime used to exact artifact, scoped input and resource grant. Change artifact or withdraw output entitlement before publication in distinct controls. Require no evaluator entry for mismatch, zero public bytes for late withdrawal, and independently show no native fallback or leaked evaluator state.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Depend on admitted PluginState, exact immutable artifact and typed scope/budget before invoking qualified optional executor. Keep computed data private until result validation and current permission/publication gate transfer. Missing active binding or failed/canceled invocation must not auto-load another artifact or switch to native; no durable receipt emerges from computation alone.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unqualified artifact or revoked invocation before entry refuses before sandbox acquisition; invalid result/trap after execution retires private buffers and yields no authorized publication or native fallback. If output permission changes before release, discard computed private value without claiming undo of independently committed data; later call needs new exact qualified admission.

## Master clause reconciliation R118 M22-010

[Pinned master clause M22-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1109-L1109) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m22-010). Reviewed-partial; design only, runtime NotRun.

An untrusted-capable profile cannot use host process reachability as an implementation shortcut. The admitted qualified execution path receives typed scoped inputs, bounded host mediation only if explicitly allowed, and private output checked before release. Any missing qualified isolation, unexpected effect surface or abandoned private output causes explicit refusal/trap; no native substitute or automatic host retry.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional qualified PEX1 invocation must prove fixed artifact, typed ownership, bounded deterministic execution and separate live output gate; G1-V does not require it. If unmet, keep invocation unavailable rather than enabling native callback or host provider. Requalify after artifact, cost, dependency or effect changes; private evaluation success never substitutes for publication permission.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Use qualified registry binding, current security scope, typed payload and resource/core contracts. No direct query/storage/WAL or platform/native executor edge to satisfy missing runtime qualification. If artifact/effect or activation admission cannot be proved, refuse before evaluation and never switch to ambient native capabilities or rerun committed materialization.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Invocation activation worksheet.** Optional qualified fixture exact artifact version and typed input produce one checked private value. Change artifact digest before executor admission or revoke output scope after private compute in paired controls, expecting respectively zero entry and zero publication. Retain actual qualified runtime identity, owner/allocation and independent sink counts; no fallback execution proof.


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
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/extension.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0CBC30E9E55072FEB890-813FFB0E44 | 12 | requirement_group |
| REQ-0CBC30E9E55072FEB890-6D2BA34116 | 17 | requirement_group |
| TEST-0CBC30E9E55072FEB890-A2E94225D0 | 22 | evidence_group |
| TEST-0CBC30E9E55072FEB890-054E306228 | 61 | evidence_group |
| TEST-0CBC30E9E55072FEB890-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **BindExtensionInvocation(active artifact, scoped typed input, reservation budget, frozen context) → invocation proof or refusal.** Verify exact artifact identity and granted interface before reserving and dispatching, then retain no foreign effects on refusal. Valid qualified pure invocation reaches its sandbox; losing active qualification blocks entry without fallback to native code. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check deterministic imports, Safe Rust host/runtime profile, charge resources and validate output before use; existing IDs REQ-0CBC30E9E55072FEB890-813FFB0E44, REQ-0CBC30E9E55072FEB890-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: **Dependency guard:** Use qualified registry binding, current security scope, typed payload and resource/core contracts. No direct query/storage/WAL or platform/native executor edge to satisfy missing runtime qualification. If artifact/effect or activation admission cannot be proved, refuse before evaluation and never switch to ambient native capabilities or rerun committed materialization.; existing IDs TEST-0CBC30E9E55072FEB890-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: **Failure decisions:** Unqualified artifact or revoked invocation before entry refuses before sandbox acquisition; invalid result/trap after execution retires private buffers and yields no authorized publication or native fallback. If output permission changes before release, discard computed private value without claiming undo of independently committed data; later call needs new exact qualified admission. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Invocation activation worksheet.** Optional qualified fixture exact artifact version and typed input produce one checked private value. Change artifact digest before executor admission or revoke output scope after private compute in paired controls, expecting respectively zero entry and zero publication. Retain actual qualified runtime identity, owner/allocation and independent sink counts; no fallback execution proof.; existing IDs TEST-0CBC30E9E55072FEB890-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0CBC30E9E55072FEB890-813FFB0E44, REQ-0CBC30E9E55072FEB890-6D2BA34116 and existing verification identifiers TEST-0CBC30E9E55072FEB890-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

BindExtensionInvocation consumes current active artifact, scoped typed input, reserved budget and frozen context; yields binding or refusal.

Controlling and related design paths: [lifecycle.contract.md](lifecycle.contract.md) · [capability.contract.md](capability.contract.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-0CBC30E9E55072FEB890-R153-01.** Execution MUST match exact active artifact and scope, not an inert staged manifest.

**TEST-0CBC30E9E55072FEB890-R153-01 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R153-01).** NotRun: Supply valid signed manifest from staged candidate instead of current activation binding; assert no sandbox dispatch and no host mutation.

**REQ-0CBC30E9E55072FEB890-R153-02.** Sandbox trap MUST discard private output and MUST NOT trigger native fallback.

**TEST-0CBC30E9E55072FEB890-R153-02 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R153-02).** NotRun: Trigger a candidate trap after private value staging and before output; assert no output, no native call, resource baseline restored.

### Applicability and remaining decisions

Registry and lifecycle own activation; execution never invents an activation descriptor.

**Open before D4:** Actual qualified host/runtime profile and trap cleanup remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Acquire an exact qualified artifact pin and invocation-scoped capability set before submitting to selected host. Keep private prepared output distinct from accepted emitted result and discard it on trap or cancellation; public release requires its own current approval and negotiated result shape.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [capability.contract.md](capability.contract.md) · [lifecycle.contract.md](lifecycle.contract.md).

**REQ-0CBC30E9E55072FEB890-R193-01.** Trap cleanup must drain only the current invocation and cannot reroute into another execution host.

**TEST-0CBC30E9E55072FEB890-R193-01 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R193-01).** Invocation A produces private candidate then traps; host B supports same display function but is not admitted. Verify zero B calls and no output transfer, while A's resources drain.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Qualified safe host graph, actual execution/artifact interface and result release barrier..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### EXT0-BOOL-DESC selected local contract

Own composition of inert manifest/version/effect validation, graph proof then private evaluator through explicit same-input borrows and caller-owned scratch. No active artifacts or execution host, despite local fixture evaluation; runtime activation remains unavailable. Successful scalar cannot be transformed into authoritative mutation.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md) · [manifest.contract.md](manifest.contract.md) · [version.contract.md](version.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [capability.contract.md](capability.contract.md) · [pure_validation.contract.md](pure_validation.contract.md) · [pure_eval.contract.md](pure_eval.contract.md) · [portable_function.contract.md](portable_function.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-0CBC30E9E55072FEB890-R195-01.** The selected local interpreter MUST not load or dispatch a host artifact.

**TEST-0CBC30E9E55072FEB890-R195-01 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R195-01).** Valid descriptor + graph Const(false) returns false with fuel1; invalid effect descriptor never invokes evaluator; verify no provider I/O and no release of partial result on failure.

**Design handoff disposition:** EXT0-BOOL-DESC scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-extension-api/src/extension.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXT0-BOOL-DESC. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0CBC30E9E55072FEB890-R196-01.** Preserve exact approved role crates/samueldb-extension-api/src/extension.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0CBC30E9E55072FEB890-R196-01 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-extension-api/src/extension.contract.md membership and scope EXT0-BOOL-DESC with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Inert descriptor-to-evaluator local composition

**REQ-0CBC30E9E55072FEB890-R233-01.** Compose exact descriptor version/effect/length admission, complete borrowed graph proof and local scalar adapter in that order. No runtime artifact, host callback, authority, registration or mutation. No retries or approximation.

**TEST-0CBC30E9E55072FEB890-R233-01 (NotRun; verifies REQ-0CBC30E9E55072FEB890-R233-01).** Exact Const(false/true) yields scalar and consumes one valid visit; effectful/version mismatch never reaches graph or evaluation. Scratch state and allowance unchanged on descriptor refusal.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
