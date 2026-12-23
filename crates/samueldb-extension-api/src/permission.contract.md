---
document_id: "SDB-DOC-D9EAFE7BD49A01030780"
title: "Rust contract: crates/samueldb-extension-api/src/permission.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/permission.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/permission.contract.md"
implementation_path: "crates/samueldb-extension-api/src/permission.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D9EAFE7BD49A01030780-813FFB0E44","REQ-D9EAFE7BD49A01030780-6D2BA34116","REQ-D9EAFE7BD49A01030780-R153-01","REQ-D9EAFE7BD49A01030780-R153-02","REQ-D9EAFE7BD49A01030780-R193-01","REQ-D9EAFE7BD49A01030780-R196-01","REQ-D9EAFE7BD49A01030780-R197-01","REQ-D9EAFE7BD49A01030780-R233-01"]
test_ids: ["TEST-D9EAFE7BD49A01030780-A2E94225D0","TEST-D9EAFE7BD49A01030780-937C5C40E8","TEST-D9EAFE7BD49A01030780-5A1D7819C5","TEST-D9EAFE7BD49A01030780-R153-01","TEST-D9EAFE7BD49A01030780-R153-02","TEST-D9EAFE7BD49A01030780-R193-01","TEST-D9EAFE7BD49A01030780-R196-01","TEST-D9EAFE7BD49A01030780-R197-01","TEST-D9EAFE7BD49A01030780-R233-01"]
referenced_requirement_ids: ["F53","F63"]
prior_document_sha256: "cdede59614c3492bb71c0f0eabe348fbbe4f6cc06df4b56cdf39f2e62457b0f1"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dc16b1be9df3714517b3f847c1f11d345ffed22d9d3056dc3c48fc3901ebd666"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D9EAFE7BD49A01030780-813FFB0E44","REQ-D9EAFE7BD49A01030780-6D2BA34116"],"dependency":["TEST-D9EAFE7BD49A01030780-5A1D7819C5"],"verification":["TEST-D9EAFE7BD49A01030780-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-D9EAFE7BD49A01030780-R153-01","test":"TEST-D9EAFE7BD49A01030780-R153-01","status":"NotRun"},{"requirement":"REQ-D9EAFE7BD49A01030780-R153-02","test":"TEST-D9EAFE7BD49A01030780-R153-02","status":"NotRun"},{"requirement":"REQ-D9EAFE7BD49A01030780-R193-01","test":"TEST-D9EAFE7BD49A01030780-R193-01","status":"NotRun"},{"requirement":"REQ-D9EAFE7BD49A01030780-R196-01","test":"TEST-D9EAFE7BD49A01030780-R196-01","status":"NotRun"},{"requirement":"REQ-D9EAFE7BD49A01030780-R197-01","test":"TEST-D9EAFE7BD49A01030780-R197-01","status":"NotRun"},{"requirement":"REQ-D9EAFE7BD49A01030780-R233-01","test":"TEST-D9EAFE7BD49A01030780-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact permission/scope encoding, owner release synchronization and result custody interface."}
r196_review: {"disposition":"EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["EXT1-METADATA-PLAN: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/permission.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/permission.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

Grant authorization for the exact successor identity afresh, including each admitted consumer use. Never transfer old grants by same publisher/name or keep a revoked grant for an existing constraint. Scope denial does not identify a hidden artifact.

## Extension identity and pure execution (R081)

Treat registration inspection, activation approval, execution, and result disclosure as separate policy questions. A validator may inspect a manifest while being barred from running it; a caller allowed to start execution can still lose output rights by publication time. Neither case may be widened by artifact signer privileges.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PermitOutput(invocation identity, scoped private value, current policy evidence) → projected result or nondisclosing refusal.** Check execution and output scope separately, and independently reject stale hard-revocation evidence at publication. Revocation after evaluation with no publication still yields no result; a same-scope active invocation only emits the permitted projection.

## Paired interface R092 · U09

[Integration rule U09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u09) · [Counterpart](../../../crates/samueldb-extension-api/src/portable_function.contract.md).

**U09 producer → Portable Function (crates/samueldb-extension-api/src/portable_function.rs).** Supply invocation-scoped execution and independently resolved publication permissions, bound to current generation and immutable program identity. Registration or output access alone does not permit execution. Dispose private permission evidence on denied or unknown decisions.

## Implementation acceptance R095-OPS-14

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B14.** Authorize execution for a pinned artifact and compute one private typed output, then revoke output permission before publication. Value is discarded and zero output bytes escape; an unchanged authorized fixture emits one approved projection. Private result and invocation grants return to baseline on both; compute success alone is no durable effect.

## End-to-end schedule R098-O07-3

[Implementation schedule O07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o07) · [Step 1](../../../crates/samueldb-extension-api/src/pure_validation.contract.md#end-to-end-schedule-r098-o07-1) · [Step 2](../../../crates/samueldb-extension-api/src/pure_eval.contract.md#end-to-end-schedule-r098-o07-2). Documentary acceptance only; not executed.

**O07 · Publish lawful value.** Independently recheck current output entitlement before release; permit exact result in unchanged run. Revoke after computation and before release in variant: zero output bytes and definite staging disposal, not recomputation. This gate supplies no transaction receipt or execution-profile promotion.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Permission separation sign-off.** Record execution admission and publication decision separately at qualified optional invocation and output gates. Revoke after private value computation while leaving execution grant valid; independent sink trace must be empty and reservations released. Completed computation is neither current disclosure authority nor receipt evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Obtain security-owned PrincipalContext and current AuthorizationDecision for activation/use separately from output release. Evaluator's private typed result may cross the existing publication gate only with eligible current scope. Missing permission, revoked binding or unqualified export suppresses disclosure and disposes staging; it cannot turn computation into an effect receipt or entitle fallback execution.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Denied current execution entitlement prevents evaluator entry and host-port loans; supported call requires fresh scoped grant. Revocation only after private computation instead discards value and releases output/evaluation reservation, not treating computation as a durable effect. Any subsequent visibility must go through current independent publication scope, not cached execution approval.

## Master clause reconciliation R119 M22-005

[Pinned master clause M22-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1103-L1103) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m22-005). Reviewed-partial; design only, runtime NotRun.

Define extension registration, installation, invocation and result disclosure as separately authorized actions, checked at their own owner boundaries. Caller having payload read permission does not grant running code or exporting derived output; signer identity is not an Execute grant. Unknown or withdrawn result scope blocks publication even after successful bounded computation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional PEX1 execution permission and output disclosure require independent owner gates; G1-V access to exact data does not grant program execution. Verify live revoke-after-evaluation no-output control and scope-specific result release. If missing keep private result unavailable or discard and maintain optional route disabled; requalify each publication scope/effect.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Security is an allowed edge for PrincipalContext/AuthorizationDecision; extension owner must not add issuer/network/transaction internals to self-grant invocation or receipt authority. Check output entitlement separately too. If current evidence is missing, keep value private and dispose it, without replacing verified owner effect or authorizing metadata-dependent fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Permission gate worksheet.** Compare independently confirmed registration, Execute and result-release scopes for same qualified synthetic artifact. Execute-only branch can compute private value but emits zero result after absent or revoked release; registration-only control never starts evaluator. Retain current policy/activation generation and sink/lease evidence without saving private computed output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/permission.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L81: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D9EAFE7BD49A01030780-813FFB0E44 | 12 | requirement_group |
| REQ-D9EAFE7BD49A01030780-6D2BA34116 | 17 | requirement_group |
| TEST-D9EAFE7BD49A01030780-A2E94225D0 | 22 | evidence_group |
| TEST-D9EAFE7BD49A01030780-937C5C40E8 | 59 | evidence_group |
| TEST-D9EAFE7BD49A01030780-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: **PermitOutput(invocation identity, scoped private value, current policy evidence) → projected result or nondisclosing refusal.** Check execution and output scope separately, and independently reject stale hard-revocation evidence at publication. Revocation after evaluation with no publication still yields no result; a same-scope active invocation only emits the permitted projection. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-D9EAFE7BD49A01030780-813FFB0E44, REQ-D9EAFE7BD49A01030780-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: **Dependency guard:** Security is an allowed edge for PrincipalContext/AuthorizationDecision; extension owner must not add issuer/network/transaction internals to self-grant invocation or receipt authority. Check output entitlement separately too. If current evidence is missing, keep value private and dispose it, without replacing verified owner effect or authorizing metadata-dependent fallback.; existing IDs TEST-D9EAFE7BD49A01030780-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: **Failure decisions:** Denied current execution entitlement prevents evaluator entry and host-port loans; supported call requires fresh scoped grant. Revocation only after private computation instead discards value and releases output/evaluation reservation, not treating computation as a durable effect. Any subsequent visibility must go through current independent publication scope, not cached execution approval. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: **Permission gate worksheet.** Compare independently confirmed registration, Execute and result-release scopes for same qualified synthetic artifact. Execute-only branch can compute private value but emits zero result after absent or revoked release; registration-only control never starts evaluator. Retain current policy/activation generation and sink/lease evidence without saving private computed output.; existing IDs TEST-D9EAFE7BD49A01030780-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D9EAFE7BD49A01030780-813FFB0E44, REQ-D9EAFE7BD49A01030780-6D2BA34116 and existing verification identifiers TEST-D9EAFE7BD49A01030780-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

PermitOutput consumes invocation identity, scoped private value and current policy evidence; returns approved projection or refusal.

Controlling and related design paths: [portable_function.contract.md](portable_function.contract.md) · [policy_fence.contract.md](../../samueldb-security/src/policy_fence.contract.md).

### Normative behaviour and paired acceptance

**REQ-D9EAFE7BD49A01030780-R153-01.** Permission MUST distinguish execution authorization from output disclosure scope.

**TEST-D9EAFE7BD49A01030780-R153-01 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R153-01).** NotRun: Run an already eligible pure candidate under private execution scope without publication approval; assert computed result never reaches outward receiver.

