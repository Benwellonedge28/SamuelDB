---
document_id: "SDB-DOC-0C8D5FA23BE98B364554"
title: "Rust contract: crates/samueldb-extension-api/src/lifecycle.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 233
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-extension-api/src/lifecycle.rs"
contract_level: 4
design_path: "crates/samueldb-extension-api/src/lifecycle.contract.md"
implementation_path: "crates/samueldb-extension-api/src/lifecycle.rs"
parent_contract: "docs/implementation/crates/extension-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0C8D5FA23BE98B364554-9E73E878F3","REQ-0C8D5FA23BE98B364554-53D0C7ED15","REQ-0C8D5FA23BE98B364554-R153-01","REQ-0C8D5FA23BE98B364554-R153-02","REQ-0C8D5FA23BE98B364554-R165-01","REQ-0C8D5FA23BE98B364554-R193-01","REQ-0C8D5FA23BE98B364554-R196-01","REQ-0C8D5FA23BE98B364554-R197-01","REQ-0C8D5FA23BE98B364554-R233-01"]
test_ids: ["TEST-0C8D5FA23BE98B364554-2B1D6194EB","TEST-0C8D5FA23BE98B364554-74354F9D29","TEST-0C8D5FA23BE98B364554-73CFC5ACB1","TEST-0C8D5FA23BE98B364554-R153-01","TEST-0C8D5FA23BE98B364554-R153-02","TEST-0C8D5FA23BE98B364554-R165-01","TEST-0C8D5FA23BE98B364554-R193-01","TEST-0C8D5FA23BE98B364554-R196-01","TEST-0C8D5FA23BE98B364554-R197-01","TEST-0C8D5FA23BE98B364554-R233-01"]
referenced_requirement_ids: ["F53","F63","P099"]
prior_document_sha256: "0865e3a5a2aa8f8d1fa3ebeef8721641a58eb9246052f4e70f973c543546b89e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4a4ebe396c124aecb4fd92dacf124776eb7625f5edf716bf2c6c0806a385e63d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-0C8D5FA23BE98B364554-9E73E878F3","REQ-0C8D5FA23BE98B364554-53D0C7ED15"],"dependency":["TEST-0C8D5FA23BE98B364554-73CFC5ACB1"],"verification":["TEST-0C8D5FA23BE98B364554-73CFC5ACB1"]}}
paired_requirement_tests: [{"requirement":"REQ-0C8D5FA23BE98B364554-R153-01","test":"TEST-0C8D5FA23BE98B364554-R153-01","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R153-02","test":"TEST-0C8D5FA23BE98B364554-R153-02","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R165-01","test":"TEST-0C8D5FA23BE98B364554-R165-01","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R193-01","test":"TEST-0C8D5FA23BE98B364554-R193-01","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R196-01","test":"TEST-0C8D5FA23BE98B364554-R196-01","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R197-01","test":"TEST-0C8D5FA23BE98B364554-R197-01","status":"NotRun"},{"requirement":"REQ-0C8D5FA23BE98B364554-R233-01","test":"TEST-0C8D5FA23BE98B364554-R233-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact generation CAS, retention dependency enumeration and outcome-resolution protocol."}
r196_review: {"disposition":"EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["EXT1-METADATA-PLAN: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-extension-api/src/lifecycle.rs

**Revision 039 controlling candidate overlay:** [Profile decision](../../../docs/implementation/182-pure-extension-registration-and-revocation.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-extension-api/src/lifecycle.rs` · **Owner:** [extension-api authority](../../../docs/implementation/crates/extension-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F53](../../../docs/implementation/features/F53.md), [F63](../../../docs/implementation/features/F63.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated manifest, prior version, pinned plans, migration evidence and current catalog epoch → staged/active/draining/retired state receipts

This file operates inside the extension-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Inspect-stage-validate-authorize-activate under catalog fence; retain pinned verified old artifacts where allowed, no live mutation at load; drain and refuse retirement that strands required values. Sandbox trap cannot fall back to native.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleActivation; VersionConflict; ArtifactPinned; Trap; BudgetExceeded.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Attempt incompatible same-ID replacement while readers pin old version: reject activation, preserve compatible old reads; trap cleans handles without committing changes.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Hard extension revocation with persistent dependents (R073)

Hard revocation fences new execution and staged output under the current activation guard, independently of retirement eligibility. A retained artifact, read pin or registered dependent cannot keep revoked code executable. Retirement later requires exact reverse dependency and retention closure.

## Extension identity and pure execution (R081)

Activation atomically compares expected catalog generation and records the validated artifact/dependencies as one binding. Failed activation leaves prior binding visible; replay with identical evidence resolves original activation rather than creating a new version. Hard revoke overrides drain eligibility and cannot be represented as ordinary graceful retirement.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M22-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m22-001), [M22-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m22-011).

A future isolated executor must attest compatible artifact and invocation profile before activation; image load is not an executing lease. Losing the isolated executor after launch yields no promotion to host execution. Keep unqualified sandbox profiles disabled rather than treating a manifest declaration as isolation evidence.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ActivateCandidate(validated artifact and dependencies, expected catalog generation, activation grant) → generation-bound owner receipt or refusal.** No live mutation during validation; activation CAS is the sole visibility point. With two equally valid competing proposals sharing the expected generation, only the winner activates and loser receives stale evidence. Lost post-activation result is resolved against the same owner operation, never by rerunning activation.

## Paired interface R091 · K10

[Integration rule K10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k10) · [Counterpart](../../../crates/samueldb-extension-api/src/extension.contract.md).

**K10 producer → Extension Invocation (crates/samueldb-extension-api/src/extension.rs).** Export ActivationBinding only after owner CAS publishes exact validated artifact/dependencies and profile. Staged and revoked candidates produce no callable binding. Ending activation inspection disposes resources without changing existing invocation disposition.

## Implementation acceptance R095-OPS-12

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B12.** Two distinct staged extension candidates contend on expected catalog generation E; owner activation publishes one complete binding and loser gains no execution rights. A later request under exact winner operation ID can resolve original result without adding generation. Candidate whose artifact and dependencies mismatch fails before CAS and releases staging evidence.

## End-to-end schedule R099-O06-2

[Implementation schedule O06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o06) · [Step 1](../../../crates/samueldb-extension-api/src/manifest.contract.md#end-to-end-schedule-r099-o06-1) · [Step 3](../../../crates/samueldb-extension-api/src/extension.contract.md#end-to-end-schedule-r099-o06-3). Documentary acceptance only; not executed.

**O06 · Activate only under existing qualified fixture.** Compare prior generation and exact validated candidate under owner approval, publish one activated binding in matching branch. Alternative candidate staged at old generation after first CAS remains unactivated; lost delivery must resolve original operation. Retire transient staging handles according to owner policy.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Activation sign-off.** In existing optional fixture use actual catalog CAS evidence and independently observed active runtime generation. Submit two staged candidates with the same expected predecessor; losing candidate may remain inert according to owner policy but must have zero active handles and no generation increment. Lost response resolves original ID instead of activating a third binding.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Accept verified ExtensionManifest candidate and exact activated-dependency evidence, then route predecessor-checked activation through existing catalog authority rather than manifest reader or runtime load. Publish PluginState to invocation binder only from committed owner state. Unsupported artifact, stale predecessor or hard revocation blocks new calls while release/control remains with owner; no native replacement.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unproved artifact or stale candidate generation before activation refuses and cannot start evaluator or loader. When owner activation may have published but response is lost, retain exact activation identity; resolve live catalog/receipt before retrying rather than issue new generation. Release private staging by owner policy, preserving old binding and hard-revocation rules.

## Master clause reconciliation R119 M22-011

[Pinned master clause M22-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1111-L1111) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m22-011). Reviewed-partial; design only, runtime NotRun.

Future sandbox integration must preserve current inert/staged/activated distinctions and attest exact runtime profile and artifact before issuing a callable binding. Loss of isolated runtime support does not automatically run code in process to preserve availability. Stage and qualification evidence can persist without any startup or runtime promotion while prerequisites remain absent.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional staged extension management requires independent owner generation CAS and current activation/revocation effects, including stale or competing candidate refusal. Passing manifest checks or pure evaluator fixtures alone cannot enable activation. Keep candidate inert until qualified, with no fallback runtime and no effect on first direct G1-V startup.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Extension lifecycle consumes qualified registry, security, resource and core interfaces; it cannot import catalog/transaction implementations for independent publication or platform/native loaders for unsupported execution. Only the existing owner-mediated generation transition can activate. Staged, retired or revoked binding refuses use and leaves prior decisions intact.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Optional activation worksheet.** In separately qualified extension fixture, propose two exact manifests with same predecessor and valid scoped approval. Actual owner CAS promotes one; losing candidate may stage inertly but has no callable handle. Independently inspect owner generation and evaluator entry counts; lost response resolves winner by original identity without another activation. Preserve proof of hard-revoke denial separately if exercised.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-extension-api/src/lifecycle.rs | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-0C8D5FA23BE98B364554-9E73E878F3 | 14 | requirement_group |
| REQ-0C8D5FA23BE98B364554-53D0C7ED15 | 19 | requirement_group |
| TEST-0C8D5FA23BE98B364554-2B1D6194EB | 24 | evidence_group |
| TEST-0C8D5FA23BE98B364554-74354F9D29 | 67 | evidence_group |
| TEST-0C8D5FA23BE98B364554-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/extension-api.md](../../../docs/implementation/crates/extension-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: **ActivateCandidate(validated artifact and dependencies, expected catalog generation, activation grant) → generation-bound owner receipt or refusal.** No live mutation during validation; activation CAS is the sole visibility point. With two equally valid competing proposals sharing the expected generation, only the winner activates and loser receives stale evidence. Lost post-activation result is resolved against the same owner operation, never by rerunning activation. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Inspect-stage-validate-authorize-activate under catalog fence; retain pinned verified old artifacts where allowed, no live mutation at load; drain and refuse retirement that strands required values. Sandbox trap cannot fall back to native.; existing IDs REQ-0C8D5FA23BE98B364554-9E73E878F3, REQ-0C8D5FA23BE98B364554-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: **Dependency/authority guard:** Extension lifecycle consumes qualified registry, security, resource and core interfaces; it cannot import catalog/transaction implementations for independent publication or platform/native loaders for unsupported execution. Only the existing owner-mediated generation transition can activate. Staged, retired or revoked binding refuses use and leaves prior decisions intact.; existing IDs TEST-0C8D5FA23BE98B364554-73CFC5ACB1 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: **Failure decisions:** Unproved artifact or stale candidate generation before activation refuses and cannot start evaluator or loader. When owner activation may have published but response is lost, retain exact activation identity; resolve live catalog/receipt before retrying rather than issue new generation. Release private staging by owner policy, preserving old binding and hard-revocation rules. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R133; L108: **Optional activation worksheet.** In separately qualified extension fixture, propose two exact manifests with same predecessor and valid scoped approval. Actual owner CAS promotes one; losing candidate may stage inertly but has no callable handle. Independently inspect owner generation and evaluator entry counts; lost response resolves winner by original identity without another activation. Preserve proof of hard-revoke denial separately if exercised.; existing IDs TEST-0C8D5FA23BE98B364554-73CFC5ACB1 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-0C8D5FA23BE98B364554-9E73E878F3, REQ-0C8D5FA23BE98B364554-53D0C7ED15 and existing verification identifiers TEST-0C8D5FA23BE98B364554-73CFC5ACB1 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ActivateCandidate consumes validated artifact and dependencies, expected catalog generation and current activation grant; yields generation-bound receipt or refusal.

Controlling and related design paths: [extension.contract.md](extension.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [version.contract.md](version.contract.md).

### Normative behaviour and paired acceptance

**REQ-0C8D5FA23BE98B364554-R153-01.** Only one competing candidate MUST activate under the same predecessor CAS generation.

**TEST-0C8D5FA23BE98B364554-R153-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R153-01).** NotRun: Submit candidate A and B with equal expected generation; assert one winner, one stale result and one visible exact binding.

**REQ-0C8D5FA23BE98B364554-R153-02.** Retirement MUST NOT strand pinned readers or values still requiring an earlier artifact.

**TEST-0C8D5FA23BE98B364554-R153-02 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R153-02).** NotRun: Pin a read plan against old artifact, activate compatible successor and request retirement of predecessor; assert ArtifactPinned until authorized pins exit.

### Applicability and remaining decisions

Validation/staging is inert; publication CAS is owner visibility point.

**Open before D4:** Atomic owner activation and lost-reply reconciliation must be demonstrated before runtime qualification.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md) · [181-pure-extension-budgets-and-determinism.md](../../../docs/implementation/181-pure-extension-budgets-and-determinism.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [183-pure-extension-evidence-and-boundaries.md](../../../docs/implementation/183-pure-extension-evidence-and-boundaries.md).

**REQ-0C8D5FA23BE98B364554-R165-01.** Lifecycle MUST block new invocations after revocation and separate draining an admitted artifact pin from authority to release its result; a pinned old artifact is not an active replacement or authorization.

**TEST-0C8D5FA23BE98B364554-R165-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R165-01).** NotRun: Pin v1 invocation, revoke its grant and stage v2; v1 proof retention is permitted until close, neither v1 result release nor unqualified v2 admission occurs.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use lifecycle transitions with exact artifact identity and expected generation; old pins may remain live for admitted private work while new invocations use only active, currently authorized artifact. Release of already-computed output is a distinct authorization step. Retirement requires closed dependency/pin evidence, not only active pointer movement.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [compatibility.contract.md](compatibility.contract.md) · [extension.contract.md](extension.contract.md).

**REQ-0C8D5FA23BE98B364554-R193-01.** Retirement and activation must distinguish old pinned custody from authority to start or publish.

**TEST-0C8D5FA23BE98B364554-R193-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R193-01).** Activate B while A invocation holds a pin, then revoke A's release grant. A cannot emit new output; its pin remains until cleanup, B invocation does not consume A's pin, retirement waits for proven closure.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact generation CAS, retention dependency enumeration and outcome-resolution protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own fixed EXT1 lifecycle next-state proposal reducer per exact immutable record and predecessor compare. Match namespace/artifact/version/digest/generation/state; validate qualification and current independent authorization appropriate to transition. Retire requires Draining plus both complete zero dependency/pin observations. Return proposed immutable successor gen+1 or typed Stale/UnsupportedTransition/NotQualified/Denied/DependenciesOpen/Exhausted, with exact check order identity, state/transition, evidence, checked generation. No actual registry commit, receipt, artifact load or retirement.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [permission.contract.md](permission.contract.md) · [lib.contract.md](lib.contract.md) · [182-pure-extension-registration-and-revocation.md](../../../docs/implementation/182-pure-extension-registration-and-revocation.md) · [180-pure-extension-interpreter-profile.md](../../../docs/implementation/180-pure-extension-interpreter-profile.md).

**REQ-0C8D5FA23BE98B364554-R196-01.** EXT1 lifecycle MUST refuse stale or unknown-retention activation/retirement and form only exact generation successor proposals.

**TEST-0C8D5FA23BE98B364554-R196-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R196-01).** EXT1-L: Validated generation7 qualified/authorized => proposed Active8; Draining with unknown pin count => DependenciesOpen; same artifact version but changed digest => Stale; max generation otherwise valid => Exhausted.

**Design handoff disposition:** EXT1-METADATA-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-extension-api/src/lifecycle.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): EXT1-METADATA-PLAN. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [extension-api.md](../../../docs/implementation/crates/extension-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-0C8D5FA23BE98B364554-R197-01.** Preserve exact approved role crates/samueldb-extension-api/src/lifecycle.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-0C8D5FA23BE98B364554-R197-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-extension-api/src/lifecycle.contract.md membership and scope EXT1-METADATA-PLAN with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 233 — Independent exact EXT1 lifecycle proposal reducer

**REQ-0C8D5FA23BE98B364554-R233-01.** Select only EXT1. Compare exact nonzero artifact identity tuple including version, digest, state and generation before transition/evidence checks. Validate qualified; Activate independently qualified/authorized; Drain authorized; Retire authorized and both dependency/pin counts exact known zero. Checked successor generation before private immutable proposal carrying exact expected record. No state mutation, actual CAS, retirement or authority.

**TEST-0C8D5FA23BE98B364554-R233-01 (NotRun; verifies REQ-0C8D5FA23BE98B364554-R233-01).** Exact generation7 Validated→Active8, wrong digest Stale, unknown pins DependenciesOpen, max generation Exhausted after evidence; exhaustive 720 state/transition/evidence combinations independently classified.

Prior approved design body preserved. Local selected test evidence is tracked separately from design traceability; no production profile, registry, deployment or repository build activation follows.
