---
document_id: "SDB-DOC-32D25D9B0B2379DA8F30"
title: "Rust contract: crates/samueldb-core/src/database_builder.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/database_builder.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/database_builder.contract.md"
implementation_path: "crates/samueldb-core/src/database_builder.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-32D25D9B0B2379DA8F30-813FFB0E44","REQ-32D25D9B0B2379DA8F30-6D2BA34116","REQ-32D25D9B0B2379DA8F30-R149-01","REQ-32D25D9B0B2379DA8F30-R149-02","REQ-32D25D9B0B2379DA8F30-R156-01","REQ-32D25D9B0B2379DA8F30-R157-01","REQ-32D25D9B0B2379DA8F30-R223-01"]
test_ids: ["TEST-32D25D9B0B2379DA8F30-A2E94225D0","TEST-32D25D9B0B2379DA8F30-FCECD3959D","TEST-32D25D9B0B2379DA8F30-R149-01","TEST-32D25D9B0B2379DA8F30-R149-02","TEST-32D25D9B0B2379DA8F30-R156-01","TEST-32D25D9B0B2379DA8F30-R157-01","TEST-32D25D9B0B2379DA8F30-R223-01"]
referenced_requirement_ids: ["F01","F04","F20","P099"]
prior_document_sha256: "ee12ad6546389a4501190fe3cee0b79ab44fe2f91641fd68dc480af1803f248c"
source_revision: "Rev145"
coverage_status: "R157 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2de4df67b6b55cd314094038bbdfe40652f35e9e0db1233591a0f4fae18c4994"
paired_requirement_tests: [{"requirement":"REQ-32D25D9B0B2379DA8F30-R149-01","test":"TEST-32D25D9B0B2379DA8F30-R149-01","status":"NotRun"},{"requirement":"REQ-32D25D9B0B2379DA8F30-R149-02","test":"TEST-32D25D9B0B2379DA8F30-R149-02","status":"NotRun"},{"requirement":"REQ-32D25D9B0B2379DA8F30-R156-01","test":"TEST-32D25D9B0B2379DA8F30-R156-01","status":"NotRun"},{"requirement":"REQ-32D25D9B0B2379DA8F30-R157-01","test":"TEST-32D25D9B0B2379DA8F30-R157-01","status":"NotRun"},{"requirement":"REQ-32D25D9B0B2379DA8F30-R223-01","test":"TEST-32D25D9B0B2379DA8F30-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/database_builder.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/database_builder.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed configuration layers and host capabilities yield an immutable validated OpenContext.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply compiled, deployment, session and operation precedence, with later restrictions narrowing rather than silently widening limits or privilege.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Duplicate, malformed or unknown mandatory configuration returns a diagnostic with no I/O, grant or registry mutation.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** With deployment memory 32 and session limit 16, operation request for 24 cannot yield a 24-unit grant.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Build the effective plan without opening storage or network. A higher layer may narrow the deployed maximum but cannot grant capabilities absent from policy; the resulting plan carries the configuration edition to admission. Test a stale builder after the deployment tightens, and verify no provider opens even when the old configuration parsed successfully.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-002), [M05-024](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-024), [M05-025](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-025), [M05-027](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-027), [M56-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-010).

Compile an admission plan from effective policy and measured host budgets before side effects; use checked arithmetic for narrowing client sizes to host allocation widths. A tighter operation grant may refuse 1 MiB while the same encoded representation remains valid under a larger qualified grant. Expose effective governing limit and source only where authorized, without treating system memory as available capacity.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: explicit profile request, typed injected dependencies and checked local grant. Output: effect-free plan carrying admitted provider and configuration revisions. Apply narrowing before reservation, reject an operation budget above deployment permission, and require current plan identity at open. Two identical compilations of the same request yield equal required-role declarations; a replacement provider at the same display name must not satisfy old qualification automatically.

## Paired interface R092 · R01

[Integration rule R01](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r01) · [Counterpart](../../../crates/samueldb-composition/src/profile/mod.contract.md).

R01 producer for composition/src/profile/mod: issue inert typed intent carrying required capability roles, expected host/profile and explicit permission ceilings. Resolve approved options before handing off but do not start provider or reserve writer. An exact durable request with an absent barrier remains an unmet required role, not an instruction to open a volatile database.

## Implementation acceptance R095-ROOT-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-02. Fix approved max output 24 units and op request 12; a built inert candidate records 12 and source of both restrictions without any provider opens. Repeat with requested 25 and verify typed pre-effect budget/permission refusal, not a quietly truncated accepted response. If config revision changes before activation, require revalidation even when incoming parameters match.

## End-to-end schedule R098-T01-1

[Implementation schedule T01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t01) · [Step 2](../../../crates/samueldb-composition/src/ports/provider_set.contract.md#end-to-end-schedule-r098-t01-2) · [Step 3](../../../crates/samueldb-core/src/database.contract.md#end-to-end-schedule-r098-t01-3). Documentary acceptance only; not executed.

T01 · Step 1 of 3, freeze explicit request. Fixture config G produces an exact volatile G1-V request, allowed process-local port and synthetic principal; record G, immutable requested capabilities and no starts. Advance config to G+1 before the activation leg without widening allowed roles. Builder retains only inert request/diagnostics; a mandatory durable flag in either generation must fail independently and cannot fall back to G1-V.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Record the exact caller-selected volatile requirement set and synthetic host principal/grant before any provider open or reservation. A mandatory persistence, listener, exported retry, backup or WAL capability produces pre-open refusal and zero such calls, not a reshaped volatile request. A separate explicitly volatile attempt must start at genesis under current configuration and may reuse no admission evidence from a refused or stale configuration.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build typed configuration resolution and platform capability input first, without opening the engine. Narrow restrictions in precedence order, reject unknown mandatory input, and emit the immutable validated OpenContext to the database façade. A configuration label does not supply a missing capability or store proof and must not invoke any provider on refusal.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A fully recognized typed configuration that only narrows restrictions and agrees with qualified available capabilities may yield an inert OpenContext. Unknown mandatory option, widened restriction or unsupported required capability refuses without invoking provider construction. Drop draft configuration state without exposing private store information; rebuild only from corrected explicit inputs and fresh host qualification rather than defaulting the missing requirement.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/01-profiles-and-defaults.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Distinguish G1-V explicit volatile selection, independently qualified synthetic D1C and later separate optional profiles at validation. Parse and freeze permission-narrowing configuration before opening an engine. If the durable profile cannot be qualified, refusal is the returned result; no well-formed configuration allows replacing the target or defaulting to G1-V.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V admission is a blocking first-build seam. Use the profile/defaults and G1-V embedded API docs to verify explicit no-durability selection and immutable validated config before passing a scoped open context. Missing required inputs or fallback to any other engine blocks entry; remain unopened without I/O or listener creation.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only the core-owned typed state and approved registry/resource/error seams; actual config resolution and host evidence can be supplied through existing inputs without adding direct core dependencies on composition, config or platform. If mandatory qualified context is incomplete, refuse before calling the engine port rather than opening autofilled storage.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-OPEN-HANDOVER: Instrument all provider-open, root allocation and writer admission calls. Attempt LV1 with a durable requirement on the reference volatile provider before an explicit volatile open. Retain an ordered call trace showing zero calls on refusal and exactly one admitted volatile root path on the second request; distinguish unsupported capability from a failed provider.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L41: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: G1-V first-build evidence R102 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-32D25D9B0B2379DA8F30-813FFB0E44 | 12 | requirement_group |
| REQ-32D25D9B0B2379DA8F30-6D2BA34116 | 17 | requirement_group |
| TEST-32D25D9B0B2379DA8F30-A2E94225D0 | 22 | evidence_group |
| TEST-32D25D9B0B2379DA8F30-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes typed compiled/deployment/session/operation requests, admitted host/provider qualification and resource/registry constraints to construct effect-free validated OpenContext plan with selected profile, source layer per field, policy/config generation and current provider evidence. Opening is owned by database; granting by resource.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [capability.contract.md](capability.contract.md) · [database.contract.md](database.contract.md) · [budget.contract.md](../../samueldb-resource/src/budget.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md).

### Normative behaviour and paired verification

**REQ-32D25D9B0B2379DA8F30-R149-01.** MUST apply precedence compiled profile → approved deployment → session restrictions → per-operation requests, with later restrictions only narrowing approved maxima, role and guarantees. Reject malformed, duplicate or unknown critical fields and unsupported required features without I/O, grant reservation, registry mutation or invisible truncation.

**TEST-32D25D9B0B2379DA8F30-R149-01 (NotRun; verifies REQ-32D25D9B0B2379DA8F30-R149-01).** Fixture deployment memory cap 32 MiB, session cap 16 MiB, operation asks 24 MiB; no admitted 24-MiB plan. Explicit 8-MiB request yields an effective bounded plan with source layers and no resource debit. Independently feed duplicate field and unknown mandatory option; typed refusal with no port or writer hook.

**REQ-32D25D9B0B2379DA8F30-R149-02.** MUST retain redacted plan identity/config edition and exact provider qualification revision for later current-check. A valid stale plan is not admission authority; replacement provider at same display name or tightened policy requires rebuild/revalidation from current inputs, not automatic substitution.

**TEST-32D25D9B0B2379DA8F30-R149-02 (NotRun; verifies REQ-32D25D9B0B2379DA8F30-R149-02).** Construct plan P under epoch 7/provider X then deploy epoch 8 lowered memory cap with provider Y same display label. Try P: no port-open, provider activation or grant, current-check refusal. Rebuild with valid scope and supported narrower request under epoch 8; compare plan identity and actual recorded provider revision.

### Applicability and open decisions

Builder does not own config file parsing/I/O, privilege grants, live registry, platform or composition implementation. Only typed already supplied deterministic inputs accepted; no new fixed semantic resource limits.

**Open before D4:** Typed config field definitions, plan sealed construction and activation interface need exact review with registry/resource owners; no executable builder or tested parser accompanies designs.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

Builder constructs private-field ValidatedOpenContext from trusted embedding root's approved registry view, explicit named volatile profile, synthetic local principal and exact tenant/namespace, requested capabilities and checked resource ceiling. Capture registry identity/generation, selected descriptor identity, role and qualification edition together. This is effect-free candidate validation: it neither opens adapter nor issues invocation permit. OpenVolatile consumes context and matching QualifiedPort; different root registry (including independently constructed registry with same labels), stale generation, descriptor/role mismatch refuses before initialize/allocation. Registry evidence is accepted binding, not tenant authorization, writer custody or runtime qualification; core verifies independently. Revalidate generation before adoption. No dynamic registration or loading.

Controlling design references: [database.contract.md](database.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-32D25D9B0B2379DA8F30-R156-01.** Validated context MUST bind exact approved registry identity, generation, descriptor and scope separately from capability names.

**TEST-32D25D9B0B2379DA8F30-R156-01 (NotRun; verifies REQ-32D25D9B0B2379DA8F30-R156-01).** NotRun: compare two independently bootstrapped registry roots with same descriptor labels against context rooted in A; a port from B refuses without adapter call, and same-root stale generation also refuses.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

ValidatedOpenContext remains effect-free and contains the exact expected registry identity, generation, descriptor/role plus scope, profile and grant ceiling. It does not contain an owned RequestGrant or imply that a borrowed registry snapshot is current. At Open, Core compares it to the issued pending QualifiedPort lease and obtains separately owned approved initialization grant; it uses the registry owner's live pre-initialize validation, and after provisional initialization, pending lease adoption through the owner registry check before public Ready. If retirement or generation change wins before adoption, reject provisional instance, drain its exact original owner via cleanup, and release pending lease. After adoption a later binding retirement fences new acquisitions, not substitution of the already adopted pinned reference. No replacement adapter chosen from a same-label view.

Controlling design references: [database.contract.md](database.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [provider.contract.md](../../samueldb-registry/src/provider.contract.md).

**REQ-32D25D9B0B2379DA8F30-R157-01.** MUST refuse stale or retired pending binding before Ready and never substitute a replacement instance or adapter.

**TEST-32D25D9B0B2379DA8F30-R157-01 (NotRun; verifies REQ-32D25D9B0B2379DA8F30-R157-01).** NotRun: build valid inert context against registry generation 4; retire binding during provisional initialization so adoption loses. Assert no public Ready, exact cleanup of original adapter, no initialize call on same-label replacement binding.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-32D25D9B0B2379DA8F30-R223-01.** DurableOpenContext verifies exact mode3 descriptor, capability declaration, expected StoreID/current scope selection and same local registry offer before opening; no Ready or provider action from builder.

**TEST-32D25D9B0B2379DA8F30-R223-01 (verifies REQ-32D25D9B0B2379DA8F30-R223-01).** Mode2 descriptor, absent effective owner readiness and foreign descriptor refused before adoption; success requires same exact pending port and recovered instance. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
