---
document_id: "SDB-DOC-2765BD6A03842E28F15C"
title: "Rust contract: apps/samueldb-admin/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "apps/samueldb-admin/src/main.rs"
contract_level: 4
design_path: "apps/samueldb-admin/src/main.contract.md"
implementation_path: "apps/samueldb-admin/src/main.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2765BD6A03842E28F15C-813FFB0E44","REQ-2765BD6A03842E28F15C-6D2BA34116","REQ-2765BD6A03842E28F15C-R154-01","REQ-2765BD6A03842E28F15C-R154-02","REQ-2765BD6A03842E28F15C-R165-01","REQ-2765BD6A03842E28F15C-R193-01","REQ-2765BD6A03842E28F15C-R196-01","REQ-2765BD6A03842E28F15C-R197-01","REQ-2765BD6A03842E28F15C-R235-01"]
test_ids: ["TEST-2765BD6A03842E28F15C-A2E94225D0","TEST-2765BD6A03842E28F15C-8B424E012D","TEST-2765BD6A03842E28F15C-462CB555EF","TEST-2765BD6A03842E28F15C-R154-01","TEST-2765BD6A03842E28F15C-R154-02","TEST-2765BD6A03842E28F15C-R165-01","TEST-2765BD6A03842E28F15C-R193-01","TEST-2765BD6A03842E28F15C-R196-01","TEST-2765BD6A03842E28F15C-R197-01","TEST-2765BD6A03842E28F15C-R235-01"]
referenced_requirement_ids: ["F26","F58","P099"]
prior_document_sha256: "23d5b14873356784d177a54299265b4f9b83e5a7a063857ff87e4891f9d1dd03"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b3c6e7483bf2f85d8893a0ef6566d29654a12edfeb82119f4f5069d9c3fdc3d8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2765BD6A03842E28F15C-813FFB0E44","REQ-2765BD6A03842E28F15C-6D2BA34116"],"dependency":["TEST-2765BD6A03842E28F15C-462CB555EF"],"verification":["TEST-2765BD6A03842E28F15C-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-2765BD6A03842E28F15C-R154-01","test":"TEST-2765BD6A03842E28F15C-R154-01","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R154-02","test":"TEST-2765BD6A03842E28F15C-R154-02","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R165-01","test":"TEST-2765BD6A03842E28F15C-R165-01","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R193-01","test":"TEST-2765BD6A03842E28F15C-R193-01","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R196-01","test":"TEST-2765BD6A03842E28F15C-R196-01","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R197-01","test":"TEST-2765BD6A03842E28F15C-R197-01","status":"NotRun"},{"requirement":"REQ-2765BD6A03842E28F15C-R235-01","test":"TEST-2765BD6A03842E28F15C-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact command descriptor and owner-receipt adapter types, command selection and CLI profile closure."}
r196_review: {"disposition":"ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["ADM0-WORKFLOW-PLAN: D4 scoped; runtime NotRun"]
---

# Rust contract: apps/samueldb-admin/src/main.rs

**Status:** proposed design; source not included. **Target type:** Runtime composition.  
**Source:** `apps/samueldb-admin/src/main.rs` · **Owner:** [cli authority](../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F26](../../../docs/implementation/features/F26.md), [F58](../../../docs/implementation/features/F58.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped command request and effective operator profile → preview/result/outcome receipt.

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Parse bounded arguments, get authenticated handles and route via public authority. Server and archive files remain owned elsewhere.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Denied/Unsupported or UnknownOutcome without mutating unapproved state.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Inspect unprivileged scoped backup; promotion fails without approval and actual verified target.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Bind each invocation to one authorized immutable database identity before dispatch. Inspect and Preview cannot acquire a writer. A saved preview for A cannot authorize dispatch against B even when their display names match.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M25-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m25-008), [M25-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m25-015).

Route named index and upgrade operations to their owning authorities only when the effective profile supports the exact mode. Recheck provider generation before index activation, and report upgrade stage separately from new writer readiness. A staged rebuild or an upgrade dry run provides no execution authority.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**DispatchAdmin(invocation, authenticated local context, target identity) → typed command outcome.** Load target profile and check exact command mode before opening the matching owner, then pass only command-scoped leases. A matching Preview can return staged metadata without opening a writer; Apply bound to a different target refuses before effects and releases the command lease.

## Paired interface R090 · D03

[Integration rule D03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d03) · [Counterpart](../../../crates/samueldb-cli/src/commands/mod.contract.md).

**D03 consumer ← CLI Command Catalog (crates/samueldb-cli/src/commands/mod.rs).** Match normalized command ID, mode, scoped principal, qualified target and owner before dispatch. Inspection acquires no writer; malformed mode or mismatched target drops prepared state without effects. End releases owned command lease independently of terminal outcome.

## Implementation acceptance R096-OPS-01

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C01.** Give admin Inspect valid scope for database A, then request Apply with the same phase token, and separately try Inspect under target B with an A-bound credential. Inspect A returns a governed descriptor; both mismatches produce zero writer acquisitions or owner mutations. Assert command and resolution handles all released independently of whether the report sink succeeds.

## End-to-end schedule R099-O04-3

[Implementation schedule O04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o04) · [Step 1](../../../crates/samueldb-cli/src/commands/backup.contract.md#end-to-end-schedule-r099-o04-1) · [Step 2](../../../crates/samueldb-cli/src/commands/restore.contract.md#end-to-end-schedule-r099-o04-2). Documentary acceptance only; not executed.

**O04 · Route explicit promotion.** Validate Promote separately from Inspect and match exact target, staging and approval before dispatch to authority. In unchanged positive fixture one confirmed owner receipt may be reported; in changed-target fixture expose refusal/unresolved only as observed and close command leases. No alternative target or implicit retry.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Admin promotion sign-off.** Bind role, operation and exact target/stage identity to owner approval, then collect actual promote-entry and authority-publication records independently of CLI exit. Swap stage while retaining the same visible cutoff and confirm zero owner promotion calls and no public root change; capture release of staging and command-scope permissions.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Route normalized CLI Command and current scoped EffectiveProfile to the owning command façade after matching immutable target, explicit mode and approved operation. Inspect/preview obtain only read evidence; apply requires separate owner authorization and expected generation. If owner lacks qualification or target differs, refuse before any write lease; report projected owner decision without synthesizing one.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** If required command mode or immutable target evidence is absent before dispatch, return scoped refusal and dispose invocation handles with zero owner mutations. If active effect submission was handed off but confirmed status is lost, preserve exact original operation identity and resolve its owner before retry; choosing a same-name target or opening a new writer cannot establish the first outcome.

## Master clause reconciliation R120 M25-001

[Pinned master clause M25-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1160-L1160) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m25-001). Reviewed-partial; design only, runtime NotRun.

Keep administrative inspect, preview, apply and receipt resolution separately authorized and profile-qualified. Preview cannot confer effect authority, even when it names exact target; apply compares approval and live predecessor before routing to owner. A successful administration response attests only the authorized owner disposition actually observed, not readiness of every affected feature.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Optional administration surface is qualified per exact command/profile, with inspect/preview, apply and resolve independent. Actual owner scope, target incarnation and no-writer dry-run control are required before advertising mutation. Unsupported owners leave command disabled; direct G1-V data APIs cannot qualify backup/upgrade/promotion or administration through a generic fallback.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Compose through the existing CLI command/receipt boundary and admitted operator profile; do not import catalog, transaction, WAL or provider implementations to perform command effects directly. App distinguishes scoped inspect, stage and apply results, while owners authorize and decide. Missing command or qualified route refuses before opening a writer or rewriting active target.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Admin command-scope worksheet.** In a neutral synthetic hosted fixture give operator read-only Diagnose on target A, then send same command token to target B and separately change mode to Apply. Independent factory counters expect one scoped inspection and zero mutation/writer acquisition for both mismatches. Retain immutable target and mode IDs, typed projection/refusal and lease cleanup, not private target contents.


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
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2765BD6A03842E28F15C-813FFB0E44 | 12 | requirement_group |
| REQ-2765BD6A03842E28F15C-6D2BA34116 | 17 | requirement_group |
| TEST-2765BD6A03842E28F15C-A2E94225D0 | 22 | evidence_group |
| TEST-2765BD6A03842E28F15C-8B424E012D | 61 | evidence_group |
| TEST-2765BD6A03842E28F15C-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **DispatchAdmin(invocation, authenticated local context, target identity) → typed command outcome.** Load target profile and check exact command mode before opening the matching owner, then pass only command-scoped leases. A matching Preview can return staged metadata without opening a writer; Apply bound to a different target refuses before effects and releases the command lease. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Parse bounded arguments, get authenticated handles and route via public authority. Server and archive files remain owned elsewhere.; existing IDs REQ-2765BD6A03842E28F15C-813FFB0E44, REQ-2765BD6A03842E28F15C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: **Dependency/authority guard:** Compose through the existing CLI command/receipt boundary and admitted operator profile; do not import catalog, transaction, WAL or provider implementations to perform command effects directly. App distinguishes scoped inspect, stage and apply results, while owners authorize and decide. Missing command or qualified route refuses before opening a writer or rewriting active target.; existing IDs TEST-2765BD6A03842E28F15C-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: **Failure decisions:** If required command mode or immutable target evidence is absent before dispatch, return scoped refusal and dispose invocation handles with zero owner mutations. If active effect submission was handed off but confirmed status is lost, preserve exact original operation identity and resolve its owner before retry; choosing a same-name target or opening a new writer cannot establish the first outcome. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: **Admin command-scope worksheet.** In a neutral synthetic hosted fixture give operator read-only Diagnose on target A, then send same command token to target B and separately change mode to Apply. Independent factory counters expect one scoped inspection and zero mutation/writer acquisition for both mismatches. Retain immutable target and mode IDs, typed projection/refusal and lease cleanup, not private target contents.; existing IDs TEST-2765BD6A03842E28F15C-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2765BD6A03842E28F15C-813FFB0E44, REQ-2765BD6A03842E28F15C-6D2BA34116 and existing verification identifiers TEST-2765BD6A03842E28F15C-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound command, authenticated context and immutable target → owner-routed preview or command disposition.

Controlling and related design paths: [lib.contract.md](../../../crates/samueldb-cli/src/lib.contract.md) · [output.contract.md](../../../crates/samueldb-cli/src/output.contract.md) · [workflow_runner.contract.md](workflow_runner.contract.md).

### Normative behaviour and paired acceptance

**REQ-2765BD6A03842E28F15C-R154-01.** MUST validate command mode and exact target before acquiring writer authority

**TEST-2765BD6A03842E28F15C-R154-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R154-01).** NotRun: Stage Preview against database X and request Apply with same display name but different immutable target Y; reject before command mutation.

