---
document_id: "SDB-DOC-6CC81002B574417E9521"
title: "Rust contract: tests/security/authorization.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "tests/security/authorization.rs"
contract_level: 5
design_path: "tests/security/authorization.contract.md"
implementation_path: "tests/security/authorization.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6CC81002B574417E9521-813FFB0E44","REQ-6CC81002B574417E9521-6D2BA34116","REQ-6CC81002B574417E9521-R153-01","REQ-6CC81002B574417E9521-R153-02","REQ-6CC81002B574417E9521-R163-01","REQ-6CC81002B574417E9521-R193-01","REQ-6CC81002B574417E9521-R195-01","REQ-6CC81002B574417E9521-R196-01","REQ-6CC81002B574417E9521-R236-01"]
test_ids: ["TEST-6CC81002B574417E9521-A2E94225D0","TEST-6CC81002B574417E9521-9FC8F8A341","TEST-6CC81002B574417E9521-462CB555EF","TEST-6CC81002B574417E9521-R153-01","TEST-6CC81002B574417E9521-R153-02","TEST-6CC81002B574417E9521-R163-01","TEST-6CC81002B574417E9521-R193-01","TEST-6CC81002B574417E9521-R195-01","TEST-6CC81002B574417E9521-R196-01","TEST-6CC81002B574417E9521-R236-01"]
referenced_requirement_ids: ["F21","F23","F82","P099"]
prior_document_sha256: "f39b6a41e6340d4e720a8f6db9436f2ce0dc61906729f6087343fcfaf024813f"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "64ce1774ca50445a21f9118d445a0418f1399c363ae1fbefafaeffab52c8835b"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6CC81002B574417E9521-813FFB0E44","REQ-6CC81002B574417E9521-6D2BA34116"],"dependency":["TEST-6CC81002B574417E9521-462CB555EF"],"verification":["TEST-6CC81002B574417E9521-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-6CC81002B574417E9521-R153-01","test":"TEST-6CC81002B574417E9521-R153-01","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R153-02","test":"TEST-6CC81002B574417E9521-R153-02","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R163-01","test":"TEST-6CC81002B574417E9521-R163-01","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R193-01","test":"TEST-6CC81002B574417E9521-R193-01","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R195-01","test":"TEST-6CC81002B574417E9521-R195-01","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R196-01","test":"TEST-6CC81002B574417E9521-R196-01","status":"NotRun"},{"requirement":"REQ-6CC81002B574417E9521-R236-01","test":"TEST-6CC81002B574417E9521-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified authorization policy and actual final publication gate."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Wider AUTH1, RBAC/ABAC extensions and policy administration"}
approved_design_scopes: ["VERIFY-EMBEDDED-g1-v: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/security/authorization.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/security/authorization.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../docs/implementation/features/F21.md), [F23](../../docs/implementation/features/F23.md), [F82](../../docs/implementation/features/F82.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Role/attribute scope and policy decision phase fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Policy revoke between bind and commit yields denial and no publish; masked diagnostics show safe category only.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Use synthetic principals sharing display label but having distinct immutable IDs and grants. Only permitted ID may observe protected response; after authority changes but before reversible publication, record no released data. Compare independent decision and receipt authorization positively as well as denied case.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M44-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m44-005).

For an admitted query authorizing predicate use but denying a projected sensitive field, vary only denied field content in two fixtures. Check identical scoped refusal and zero output calls including pagination completion. An authorized rebind using only permitted projection is a separate positive control. Syntactic validity or successful planning cannot authorize disclosure.

## Implementation handoff R088

[Build order and qualification evidence](../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Run synthetic tenant A read whose projection permission remains but requested filter-use permission revoked after local binding and before authorized evaluator dispatch. Confirm zero predicate invocation and no successful payload or cursor. Control explicitly grants both against same named schema/snapshot and permits one exact bound dispatch. Record grants by use class, bind epoch, dispatch fence and authorized release separately; no logs naming the denied field.

## Paired interface R092 · V07

[Integration rule V07](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v07) · [Counterpart](../../tests/integration/policy_extension_profiles.contract.md).

V07 observation half: in synthetic policy authority compare two role-context fixtures that differ only in execute permission, with both retaining projection rights to the same canonical stored fact. Approved read must not invoke the extension; independently scoped approved execute invokes once; revoked execute has zero public result. Reusing a readable data scope is not executable authority.

## Implementation acceptance R097-TESTS-20

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D20 positive: declared authorized projection over permitted fields, as a separate admitted whole bounded response. Negative only filter-use revoked after staging under old policy; no row, cursor or information about the proposed hidden filter may be delivered at final authority fence. Clean buffered outputs and release scoped reservations once. Compare authorized output count and refusal class at transport boundary with no live external endpoint.

## End-to-end schedule R098-V03-3

[Implementation schedule V03](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v03) · [Step 1](../../tests/compatibility/w1_scoped_sessions.contract.md#end-to-end-schedule-r098-v03-1) · [Step 2](../../tests/fault/live_authorization.contract.md#end-to-end-schedule-r098-v03-2). Documentary acceptance only; not executed.

V03 independent observable: the same structural frame and dispatch proof occur in both runs, while authenticated receiver sees exactly one complete frame only in G7-stable branch, with no successful row/cursor in G8 revoke. Observe independent policy check and read-only effect count; denied diagnostics may expose only scoped category. Frame negotiation and dispatch never imply continuing permission to publish.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R098-V03-3 hold identical qualified frame and read dispatch proof in G7-stable and G8-revoked synthetic runs on the same scoped adapter target. Independent receiver sees exactly one whole envelope only in stable control; revoked emits no successful rows/cursor and no hidden diagnostic data. Missing last authority fence, receiver trace or resource-drain tally is Incomplete and cannot be cleared by parser or policy evaluator success.

## Build prerequisites and handoff R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

Wire only after samueldb-security/src/authorization.rs and samueldb-security/src/policy_fence.rs supply separately current binding and final output permission checks. Freeze positive/refusal scope matrices and synthetic G7→G8 event before any authorized evaluation, observe receiver after exact publication fence. Security review needs policy decision and protected output separately; absent current-policy or egress observer blocks the scoped claim, not a reason to infer authorization from dispatch.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R098-V03-3: authenticated G7 control releases one complete response, while proven G8 revoke before release yields zero eligible row/cursor. Reached partial/whole unauthorized egress is Fail; missing ordered revoke or receiver evidence is Incomplete. Preserve sanitized authority and egress counters only, release staged cache/credit after drain, then rerun in same synthetic session case or explicit refreshed-rights control.

## Master clause reconciliation R119 M44-003

[Pinned master clause M44-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2875-L2875) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m44-003). Reviewed-partial; design only, runtime NotRun.

Use declared grant fixtures allowing projection but not filter, ranking or mutation use. Independently exercise denied use through valid, ordinary typed request; successful parse or catalog binding must not upgrade the grant. Compare permission-correct positive control, receiver-visible refusal and actual dispatch/effect under current scope, while keeping fixture strictly synthetic and audit evidence free of protected expressions.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Initial G1-V needs scoped typed handle denial, while live AUTH1 output revocation and service authentication are separately qualified. Security owner must prove relevant synthetic scope and actual final release gate for the claimed target; an unobserved test gate leaves Incomplete, not proven isolation. Refuse protected delivery without current allowed evidence and requalify changed principal/session/policy scope before wider claims.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Test observes owner decisions via samueldb-security/src/authorization.rs and fresh final check via samueldb-security/src/policy_fence.rs; no fixture may grant authority by forging a permit or suppressing egress outside measured gate. With missing current authority enforce refusal; with missing receiver/revoke-order observer report Incomplete, not proof of zero disclosure. Keep decision, scope and eligible receipt projection distinct.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR29 fixture: synthetic G7 permits projection but one exact filter is independently unauthorized; same source/result shape as authorized control. Negative requires no predicate invocation or successful egress, including cursor and hidden diagnostics. Separate live revoke after permitted staging before release as a second ordering witness. Retain policy/use-grant IDs and receiver counters with no protected field detail. NotRun.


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
| Dependencies | L67: Build prerequisites and handoff R112 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: tests/security/authorization.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L71: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R126 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L1: Rust contract: tests/security/authorization.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6CC81002B574417E9521-813FFB0E44 | 12 | requirement_group |
| REQ-6CC81002B574417E9521-6D2BA34116 | 17 | requirement_group |
| TEST-6CC81002B574417E9521-A2E94225D0 | 22 | evidence_group |
| TEST-6CC81002B574417E9521-9FC8F8A341 | 61 | evidence_group |
| TEST-6CC81002B574417E9521-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Run synthetic tenant A read whose projection permission remains but requested filter-use permission revoked after local binding and before authorized evaluator dispatch. Confirm zero predicate invocation and no successful payload or cursor. Control explicitly grants both against same named schema/snapshot and permits one exact bound dispatch. Record grants by use class, bind epoch, dispatch fence and authorized release separately; no logs naming the denied field. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-6CC81002B574417E9521-813FFB0E44, REQ-6CC81002B574417E9521-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Test observes owner decisions via samueldb-security/src/authorization.rs and fresh final check via samueldb-security/src/policy_fence.rs; no fixture may grant authority by forging a permit or suppressing egress outside measured gate. With missing current authority enforce refusal; with missing receiver/revoke-order observer report Incomplete, not proof of zero disclosure. Keep decision, scope and eligible receipt projection distinct.; existing IDs TEST-6CC81002B574417E9521-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: R098-V03-3: authenticated G7 control releases one complete response, while proven G8 revoke before release yields zero eligible row/cursor. Reached partial/whole unauthorized egress is Fail; missing ordered revoke or receiver evidence is Incomplete. Preserve sanitized authority and egress counters only, release staged cache/credit after drain, then rerun in same synthetic session case or explicit refreshed-rights control. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: WR29 fixture: synthetic G7 permits projection but one exact filter is independently unauthorized; same source/result shape as authorized control. Negative requires no predicate invocation or successful egress, including cursor and hidden diagnostics. Separate live revoke after permitted staging before release as a second ordering witness. Retain policy/use-grant IDs and receiver counters with no protected field detail. NotRun.; existing IDs TEST-6CC81002B574417E9521-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6CC81002B574417E9521-813FFB0E44, REQ-6CC81002B574417E9521-6D2BA34116 and existing verification identifiers TEST-6CC81002B574417E9521-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic test observes authoritative scope-specific policy decision, required field/predicate obligations, publication fence and sanitized egress separately from logical candidate. No actual credentials or real sensitive records.

Controlling and related design paths: [172-auth1-permission-and-policy-decision.md](../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [174-auth1-live-revocation-and-publication.md](../../docs/implementation/174-auth1-live-revocation-and-publication.md).

### Normative behaviour and paired acceptance

**REQ-6CC81002B574417E9521-R153-01.** MUST prove policy permits all required uses, not only selected projection; unauthorized predicate must not execute or reveal existence/hidden values via counts, cursor or diagnostics. Scope and policy proof precede protected invocation.

**TEST-6CC81002B574417E9521-R153-01 (NotRun; verifies REQ-6CC81002B574417E9521-R153-01).** Synthetic G7 permits projected field, denies exact filter on hidden field. Authorized control returns permitted data; negative requires zero forbidden predicate invocation, no successful egress/cursor and no raw diagnostics. Compare traces using redacted policy/grant IDs.

**REQ-6CC81002B574417E9521-R153-02.** MUST reject stale approval immediately before real protected publication or release, even if prior binding/staging succeeded. After confirmed terminal authority, subsequent revoke does not rewrite commit evidence; disclosure and actual effect are separate.

**TEST-6CC81002B574417E9521-R153-02 (NotRun; verifies REQ-6CC81002B574417E9521-R153-02).** Permit staged write under G7, revoke to G8 before final fence; no commit/egress and private stage cleanup. Control revoke after verified committed decision: preserve actual terminal outcome, deny any newly unauthorized disclosure. Trace owner switch and response separately.

### Applicability and remaining decisions

Security test consumes authorized synthetic fixtures, no actual policy mutation, access expansion or real credential handling.

**Open before D4:** Actual AUTH1 and qualified revocation publication boundary tests NotRun; no deployment readiness claim.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Use inert fixture decisions scoped separately to current authorized request and original protected allocation record. A detached raw key/identity, historical authorization label or stale custody proof is not an entitlement. No actual credential or permission operation; compare expected nondisclosing status and independently retained prior evidence, with no new result or scope.

Controlling design references: [354-r052-protected-custody-evidence.md](../../docs/implementation/354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [error.contract.md](../../crates/samueldb-storage-api/src/error.contract.md).

**REQ-6CC81002B574417E9521-R163-01.** MUST test separation of historical allocation evidence and current authorized access without disclosing foreign/unqualified evidence.

**TEST-6CC81002B574417E9521-R163-01 (NotRun; verifies REQ-6CC81002B574417E9521-R163-01).** Proposed NotRun: current synthetic authorization scope A, original allocation observation scope B and identical display labels; expected nondisclosing refusal and no returned allocation identifier.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Use explicit decision-time policy version and independent gate effect count; denied output redacted separately from transaction facts. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F21.md](../../docs/implementation/features/F21.md) · [F23.md](../../docs/implementation/features/F23.md) · [F82.md](../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [419-r088-complete-file-implementation-handoff.md](../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-6CC81002B574417E9521-R193-01.** Revocation before final effect gate MUST prevent effect even if authentication succeeded earlier.

**TEST-6CC81002B574417E9521-R193-01 (NotRun; verifies REQ-6CC81002B574417E9521-R193-01).** Epoch7 permits scoped write, epoch8 denies before gate; confirm zero effect and no data disclosure. After commit-first schedule, durable truth remains, but receipt delivery authorization determined independently. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified authorization policy and actual final publication gate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use first-profile provisioned local synthetic actor and scoped policy0, not live token or external provider. Test one authorized relation operation and denied same shape under different object/action scope; current owner decision separate from fixture display labels. New explicit verification target proposal in existing samueldb-example-embedded manifest: target authorization, exact relative path ../../tests/security/authorization.rs, existing selector g1-v defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [authorization.contract.md](../../crates/samueldb-security/src/authorization.contract.md) · [permission.contract.md](../../crates/samueldb-security/src/permission.contract.md).

**REQ-6CC81002B574417E9521-R195-01.** Authorized local read MUST yield exact scoped data; same raw object label under unauthorized actor/scope MUST not become permission, and denial cannot reveal hidden existence.

**TEST-6CC81002B574417E9521-R195-01 (NotRun; verifies REQ-6CC81002B574417E9521-R195-01).** NotRun: actor A admitted read items with row (7,12); assert exact value. Actor B lacks read grant for that original scope, request same ID/name and separately attempt same scope write using read-only grant. Both refuse before effect and no restricted result; independently inspect gate/owner call count and no mutation. No credentials/network/provider initialization.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Wider AUTH1, RBAC/ABAC extensions and policy administration.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/security/authorization.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-g1-v. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6CC81002B574417E9521-R196-01.** Preserve exact approved role tests/security/authorization.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6CC81002B574417E9521-R196-01 (NotRun; verifies REQ-6CC81002B574417E9521-R196-01).** RV196-APPROVAL: compare exact tests/security/authorization.contract.md membership and scope VERIFY-EMBEDDED-g1-v with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Selected local implementation

Actual relation id=7/amount=12 in independent A and B owner instances, A authorized Get returns exact row, B lacks Get and hidden/missing labels produce equal Denied, independently read-only actor refuses BeginWrite. Uses original scoped synthetic host grants and actual Core/Transaction policy. No external actor/token or provider. No standalone owner call counter claimed.

**REQ-6CC81002B574417E9521-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-6CC81002B574417E9521-R236-01 (NotRun contractual register; verifies REQ-6CC81002B574417E9521-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