**REQ-D9EAFE7BD49A01030780-R153-02.** Revocation MUST be checked against current release evidence even for completed private computations.

**TEST-D9EAFE7BD49A01030780-R153-02 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R153-02).** NotRun: Complete private evaluation under current generation E; revoke grant before release. Assert no result and release reservations exactly once.

### Applicability and remaining decisions

Security policy is authoritative; extension permission narrows execution and disclosure within invocation scope.

**Open before D4:** Publication fence and runtime accounting evidence remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind execution authorization and release authorization to distinct scopes; prepare a private result under admitted execution loans, then obtain current independent release decision against exact projection and recipient. Consent for one result or recipient cannot be reused after either identity changes.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [capability.contract.md](capability.contract.md) · [policy_fence.contract.md](../../samueldb-security/src/policy_fence.contract.md).

**REQ-D9EAFE7BD49A01030780-R193-01.** Capability to compute does not imply ability to release a staged result.

**TEST-D9EAFE7BD49A01030780-R193-01 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R193-01).** Execution succeeds for recipient A; substitute B with same policy label before release; deny release and retain cleanup under original invocation, no output exposure.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact permission/scope encoding, owner release synchronization and result custody interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact local execution and private output release proposal checks for Active artifact under current independent facts. Prepare execution proposal bound to exact artifact tuple/epoch, principal, scope, purpose and intended recipient. Release receives original invocation tuple plus private result identity and separate current release fact; compare both full tuples, current Active generation and eligibility. Matching execution fact alone or stale release never eligible. Return bounded CandidateEligible or Denied/Unknown only, no callable capability, actual publication or exposed result.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lifecycle.contract.md](lifecycle.contract.md) · [lib.contract.md](lib.contract.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md).