**REQ-2765BD6A03842E28F15C-R154-02.** MUST retain original operation identity after an effect handoff becomes uncertain

**TEST-2765BD6A03842E28F15C-R154-02 (NotRun; verifies REQ-2765BD6A03842E28F15C-R154-02).** NotRun: Lose owner response after dispatch; verify operator reports UnknownOutcome and no new writer is opened based on matching command name.

### Applicability and remaining decisions

CLI/admin composition only; no direct provider, transaction or WAL authority.

**Open before D4:** Actual scoped command/receipt and authenticated target binding remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. An admin presentation of owner-proven B1-ID1/H1-ID1 artifact/inspection records may report those exact phases only, if separately qualified. Read-only target never has writer promotion in archive-id1; an approved action elsewhere is not an alternate route. Preserve actual expected/observed cutoff and allocation proof status, distinct from source service Ready.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [restore.contract.md](../../../crates/samueldb-cli/src/commands/restore.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md).

**REQ-2765BD6A03842E28F15C-R165-01.** MUST refuse archive-id1 promotion and preserve exact phase-specific metadata without claiming serving readiness.

**TEST-2765BD6A03842E28F15C-R165-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R165-01).** Proposed NotRun: synthetic qualified read-only inspection plus an approval label arrives; admin reports inspection but no promotion available.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use one immutable invocation descriptor after resolving the authenticated target and command mode. Route only its sealed normalized command to the owner, then make a separately bounded presentation record. If rendering fails, the invocation may drop its local lease but must keep any owner-confirmed outcome available to its original authorized resolution path.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [mod.contract.md](../../../crates/samueldb-cli/src/commands/mod.contract.md) · [status.contract.md](../../../crates/samueldb-cli/src/commands/status.contract.md) · [output.contract.md](../../../crates/samueldb-cli/src/output.contract.md).

