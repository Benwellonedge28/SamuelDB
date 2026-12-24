---
document_id: "SDB-DOC-949424BBB8A094127BAA"
title: "Rust contract: apps/samueldb-admin/src/workflow_runner.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "apps/samueldb-admin/src/workflow_runner.rs"
contract_level: 4
design_path: "apps/samueldb-admin/src/workflow_runner.contract.md"
implementation_path: "apps/samueldb-admin/src/workflow_runner.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-949424BBB8A094127BAA-813FFB0E44","REQ-949424BBB8A094127BAA-6D2BA34116","REQ-949424BBB8A094127BAA-R154-01","REQ-949424BBB8A094127BAA-R154-02","REQ-949424BBB8A094127BAA-R193-01","REQ-949424BBB8A094127BAA-R196-01","REQ-949424BBB8A094127BAA-R197-01","REQ-949424BBB8A094127BAA-R235-01"]
test_ids: ["TEST-949424BBB8A094127BAA-A2E94225D0","TEST-949424BBB8A094127BAA-054E306228","TEST-949424BBB8A094127BAA-988B5DEC8E","TEST-949424BBB8A094127BAA-R154-01","TEST-949424BBB8A094127BAA-R154-02","TEST-949424BBB8A094127BAA-R193-01","TEST-949424BBB8A094127BAA-R196-01","TEST-949424BBB8A094127BAA-R197-01","TEST-949424BBB8A094127BAA-R235-01"]
referenced_requirement_ids: ["F67","P099"]
prior_document_sha256: "07add9e5d2a13dc69625759a08ca27d3992aa16f63bbce5e2a9ab3b0ff0f3fe6"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f178264ee906a67fa38f1f6d4f6d1b2d01f739832bade68e34570151b68eef5f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-949424BBB8A094127BAA-813FFB0E44","REQ-949424BBB8A094127BAA-6D2BA34116"],"dependency":["TEST-949424BBB8A094127BAA-988B5DEC8E"],"verification":["TEST-949424BBB8A094127BAA-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-949424BBB8A094127BAA-R154-01","test":"TEST-949424BBB8A094127BAA-R154-01","status":"NotRun"},{"requirement":"REQ-949424BBB8A094127BAA-R154-02","test":"TEST-949424BBB8A094127BAA-R154-02","status":"NotRun"},{"requirement":"REQ-949424BBB8A094127BAA-R193-01","test":"TEST-949424BBB8A094127BAA-R193-01","status":"NotRun"},{"requirement":"REQ-949424BBB8A094127BAA-R196-01","test":"TEST-949424BBB8A094127BAA-R196-01","status":"NotRun"},{"requirement":"REQ-949424BBB8A094127BAA-R197-01","test":"TEST-949424BBB8A094127BAA-R197-01","status":"NotRun"},{"requirement":"REQ-949424BBB8A094127BAA-R235-01","test":"TEST-949424BBB8A094127BAA-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Durable job step encoding, workflow cursor publication protocol and owner fencing adapter remain undefined."}
r196_review: {"disposition":"ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["ADM0-WORKFLOW-PLAN: D4 scoped; runtime NotRun"]
---

# Rust contract: apps/samueldb-admin/src/workflow_runner.rs

**Status:** proposed design; source not included. **Target type:** Runtime composition.  
**Source:** `apps/samueldb-admin/src/workflow_runner.rs` · **Owner:** [cli authority](../../../docs/implementation/crates/cli.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized template, fenced lease and staged durable job state → applied local step/outcome

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Reauthorize and verify live lease before dispatch; use approved outbox and original step identity; no auto-run during recovery

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
WaitingForResolution for unclear effect, Denied for expired grant

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Worker lease stolen after known effect yields one durable outcome and no duplicate remote dispatch
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

On lease reacquisition, resolve previously issued step identity first: record an authoritative terminal result, keep unresolved pending, or freshly authorize a known pre-dispatch step. A receipt from an old lease cannot advance the new worker's checkpoint.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-016), [M53-020](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-020).

Run only administratively approved engine jobs by explicit template and stable step ID. Do not embed application-specific business status transitions or trigger invoice, payroll or approval workflows from row content; consumer rules and external effects remain outside the database owner.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CommitStepObservation(job ID, current step ID, lease epoch, authority receipt) → advanced cursor or conflict.** Compare expected step and epoch before a single cursor publication; return existing advance for the exact duplicate. An old lease carrying a receipt for the same workflow cannot advance its replacement's next step. End-of-job releases the workflow's resource grants without invoking business effects.

## Paired interface R092 · U03

[Integration rule U03](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u03) · [Counterpart](../../../crates/samueldb-cli/src/commands/schema.contract.md).

**U03 consumer ← CLI Schema (crates/samueldb-cli/src/commands/schema.rs).** Treat schema-step tuple as a proposal; present current workflow lease and authorization plus exact owner context before dispatch. Resolve any previous operation before retry. If expected schema revision changed while waiting, stop the step and dispose the proposal lease rather than rebasing or advancing progress.

## Implementation acceptance R095-OPS-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B01.** Step ID S holds workflow lease L1 and owner effect receipt R before worker disconnect; L2 takes over and resolves S as already completed, causing exactly one logical step advance and no new effect dispatch. A late L1 advance after takeover fails the fence and cannot consume L2's next step or reservation. Drop both leases independently; no automatic recovery run is enabled.

## End-to-end schedule R101-O01-2

[Implementation schedule O01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o01) · [Step 1](../../../crates/samueldb-cli/src/commands/schema.contract.md#end-to-end-schedule-r101-o01-1) · [Step 3](../../../crates/samueldb-security/src/audit.contract.md#end-to-end-schedule-r101-o01-3). Documentary acceptance only; not executed.

**O01 · Admit one step.** Under lease L validate T, revision 9 and exact approved digest, then resolve prior state for K before handing off. If same operation had committed before lease transfer, advance workflow once from original receipt, not second dispatch. Stale owner revision or old lease yields no workflow advance.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Workflow lease sign-off.** In the revision-9 schema step fixture capture actual job fence and independently recorded transaction receipt for original K before revoking L. A successor may durably advance that same step once by resolution; old L and changed digest produce no new owner dispatch or cursor advance. Require event/lease evidence and released old handles, not a UI task-status label.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Require exact approved staged workflow step, current owner fence/lease and original operation identity before calling the qualified owner or outbox. Resolve an existing receipt before dispatch and bind any cursor/counter advance to original terminal decision. Old lease or unresolved prior decision blocks advancement, without a new identity, native fallback, or automation on recovery.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** An expired lease discovered before step launch yields no new dispatch or cursor movement; release temporary lookup and obtain fresh authoritative lease before reconsidering. If lease changes after effect handoff, leave the step receipt-bound and unresolved until exact owner lookup. A replacement worker may advance the same completed step once from verified evidence, never repeat an uncertain effect.

## Master clause reconciliation R118 M53-020

[Pinned master clause M53-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3060-L3060) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m53-020). Reviewed-partial; design only, runtime NotRun.

Keep database maintenance workflow receipts separate from application workflow decisions. A verified database step can prove the named database effect and replay identity, but cannot advance accounting or business status merely because command succeeded. Only the consumer may define its business transitions; no deployment adds consumer-specific actions or external triggers without its independently authorized owner path.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Administrative workflow execution remains optional beyond G1-V; qualify exact job scope, durable step receipt resolution and monotone lease fencing using actual owner control before advertising execution/restart continuation. Missing provider or fencing proof leaves workflows inert and no automatic resumed dispatch after recovery. Requalify original step identity and effect owner, not advertised job labels.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Runner consumes admitted CLI/owner proposal, job lease and original checked receipt; no direct transaction/storage or business-domain dependencies to synthesize step completion or external workflow decisions. Exact owner stop/advance stays separate from rendering. Stale lease or missing receipt leaves the same operation unresolved/refused, with no duplicate dispatch or state advance.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Workflow evidence worksheet.** Use approved synthetic engine step S under lease L1 and fixture owner record confirming one effect before transfer to L2. Independently compare owner effect count, old-lease refusal and workflow cursor advancement once via original receipt. Retain private step and lease IDs plus dispatch/accounting counters. A synthetic success UI or later repeated execution cannot qualify workflow recovery, and no business effects are exercised.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L1: Rust contract: apps/samueldb-admin/src/workflow_runner.rs | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-949424BBB8A094127BAA-813FFB0E44 | 12 | requirement_group |
| REQ-949424BBB8A094127BAA-6D2BA34116 | 17 | requirement_group |
| TEST-949424BBB8A094127BAA-A2E94225D0 | 22 | evidence_group |
| TEST-949424BBB8A094127BAA-054E306228 | 61 | evidence_group |
| TEST-949424BBB8A094127BAA-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **CommitStepObservation(job ID, current step ID, lease epoch, authority receipt) → advanced cursor or conflict.** Compare expected step and epoch before a single cursor publication; return existing advance for the exact duplicate. An old lease carrying a receipt for the same workflow cannot advance its replacement's next step. End-of-job releases the workflow's resource grants without invoking business effects. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Reauthorize and verify live lease before dispatch; use approved outbox and original step identity; no auto-run during recovery; existing IDs REQ-949424BBB8A094127BAA-813FFB0E44, REQ-949424BBB8A094127BAA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: **Dependency/authority guard:** Runner consumes admitted CLI/owner proposal, job lease and original checked receipt; no direct transaction/storage or business-domain dependencies to synthesize step completion or external workflow decisions. Exact owner stop/advance stays separate from rendering. Stale lease or missing receipt leaves the same operation unresolved/refused, with no duplicate dispatch or state advance.; existing IDs TEST-949424BBB8A094127BAA-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: **Failure decisions:** An expired lease discovered before step launch yields no new dispatch or cursor movement; release temporary lookup and obtain fresh authoritative lease before reconsidering. If lease changes after effect handoff, leave the step receipt-bound and unresolved until exact owner lookup. A replacement worker may advance the same completed step once from verified evidence, never repeat an uncertain effect. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: **Workflow evidence worksheet.** Use approved synthetic engine step S under lease L1 and fixture owner record confirming one effect before transfer to L2. Independently compare owner effect count, old-lease refusal and workflow cursor advancement once via original receipt. Retain private step and lease IDs plus dispatch/accounting counters. A synthetic success UI or later repeated execution cannot qualify workflow recovery, and no business effects are exercised.; existing IDs TEST-949424BBB8A094127BAA-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-949424BBB8A094127BAA-813FFB0E44, REQ-949424BBB8A094127BAA-6D2BA34116 and existing verification identifiers TEST-949424BBB8A094127BAA-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized job template, fenced lease and original owner receipt → cursor advance or unresolved.

Controlling and related design paths: [main.contract.md](main.contract.md) · [retry.contract.md](../../../crates/samueldb-transaction/src/retry.contract.md).

### Normative behaviour and paired acceptance

**REQ-949424BBB8A094127BAA-R154-01.** MUST validate current step identity and lease epoch before one cursor advancement

**TEST-949424BBB8A094127BAA-R154-01 (NotRun; verifies REQ-949424BBB8A094127BAA-R154-01).** NotRun: Worker epoch 3 sends old receipt after epoch 4 takes over next step; verify no cursor advance from stale lease.

**REQ-949424BBB8A094127BAA-R154-02.** MUST resolve uncertain effect by original identity before dispatching again

**TEST-949424BBB8A094127BAA-R154-02 (NotRun; verifies REQ-949424BBB8A094127BAA-R154-02).** NotRun: Lose receipt after step dispatch then restart; remain WaitingForResolution until verified exact step receipt, advance once and never redispatch that uncertain effect.

### Applicability and remaining decisions

Workflow orchestration only; owner decides business effect and its receipt, no automatic recovery run.

**Open before D4:** Actual job persistence, outbox fencing and receipt correlation remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent job progress as an owner-scoped step identity, expected predecessor cursor and lease epoch, not a mutable worker counter. A completed receipt can satisfy only the pending step whose approved effect identity it names; cursor advance is a separate fenced owner operation. A lost cursor update is resolved against its original update identity before the next step.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [main.contract.md](main.contract.md) · [schema.contract.md](../../../crates/samueldb-cli/src/commands/schema.contract.md).

**REQ-949424BBB8A094127BAA-R193-01.** A receipt for one step cannot consume any other cursor position, even under a current successor lease.

**TEST-949424BBB8A094127BAA-R193-01 (NotRun; verifies REQ-949424BBB8A094127BAA-R193-01).** Step 4 receipt is confirmed; persist attempt to advance 4→5 loses reply. Restore with cursor 5 and the same receipt and check no new step-4 effect or second cursor advance; old lease also refuses.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Durable job step encoding, workflow cursor publication protocol and owner fencing adapter remain undefined..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own fixed scalar workflow projection transition in ADM0: validate nonzero identity fields, step equals expected cursor, observed cursor and lease exact expected, original/observed op exact. Then NotSubmitted→ProposedDispatch; Pending/Unknown→ResolveOriginal; Committed→AdvanceProposal with checked successor; Aborted→KnownAborted. All proposals inert and owner must separately bind real authenticated state/receipt/CAS. No fallback, no receipt minting, no durable clock/lease. Fixed work, pure result.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](main.contract.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [retry.contract.md](../../../crates/samueldb-transaction/src/retry.contract.md).

**REQ-949424BBB8A094127BAA-R196-01.** ADM0 runner MUST resolve uncertainty by original operation and never propose next cursor for stale lease or uncommitted/unknown effect.

**TEST-949424BBB8A094127BAA-R196-01 (NotRun; verifies REQ-949424BBB8A094127BAA-R196-01).** ADM0-RUN: cursor4/step4 lease8 originalK9 committed ⇒ proposed5 with K9; Pending and Unknown ⇒ resolve K9; observed lease7 refuses; step=u64::MAX committed ⇒ overflow refusal, no advance.

**Design handoff disposition:** ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion apps/samueldb-admin/src/workflow_runner.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): ADM0-WORKFLOW-PLAN. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-949424BBB8A094127BAA-R197-01.** Preserve exact approved role apps/samueldb-admin/src/workflow_runner.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-949424BBB8A094127BAA-R197-01 (NotRun; verifies REQ-949424BBB8A094127BAA-R197-01).** RV197-APPROVAL: compare exact apps/samueldb-admin/src/workflow_runner.contract.md membership and scope ADM0-WORKFLOW-PLAN with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact inert original workflow next-step preview

**REQ-949424BBB8A094127BAA-R235-01.** Validate nonzero IDs, exact expected step/cursor/lease and original operation before effect interpretation. NotSubmitted proposes dispatch only; Pending/Unknown resolve same original; committed checked next cursor proposal; Aborted known no advance; stale or overflow refuse. No durable state mutation or receipt.

**TEST-949424BBB8A094127BAA-R235-01 (NotRun; verifies REQ-949424BBB8A094127BAA-R235-01).** Exact committed4→5, pending/unknown K9, stale lease, max cursor overflow refusal.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
