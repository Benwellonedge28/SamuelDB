---
document_id: "SDB-DOC-5A6869CE09F80D57B602"
title: "Rust contract: crates/samueldb-registry/src/negotiation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/negotiation.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/negotiation.contract.md"
implementation_path: "crates/samueldb-registry/src/negotiation.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5A6869CE09F80D57B602-813FFB0E44","REQ-5A6869CE09F80D57B602-6D2BA34116","REQ-5A6869CE09F80D57B602-R149-01","REQ-5A6869CE09F80D57B602-R149-02","REQ-5A6869CE09F80D57B602-R223-01"]
test_ids: ["TEST-5A6869CE09F80D57B602-A2E94225D0","TEST-5A6869CE09F80D57B602-55116AEEF9","TEST-5A6869CE09F80D57B602-3C46EDE415","TEST-5A6869CE09F80D57B602-R149-01","TEST-5A6869CE09F80D57B602-R149-02","TEST-5A6869CE09F80D57B602-R223-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "6a9e564c578a3a304dd534354f72eeda236a79e26a5ba57877b09615aacede2c"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f58f7870e0e85da81eb1b171984480b0a01a99eb80d454d2a4ca8af992d5fcb9"
paired_requirement_tests: [{"requirement":"REQ-5A6869CE09F80D57B602-R149-01","test":"TEST-5A6869CE09F80D57B602-R149-01","status":"NotRun"},{"requirement":"REQ-5A6869CE09F80D57B602-R149-02","test":"TEST-5A6869CE09F80D57B602-R149-02","status":"NotRun"},{"requirement":"REQ-5A6869CE09F80D57B602-R223-01","test":"TEST-5A6869CE09F80D57B602-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/negotiation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/negotiation.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Required/optional features, supported versions and qualified available descriptors yield a selected mutually supported set.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reject missing mandatory capabilities before choosing a provider; report optional absences and apply stable existing selection policy without implicit downgrade.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Disjoint version ranges or an unqualified required capability produce no selected execution binding.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A caller requiring v2 with providers qualified only for v1 receives refusal, even if v1 parses the same payload.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Choose only a coherent qualified binding using the admitted selection policy. Provider A offering effect X and B offering codec Y cannot satisfy X+Y when neither is a compatible complete selection; fail without opening a port.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ChooseCompatibleSet(required and optional capabilities, generation-pinned qualified packages, exact consumer profile) → inert compatible offer or refusal.** Match prerequisites as one tuple; never combine separate candidates' partial qualifications for missing mandatory feature. Optional unsupported capability remains unavailable rather than activating an unreviewed alternative.

## Paired interface R091 · K12

[Integration rule K12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k12) · [Counterpart](../../../crates/samueldb-registry/src/registry.contract.md).

**K12 consumer ← Provider Registry (crates/samueldb-registry/src/registry.rs).** Choose a qualified exact capability bundle from one QualifiedRegistryView, with no mixing old and new evidence. A mandatory capability supplied only by a staged entry refuses without borrowing a port. A prior chosen offer must be revalidated before any later authority dispatch.

## Implementation acceptance R097-OPS-22

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D22.** View E has two providers each qualifying one of two mandatory operations, neither as a complete admitted combination. Refuse whole-bundle selection; do not splice partial authorities. A separately approved complete provider bundle may produce an inert offer at E, but a later E+1 binding requires revalidation before dispatch.

## End-to-end schedule R100-O04-2

[Implementation schedule O04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o04) · [Step 1](../../../crates/samueldb-registry/src/discovery.contract.md#end-to-end-schedule-r100-o04-1) · [Step 3](../../../crates/samueldb-registry/src/registry.contract.md#end-to-end-schedule-r100-o04-3). Documentary acceptance only; not executed.

**O04 · Select.** From independently approved active view select exact capability bundle A when compatible. Optional candidate B with only discovery evidence is ignored; if its claimed feature is mandatory, return Unsupported and acquire no execution handle. Return or release the scoped lookup lease once.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Registry tuple sign-off.** Independently enumerate positive whole bundle and split mandatory features across two providers. Exact compatible bundle may return an inert offer tied to one generation; split case must refuse and borrow zero ports. Later registry generation change invalidates old evidence before use; record current owner view and resource closure separately.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Take one generation-pinned qualified registry view and required/optional capability constraints; compare existing complete admitted tuples and then issue inert selection for revalidation before the provider use boundary. Mandatory feature missing from every full tuple blocks selection; no synthesis of capabilities across rivals or activation of observed but unapproved providers.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Required feature spread across unqualified partial tuples or a generation change makes selected offer unavailable. Discard inert selection and acquire no port; correct by re-negotiating complete qualified bundle against current view. Optional unsupported flags stay unavailable, never justify activation of unreviewed provider or falling back to unsupported semantics.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A negotiated scope can expose one exact mutually supported capability tuple from a pinned qualified view. Unsupported optional capability is visible only as permitted inert absence, not cause to widen other features or choose unreviewed code. Composite activation remains disabled until every required upstream proof exists; choosing compatible metadata alone cannot certify runtime or release behavior.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Provider selection must preserve exact separately qualified feature bundle, not assemble a new runtime from first-profile evidence. Observe generation binding and fail-closed behavior when only partial mandatory effects match. Unsupported optional provider remains unadvertised with no automatic fallback; direct locality, W1 transport and protected custody stay independent gates.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Consume already qualified descriptor facts in one generation using registry resource/error seams. Do not import actual transports, host platform or extension runtime to build a new capability tuple dynamically. Missing mandatory intersection stops negotiation; independently approved owner/composition route still needs its own authorization and current live binding.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Approved G1-V declaration permits typed volatile local capability only. Compare actual selection to independent table of required features and run single-feature substitutions requesting network, protected writer or durable receipt. Require explicit refusal with no engine construction for those requests, and no advertisement of a compatible optional bundle produced by mixing available flags.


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
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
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
| REQ-5A6869CE09F80D57B602-813FFB0E44 | 12 | requirement_group |
| REQ-5A6869CE09F80D57B602-6D2BA34116 | 17 | requirement_group |
| TEST-5A6869CE09F80D57B602-A2E94225D0 | 22 | evidence_group |
| TEST-5A6869CE09F80D57B602-55116AEEF9 | 55 | evidence_group |
| TEST-5A6869CE09F80D57B602-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Required and optional features/versions plus one generation-pinned set of independently qualified active provider bindings and caller profile → inert NegotiatedCapabilities offer or typed refusal. Revalidate offer before provider use; no port opens in negotiation.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [registry.contract.md](registry.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [provider.contract.md](provider.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [189-parallel-profile-qualification-matrix.md](../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md).

### Normative behaviour and paired verification

**REQ-5A6869CE09F80D57B602-R149-01.** MUST satisfy every mandatory capability and applicable version requirement in one admitted complete tuple; do not union mutually unqualified competitors, mix generations or manufacture missing effects from optional entries. Apply only the qualified selection policy, never unapproved downgrade/default.

**TEST-5A6869CE09F80D57B602-R149-01 (NotRun; verifies REQ-5A6869CE09F80D57B602-R149-01).** Request volatile operations read and write with a named compatible codec. Registry view E has provider A qualified read+codec only and B write+codec only; deny entire request, zero port loans. A separately qualified complete C at E can produce one inert offer; reorder candidates without changing admitted policy facts and check stable policy result.

**REQ-5A6869CE09F80D57B602-R149-02.** MUST report absent optional features according to permitted projection and bind offer to generation, exact provider identity/digest, profile and required mode. A mandatory capability supported only by an inert staged provider or an incompatible version refuses. Superseded offer cannot be used as current authority.

**TEST-5A6869CE09F80D57B602-R149-02 (NotRun; verifies REQ-5A6869CE09F80D57B602-R149-02).** Caller requires volatile v2 and optionally richer indexing. At E only active v2 basic provider is qualified; optional indexing absent, no change to mode or code loading. At E+1 retire that binding, leaving only v1 and an inert staged v2 candidate: stale E offer cannot be borrowed; fresh negotiation refuses required v2, no fallback or new activation.

### Applicability and open decisions

Static G1-V uses explicit volatile profile and prequalified memory binding only when admitted. General runtime negotiation, W1 transport offers and optional extensions require separate owner gates. Transport negotiation is not implemented here.

**Open before D4:** Review exact feature IDs/version-policy ordering, effect tuple composition and bounded selection policy; no new wire fields, runtime activation or implicit support claims. Actual first-profile negotiation acceptance remains NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-5A6869CE09F80D57B602-R223-01.** RequestedProfile::D1cId1 selects only the exact existing current root view binding and local durable role under captured scope. G1V and former Durable, Network, Protected requests refuse without fallback. Offer remains inert; exact view root, generation, descriptor, scope and provider borrow still independently validated by original counted acquisition.

**TEST-5A6869CE09F80D57B602-R223-01 (verifies REQ-5A6869CE09F80D57B602-R223-01).** exact_adapter_independent_facts_scope_and_predecessor and retirement_cancellation_counts_original_obligation_and_reuse_refuses. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.