**REQ-2765BD6A03842E28F15C-R193-01.** Dispatch must consume one descriptor for the admitted target; presentation failure must not create another dispatch.

**TEST-2765BD6A03842E28F15C-R193-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R193-01).** Given an Apply to A with an owner-confirmed receipt and a failing result sink, verify one dispatch, no rollback request and no automatic command rerun; resolving A's original operation returns its owner status.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact command descriptor and owner-receipt adapter types, command selection and CLI profile closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exact ADM0 native preview grammar, host argv/sink admission, non-authority label and local output code. Ten tokens excluding executable: preview; job, step, expected_cursor, observed_cursor, expected_lease, observed_lease, original_operation, observed_operation; effect. Validation and checked decimal per manifest, no raw echo. Invoke workflow_runner once and render fixed outcome only with UNVERIFIED_INPUT marker. Valid planning refusal is a delivered preview (0), malformed args 2, sink failure7. No target/provider or durable job owner.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [workflow_runner.contract.md](workflow_runner.contract.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [retry.contract.md](../../../crates/samueldb-transaction/src/retry.contract.md).

**REQ-2765BD6A03842E28F15C-R196-01.** ADM0 main MUST render only an explicit unverified preview, distinguish syntax/delivery failures, never invoke actual workflow effect.

**TEST-2765BD6A03842E28F15C-R196-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R196-01).** ADM0-MAIN: preview 1 4 4 4 8 8 9 9 committed ⇒ workflow-preview-v1|UNVERIFIED_INPUT|advance-proposal + LF; unknown effect token code2; failing flush7, no owner dispatch.

**Design handoff disposition:** ADM0-WORKFLOW-PLAN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion apps/samueldb-admin/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): ADM0-WORKFLOW-PLAN. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2765BD6A03842E28F15C-R197-01.** Preserve exact approved role apps/samueldb-admin/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2765BD6A03842E28F15C-R197-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R197-01).** RV197-APPROVAL: compare exact apps/samueldb-admin/src/main.contract.md membership and scope ADM0-WORKFLOW-PLAN with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Native unverified offline preview front door

**REQ-2765BD6A03842E28F15C-R235-01.** Explicit default-off ADM0 bin only. Exactly ten OS args, preview verb, eight checked canonical unsigned decimal fields with nonzero IDs and cursor may zero; effect exact enum. Arity before conversion, no echo. Static workflow-preview-v1|UNVERIFIED_INPUT|outcome LF, valid planning refusal delivered code0; syntax2; zero/interrupted/error or failing flush7. Host argv admission separate from std internal allocation. No actual workflow effects.

**TEST-2765BD6A03842E28F15C-R235-01 (NotRun; verifies REQ-2765BD6A03842E28F15C-R235-01).** Actual native committed/unknown/stale lease and invalid ID/effect diagnostics, decimal overflow and leading-zero rejection; failing flush code7.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