**REQ-D9EAFE7BD49A01030780-R196-01.** EXT1 permission MUST separate execution proposal from release and bind complete original artifact/scope tuple to both.

**TEST-D9EAFE7BD49A01030780-R196-01 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R196-01).** EXT1-P: current Active7 exact execution fact => candidate; private result with changed recipient or artifact Draining8 => denied even if execution was eligible; exact active original + separate current release fact => release proposal only.

**Design handoff disposition:** EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-extension-api/src/permission.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): EXT1-METADATA-PLAN. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D9EAFE7BD49A01030780-R197-01.** Preserve exact approved role crates/samueldb-extension-api/src/permission.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-D9EAFE7BD49A01030780-R197-01 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-extension-api/src/permission.contract.md membership and scope EXT1-METADATA-PLAN with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Separate exact execution and release planning observations

**REQ-D9EAFE7BD49A01030780-R233-01.** Select only EXT1. Current exact Active qualified artifact and nonzero scope identities must match independently observed execution fact. Private execution proposal binds complete artifact/scope tuple; release uses separate Release fact matching original scope and exact nonzero private result identity/artifact, current Active generation and eligibility. Missing/unknown fact yields Unknown; mismatch, denial or stale lifecycle yields Denied. Lifecycle authorization is not a release fact; no result bytes, grant or publication.

**TEST-D9EAFE7BD49A01030780-R233-01 (NotRun; verifies REQ-D9EAFE7BD49A01030780-R233-01).** Active7 exact execution proposal; execution fact cannot release, changed recipient or result ID and Draining8 deny, missing fact Unknown, exact independent release proposal succeeds. External construction compile-negative.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
